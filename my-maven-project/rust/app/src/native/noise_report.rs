//! `cliq noise FILE` (ADR-076): what the noise of a circuit does to it. The ideal and the noisy
//! chances side by side, how far apart they are, and which source of noise hurts most, found by
//! running the circuit again with one source off at a time.
//!
//! Up to 13 qubits the noisy chances are exact (the density matrix); above that, and with
//! `--shots` or `if`/`while` blocks, they are counted over shots, with error bars.

use std::ffi::OsString;
use std::fmt::Write as _;
use std::io::Write as _;
use std::process::ExitCode;

use super::json::Json;
use super::tools::{self, final_run};
use super::{Circuit, RED, chip_noise, density, has_measure, paint, route};

/// Shots when none are asked for and the density matrix cannot be used.
const DEFAULT_SHOTS: usize = 2000;
const MIN_DEFAULT_SHOTS: usize = 100;
/// Up to here the default is [`DEFAULT_SHOTS`]; each further qubit doubles the work of a shot,
/// so it halves the default (18 qubits: 125 shots, seconds instead of minutes).
const FULL_SHOTS_QUBITS: usize = 14;
const MAX_SHOTS: usize = 10_000_000;
/// Rows of the printed table, and outcomes listed in the JSON.
const SHOWN: usize = 16;
const LISTED: usize = 4096;

#[derive(Clone, Copy, Default)]
pub(super) struct Options {
    pub seed: u64,
    /// `None`: exact when the density matrix can do it.
    pub shots: Option<usize>,
    pub legacy_seed: bool,
    /// Bitstrings with qubit 0 rightmost (Qiskit's order).
    pub q0_right: bool,
    /// Say on stderr how long a wide circuit will take (the command and the prompt).
    pub progress: bool,
}

struct Effect {
    source: String,
    /// The Hellinger fidelity with this source off.
    without: f64,
    gain: f64,
    state_without: Option<f64>,
}

pub(super) struct Report {
    qubits: usize,
    options: Options,
    /// `None`: the density matrix.
    shots: Option<usize>,
    /// The ideal chances were counted over shots too (the circuit measures as it goes).
    ideal_sampled: bool,
    chip: Option<(String, String)>,
    notes: Vec<String>,
    ideal: Vec<f64>,
    noisy: Vec<f64>,
    total_variation: f64,
    hellinger: f64,
    state: Option<f64>,
    effects: Vec<Effect>,
}

fn default_shots(qubits: usize) -> usize {
    let halvings = qubits.saturating_sub(FULL_SHOTS_QUBITS);
    (DEFAULT_SHOTS >> halvings.min(16)).max(MIN_DEFAULT_SHOTS)
}

fn say(line: &str) {
    let _ = writeln!(std::io::stderr().lock(), "Note: {line}");
}

fn blocks(circuit: &Circuit) -> bool {
    circuit.ops.iter().any(|o| o.cond.is_some())
}

/// `(sum sqrt(p q))^2`, as Qiskit's `hellinger_fidelity`.
fn hellinger(p: &[f64], q: &[f64]) -> f64 {
    let sum: f64 = p.iter().zip(q).map(|(a, b)| (a * b).max(0.0).sqrt()).sum();
    (sum * sum).min(1.0)
}

fn total_variation(p: &[f64], q: &[f64]) -> f64 {
    0.5 * p.iter().zip(q).map(|(a, b)| (a - b).abs()).sum::<f64>()
}

fn counted(circuit: &Circuit, shots: usize, o: &Options) -> Vec<f64> {
    let mut session = final_run(circuit, o.seed, o.legacy_seed);
    let mut p = vec![0.0; 1 << circuit.qubits];
    for s in session.shot_samples(shots).samples {
        p[s] += 1.0 / shots as f64;
    }
    p
}

/// The chances of each result with the circuit's noise, and `<ideal| rho |ideal>`.
fn outcome(
    circuit: &Circuit,
    shots: Option<usize>,
    ideal_state: Option<&[super::C]>,
    o: &Options,
) -> Result<(Vec<f64>, Option<f64>), String> {
    let n = circuit.qubits;
    if let Some(k) = shots {
        return Ok((counted(circuit, k, o), None));
    }
    let rho = density::run(circuit)?.amps;
    let p = density::probabilities(&rho, n);
    let read = density::with_readout_error(&p, n, |q| circuit.readout(q, 0));
    let state = ideal_state.map(|psi| {
        let mut sum = 0.0;
        for (r, a) in psi.iter().enumerate() {
            for (c, b) in psi.iter().enumerate() {
                let e = rho[(r << n) | c].mul(*b);
                // the real part of conj(a) * e
                sum += a.re * e.re + a.im * e.im;
            }
        }
        sum.clamp(0.0, 1.0)
    });
    Ok((read, state))
}

/// The report of a circuit that is placed on its chip, if it needs one.
pub(super) fn report(circuit: &Circuit, o: Options) -> Result<Report, String> {
    let n = circuit.qubits;
    if !circuit.noise.any() {
        return Err(
            "this circuit has no noise: add a line such as 'NOISE DEP = 0.01' or 'NOISE FROM ibm_fez', or give --noise"
                .into(),
        );
    }
    if n > super::max_qubits_allowed() {
        return Err(format!(
            "the noise report simulates at most 24 qubits, not {n}"
        ));
    }
    if o.shots.is_some_and(|k| k == 0 || k > MAX_SHOTS) {
        return Err(format!("shots is a number from 1 to {MAX_SHOTS}"));
    }
    let shots = o
        .shots
        .or_else(|| (n > density::MAX_QUBITS || blocks(circuit)).then(|| default_shots(n)));
    if o.progress && n > 18 {
        say(&format!(
            "{n} qubits: this report can take minutes (fewer --shots is faster; Ctrl+C stops it)"
        ));
    }
    let clean = circuit.without_noise();
    let pure = !has_measure(&clean.ops) && !blocks(&clean);
    let mut ideal_sampled = false;
    let mut ideal_state = None;
    let ideal = if pure {
        let session = final_run(&clean, o.seed, o.legacy_seed);
        let p = session.state.amps.iter().map(|a| a.mag2()).collect();
        if shots.is_none() {
            ideal_state = Some(session.state.amps.clone());
        }
        p
    } else if shots.is_none() {
        density::probabilities(&density::run(&clean)?.amps, n)
    } else {
        ideal_sampled = true;
        counted(&clean, shots.unwrap_or_else(|| default_shots(n)), &o)
    };
    let psi = ideal_state.as_deref();
    let started = o.progress.then(std::time::Instant::now);
    let (noisy, state) = outcome(circuit, shots, psi, &o)?;
    let all = hellinger(&ideal, &noisy);
    let mut effects = Vec::new();
    let sources = circuit.noise_sources();
    // one more run for each source of noise, each about as long as the one just timed
    if let Some(t) = started {
        let more = t.elapsed().as_secs_f64() * sources.len() as f64;
        if more > 5.0 {
            say(&format!(
                "about {more:.0} s more, to run the circuit with each of {} sources of noise off (fewer --shots is faster)",
                sources.len()
            ));
        }
    }
    for (name, source) in sources {
        let (p, state_without) = outcome(&circuit.without_noise_of(source), shots, psi, &o)?;
        let without = hellinger(&ideal, &p);
        effects.push(Effect {
            source: name,
            without,
            gain: without - all,
            state_without,
        });
    }
    let state_gain = |e: &Effect| e.state_without.zip(state).map_or(0.0, |(a, b)| a - b);
    // gains that differ only in the last digits are a tie, broken by the state fidelity
    let rounded = |v: f64| (v * 1e9).round();
    effects.sort_by(|a, b| {
        rounded(b.gain)
            .total_cmp(&rounded(a.gain))
            .then(state_gain(b).total_cmp(&state_gain(a)))
    });
    let mut notes: Vec<String> = chip_noise::notes(circuit)
        .iter()
        .map(|n| n.trim_start_matches("Note: ").to_string())
        .collect();
    if let Some(k) = shots.filter(|&k| o.shots.is_none() && k < DEFAULT_SHOTS) {
        notes.push(format!(
            "{k} shots by default at {n} qubits, to keep the time down: ask for more shots for smaller error bars"
        ));
    }
    Ok(Report {
        qubits: n,
        options: o,
        shots,
        ideal_sampled,
        chip: circuit
            .rules
            .chip
            .as_ref()
            .map(|c| (c.name().to_string(), c.date().to_string())),
        notes,
        total_variation: total_variation(&ideal, &noisy),
        hellinger: all,
        state,
        ideal,
        noisy,
        effects,
    })
}

impl Report {
    fn bits(&self, i: usize) -> String {
        let b = format!("{i:0n$b}", n = self.qubits);
        if self.options.q0_right {
            b.chars().rev().collect()
        } else {
            b
        }
    }

    /// The outcomes either side sees, the likeliest first.
    fn outcomes(&self) -> Vec<usize> {
        let mut seen: Vec<usize> = (0..self.ideal.len())
            .filter(|&i| self.ideal[i] > 5e-13 || self.noisy[i] > 5e-13)
            .collect();
        seen.sort_by(|&a, &b| {
            self.ideal[b]
                .total_cmp(&self.ideal[a])
                .then(self.noisy[b].total_cmp(&self.noisy[a]))
                .then(a.cmp(&b))
        });
        seen
    }

    /// The standard error of a chance counted over the shots.
    fn error(&self, p: f64) -> Option<f64> {
        self.shots
            .map(|k| (p * (1.0 - p) / k as f64).max(0.0).sqrt())
    }

    /// The standard error of the Hellinger fidelity `f` of counted chances (to first order).
    fn fidelity_error(&self) -> Option<f64> {
        let k = self.shots? as f64;
        let seen: f64 = self
            .ideal
            .iter()
            .zip(&self.noisy)
            .filter(|(_, q)| **q > 0.0)
            .map(|(p, _)| p)
            .sum();
        Some((self.hellinger * (seen - self.hellinger).max(0.0) / k).sqrt())
    }

    pub(super) fn text(&self) -> String {
        let mut out = String::new();
        let order = if self.options.q0_right {
            "qubit 0 rightmost"
        } else {
            "qubit 0 leftmost"
        };
        let method = match self.shots {
            None => "exact, by the density matrix".to_string(),
            Some(k) => format!("{k} shots, seed {}", self.options.seed),
        };
        let _ = writeln!(
            out,
            "Noise report: {} qubit(s), {order}, {method}",
            self.qubits
        );
        for n in &self.notes {
            let _ = writeln!(out, "  {n}");
        }
        if self.ideal_sampled {
            let _ = writeln!(
                out,
                "  The circuit measures as it goes, so the ideal chances are counted over shots too"
            );
        }
        let seen = self.outcomes();
        let width = self.qubits.max(6);
        let bar = if self.shots.is_some() { "   +-" } else { "" };
        let _ = writeln!(out, "\n  {:width$}   ideal    noisy{bar}", "result");
        // rows that would read 0.0000 on both sides are only counted
        let shown: Vec<usize> = seen
            .iter()
            .copied()
            .filter(|&i| self.ideal[i] >= 5e-5 || self.noisy[i] >= 5e-5)
            .take(SHOWN)
            .collect();
        for &i in &shown {
            let error = self
                .error(self.noisy[i])
                .map_or_else(String::new, |e| format!("  {e:.4}"));
            let _ = writeln!(
                out,
                "  {:width$}  {:.4}   {:.4}{error}",
                self.bits(i),
                self.ideal[i],
                self.noisy[i]
            );
        }
        if seen.len() > shown.len() {
            let rest = |p: &[f64]| {
                let all = seen.iter().filter(|i| !shown.contains(i));
                all.map(|&i| p[i]).sum::<f64>()
            };
            let _ = writeln!(
                out,
                "  {:width$}  {:.4}   {:.4}",
                format!("+{} more", seen.len() - shown.len()),
                rest(&self.ideal),
                rest(&self.noisy)
            );
        }
        let error = self
            .fidelity_error()
            .map_or_else(String::new, |e| format!(" +- {e:.4}"));
        let _ = writeln!(out);
        let _ = writeln!(out, "Total variation distance  {:.4}", self.total_variation);
        let _ = writeln!(
            out,
            "Hellinger fidelity        {:.4}{error}",
            self.hellinger
        );
        if let Some(s) = self.state {
            let _ = writeln!(
                out,
                "State fidelity            {s:.4}  (before the readout)"
            );
        }
        if self.effects.is_empty() {
            return out;
        }
        let _ = writeln!(out, "\nWhat hurts most (fidelity gained with it off):");
        let wide = self
            .effects
            .iter()
            .map(|e| e.source.len())
            .max()
            .unwrap_or(0);
        for e in &self.effects {
            let state = e
                .state_without
                .zip(self.state)
                .map_or_else(String::new, |(a, b)| format!("   state {:+.4}", a - b));
            let _ = writeln!(out, "  {:wide$}  {:+.4}{state}", e.source, e.gain);
        }
        let _ = writeln!(
            out,
            "The gains need not add up to what all the noise costs: errors overlap."
        );
        if self.shots.is_some() {
            let _ = writeln!(
                out,
                "Gains near the +- of the fidelity are within the shot noise; use more --shots."
            );
        }
        out
    }

    pub(super) fn json(&self) -> String {
        let number = |v: f64| Json::Num(v);
        let maybe = |v: Option<f64>| v.map_or(Json::Null, Json::Num);
        let seen = self.outcomes();
        let outcomes = seen
            .iter()
            .take(LISTED)
            .map(|&i| {
                Json::obj([
                    ("bits", Json::s(self.bits(i))),
                    ("ideal", number(self.ideal[i])),
                    ("noisy", number(self.noisy[i])),
                    ("noisy_error", maybe(self.error(self.noisy[i]))),
                ])
            })
            .collect();
        let sources = self
            .effects
            .iter()
            .map(|e| {
                Json::obj([
                    ("source", Json::s(e.source.clone())),
                    ("fidelity_without", number(e.without)),
                    ("gain", number(e.gain)),
                    ("state_fidelity_without", maybe(e.state_without)),
                ])
            })
            .collect();
        let chip = self.chip.as_ref().map_or(Json::Null, |(name, date)| {
            Json::obj([
                ("name", Json::s(name.clone())),
                ("date", Json::s(date.clone())),
                ("snapshot", Json::Bool(true)),
            ])
        });
        Json::obj([
            ("cliq_version", Json::s(env!("CARGO_PKG_VERSION"))),
            ("qubits", Json::n(self.qubits)),
            (
                "bit_order",
                Json::s(if self.options.q0_right {
                    "qiskit"
                } else {
                    "q0_leftmost"
                }),
            ),
            (
                "method",
                Json::s(if self.shots.is_some() {
                    "shots"
                } else {
                    "density"
                }),
            ),
            ("shots", self.shots.map_or(Json::Null, Json::n)),
            ("seed", Json::Num(self.options.seed as f64)),
            ("chip", chip),
            (
                "notes",
                Json::Arr(self.notes.iter().map(|n| Json::s(n.clone())).collect()),
            ),
            ("outcomes", Json::Arr(outcomes)),
            ("outcomes_total", Json::n(seen.len())),
            ("total_variation", number(self.total_variation)),
            ("hellinger_fidelity", number(self.hellinger)),
            ("hellinger_error", maybe(self.fidelity_error())),
            ("state_fidelity", maybe(self.state)),
            ("sources", Json::Arr(sources)),
        ])
        .to_string_compact()
    }
}

const USAGE: &str = "\
Usage: cliq noise <file.cliq | file.qasm> [options]

The ideal and the noisy chances side by side, their total variation distance and fidelity,
and what each source of noise costs (the circuit run again with it off).

  --noise FILE     add the noise of a noise file, or of a chip: --noise ibm_fez
  --shots N        count N shots instead of the exact density matrix (which is used up to
                   13 qubits without if/while blocks; else 2000 shots, halved for each
                   qubit above 14, not below 100)
  --seed N         seed of the shots (without it CLIQ_SEED, and without that a fresh one)
  --legacy-seed    draw from the seed as CLIQ 2.6.0 and earlier did
  --chip SHAPE     the chip the qubits sit on, instead of a CHIP line
  --map PAIRS      where they sit, \"0->2,1->0\", instead of a MAP line
  --minimize M     what the router keeps small on the chip: swaps (default) or depth
  --qasm           read the file as OpenQASM 2.0/3.0 (automatic for .qasm files)
  --bit-order O    q0-left (default) or q0-right (also --qiskit-order)
  --json           print the report as JSON
  --license        the licence of the built-in IBM chip data
";

struct Args {
    file: String,
    options: Options,
    seeded: bool,
    noise: Option<String>,
    chip: Option<String>,
    map: Option<String>,
    minimize: route::Minimize,
    qasm: bool,
    json: bool,
}

fn parse_args(args: &[OsString]) -> Result<Args, String> {
    let mut a = Args {
        file: String::new(),
        options: Options::default(),
        seeded: false,
        noise: None,
        chip: None,
        map: None,
        minimize: route::Minimize::default(),
        qasm: false,
        json: false,
    };
    let mut rest = args.iter().map(|a| a.to_string_lossy().into_owned());
    while let Some(arg) = rest.next() {
        let (flag, inline) = match arg.split_once('=') {
            Some((f, v)) if f.starts_with("--") => (f.to_string(), Some(v.to_string())),
            _ => (arg.clone(), None),
        };
        let mut value = || {
            inline
                .clone()
                .or_else(|| rest.next())
                .ok_or_else(|| format!("{flag} needs a value"))
        };
        match flag.as_str() {
            "--json" => a.json = true,
            "--qasm" => a.qasm = true,
            "--legacy-seed" => a.options.legacy_seed = true,
            "--qiskit-order" => a.options.q0_right = true,
            "--bit-order" => {
                a.options.q0_right = match value()?.as_str() {
                    "q0-left" => false,
                    "q0-right" => true,
                    o => return Err(format!("--bit-order is q0-left or q0-right, not '{o}'")),
                }
            }
            "--seed" => {
                let v = value()?;
                a.options.seed = v
                    .parse()
                    .map_err(|_| format!("--seed needs a whole number, not '{v}'"))?;
                a.seeded = true;
            }
            "--shots" => {
                let v = value()?;
                let shots = v.parse().ok().filter(|&k| k > 0 && k <= MAX_SHOTS);
                a.options.shots = Some(shots.ok_or_else(|| {
                    format!("--shots needs a number from 1 to {MAX_SHOTS}, not '{v}'")
                })?);
            }
            "--noise" => a.noise = Some(value()?),
            "--chip" => a.chip = Some(value()?),
            "--map" => a.map = Some(value()?),
            "--minimize" => a.minimize = route::Minimize::parse(&value()?)?,
            _ if flag.starts_with('-') => {
                return Err(format!("unknown option '{flag}' (cliq noise --help)"));
            }
            _ if a.file.is_empty() => a.file = arg,
            _ => return Err(format!("one circuit file, not also '{arg}'")),
        }
    }
    if a.file.is_empty() {
        return Err("give a circuit file: cliq noise FILE".into());
    }
    Ok(a)
}

fn run(a: &Args) -> Result<(String, String), String> {
    let path = std::path::Path::new(&a.file);
    let text = std::fs::read(path).map_err(|e| format!("cannot read {}: {e}", a.file))?;
    let is_qasm = a.qasm || a.file.to_ascii_lowercase().ends_with(".qasm");
    let source = super::Source::new(String::from_utf8_lossy(&text).into_owned(), is_qasm)?;
    let _folder = super::route::Folder::of(path);
    let _files = super::noise::Files {
        extra: a.noise.clone(),
        ..super::noise::Files::beside(path)
    }
    .enter();
    let ask = route::ask(a.chip.as_deref(), a.map.as_deref(), a.minimize);
    let circuit = route::outside(&ask, || super::api::parse_source(&source))?.0;
    let warnings = circuit.warnings.clone();
    let circuit = route::with_swap_noise(circuit, &ask)?;
    let mut options = a.options;
    options.progress = true;
    if !a.seeded {
        options.seed = tools::default_seed();
    }
    let report = report(&circuit, options)?;
    let out = if a.json {
        report.json() + "\n"
    } else {
        report.text()
    };
    Ok((out, warnings))
}

/// `cliq noise ...`.
pub(super) fn command(args: &[OsString]) -> ExitCode {
    if args.iter().any(|a| a == "--license") {
        println!("The chip noise data is from qiskit-ibm-runtime, reduced, under this licence:\n");
        print!("{}", super::calibration::LICENSE);
        return ExitCode::SUCCESS;
    }
    if args.iter().any(|a| a == "--help" || a == "-h") {
        print!("{USAGE}");
        return ExitCode::SUCCESS;
    }
    match parse_args(args).and_then(|a| run(&a)) {
        Ok((out, warnings)) => {
            let _ = std::io::stderr().lock().write_all(warnings.as_bytes());
            print!("{out}");
            ExitCode::SUCCESS
        }
        Err(e) => {
            let msg = format!("Error: {}", super::limits::visible(&e));
            let _ = writeln!(std::io::stderr().lock(), "{}", paint(RED, &msg));
            ExitCode::from(1)
        }
    }
}
