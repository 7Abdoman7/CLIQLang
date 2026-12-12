//! The plain-data interface the Python package (`python/` at the repository root) is built
//! on. Every call takes CLIQ source text, parses it and runs it on the calling thread, so the
//! parser's thread-local state never leaks between calls. Results are the same as
//! `cliq --json` and `cliq --expect` give for the same source and seed.

use super::{
    C, PARSE_ERROR, PARSE_WARNINGS, VQE_MODE, observe, parse_circuit, qasm, tools, unflagged_parameters,
    unreadable_line,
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

fn lines(text: &str) -> Vec<String> {
    plain(text)
        .lines()
        .map(str::trim_end)
        .filter(|l| !l.is_empty())
        .map(String::from)
        .collect()
}

/// Parses `src`; the error is the message `cliq` would print.
pub(super) fn parse(src: &str) -> Result<(super::Circuit, Vec<String>), String> {
    PARSE_WARNINGS.with(|w| w.borrow_mut().clear());
    let _ = PARSE_ERROR.with(|e| e.borrow_mut().take());
    if unflagged_parameters(src) {
        return Err(
            "The circuit has '@' parameters: they are VQE knobs with no value yet. Write the angles in before running it."
                .into(),
        );
    }
    let circuit = parse_circuit(src);
    let warnings = PARSE_WARNINGS.with(|w| std::mem::take(&mut *w.borrow_mut()));
    match circuit {
        Some(c) => Ok((c, lines(&warnings))),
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

/// The number of qubits of the circuit `src`.
pub fn qubits(src: &str) -> Result<usize, String> {
    parse(src).map(|(c, _)| c.qubits)
}

/// Runs `src` once from |0...0> with every random choice seeded from `seed`, then samples
/// `shots` fresh runs when asked, as `cliq --json --seed SEED --shots SHOTS` does. Compact
/// Pauli strings in `expect` (`ZI`) are read with qubit 0 last when `q0_right` is set.
pub fn simulate(
    src: &str,
    seed: u64,
    shots: Option<usize>,
    expect: &[String],
    q0_right: bool,
) -> Result<Run, String> {
    let (circuit, warnings) = parse(src)?;
    let n = circuit.qubits;
    let mut s = tools::final_run(&circuit, seed);
    let expectations = expect
        .iter()
        .map(|obs| observe::expectation(obs, &s.state.amps, n, q0_right).map(convert))
        .collect::<Result<Vec<_>, _>>()?;
    let mut measured: Vec<(usize, u8)> = s.meas.iter().map(|(&q, &v)| (q, v)).collect();
    measured.sort_unstable();
    let samples = shots.filter(|&k| k > 0).map(|k| s.shot_samples(k).2);
    Ok(Run {
        qubits: n,
        seed,
        statevector: s.state.amps.iter().map(|a| (a.re, a.im)).collect(),
        measured,
        samples,
        expectations,
        warnings,
    })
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

/// The circuit `src` as OpenQASM 3.0 (`v3`) or 2.0, with the export's warnings.
pub fn cliq_to_qasm(src: &str, v3: bool) -> Result<(String, Vec<String>), String> {
    let (circuit, _) = parse(src)?;
    qasm::export(&circuit, v3)
}

/// What the parser says about `src`: the error that stops it (if any) and its warnings,
/// as plain text. `@` knobs are fine here (they are the VQE circuit's parameters).
pub fn diagnose(src: &str) -> (Option<String>, Vec<String>) {
    PARSE_WARNINGS.with(|w| w.borrow_mut().clear());
    let _ = PARSE_ERROR.with(|e| e.borrow_mut().take());
    // `@` knobs only parse in VQE mode
    let knobs = src.contains('@');
    if knobs {
        VQE_MODE.with(|m| m.set(true));
    }
    let circuit = parse_circuit(src);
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

/// The crate version.
pub fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}
