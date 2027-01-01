//! The physics behind the noise of ADR-074: relaxation over time, idle layers, the joint
//! two-qubit Pauli error and the user's own Kraus channels, as the trajectories sample them
//! and the density matrix applies them, and the clock both schedule gates with.

use super::{C, Op, eval_entry, is_ident, matrix_element, matrix_tokens, route};

// ---- Times ----------------------------------------------------------------------------------------

/// How long gates take without a `NOISE TIME` line, in nanoseconds: the medians of IBM's
/// Heron chips. A gate on three or more qubits takes six two-qubit gates (a Toffoli's CNOTs).
pub(super) const TIME_1Q: f64 = 32.0;
pub(super) const TIME_2Q: f64 = 68.0;
pub(super) const TIME_3Q: f64 = 6.0 * TIME_2Q;
pub(super) const TIME_MEAS: f64 = 2300.0;

/// `100us`, `32 ns` or `1.5ms` in nanoseconds; `None` without a unit or a number.
pub(super) fn parse_time(text: &str) -> Option<f64> {
    let lower = text.trim().to_ascii_lowercase();
    let (number, unit) = [("ns", 1.0), ("us", 1e3), ("ms", 1e6)]
        .iter()
        .find_map(|(u, f)| lower.strip_suffix(u).map(|n| (n.trim_end(), *f)))?;
    if !number.bytes().next()?.is_ascii_digit() && !number.starts_with('.') {
        return None;
    }
    let v = number.parse::<f64>().ok()? * unit;
    // about eleven days: past any experiment, and sums of times stay finite
    (v <= 1e15).then_some(v)
}

/// A time as it would be typed.
pub(super) fn show_time(ns: f64) -> String {
    let (v, unit) = if ns >= 1e6 {
        (ns / 1e6, "ms")
    } else if ns >= 1e3 {
        (ns / 1e3, "us")
    } else {
        (ns, "ns")
    };
    format!("{}{unit}", super::draw::short_number(v))
}

/// What `dt` nanoseconds do to a qubit with these `T1` and `T2` (`T2 <= 2 T1`): amplitude
/// damping with `gamma = 1 - exp(-dt/T1)`, then a Z flip with chance
/// `(1 - exp(-dt/Tphi)) / 2`, where `1/Tphi = 1/T2 - 1/(2 T1)`.
pub(super) fn relaxation(dt: f64, t1: f64, t2: f64) -> (f64, f64) {
    let gamma = -(-dt / t1).exp_m1();
    let dephase = (1.0 / t2 - 0.5 / t1).max(0.0);
    (gamma, -0.5 * (-dt * dephase).exp_m1())
}

/// The chance of an X, Y or Z after `layers` idle layers of depolarizing `p` each.
pub(super) fn idle_chance(p: f64, layers: u64) -> f64 {
    if layers == 1 {
        return p;
    }
    let keep = (1.0 - 4.0 * p / 3.0).powi(i32::try_from(layers).unwrap_or(i32::MAX));
    (0.75 * (1.0 - keep)).clamp(0.0, 1.0)
}

// ---- The clock ------------------------------------------------------------------------------------

/// The qubits an op acts on, one list for each gate it applies together: a gate with
/// controls on several targets is one gate for each target, as it is applied. Without
/// controls several targets are separate gates side by side.
pub(super) fn groups(op: &Op) -> Vec<Vec<usize>> {
    if op.gate == "SWAP" || op.big.is_some() {
        return vec![op.controls.iter().chain(&op.targets).copied().collect()];
    }
    op.targets
        .iter()
        .map(|&t| op.controls.iter().copied().chain([t]).collect())
        .collect()
}

/// Every qubit of an op: the targets as written, then the controls.
pub(super) fn qubits_of(op: &Op) -> Vec<usize> {
    op.targets.iter().chain(&op.controls).copied().collect()
}

/// When each qubit is free again. Gates start as early as their qubits allow (as `map`
/// counts depth: one layer for each step of the circuit).
#[derive(Clone, Default)]
pub(super) struct Clock {
    at: Vec<f64>,
    layer: Vec<u64>,
    /// Measured and not touched since: nothing happens to it that anything would see.
    read: Vec<bool>,
    /// No step starts before this: a block waits for the outcomes it reads.
    floor: (f64, u64),
}

impl Clock {
    pub fn new(qubits: usize) -> Clock {
        Clock {
            at: vec![0.0; qubits],
            layer: vec![0; qubits],
            read: vec![false; qubits],
            floor: (0.0, 0),
        }
    }

    /// When a step on `qubits` starts: its time and its layer.
    pub fn start(&self, qubits: &[usize]) -> (f64, u64) {
        qubits.iter().fold(self.floor, |(t, l), &q| {
            (t.max(self.at[q]), l.max(self.layer[q]))
        })
    }

    /// Lets qubit `q` wait until `(at, layer)`: how long it idles, and for how many layers.
    pub fn wait(&mut self, q: usize, (at, layer): (f64, u64)) -> (f64, u64) {
        let idle = (
            (at - self.at[q]).max(0.0),
            layer.saturating_sub(self.layer[q]),
        );
        self.at[q] = at;
        self.layer[q] = layer;
        idle
    }

    /// The step that started at `start` and took `duration` is done.
    pub fn done(&mut self, qubits: &[usize], start: (f64, u64), duration: f64, measured: bool) {
        for &q in qubits {
            self.at[q] = start.0 + duration;
            self.layer[q] = start.1 + 1;
            self.read[q] = measured;
        }
    }

    pub fn barrier(&mut self) {
        let all: Vec<usize> = (0..self.at.len()).collect();
        self.floor = self.start(&all);
    }

    /// The end of the circuit, and the qubits that still wait for it.
    pub fn end(&self) -> ((f64, u64), Vec<usize>) {
        let all: Vec<usize> = (0..self.at.len()).collect();
        let end = self.start(&all);
        (end, all.into_iter().filter(|&q| !self.read[q]).collect())
    }
}

/// Whether the op is a routing SWAP that takes time: three two-qubit gates.
pub(super) fn routing_time(op: &Op) -> Option<f64> {
    (op.gate == route::ROUTE && !op.targets.is_empty()).then_some(3.0 * TIME_2Q)
}

// ---- Kraus channels -------------------------------------------------------------------------------

/// `KRAUS: name = [..] [..]`: a channel on one or two qubits, its operators row-major with
/// the lowest qubit the most significant bit (as a `MATRIX:` gate).
#[derive(Clone, PartialEq)]
pub(super) struct Channel {
    pub name: String,
    /// 1 or 2.
    pub qubits: usize,
    ops: Vec<Vec<C>>,
}

/// More operators than a two-qubit channel can need.
const MAX_OPERATORS: usize = 16;

/// How far the sum of `K^dag K` may be from the identity.
const TOLERANCE: f64 = 1e-8;

impl Channel {
    /// What follows `KRAUS:`. The error has no line number: the caller names it.
    pub fn parse(rest: &str) -> Result<Channel, String> {
        let form =
            "write 'KRAUS: NAME = [a b c d] [e f g h]', one list for each operator, row by row";
        let (name, body) = rest
            .split_once('=')
            .ok_or_else(|| format!("has no '=': {form}"))?;
        let name = name.trim();
        if !is_ident(name) {
            return Err(format!("needs a name of letters, digits and '_': {form}"));
        }
        let mut body = body.trim();
        let mut ops: Vec<Vec<C>> = Vec::new();
        while !body.is_empty() {
            let inner = body
                .strip_prefix('[')
                .and_then(|b| b.split_once(']'))
                .filter(|(inner, _)| !inner.contains('['));
            let Some((inner, after)) = inner else {
                return Err(format!("is not a row of lists: {form}"));
            };
            body = after.trim_start().trim_start_matches(',').trim_start();
            let tokens = matrix_tokens(inner);
            if tokens.len() != 4 && tokens.len() != 16 {
                return Err(format!(
                    "has a list of {} numbers: an operator on one qubit has 4, on two qubits 16",
                    tokens.len()
                ));
            }
            let m = tokens
                .iter()
                .map(|t| {
                    matrix_element(t)
                        .or_else(|| eval_entry(t))
                        .filter(|v| v.re.is_finite() && v.im.is_finite())
                        .ok_or_else(|| "has an entry that is not a number".to_string())
                })
                .collect::<Result<Vec<C>, String>>()?;
            if ops.first().is_some_and(|o| o.len() != m.len()) {
                return Err("mixes lists of 4 and of 16 numbers".into());
            }
            ops.push(m);
            if ops.len() > MAX_OPERATORS {
                return Err(format!("has more than {MAX_OPERATORS} operators"));
            }
        }
        let Some(first) = ops.first() else {
            return Err(format!("has no operators: {form}"));
        };
        let d = if first.len() == 4 { 2 } else { 4 };
        let mut worst = 0.0f64;
        for r in 0..d {
            for c in 0..d {
                let mut sum = C::ZERO;
                for k in &ops {
                    for i in 0..d {
                        let a = k[i * d + r];
                        let conj = C {
                            re: a.re,
                            im: -a.im,
                        };
                        sum = sum.add(conj.mul(k[i * d + c]));
                    }
                }
                let want = if r == c { 1.0 } else { 0.0 };
                let off = (sum.re - want).hypot(sum.im);
                // a sum of huge entries is not a number, and must not pass
                if !off.is_finite() {
                    worst = f64::INFINITY;
                }
                worst = worst.max(off);
            }
        }
        if worst > TOLERANCE {
            return Err(format!(
                "is not a channel: the sum of K^dag K over its operators is off from the identity by {worst:.3e} (at most 1e-8)"
            ));
        }
        Ok(Channel {
            name: name.to_string(),
            qubits: d / 2,
            ops,
        })
    }

    /// The operators of "this channel with chance `p`".
    pub fn with_chance(&self, p: f64) -> Vec<Vec<C>> {
        let d = 1 << self.qubits;
        let scale = |m: &[C], f: f64| -> Vec<C> { m.iter().map(|v| v.scale(f)).collect() };
        let mut out: Vec<Vec<C>> = self.ops.iter().map(|k| scale(k, p.sqrt())).collect();
        if p < 1.0 {
            let mut id = vec![C::ZERO; d * d];
            for i in 0..d {
                id[i * d + i] = C::ONE;
            }
            out.push(scale(&id, (1.0 - p).sqrt()));
        }
        out
    }

    /// Applies one operator, drawn with the chance the state gives it (`r` uniform in
    /// `[0, 1)`), and normalises. `bits` are the index bits of the qubits, the most
    /// significant of the operator first. Returns which operator it was.
    pub fn sample(&self, amps: &mut [C], bits: &[usize], r: f64) -> usize {
        let d = 1usize << bits.len();
        let all: usize = bits.iter().sum();
        let offs: Vec<usize> = (0..d)
            .map(|j| {
                bits.iter()
                    .enumerate()
                    .filter(|(p, _)| j >> (bits.len() - 1 - p) & 1 == 1)
                    .map(|(_, b)| b)
                    .sum()
            })
            .collect();
        // the qubits' reduced density matrix, from which each operator's chance follows
        let mut rho = vec![C::ZERO; d * d];
        let mut v = vec![C::ZERO; d];
        for base in (0..amps.len()).filter(|b| b & all == 0) {
            for (slot, o) in v.iter_mut().zip(&offs) {
                *slot = amps[base | o];
            }
            for i in 0..d {
                for j in 0..d {
                    let conj = C {
                        re: v[j].re,
                        im: -v[j].im,
                    };
                    rho[i * d + j] = rho[i * d + j].add(v[i].mul(conj));
                }
            }
        }
        let weights: Vec<f64> = self
            .ops
            .iter()
            .map(|k| {
                // Tr(K rho K^dag)
                let mut w = 0.0;
                for row in 0..d {
                    for i in 0..d {
                        for j in 0..d {
                            let b = k[row * d + j];
                            let conj = C {
                                re: b.re,
                                im: -b.im,
                            };
                            w += k[row * d + i].mul(rho[i * d + j]).mul(conj).re;
                        }
                    }
                }
                w.max(0.0)
            })
            .collect();
        let total: f64 = weights.iter().sum();
        let mut left = r * total;
        let mut pick = weights.iter().rposition(|&w| w > 0.0).unwrap_or(0);
        for (k, &w) in weights.iter().enumerate() {
            if left < w {
                pick = k;
                break;
            }
            left -= w;
        }
        // the state's norm is the total, whatever the operators add up to
        let norm = 1.0 / (weights[pick] / total).sqrt() / total.sqrt();
        let m = &self.ops[pick];
        for base in (0..amps.len()).filter(|b| b & all == 0) {
            for (slot, o) in v.iter_mut().zip(&offs) {
                *slot = amps[base | o];
            }
            for (row, o) in offs.iter().enumerate() {
                let mut acc = C::ZERO;
                for (x, a) in m[row * d..(row + 1) * d].iter().zip(&v) {
                    acc = acc.add(x.mul(*a));
                }
                amps[base | o] = acc.scale(norm);
            }
        }
        pick
    }
}

/// `sum_k K_k (x) conj(K_k)` for operators of side `d`: row-major over `(row, column)` of
/// the density matrix.
pub(super) fn superoperator(kraus: &[Vec<C>], d: usize) -> Vec<C> {
    let mut s = vec![C::ZERO; d * d * d * d];
    for k in kraus {
        for r1 in 0..d {
            for c1 in 0..d {
                for r0 in 0..d {
                    for c0 in 0..d {
                        let b = k[c1 * d + c0];
                        let t = k[r1 * d + r0].mul(C {
                            re: b.re,
                            im: -b.im,
                        });
                        let e = &mut s[(r1 * d + c1) * d * d + r0 * d + c0];
                        *e = e.add(t);
                    }
                }
            }
        }
    }
    s
}

/// The operators of the two-qubit depolarizing error: each of the 15 Pauli pairs with chance
/// `p/15`.
pub(super) fn two_qubit_paulis(p: f64) -> Vec<Vec<C>> {
    let (o, z) = (C::ONE, C::ZERO);
    let (i, mi) = (C { re: 0.0, im: 1.0 }, C { re: 0.0, im: -1.0 });
    let one = [
        [o, z, z, o],
        [z, o, o, z],
        [z, mi, i, z],
        [o, z, z, C { re: -1.0, im: 0.0 }],
    ];
    let mut out = Vec::with_capacity(16);
    for (a, pa) in one.iter().enumerate() {
        for (b, pb) in one.iter().enumerate() {
            let chance = if a == 0 && b == 0 { 1.0 - p } else { p / 15.0 };
            let f = chance.max(0.0).sqrt();
            let mut m = vec![C::ZERO; 16];
            for r in 0..4 {
                for c in 0..4 {
                    m[r * 4 + c] = pa[(r >> 1) * 2 + (c >> 1)]
                        .mul(pb[(r & 1) * 2 + (c & 1)])
                        .scale(f);
                }
            }
            out.push(m);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn times_need_a_unit() {
        assert_eq!(parse_time("100us"), Some(100_000.0));
        assert_eq!(parse_time("32 ns"), Some(32.0));
        assert_eq!(parse_time("1.5MS"), Some(1_500_000.0));
        for bad in [
            "100", "us", "-1us", "infus", "nanns", "1e999ms", "1e10ms", "1 s",
        ] {
            assert_eq!(parse_time(bad), None, "{bad}");
        }
        assert_eq!(show_time(2300.0), "2.3us");
    }

    #[test]
    fn relaxation_keeps_the_textbook_decay() {
        let (t, t1, t2) = (3.0f64, 10.0, 7.0);
        let (gamma, pz) = relaxation(t, t1, t2);
        assert!((gamma - (1.0 - (-t / t1).exp())).abs() < 1e-15);
        // damping shrinks a coherence by sqrt(1 - gamma), the flip by 1 - 2 pz
        let coherence = (1.0 - gamma).sqrt() * (1.0 - 2.0 * pz);
        assert!((coherence - (-t / t2).exp()).abs() < 1e-15);
        // T2 = 2 T1 leaves no pure dephasing
        assert!(relaxation(t, t1, 2.0 * t1).1.abs() < 1e-15);
    }

    #[test]
    fn idle_layers_compose() {
        let p = 0.1;
        let twice = idle_chance(p, 2);
        // an error in one layer only, or two different ones
        let want = 2.0 * p * (1.0 - p) + p * p * (2.0 / 3.0);
        assert!((twice - want).abs() < 1e-15);
    }
}
