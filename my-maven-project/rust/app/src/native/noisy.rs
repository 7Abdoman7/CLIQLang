//! One noisy run on the stabilizer or MPS backend (ADR-077): the events of `Session::exec`,
//! in its order, so that the average over runs is what `--density` computes.

use super::super::channels::{self, Clock};
use super::super::{
    Circuit, CondOp, Op, Outcomes, Rng, Signal, WHILE_MAX_ITER, is_loop_control_gate, op_signal,
    resume_at, while_signal,
};
use super::Backend;

struct Run<'a, B> {
    b: &'a mut B,
    meas: &'a mut Outcomes,
    circuit: &'a Circuit,
    rng: &'a mut Rng,
    clock: Option<Clock>,
    approximate: bool,
    approximated: bool,
}

/// Runs the circuit once from the backend's fresh state. Says whether relaxation had to be
/// approximated.
pub(super) fn run<B: Backend>(
    b: &mut B,
    meas: &mut Outcomes,
    circuit: &Circuit,
    rng: &mut Rng,
    approximate: bool,
) -> Result<bool, String> {
    let mut run = Run {
        b,
        meas,
        circuit,
        rng,
        clock: circuit.noise.timed.then(|| Clock::new(circuit.qubits)),
        approximate,
        approximated: false,
    };
    run.list(&circuit.ops)?;
    if let Some((end, waiting)) = run.clock.as_ref().map(Clock::end) {
        for q in waiting {
            run.idle_until(q, end, 0)?;
        }
    }
    Ok(run.approximated)
}

/// The readout errors of the final measurement of every qubit (entry `q` of `bits`).
pub(super) fn misread_all(circuit: &Circuit, bits: &mut [u8], rng: &mut Rng) {
    for (q, bit) in bits.iter_mut().enumerate() {
        let p = circuit.readout(q, 0)[usize::from(*bit)];
        if p > 0.0 && rng.next_f64() < p {
            *bit ^= 1;
        }
    }
}

const PAULIS: [char; 3] = ['X', 'Y', 'Z'];

impl<B: Backend> Run<'_, B> {
    fn chance(&mut self, p: f64) -> bool {
        p > 0.0 && self.rng.next_f64() < p
    }

    /// `X`, `Y` or `Z` on `q` with chance `p`.
    fn depolarize(&mut self, p: f64, q: usize) {
        if self.chance(p) {
            let k = (self.rng.next_u64() >> 16) % 3;
            self.b.pauli(PAULIS[k as usize], q);
        }
    }

    /// One of the 15 two-qubit Paulis on `pair` with chance `p`.
    fn pauli_pair(&mut self, p: f64, pair: [usize; 2]) {
        if !self.chance(p) {
            return;
        }
        let k = ((self.rng.next_u64() >> 16) % 15) as usize + 1;
        for (name, q) in [(k >> 2, pair[0]), (k & 3, pair[1])] {
            if name > 0 {
                self.b.pauli(PAULIS[name - 1], q);
            }
        }
    }

    fn list(&mut self, ops: &[Op]) -> Result<Option<Signal>, String> {
        let mut i = 0;
        while i < ops.len() {
            if let Some(sig) = self.exec(&ops[i])? {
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

    fn block(&mut self, c: &CondOp) -> Result<Option<Signal>, String> {
        let mut iter = 0;
        while c.cond.eval(self.meas) && iter < WHILE_MAX_ITER {
            if let Some(clock) = &mut self.clock {
                clock.barrier();
            }
            if let Some(sig) = self.list(&c.body)? {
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
        Ok(None)
    }

    fn exec(&mut self, op: &Op) -> Result<Option<Signal>, String> {
        if op.info.is_some() {
            // a routing SWAP under `NOISE SWAP`/`LINK`
            let timed = self.circuit.noise.routing && channels::is_routing_step(op);
            let start = if timed {
                self.begin(&op.targets, op.chip_step)?
            } else {
                None
            };
            if let Some(&p) = op.params.first() {
                for &t in &op.targets {
                    self.depolarize(p, t);
                }
            }
            self.chip_errors(op);
            self.end_step(op, start)?;
            return Ok(None);
        }
        if let Some(c) = &op.cond {
            return self.block(c);
        }
        if is_loop_control_gate(&op.gate) {
            return Ok(op_signal(op));
        }
        if op.measure {
            let start = self.begin(&op.targets, op.chip_step)?;
            for (k, &t) in op.targets.iter().enumerate() {
                let mut v = self.b.measure(t, self.rng);
                if self.chance(self.circuit.readout(t, op.chip_step)[usize::from(v)]) {
                    v ^= 1;
                }
                self.meas.note(op, k, v);
            }
            self.end_step(op, start)?;
            return Ok(None);
        }
        let start = if self.circuit.noise.timed {
            self.begin(&channels::qubits_of(op), op.chip_step)?
        } else {
            None
        };
        let across = op.gate == "SWAP" || op.big.is_some();
        if across {
            self.b.apply(op)?;
        }
        for &t in &op.targets {
            if !across {
                self.b.apply_one(op, t)?;
            }
            self.after(op, t)?;
            if !across {
                self.joint(op, t);
            }
        }
        if !op.split {
            for &c in &op.controls {
                self.after(op, c)?;
            }
        }
        if across && let Some(&t) = op.targets.first() {
            self.joint(op, t);
        }
        self.chip_errors(op);
        self.end_step(op, start)?;
        Ok(None)
    }

    /// The errors after a gate on qubit `q` of it.
    fn after(&mut self, op: &Op, q: usize) -> Result<(), String> {
        let circuit = self.circuit;
        let nz = circuit.noise_on(op, q);
        if nz.fid < 0.999_999 {
            self.depolarize((2.0 * (1.0 - nz.fid)).min(1.0), q);
        }
        self.depolarize(nz.dep, q);
        if self.chance(nz.phase) {
            self.b.pauli('Z', q);
        }
        if self.chance(nz.bit) {
            self.b.pauli('X', q);
        }
        if nz.damp > 0.0 {
            let r = self.rng.next_f64();
            self.b.damp(q, nz.damp.min(1.0), r)?;
        }
        if circuit.noise.joint {
            for (ch, p) in circuit.channels(op, 1, q) {
                let r = self.rng.next_f64();
                self.b.kraus(&[q], &ch.with_chance(p), r);
            }
        }
        Ok(())
    }

    /// `NOISE DEP2` and two-qubit channels, after the gate on target `t`.
    fn joint(&mut self, op: &Op, t: usize) {
        let circuit = self.circuit;
        if !circuit.noise.joint {
            return;
        }
        let mut pair: Vec<usize> = match op.gate == "SWAP" || op.big.is_some() {
            true => channels::qubits_of(op),
            false => op.controls.iter().copied().chain([t]).collect(),
        };
        if pair.len() != 2 {
            return;
        }
        pair.sort_unstable();
        self.pauli_pair(circuit.dep2(op), [pair[0], pair[1]]);
        for (ch, p) in circuit.channels(op, 2, usize::MAX) {
            let r = self.rng.next_f64();
            self.b.kraus(&pair, &ch.with_chance(p), r);
        }
    }

    fn chip_errors(&mut self, op: &Op) {
        let circuit = self.circuit;
        let chip = circuit.rules.chip.as_ref();
        let Some(step) = chip.and_then(|c| c.errors(op.chip_step)) else {
            return;
        };
        for &(q, p) in &step.dep1 {
            self.depolarize(p, q);
        }
        for &(a, b, p) in &step.dep2 {
            self.pauli_pair(p, [a, b]);
        }
    }

    fn begin(&mut self, qubits: &[usize], step: u32) -> Result<Option<(f64, u64)>, String> {
        if qubits.is_empty() {
            return Ok(None);
        }
        let Some(start) = self.clock.as_ref().map(|c| c.start(qubits)) else {
            return Ok(None);
        };
        for &q in qubits {
            self.idle_until(q, start, step)?;
        }
        Ok(Some(start))
    }

    fn end_step(&mut self, op: &Op, start: Option<(f64, u64)>) -> Result<(), String> {
        let Some(start) = start else {
            return Ok(());
        };
        let dt = self.circuit.duration(op);
        let qubits = channels::qubits_of(op);
        if !op.measure {
            for &q in &qubits {
                self.relax(q, dt, op.chip_step)?;
            }
        }
        if let Some(c) = &mut self.clock {
            c.done(&qubits, start, dt, op.measure);
        }
        Ok(())
    }

    fn idle_until(&mut self, q: usize, to: (f64, u64), step: u32) -> Result<(), String> {
        let Some(clock) = &mut self.clock else {
            return Ok(());
        };
        let (dt, layers) = clock.wait(q, to);
        self.relax(q, dt, step)?;
        let p = self.circuit.idle(q);
        if p > 0.0 && layers > 0 {
            self.depolarize(channels::idle_chance(p, layers), q);
        }
        Ok(())
    }

    /// `NOISE T1`/`T2` over `dt` nanoseconds.
    fn relax(&mut self, q: usize, dt: f64, step: u32) -> Result<(), String> {
        let Some((t1, t2)) = self.circuit.relaxation(q, step) else {
            return Ok(());
        };
        let (gamma, pz) = channels::relaxation(dt, t1, t2);
        if B::DAMPS || gamma <= 0.0 {
            if gamma > 0.0 {
                let r = self.rng.next_f64();
                self.b.damp(q, gamma, r)?;
            }
            if self.chance(pz) {
                self.b.pauli('Z', q);
            }
            return Ok(());
        }
        if t2 <= t1 {
            // exactly a mixture: reset to 0 with chance gamma, else Z with this chance
            let flip = (1.0 - gamma) * -(-dt * (1.0 / t2 - 1.0 / t1)).exp_m1() / 2.0;
            let r = self.rng.next_f64();
            if r < gamma {
                if self.b.measure(q, self.rng) == 1 {
                    self.b.pauli('X', q);
                }
            } else if r < gamma + flip {
                self.b.pauli('Z', q);
            }
        } else if self.approximate {
            // X and Y each with gamma/4, Z to make coherences decay with T2: this forgets
            // that a relaxing qubit drifts towards 0
            self.approximated = true;
            let side = gamma / 4.0;
            let flip = (-(-dt / t2).exp_m1() / 2.0 - side).max(0.0);
            let r = self.rng.next_f64();
            if r < side {
                self.b.pauli('X', q);
            } else if r < 2.0 * side {
                self.b.pauli('Y', q);
            } else if r < 2.0 * side + flip {
                self.b.pauli('Z', q);
            }
        } else {
            return Err(format!(
                "the stabilizer backend cannot run the relaxation of qubit [{q}]: its T2 ({}) is longer than its T1 ({}), which is not made of Pauli errors and resets. Add --approximate to apply it as Pauli errors, or use --backend mps",
                channels::show_time(t2),
                channels::show_time(t1)
            ));
        }
        Ok(())
    }
}
