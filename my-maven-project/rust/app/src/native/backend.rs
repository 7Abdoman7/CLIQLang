//! Shared driver of the stabilizer and MPS backends (ADR-060): runs a circuit's ops on a
//! backend (gates, mid-circuit measurements, `if`/`while`, `break`/`continue`, as the state
//! vector run does), samples shots, and writes the `--json` or `--expect` result.
//!
//! These backends only start with `--backend stabilizer|mps`; the state vector run and its
//! output are not touched. With `NOISE` (ADR-077) every run is one sampled trajectory, with the
//! errors in the order the state vector run takes them (`noisy.rs`).

use std::fmt::Write as _;

use super::mps::{Limits, Mps, MpsBackend};
use super::noise::Source;
use super::stabilizer::Stabilizer;
use super::tools::{JsonOpts, jnum, jstr, push_records, push_shots, splitmix};
use super::{
    C, Circuit, Op, Outcomes, Records, Rng, Signal, WHILE_MAX_ITER, has_measure,
    is_loop_control_gate, observe, op_signal, registers_text, resume_at, while_signal,
};

#[path = "noisy.rs"]
mod noisy;

pub(super) trait Backend {
    fn apply(&mut self, op: &Op) -> Result<(), String>;
    fn measure(&mut self, q: usize, rng: &mut Rng) -> u8;
    /// The gate of `op` on its target `t` alone (not for `SWAP` and `MATRIX:` gates).
    fn apply_one(&mut self, op: &Op, t: usize) -> Result<(), String>;
    /// An error `X`, `Y` or `Z` on qubit `q`.
    fn pauli(&mut self, name: char, q: usize);
    /// Amplitude damping with `gamma`, `r` uniform in `[0, 1)`.
    fn damp(&mut self, q: usize, gamma: f64, r: f64) -> Result<(), String>;
    /// One operator of a `KRAUS:` channel on `qubits` (the first the most significant).
    fn kraus(&mut self, qubits: &[usize], ops: &[Vec<C>], r: f64);
    /// Whether the backend can hold the state after amplitude damping.
    const DAMPS: bool;
    /// Basis states of the current state (entry `q` of a sample is qubit `q`).
    fn sample(&mut self, shots: usize, rng: &mut Rng) -> Vec<Vec<u8>>;
    /// Takes over what another history of the same circuit lost to approximation, where that
    /// is worse than here.
    fn worst(&mut self, _other: &Self) {}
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
        for (k, &t) in op.targets.iter().enumerate() {
            let v = b.measure(t, rng);
            meas.note(op, k, v);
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
    /// The bits of an OpenQASM program after each shot.
    records: Records,
    /// Relaxation was applied as Pauli errors where that is only an approximation.
    approximated: bool,
}

fn drive<B: Backend>(
    circuit: &Circuit,
    mk: &dyn Fn() -> B,
    o: &JsonOpts,
) -> Result<Done<B>, String> {
    let noisy = circuit.noise.any();
    // a seed below a few thousand hardly changes the first numbers (ADR-074)
    let mut rng = Rng(if noisy {
        splitmix(!o.seed) | 1
    } else {
        o.seed | 1
    });
    let mut b = mk();
    let mut meas = Outcomes::default();
    let mut approximated = false;
    if noisy {
        approximated = noisy::run(&mut b, &mut meas, circuit, &mut rng, o.approximate)?;
    } else {
        run_ops(&mut b, &mut meas, &circuit.ops, &mut rng)?;
    }
    let measured = meas.measured();
    let mut records = Records::default();
    let mut shot_rng = Rng(splitmix(o.seed) | 1);
    let samples = match o.shots {
        None => None,
        Some(k) if noisy => {
            // every shot is its own noisy run
            let mut all = Vec::with_capacity(k);
            let started = o.progress.then(std::time::Instant::now);
            for i in 0..k {
                let mut s = mk();
                let mut m = Outcomes::default();
                approximated |= noisy::run(&mut s, &mut m, circuit, &mut shot_rng, o.approximate)?;
                b.worst(&s);
                for mut bits in s.sample(1, &mut shot_rng) {
                    noisy::misread_all(circuit, &mut bits, &mut shot_rng);
                    all.push(bits);
                }
                if !circuit.registers.is_empty() {
                    records.push(registers_text(&circuit.registers, &m.bits));
                }
                if let (0, Some(started)) = (i, started) {
                    let left = started.elapsed().as_secs_f64() * (k - 1) as f64;
                    if left > 5.0 {
                        let _ = std::io::Write::write_fmt(
                            &mut std::io::stderr().lock(),
                            format_args!(
                                "Note: {k} noisy shots, each a full run of the circuit: about {left:.0} s\n"
                            ),
                        );
                    }
                }
            }
            Some(all)
        }
        Some(k) if !dynamic(circuit) => Some(b.sample(k, &mut shot_rng)),
        Some(k) => {
            // measurements and blocks make every shot its own run
            let mut all = Vec::with_capacity(k);
            for _ in 0..k {
                let mut s = mk();
                let mut m = Outcomes::default();
                run_ops(&mut s, &mut m, &circuit.ops, &mut shot_rng)?;
                b.worst(&s);
                all.extend(s.sample(1, &mut shot_rng));
                if !circuit.registers.is_empty() {
                    records.push(registers_text(&circuit.registers, &m.bits));
                }
            }
            Some(all)
        }
    };
    Ok(Done {
        b,
        measured,
        samples,
        records,
        approximated,
    })
}

fn refuse_unsupported(circuit: &Circuit, kind: Kind, o: &JsonOpts) -> Result<(), String> {
    let what = if kind == Kind::Stabilizer {
        "stabilizer"
    } else {
        "MPS"
    };
    if kind == Kind::Stabilizer {
        for (name, source) in circuit.noise_sources() {
            if matches!(source, Source::Damp | Source::Channel(_)) {
                return Err(format!(
                    "the stabilizer backend cannot run {name}: it is not made of Pauli errors and resets, so the state would leave what a tableau can hold; use --backend mps (or the default state vector)"
                ));
            }
        }
    }
    if o.qubits.is_some() {
        return Err(format!("--qubits is not available with the {what} backend"));
    }
    Ok(())
}

/// Bit-vector of a sample as a string, in the requested order.
fn bitstring(bits: &[u8]) -> String {
    bits.iter()
        .map(|&b| if b == 1 { '1' } else { '0' })
        .collect()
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
    refuse_unsupported(circuit, kind, o)?;
    let approximated;
    let mut extra = String::new();
    let mut lines = String::new();
    let mut marginals: Vec<[f64; 2]> = Vec::new();
    let mut exps = Vec::new();
    let samples;
    let records;
    let measured;
    match kind {
        Kind::Stabilizer => {
            let d = drive(circuit, &|| Stabilizer::new(n), o)?;
            approximated = d.approximated;
            samples = d.samples;
            records = d.records;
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
            approximated = d.approximated;
            samples = d.samples;
            records = d.records;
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
        if approximated {
            lines.push_str("approximate: T2 is longer than T1, and that relaxation was applied as Pauli errors\n");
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
    if approximated {
        j.push_str("  \"approximate\": true,\n");
    }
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
    if let Some(samples) = &samples {
        let mut per_qubit = vec![[0usize; 2]; n];
        for s in samples {
            for (slot, &v) in per_qubit.iter_mut().zip(s) {
                slot[usize::from(v)] += 1;
            }
        }
        let registers = &circuit.registers;
        if registers.is_empty() {
            push_shots(
                &mut j,
                o,
                registers,
                samples.iter(),
                |s| bitstring(s),
                &per_qubit,
            );
        } else {
            push_records(&mut j, o, registers, &records, &per_qubit);
        }
    }
    j.push_str("\n}\n");
    Ok(j)
}

impl Backend for Stabilizer {
    const DAMPS: bool = false;
    fn apply_one(&mut self, op: &Op, t: usize) -> Result<(), String> {
        Stabilizer::apply_target(self, op, t)
    }
    fn pauli(&mut self, name: char, q: usize) {
        self.t.pauli(name, q);
    }
    fn damp(&mut self, _q: usize, _gamma: f64, _r: f64) -> Result<(), String> {
        Err("the stabilizer backend cannot apply amplitude damping: use --backend mps".into())
    }
    fn kraus(&mut self, _qubits: &[usize], _ops: &[Vec<C>], _r: f64) {
        // refused before the run
    }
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
    fn worst(&mut self, other: &Self) {
        let (m, o) = (&mut self.m, &other.m);
        m.truncation_error = m.truncation_error.max(o.truncation_error);
        m.fidelity = m.fidelity.min(o.fidelity);
        m.peak_bond = m.peak_bond.max(o.peak_bond);
    }
    const DAMPS: bool = true;
    fn apply_one(&mut self, op: &Op, t: usize) -> Result<(), String> {
        MpsBackend::apply_target(self, op, t)
    }
    fn pauli(&mut self, name: char, q: usize) {
        self.m.pauli(name, q);
    }
    fn damp(&mut self, q: usize, gamma: f64, r: f64) -> Result<(), String> {
        self.m.damp(q, gamma, r);
        Ok(())
    }
    fn kraus(&mut self, qubits: &[usize], ops: &[Vec<C>], r: f64) {
        self.m.kraus(qubits, ops, r);
    }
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
