//! The command-line tools around a circuit (ADR-056): opening OpenQASM files, converting
//! between CLIQ and OpenQASM, and machine-readable results with `--json`.
//!
//! They only start when one of their flags (or a `.qasm` file) is on the command line, so
//! `cliq <file.cliq> [--vqe]` behaves exactly as before.

use std::ffi::OsString;
use std::fmt::Write as _;
use std::io::Write as _;
use std::process::ExitCode;

use super::{
    Circuit, JavaRandom, Outcomes, RED, Rng, Session, State, YELLOW, paint, parse_circuit, qasm,
    report_parse_failure, session, unflagged_parameters,
};

const FLAGS: [&str; 11] = [
    "--qasm",
    "--to-qasm",
    "--to-qasm2",
    "--to-cliq",
    "--json",
    "--shots",
    "--seed",
    "--qiskit-order",
    "--help",
    "-h",
    "--version",
];

const USAGE: &str = "\
Usage: cliq <file.cliq | file.qasm> [options]

  (no option)      open the circuit in the interactive cliq> prompt
  --vqe            run a circuit with '@' parameters in VQE mode
  --qasm           read the file as OpenQASM 2.0/3.0 (automatic for .qasm files)
  --to-qasm        print the circuit as OpenQASM 3.0
  --to-qasm2       print the circuit as OpenQASM 2.0
  --to-cliq        print an OpenQASM file as CLIQ source
  --json           run the circuit and print the results as JSON
  --shots N        with --json: also sample N shots and report the counts
  --seed N         with --json: seed the measurements and shots
  --qiskit-order   with --json: order bits as Qiskit does (qubit 0 rightmost)
  --version        print the version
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
        paint(RED, &format!("Error: {msg}"))
    );
    ExitCode::from(1)
}

#[derive(Default)]
struct Opts {
    file: Option<String>,
    qasm: bool,
    vqe: bool,
    out: Vec<&'static str>,
    shots: Option<usize>,
    seed: Option<u64>,
    qiskit: bool,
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
                .ok_or_else(|| format!("{name} needs a number, for example {name} 1000"))
        };
        match key.as_str() {
            "--qasm" => o.qasm = true,
            "--vqe" => o.vqe = true,
            "--skip-config" => {}
            "--to-qasm" => o.out.push("--to-qasm"),
            "--to-qasm2" => o.out.push("--to-qasm2"),
            "--to-cliq" => o.out.push("--to-cliq"),
            "--json" => o.out.push("--json"),
            "--qiskit-order" => o.qiskit = true,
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

pub(super) fn run(args: &[OsString]) -> ExitCode {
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
    if out != Some("--json") {
        for (set, name) in [
            (o.shots.is_some(), "--shots"),
            (o.seed.is_some(), "--seed"),
            (o.qiskit, "--qiskit-order"),
        ] {
            if set {
                return error(&format!("{name} only goes with --json"));
            }
        }
    }
    let is_qasm = o.qasm || file.to_ascii_lowercase().ends_with(".qasm");
    if o.vqe {
        return error(
            "--vqe runs a .cliq file with '@' parameters on its own; it does not combine with OpenQASM or the conversion options",
        );
    }
    let path = std::path::Path::new(&file);
    let abs_path = if file.starts_with('/') {
        file.clone()
    } else {
        let cwd = std::env::current_dir().unwrap_or_default();
        format!("{}/{file}", cwd.display())
    };
    if !path.exists() {
        return error(&format!("File not found: {abs_path}"));
    }
    let text = match std::fs::read(path) {
        Ok(b) => String::from_utf8_lossy(&b).into_owned(),
        Err(e) => return error(&format!("Error reading circuit file: {e}")),
    };
    let src = if is_qasm {
        match qasm::to_cliq(&text) {
            Ok(s) => s,
            Err(e) => return error(&e),
        }
    } else {
        text
    };
    if out == Some("--to-cliq") {
        if !is_qasm {
            return error(
                "--to-cliq converts OpenQASM; this file is already CLIQ (use --qasm if it is OpenQASM)",
            );
        }
        print!("{src}");
        return ExitCode::SUCCESS;
    }
    if out.is_none() {
        return session(&src, &abs_path, is_qasm);
    }
    if unflagged_parameters(&src) {
        return error(
            "The circuit has '@' parameters: they are VQE knobs with no value yet. Run it with --vqe, then write the angles in.",
        );
    }
    let Some(circuit) = parse_circuit(&src) else {
        return report_parse_failure();
    };
    match out {
        Some(flag @ ("--to-qasm" | "--to-qasm2")) => {
            match qasm::export(&circuit, flag == "--to-qasm") {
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
            print!("{}", json(&circuit, o.shots, o.seed, o.qiskit));
            ExitCode::SUCCESS
        }
    }
}

/// `x` as a JSON number (shortest text that reads back as the same f64).
fn jnum(x: f64) -> String {
    let x = if x == 0.0 { 0.0 } else { x };
    let s = format!("{x:?}");
    s
}

/// The index of the same basis state with its bits reversed (Qiskit's order).
fn reverse_bits(i: usize, n: usize) -> usize {
    if n == 0 {
        0
    } else {
        i.reverse_bits() >> (usize::BITS as usize - n)
    }
}

/// Runs the circuit once from |0...0> (with its measurements and noise), then samples
/// `shots` fresh runs, and writes what it found as JSON.
pub(super) fn json(
    circuit: &Circuit,
    shots: Option<usize>,
    seed: Option<u64>,
    qiskit: bool,
) -> String {
    let n = circuit.qubits;
    let mut s = Session {
        circuit,
        state: State::zero(n),
        step: 0,
        history: Vec::new(),
        out: String::new(),
        rng: seed.map_or_else(Rng::new, |v| Rng(v | 1)),
        java_rng: JavaRandom::new(42),
        noise_rng: JavaRandom::new(42),
        meas: Outcomes::new(),
        while_iters: std::collections::HashMap::new(),
        jumps: Vec::new(),
        err: String::new(),
    };
    while s.step < s.total() {
        s.step_forward();
        s.history.clear();
        s.out.clear();
    }
    let amps = s.state.amps.clone();
    let mut measured: Vec<(usize, u8)> = s.meas.iter().map(|(&q, &v)| (q, v)).collect();
    measured.sort_unstable();
    let counts = shots.map(|k| s.shot_counts(k));

    let order = |i: usize| if qiskit { reverse_bits(i, n) } else { i };
    let mut sv = vec![(0.0, 0.0); amps.len()];
    for (i, a) in amps.iter().enumerate() {
        sv[order(i)] = (a.re, a.im);
    }
    let mut j = String::from("{\n");
    let _ = writeln!(j, "  \"cliq_version\": \"{}\",", env!("CARGO_PKG_VERSION"));
    let _ = writeln!(j, "  \"qubits\": {n},");
    let _ = writeln!(
        j,
        "  \"bit_order\": \"{}\",",
        if qiskit { "qiskit" } else { "q0_leftmost" }
    );
    let _ = writeln!(
        j,
        "  \"seed\": {},",
        seed.map_or("null".to_string(), |v| v.to_string())
    );
    let cells: Vec<String> = sv
        .iter()
        .map(|(re, im)| format!("[{}, {}]", jnum(*re), jnum(*im)))
        .collect();
    let _ = writeln!(j, "  \"statevector\": [{}],", cells.join(", "));
    let probs: Vec<String> = sv.iter().map(|(re, im)| jnum(re * re + im * im)).collect();
    let _ = writeln!(j, "  \"probabilities\": [{}],", probs.join(", "));
    let m: Vec<String> = measured
        .iter()
        .map(|(q, v)| format!("\"{q}\": {v}"))
        .collect();
    let _ = write!(j, "  \"measured\": {{{}}}", m.join(", "));
    if let (Some(k), Some((keys, cnt))) = (shots, counts) {
        let mut pairs: Vec<(String, usize)> = keys
            .iter()
            .zip(&cnt)
            .map(|(b, &c)| {
                let b = if qiskit {
                    b.chars().rev().collect()
                } else {
                    b.clone()
                };
                (b, c)
            })
            .collect();
        pairs.sort();
        let c: Vec<String> = pairs.iter().map(|(b, c)| format!("\"{b}\": {c}")).collect();
        let _ = write!(
            j,
            ",\n  \"shots\": {k},\n  \"counts\": {{{}}}",
            c.join(", ")
        );
    }
    j.push_str("\n}\n");
    j
}
