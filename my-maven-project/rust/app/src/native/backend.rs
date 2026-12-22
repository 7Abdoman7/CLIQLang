//! Shared driver of the stabilizer and MPS backends (ADR-060): runs a circuit's ops on a
//! backend (gates, mid-circuit measurements, `if`/`while`, `break`/`continue`, as the state
//! vector run does), samples shots, and writes the `--json` or `--expect` result.
//!
//! These backends only start with `--backend stabilizer|mps`; the state vector run and its
//! output are not touched. They refuse `NOISE`.

use std::fmt::Write as _;

use super::mps::{Limits, Mps, MpsBackend};
use super::stabilizer::Stabilizer;
use super::tools::{JsonOpts, jnum, jstr, splitmix};
use super::{
    Circuit, Op, Outcomes, Rng, Signal, WHILE_MAX_ITER, has_measure, is_loop_control_gate, observe,
    op_signal, resume_at, while_signal,
};

pub(super) trait Backend {
    fn apply(&mut self, op: &Op) -> Result<(), String>;
    fn measure(&mut self, q: usize, rng: &mut Rng) -> u8;
    /// Basis states of the current state (entry `q` of a sample is qubit `q`).
    fn sample(&mut self, shots: usize, rng: &mut Rng) -> Vec<Vec<u8>>;
}

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Kind {
    Stabilizer,
    Mps,
}

/// A list of ops on a backend; a signal for a loop outside the list comes back.
fn run_ops<B: Backend>(
    b: &mut B,
    meas: &mut Outcomes,
    ops: &[Op],
    rng: &mut Rng,
) -> Result<Option<Signal>, String> {
    let mut i = 0;
    while i < ops.len() {
        if let Some(sig) = exec(b, meas, &ops[i], rng)? {
            match resume_at(ops, i, sig) {
                Some(j) => {
                    i = j;
                    continue;
                }
                None => return Ok(Some(sig)),
            }
        }
        i += 1;
    }
    Ok(None)
}

fn exec<B: Backend>(
    b: &mut B,
    meas: &mut Outcomes,
    op: &Op,
    rng: &mut Rng,
) -> Result<Option<Signal>, String> {
    if op.info.is_some() {
        return Ok(None);
    }
    if let Some(c) = &op.cond {
        let mut iter = 0;
        while c.cond.eval(meas) && iter < WHILE_MAX_ITER {
            if let Some(sig) = run_ops(b, meas, &c.body, rng)? {
                match while_signal(c, sig) {
                    Some(true) => break,
                    Some(false) => {}
                    None => return Ok(Some(sig)),
                }
            }
            iter += 1;
            if !c.is_while {
                break;
            }
        }
        return Ok(None);
    }
    if is_loop_control_gate(&op.gate) {
        return Ok(op_signal(op));
    }
    if op.measure {
        for &t in &op.targets {
            let v = b.measure(t, rng);
            meas.insert(t, v);
        }
    } else {
        b.apply(op)?;
    }
    Ok(None)
}

fn dynamic(circuit: &Circuit) -> bool {
    has_measure(&circuit.ops) || circuit.ops.iter().any(|o| o.cond.is_some())
}

/// A finished run: the backend, the outcomes of its measurements and the shots.
struct Done<B> {
    b: B,
    measured: Vec<(usize, u8)>,
    samples: Option<Vec<Vec<u8>>>,
}

fn drive<B: Backend>(
    circuit: &Circuit,
    mk: &dyn Fn() -> B,
    o: &JsonOpts,
) -> Result<Done<B>, String> {
    let mut rng = Rng(o.seed | 1);
    let mut b = mk();
    let mut meas = Outcomes::new();
    run_ops(&mut b, &mut meas, &circuit.ops, &mut rng)?;
    let mut measured: Vec<(usize, u8)> = meas.iter().map(|(&q, &v)| (q, v)).collect();
    measured.sort_unstable();
    let mut shot_rng = Rng(splitmix(o.seed) | 1);
    let samples = match o.shots {
        None => None,
        Some(k) if !dynamic(circuit) => Some(b.sample(k, &mut shot_rng)),
        Some(k) => {
            // measurements and blocks make every shot its own run
            let mut all = Vec::with_capacity(k);
            for _ in 0..k {
                let mut s = mk();
                let mut m = Outcomes::new();
                run_ops(&mut s, &mut m, &circuit.ops, &mut shot_rng)?;
                all.extend(s.sample(1, &mut shot_rng));
            }
            Some(all)
        }
    };
    Ok(Done {
        b,
        measured,
        samples,
    })
}

fn refuse_unsupported(circuit: &Circuit, o: &JsonOpts, what: &str) -> Result<(), String> {
    if circuit.noise.any() {
        return Err(format!(
            "NOISE is not supported by the {what} backend: it needs the state vector run (or --density)"
        ));
    }
    if o.qubits.is_some() {
        return Err(format!("--qubits is not available with the {what} backend"));
    }
    Ok(())
}

/// Bit-vector of a sample as a string, in the requested order.
fn bitstring(bits: &[u8], qiskit: bool) -> String {
    let it = bits.iter().map(|&b| if b == 1 { '1' } else { '0' });
    if qiskit {
        it.rev().collect()
    } else {
        it.collect()
    }
}

fn expect_json(items: &[(&String, observe::Expectation)]) -> String {
    let items: Vec<String> = items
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
    format!(",\n  \"expectations\": [\n{}\n  ]", items.join(",\n"))
}

/// The JSON document (`json`) or the `--expect` lines for a run on `kind`.
pub(super) fn run(
    circuit: &Circuit,
    kind: Kind,
    limits: Limits,
    o: &JsonOpts,
    json: bool,
) -> Result<String, String> {
    let n = circuit.qubits;
    let name = if kind == Kind::Stabilizer {
        "stabilizer"
    } else {
        "MPS"
    };
    refuse_unsupported(circuit, o, name)?;
    let mut extra = String::new();
    let mut lines = String::new();
    let mut marginals: Vec<[f64; 2]> = Vec::new();
    let mut exps = Vec::new();
    let samples;
    let measured;
    match kind {
        Kind::Stabilizer => {
            let d = drive(circuit, &|| Stabilizer::new(n), o)?;
            samples = d.samples;
            measured = d.measured;
            let t = std::sync::Mutex::new(d.b.t);
            let ev = |ops: &[(char, usize)]| -> f64 {
                if ops.is_empty() {
                    1.0
                } else {
                    t.lock().map(|mut t| t.expectation(ops)).unwrap_or(0.0)
                }
            };
            for obs in o.expect {
                exps.push((obs, observe::expectation_with(obs, n, o.qiskit, &ev)?));
            }
            if json {
                marginals = (0..n)
                    .map(|q| {
                        let z = ev(&[('Z', q)]);
                        [(1.0 + z) / 2.0, (1.0 - z) / 2.0]
                    })
                    .collect();
                if o.state {
                    let stabs = t.lock().map(|t| t.stabilizers()).unwrap_or_default();
                    let stabs: Vec<String> = stabs
                        .iter()
                        .map(|s| {
                            let (sign, rest) = s.split_at(1);
                            let body: String = if o.qiskit {
                                rest.chars().rev().collect()
                            } else {
                                rest.to_string()
                            };
                            jstr(&format!("{sign}{body}"))
                        })
                        .collect();
                    let _ = writeln!(extra, "  \"stabilizers\": [{}],", stabs.join(", "));
                }
            }
        }
        Kind::Mps => {
            let mut d = drive(
                circuit,
                &|| MpsBackend {
                    m: Mps::new(n, limits),
                },
                o,
            )?;
            samples = d.samples;
            measured = d.measured;
            let mps = &mut d.b.m;
            if json {
                marginals = mps.marginals();
            }
            mps.ready();
            let mps = &*mps;
            let ev = |ops: &[(char, usize)]| -> f64 {
                if ops.is_empty() {
                    mps.expectation(&[])
                } else {
                    mps.expectation(ops)
                }
            };
            for obs in o.expect {
                exps.push((obs, observe::expectation_with(obs, n, o.qiskit, &ev)?));
            }
            if json {
                let _ = writeln!(
                    extra,
                    "  \"bond_dimensions\": [{}],\n  \"max_bond\": {},\n  \"truncation_error\": {},\n  \"fidelity_estimate\": {},",
                    mps.bonds()
                        .iter()
                        .map(usize::to_string)
                        .collect::<Vec<_>>()
                        .join(", "),
                    mps.peak_bond,
                    jnum(mps.truncation_error),
                    jnum(mps.fidelity)
                );
                if o.state && n <= 20 {
                    let amps = mps.statevector();
                    let order = |i: usize| {
                        if o.qiskit {
                            i.reverse_bits() >> (usize::BITS as usize - n)
                        } else {
                            i
                        }
                    };
                    let sv: Vec<String> = (0..amps.len())
                        .map(|i| {
                            let a = amps[order(i)];
                            format!("[{}, {}]", jnum(a.re), jnum(a.im))
                        })
                        .collect();
                    let pr: Vec<String> = (0..amps.len())
                        .map(|i| jnum(amps[order(i)].mag2()))
                        .collect();
                    let _ = write!(
                        extra,
                        "  \"statevector\": [{}],\n  \"probabilities\": [{}],\n",
                        sv.join(", "),
                        pr.join(", ")
                    );
                }
            }
        }
    }
    if !json {
        for (obs, e) in &exps {
            lines.push_str(&observe::describe(obs, e));
        }
        return Ok(lines);
    }
    let mut j = String::from("{\n");
    let _ = writeln!(j, "  \"cliq_version\": \"{}\",", env!("CARGO_PKG_VERSION"));
    let _ = writeln!(
        j,
        "  \"mode\": \"{}\",",
        if kind == Kind::Stabilizer {
            "stabilizer"
        } else {
            "mps"
        }
    );
    let _ = writeln!(j, "  \"qubits\": {n},");
    let _ = writeln!(
        j,
        "  \"bit_order\": \"{}\",",
        if o.qiskit { "qiskit" } else { "q0_leftmost" }
    );
    let _ = writeln!(j, "  \"seed\": {},", o.seed);
    j.push_str(&extra);
    let marg: Vec<String> = marginals
        .iter()
        .map(|[a, b]| format!("[{}, {}]", jnum(*a), jnum(*b)))
        .collect();
    let _ = writeln!(j, "  \"marginals\": [{}],", marg.join(", "));
    let m: Vec<String> = measured
        .iter()
        .map(|(q, v)| format!("\"{q}\": {v}"))
        .collect();
    let _ = write!(j, "  \"measured\": {{{}}}", m.join(", "));
    if !exps.is_empty() {
        j.push_str(&expect_json(&exps));
    }
    if let (Some(k), Some(samples)) = (o.shots, &samples) {
        let mut c = std::collections::BTreeMap::new();
        let mut per_qubit = vec![[0usize; 2]; n];
        for s in samples {
            *c.entry(bitstring(s, o.qiskit)).or_insert(0usize) += 1;
            for (q, slot) in per_qubit.iter_mut().enumerate() {
                slot[usize::from(s[q])] += 1;
            }
        }
        let c: Vec<String> = c.iter().map(|(b, c)| format!("\"{b}\": {c}")).collect();
        let pq: Vec<String> = per_qubit
            .iter()
            .map(|[a, b]| format!("[{a}, {b}]"))
            .collect();
        let _ = write!(
            j,
            ",\n  \"shots\": {k},\n  \"counts\": {{{}}},\n  \"marginal_counts\": [{}]",
            c.join(", "),
            pq.join(", ")
        );
        if o.memory {
            let mem: Vec<String> = samples
                .iter()
                .map(|s| format!("\"{}\"", bitstring(s, o.qiskit)))
                .collect();
            let _ = write!(j, ",\n  \"memory\": [{}]", mem.join(", "));
        }
    }
    j.push_str("\n}\n");
    Ok(j)
}

impl Backend for Stabilizer {
    fn apply(&mut self, op: &Op) -> Result<(), String> {
        Stabilizer::apply_op(self, op)
    }
    fn measure(&mut self, q: usize, rng: &mut Rng) -> u8 {
        Stabilizer::measure_q(self, q, rng)
    }
    fn sample(&mut self, shots: usize, rng: &mut Rng) -> Vec<Vec<u8>> {
        let n = self.t.n();
        self.t
            .sample(shots, rng)
            .into_iter()
            .map(|w| (0..n).map(|q| (w[q / 64] >> (q % 64) & 1) as u8).collect())
            .collect()
    }
}

impl Backend for MpsBackend {
    fn apply(&mut self, op: &Op) -> Result<(), String> {
        MpsBackend::apply_op(self, op)
    }
    fn measure(&mut self, q: usize, rng: &mut Rng) -> u8 {
        self.m.measure(q, rng)
    }
    fn sample(&mut self, shots: usize, rng: &mut Rng) -> Vec<Vec<u8>> {
        self.m.ready();
        self.m.sample(shots, rng)
    }
}

pub(super) fn default_limits(max_bond: Option<usize>, cutoff: Option<f64>) -> Limits {
    Limits {
        max_bond: max_bond.unwrap_or(1024),
        cutoff: cutoff.unwrap_or(1e-16),
    }
}

#[cfg(test)]
#[path = "backend_tests.rs"]
mod tests;
