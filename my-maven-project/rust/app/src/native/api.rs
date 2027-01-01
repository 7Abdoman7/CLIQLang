//! The plain-data interface the Python package (`python/` at the repository root) is built
//! on. Every call takes CLIQ source text, parses it and runs it on the calling thread, so the
//! parser's thread-local state never leaks between calls. Results are the same as
//! `cliq --json` and `cliq --expect` give for the same source and seed.

use std::path::PathBuf;

use super::{
    C, PARSE_ERROR, PARSE_WARNINGS, VQE_MODE, WIDE, backend, chem, density, observe, parse_circuit,
    qasm, tools, unflagged_parameters, unreadable_line, vqe,
};

/// One Pauli string of an observable: its label (`Z0 Z1`, or `I`), coefficient and value.
pub struct Term {
    pub pauli: String,
    pub coeff: f64,
    pub value: f64,
}

/// The expectation value of an observable and of each of its Pauli strings.
pub struct Expectation {
    pub value: f64,
    pub terms: Vec<Term>,
}

/// One run of a circuit from |0...0>, with its measurements and noise.
pub struct Run {
    pub qubits: usize,
    pub seed: u64,
    /// Amplitudes `(re, im)` in CLIQ's order: qubit 0 is the most significant bit of the index.
    pub statevector: Vec<(f64, f64)>,
    /// `(qubit, value)` for every qubit the run measured, by qubit.
    pub measured: Vec<(usize, u8)>,
    /// With `shots`: the basis index (CLIQ's order) of every sampled shot.
    pub samples: Option<Vec<usize>>,
    /// The classical registers (name and bits) of an OpenQASM program that measures into them;
    /// empty for every other circuit.
    pub registers: Vec<(String, usize)>,
    /// With `registers`: the program's bits after every sampled shot, bit 0 of the first
    /// register first and a space between registers.
    pub records: Vec<String>,
    /// The expectation value of each observable asked for.
    pub expectations: Vec<Expectation>,
    /// Warnings the parser printed (unrecognized lines and the like).
    pub warnings: Vec<String>,
}

/// Removes ANSI colour codes.
fn plain(text: &str) -> String {
    let mut out = String::new();
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\u{1b}' && chars.peek() == Some(&'[') {
            for d in chars.by_ref() {
                if d.is_ascii_alphabetic() {
                    break;
                }
            }
        } else {
            out.push(c);
        }
    }
    out
}

pub(super) fn lines(text: &str) -> Vec<String> {
    plain(text)
        .lines()
        .map(str::trim_end)
        .filter(|l| !l.is_empty())
        .map(String::from)
        .collect()
}

/// A circuit's text, in CLIQ (what a `&str` stands for) or in OpenQASM 2.0 or 3.0. A program in
/// OpenQASM keeps its own line numbers in the messages and its own bits in the counts, which its
/// translation (`qasm_to_cliq`) does not.
#[derive(Clone, Copy, Debug)]
pub struct Program<'a> {
    pub text: &'a str,
    pub qasm: bool,
}

impl<'a> From<&'a str> for Program<'a> {
    fn from(text: &'a str) -> Self {
        Program { text, qasm: false }
    }
}

impl<'a> From<&'a String> for Program<'a> {
    fn from(text: &'a String) -> Self {
        Program::from(text.as_str())
    }
}

/// Parses `src`; the error is the message `cliq` would print.
pub(super) fn parse<'a>(
    src: impl Into<Program<'a>>,
) -> Result<(super::Circuit, Vec<String>), String> {
    let Program { text, qasm } = src.into();
    parse_source(&super::Source::new(text.to_string(), qasm)?)
}

pub(super) fn parse_source(src: &super::Source) -> Result<(super::Circuit, Vec<String>), String> {
    parse_as(src, super::Source::parse)
}

/// [`parse`] for a call that only reads the circuit: up to 1024 qubits.
fn parse_only<'a>(src: impl Into<Program<'a>>) -> Result<(super::Circuit, Vec<String>), String> {
    let Program { text, qasm } = src.into();
    parse_as(&super::Source::new(text.to_string(), qasm)?, |s| {
        super::parse_for_design(s, &super::route::Ask::default())
    })
}

fn parse_as(
    src: &super::Source,
    read: impl FnOnce(&super::Source) -> Option<super::Circuit>,
) -> Result<(super::Circuit, Vec<String>), String> {
    PARSE_WARNINGS.with(|w| w.borrow_mut().clear());
    let _ = PARSE_ERROR.with(|e| e.borrow_mut().take());
    if unflagged_parameters(&src.text) {
        return Err(
            "The circuit has '@' parameters: they are VQE knobs with no value yet. Write the angles in before running it."
                .into(),
        );
    }
    match read(src) {
        Some(c) => {
            let warnings = lines(&c.warnings);
            Ok((c, warnings))
        }
        None => {
            let msg = PARSE_ERROR
                .with(|e| e.borrow_mut().take())
                .map_or_else(unreadable_line, |f| plain(&f.stderr));
            let msg = msg.trim();
            let msg = msg.strip_prefix("An error occurred: ").unwrap_or(msg);
            let msg = msg.strip_prefix("Error: ").unwrap_or(msg);
            Err(msg.to_string())
        }
    }
}

fn convert(e: observe::Expectation) -> Expectation {
    Expectation {
        value: e.value,
        terms: e
            .terms
            .into_iter()
            .map(|t| Term {
                pauli: t.label,
                coeff: t.coeff,
                value: t.value,
            })
            .collect(),
    }
}

/// The CLI's default seed: `CLIQ_SEED` when set, or else a fresh one below 2^48.
pub fn default_seed() -> u64 {
    tools::default_seed()
}

/// Runs `call` with `path` as the file the circuit text came from, so that `CHIP file NAME` and
/// `NOISE FROM` lines are looked up in its folder (as `cliq` does), and neither may leave it. Without
/// it a `CHIP file` line gives no chip, and `NOISE FROM` starts at (and stays below) the working
/// directory.
/// Everything `call` does must be on this thread.
pub fn in_folder_of<T>(path: impl AsRef<std::path::Path>, call: impl FnOnce() -> T) -> T {
    let _folder = super::route::Folder::of(path);
    call()
}

/// Runs `call` on a copy of a circuit whose own file is in `folder`: its `CHIP file` and
/// `NOISE FROM` lines are looked up there, wherever the copy is. For the program that made the copy;
/// the binary takes the same from `CLIQ_CIRCUIT_DIR`. Everything `call` does must be on this thread.
pub fn in_copy_of<T>(folder: impl Into<PathBuf>, call: impl FnOnce() -> T) -> T {
    super::route::copy_of(folder.into(), call)
}

/// The number of qubits of the circuit `src` (up to 1024: nothing is simulated).
pub fn qubits<'a>(src: impl Into<Program<'a>>) -> Result<usize, String> {
    narrow();
    parse_only(src).map(|(c, _)| c.qubits)
}

/// What a run takes besides the circuit. `chip`, `map` and `minimize` change a result only when
/// the circuit has `NOISE SWAP` or `NOISE LINK` lines, and are refused otherwise.
#[derive(Clone, Debug, Default)]
pub struct Placement {
    pub chip: Option<String>,
    pub map: Option<String>,
    pub minimize: Minimize,
    /// A noise file, read after the circuit (`--noise`).
    pub noise: Option<String>,
    /// Where the paths of `NOISE FROM` start: the circuit file's folder. Without it, that of
    /// [`in_folder_of`], or the working directory.
    pub dir: Option<PathBuf>,
    /// A noisy run draws from the seed as it did up to 2.6.0 (`--legacy-seed`).
    pub legacy_seed: bool,
}

impl Placement {
    fn files(&self) -> super::noise::Guard {
        super::noise::Files {
            dir: self.dir.clone(),
            extra: self.noise.clone(),
        }
        .enter()
    }
}

/// Parses `src` and, under `NOISE SWAP` or `LINK`, routes it on its chip.
fn parse_placed<'a>(
    src: impl Into<Program<'a>>,
    on: &Placement,
) -> Result<(super::Circuit, Vec<String>), String> {
    let ask = super::route::ask(on.chip.as_deref(), on.map.as_deref(), on.minimize);
    let _files = on.files();
    let (circuit, mut warnings) = super::route::outside(&ask, || parse(src))?;
    let circuit = super::route::with_swap_noise(circuit, &ask)?;
    warnings.extend(super::chip_noise::notes(&circuit).iter().cloned());
    Ok((circuit, warnings))
}

/// Runs `src` once from |0...0> with every random choice seeded from `seed`, then samples
/// `shots` fresh runs when asked, as `cliq --json --seed SEED --shots SHOTS` does. Compact
/// Pauli strings in `expect` (`ZI`) are read with qubit 0 last when `q0_right` is set.
pub fn simulate<'a>(
    src: impl Into<Program<'a>>,
    seed: u64,
    shots: Option<usize>,
    expect: &[String],
    q0_right: bool,
) -> Result<Run, String> {
    simulate_on(src, seed, shots, expect, q0_right, &Placement::default())
}

/// [`simulate`] with a chip and mapping given besides the file's lines.
pub fn simulate_on<'a>(
    src: impl Into<Program<'a>>,
    seed: u64,
    shots: Option<usize>,
    expect: &[String],
    q0_right: bool,
    on: &Placement,
) -> Result<Run, String> {
    narrow();
    let (circuit, warnings) = parse_placed(src, on)?;
    let n = circuit.qubits;
    let mut s = tools::final_run(&circuit, seed, on.legacy_seed);
    let expectations = expect
        .iter()
        .map(|obs| observe::expectation(obs, &s.state.amps, n, q0_right).map(convert))
        .collect::<Result<Vec<_>, _>>()?;
    let measured = s.meas.measured();
    let (samples, records) =
        shots
            .filter(|&k| k > 0)
            .map(|k| s.shot_samples(k))
            .map_or((None, Vec::new()), |s| {
                let texts = s.records.texts();
                let records = s.records.shots.iter().map(|&i| texts[i].to_string());
                (Some(s.samples), records.collect())
            });
    Ok(Run {
        qubits: n,
        seed,
        statevector: s.state.amps.iter().map(|a| (a.re, a.im)).collect(),
        measured,
        samples,
        registers: circuit
            .registers
            .iter()
            .map(|r| (r.name.clone(), r.size))
            .collect(),
        records,
        expectations,
        warnings,
    })
}

/// The report `cliq noise FILE --json` prints for `src`, and the parser's warnings. `shots` of
/// `None` is exact where the density matrix can be.
pub fn noise_report<'a>(
    src: impl Into<Program<'a>>,
    seed: u64,
    shots: Option<usize>,
    q0_right: bool,
    on: &Placement,
) -> Result<(String, Vec<String>), String> {
    narrow();
    let (circuit, warnings) = parse_placed(src, on)?;
    let options = super::noise_report::Options {
        seed,
        shots,
        legacy_seed: on.legacy_seed,
        q0_right,
        progress: false,
    };
    let report = super::noise_report::report(&circuit, options)?;
    Ok((report.json(), warnings))
}

/// The expectation value of `observable` in the state `amps` (CLIQ's order) of `n` qubits.
pub fn expectation(
    observable: &str,
    amps: &[(f64, f64)],
    q0_right: bool,
) -> Result<Expectation, String> {
    let n = amps.len().trailing_zeros() as usize;
    if amps.len() != 1 << n {
        return Err(format!(
            "A state vector has a power-of-two length, not {}",
            amps.len()
        ));
    }
    let amps: Vec<C> = amps.iter().map(|&(re, im)| C { re, im }).collect();
    observe::expectation(observable, &amps, n, q0_right).map(convert)
}

/// CLIQ source for an OpenQASM 2.0 or 3.0 program (`cliq --to-cliq`).
pub fn qasm_to_cliq(text: &str) -> Result<String, String> {
    qasm::to_cliq(text)
}

/// The circuit `src` as OpenQASM 3.0 (`v3`) or 2.0, with the parser's and the export's warnings.
pub fn cliq_to_qasm<'a>(
    src: impl Into<Program<'a>>,
    v3: bool,
) -> Result<(String, Vec<String>), String> {
    narrow();
    let (circuit, mut warnings) = parse_only(src)?;
    let (text, dropped) = qasm::export(&circuit, v3)?;
    warnings.extend(dropped);
    Ok((text, warnings))
}

/// What the parser says about `src`: the error that stops it (if any) and its warnings,
/// as plain text. `@` knobs are fine here (they are the VQE circuit's parameters).
pub fn diagnose(src: &str) -> (Option<String>, Vec<String>) {
    narrow();
    PARSE_WARNINGS.with(|w| w.borrow_mut().clear());
    let _ = PARSE_ERROR.with(|e| e.borrow_mut().take());
    // `@` knobs only parse in VQE mode
    let knobs = src.contains('@');
    if knobs {
        VQE_MODE.with(|m| m.set(true));
    }
    let text = super::Source {
        text: src.to_string(),
        ..Default::default()
    };
    let circuit = super::parse_for_design(&text, &super::route::Ask::default());
    if knobs {
        VQE_MODE.with(|m| m.set(false));
    }
    let mut warnings = PARSE_WARNINGS.with(|w| std::mem::take(&mut *w.borrow_mut()));
    let error = match &circuit {
        Some(c) => {
            warnings.push_str(&c.warnings);
            None
        }
        None => {
            let msg = PARSE_ERROR
                .with(|e| e.borrow_mut().take())
                .map_or_else(unreadable_line, |f| plain(&f.stderr));
            let msg = msg.trim();
            let msg = msg.strip_prefix("An error occurred: ").unwrap_or(msg);
            let msg = msg.strip_prefix("Error: ").unwrap_or(msg);
            Some(msg.to_string())
        }
    };
    (error, lines(&warnings))
}

/// Which simulator `run_json` uses.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Backend {
    /// The state vector (`cliq --json`).
    StateVector,
    /// The density matrix, with `NOISE` as exact channels (`--density`, up to 13 qubits).
    Density,
    /// Clifford circuits, thousands of qubits (`--backend stabilizer`).
    Stabilizer,
    /// Matrix product state, low entanglement, many qubits (`--backend mps`).
    Mps,
}

/// What `run_json` is asked for: the options of `cliq --json`.
pub struct JsonRequest {
    pub backend: Backend,
    pub seed: u64,
    pub shots: Option<usize>,
    pub expect: Vec<String>,
    pub qubits: Option<Vec<usize>>,
    pub memory: bool,
    /// Include the state vector and the probabilities (`--no-state` leaves them out).
    pub state: bool,
    pub q0_right: bool,
    /// MPS only: most singular values kept per cut.
    pub bond_dim: Option<usize>,
    /// MPS only: drop singular values while the discarded weight stays below this.
    pub cutoff: Option<f64>,
    pub on: Placement,
    /// `readout`, `zne` or `readout,zne` (`--mitigate`): correct the observables.
    pub mitigate: Option<String>,
    /// Stabilizer only: apply relaxation as Pauli errors where T2 is longer than T1.
    pub approximate: bool,
}

/// The simulator's limits, whatever an earlier call that died half way (a WebAssembly trap
/// skips every clean-up) left behind.
pub(super) fn narrow() {
    WIDE.with(|w| w.set(false));
    VQE_MODE.with(|m| m.set(false));
    super::route::take_outside();
}

/// Resets the wide-circuit switch when it goes out of scope.
struct WideGuard;

impl Drop for WideGuard {
    fn drop(&mut self) {
        WIDE.with(|w| w.set(false));
    }
}

/// The JSON document `cliq FILE --json [--density | --backend stabilizer|mps] ...` prints for
/// `src`, and the parser's warnings. Same code path as the command, so the numbers are the same
/// seed for seed.
pub fn run_json<'a>(
    src: impl Into<Program<'a>>,
    r: &JsonRequest,
) -> Result<(String, Vec<String>), String> {
    let wide = matches!(r.backend, Backend::Stabilizer | Backend::Mps);
    let _guard = WideGuard;
    narrow();
    WIDE.with(|w| w.set(wide));
    if r.backend != Backend::Mps && (r.bond_dim.is_some() || r.cutoff.is_some()) {
        return Err("bond_dim and cutoff only go with the mps backend".into());
    }
    if r.approximate && r.backend != Backend::Stabilizer {
        return Err("approximate only goes with the stabilizer backend".into());
    }
    let mitigate = r
        .mitigate
        .as_deref()
        .map(super::mitigate::Method::parse)
        .transpose()?;
    if mitigate.is_some() && wide {
        return Err(
            "mitigate uses the density matrix: it does not go with the stabilizer or mps backend"
                .into(),
        );
    }
    let (circuit, warnings) = parse_placed(src, &r.on)?;
    if let Some(l) = &r.qubits {
        if let Some(&q) = l.iter().find(|&&q| q >= circuit.qubits) {
            return Err(format!(
                "qubits names qubit {q} but the circuit has {} (0..{})",
                circuit.qubits,
                circuit.qubits.saturating_sub(1)
            ));
        }
        if let Some((_, q)) = l.iter().enumerate().find(|(i, q)| l[..*i].contains(q)) {
            return Err(format!("qubits names qubit {q} twice"));
        }
    }
    if r.memory && r.shots.is_none() {
        return Err("memory lists the shots: give shots=N".into());
    }
    let opts = tools::JsonOpts {
        density: r.backend == Backend::Density,
        shots: r.shots,
        seed: r.seed,
        qiskit: r.q0_right,
        expect: &r.expect,
        qubits: r.qubits.as_deref(),
        memory: r.memory,
        state: r.state,
        legacy_seed: r.on.legacy_seed,
        mitigate,
        approximate: r.approximate,
        progress: false,
    };
    let json = match r.backend {
        Backend::StateVector => tools::json_with(&circuit, &opts)?,
        Backend::Density => {
            let rho = density::run(&circuit)?;
            tools::density_json(&circuit, &rho.amps, &opts)?
        }
        Backend::Stabilizer => backend::run(
            &circuit,
            backend::Kind::Stabilizer,
            backend::default_limits(None, None),
            &opts,
            true,
        )?,
        Backend::Mps => backend::run(
            &circuit,
            backend::Kind::Mps,
            backend::default_limits(r.bond_dim, r.cutoff),
            &opts,
            true,
        )?,
    };
    Ok((json, warnings))
}

/// `observables` as a noisy machine would measure them, and with noise taken back out: the
/// document `cliq FILE --expect OBS --mitigate HOW --json` puts under `"mitigation"`, and the
/// parser's warnings. `method` is `readout`, `zne` or `readout,zne`; `shots` of `None` is 4096
/// per Pauli term.
pub fn mitigate<'a>(
    src: impl Into<Program<'a>>,
    observables: &[String],
    method: &str,
    shots: Option<usize>,
    seed: u64,
    q0_right: bool,
    on: &Placement,
) -> Result<(String, Vec<String>), String> {
    use super::mitigate as m;
    narrow();
    let method = m::Method::parse(method)?;
    if observables.is_empty() {
        return Err("mitigation corrects expectation values: give an observable".into());
    }
    let (circuit, warnings) = parse_placed(src, on)?;
    let terms = observables
        .iter()
        .map(|obs| m::terms(obs, circuit.qubits, q0_right))
        .collect::<Result<Vec<_>, _>>()?;
    let shots = shots.unwrap_or(m::DEFAULT_SHOTS);
    let found = m::estimate(&circuit, &terms, method, shots, seed, false)?;
    let mut text = String::new();
    m::json(observables, &found, method, shots).write(&mut text);
    Ok((text, warnings))
}

/// The result of `vqe`.
pub struct VqeResult {
    pub qubits: usize,
    /// Number of `@` knobs.
    pub params: usize,
    pub energy: f64,
    /// The exact ground energy, up to 16 qubits.
    pub exact: Option<f64>,
    pub theta: Vec<f64>,
    pub iterations: usize,
    pub evaluations: usize,
    /// The energy after each iteration of the best start.
    pub history: Vec<f64>,
    /// The circuit with every `@` replaced by its optimised angle.
    pub circuit: String,
    pub warnings: Vec<String>,
    /// With noise: `energy` is the noisy one, and this the energy of the same angles without.
    pub ideal_energy: Option<f64>,
    /// With `mitigate`: the corrected energy and its shot error.
    pub mitigated: Option<(f64, f64)>,
    /// With `shots` or `mitigate`: the energy as the noisy machine measures it (readout errors
    /// included) and its shot error.
    pub measured: Option<(f64, f64)>,
}

/// What `vqe_with` takes besides `vqe`'s arguments.
#[derive(Clone, Debug, Default)]
pub struct VqeNoise {
    /// A noise file, and the folder `NOISE FROM` paths start in (see [`Placement`]).
    pub on: Placement,
    /// `readout`, `zne` or `readout,zne`.
    pub mitigate: Option<String>,
    /// Shots per Pauli term of the mitigated energy (4096 when not given).
    pub shots: Option<usize>,
}

/// Variational quantum eigensolver, as `cliq FILE --vqe` runs it: the circuit `src` has `@` knobs,
/// `hamiltonian` is a Pauli sum (`Z0 Z1 + 0.5*X0 X1`, or OpenFermion text), `optimizer` is
/// `bfgs`, `lbfgs`, `cobyla` or `spsa`, and `zero_start` begins the first of the seeded starts at
/// all zeros.
pub fn vqe(
    src: &str,
    hamiltonian: &str,
    iterations: usize,
    optimizer: &str,
    zero_start: bool,
    seed: Option<u64>,
) -> Result<VqeResult, String> {
    vqe_with(
        src,
        hamiltonian,
        iterations,
        optimizer,
        zero_start,
        seed,
        &VqeNoise::default(),
    )
}

/// [`vqe`] of a circuit with `NOISE`: a noise file besides it, and error mitigation.
#[allow(clippy::too_many_arguments)]
pub fn vqe_with(
    src: &str,
    hamiltonian: &str,
    iterations: usize,
    optimizer: &str,
    zero_start: bool,
    seed: Option<u64>,
    noise: &VqeNoise,
) -> Result<VqeResult, String> {
    let optimizer = vqe::Optimizer::parse(optimizer).ok_or_else(|| {
        format!("Unknown optimizer '{optimizer}': use bfgs, lbfgs, cobyla or spsa")
    })?;
    let ham = chem::hamiltonian_from_text(hamiltonian)?;
    let mitigate = noise
        .mitigate
        .as_deref()
        .map(super::mitigate::Method::parse)
        .transpose()?;
    let _files = noise.on.files();
    narrow();
    PARSE_WARNINGS.with(|w| w.borrow_mut().clear());
    let _ = PARSE_ERROR.with(|e| e.borrow_mut().take());
    VQE_MODE.with(|m| m.set(true));
    let parsed = parse_circuit(src);
    VQE_MODE.with(|m| m.set(false));
    let Some(circuit) = parsed else {
        return Err(parse_failure());
    };
    let s = vqe::solve(
        &circuit,
        &ham,
        iterations,
        vqe::Options {
            optimizer,
            zero_start,
            mitigate,
        },
        seed,
        noise.shots,
    )?;
    let mut warnings = lines(&circuit.warnings);
    if let Some((_, e)) = s.noisy.as_ref().and_then(|x| x.mitigated.as_ref()) {
        warnings.extend(e.warnings.iter().cloned());
        if !e.clipped.is_empty() {
            warnings.push(format!(
                "the mitigated energy had terms clipped to [-1, 1] ({}): it means little; use more shots",
                e.clipped.join(", ")
            ));
        }
    }
    Ok(VqeResult {
        qubits: s.qubits,
        params: s.params,
        energy: s.energy,
        exact: s.exact,
        theta: s.theta,
        iterations: s.iterations,
        evaluations: s.evals,
        history: s.history,
        circuit: s.circuit,
        warnings,
        ideal_energy: s.noisy.as_ref().map(|x| x.ideal),
        measured: s
            .noisy
            .as_ref()
            .and_then(|x| x.measured)
            .map(|m| (m.value, m.error)),
        mitigated: s.noisy.as_ref().and_then(|x| {
            x.mitigated
                .as_ref()
                .map(|(_, e)| (e.mitigated.value, e.mitigated.error))
        }),
    })
}

/// A UCCSD ansatz circuit (`cliq ansatz uccsd`) for `electrons` electrons in `qubits` spin
/// orbitals, with its number of `@` knobs.
pub fn uccsd(electrons: usize, qubits: usize) -> Result<(String, usize), String> {
    chem::uccsd_circuit(electrons, qubits)
}

/// A MaxCut problem as a Hamiltonian (`cliq hamiltonian --maxcut`) and a QAOA ansatz with
/// `layers` layers (`cliq ansatz qaoa`). `edges` is `0-1, 1-2` or `0-1:2.5` text.
pub fn maxcut(edges: &str, layers: usize) -> Result<(String, String), String> {
    if layers == 0 || layers > 100 {
        return Err("layers must be between 1 and 100".into());
    }
    let parsed = chem::parse_edges(edges)?;
    let n = parsed
        .iter()
        .flat_map(|&(a, b, _)| [a, b])
        .max()
        .map_or(0, |m| m + 1);
    if n > 24 {
        return Err("at most 24 qubits".into());
    }
    let (terms, constant) = chem::maxcut_terms(&parsed);
    Ok((
        chem::z_hamiltonian(&terms, constant),
        chem::qaoa_circuit(&terms, n, layers),
    ))
}

/// A Hamiltonian in CLIQ's Pauli-sum syntax from OpenFermion's text (`cliq hamiltonian
/// --openfermion`); CLIQ syntax passes through.
pub fn hamiltonian(text: &str) -> Result<String, String> {
    chem::hamiltonian_from_text(text)
}

/// The message for a circuit that did not parse (the parser recorded why).
pub(super) fn parse_failure() -> String {
    let msg = PARSE_ERROR
        .with(|e| e.borrow_mut().take())
        .map_or_else(unreadable_line, |f| plain(&f.stderr));
    let msg = msg.trim();
    let msg = msg.strip_prefix("An error occurred: ").unwrap_or(msg);
    let msg = msg.strip_prefix("Error: ").unwrap_or(msg);
    msg.to_string()
}

/// What a hardware or helper command printed, and whether it succeeded.
pub struct CommandOutput {
    pub ok: bool,
    pub stdout: String,
    pub stderr: String,
}

/// The first words of every command [`hardware`] runs.
pub const HARDWARE_COMMANDS: [&str; 12] = [
    "run",
    "preflight",
    "devices",
    "job",
    "jobs",
    "login",
    "logout",
    "tokens",
    "stats",
    "estimate",
    "explain",
    "doctor",
];

/// Runs one of the hardware or helper commands (`run`, `preflight`, `devices`, `job`, `jobs`,
/// `login`, `logout`, `tokens`, `stats`, `estimate`, `explain`, `doctor`) with the arguments the
/// command line takes, and returns what it printed instead of printing it. It is the same code
/// as `cliq run ...` and friends, with three differences that keep it safe to call from a
/// program: it never asks a question at a terminal, so a submission that is not given `--yes` is
/// refused (even on IonQ's free simulator); it never uses colour; and `--stdin` input comes from
/// `stdin`. Nothing is sent to a provider except by `run` without `--dry-run`.
pub fn hardware(args: &[String], stdin: &str) -> Result<CommandOutput, String> {
    use std::ffi::OsString;
    match args.first() {
        Some(c) if HARDWARE_COMMANDS.contains(&c.as_str()) => {}
        Some(c) => {
            return Err(format!(
                "'{c}' is not a hardware command: {}",
                HARDWARE_COMMANDS.join(", ")
            ));
        }
        None => return Err("give a command: ".to_string() + &HARDWARE_COMMANDS.join(", ")),
    }
    let os: Vec<OsString> = args.iter().map(OsString::from).collect();
    let (code, stdout, stderr) = super::hw::io::capture(stdin, || super::hw::cmd::run(&os));
    let ok = format!("{code:?}") == format!("{:?}", std::process::ExitCode::SUCCESS);
    Ok(CommandOutput { ok, stdout, stderr })
}

pub use super::check::Report as ExerciseReport;

/// Grades a guide-book exercise given as source text (it names itself with `# exercise: 2.1`),
/// with the same grader as `cliq check`.
pub fn check(src: &str) -> Result<ExerciseReport, String> {
    narrow();
    super::check::report(src)
}

pub use super::route::Minimize;

/// One gate on two or more qubits, in program order, and the SWAPs the router put before it.
/// A `gate` of `"UNDO"` (no qubits) holds the SWAPs that put the qubits back at the end of an
/// `if`/`while` body or a loop pass.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MapStep {
    pub line: usize,
    pub gate: String,
    /// Circuit qubits, controls first.
    pub qubits: Vec<usize>,
    /// Pairs of chip qubits, in the order they happen.
    pub swaps: Vec<(usize, usize)>,
}

/// A circuit put on a chip (`cliq map`).
#[derive(Clone, Debug, PartialEq)]
pub struct Mapping {
    pub chip: String,
    pub chip_qubits: usize,
    /// Coupled pairs of chip qubits, each once, smaller number first.
    pub links: Vec<(usize, usize)>,
    /// The drawing place of each chip qubit, x and y in 0..=1.
    pub positions: Vec<(f64, f64)>,
    /// One per circuit qubit: `q0`, or `q0 alice` with a `DEFINE` name.
    pub names: Vec<String>,
    /// The chip qubit of each circuit qubit at the start.
    pub mapping: Vec<usize>,
    /// `yours`, `suggested` or `mixed`.
    pub how: String,
    pub swaps: usize,
    /// Gates on two or more qubits (a block body counts once).
    pub two_qubit_gates: usize,
    pub depth_before: usize,
    pub depth_after: usize,
    pub steps: Vec<MapStep>,
    /// The `MAP` line that gives this mapping.
    pub map_line: String,
    pub notes: Vec<String>,
    /// `swaps` or `depth`: what the router kept small.
    pub minimize: String,
    /// No routing with the gates in this order needs fewer SWAPs (for a full `MAP`: none
    /// from that start).
    pub exact: bool,
    /// The SWAPs made on each link, in the order of `links`; they add up to `swaps`.
    pub link_swaps: Vec<usize>,
    /// Filled only when [`MapOptions::compare`] asks for it.
    pub compare: Vec<CompareRow>,
    /// With `NOISE SWAP` or `LINK` lines: the chance of an error after a SWAP on each link, in
    /// the order of `links`; empty without them.
    pub link_noise: Vec<f64>,
    /// With those lines: the chance that no SWAP goes wrong (a block's body counted once).
    pub no_swap_error: Option<f64>,
}

/// One router's result on the same circuit and chip (`cliq map --compare`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CompareRow {
    /// `walk` (CLIQ's first router), `look-ahead` or `exact`.
    pub router: String,
    pub swaps: usize,
    pub depth: usize,
    /// No routing needs fewer SWAPs.
    pub exact: bool,
    /// This is the routing the rest of the [`Mapping`] shows.
    pub used: bool,
    /// The chip qubit of each circuit qubit at this router's start.
    pub mapping: Vec<usize>,
    /// The SWAPs on each link, in the order of `links`.
    pub link_swaps: Vec<usize>,
}

/// What a mapping can be asked besides `chip` and `map`.
#[derive(Clone, Copy, Debug, Default)]
pub struct MapOptions {
    pub minimize: Minimize,
    pub compare: bool,
}

/// Places the circuit `src` on its chip: `chip` and `map` (as after `CHIP` and `MAP`) win over
/// the file's lines. Without `map` or a `MAP` line CLIQ suggests one.
pub fn mapping<'a>(
    src: impl Into<Program<'a>>,
    chip: Option<&str>,
    map: Option<&str>,
) -> Result<Mapping, String> {
    mapping_with(src, chip, map, MapOptions::default())
}

/// [`mapping`] with what to keep small, and the comparison of the routers.
pub fn mapping_with<'a>(
    src: impl Into<Program<'a>>,
    chip: Option<&str>,
    map: Option<&str>,
    options: MapOptions,
) -> Result<Mapping, String> {
    super::route::mapping(src.into(), chip, map, options.minimize, options.compare)
}

/// `Mapping` as JSON, with the field names above; pairs are 2-element arrays.
pub fn mapping_json(m: &Mapping) -> String {
    super::route::json(m)
}

/// `mapped_qasm` as OpenQASM 3.0 (`v3`) or 2.0, with the warnings, like `cliq_to_qasm`.
pub fn cliq_to_mapped_qasm<'a>(
    src: impl Into<Program<'a>>,
    chip: Option<&str>,
    map: Option<&str>,
    v3: bool,
) -> Result<(String, Vec<String>), String> {
    cliq_to_mapped_qasm_with(src, chip, map, v3, Minimize::default())
}

/// [`cliq_to_mapped_qasm`] with what the router keeps small.
pub fn cliq_to_mapped_qasm_with<'a>(
    src: impl Into<Program<'a>>,
    chip: Option<&str>,
    map: Option<&str>,
    v3: bool,
    minimize: Minimize,
) -> Result<(String, Vec<String>), String> {
    super::route::mapped_qasm(src.into(), chip, map, v3, minimize)
}

/// OpenQASM 3.0 on the chip's qubits, the routing SWAPs included.
pub fn mapped_qasm<'a>(
    src: impl Into<Program<'a>>,
    chip: Option<&str>,
    map: Option<&str>,
) -> Result<String, String> {
    cliq_to_mapped_qasm(src, chip, map, true).map(|(text, _)| text)
}

/// A gate on qubits the chip does not join ([`routed`]).
pub struct OffLink {
    /// The line of the source.
    pub line: usize,
    pub gate: String,
    pub qubits: Vec<usize>,
}

/// A circuit that is already on chip qubits, checked against the chip (`cliq map --routed`).
pub struct RoutedReport {
    pub chip: String,
    pub chip_qubits: usize,
    /// The chip qubits some gate or measurement acts on, in order.
    pub qubits_used: Vec<usize>,
    /// Gates on two or more qubits.
    pub two_qubit_gates: usize,
    /// `SWAP` gates.
    pub swaps: usize,
    pub depth: usize,
    pub off_link: Vec<OffLink>,
    /// Whether every gate is on joined qubits.
    pub ok: bool,
}

/// Checks `src`, whose qubit numbers are the chip's (for example Qiskit-transpiled OpenQASM),
/// against `chip`: a shape, a bundled chip or a chip file, as after `--chip`.
pub fn routed<'a>(src: impl Into<Program<'a>>, chip: &str) -> Result<RoutedReport, String> {
    super::route::routed_report(src.into(), chip)
}

/// [`RoutedReport`] as `cliq map --routed --json` prints it.
pub fn routed_json(r: &RoutedReport) -> String {
    super::route::routed_json(r)
}

/// The chips `CHIP` takes: `(name or pattern, description)`.
pub fn chips() -> Vec<(String, String)> {
    super::route::chips()
}

/// The circuit `src` as a diagram shows it, as JSON (ADR-071): `{"ok":true,"columns":[..],..}`
/// or `{"ok":false,"error":..,"line":..}`.
pub fn diagram(src: &str) -> String {
    super::diagram::describe(src).to_string_compact()
}

/// One diagram edit of `src`. `edit` is JSON such as
/// `{"op":"insert","gate":"H","targets":[0]}`; the answer holds the new text, or why not.
pub fn diagram_edit(src: &str, edit: &str) -> String {
    match super::json::Json::parse(edit) {
        Ok(e) => super::diagram::edit(src, &e),
        Err(e) => super::json::Json::obj([
            ("ok", super::json::Json::Bool(false)),
            (
                "error",
                super::json::Json::s(format!("the edit is not JSON: {e}")),
            ),
        ]),
    }
    .to_string_compact()
}

/// `src` cut to its first `steps` diagram steps (to run up to there), as JSON:
/// `{"ok":true,"text":..}` or `{"ok":false,"error":..}`.
pub fn diagram_prefix(src: &str, steps: usize) -> String {
    super::diagram::prefix(src, steps).to_string_compact()
}

/// The gates the diagram offers, as JSON.
pub fn diagram_palette() -> String {
    super::diagram::palette().to_string_compact()
}

/// The crate version.
pub fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}
