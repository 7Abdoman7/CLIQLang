//! Error mitigation (ADR-077): an observable as a noisy machine would measure it, and two ways
//! of taking some of the noise back out.
//!
//! * `readout`: each measured qubit's readout errors are inverted. The outcome bit of qubit `q`
//!   is weighted by `g_q`, the solution of `sum_read M[read|true] g(read) = +-1`, so the mean of
//!   the product is unbiased.
//! * `zne` (zero-noise extrapolation): the circuit is run with every gate folded
//!   (`G G^-1 G`), which repeats its noise 3 and 5 times, and the three results are
//!   extrapolated to no noise (Richardson: `(15 v1 - 10 v3 + 3 v5) / 8`).
//!
//! The chances come from the density matrix, and `shots` measurements of each Pauli term in
//! its own basis are drawn from them (the basis change itself is taken to be noiseless), so
//! every value comes with a shot error.

use std::fmt::Write as _;

use super::json::Json;
use super::{
    Circuit, Mat2, Op, Rng, channels, density, gate_matrix, is_loop_control_gate, observe,
};

/// Shots per Pauli term when none are asked for.
pub(super) const DEFAULT_SHOTS: usize = 4096;
const MAX_SHOTS: usize = 10_000_000;
/// How often each gate is run in zero-noise extrapolation.
const SCALES: [usize; 3] = [1, 3, 5];
/// Richardson weights at scale 0 for points at 1, 3 and 5, in eighths.
const WEIGHTS: [f64; 3] = [15.0, -10.0, 3.0];

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub(super) struct Method {
    pub readout: bool,
    pub zne: bool,
}

impl Method {
    /// `readout`, `zne` or `readout,zne`.
    pub fn parse(text: &str) -> Result<Method, String> {
        let mut m = Method::default();
        for word in text.split([',', '+']).map(str::trim) {
            match word.to_ascii_lowercase().as_str() {
                "readout" => m.readout = true,
                "zne" => m.zne = true,
                _ => {
                    return Err(format!(
                        "'{word}' is not a way to mitigate: write readout, zne or readout,zne"
                    ));
                }
            }
        }
        Ok(m)
    }

    fn names(self) -> Vec<&'static str> {
        [(self.readout, "readout"), (self.zne, "zne")]
            .into_iter()
            .filter_map(|(on, name)| on.then_some(name))
            .collect()
    }

    fn words(self) -> &'static str {
        match (self.readout, self.zne) {
            (true, true) => "readout inversion and zero-noise extrapolation at 1, 3, 5",
            (true, false) => "readout inversion",
            (false, true) => "zero-noise extrapolation at 1, 3, 5",
            (false, false) => "none",
        }
    }
}

/// One Pauli string with its coefficient; no factor is the identity.
pub(super) type Term = (f64, Vec<(char, usize)>);

/// A value and its shot error.
#[derive(Clone, Copy, Default)]
pub(super) struct Measured {
    pub value: f64,
    pub error: f64,
}

pub(super) struct Estimate {
    /// The value without any noise.
    pub ideal: f64,
    /// As measured, noise and readout errors included.
    pub raw: Measured,
    pub mitigated: Measured,
    /// `(scale, value)` of each run, readout corrected when asked; only with `zne`.
    pub scales: Vec<(usize, Measured)>,
    /// The Pauli terms whose mitigated value left [-1, 1] and was cut back.
    pub clipped: Vec<String>,
    /// Why the mitigated value means little, when it does.
    pub warnings: Vec<String>,
}

/// The terms of an observable as `--expect` reads it.
pub(super) fn terms(text: &str, n: usize, q0_right: bool) -> Result<Vec<Term>, String> {
    let e = observe::expectation_with(text, n, q0_right, &|_| 0.0)?;
    Ok(e.terms
        .into_iter()
        .map(|t| {
            let ops = t
                .label
                .split_whitespace()
                .filter_map(|f| {
                    let mut c = f.chars();
                    let p = c.next()?;
                    Some((p, c.as_str().parse().ok()?))
                })
                .collect();
            (t.coeff, ops)
        })
        .collect())
}

fn label(ops: &[(char, usize)]) -> String {
    let f: Vec<String> = ops.iter().map(|(p, q)| format!("{p}{q}")).collect();
    f.join(" ")
}

/// `m` undone: its conjugate transpose.
fn dagger(m: &Mat2) -> Mat2 {
    let c = |v: super::C| super::C {
        re: v.re,
        im: -v.im,
    };
    [[c(m[0][0]), c(m[1][0])], [c(m[0][1]), c(m[1][1])]]
}

/// The gate that undoes `op`, under the same name, so that the same noise follows it.
fn inverse(op: &Op) -> Op {
    let mut back = op.clone();
    if op.gate == "SWAP" {
        return back;
    }
    if let Some(big) = &op.big {
        let d = (big.len() as f64).sqrt() as usize;
        let m = (0..big.len())
            .map(|i| {
                let v = big[(i % d) * d + i / d];
                super::C {
                    re: v.re,
                    im: -v.im,
                }
            })
            .collect();
        back.big = Some(std::rc::Rc::new(m));
    } else if let Some(m) = op.mat.or_else(|| gate_matrix(&op.gate)) {
        back.mat = Some(dagger(&m));
    }
    back
}

/// The circuit with every gate run `scale` times (`G G^-1 G ...`): the same result without
/// noise, `scale` times the noise with it. A routing SWAP is its own inverse.
pub(super) fn folded(circuit: &Circuit, scale: usize) -> Circuit {
    let mut c = circuit.clone();
    c.ops = Vec::with_capacity(circuit.ops.len() * scale);
    for op in &circuit.ops {
        let swap = op.info.is_some() && channels::is_routing_step(op);
        let plain = !swap
            && (op.info.is_some()
                || op.measure
                || op.cond.is_some()
                || is_loop_control_gate(&op.gate));
        c.ops.push(op.clone());
        if plain {
            continue;
        }
        for _ in 0..scale / 2 {
            c.ops.push(if swap { op.clone() } else { inverse(op) });
            c.ops.push(op.clone());
        }
    }
    c
}

/// The chances of each outcome when the qubits of `ops` are measured in their Pauli bases,
/// without readout errors: bit `j` from the left is the qubit of `ops[j]`.
fn outcomes(rho: &[super::C], n: usize, ops: &[(char, usize)]) -> Vec<f64> {
    let k = ops.len();
    // <P_T> for every subset T of the factors
    let mut v: Vec<f64> = (0..1usize << k)
        .map(|t| {
            let on: Vec<(char, usize)> = (0..k)
                .filter(|j| t >> (k - 1 - j) & 1 == 1)
                .map(|j| ops[j])
                .collect();
            observe::pauli_expectation_rho(&on, rho, n)
        })
        .collect();
    // p(b) = 2^-k sum_T (-1)^{|b & T|} <P_T>: a Walsh transform
    let mut h = 1;
    while h < v.len() {
        for block in v.chunks_exact_mut(2 * h) {
            let (a, b) = block.split_at_mut(h);
            for (x, y) in a.iter_mut().zip(b) {
                (*x, *y) = (*x + *y, *x - *y);
            }
        }
        h *= 2;
    }
    let norm = (1usize << k) as f64;
    v.iter().map(|x| (x / norm).max(0.0)).collect()
}

/// The raw and the readout-corrected value of one Pauli string, from `shots` draws of `p`.
fn sample(
    p: &[f64],
    weights: Option<&[[f64; 2]]>,
    k: usize,
    shots: usize,
    rng: &mut Rng,
) -> (Measured, Measured) {
    let mut acc = 0.0;
    let sums: Vec<f64> = p
        .iter()
        .map(|x| {
            acc += x;
            acc
        })
        .collect();
    let mut counts = vec![0usize; p.len()];
    for _ in 0..shots {
        let r = rng.next_f64() * acc;
        counts[sums.partition_point(|&s| s <= r).min(p.len() - 1)] += 1;
    }
    let mean = |f: &dyn Fn(usize) -> f64| {
        let (mut sum, mut square) = (0.0, 0.0);
        for (b, &c) in counts.iter().enumerate() {
            let x = f(b);
            sum += c as f64 * x;
            square += c as f64 * x * x;
        }
        let value = sum / shots as f64;
        let mut variance = (square / shots as f64 - value * value).max(0.0);
        let seen = || (0..counts.len()).filter(|&b| counts[b] > 0);
        let first = seen().next().map_or(value, f);
        if seen().all(|b| f(b) == first) {
            // all shots agree, which does not make the value certain: allow for one outcome in
            // `shots + 2` reading one bit the other way
            let other = seen()
                .flat_map(|b| (0..k).map(move |j| b ^ (1 << j)))
                .map(|b| (f(b) - value).abs())
                .fold(0.0, f64::max);
            let rare = 1.0 / (shots as f64 + 2.0);
            variance = other * other * rare * (1.0 - rare);
        }
        Measured {
            value,
            error: (variance / shots as f64).sqrt(),
        }
    };
    let raw = mean(&|b| {
        if b.count_ones() % 2 == 0 { 1.0 } else { -1.0 }
    });
    let corrected = weights.map_or(raw, |g| {
        mean(&|b| (0..k).map(|j| g[j][b >> (k - 1 - j) & 1]).product())
    });
    (raw, corrected)
}

/// The weights of the two readings of each qubit that undo its readout errors.
fn inversion(circuit: &Circuit, ops: &[(char, usize)]) -> Result<Vec<[f64; 2]>, String> {
    ops.iter()
        .map(|&(_, q)| {
            let [e0, e1] = circuit.readout(q, 0);
            let d = 1.0 - e0 - e1;
            if d.abs() < 1e-6 {
                return Err(format!(
                    "readout errors of qubit [{q}] add to 1: what is read says nothing about the qubit, so it cannot be inverted"
                ));
            }
            Ok([(1.0 - e1 + e0) / d, -(1.0 - e0 + e1) / d])
        })
        .collect()
}

/// Readout errors so close to telling nothing that their inversion blows the shot noise up.
fn weak_readout(circuit: &Circuit, terms: &[Term]) -> Vec<String> {
    let mut qubits: Vec<usize> = terms
        .iter()
        .flat_map(|(_, ops)| ops.iter().map(|o| o.1))
        .collect();
    qubits.sort_unstable();
    qubits.dedup();
    qubits
        .into_iter()
        .filter_map(|q| {
            let [e0, e1] = circuit.readout(q, 0);
            let d = (1.0 - e0 - e1).abs();
            (d < 0.1).then(|| {
                format!(
                    "reading qubit [{q}] is close to 50/50 or stuck (errors {e0:.3} and {e1:.3}): undoing that multiplies the shot noise about {:.0} times, so the mitigated value means little",
                    1.0 / d
                )
            })
        })
        .collect()
}

fn refuse(circuit: &Circuit, shots: usize) -> Result<(), String> {
    if !circuit.noise.any() {
        return Err(
            "mitigation takes noise back out, and this circuit has none: add NOISE lines or --noise FILE"
                .into(),
        );
    }
    if circuit.qubits > density::MAX_QUBITS {
        return Err(format!(
            "mitigation uses the density matrix: at most {} qubits, and this circuit has {}",
            density::MAX_QUBITS,
            circuit.qubits
        ));
    }
    if circuit.ops.iter().any(|o| o.cond.is_some()) {
        return Err(
            "mitigation averages over every measurement outcome, so it cannot follow 'if' or 'while' blocks"
                .into(),
        );
    }
    if shots == 0 || shots > MAX_SHOTS {
        return Err(format!("shots go from 1 to {MAX_SHOTS}, not {shots}"));
    }
    Ok(())
}

/// Each observable measured with `shots` shots per term, drawn with `seed`. With `progress`,
/// a long run says on stderr how long it will take.
pub(super) fn estimate(
    circuit: &Circuit,
    observables: &[Vec<Term>],
    method: Method,
    shots: usize,
    seed: u64,
    progress: bool,
) -> Result<Vec<Estimate>, String> {
    refuse(circuit, shots)?;
    let n = circuit.qubits;
    let mut rng = Rng(super::tools::splitmix(seed) | 1);
    let scales: &[usize] = if method.zne { &SCALES } else { &SCALES[..1] };
    // a browser has no clock: only a run that reports its progress reads it
    let started = progress.then(std::time::Instant::now);
    let ideal = density::run(&circuit.without_noise())?;
    if let Some(started) = started {
        // a folded circuit is as many times as long
        let left = started.elapsed().as_secs_f64() * scales.iter().sum::<usize>() as f64;
        if left > 5.0 {
            let _ = std::io::Write::write_fmt(
                &mut std::io::stderr().lock(),
                format_args!(
                    "Note: mitigation runs the density matrix of {n} qubits {} more time(s), about {left:.0} s or more\n",
                    scales.len()
                ),
            );
        }
    }
    // per observable, per scale: (raw, corrected, value and variance sums)
    let mut found: Vec<Vec<Vec<(Measured, Measured)>>> = vec![Vec::new(); observables.len()];
    for &scale in scales {
        let rho = density::run(&folded(circuit, scale))?.amps;
        for (terms, found) in observables.iter().zip(&mut found) {
            let mut each = Vec::with_capacity(terms.len());
            for (_, ops) in terms {
                if ops.is_empty() {
                    let one = Measured {
                        value: 1.0,
                        error: 0.0,
                    };
                    each.push((one, one));
                    continue;
                }
                let k = ops.len();
                let p = outcomes(&rho, n, ops);
                let read = density::with_readout_error(&p, k, |j| circuit.readout(ops[j].1, 0));
                let weights = method
                    .readout
                    .then(|| inversion(circuit, ops))
                    .transpose()?;
                each.push(sample(&read, weights.as_deref(), k, shots, &mut rng));
            }
            found.push(each);
        }
    }
    Ok(observables
        .iter()
        .zip(found)
        .map(|(terms, runs)| {
            let mut e = combine(&ideal.amps, n, terms, &runs, scales, method);
            if method.readout {
                e.warnings = weak_readout(circuit, terms);
            }
            e
        })
        .collect())
}

/// `sum c v`, and the error of the sum of independent values.
fn sum(terms: &[Term], values: impl Iterator<Item = Measured>) -> Measured {
    let (mut value, mut variance) = (0.0, 0.0);
    for ((c, _), m) in terms.iter().zip(values) {
        value += c * m.value;
        variance += c * c * m.error * m.error;
    }
    Measured {
        value,
        error: variance.sqrt(),
    }
}

fn combine(
    ideal: &[super::C],
    n: usize,
    terms: &[Term],
    runs: &[Vec<(Measured, Measured)>],
    scales: &[usize],
    method: Method,
) -> Estimate {
    let mut clipped = Vec::new();
    let mitigated: Vec<Measured> = (0..terms.len())
        .map(|t| {
            let mut m = if method.zne {
                let (mut value, mut variance) = (0.0, 0.0);
                for (run, w) in runs.iter().zip(WEIGHTS) {
                    value += w / 8.0 * run[t].1.value;
                    variance += (w / 8.0 * run[t].1.error).powi(2);
                }
                Measured {
                    value,
                    error: variance.sqrt(),
                }
            } else {
                runs[0][t].1
            };
            if m.value.abs() > 1.0 + 1e-12 {
                clipped.push(label(&terms[t].1));
                m.value = m.value.clamp(-1.0, 1.0);
            }
            m
        })
        .collect();
    Estimate {
        ideal: terms
            .iter()
            .map(|(c, ops)| c * observe::pauli_expectation_rho(ops, ideal, n))
            .sum(),
        raw: sum(terms, runs[0].iter().map(|r| r.0)),
        mitigated: sum(terms, mitigated.into_iter()),
        scales: if method.zne {
            scales
                .iter()
                .zip(runs)
                .map(|(&s, run)| (s, sum(terms, run.iter().map(|r| r.1))))
                .collect()
        } else {
            Vec::new()
        },
        clipped,
        warnings: Vec::new(),
    }
}

/// The lines the command and the prompt print for one observable.
pub(super) fn describe(
    observable: &str,
    e: &Estimate,
    method: Method,
    shots: usize,
    seed: u64,
) -> String {
    let mut out = format!(
        "<{}> with noise, {shots} shots per term (seed {seed})\n",
        observable.trim()
    );
    let _ = writeln!(out, "  ideal      {:>10.6}", e.ideal);
    let _ = writeln!(
        out,
        "  raw        {:>10.6} +- {:.6}",
        e.raw.value, e.raw.error
    );
    let _ = writeln!(
        out,
        "  mitigated  {:>10.6} +- {:.6}   ({})",
        e.mitigated.value,
        e.mitigated.error,
        method.words()
    );
    if !e.scales.is_empty() {
        let each: Vec<String> = e
            .scales
            .iter()
            .map(|(s, m)| format!("{s}x {:.6}", m.value))
            .collect();
        let _ = writeln!(out, "  noise run  {}", each.join(", "));
    }
    if !e.clipped.is_empty() {
        let _ = writeln!(
            out,
            "  clipped to [-1, 1]: {} (the edge of the range, not a measurement: more shots or less noise would help)",
            e.clipped.join(", ")
        );
    }
    for w in &e.warnings {
        let _ = writeln!(out, "  warning: {w}");
    }
    out
}

/// The `"mitigation"` value of `--json`.
pub(super) fn json(
    observables: &[String],
    estimates: &[Estimate],
    method: Method,
    shots: usize,
) -> Json {
    let pair = |m: Measured| [Json::Num(m.value), Json::Num(m.error)];
    let list = observables
        .iter()
        .zip(estimates)
        .map(|(o, e)| {
            let [raw, raw_error] = pair(e.raw);
            let [value, error] = pair(e.mitigated);
            let mut fields = vec![
                ("observable", Json::s(o.trim())),
                ("ideal", Json::Num(e.ideal)),
                ("raw", raw),
                ("raw_error", raw_error),
                ("mitigated", value),
                ("mitigated_error", error),
                (
                    "scales",
                    Json::Arr(
                        e.scales
                            .iter()
                            .map(|&(s, m)| {
                                let [v, err] = pair(m);
                                Json::obj([("scale", Json::n(s)), ("value", v), ("error", err)])
                            })
                            .collect(),
                    ),
                ),
                (
                    "clipped",
                    Json::Arr(e.clipped.iter().map(|c| Json::s(c.clone())).collect()),
                ),
            ];
            if !e.warnings.is_empty() {
                fields.push((
                    "warnings",
                    Json::Arr(e.warnings.iter().map(|w| Json::s(w.clone())).collect()),
                ));
            }
            Json::Obj(
                fields
                    .into_iter()
                    .map(|(k, v)| (k.to_string(), v))
                    .collect(),
            )
        })
        .collect();
    Json::obj([
        (
            "method",
            Json::Arr(method.names().into_iter().map(Json::s).collect()),
        ),
        ("shots", Json::n(shots)),
        ("observables", Json::Arr(list)),
    ])
}
