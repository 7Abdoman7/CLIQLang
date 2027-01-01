//! Density-matrix mode (`--density`; PERF_PLAN.md step 5, ADR-058): the circuit's noise as
//! exact channels instead of sampled trajectories.
//!
//! The density matrix rho of `n` qubits is held as a state of `2n` qubits,
//! `rho[(row << n) | col]`, as QuEST does: qubit `q` is a bit of the row and qubit `n + q`
//! the same bit of the column. A gate U on `q` is U on `q` and conj(U) on `n + q`, and a
//! channel with Kraus operators K is the 4x4 superoperator sum K (x) conj(K) on `(q, n + q)`.
//! Both are ordinary gates for `fusion.rs`, so the same fused kernels evolve rho.
//!
//! The channels are the averages of what a trajectory run samples after every gate, on each of
//! its qubits (`Session::exec`: the targets as written, then the controls), in the same order:
//!
//! * fidelity F: a random Pauli with chance `min(2(1-F), 1)`;
//! * depolarizing p: a random Pauli with chance p;
//! * phase flip p: Z with chance p; bit flip p: X with chance p;
//! * amplitude damping p: the standard channel with gamma = p, of which `State::damp` samples
//!   one of the two Kraus operators.
//!
//! A measurement in the middle of the circuit removes the qubit's coherences (nobody looks at
//! the outcome). `if`/`while` blocks depend on outcomes, so a circuit with them is refused.
//! The readout error (`NOISE MEAS_ERROR`) acts on the final probabilities.

use super::{
    C, Circuit, Mat2, Noise, Op, Register, State, channels, chip_noise, fusion, gate_matrix,
    is_loop_control_gate, op_signal, resume_at,
};

/// Largest density matrix: 4^13 amplitudes, 1 GiB.
pub(super) const MAX_QUBITS: usize = 13;

fn c(re: f64, im: f64) -> C {
    C { re, im }
}

/// `sum_k K_k (x) conj(K_k)` on `(q, n + q)`: row-major 4x4 over `(r << 1) | c`.
fn superop(kraus: &[[[C; 2]; 2]]) -> Vec<C> {
    let mut s = vec![C::ZERO; 16];
    for k in kraus {
        for r1 in 0..2 {
            for c1 in 0..2 {
                for r0 in 0..2 {
                    for c0 in 0..2 {
                        let b = k[c1][c0];
                        let t = k[r1][r0].mul(C {
                            re: b.re,
                            im: -b.im,
                        });
                        let e = &mut s[((r1 << 1) | c1) * 4 + ((r0 << 1) | c0)];
                        *e = e.add(t);
                    }
                }
            }
        }
    }
    s
}

/// The Pauli channel `(1 - px - py - pz) rho + px X rho X + py Y rho Y + pz Z rho Z`.
fn pauli_channel(px: f64, py: f64, pz: f64) -> Vec<C> {
    let s = |p: f64| p.max(0.0).sqrt();
    let o = C::ONE;
    let z = C::ZERO;
    let scale = |m: [[C; 2]; 2], f: f64| m.map(|row| row.map(|e| c(e.re * f, e.im * f)));
    let id = [[o, z], [z, o]];
    let x = [[z, o], [o, z]];
    let y = [[z, c(0.0, -1.0)], [c(0.0, 1.0), z]];
    let zz = [[o, z], [z, c(-1.0, 0.0)]];
    superop(&[
        scale(id, s(1.0 - px - py - pz)),
        scale(x, s(px)),
        scale(y, s(py)),
        scale(zz, s(pz)),
    ])
}

/// The channels a trajectory run samples after a gate on one target, in its order.
fn noise_channels(nz: Noise) -> Vec<Vec<C>> {
    let mut out = Vec::new();
    if nz.fid < 0.999_999 {
        let p = (2.0 * (1.0 - nz.fid)).min(1.0);
        if p > 0.0 {
            out.push(pauli_channel(p / 3.0, p / 3.0, p / 3.0));
        }
    }
    if nz.dep > 0.0 {
        let p = nz.dep.min(1.0);
        out.push(pauli_channel(p / 3.0, p / 3.0, p / 3.0));
    }
    if nz.phase > 0.0 {
        out.push(pauli_channel(0.0, 0.0, nz.phase.min(1.0)));
    }
    if nz.bit > 0.0 {
        out.push(pauli_channel(nz.bit.min(1.0), 0.0, 0.0));
    }
    if nz.damp > 0.0 {
        let g = nz.damp.min(1.0);
        let (o, z) = (C::ONE, C::ZERO);
        out.push(superop(&[
            [[o, z], [z, c((1.0 - g).sqrt(), 0.0)]],
            [[z, c(g.sqrt(), 0.0)], [z, z]],
        ]));
    }
    out
}

/// Relaxation and idle noise on the circuit's clock, as `Session` samples them.
struct Timing<'a> {
    circuit: &'a Circuit,
    clock: Option<channels::Clock>,
}

impl Timing<'_> {
    fn relax(&self, f: &mut fusion::Fuser, rho: &mut State, q: usize, dt: f64, step: u32) {
        let n = self.circuit.qubits;
        let Some((t1, t2)) = self.circuit.relaxation(q, step) else {
            return;
        };
        let (gamma, pz) = channels::relaxation(dt, t1, t2);
        if gamma > 0.0 {
            f.push(rho, fusion::Gate::new(vec![q, n + q], damping(gamma)));
        }
        if pz > 0.0 {
            f.push(
                rho,
                fusion::Gate::new(vec![q, n + q], pauli_channel(0.0, 0.0, pz)),
            );
        }
    }

    fn idle_until(
        &mut self,
        f: &mut fusion::Fuser,
        rho: &mut State,
        q: usize,
        to: (f64, u64),
        step: u32,
    ) {
        let Some(clock) = &mut self.clock else {
            return;
        };
        let (dt, layers) = clock.wait(q, to);
        self.relax(f, rho, q, dt, step);
        let p = self.circuit.idle(q);
        if p > 0.0 && layers > 0 {
            let p = channels::idle_chance(p, layers);
            let n = self.circuit.qubits;
            let s = pauli_channel(p / 3.0, p / 3.0, p / 3.0);
            f.push(rho, fusion::Gate::new(vec![q, n + q], s));
        }
    }

    fn begin(
        &mut self,
        f: &mut fusion::Fuser,
        rho: &mut State,
        qubits: &[usize],
        step: u32,
    ) -> Option<(f64, u64)> {
        if qubits.is_empty() {
            return None;
        }
        let start = self.clock.as_ref()?.start(qubits);
        for &q in qubits {
            self.idle_until(f, rho, q, start, step);
        }
        Some(start)
    }

    fn end_step(
        &mut self,
        f: &mut fusion::Fuser,
        rho: &mut State,
        op: &Op,
        start: Option<(f64, u64)>,
    ) {
        let Some(start) = start else {
            return;
        };
        let dt = self.circuit.duration(op);
        let qubits = channels::qubits_of(op);
        if !op.measure {
            for &q in &qubits {
                self.relax(f, rho, q, dt, op.chip_step);
            }
        }
        if let Some(c) = &mut self.clock {
            c.done(&qubits, start, dt, op.measure);
        }
    }

    fn finish(&mut self, f: &mut fusion::Fuser, rho: &mut State) {
        let Some((end, waiting)) = self.clock.as_ref().map(channels::Clock::end) else {
            return;
        };
        for q in waiting {
            self.idle_until(f, rho, q, end, 0);
        }
    }
}

/// Amplitude damping with `gamma`.
fn damping(gamma: f64) -> Vec<C> {
    let (o, z) = (C::ONE, C::ZERO);
    superop(&[
        [[o, z], [z, c((1.0 - gamma).sqrt(), 0.0)]],
        [[z, c(gamma.sqrt(), 0.0)], [z, z]],
    ])
}

/// `DEP2` and the two-qubit channels of `op` on the gate's pair of qubits.
fn joint(f: &mut fusion::Fuser, rho: &mut State, circuit: &Circuit, op: &Op, mut pair: Vec<usize>) {
    if !circuit.noise.joint || pair.len() != 2 {
        return;
    }
    pair.sort_unstable();
    let n = circuit.qubits;
    let on = vec![pair[0], pair[1], n + pair[0], n + pair[1]];
    let p = circuit.dep2(op);
    if p > 0.0 {
        let s = channels::superoperator(&channels::two_qubit_paulis(p), 4);
        f.push(rho, fusion::Gate::new(on.clone(), s));
    }
    for (ch, p) in circuit.channels(op, 2, usize::MAX) {
        let s = channels::superoperator(&ch.with_chance(p), 4);
        f.push(rho, fusion::Gate::new(on.clone(), s));
    }
}

/// The errors of the chip's own gates that a step is made of.
fn chip_errors(f: &mut fusion::Fuser, rho: &mut State, circuit: &Circuit, op: &Op) {
    let chip = circuit.rules.chip.as_ref();
    let Some(step) = chip.and_then(|c| c.errors(op.chip_step)) else {
        return;
    };
    let n = circuit.qubits;
    for &(q, p) in &step.dep1 {
        let s = pauli_channel(p / 3.0, p / 3.0, p / 3.0);
        f.push(rho, fusion::Gate::new(vec![q, n + q], s));
    }
    for &(a, b, p) in &step.dep2 {
        let s = channels::superoperator(&channels::two_qubit_paulis(p), 4);
        let (a, b) = (a.min(b), a.max(b));
        f.push(rho, fusion::Gate::new(vec![a, b, n + a, n + b], s));
    }
}

/// Evolves |0...0><0...0| through the circuit: the density matrix as a `2n`-qubit state.
pub(super) fn run(circuit: &Circuit) -> Result<State, String> {
    let n = circuit.qubits;
    if n > MAX_QUBITS {
        return Err(format!(
            "--density holds 4^n numbers: at most {MAX_QUBITS} qubits (1 GiB), and this circuit has {n}"
        ));
    }
    if circuit.ops.iter().any(|o| o.cond.is_some()) {
        return Err(
            "--density averages over every measurement outcome, so it cannot follow 'if' or 'while' blocks that read one; run this circuit without --density"
                .into(),
        );
    }
    if chip_noise::unplaced(circuit) {
        return Err("chip noise needs the circuit placed on its chip".into());
    }
    let mut rho = State::zero(2 * n);
    // without rates for one gate or qubit every gate has the same channels
    let everywhere = noise_channels(circuit.noise);
    let dephase = pauli_channel(0.0, 0.0, 0.5);
    let mut f = fusion::Fuser::new(fusion::max_qubits(2 * n));
    let push = |f: &mut fusion::Fuser, rho: &mut State, g: fusion::Gate| {
        let conj = g.conj_shifted(n);
        f.push(rho, g);
        f.push(rho, conj);
    };
    let channel = |f: &mut fusion::Fuser, rho: &mut State, q: usize, s: &[C]| {
        f.push(rho, fusion::Gate::new(vec![q, n + q], s.to_vec()));
    };
    let ops = &circuit.ops;
    let mut timing = Timing {
        circuit,
        clock: circuit.noise.timed.then(|| channels::Clock::new(n)),
    };
    let mut i = 0;
    while i < ops.len() {
        let op: &Op = &ops[i];
        if op.info.is_some() {
            // a routing SWAP under `NOISE SWAP`/`LINK`
            let timed = circuit.noise.routing && channels::is_routing_step(op);
            let start = timed
                .then(|| timing.begin(&mut f, &mut rho, &op.targets, op.chip_step))
                .flatten();
            if let Some(&p) = op.params.first() {
                for &t in &op.targets {
                    channel(
                        &mut f,
                        &mut rho,
                        t,
                        &pauli_channel(p / 3.0, p / 3.0, p / 3.0),
                    );
                }
            }
            chip_errors(&mut f, &mut rho, circuit, op);
            timing.end_step(&mut f, &mut rho, op, start);
            i += 1;
            continue;
        }
        if is_loop_control_gate(&op.gate) {
            // a loop's `break`/`continue` (no outcome decides it here): jump as the run would
            i = op_signal(op)
                .and_then(|sig| resume_at(ops, i, sig))
                .unwrap_or(i + 1);
            continue;
        }
        if op.measure {
            let start = timing.begin(&mut f, &mut rho, &op.targets, op.chip_step);
            for &t in &op.targets {
                channel(&mut f, &mut rho, t, &dephase);
            }
            timing.end_step(&mut f, &mut rho, op, start);
            i += 1;
            continue;
        }
        let gates = fusion::gates(op).ok_or_else(|| {
            format!(
                "--density cannot apply line {} ({}): a qubit appears twice in it",
                op.line,
                op.label()
            )
        })?;
        let noisy = |f: &mut fusion::Fuser, rho: &mut State, t: usize| {
            let own;
            let channels = if circuit.noise.narrow {
                own = noise_channels(circuit.noise_on(op, t));
                &own
            } else {
                &everywhere
            };
            for s in channels {
                channel(f, rho, t, s);
            }
            if circuit.noise.joint {
                for (ch, p) in circuit.channels(op, 1, t) {
                    let s = super::channels::superoperator(&ch.with_chance(p), 2);
                    channel(f, rho, t, &s);
                }
            }
        };
        let start = timing.begin(&mut f, &mut rho, &channels::qubits_of(op), op.chip_step);
        let mut across = false;
        if op.gate == "SWAP" || op.big.is_some() || gates.len() != op.targets.len() {
            // one gate across the targets (or none), then the noise
            for g in gates {
                push(&mut f, &mut rho, g);
            }
            for &t in &op.targets {
                noisy(&mut f, &mut rho, t);
            }
            across = true;
        } else {
            for (g, &t) in gates.into_iter().zip(&op.targets) {
                push(&mut f, &mut rho, g);
                noisy(&mut f, &mut rho, t);
                let pair = op.controls.iter().copied().chain([t]).collect();
                joint(&mut f, &mut rho, circuit, op, pair);
            }
        }
        // the controls of a line cut by a routing SWAP get its noise once, after the last part
        if !op.split {
            for &q in &op.controls {
                noisy(&mut f, &mut rho, q);
            }
        }
        if across {
            let pair = channels::qubits_of(op);
            if op.gate == "SWAP" || op.big.is_some() {
                joint(&mut f, &mut rho, circuit, op, pair);
            } else {
                for &t in &op.targets {
                    let pair = op.controls.iter().copied().chain([t]).collect();
                    joint(&mut f, &mut rho, circuit, op, pair);
                }
            }
        }
        chip_errors(&mut f, &mut rho, circuit, op);
        timing.end_step(&mut f, &mut rho, op, start);
        i += 1;
    }
    timing.finish(&mut f, &mut rho);
    f.flush(&mut rho);
    Ok(rho)
}

/// The qubit whose final value each bit of an OpenQASM program holds (`None`: never written).
/// The density matrix has only the end of the circuit, so a qubit that changes after its
/// measurement no longer tells what was read. A gate it controls, or one with a diagonal matrix
/// on it, leaves it as it was read, unless noise follows the gate.
pub(super) fn end_bits(circuit: &Circuit) -> Result<Vec<Option<usize>>, String> {
    let mut from = vec![None; circuit.bits()];
    for op in &circuit.ops {
        for (k, &b) in op.into.iter().enumerate() {
            from[b] = Some(op.targets[k]);
        }
        let diagonal = |m: &Mat2| m[0][1].mag2() == 0.0 && m[1][0].mag2() == 0.0;
        let keeps = !circuit.noise.any();
        let mat = op.mat.or_else(|| gate_matrix(&op.gate));
        if op.measure || keeps && mat.as_ref().is_some_and(diagonal) {
            continue;
        }
        let changed = |q| op.targets.contains(q) || !keeps && op.controls.contains(q);
        if let Some(b) = from.iter().position(|q| q.as_ref().is_some_and(changed)) {
            return Err(format!(
                "--density counts the end of the circuit, and qubit {} is used again after the measurement into {} (line {}); run it without --density",
                from[b].unwrap_or(0),
                bit_name(&circuit.registers, b),
                op.line
            ));
        }
    }
    Ok(from)
}

/// `c[1]`: bit `b` of the program by its register.
fn bit_name(registers: &[Register], mut b: usize) -> String {
    for r in registers {
        if b < r.size {
            return format!("{}[{b}]", r.name);
        }
        b -= r.size;
    }
    format!("bit {b}")
}

/// The diagonal of rho: the probability of each basis state.
pub(super) fn probabilities(rho: &[C], n: usize) -> Vec<f64> {
    (0..1usize << n).map(|k| rho[(k << n) | k].re).collect()
}

/// `Tr(rho^2)` (rho is Hermitian, so the sum of `|rho_ij|^2`).
pub(super) fn purity(rho: &[C]) -> f64 {
    rho.iter().map(|a| a.mag2()).sum()
}

/// The probabilities a readout reports that reads a 0 of qubit `q` as 1 with chance
/// `error(q)[0]` and a 1 as 0 with chance `error(q)[1]`.
pub(super) fn with_readout_error(
    p: &[f64],
    n: usize,
    error: impl Fn(usize) -> [f64; 2],
) -> Vec<f64> {
    let mut p = p.to_vec();
    for q in 0..n {
        let [e0, e1] = error(q);
        if e0 <= 0.0 && e1 <= 0.0 {
            continue;
        }
        let b = 1usize << (n - 1 - q);
        for k in (0..p.len()).filter(|k| k & b == 0) {
            let (a, c) = (p[k], p[k | b]);
            p[k] = (1.0 - e0) * a + e1 * c;
            p[k | b] = e0 * a + (1.0 - e1) * c;
        }
    }
    p
}

#[cfg(test)]
mod tests {
    use super::super::{observe, parse_circuit};
    use super::*;

    fn rho_of(src: &str) -> (Vec<C>, usize) {
        let c = parse_circuit(src).expect("parses");
        let n = c.qubits;
        (run(&c).expect("runs").amps, n)
    }

    fn expect(src: &str, obs: &str) -> f64 {
        let (rho, n) = rho_of(src);
        observe::expectation_rho(obs, &rho, n, false)
            .expect("observable")
            .value
    }

    #[test]
    fn noiseless_circuits_stay_pure() {
        let (rho, n) = rho_of("H [] [0]\nX [0] [1]\nRy(0.3) [] [2]\nSWAP [] [1,2]\n");
        assert!((purity(&rho) - 1.0).abs() < 1e-12);
        let p = probabilities(&rho, n);
        assert_eq!(p.len(), 1 << n);
        assert!((p.iter().sum::<f64>() - 1.0).abs() < 1e-12);
    }

    #[test]
    fn pauli_channels_are_exact() {
        // depolarizing p after H: <X> = 1 - 4p/3 (p as the original reads it, through f32)
        let p = f64::from(0.3f32);
        assert!(
            (expect("NOISE DEP = 0.3\nH [] [0]\n", "X0") - (1.0 - 4.0 * p / 3.0)).abs() < 1e-12
        );
        // bit flip p after X: P(1) = 1 - p, so <Z> = 2p - 1
        let p = f64::from(0.2f32);
        assert!((expect("NOISE BITFLIP = 0.2\nX [] [0]\n", "Z0") - (2.0 * p - 1.0)).abs() < 1e-12);
        // phase flip p after H: <X> = 1 - 2p
        let p = f64::from(0.1f32);
        assert!(
            (expect("NOISE PHASEFLIP = 0.1\nH [] [0]\n", "X0") - (1.0 - 2.0 * p)).abs() < 1e-12
        );
    }

    #[test]
    fn amplitude_damping_is_the_standard_channel() {
        // X then damping gamma: P(1) = 1 - gamma, <Z> = 2 gamma - 1
        let g = f64::from(0.3f32);
        assert!((expect("NOISE DAMP = 0.3\nX [] [0]\n", "Z0") - (2.0 * g - 1.0)).abs() < 1e-12);
    }

    #[test]
    fn measurement_removes_coherence_and_conditions_are_refused() {
        // H, measure: a classical mixture, <X> = 0
        assert!(expect("H [] [0]\nMEASURE [0]\n", "X0").abs() < 1e-12);
        let c =
            parse_circuit("H [] [0]\nMEASURE [0]\nif [0] == 1:\nX [] [0]\nend\n").expect("parses");
        assert!(run(&c).is_err());
    }

    #[test]
    fn readout_error_mixes_the_probabilities() {
        let p = with_readout_error(&[1.0, 0.0, 0.0, 0.0], 2, |_| [0.1, 0.1]);
        let want = [0.81, 0.09, 0.09, 0.01];
        assert!(p.iter().zip(want).all(|(a, b)| (a - b).abs() < 1e-12));
    }
}
