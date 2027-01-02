//! The command-line tools around a circuit (ADR-056, ADR-057): opening OpenQASM files,
//! converting between CLIQ and OpenQASM, machine-readable results with `--json`, and
//! expectation values with `--expect`.
//!
//! They only start when one of their flags (or a `.qasm` file) is on the command line, so
//! `cliq <file.cliq> [--vqe]` behaves exactly as before.

use std::ffi::OsString;
use std::fmt::Write as _;
use std::io::Write as _;
use std::process::ExitCode;

use super::backend;
use super::json::Json;
use super::mitigate;
use super::{
    Circuit, JavaRandom, Outcomes, RED, Records, Register, Rng, Session, Shots, State, YELLOW,
    density, observe, paint, qasm, registers_text, report_parse_failure, route, session, tally,
    unflagged_parameters,
};

const FLAGS: [&str; 28] = [
    "--mitigate",
    "--approximate",
    "--minimize",
    "--chip",
    "--map",
    "--mapped",
    "--backend",
    "--bond-dim",
    "--cutoff",
    "--density",
    "--qasm",
    "--to-qasm",
    "--to-qasm2",
    "--to-cliq",
    "--json",
    "--expect",
    "--shots",
    "--seed",
    "--qubits",
    "--memory",
    "--no-state",
    "--noise",
    "--legacy-seed",
    "--bit-order",
    "--qiskit-order",
    "--help",
    "-h",
    "--version",
];

const USAGE: &str = "\
Usage: cliq <file.cliq | file.qasm> [options]

  (no option)      open the circuit in the interactive cliq> prompt
  --vqe            run a circuit with '@' parameters in VQE mode
  --optimizer N    with --vqe: bfgs (default), lbfgs, cobyla or spsa
  --init zero      with --vqe: start the first run at all zeros
  --qasm           read the file as OpenQASM 2.0/3.0 (automatic for .qasm files)
  --to-qasm        print the circuit as OpenQASM 3.0
  --to-qasm2       print the circuit as OpenQASM 2.0
  --to-cliq        print an OpenQASM file as CLIQ source
  --noise FILE     add the noise rates of a noise file (lines such as DEP CNOT = 0.02)
  --chip SHAPE     the chip (a shape or a chip file) instead of a CHIP line (see cliq map);
                   with --json or --expect, --chip, --map and --minimize need
                   NOISE SWAP, LINK, T1, T2 or IDLE lines (else nothing changes)
  --map PAIRS      where they sit, \"0->2,1->0\", instead of a MAP line
  --minimize M     what the router keeps small on the chip: swaps (default) or depth
  --mapped         with --to-qasm: on the chip's qubits, the routing SWAPs included
  --json           run the circuit and print the results as JSON
  --expect OBS     print the expectation value of a Pauli sum, for example
                   --expect 'Z0 Z1 + 0.5*X0' or --expect 'ZZ' (repeatable; with
                   --json, added to the JSON)
  --shots N        with --json: also sample N shots and report the counts
  --qubits LIST    with --json: also report the distribution over these qubits,
                   for example --qubits 0,2
  --memory         with --json and --shots: also list every shot's bitstring
  --no-state       with --json: leave out the state vector and the probabilities
                   (2^n numbers each), for example when only --expect, --shots
                   or --qubits are wanted
  --density        with --json or --expect: evolve the density matrix instead of
                   sampling one run, so noise is exact (up to 13 qubits); the
                   JSON then has density_matrix and purity in place of statevector
  --mitigate HOW   with --expect (or --vqe): take noise back out of the values, HOW
                   being readout (invert the readout errors), zne (zero-noise
                   extrapolation by gate folding) or readout,zne; each value comes
                   with its shot error (--shots N, default 4096; up to 13 qubits)
  --approximate    with --backend stabilizer: where T2 is longer than T1, apply
                   relaxation as Pauli errors (an approximation, and labelled so)
  --backend B      statevector (default), stabilizer (Clifford circuits, thousands
                   of qubits) or mps (matrix product state, low entanglement, many
                   qubits); with --json or --expect. Both take NOISE, except
                   that stabilizer refuses DAMP and KRAUS channels
  --bond-dim N     with --backend mps: keep at most N singular values per cut
                   (default 1024)
  --cutoff X       with --backend mps: also drop singular values while the
                   discarded weight stays below X (default 1e-16)
  --seed N         seed every random choice (measurements, noise, shots); the
                   JSON always reports the seed it used
  --legacy-seed    a noisy circuit draws from the seed as CLIQ 2.6.0 and earlier did
  --bit-order O    q0-left (default) or q0-right (Qiskit's order, also
                   --qiskit-order): bitstrings, state vector and compact
                   Pauli strings such as 'ZI'
  --version        print the version

Without --seed, CLIQ_SEED is used, and without that a fresh seed.

Other commands:
  cliq map FILE           the circuit on its chip: mapping and SWAPs (cliq map --help)
  cliq noise FILE         ideal against noisy, and what hurts most (cliq noise --help)
  cliq draw FILE [width]  the circuit as a picture (up to 1024 qubits)
  cliq check FILE         grade a guide-book exercise (cliq check --list)
  cliq ansatz uccsd|qaoa  print a UCCSD or QAOA circuit to run with --vqe
  cliq hamiltonian --openfermion FILE | --maxcut EDGES
                          print a Hamiltonian from OpenFermion text or a MaxCut graph
  cliq lsp                language server for editors (stdio)
  cliq run FILE --device ibm:ibm_fez   run on real hardware (IBM, IonQ, Braket): cliq hardware
  cliq tokens|stats|explain FILE       the lexer's tokens, circuit statistics, a plain-words walk-through
  cliq estimate FILE      simulator memory and time, hardware time and cost (estimates)
  cliq devices | jobs | doctor         devices a provider offers, submitted jobs, install check

Environment: CLIQ_SEED, CLIQ_THREADS, CLIQ_COLOR, CLIQ_DRAW_WIDTH, CLIQ_FUSION, CLIQ_NO_SIMD.
";

fn flag_name(a: &OsString) -> String {
    let s = a.to_string_lossy();
    s.split_once('=')
        .map_or(s.to_string(), |(k, _)| k.to_string())
}

/// Whether the command line asks for one of these tools.
pub(super) fn wanted(args: &[OsString]) -> bool {
    args.iter().any(|a| {
        let s = a.to_string_lossy();
        FLAGS.contains(&flag_name(a).as_str())
            || (!s.starts_with('-') && s.to_ascii_lowercase().ends_with(".qasm"))
    })
}

fn error(msg: &str) -> ExitCode {
    let _ = writeln!(
        std::io::stderr().lock(),
        "{}",
        paint(RED, &format!("Error: {}", super::limits::visible(msg)))
    );
    ExitCode::from(1)
}

#[derive(Default)]
struct Opts {
    file: Option<String>,
    qasm: bool,
    vqe: bool,
    out: Vec<&'static str>,
    expect: Vec<String>,
    shots: Option<usize>,
    seed: Option<u64>,
    qubits: Option<Vec<usize>>,
    memory: bool,
    no_state: bool,
    density: bool,
    backend: Option<backend::Kind>,
    bond_dim: Option<usize>,
    cutoff: Option<f64>,
    qiskit: bool,
    bit_order_set: bool,
    chip: Option<String>,
    map: Option<String>,
    mapped: bool,
    minimize: Option<route::Minimize>,
    noise: Option<String>,
    legacy_seed: bool,
    mitigate: Option<mitigate::Method>,
    approximate: bool,
}

fn parse_args(args: &[OsString]) -> Result<Opts, String> {
    let mut o = Opts::default();
    let mut it = args
        .iter()
        .map(|a| a.to_string_lossy().into_owned())
        .peekable();
    while let Some(a) = it.next() {
        let (key, inline) = match a.split_once('=') {
            Some((k, v)) if k.starts_with("--") => (k.to_string(), Some(v.to_string())),
            _ => (a.clone(), None),
        };
        let mut value = |name: &str| -> Result<String, String> {
            inline
                .clone()
                .or_else(|| it.next())
                .ok_or_else(|| match name {
                    "--expect" => {
                        "--expect needs an observable, for example --expect 'Z0 Z1'".to_string()
                    }
                    "--qubits" => {
                        "--qubits needs a list of qubits, for example --qubits 0,2".to_string()
                    }
                    "--bit-order" => "--bit-order needs q0-left or q0-right".to_string(),
                    _ => format!("{name} needs a number, for example {name} 1000"),
                })
        };
        match key.as_str() {
            "--qasm" => o.qasm = true,
            "--vqe" => o.vqe = true,
            "--skip-config" => {}
            "--to-qasm" => o.out.push("--to-qasm"),
            "--to-qasm2" => o.out.push("--to-qasm2"),
            "--to-cliq" => o.out.push("--to-cliq"),
            "--json" => o.out.push("--json"),
            "--qiskit-order" => {
                o.qiskit = true;
                o.bit_order_set = true;
            }
            "--bit-order" => {
                let v = value("--bit-order")?;
                o.qiskit = match v.to_ascii_lowercase().as_str() {
                    "q0-left" | "cliq" => false,
                    "q0-right" | "qiskit" => true,
                    _ => {
                        return Err(format!(
                            "--bit-order is q0-left (qubit 0 leftmost, CLIQ's order) or q0-right (Qiskit's order), not '{v}'"
                        ));
                    }
                };
                o.bit_order_set = true;
            }
            "--expect" => o.expect.push(value("--expect")?),
            "--memory" => o.memory = true,
            "--mapped" => o.mapped = true,
            "--minimize" => {
                let v = inline
                    .clone()
                    .or_else(|| it.next())
                    .ok_or("--minimize needs swaps or depth")?;
                o.minimize = Some(route::Minimize::parse(&v)?);
            }
            "--chip" | "--map" => {
                let v = inline
                    .clone()
                    .or_else(|| it.next())
                    .ok_or_else(|| format!("{key} needs a value (see cliq map --help)"))?;
                if key == "--chip" {
                    o.chip = Some(v);
                } else {
                    o.map = Some(v);
                }
            }
            "--no-state" => o.no_state = true,
            "--legacy-seed" => o.legacy_seed = true,
            "--noise" => {
                let v = inline
                    .clone()
                    .or_else(|| it.next())
                    .ok_or("--noise needs a file, for example --noise device.noise")?;
                o.noise = Some(v);
            }
            "--density" => o.density = true,
            "--approximate" => o.approximate = true,
            "--mitigate" => {
                let v = inline
                    .clone()
                    .or_else(|| it.next())
                    .ok_or("--mitigate needs readout, zne or readout,zne")?;
                o.mitigate = Some(mitigate::Method::parse(&v)?);
            }
            "--backend" => {
                let v = inline
                    .clone()
                    .or_else(|| it.next())
                    .ok_or("--backend needs statevector, stabilizer or mps")?;
                o.backend = match v.to_ascii_lowercase().as_str() {
                    "statevector" | "sv" => None,
                    "stabilizer" | "clifford" => Some(backend::Kind::Stabilizer),
                    "mps" => Some(backend::Kind::Mps),
                    _ => {
                        return Err(format!(
                            "--backend is statevector, stabilizer or mps, not '{v}'"
                        ));
                    }
                };
            }
            "--bond-dim" => {
                let v = value("--bond-dim")?;
                o.bond_dim = Some(v.parse().ok().filter(|&n: &usize| n > 0).ok_or_else(|| {
                    format!("--bond-dim needs a positive whole number, not '{v}'")
                })?);
            }
            "--cutoff" => {
                let v = value("--cutoff")?;
                o.cutoff = Some(v.parse().ok().filter(|x: &f64| (0.0..1.0).contains(x)).ok_or_else(|| {
                    format!("--cutoff needs a number from 0 up to 1 (a discarded weight), not '{v}'")
                })?);
            }
            "--qubits" => {
                let v = value("--qubits")?;
                let list: Option<Vec<usize>> = v
                    .trim_matches(['[', ']'])
                    .split(|c: char| c == ',' || c.is_whitespace())
                    .filter(|t| !t.is_empty())
                    .map(|t| t.parse().ok())
                    .collect();
                match list {
                    Some(l) if !l.is_empty() => o.qubits = Some(l),
                    _ => {
                        return Err(format!(
                            "--qubits needs qubit numbers separated by commas, for example --qubits 0,2, not '{v}'"
                        ));
                    }
                }
            }
            "--shots" => {
                let v = value("--shots")?;
                o.shots =
                    Some(v.parse().ok().filter(|&n: &usize| n > 0).ok_or_else(|| {
                        format!("--shots needs a positive whole number, not '{v}'")
                    })?);
            }
            "--seed" => {
                let v = value("--seed")?;
                o.seed = Some(
                    v.parse()
                        .map_err(|_| format!("--seed needs a whole number, not '{v}'"))?,
                );
            }
            k if k.starts_with('-') && k.len() > 1 => {
                return Err(format!("Unknown option '{a}' (see cliq --help)"));
            }
            _ => {
                if let Some(first) = &o.file {
                    return Err(format!("Two circuit files given: '{first}' and '{a}'"));
                }
                o.file = Some(a);
            }
        }
    }
    Ok(o)
}

pub(super) fn run(args: &[OsString], vqe: super::vqe::Options) -> ExitCode {
    if args.iter().any(|a| a == "--help" || a == "-h") {
        print!("{USAGE}");
        return ExitCode::SUCCESS;
    }
    if args.iter().any(|a| a == "--version") {
        println!("cliq {}", env!("CARGO_PKG_VERSION"));
        return ExitCode::SUCCESS;
    }
    let o = match parse_args(args) {
        Ok(o) => o,
        Err(e) => return error(&e),
    };
    let Some(file) = o.file.clone() else {
        let _ = write!(std::io::stderr().lock(), "{USAGE}");
        return ExitCode::from(1);
    };
    if o.out.len() > 1 {
        return error(&format!(
            "{} and {} cannot be used together",
            o.out[0], o.out[1]
        ));
    }
    let out = o.out.first().copied();
    let expect = !o.expect.is_empty();
    if o.noise.is_some()
        && let Some(conv) = out.filter(|&f| f != "--json")
    {
        return error(&format!(
            "--noise and {conv} cannot be used together: noise is not part of a converted circuit"
        ));
    }
    if let Some(conv) = out.filter(|&f| f != "--json")
        && expect
    {
        return error(&format!("--expect and {conv} cannot be used together"));
    }
    if o.vqe && o.shots.is_some() {
        return error(
            "--vqe asks for the number of shots itself ('Number of shots:'): leave --shots out",
        );
    }
    if out != Some("--json") {
        for (set, name) in [
            (o.shots.is_some() && o.mitigate.is_none(), "--shots"),
            (o.qubits.is_some(), "--qubits"),
            (o.memory, "--memory"),
            (o.no_state, "--no-state"),
        ] {
            if set {
                return error(&format!("{name} only goes with --json"));
            }
        }
        if !expect {
            for (set, name) in [
                (o.density, "--density"),
                (o.seed.is_some(), "--seed"),
                (o.legacy_seed, "--legacy-seed"),
                (o.bit_order_set, "--bit-order"),
            ] {
                if set {
                    return error(&format!("{name} only goes with --json or --expect"));
                }
            }
        }
    }
    if o.approximate && o.backend != Some(backend::Kind::Stabilizer) {
        return error("--approximate goes with --backend stabilizer");
    }
    if o.mitigate.is_some() {
        if !expect && !o.vqe {
            return error("--mitigate corrects expectation values: add --expect OBS (or --vqe)");
        }
        if o.backend.is_some() {
            return error(
                "--mitigate uses the density matrix: it does not go with --backend stabilizer or mps",
            );
        }
    }
    let ask = route::Ask {
        chip: o.chip.clone(),
        map: o.map.clone().map(route::Pins::Text),
        minimize: o.minimize.unwrap_or_default(),
    };
    let to_qasm = matches!(out, Some("--to-qasm" | "--to-qasm2"));
    if o.mapped && !to_qasm {
        return error("--mapped goes with --to-qasm or --to-qasm2");
    }
    // a run is changed by the chip only under some NOISE lines, known once the file is read
    let placing = (ask.any() || o.minimize.is_some()) && !o.mapped;
    if placing && out.is_some() && out != Some("--json") {
        return error(route::NO_EFFECT);
    }
    if o.memory && o.shots.is_none() {
        return error("--memory lists the shots: add --shots N");
    }
    if o.backend.is_none() {
        for (set, name) in [
            (o.bond_dim.is_some(), "--bond-dim"),
            (o.cutoff.is_some(), "--cutoff"),
        ] {
            if set {
                return error(&format!("{name} only goes with --backend mps"));
            }
        }
    } else {
        if out != Some("--json") && !expect {
            return error("--backend stabilizer and mps print results with --json or --expect");
        }
        if o.density {
            return error("--density needs the state vector backend");
        }
        if o.backend == Some(backend::Kind::Stabilizer) {
            for (set, name) in [
                (o.bond_dim.is_some(), "--bond-dim"),
                (o.cutoff.is_some(), "--cutoff"),
            ] {
                if set {
                    return error(&format!("{name} only goes with --backend mps"));
                }
            }
        }
        // these circuits may be wider than 24 qubits and name qubits past 999
        super::WIDE.with(|w| w.set(true));
    }
    let is_qasm = o.qasm || file.to_ascii_lowercase().ends_with(".qasm");
    if o.vqe
        && (is_qasm
            || out.is_some()
            || expect
            || o.backend.is_some()
            || o.density
            || ask.any()
            || o.minimize.is_some())
    {
        return error(
            "--vqe runs a .cliq file with '@' parameters: it takes --noise, --mitigate, --optimizer and --init, and no other options",
        );
    }
    let path = std::path::Path::new(&file);
    let _folder = route::Folder::of(path);
    let abs_path = super::absolute_path(&file);
    if !path.exists() {
        return error(&format!("File not found: {abs_path}"));
    }
    let text = match std::fs::read(path) {
        Ok(b) => String::from_utf8_lossy(&b).into_owned(),
        Err(e) => return error(&format!("Error reading circuit file: {e}")),
    };
    let src = match super::Source::new(text, is_qasm) {
        Ok(s) => s,
        Err(e) => return error(&e),
    };
    if out == Some("--to-cliq") {
        if !is_qasm {
            return error(
                "--to-cliq converts OpenQASM; this file is already CLIQ (use --qasm if it is OpenQASM)",
            );
        }
        print!("{}", src.text);
        return ExitCode::SUCCESS;
    }
    let _files = super::noise::Files {
        extra: o.noise.clone(),
        ..super::noise::Files::beside(path)
    }
    .enter();
    if o.vqe {
        let options = super::vqe::Options {
            mitigate: o.mitigate,
            ..vqe
        };
        return super::vqe::run(&src.text, &mut super::StdinLines::new(), options);
    }
    if out.is_none() && !expect {
        return session(src, &abs_path, is_qasm, ask);
    }
    if unflagged_parameters(&src.text) {
        return error(
            "The circuit has '@' parameters: they are VQE knobs with no value yet. Run it with --vqe, then write the angles in.",
        );
    }
    // a chip rewrite may be wider than the simulator holds: nothing is simulated
    if o.mapped {
        super::WIDE.with(|w| w.set(true));
    }
    let Some(circuit) = route::outside(&ask, || src.parse()) else {
        return report_parse_failure();
    };
    // lines CLIQ skipped ("Unrecognized syntax"): the prompt says so, and so must a one-shot run
    if !circuit.warnings.is_empty() {
        let _ = std::io::stderr()
            .lock()
            .write_all(circuit.warnings.as_bytes());
    }
    // under NOISE SWAP, LINK, T1, T2 or IDLE the simulators run the circuit routed on its chip
    let runs = out == Some("--json") || (out.is_none() && expect);
    let circuit = if !runs {
        circuit
    } else if placing && circuit.design.noise.is_empty() && !circuit.noise.timed {
        return error(route::NO_EFFECT);
    } else {
        match route::with_swap_noise(circuit, &ask) {
            Ok(c) => {
                for note in super::chip_noise::notes(&c) {
                    let _ = writeln!(std::io::stderr().lock(), "{note}");
                }
                c
            }
            Err(e) => return error(&e),
        }
    };
    match out {
        Some(flag @ ("--to-qasm" | "--to-qasm2")) => {
            let v3 = flag == "--to-qasm";
            let exported = if o.mapped {
                route::qasm_of(&circuit, &ask, v3)
            } else {
                qasm::export(&circuit, v3)
            };
            match exported {
                Ok((text, warnings)) => {
                    let mut e = std::io::stderr().lock();
                    for w in warnings {
                        let _ = writeln!(e, "{}", paint(YELLOW, &format!("Warning: {w}")));
                    }
                    print!("{text}");
                    ExitCode::SUCCESS
                }
                Err(e) => error(&e),
            }
        }
        _ => {
            if let Some(q) = o
                .qubits
                .as_ref()
                .and_then(|l| l.iter().find(|&&q| q >= circuit.qubits).map(|&q| (q, l)))
            {
                return error(&format!(
                    "--qubits names qubit {} but the circuit has {} (0..{})",
                    q.0,
                    circuit.qubits,
                    circuit.qubits - 1
                ));
            }
            if let Some(l) = &o.qubits
                && let Some(q) = l.iter().enumerate().find(|(i, q)| l[..*i].contains(q))
            {
                return error(&format!("--qubits names qubit {} twice", q.1));
            }
            let opts = JsonOpts {
                density: o.density,
                shots: o.shots,
                seed: o.seed.unwrap_or_else(default_seed),
                qiskit: o.qiskit,
                expect: &o.expect,
                qubits: o.qubits.as_deref(),
                memory: o.memory,
                state: !o.no_state,
                legacy_seed: o.legacy_seed,
                mitigate: o.mitigate,
                approximate: o.approximate,
                progress: true,
            };
            if let Some(kind) = o.backend {
                let lim = backend::default_limits(o.bond_dim, o.cutoff);
                return match backend::run(&circuit, kind, lim, &opts, out == Some("--json")) {
                    Ok(t) => {
                        print!("{t}");
                        ExitCode::SUCCESS
                    }
                    Err(e) => error(&e),
                };
            }
            if let Some(method) = opts.mitigate
                && out != Some("--json")
            {
                return match mitigated(&circuit, &opts, method) {
                    Ok((text, _)) => {
                        print!("{text}");
                        ExitCode::SUCCESS
                    }
                    Err(e) => error(&e),
                };
            }
            if opts.density {
                let rho = match density::run(&circuit) {
                    Ok(r) => r,
                    Err(e) => return error(&e),
                };
                if out == Some("--json") {
                    return match density_json(&circuit, &rho.amps, &opts) {
                        Ok(j) => {
                            print!("{j}");
                            ExitCode::SUCCESS
                        }
                        Err(e) => error(&e),
                    };
                }
                let mut text = String::new();
                for obs in &o.expect {
                    match observe::expectation_rho(obs, &rho.amps, circuit.qubits, o.qiskit) {
                        Ok(e) => text.push_str(&observe::describe(obs, &e)),
                        Err(e) => return error(&e),
                    }
                }
                print!("{text}");
                return ExitCode::SUCCESS;
            }
            if out == Some("--json") {
                match json_with(&circuit, &opts) {
                    Ok(j) => {
                        print!("{j}");
                        ExitCode::SUCCESS
                    }
                    Err(e) => error(&e),
                }
            } else {
                let s = final_run(&circuit, opts.seed, opts.legacy_seed);
                let mut text = String::new();
                for obs in &o.expect {
                    match observe::expectation(obs, &s.state.amps, circuit.qubits, o.qiskit) {
                        Ok(e) => text.push_str(&observe::describe(obs, &e)),
                        Err(e) => return error(&e),
                    }
                }
                print!("{text}");
                ExitCode::SUCCESS
            }
        }
    }
}

/// The seed in `CLIQ_SEED`, if it is set to a whole number.
pub(super) fn env_seed() -> Option<u64> {
    std::env::var("CLIQ_SEED").ok()?.parse().ok()
}

/// The generators of a noisy run with `seed`: measurements and noise (ADR-074).
pub(super) fn noisy_generators(seed: u64) -> (Rng, JavaRandom) {
    (Rng(splitmix(!seed) | 1), JavaRandom::new(splitmix(seed)))
}

/// `CLIQ_SEED` when set, or else a fresh seed (kept below 2^48 so every JSON reader keeps it
/// exact).
pub(super) fn default_seed() -> u64 {
    env_seed().unwrap_or_else(|| {
        let t = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(1, |d| d.as_nanos() as u64);
        splitmix(t ^ (u64::from(std::process::id()) << 32)) & ((1 << 48) - 1)
    })
}

pub(super) fn splitmix(x: u64) -> u64 {
    let mut z = x.wrapping_add(0x9e37_79b9_7f4a_7c15);
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}

/// What `--json` reports beyond the state.
pub(super) struct JsonOpts<'a> {
    pub shots: Option<usize>,
    pub seed: u64,
    pub qiskit: bool,
    pub expect: &'a [String],
    pub qubits: Option<&'a [usize]>,
    pub memory: bool,
    /// Write the state vector and the probabilities (off with `--no-state`).
    pub state: bool,
    /// `--density`: evolve the density matrix (`density.rs`).
    pub density: bool,
    /// `--legacy-seed`: a noisy run draws from the seed as it did up to 2.6.0.
    pub legacy_seed: bool,
    /// `--mitigate`: also measure the observables and take noise back out (`mitigate.rs`).
    pub mitigate: Option<mitigate::Method>,
    /// `--approximate`: the stabilizer backend may apply relaxation as Pauli errors.
    pub approximate: bool,
    /// Say on stderr how long a long run will take (the command).
    pub progress: bool,
}

/// The mitigated observables of `o`: the text of `--expect` and the value of `--json`.
fn mitigated(
    circuit: &Circuit,
    o: &JsonOpts,
    method: mitigate::Method,
) -> Result<(String, Json), String> {
    let n = circuit.qubits;
    let shots = o.shots.unwrap_or(mitigate::DEFAULT_SHOTS);
    let terms = o
        .expect
        .iter()
        .map(|obs| mitigate::terms(obs, n, o.qiskit))
        .collect::<Result<Vec<_>, _>>()?;
    let found = mitigate::estimate(circuit, &terms, method, shots, o.seed, o.progress)?;
    let text = o
        .expect
        .iter()
        .zip(&found)
        .map(|(obs, e)| mitigate::describe(obs, e, method, shots, o.seed))
        .collect();
    Ok((text, mitigate::json(o.expect, &found, method, shots)))
}

/// Puts `"mitigation"` into the finished JSON document `j`.
fn push_mitigation(j: &mut String, circuit: &Circuit, o: &JsonOpts) -> Result<(), String> {
    let Some(method) = o.mitigate else {
        return Ok(());
    };
    if o.expect.is_empty() {
        return Err("mitigation corrects expectation values: give an observable".into());
    }
    let (_, value) = mitigated(circuit, o, method)?;
    j.truncate(j.trim_end().trim_end_matches('}').trim_end().len());
    j.push_str(",\n  \"mitigation\": ");
    value.write(j);
    j.push_str("\n}\n");
    Ok(())
}

/// A session for `circuit` with every generator seeded from `seed`, run once from |0...0>
/// (with its measurements and noise).
pub(super) fn final_run(circuit: &Circuit, seed: u64, legacy_seed: bool) -> Session<'_> {
    let n = circuit.qubits;
    // The first numbers of these generators hardly depend on a small seed (every seed below
    // 1000 starts `JavaRandom` near 0.73, so a 30% error never happened, and `Rng` takes 2
    // and 3 for the same seed): a noisy run mixes the seed first (ADR-074). Without noise the
    // seed means what it always has.
    let (rng, noise_rng) = if circuit.noise.any() && !legacy_seed {
        noisy_generators(seed)
    } else {
        (Rng(seed | 1), JavaRandom::new(seed))
    };
    let mut s = Session {
        circuit,
        state: State::zero(n),
        step: 0,
        history: std::collections::VecDeque::new(),
        out: String::new(),
        rng,
        java_rng: JavaRandom::new(seed),
        noise_rng,
        meas: Outcomes::default(),
        passes: 0,
        err: String::new(),
        closed: false,
        shot_seed: splitmix(seed) | 1,
        quiet: true,
        replay: None,
        clock: None,
        dry: false,
        hit: false,
    };
    // from 14 qubits (where Qiskit Aer starts fusing too) the gates run fused
    s.fused_run(FUSE_FROM);
    while s.step < s.total() {
        s.step_forward();
    }
    s
}

/// Smallest circuit the one-shot run fuses.
const FUSE_FROM: usize = 14;

/// `jnum(x)` appended to `j` without an intermediate String (the state vector has 2^n of them).
fn push_jnum(j: &mut String, x: f64) {
    let x = if x == 0.0 { 0.0 } else { x };
    let _ = write!(j, "{x:?}");
}

/// `x` as a JSON number (shortest text that reads back as the same f64).
pub(super) fn jnum(x: f64) -> String {
    let x = if x == 0.0 { 0.0 } else { x };
    let s = format!("{x:?}");
    s
}

/// How often each of `n` qubits was 0 and 1 in the sampled basis states.
fn per_qubit(samples: &[usize], n: usize) -> Vec<[usize; 2]> {
    let mut per_qubit = vec![[0usize; 2]; n];
    for idx in samples {
        for (q, slot) in per_qubit.iter_mut().enumerate() {
            slot[(idx >> (n - 1 - q)) & 1] += 1;
        }
    }
    per_qubit
}

/// What `--json` says of the shots: how many, the counts and (with `--memory`) every shot, and
/// the per-qubit counts. `text` writes a shot's bits in CLIQ's order. For an OpenQASM program
/// with results the bits are its own, and `registers` says so (ADR-067).
pub(super) fn push_shots<T: Copy + Eq + std::hash::Hash>(
    j: &mut String,
    o: &JsonOpts,
    registers: &[Register],
    shots: impl ExactSizeIterator<Item = T> + Clone,
    text: impl Fn(T) -> String,
    per_qubit: &[[usize; 2]],
) {
    let shown = |shot: T| {
        let s = text(shot);
        if o.qiskit {
            s.chars().rev().collect()
        } else {
            s
        }
    };
    let _ = write!(j, ",\n  \"shots\": {}", shots.len());
    if !registers.is_empty() {
        let r: Vec<String> = registers
            .iter()
            .map(|r| format!("{{\"name\": {}, \"size\": {}}}", jstr(&r.name), r.size))
            .collect();
        let _ = write!(j, ",\n  \"registers\": [{}]", r.join(", "));
    }
    // millions of shots give few different texts: count first, then write them
    let mut counts = std::collections::BTreeMap::new();
    for (shot, c) in tally(shots.clone()) {
        *counts.entry(shown(shot)).or_insert(0) += c;
    }
    let c: Vec<String> = counts
        .iter()
        .map(|(b, c)| format!("\"{b}\": {c}"))
        .collect();
    let pq: Vec<String> = per_qubit
        .iter()
        .map(|[a, b]| format!("[{a}, {b}]"))
        .collect();
    let _ = write!(
        j,
        ",\n  \"counts\": {{{}}},\n  \"marginal_counts\": [{}]",
        c.join(", "),
        pq.join(", ")
    );
    if o.memory {
        j.push_str(",\n  \"memory\": [");
        for (i, shot) in shots.enumerate() {
            let _ = write!(j, "{}\"{}\"", if i > 0 { ", " } else { "" }, shown(shot));
        }
        j.push(']');
    }
}

/// `push_shots` for the bits of an OpenQASM program.
pub(super) fn push_records(
    j: &mut String,
    o: &JsonOpts,
    registers: &[Register],
    records: &Records,
    per_qubit: &[[usize; 2]],
) {
    let texts = records.texts();
    let text = |i: usize| texts[i].to_string();
    push_shots(
        j,
        o,
        registers,
        records.shots.iter().copied(),
        text,
        per_qubit,
    );
}

/// The index of the same basis state with its bits reversed (Qiskit's order).
fn reverse_bits(i: usize, n: usize) -> usize {
    if n == 0 {
        0
    } else {
        i.reverse_bits() >> (usize::BITS as usize - n)
    }
}

/// A JSON string literal.
pub(super) fn jstr(s: &str) -> String {
    let mut o = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            '\n' => o.push_str("\\n"),
            '\t' => o.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                let _ = write!(o, "\\u{:04x}", c as u32);
            }
            c => o.push(c),
        }
    }
    o.push('"');
    o
}

/// Runs the circuit once from |0...0> (with its measurements and noise), then samples
/// `shots` fresh runs, and writes what it found as JSON.
pub(super) fn json_with(circuit: &Circuit, o: &JsonOpts) -> Result<String, String> {
    let n = circuit.qubits;
    let qiskit = o.qiskit;
    let mut s = final_run(circuit, o.seed, o.legacy_seed);
    // the shots run on their own and give the final state back untouched
    let shots = o.shots.map(|k| s.shot_samples(k));
    let amps = &s.state.amps;
    let expectations = o
        .expect
        .iter()
        .map(|obs| observe::expectation(obs, amps, n, qiskit).map(|e| (obs, e)))
        .collect::<Result<Vec<_>, _>>()?;
    let measured = s.meas.measured();

    let order = |i: usize| if qiskit { reverse_bits(i, n) } else { i };
    // A bitstring of `width` bits for `idx`, turned around in Qiskit's order.
    let bits = |idx: usize, width: usize| -> String {
        let b = format!("{idx:0width$b}");
        if qiskit { b.chars().rev().collect() } else { b }
    };
    let mut j = String::from("{\n");
    let _ = writeln!(j, "  \"cliq_version\": \"{}\",", env!("CARGO_PKG_VERSION"));
    let _ = writeln!(j, "  \"qubits\": {n},");
    let _ = writeln!(
        j,
        "  \"bit_order\": \"{}\",",
        if qiskit { "qiskit" } else { "q0_leftmost" }
    );
    let _ = writeln!(j, "  \"seed\": {},", o.seed);
    if o.state {
        // written straight into the document: no list of strings the size of the state
        // (`order` is its own inverse, so entry i of the output is amplitude order(i))
        j.push_str("  \"statevector\": [");
        for i in 0..amps.len() {
            let a = amps[order(i)];
            j.push_str(if i == 0 { "[" } else { ", [" });
            push_jnum(&mut j, a.re);
            j.push_str(", ");
            push_jnum(&mut j, a.im);
            j.push(']');
        }
        j.push_str("],\n  \"probabilities\": [");
        for i in 0..amps.len() {
            let a = amps[order(i)];
            if i > 0 {
                j.push_str(", ");
            }
            push_jnum(&mut j, a.re * a.re + a.im * a.im);
        }
        j.push_str("],\n");
    }
    let marg: Vec<String> = observe::marginals(amps, n)
        .iter()
        .map(|[p0, p1]| format!("[{}, {}]", jnum(*p0), jnum(*p1)))
        .collect();
    let _ = writeln!(j, "  \"marginals\": [{}],", marg.join(", "));
    let m: Vec<String> = measured
        .iter()
        .map(|(q, v)| format!("\"{q}\": {v}"))
        .collect();
    let _ = write!(j, "  \"measured\": {{{}}}", m.join(", "));
    if !expectations.is_empty() {
        let items: Vec<String> = expectations
            .iter()
            .map(|(obs, e)| {
                let terms: Vec<String> = e
                    .terms
                    .iter()
                    .map(|t| {
                        format!(
                            "{{\"pauli\": {}, \"coeff\": {}, \"value\": {}}}",
                            jstr(&t.label),
                            jnum(t.coeff),
                            jnum(t.value)
                        )
                    })
                    .collect();
                format!(
                    "    {{\"observable\": {}, \"value\": {}, \"terms\": [{}]}}",
                    jstr(obs.trim()),
                    jnum(e.value),
                    terms.join(", ")
                )
            })
            .collect();
        let _ = write!(j, ",\n  \"expectations\": [\n{}\n  ]", items.join(",\n"));
    }
    if let Some(qs) = o.qubits {
        let k = qs.len();
        let mut p = vec![0.0f64; 1 << k];
        for (i, a) in amps.iter().enumerate() {
            p[observe::sub_index(i, n, qs)] += a.mag2();
        }
        let mut ordered = vec![0.0f64; 1 << k];
        for (i, v) in p.iter().enumerate() {
            ordered[if qiskit { reverse_bits(i, k) } else { i }] = *v;
        }
        let ps: Vec<String> = ordered.iter().map(|v| jnum(*v)).collect();
        let ql: Vec<String> = qs.iter().map(usize::to_string).collect();
        let _ = write!(
            j,
            ",\n  \"subset\": {{\n    \"qubits\": [{}],\n    \"probabilities\": [{}]",
            ql.join(", "),
            ps.join(", ")
        );
        if let Some(Shots { samples, .. }) = &shots {
            let mut c = std::collections::BTreeMap::new();
            for &idx in samples {
                *c.entry(bits(observe::sub_index(idx, n, qs), k))
                    .or_insert(0usize) += 1;
            }
            let c: Vec<String> = c.iter().map(|(b, c)| format!("\"{b}\": {c}")).collect();
            let _ = write!(j, ",\n    \"counts\": {{{}}}", c.join(", "));
        }
        j.push_str("\n  }");
    }
    if let Some(shots) = shots {
        let per_qubit = per_qubit(&shots.samples, n);
        let registers = &circuit.registers;
        if registers.is_empty() {
            let text = |i| format!("{i:0n$b}");
            push_shots(
                &mut j,
                o,
                registers,
                shots.samples.iter().copied(),
                text,
                &per_qubit,
            );
        } else {
            push_records(&mut j, o, registers, &shots.records, &per_qubit);
        }
    }
    j.push_str("\n}\n");
    push_mitigation(&mut j, circuit, o)?;
    Ok(j)
}

/// `--json --density`: the density matrix the circuit ends in, with its noise as exact
/// channels (`density.rs`), and what follows from it.
pub(super) fn density_json(
    circuit: &Circuit,
    rho: &[super::C],
    o: &JsonOpts,
) -> Result<String, String> {
    let n = circuit.qubits;
    let qiskit = o.qiskit;
    let dim = 1usize << n;
    let order = |i: usize| if qiskit { reverse_bits(i, n) } else { i };
    let bits = |idx: usize, width: usize| -> String {
        let b = format!("{idx:0width$b}");
        if qiskit { b.chars().rev().collect() } else { b }
    };
    let probs = density::probabilities(rho, n);
    let readout = density::with_readout_error(&probs, n, |q| circuit.readout(q, 0));
    let expectations = o
        .expect
        .iter()
        .map(|obs| observe::expectation_rho(obs, rho, n, qiskit).map(|e| (obs, e)))
        .collect::<Result<Vec<_>, _>>()?;
    let mut j = String::from("{\n");
    let _ = writeln!(j, "  \"cliq_version\": \"{}\",", env!("CARGO_PKG_VERSION"));
    let _ = writeln!(j, "  \"mode\": \"density\",");
    let _ = writeln!(j, "  \"qubits\": {n},");
    let _ = writeln!(
        j,
        "  \"bit_order\": \"{}\",",
        if qiskit { "qiskit" } else { "q0_leftmost" }
    );
    let _ = writeln!(j, "  \"seed\": {},", o.seed);
    if o.state {
        j.push_str("  \"density_matrix\": [");
        for r in 0..dim {
            j.push_str(if r == 0 { "[" } else { ",\n    [" });
            for c in 0..dim {
                let a = rho[(order(r) << n) | order(c)];
                j.push_str(if c == 0 { "[" } else { ", [" });
                push_jnum(&mut j, a.re);
                j.push_str(", ");
                push_jnum(&mut j, a.im);
                j.push(']');
            }
            j.push(']');
        }
        j.push_str("],\n  \"probabilities\": [");
        for i in 0..dim {
            if i > 0 {
                j.push_str(", ");
            }
            push_jnum(&mut j, probs[order(i)]);
        }
        j.push_str("],\n");
        if circuit.has_readout_error() {
            j.push_str("  \"readout_probabilities\": [");
            for i in 0..dim {
                if i > 0 {
                    j.push_str(", ");
                }
                push_jnum(&mut j, readout[order(i)]);
            }
            j.push_str("],\n");
        }
    }
    let trace: f64 = probs.iter().sum();
    let _ = writeln!(j, "  \"trace\": {},", jnum(trace));
    let _ = writeln!(j, "  \"purity\": {},", jnum(density::purity(rho)));
    let mut marg = vec![[0.0f64; 2]; n];
    for (i, p) in probs.iter().enumerate() {
        for (q, slot) in marg.iter_mut().enumerate() {
            slot[(i >> (n - 1 - q)) & 1] += p;
        }
    }
    let marg: Vec<String> = marg
        .iter()
        .map(|[p0, p1]| format!("[{}, {}]", jnum(*p0), jnum(*p1)))
        .collect();
    let _ = write!(j, "  \"marginals\": [{}]", marg.join(", "));
    if !expectations.is_empty() {
        let items: Vec<String> = expectations
            .iter()
            .map(|(obs, e)| {
                let terms: Vec<String> = e
                    .terms
                    .iter()
                    .map(|t| {
                        format!(
                            "{{\"pauli\": {}, \"coeff\": {}, \"value\": {}}}",
                            jstr(&t.label),
                            jnum(t.coeff),
                            jnum(t.value)
                        )
                    })
                    .collect();
                format!(
                    "    {{\"observable\": {}, \"value\": {}, \"terms\": [{}]}}",
                    jstr(obs.trim()),
                    jnum(e.value),
                    terms.join(", ")
                )
            })
            .collect();
        let _ = write!(j, ",\n  \"expectations\": [\n{}\n  ]", items.join(",\n"));
    }
    // shots are drawn from what the readout reports
    let samples: Option<Vec<usize>> = o.shots.map(|k| {
        let mut rng = Rng(splitmix(o.seed) | 1);
        let total: f64 = readout.iter().sum();
        (0..k)
            .map(|_| {
                let r = rng.next_f64() * total;
                let mut acc = 0.0;
                for (i, p) in readout.iter().enumerate() {
                    acc += p;
                    if r < acc {
                        return i;
                    }
                }
                dim - 1
            })
            .collect()
    });
    if let Some(qs) = o.qubits {
        let k = qs.len();
        let mut p = vec![0.0f64; 1 << k];
        for (i, v) in probs.iter().enumerate() {
            p[observe::sub_index(i, n, qs)] += v;
        }
        let mut ordered = vec![0.0f64; 1 << k];
        for (i, v) in p.iter().enumerate() {
            ordered[if qiskit { reverse_bits(i, k) } else { i }] = *v;
        }
        let ps: Vec<String> = ordered.iter().map(|v| jnum(*v)).collect();
        let ql: Vec<String> = qs.iter().map(usize::to_string).collect();
        let _ = write!(
            j,
            ",\n  \"subset\": {{\n    \"qubits\": [{}],\n    \"probabilities\": [{}]",
            ql.join(", "),
            ps.join(", ")
        );
        if let Some(samples) = &samples {
            let mut c = std::collections::BTreeMap::new();
            for &idx in samples {
                *c.entry(bits(observe::sub_index(idx, n, qs), k))
                    .or_insert(0usize) += 1;
            }
            let c: Vec<String> = c.iter().map(|(b, c)| format!("\"{b}\": {c}")).collect();
            let _ = write!(j, ",\n    \"counts\": {{{}}}", c.join(", "));
        }
        j.push_str("\n  }");
    }
    if let Some(samples) = &samples {
        let registers = &circuit.registers;
        let from = density::end_bits(circuit)?;
        let text = |i: usize| {
            if registers.is_empty() {
                return format!("{i:0n$b}");
            }
            let bit = |q: &Option<usize>| q.map_or(0, |q| (i >> (n - 1 - q) & 1) as u8);
            let bits: Vec<u8> = from.iter().map(bit).collect();
            registers_text(registers, &bits)
        };
        let per_qubit = per_qubit(samples, n);
        push_shots(
            &mut j,
            o,
            registers,
            samples.iter().copied(),
            text,
            &per_qubit,
        );
    }
    j.push_str("\n}\n");
    push_mitigation(&mut j, circuit, o)?;
    Ok(j)
}
