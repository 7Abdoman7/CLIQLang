//! Helper commands that look at a circuit or the installation without running anything on
//! hardware: `tokens`, `stats`, `estimate`, `explain` and `doctor`.

use std::collections::BTreeMap;
use std::process::ExitCode;

use super::super::json::Json;
use super::super::{BOLD, CYAN, GREEN, RED, YELLOW};
use super::cmd::{self, Opts, error, load, paint, parse_opts};
use super::config::{self, Provider};
use super::io::{eprintln, println};
use super::lower::{self, HOp, M};
use super::{Origin, Spec, price};
use crate::native::Circuit;

pub const USAGE: &str = "\
Helper commands:
  cliq tokens FILE [--json]     the lexer's view of a circuit: every token with its line,
                                column and kind
  cliq stats FILE [--json]      qubits, gate counts by name, depth, measurements, whether it
                                is a Clifford circuit
  cliq estimate FILE [--shots N] [--device D] [--sim-only] [--online] [--json]
                                simulator memory and time on this machine for each backend,
                                and hardware run time and cost per provider; every figure is
                                an estimate, and --online asks the providers for their own
                                (IonQ's estimate, IBM's queue length)
  cliq explain FILE             the circuit in words, one step at a time
  cliq doctor [--online]        check the installation, curl and the credentials
";

pub const COMMANDS: [&str; 5] = ["tokens", "stats", "estimate", "explain", "doctor"];

pub fn run(sub: &str, args: &[String]) -> ExitCode {
    let o = match parse_opts(args) {
        Ok(o) => o,
        Err(e) => return error(&e),
    };
    if sub == "doctor" {
        return doctor(&o);
    }
    let Some(file) = o.file.clone() else {
        return error(&format!("give a circuit file: cliq {sub} FILE"));
    };
    if sub == "tokens" {
        return match std::fs::read(&file) {
            Ok(b) => tokens(&String::from_utf8_lossy(&b), &file, o.json),
            Err(e) => error(&format!("cannot read {file}: {e}")),
        };
    }
    let (circuit, warnings) = match load(&file, o.qasm) {
        Ok(c) => c,
        Err(e) => return error(&e),
    };
    for w in &warnings {
        eprintln!("{}", paint(YELLOW, w));
    }
    match sub {
        "stats" => stats(&circuit, &file, o.json),
        "estimate" => estimate(&circuit, &file, &o),
        _ => explain(&circuit, &file),
    }
}

// ---- tokens -------------------------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq)]
pub struct Token {
    pub line: usize,
    pub col: usize,
    pub kind: &'static str,
    pub text: String,
}

const KEYWORDS: &[&str] = &[
    "DEFINE", "MACRO", "ORACLE", "MATRIX", "NOISE", "MEASURE", "BREAK", "CONTINUE", "end",
    "endmacro", "for", "endfor", "if", "elif", "else", "endif", "while", "endwhile", "with",
    "range", "in",
];

fn is_gate_name(w: &str) -> bool {
    let u = w.to_ascii_uppercase();
    matches!(
        u.as_str(),
        "H" | "X"
            | "Y"
            | "Z"
            | "S"
            | "T"
            | "I"
            | "U"
            | "V"
            | "SWAP"
            | "RX"
            | "RY"
            | "RZ"
            | "PH"
            | "RPH"
            | "P"
            | "CX"
            | "CNOT"
            | "CZ"
            | "CCX"
            | "TOFFOLI"
    ) || super::super::gates::fixed(w).is_some()
        || super::super::gates::arity(w).is_some()
}

/// Splits CLIQ source into tokens: comments (`#`), words, numbers and symbols. A word is a
/// keyword, a gate name, or a plain name (a macro, a `DEFINE`d constant, a variable).
pub fn lex(src: &str) -> Vec<Token> {
    let mut out = Vec::new();
    for (ln, raw) in src.lines().enumerate() {
        let line = ln + 1;
        let chars: Vec<char> = raw.chars().collect();
        let mut i = 0;
        while i < chars.len() {
            let c = chars[i];
            if c.is_whitespace() {
                i += 1;
                continue;
            }
            let col = i + 1;
            if c == '#' {
                let text: String = chars[i..].iter().collect();
                out.push(Token {
                    line,
                    col,
                    kind: "comment",
                    text: text.trim_end().to_string(),
                });
                break;
            }
            if c.is_ascii_digit()
                || (c == '.' && chars.get(i + 1).is_some_and(|d| d.is_ascii_digit()))
            {
                let start = i;
                while i < chars.len()
                    && (chars[i].is_ascii_digit()
                        || chars[i] == '.'
                        || ((chars[i] == 'e' || chars[i] == 'E')
                            && chars
                                .get(i + 1)
                                .is_some_and(|d| d.is_ascii_digit() || *d == '-' || *d == '+')))
                {
                    if (chars[i] == 'e' || chars[i] == 'E')
                        && chars.get(i + 1).is_some_and(|d| *d == '-' || *d == '+')
                    {
                        i += 1;
                    }
                    i += 1;
                }
                out.push(Token {
                    line,
                    col,
                    kind: "number",
                    text: chars[start..i].iter().collect(),
                });
                continue;
            }
            if c.is_alphabetic() || c == '_' {
                let start = i;
                while i < chars.len() && (chars[i].is_alphanumeric() || chars[i] == '_') {
                    i += 1;
                }
                let w: String = chars[start..i].iter().collect();
                let first_on_line = out.last().is_none_or(|t| t.line != line);
                let kind = if KEYWORDS.contains(&w.as_str()) {
                    "keyword"
                } else if w == "pi" || w == "sqrt" || w == "sin" || w == "cos" || w == "exp" {
                    "constant"
                } else if first_on_line && is_gate_name(&w) {
                    "gate"
                } else if is_gate_name(&w) && chars.get(i) == Some(&'(') {
                    "gate"
                } else {
                    "name"
                };
                out.push(Token {
                    line,
                    col,
                    kind,
                    text: w,
                });
                continue;
            }
            // two-character operators
            let two: String = chars[i..chars.len().min(i + 2)].iter().collect();
            if ["==", "!=", "<=", ">=", "&&", "||", "**"].contains(&two.as_str()) {
                out.push(Token {
                    line,
                    col,
                    kind: "operator",
                    text: two,
                });
                i += 2;
                continue;
            }
            let kind = match c {
                '[' | ']' | '(' | ')' | ',' | ':' | '{' | '}' => "punctuation",
                '@' => "parameter",
                _ => "operator",
            };
            out.push(Token {
                line,
                col,
                kind,
                text: c.to_string(),
            });
            i += 1;
        }
    }
    out
}

fn tokens(src: &str, file: &str, json: bool) -> ExitCode {
    let toks = lex(src);
    if json {
        let arr = Json::Arr(
            toks.iter()
                .map(|t| {
                    Json::obj([
                        ("line", Json::n(t.line)),
                        ("column", Json::n(t.col)),
                        ("kind", Json::s(t.kind)),
                        ("text", Json::s(t.text.clone())),
                    ])
                })
                .collect(),
        );
        println!(
            "{}",
            Json::obj([("file", Json::s(file)), ("tokens", arr)]).to_string_compact()
        );
        return ExitCode::SUCCESS;
    }
    println!(
        "{}",
        paint(
            BOLD,
            &format!("{:>5}:{:<4} {:<12} {}", "line", "col", "kind", "text")
        )
    );
    for t in &toks {
        println!("{:>5}:{:<4} {:<12} {}", t.line, t.col, t.kind, t.text);
    }
    let mut kinds: BTreeMap<&str, usize> = BTreeMap::new();
    for t in &toks {
        *kinds.entry(t.kind).or_insert(0) += 1;
    }
    let summary: Vec<String> = kinds.iter().map(|(k, n)| format!("{n} {k}")).collect();
    println!();
    println!("{} tokens: {}", toks.len(), summary.join(", "));
    ExitCode::SUCCESS
}

// ---- stats --------------------------------------------------------------------------------------------

pub struct Stats {
    pub qubits: usize,
    pub ops: usize,
    pub by_gate: BTreeMap<String, usize>,
    pub one_qubit: usize,
    pub two_qubit: usize,
    pub multi: usize,
    pub controlled: usize,
    pub measures: usize,
    pub depth: usize,
    pub blocks: usize,
    pub noise: bool,
    pub clifford: Option<bool>,
    pub t_gates: usize,
    pub idle: Vec<usize>,
}

fn is_clifford_1q(m: &M) -> bool {
    use lower::{cis, dagger, eye, hadamard, mm, same_up_to_phase};
    let _ = (cis, eye, hadamard);
    let paulis = [lower::pauli_x(), pauli_y(), lower::pauli_z()];
    // U P U† must be a Pauli (up to sign) for X and Z
    let d = dagger(m);
    [&paulis[0], &paulis[2]].iter().all(|p| {
        let conj = mm(&mm(m, p), &d);
        paulis.iter().any(|q| {
            same_up_to_phase(&conj, q) && {
                // the phase must be +-1, not a complex phase
                let k = (0..2)
                    .flat_map(|i| (0..2).map(move |j| (i, j)))
                    .find(|&(i, j)| q[i][j].mag2() > 0.5)
                    .unwrap();
                let r = conj[k.0][k.1].mul(q[k.0][k.1].conj());
                r.im.abs() < 1e-7
            }
        })
    })
}

fn pauli_y() -> M {
    lower::named("y", &[]).unwrap()
}

pub fn stats_of(c: &Circuit) -> Stats {
    let mut s = Stats {
        qubits: c.qubits,
        ops: 0,
        by_gate: BTreeMap::new(),
        one_qubit: 0,
        two_qubit: 0,
        multi: 0,
        controlled: 0,
        measures: 0,
        depth: 0,
        blocks: 0,
        noise: c.noise.any(),
        clifford: None,
        t_gates: 0,
        idle: Vec::new(),
    };
    let mut level = vec![0usize; c.qubits.max(1)];
    let mut touched = vec![false; c.qubits.max(1)];
    for op in &c.ops {
        if op.info.is_some() {
            continue;
        }
        s.ops += 1;
        if op.cond.is_some() {
            s.blocks += 1;
            continue;
        }
        let qs: Vec<usize> = op.controls.iter().chain(&op.targets).copied().collect();
        for &q in &qs {
            if q < touched.len() {
                touched[q] = true;
            }
        }
        if op.measure {
            s.measures += op.targets.len();
            *s.by_gate.entry("MEASURE".to_string()).or_insert(0) += op.targets.len();
            for &q in &op.targets {
                if q < level.len() {
                    level[q] += 1;
                }
            }
            continue;
        }
        let name = op.gate.split('(').next().unwrap_or(&op.gate).to_string();
        let each = op.targets.len().max(1);
        *s.by_gate.entry(name.clone()).or_insert(0) += each;
        if name == "T" || name == "Tdg" {
            s.t_gates += each;
        }
        if !op.controls.is_empty() {
            s.controlled += each;
        }
        match qs.len() {
            0 | 1 => s.one_qubit += each,
            2 => s.two_qubit += each,
            _ => s.multi += each,
        }
        let d = qs
            .iter()
            .filter(|&&q| q < level.len())
            .map(|&q| level[q])
            .max()
            .unwrap_or(0)
            + 1;
        for &q in &qs {
            if q < level.len() {
                level[q] = d;
            }
        }
    }
    s.depth = level.iter().copied().max().unwrap_or(0);
    s.idle = (0..c.qubits).filter(|&q| !touched[q]).collect();
    s.clifford = lower::lower(c).ok().map(|l| {
        l.ops.iter().all(|o| match o {
            HOp::G1(_, m) => is_clifford_1q(m),
            _ => true,
        })
    });
    s
}

fn stats(c: &Circuit, file: &str, json: bool) -> ExitCode {
    let s = stats_of(c);
    if json {
        let by = Json::Obj(
            s.by_gate
                .iter()
                .map(|(k, v)| (k.clone(), Json::n(*v)))
                .collect(),
        );
        println!(
            "{}",
            Json::obj([
                ("file", Json::s(file)),
                ("qubits", Json::n(s.qubits)),
                ("program_lines", Json::n(s.ops)),
                ("gates", Json::n(s.one_qubit + s.two_qubit + s.multi)),
                ("gates_by_name", by),
                ("one_qubit_gates", Json::n(s.one_qubit)),
                ("two_qubit_gates", Json::n(s.two_qubit)),
                ("three_or_more_qubit_gates", Json::n(s.multi)),
                ("controlled_gates", Json::n(s.controlled)),
                ("measurements", Json::n(s.measures)),
                ("conditional_blocks", Json::n(s.blocks)),
                ("depth", Json::n(s.depth)),
                ("t_gates", Json::n(s.t_gates)),
                ("noise", Json::Bool(s.noise)),
                ("clifford", s.clifford.map_or(Json::Null, Json::Bool)),
                (
                    "idle_qubits",
                    Json::Arr(s.idle.iter().map(|&q| Json::n(q)).collect())
                ),
            ])
            .to_string_compact()
        );
        return ExitCode::SUCCESS;
    }
    println!("{}", paint(CYAN, file));
    println!("  qubits:        {}", s.qubits);
    println!(
        "  gates:         {} ({} one-qubit, {} two-qubit, {} on three or more qubits; {} controlled)",
        s.one_qubit + s.two_qubit + s.multi,
        s.one_qubit,
        s.two_qubit,
        s.multi,
        s.controlled
    );
    println!("  program lines: {}", s.ops);
    println!("  measurements:  {}", s.measures);
    if s.blocks > 0 {
        println!("  IF/WHILE blocks: {}", s.blocks);
    }
    println!("  depth:         {}", s.depth);
    println!("  T gates:       {}", s.t_gates);
    println!(
        "  Clifford:      {}",
        match s.clifford {
            Some(true) => "yes (the stabilizer backend can run it with thousands of qubits)",
            Some(false) => "no",
            None => "unknown (the circuit has parts that cannot be reduced to gates)",
        }
    );
    println!(
        "  noise:         {}",
        if s.noise {
            "yes (NOISE settings)"
        } else {
            "none"
        }
    );
    if !s.idle.is_empty() {
        println!("  idle qubits:   {:?} (never used by a gate)", s.idle);
    }
    println!("  by name:");
    for (g, n) in &s.by_gate {
        println!("    {g:<10} {n}");
    }
    ExitCode::SUCCESS
}

// ---- estimate -----------------------------------------------------------------------------------------

fn bytes(b: f64) -> String {
    const U: [&str; 6] = ["B", "KB", "MB", "GB", "TB", "PB"];
    let mut v = b;
    let mut i = 0;
    while v >= 1000.0 && i + 1 < U.len() {
        v /= 1000.0;
        i += 1;
    }
    if i == 0 {
        format!("{v:.0} B")
    } else {
        format!("{v:.1} {}", U[i])
    }
}

/// Seconds one operation takes per amplitude on this machine: measured with a short statevector
/// run, unless `CLIQ_ESTIMATE_NS` (nanoseconds) fixes it.
fn seconds_per_op_amplitude() -> f64 {
    if let Some(ns) = std::env::var("CLIQ_ESTIMATE_NS")
        .ok()
        .and_then(|v| v.parse::<f64>().ok())
    {
        return ns * 1e-9;
    }
    let n = 14usize;
    let mut src = String::new();
    for q in 0..n {
        src.push_str(&format!("H [{q}]\n"));
    }
    for q in 0..n - 1 {
        src.push_str(&format!("X [{q}] [{}]\n", q + 1));
    }
    let ops = (2 * n - 1) as f64;
    let mut best = f64::MAX;
    for _ in 0..3 {
        let t = std::time::Instant::now();
        let _ = crate::api::simulate(&src, 1, None, &[], false);
        best = best.min(t.elapsed().as_secs_f64());
    }
    (best / (ops * (1u64 << n) as f64)).max(1e-11)
}

pub struct SimRow {
    pub backend: &'static str,
    pub memory: Option<f64>,
    pub seconds: Option<f64>,
    pub note: String,
}

pub fn simulator_rows(c: &Circuit, s: &Stats, shots: u64) -> Vec<SimRow> {
    let n = c.qubits as f64;
    let amps = 2f64.powf(n);
    let k = seconds_per_op_amplitude();
    let ops = s.ops.max(1) as f64;
    // a circuit that measures or has noise is re-run for every shot
    let reruns = if s.noise || s.measures > 0 || s.blocks > 0 {
        shots as f64
    } else {
        1.0
    };
    let max_sv = super::super::max_qubits_allowed();
    let mut rows = Vec::new();
    rows.push(if c.qubits > max_sv {
        SimRow {
            backend: "statevector",
            memory: Some(amps * 16.0),
            seconds: None,
            note: format!("not possible: the limit is {max_sv} qubits"),
        }
    } else {
        SimRow {
            backend: "statevector",
            memory: Some(amps * 16.0 * 2.0),
            seconds: Some(ops * amps * k * reruns),
            note: if reruns > 1.0 {
                format!("re-run for each of {shots} shots (measurements or noise)")
            } else {
                "one run, then sampling".to_string()
            },
        }
    });
    rows.push(if c.qubits > 13 {
        SimRow {
            backend: "density",
            memory: Some(4f64.powf(n) * 16.0),
            seconds: None,
            note: "not possible: --density takes up to 13 qubits".to_string(),
        }
    } else {
        SimRow {
            backend: "density",
            memory: Some(4f64.powf(n) * 16.0),
            seconds: Some(ops * 4f64.powf(n) * k * 2.0),
            note: "exact noise, no sampling".to_string(),
        }
    });
    rows.push(match s.clifford {
        Some(true) => SimRow {
            backend: "stabilizer",
            memory: Some((2.0 * n + 1.0) * (2.0 * n + 1.0) / 8.0 + 64.0),
            seconds: Some(ops * n * 2e-8 + shots as f64 * n * 5e-8),
            note: "Clifford circuit: cost grows with n^2, not 2^n".to_string(),
        },
        _ => SimRow {
            backend: "stabilizer",
            memory: None,
            seconds: None,
            note: "not possible: the circuit has non-Clifford gates".to_string(),
        },
    });
    let chi = (2f64.powf((n / 2.0).floor())).min(1024.0);
    rows.push(SimRow {
        backend: "mps",
        memory: Some(n * chi * chi * 16.0 * 2.0),
        seconds: Some(ops * chi * chi * chi * 4e-9),
        note: format!(
            "an upper bound at bond dimension {chi:.0}; a lightly entangled circuit needs far less"
        ),
    });
    rows
}

fn representative_devices() -> Vec<(Provider, String)> {
    vec![
        (Provider::Ibm, "ibm_fez".to_string()),
        (Provider::Ionq, "simulator".to_string()),
        (Provider::Ionq, "qpu.forte-1".to_string()),
        (
            Provider::Braket,
            "arn:aws:braket:::device/quantum-simulator/amazon/sv1".to_string(),
        ),
        (
            Provider::Braket,
            "arn:aws:braket:us-east-1::device/qpu/ionq/Forte-1".to_string(),
        ),
        (
            Provider::Braket,
            "arn:aws:braket:us-west-1::device/qpu/rigetti/Cepheus-1-108Q".to_string(),
        ),
    ]
}

fn short(p: Provider, device: &str) -> String {
    if p == Provider::Braket {
        let tail = device.rsplit('/').next().unwrap_or(device);
        format!("braket:{tail}")
    } else {
        format!("{}:{device}", p.id())
    }
}

fn estimate(c: &Circuit, file: &str, o: &Opts) -> ExitCode {
    let s = stats_of(c);
    let shots = o.shots.unwrap_or(1000);
    let sim = simulator_rows(c, &s, shots);
    let devices: Vec<(Provider, String)> = if let Some(d) = &o.device {
        match super::parse_device(d) {
            Ok((p, n)) => vec![(
                p,
                if p == Provider::Braket {
                    super::braket::expand(&n)
                } else {
                    n
                },
            )],
            Err(e) => return error(&e),
        }
    } else {
        representative_devices()
    };
    let mut hw: Vec<(
        Provider,
        String,
        Result<(super::Prepared, price::Estimate), Vec<String>>,
    )> = Vec::new();
    if !o.sim_only() {
        for (p, d) in devices {
            let spec: Spec = super::find_spec(p, &d, o.online);
            let minimize = o
                .minimize
                .unwrap_or_else(crate::native::route::screen_minimize);
            let prep = super::prepare_with(c, p, &d, &spec, shots, None, minimize);
            if prep.ok() {
                let mut e = price::offline(p, &d, shots, &prep.after);
                if o.online && config::missing(p).is_empty() {
                    cmd::enrich(&prep, &mut e);
                }
                hw.push((p, d, Ok((prep, e))));
            } else {
                hw.push((p, d, Err(prep.errors.clone())));
            }
        }
    }
    if o.json {
        let simj = Json::Arr(
            sim.iter()
                .map(|r| {
                    Json::obj([
                        ("backend", Json::s(r.backend)),
                        ("feasible", Json::Bool(r.seconds.is_some())),
                        ("memory_bytes", r.memory.map_or(Json::Null, Json::Num)),
                        ("seconds", r.seconds.map_or(Json::Null, Json::Num)),
                        ("note", Json::s(r.note.clone())),
                    ])
                })
                .collect(),
        );
        let hwj = Json::Arr(
            hw.iter()
                .map(|(p, d, r)| match r {
                    Ok((prep, e)) => Json::obj([
                        ("provider", Json::s(p.id())),
                        ("device", Json::s(d.clone())),
                        ("fits", Json::Bool(true)),
                        ("gates_as_sent", Json::n(prep.after.one + prep.after.two)),
                        ("two_qubit_gates_as_sent", Json::n(prep.after.two)),
                        ("depth_as_sent", Json::n(prep.after.depth)),
                        ("run_seconds", Json::Num(e.run_s)),
                        ("queue_seconds", e.queue_s.map_or(Json::Null, Json::Num)),
                        ("cost_usd", e.cost_usd.map_or(Json::Null, Json::Num)),
                        ("from_provider_api", Json::Bool(e.live)),
                        ("basis", Json::s(e.basis.clone())),
                    ]),
                    Err(errs) => Json::obj([
                        ("provider", Json::s(p.id())),
                        ("device", Json::s(d.clone())),
                        ("fits", Json::Bool(false)),
                        (
                            "errors",
                            Json::Arr(errs.iter().map(|e| Json::s(e.clone())).collect()),
                        ),
                    ]),
                })
                .collect(),
        );
        println!(
            "{}",
            Json::obj([
                ("label", Json::s("estimates, not measurements or quotes")),
                ("file", Json::s(file)),
                ("shots", Json::Num(shots as f64)),
                ("qubits", Json::n(s.qubits)),
                ("operations", Json::n(s.ops)),
                ("depth", Json::n(s.depth)),
                ("simulators", simj),
                ("hardware", hwj),
                ("rates_as_of", Json::s(price::RATES_AS_OF)),
            ])
            .to_string_compact()
        );
        return ExitCode::SUCCESS;
    }
    println!(
        "{}",
        paint(
            CYAN,
            &format!(
                "{file}: {} qubits, {} operations, depth {}, {} shots",
                s.qubits, s.ops, s.depth, shots
            )
        )
    );
    println!();
    println!("{}", paint(BOLD, "Simulators on this machine (estimates)"));
    println!("  {:<12} {:>10} {:>12}  note", "backend", "memory", "time");
    for r in &sim {
        println!(
            "  {:<12} {:>10} {:>12}  {}",
            r.backend,
            r.memory.map_or("-".to_string(), bytes),
            r.seconds.map_or("-".to_string(), |s| if s < 0.001 {
                "<1 ms".to_string()
            } else {
                super::fmt_duration(s)
            }),
            r.note
        );
    }
    if !o.sim_only() {
        println!();
        println!(
            "{}",
            paint(
                BOLD,
                &format!(
                    "Hardware (estimates, not quotes; list prices as of {})",
                    price::RATES_AS_OF
                )
            )
        );
        for (p, d, r) in &hw {
            match r {
                Ok((prep, e)) => {
                    println!(
                        "  {:<34} {} gates (depth {}) -> {}",
                        short(*p, d),
                        prep.after.one + prep.after.two,
                        prep.after.depth,
                        e.line()
                    );
                    if o.online && e.live {
                        println!(
                            "  {:<34} (figures from the provider's API where it offers them)",
                            ""
                        );
                    }
                }
                Err(errs) => println!(
                    "  {:<34} {} {}",
                    short(*p, d),
                    paint(RED, "does not fit:"),
                    errs.join("; ")
                ),
            }
        }
        println!();
        println!(
            "Queue waits are not predictable offline. Add --online (with credentials) for IonQ's own estimate and IBM's queue length."
        );
        println!("Check a circuit for one device: cliq preflight FILE --device ibm:ibm_fez");
    }
    ExitCode::SUCCESS
}

impl Opts {
    fn sim_only(&self) -> bool {
        self.sim
    }
}

// ---- explain ------------------------------------------------------------------------------------------

fn blurb(name: &str) -> String {
    let base = name.split('(').next().unwrap_or(name);
    match base.to_ascii_uppercase().as_str() {
        "H" => {
            "Hadamard: turns a definite 0 or 1 into an equal mix of both (a superposition)".into()
        }
        "X" => "NOT: swaps 0 and 1".into(),
        "Y" => "Pauli Y: swaps 0 and 1 and adds a phase".into(),
        "Z" => "Pauli Z: flips the sign of the 1 part (a phase flip)".into(),
        "S" => "S: a quarter-turn phase on the 1 part".into(),
        "T" => "T: an eighth-turn phase on the 1 part".into(),
        "SDG" | "TDG" => "the inverse phase gate".into(),
        "SX" | "V" => "square root of NOT: half of an X".into(),
        "I" => "identity: does nothing".into(),
        "RX" | "RY" | "RZ" => format!(
            "a rotation about the {} axis by the angle given",
            base[1..].to_ascii_uppercase()
        ),
        "P" | "PH" | "RPH" | "U1" => "a phase rotation".into(),
        "SWAP" => "exchanges the states of two qubits".into(),
        "ISWAP" => "exchanges two qubits and adds a phase".into(),
        "RXX" | "RYY" | "RZZ" => "a two-qubit rotation that entangles".into(),
        "U2" | "U3" | "U" => "a general one-qubit rotation".into(),
        _ => "a custom gate (its matrix is defined in the file)".into(),
    }
}

fn qlist(q: &[usize]) -> String {
    match q {
        [one] => format!("qubit {one}"),
        _ => format!(
            "qubits {}",
            q.iter()
                .map(|x| x.to_string())
                .collect::<Vec<_>>()
                .join(", ")
        ),
    }
}

fn explain(c: &Circuit, file: &str) -> ExitCode {
    println!(
        "{}",
        paint(
            CYAN,
            &format!("{file}: {} qubits, all starting as 0", c.qubits)
        )
    );
    println!();
    // groups of qubits that may be entangled with each other
    let mut group: Vec<usize> = (0..c.qubits.max(1)).collect();
    fn find(g: &mut Vec<usize>, x: usize) -> usize {
        if g[x] != x {
            let r = find(g, g[x]);
            g[x] = r;
        }
        g[x]
    }
    let mut step = 0;
    for op in &c.ops {
        if let Some(msg) = &op.info {
            println!("      ({msg})");
            continue;
        }
        step += 1;
        if let Some(b) = &op.cond {
            let kind = if b.is_while { "While" } else { "If" };
            println!(
                "{step:>3}. line {}: {kind} {}: run {} lines inside only when that holds",
                op.line, b.text, b.raw_lines
            );
            continue;
        }
        if op.measure {
            println!(
                "{step:>3}. line {}: measure {}: each is read out as 0 or 1 and stops being a superposition",
                op.line,
                qlist(&op.targets)
            );
            continue;
        }
        let mut text = format!(
            "{step:>3}. line {}: {} on {}",
            op.line,
            op.gate,
            qlist(&op.targets)
        );
        if !op.controls.is_empty() {
            text.push_str(&format!(
                ", only where {} {} 1",
                qlist(&op.controls),
                if op.controls.len() == 1 {
                    "is"
                } else {
                    "are all"
                }
            ));
        }
        text.push_str(&format!(" - {}", blurb(&op.gate)));
        println!("{text}");
        let all: Vec<usize> = op
            .controls
            .iter()
            .chain(&op.targets)
            .copied()
            .filter(|&q| q < group.len())
            .collect();
        if all.len() >= 2 {
            let before: std::collections::BTreeSet<usize> =
                all.iter().map(|&q| find(&mut group, q)).collect();
            if before.len() > 1 {
                let r = find(&mut group, all[0]);
                for &q in &all[1..] {
                    let rq = find(&mut group, q);
                    group[rq] = r;
                }
                let members: Vec<usize> = (0..group.len())
                    .filter(|&q| find(&mut group, q) == r)
                    .collect();
                println!(
                    "       {}",
                    paint(
                        YELLOW,
                        &format!("{} can now be entangled with each other", qlist(&members))
                    )
                );
            }
        }
    }
    println!();
    let s = stats_of(c);
    println!(
        "{} gates, depth {}, {} measurement(s). Sample it with: cliq {file} --json --shots 1000",
        s.ops - s.measures.min(s.ops),
        s.depth,
        s.measures
    );
    ExitCode::SUCCESS
}

// ---- doctor -------------------------------------------------------------------------------------------

fn doctor(o: &Opts) -> ExitCode {
    let ok = |t: &str| println!("  {} {t}", paint(GREEN, "ok     "));
    let warn = |t: &str| println!("  {} {t}", paint(YELLOW, "warning"));
    let bad = |t: &str| println!("  {} {t}", paint(RED, "problem"));
    let mut problems = 0;
    println!("{}", paint(BOLD, "CLIQ"));
    ok(&format!(
        "cliq {} on {} {}",
        env!("CARGO_PKG_VERSION"),
        std::env::consts::OS,
        std::env::consts::ARCH
    ));
    ok(&format!(
        "{} simulator threads (CLIQ_THREADS)",
        super::super::par::threads()
    ));
    println!("{}", paint(BOLD, "Hardware tools"));
    match super::http::curl_version() {
        Ok(v) => {
            ok(&v);
            // Amazon Braket's signed requests need curl's --aws-sigv4 (7.75, January 2021)
            if super::http::version_numbers(&v).is_some_and(|(a, b)| (a, b) < (7, 75)) {
                warn(
                    "this curl is older than 7.75, which Amazon Braket needs for signed requests (IBM and IonQ are fine)",
                );
            }
        }
        Err(e) => {
            bad(&e);
            problems += 1;
        }
    }
    let dir = config::dir();
    ok(&format!("settings folder: {}", dir.display()));
    if config::credentials_path().exists() {
        if config::file_too_open() {
            warn(&format!(
                "{} can be read by other users: chmod 600 it",
                config::credentials_path().display()
            ));
        } else {
            ok("credentials file is readable only by you");
        }
    }
    for p in config::ALL {
        println!("{}", paint(BOLD, p.title()));
        let miss = config::missing(p);
        if miss.is_empty() {
            let from: Vec<String> = p
                .fields()
                .iter()
                .filter_map(|f| config::get(p, f.0).map(|(_, s)| s.describe()))
                .collect();
            let mut uniq = from.clone();
            uniq.sort();
            uniq.dedup();
            ok(&format!("credentials set ({})", uniq.join(", ")));
            if o.online {
                let r = match p {
                    Provider::Ibm => super::ibm::devices().map(|d| d.len()),
                    Provider::Ionq => super::ionq::devices().map(|d| d.len()),
                    Provider::Braket => super::braket::devices().map(|d| d.len()),
                };
                match r {
                    Ok(n) => ok(&format!("the provider accepted them: {n} devices listed")),
                    Err(e) => {
                        bad(&config::redact(&e));
                        problems += 1;
                    }
                }
            }
        } else {
            warn(&format!(
                "not set up: {} (cliq login {})",
                miss.join(", "),
                p.id()
            ));
        }
    }
    if !o.online {
        println!();
        println!("Add --online to test the credentials against each provider.");
    }
    let _ = Origin::Unknown;
    if problems > 0 {
        ExitCode::from(1)
    } else {
        ExitCode::SUCCESS
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_lexer_classifies_words_and_symbols() {
        let t = lex("DEFINE N = 3  # three\nRx(pi/2) [0]\nX [0,1] [N]\nif [1] == 1:");
        let kinds: Vec<(&str, &str)> = t.iter().map(|t| (t.kind, t.text.as_str())).collect();
        assert_eq!(kinds[0], ("keyword", "DEFINE"));
        assert_eq!(kinds[1], ("name", "N"));
        assert_eq!(kinds[2], ("operator", "="));
        assert_eq!(kinds[3], ("number", "3"));
        assert_eq!(kinds[4], ("comment", "# three"));
        assert!(kinds.contains(&("gate", "Rx")));
        assert!(kinds.contains(&("constant", "pi")));
        assert!(kinds.contains(&("operator", "==")));
        assert!(kinds.contains(&("keyword", "if")));
        // positions are 1-based
        let rx = t.iter().find(|t| t.text == "Rx").unwrap();
        assert_eq!((rx.line, rx.col), (2, 1));
        let n = t.iter().find(|t| t.text == "N" && t.line == 3).unwrap();
        assert_eq!(n.col, 10);
    }

    #[test]
    fn numbers_keep_their_exponents_and_parameters_are_marked() {
        let t = lex("Ry(1.5e-3) [0]\nRz(@) [1]");
        assert!(t.iter().any(|x| x.kind == "number" && x.text == "1.5e-3"));
        assert!(t.iter().any(|x| x.kind == "parameter"));
    }

    #[test]
    fn clifford_gates_are_told_from_the_rest() {
        use lower::*;
        assert!(is_clifford_1q(&hadamard()));
        assert!(is_clifford_1q(&phase(std::f64::consts::FRAC_PI_2)));
        assert!(is_clifford_1q(&pauli_x()));
        assert!(!is_clifford_1q(&phase(std::f64::consts::FRAC_PI_4)));
        assert!(!is_clifford_1q(&rx(0.3)));
        assert!(is_clifford_1q(&rx(std::f64::consts::FRAC_PI_2)));
    }

    #[test]
    fn bytes_read_in_decimal_units() {
        assert_eq!(bytes(64.0), "64 B");
        assert_eq!(bytes(16.0 * 1024.0 * 1024.0), "16.8 MB");
        assert_eq!(bytes(2.5e12), "2.5 TB");
    }
}
