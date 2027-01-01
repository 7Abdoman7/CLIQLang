//! `NOISE FROM ibm_fez` (ADR-076): the errors of a real chip on a circuit placed on it.
//!
//! The circuit is routed on the chip's working links, and [`annotate`] then gives every step
//! what the chip qubits it runs on would do to it: the errors of the chip's own gates it is
//! made of, how long it takes, how its qubits relax and how they are read. Depolarizing and
//! relaxation are combined as Qiskit Aer's `from_backend` combines them: the reported gate
//! error includes relaxation, so depolarizing is only what relaxation does not explain.

use std::collections::BTreeSet;
use std::rc::Rc;

use super::calibration::{self, BROKEN, Calibration};
use super::route::{self, Chip, Resolved};
use super::{C, Circuit, Mat2, Op, gate_matrix, is_loop_control_gate};

/// What one qubit of the circuit is like where it sits.
#[derive(Clone, PartialEq, Debug)]
struct Site {
    qubit: usize,
    /// `T1` and `T2` in nanoseconds (`T2 <= 2 T1`).
    relax: (f64, f64),
    /// `[0 read as 1, 1 read as 0]`.
    readout: [f64; 2],
}

/// The chip's part in one step of the circuit.
#[derive(Clone, PartialEq, Default, Debug)]
pub(super) struct Step {
    duration: f64,
    sites: Vec<Site>,
    /// Depolarizing with this chance of an X, Y or Z on a qubit.
    pub dep1: Vec<(usize, f64)>,
    /// Two-qubit depolarizing with this chance of one of the 15 Paulis, on a pair.
    pub dep2: Vec<(usize, usize, f64)>,
}

#[derive(Clone, PartialEq)]
pub(super) struct Chipped {
    cal: Rc<Calibration>,
    /// The copy `cliq devices` saved, not the built-in one.
    saved: bool,
    /// Which of the chip's errors are on (the noise report turns them off one at a time).
    pub gates_on: bool,
    pub relax_on: bool,
    pub readout_on: bool,
    /// By `Op::chip_step - 1`; empty until the circuit is placed.
    steps: Vec<Step>,
    /// Each circuit qubit where it ends.
    end: Vec<Site>,
    /// What every run says about this noise.
    pub notes: Vec<String>,
}

impl Chipped {
    pub(super) fn load(name: &str) -> Result<Chipped, String> {
        let (cal, saved) = calibration::load(name)?;
        Ok(Chipped {
            cal: Rc::new(cal),
            saved,
            gates_on: true,
            relax_on: true,
            readout_on: true,
            steps: Vec::new(),
            end: Vec::new(),
            notes: Vec::new(),
        })
    }

    pub(super) fn name(&self) -> &str {
        &self.cal.name
    }

    pub(super) fn date(&self) -> &str {
        &self.cal.date
    }

    /// The chip with the links that work.
    pub(super) fn chip(&self) -> Chip {
        Chip::calibrated(&self.cal.name, self.cal.qubits.len(), self.cal.good_links())
    }

    /// As `draw` lists it.
    pub(super) fn listed(&self) -> String {
        self.described().replacen("noise of", "from", 1)
    }

    /// `ibm_fez: data of 2025-02-26 (a snapshot, not today's machine)`.
    pub(super) fn described(&self) -> String {
        let saved = if self.saved { ", your saved copy" } else { "" };
        format!(
            "noise of {}: data of {}{saved} (a snapshot, not today's machine)",
            self.cal.name, self.cal.date
        )
    }

    fn step(&self, step: u32) -> Option<&Step> {
        self.steps.get((step as usize).checked_sub(1)?)
    }

    fn site(&self, q: usize, step: u32) -> Option<&Site> {
        match self.step(step) {
            Some(s) => s.sites.iter().find(|s| s.qubit == q),
            None => self.end.get(q),
        }
    }

    pub(super) fn duration(&self, step: u32) -> Option<f64> {
        self.step(step).map(|s| s.duration)
    }

    pub(super) fn relaxation(&self, q: usize, step: u32) -> Option<(f64, f64)> {
        let site = self.site(q, step).filter(|_| self.relax_on)?;
        Some(site.relax)
    }

    pub(super) fn readout(&self, q: usize, step: u32) -> [f64; 2] {
        let site = self.site(q, step).filter(|_| self.readout_on);
        site.map_or([0.0; 2], |s| s.readout)
    }

    /// The gate errors of a step.
    pub(super) fn errors(&self, step: u32) -> Option<&Step> {
        self.step(step).filter(|_| self.gates_on)
    }
}

/// Whether the circuit has chip noise that has not been given its chip qubits yet.
pub(super) fn unplaced(circuit: &Circuit) -> bool {
    circuit.noise.chip && circuit.rules.chip.as_ref().is_none_or(|c| c.end.is_empty())
}

/// What a run with chip noise says.
pub(super) fn notes(circuit: &Circuit) -> &[String] {
    circuit.rules.chip.as_ref().map_or(&[], |c| &c.notes)
}

/// The chip a circuit with chip noise is routed on: the one of its noise, without the links
/// that do not work.
pub(super) fn on_chip(circuit: &Circuit, chip: Rc<Chip>) -> Result<Rc<Chip>, String> {
    let Some(noise) = &circuit.rules.chip else {
        return Ok(chip);
    };
    if chip.name != noise.name() {
        return Err(format!(
            "the noise is that of {0}, but the chip is '{1}': write 'CHIP {0}' (or leave the CHIP line out), or take the noise of the chip you want with 'NOISE FROM ibm_...'",
            noise.name(),
            chip.name
        ));
    }
    Ok(Rc::new(noise.chip()))
}

/// A qubit with no gate to share may be placed on a chip qubit that does not work: it moves
/// to the first free one that does. Pinned qubits stay, and [`annotate`] refuses them.
pub(super) fn off_bad(circuit: &Circuit, at: &mut [usize], pins: &[(usize, usize)]) {
    let Some(noise) = &circuit.rules.chip else {
        return;
    };
    let cal = &noise.cal;
    for q in 0..at.len() {
        let bad = |p: usize| !cal.qubits.get(p).is_some_and(calibration::Qubit::usable);
        if pins.iter().any(|p| p.0 == q) || !bad(at[q]) {
            continue;
        }
        if let Some(free) = (0..cal.qubits.len()).find(|&p| !bad(p) && !at.contains(&p)) {
            at[q] = free;
        }
    }
}

// ---- What a gate is made of ------------------------------------------------------------------------

/// The `sx` or `x` pulses a one-qubit gate takes: none when it only turns phases (`Rz` is
/// done in software), one for a half or a quarter turn, else two.
fn pulses(m: &Mat2) -> u32 {
    let tiny = |v: f64| v < 1e-18;
    if tiny(m[0][1].mag2()) && tiny(m[1][0].mag2()) {
        0
    } else if tiny(m[0][0].mag2()) || (m[0][0].mag2() - 0.5).abs() < 1e-9 {
        1
    } else {
        2
    }
}

type M4 = [[C; 4]; 4];

fn product(a: &M4, b: &M4) -> M4 {
    let mut out = [[C::ZERO; 4]; 4];
    for r in 0..4 {
        for c in 0..4 {
            for k in 0..4 {
                out[r][c] = out[r][c].add(a[r][k].mul(b[k][c]));
            }
        }
    }
    out
}

fn determinant(m: &M4) -> C {
    let neg = |c: C| c.scale(-1.0);
    let two =
        |r: usize, a: usize, b: usize| m[r][a].mul(m[r + 1][b]).add(neg(m[r][b].mul(m[r + 1][a])));
    // Laplace expansion along the first two rows
    [
        (0, 1, 2, 3, 1.0),
        (0, 2, 1, 3, -1.0),
        (0, 3, 1, 2, 1.0),
        (1, 2, 0, 3, 1.0),
        (1, 3, 0, 2, -1.0),
        (2, 3, 0, 1, 1.0),
    ]
    .iter()
    .fold(C::ZERO, |s, &(a, b, c, d, sign)| {
        s.add(two(0, a, b).mul(two(2, c, d)).scale(sign))
    })
}

/// How many two-qubit gates of the chip (`cz`, `ecr`: alike in this) a two-qubit unitary
/// needs, by the test of Shende, Bullock and Markov (2004).
fn two_qubit_gates(u: &M4) -> u32 {
    let det = determinant(u);
    // u / det^(1/4) has determinant 1
    let angle = -det.im.atan2(det.re) / 4.0;
    let root = C {
        re: angle.cos(),
        im: angle.sin(),
    };
    let v = u.map(|row| row.map(|e| e.mul(root)));
    let o = C::ONE;
    let z = C::ZERO;
    let m = o.scale(-1.0);
    // Y (x) Y
    let yy: M4 = [[z, z, z, m], [z, z, o, z], [z, o, z, z], [m, z, z, z]];
    let transposed: M4 = std::array::from_fn(|r| std::array::from_fn(|c| v[c][r]));
    let g = product(&product(&v, &yy), &product(&transposed, &yy));
    let trace = (0..4).fold(C::ZERO, |s, k| s.add(g[k][k]));
    let square = product(&g, &g);
    let minus_identity = (0..4).all(|r| {
        (0..4).all(|c| {
            let want = if r == c { m } else { z };
            square[r][c].add(want.scale(-1.0)).mag2() < 1e-16
        })
    });
    if trace.im.abs() < 1e-8 && (trace.re.abs() - 4.0).abs() < 1e-8 {
        0
    } else if trace.mag2() < 1e-16 && minus_identity {
        1
    } else if trace.im.abs() < 1e-8 {
        2
    } else {
        3
    }
}

/// One gate of the circuit (one target of a line), as the chip does it.
struct Made {
    /// Two-qubit gates of the chip for each pair of its qubits.
    pairs: Vec<(usize, usize, u32)>,
    /// `sx`/`x` pulses on each qubit that has some.
    pulses: Vec<(usize, u32)>,
}

fn made_of(op: &Op, qubits: &[usize], ecr: bool) -> Result<Made, String> {
    let refused = || {
        format!(
            "line {}: chip noise does not know how the chip would do this gate on {} qubits: write it with gates on one or two qubits (CCX, CCZ and CSWAP are known)",
            op.line,
            qubits.len()
        )
    };
    let swap = op.gate == "SWAP";
    let mat = op.mat.or_else(|| gate_matrix(&op.gate));
    let controls = op.controls.len();
    Ok(match *qubits {
        [q] => Made {
            pairs: Vec::new(),
            pulses: vec![(q, pulses(&mat.ok_or_else(refused)?))],
        },
        [a, b] => {
            let (o, z) = (C::ONE, C::ZERO);
            let u: M4 = if swap {
                [[o, z, z, z], [z, z, o, z], [z, o, z, z], [z, z, z, o]]
            } else if let Some(big) = &op.big {
                if big.len() != 16 || controls > 0 {
                    return Err(refused());
                }
                std::array::from_fn(|r| std::array::from_fn(|c| big[4 * r + c]))
            } else {
                let m = mat.ok_or_else(refused)?;
                [
                    [o, z, z, z],
                    [z, o, z, z],
                    [z, z, m[0][0], m[0][1]],
                    [z, z, m[1][0], m[1][1]],
                ]
            };
            let n = two_qubit_gates(&u);
            let diagonal = (0..4).all(|r| (0..4).all(|c| r == c || u[r][c].mag2() < 1e-18));
            // CZ is the chip's own on a `cz` chip; any other takes pulses around each
            let local = match n {
                0 => vec![(a, u32::from(!diagonal)), (b, u32::from(!diagonal))],
                1 if diagonal && !ecr => Vec::new(),
                _ if swap => vec![(a, 3), (b, 3)],
                _ => vec![(b, 2 * n)],
            };
            Made {
                pairs: vec![(a, b, n)],
                pulses: local,
            }
        }
        // two controls and an X, Y or Z: six two-qubit gates, as a Toffoli's six CNOTs
        [a, b, c] if controls == 2 && matches!(op.gate.as_str(), "X" | "Y" | "Z") => Made {
            pairs: vec![(a, b, 2), (a, c, 2), (b, c, 2)],
            pulses: vec![(a, 2), (b, 2), (c, 2)],
        },
        // a controlled SWAP: a Toffoli between two CNOTs
        [a, b, c] if controls == 1 && swap => Made {
            pairs: vec![(a, b, 2), (a, c, 2), (b, c, 4)],
            pulses: vec![(a, 2), (b, 3), (c, 3)],
        },
        _ => return Err(refused()),
    })
}

// ---- Errors ----------------------------------------------------------------------------------------

/// The average gate fidelity of `t` nanoseconds of relaxation on one qubit.
fn relaxed(t: f64, (t1, t2): (f64, f64)) -> f64 {
    (3.0 + (-t / t1).exp() + 2.0 * (-t / t2).exp()) / 6.0
}

/// The chance of a Pauli error a chip gate has besides relaxation: the reported average error
/// `error` of a gate of `t` ns on qubits with `relax` (one or two), as Aer's `from_backend`
/// splits it. For one qubit the chance of X, Y or Z, for two of the 15 two-qubit Paulis.
fn pauli_chance(error: f64, t: f64, relax: &[(f64, f64)]) -> f64 {
    let d = f64::from(1u32 << relax.len());
    let fidelity = match *relax {
        [a] => relaxed(t, a),
        [a, b] => {
            // process fidelities of the qubits multiply
            let process = |f: f64| (3.0 * f - 1.0) / 2.0;
            (d * process(relaxed(t, a)) * process(relaxed(t, b)) + 1.0) / (d + 1.0)
        }
        _ => return 0.0,
    };
    let from_relax = 1.0 - fidelity;
    if error <= from_relax {
        return 0.0;
    }
    let error = error.min(d / (d + 1.0));
    let lambda = d * (error - from_relax) / (d * fidelity - 1.0);
    let lambda = lambda.clamp(0.0, d * d / (d * d - 1.0));
    lambda * (d * d - 1.0) / (d * d)
}

/// `n` depolarizing errors of chance `p` in a row, as one (`d`: 2 or 4).
fn repeated(p: f64, n: u32, d: f64) -> f64 {
    let most = (d * d - 1.0) / (d * d);
    most * (1.0 - (1.0 - p / most).max(0.0).powi(n as i32))
}

// ---- Placing ---------------------------------------------------------------------------------------

struct Walk<'a> {
    cal: &'a Calibration,
    /// The chip qubit of each circuit qubit.
    at: Vec<usize>,
    steps: Vec<Step>,
    /// Chip qubits used whose `T2` was cut to `2 T1`.
    clipped: BTreeSet<usize>,
}

impl Walk<'_> {
    fn t1t2(&mut self, q: usize) -> (f64, f64) {
        let p = self.at[q];
        let qubit = self.cal.qubits[p];
        let t1 = qubit.t1_us.unwrap_or(f64::INFINITY);
        let t2 = qubit.t2_us.unwrap_or(2.0 * t1);
        if t2 > 2.0 * t1 {
            self.clipped.insert(p);
        }
        (t1 * 1e3, t2.min(2.0 * t1) * 1e3)
    }

    fn site(&mut self, qubit: usize) -> Site {
        let relax = self.t1t2(qubit);
        let q = self.cal.qubits[self.at[qubit]];
        Site {
            qubit,
            relax,
            readout: [q.read1_when_0.unwrap_or(0.0), q.read0_when_1.unwrap_or(0.0)],
        }
    }

    /// Adds the errors of one gate to `step`; returns how long it takes.
    fn gate(&mut self, made: &Made, line: usize, step: &mut Step) -> Result<f64, String> {
        // the links among the gate's qubits, and their mean for a pair that has none
        let linked: Vec<(f64, f64)> = made
            .pairs
            .iter()
            .filter_map(|&(a, b, _)| self.cal.pair(self.at[a], self.at[b]))
            .filter(|p| p.error < BROKEN)
            .map(|p| (p.error, p.ns))
            .collect();
        let mean = |f: fn(&(f64, f64)) -> f64| {
            linked.iter().map(f).sum::<f64>() / linked.len().max(1) as f64
        };
        let mut time = 0.0;
        for &(a, b, n) in &made.pairs {
            if n == 0 {
                continue;
            }
            if linked.is_empty() {
                return Err(format!(
                    "line {line}: this gate sits on chip qubits of {} with no working link",
                    self.cal.name
                ));
            }
            let (error, ns) = match self.cal.pair(self.at[a], self.at[b]) {
                Some(p) if p.error < BROKEN => (p.error, p.ns),
                _ => (mean(|l| l.0), mean(|l| l.1)),
            };
            time += f64::from(n) * ns;
            let p = pauli_chance(error, ns, &[self.t1t2(a), self.t1t2(b)]);
            if p > 0.0 {
                step.dep2.push((a, b, repeated(p, n, 4.0)));
            }
        }
        let mut local = 0.0f64;
        for &(q, n) in &made.pulses {
            if n == 0 {
                continue;
            }
            let qubit = self.cal.qubits[self.at[q]];
            let ns = qubit.pulse_ns.unwrap_or(0.0);
            local = local.max(f64::from(n) * ns);
            let p = pauli_chance(qubit.pulse_error.unwrap_or(0.0), ns, &[self.t1t2(q)]);
            if p > 0.0 {
                step.dep1.push((q, repeated(p, n, 2.0)));
            }
        }
        Ok(time + local)
    }

    fn step(&mut self, op: &mut Op) -> Result<(), String> {
        let mut step = Step::default();
        let qubits: Vec<usize> = op.targets.iter().chain(&op.controls).copied().collect();
        step.sites = qubits.iter().map(|&q| self.site(q)).collect();
        if op.measure {
            step.duration = op
                .targets
                .iter()
                .filter_map(|&q| self.cal.qubits[self.at[q]].readout_ns)
                .fold(0.0, f64::max);
        } else {
            let joint = op.gate == "SWAP" || op.big.is_some();
            let each: Vec<Vec<usize>> = if joint {
                vec![op.controls.iter().chain(&op.targets).copied().collect()]
            } else {
                op.targets
                    .iter()
                    .map(|&t| op.controls.iter().copied().chain([t]).collect())
                    .collect()
            };
            for group in each {
                let made = made_of(op, &group, self.cal.native == "ecr")?;
                let time = self.gate(&made, op.line, &mut step)?;
                // gates that share their controls follow one another
                if op.controls.is_empty() {
                    step.duration = step.duration.max(time);
                } else {
                    step.duration += time;
                }
            }
        }
        self.push(op, step);
        Ok(())
    }

    fn push(&mut self, op: &mut Op, step: Step) {
        self.steps.push(step);
        op.chip_step = u32::try_from(self.steps.len()).unwrap_or(0);
    }

    /// A routing SWAP: three two-qubit gates on the link, with three pulses on each side. Of
    /// an empty chip qubit nothing is read, so only the circuit's qubits are hit.
    fn swap(&mut self, op: &mut Op) -> Result<(), String> {
        let ends = op
            .targets_raw
            .split_once('-')
            .and_then(|(a, b)| a.parse::<usize>().ok().zip(b.parse::<usize>().ok()));
        let Some((x, y)) = ends else {
            return Err("a routing SWAP lost its chip qubits".into());
        };
        let Some(link) = self.cal.pair(x, y).copied() else {
            return Err(format!("no link {x}-{y} on {}", self.cal.name));
        };
        let moved = op.targets.clone();
        let mut step = Step {
            sites: moved.iter().map(|&q| self.site(q)).collect(),
            ..Step::default()
        };
        let mut relax = [(f64::INFINITY, f64::INFINITY); 2];
        let mut pulse = 0.0f64;
        for (slot, p) in relax.iter_mut().zip([x, y]) {
            let qubit = self.cal.qubits[p];
            let t1 = qubit.t1_us.unwrap_or(f64::INFINITY);
            *slot = (
                t1 * 1e3,
                qubit.t2_us.unwrap_or(2.0 * t1).min(2.0 * t1) * 1e3,
            );
            pulse = pulse.max(qubit.pulse_ns.unwrap_or(0.0));
        }
        step.duration = 3.0 * link.ns + 3.0 * pulse;
        for &q in &moved {
            let qubit = self.cal.qubits[self.at[q]];
            let t = qubit.pulse_ns.unwrap_or(0.0);
            let p = pauli_chance(qubit.pulse_error.unwrap_or(0.0), t, &[self.t1t2(q)]);
            step.dep1.push((q, repeated(p, 3, 2.0)));
        }
        let p = repeated(pauli_chance(link.error, link.ns, &relax), 3, 4.0);
        match *moved.as_slice() {
            [a, b] => step.dep2.push((a, b, p)),
            // 12 of the 15 Paulis of the pair change the one qubit that holds something
            [a] => step.dep1.push((a, p * 12.0 / 15.0)),
            _ => {}
        }
        self.push(op, step);
        for q in moved {
            self.at[q] = if self.at[q] == x { y } else { x };
        }
        Ok(())
    }

    fn list(&mut self, ops: &mut [Op]) -> Result<(), String> {
        // where the qubits were before SWAPs that are undone on the way out of a block
        let mut before: Option<Vec<usize>> = None;
        for op in ops {
            if op.gate == route::ROUTE && op.info.is_some() {
                if op.split && before.is_none() {
                    before = Some(self.at.clone());
                }
                self.swap(op)?;
                continue;
            }
            if let Some(cond) = &mut op.cond {
                // a block leaves the qubits where it found them
                let entry = self.at.clone();
                self.list(&mut cond.body)?;
                self.at = entry;
            } else if is_loop_control_gate(&op.gate) {
                if let Some(at) = before.take() {
                    self.at = at;
                }
            } else if op.info.is_none() {
                self.step(op)?;
            }
            before = None;
        }
        Ok(())
    }
}

/// Gives every step of the routed circuit what the chip does to it.
pub(super) fn annotate(circuit: &mut Circuit, on: &Resolved) -> Result<(), String> {
    let Some(mut noise) = circuit.rules.chip.take() else {
        return Ok(());
    };
    let chip = Rc::make_mut(&mut noise);
    let cal = chip.cal.clone();
    for (q, &p) in on.at.iter().enumerate() {
        if !cal.qubits.get(p).is_some_and(calibration::Qubit::usable) {
            return Err(format!(
                "qubit {q} sits on chip qubit {p} of {}, which is broken or was not measured on {}: put it on another one, as in 'MAP {q}->...', or leave the MAP line out",
                cal.name, cal.date
            ));
        }
    }
    let mut walk = Walk {
        cal: &cal,
        at: on.at.clone(),
        steps: Vec::new(),
        clipped: BTreeSet::new(),
    };
    walk.list(&mut circuit.ops)?;
    let end = (0..circuit.qubits).map(|q| walk.site(q)).collect();
    chip.end = end;
    chip.steps = std::mem::take(&mut walk.steps);

    let mut notes = vec![format!("Note: {}", chip.described())];
    let map = route::map_text(&on.at);
    if on.how != "yours" {
        notes.push(format!(
            "Note: layout on {}, chosen to need few SWAPs and not by error rates: {map}",
            cal.name
        ));
    }
    let broken = cal.pairs.len() - cal.good_links().len();
    if broken > 0 {
        notes.push(format!(
            "Note: {broken} of the {} links of {} are broken or not measured and are routed around",
            cal.pairs.len(),
            cal.name
        ));
    }
    let clipped = walk.clipped.len();
    if clipped > 0 {
        let s = if clipped == 1 { "" } else { "s" };
        notes.push(format!(
            "Note: T2 is above 2*T1 in the data of {clipped} chip qubit{s} used here, and is taken as 2*T1"
        ));
    }
    chip.notes = notes;
    circuit.rules.chip = Some(noise);
    Ok(())
}

#[cfg(test)]
mod tests;
