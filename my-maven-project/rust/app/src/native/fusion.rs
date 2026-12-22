//! Gate fusion (PERF_PLAN.md step 4, ADR-058). At 20+ qubits a gate costs one pass over the
//! whole state in memory, so the way to go faster is fewer passes: neighbouring gates are
//! multiplied into one dense matrix on at most `max` qubits, as qsim and Qiskit Aer do, and
//! that matrix is applied in a single pass.
//!
//! Open blocks act on disjoint sets of qubits, so they commute with one another. A new gate
//! joins (and merges) the open blocks that share a qubit with it while the union stays within
//! `max` qubits; otherwise those blocks are applied to the state first and the gate starts a
//! block of its own. A block whose matrix is diagonal is applied as one multiply per
//! amplitude.
//!
//! Fused matrices are products of the gates' own matrices, so amplitudes differ from the
//! gate-by-gate run only by rounding (a few units in the last place, far inside 1e-12).

use super::{C, Op, State, gate_matrix, kernels};

/// One gate as a unitary on `qubits` (ascending; the lowest qubit is the most significant
/// bit of the matrix index), row-major `2^k x 2^k`.
pub(super) struct Gate {
    qubits: Vec<usize>,
    m: Vec<C>,
}

impl Gate {
    /// `m` (row-major, `2^k x 2^k`) on `qubits` (ascending, the lowest the most significant
    /// bit of the matrix index).
    pub(super) fn new(qubits: Vec<usize>, m: Vec<C>) -> Gate {
        debug_assert_eq!(m.len(), 1 << (2 * qubits.len()));
        Gate { qubits, m }
    }

    /// The complex conjugate of the gate, on qubits `by` higher (a density matrix's column
    /// half, `density.rs`).
    pub(super) fn conj_shifted(&self, by: usize) -> Gate {
        Gate {
            qubits: self.qubits.iter().map(|q| q + by).collect(),
            m: self
                .m
                .iter()
                .map(|c| C {
                    re: c.re,
                    im: -c.im,
                })
                .collect(),
        }
    }
}

/// Local bit of `qubit` in a matrix on `qubits` (ascending, lowest qubit most significant).
fn local_bit(qubits: &[usize], qubit: usize) -> usize {
    let p = qubits
        .iter()
        .position(|&q| q == qubit)
        .expect("qubit in block");
    1 << (qubits.len() - 1 - p)
}

/// Applies `g` (on `gq`, a subset of `qubits`) to every column of `m` (on `qubits`).
fn apply_sub(m: &mut [C], qubits: &[usize], gq: &[usize], g: &[C]) {
    let dim = 1usize << qubits.len();
    let gdim = 1usize << gq.len();
    let gbits: Vec<usize> = gq.iter().map(|&q| local_bit(qubits, q)).collect();
    let all: usize = gbits.iter().sum();
    let offs: Vec<usize> = (0..gdim)
        .map(|j| {
            gbits
                .iter()
                .enumerate()
                .filter(|(p, _)| j >> (gq.len() - 1 - p) & 1 == 1)
                .map(|(_, b)| b)
                .sum()
        })
        .collect();
    let mut v = vec![C::ZERO; gdim];
    for col in 0..dim {
        for base in (0..dim).filter(|b| b & all == 0) {
            for (slot, o) in v.iter_mut().zip(&offs) {
                *slot = m[(base | o) * dim + col];
            }
            for (r, o) in offs.iter().enumerate() {
                let mut acc = C::ZERO;
                for (c, x) in g[r * gdim..(r + 1) * gdim].iter().zip(&v) {
                    acc = acc.add(c.mul(*x));
                }
                m[(base | o) * dim + col] = acc;
            }
        }
    }
}

/// `m` (on `sub`) as a matrix on `qubits` (a superset): identity on the other qubits.
fn embed(m: &[C], sub: &[usize], qubits: &[usize]) -> Vec<C> {
    let dim = 1usize << qubits.len();
    let sdim = 1usize << sub.len();
    let sbits: Vec<usize> = sub.iter().map(|&q| local_bit(qubits, q)).collect();
    let all: usize = sbits.iter().sum();
    let k = sub.len();
    let spread = |j: usize| -> usize {
        sbits
            .iter()
            .enumerate()
            .filter(|(p, _)| j >> (k - 1 - p) & 1 == 1)
            .map(|(_, b)| b)
            .sum()
    };
    let offs: Vec<usize> = (0..sdim).map(spread).collect();
    let mut out = vec![C::ZERO; dim * dim];
    for base in (0..dim).filter(|b| b & all == 0) {
        for (r, ro) in offs.iter().enumerate() {
            for (c, co) in offs.iter().enumerate() {
                out[(base | ro) * dim + (base | co)] = m[r * sdim + c];
            }
        }
    }
    out
}

fn identity(dim: usize) -> Vec<C> {
    let mut m = vec![C::ZERO; dim * dim];
    for i in 0..dim {
        m[i * dim + i] = C::ONE;
    }
    m
}

/// A 2x2 matrix on `target` controlled by `controls`, as a gate on all of them.
fn controlled(m2: &[[C; 2]; 2], controls: &[usize], target: usize) -> Option<Gate> {
    let mut qubits: Vec<usize> = controls.to_vec();
    qubits.push(target);
    qubits.sort_unstable();
    if qubits.windows(2).any(|w| w[0] == w[1]) {
        return None;
    }
    let dim = 1usize << qubits.len();
    let tb = local_bit(&qubits, target);
    let cm: usize = controls.iter().map(|&q| local_bit(&qubits, q)).sum();
    let mut m = identity(dim);
    for i in (0..dim).filter(|i| i & tb == 0 && i & cm == cm) {
        let j = i | tb;
        m[i * dim + i] = m2[0][0];
        m[i * dim + j] = m2[0][1];
        m[j * dim + i] = m2[1][0];
        m[j * dim + j] = m2[1][1];
    }
    Some(Gate { qubits, m })
}

/// The gates `op` applies, in order, or `None` when it is not a plain unitary this module
/// can take (measurement, block, loop control, info line, odd qubit lists).
pub(super) fn gates(op: &Op) -> Option<Vec<Gate>> {
    if op.measure || op.cond.is_some() || op.info.is_some() || op.loop_id.is_some() {
        return None;
    }
    if super::is_loop_control_gate(&op.gate) || op.targets.is_empty() {
        return None;
    }
    if op.gate == "SWAP" {
        let (a, b) = (op.targets[0], op.targets[1]);
        let (o, z) = (C::ONE, C::ZERO);
        let x = [[z, o], [o, z]];
        // swap = CX(a->b) CX(b->a) CX(a->b), each with the op's own controls as well
        let with = |extra: usize| {
            let mut c = op.controls.clone();
            c.push(extra);
            c
        };
        let g1 = controlled(&x, &with(a), b)?;
        let g2 = controlled(&x, &with(b), a)?;
        let qubits = g1.qubits.clone();
        let mut m = identity(1 << qubits.len());
        for g in [&g1, &g2, &g1] {
            apply_sub(&mut m, &qubits, &g.qubits, &g.m);
        }
        return Some(vec![Gate { qubits, m }]);
    }
    if let Some(big) = &op.big {
        let mut ts = op.targets.clone();
        ts.sort_unstable();
        let mut qubits: Vec<usize> = ts.iter().chain(&op.controls).copied().collect();
        qubits.sort_unstable();
        if qubits.windows(2).any(|w| w[0] == w[1]) {
            return None;
        }
        let k = ts.len();
        let dim = 1usize << qubits.len();
        let tbits: Vec<usize> = ts.iter().map(|&q| local_bit(&qubits, q)).collect();
        let all: usize = tbits.iter().sum();
        let cm: usize = op.controls.iter().map(|&q| local_bit(&qubits, q)).sum();
        let off = |j: usize| -> usize {
            tbits
                .iter()
                .enumerate()
                .filter(|(p, _)| j >> (k - 1 - p) & 1 == 1)
                .map(|(_, b)| b)
                .sum()
        };
        let mut m = identity(dim);
        let bdim = 1usize << k;
        for base in (0..dim).filter(|b| b & all == 0 && b & cm == cm) {
            for r in 0..bdim {
                for c in 0..bdim {
                    m[(base | off(r)) * dim + (base | off(c))] = big[r * bdim + c];
                }
            }
        }
        return Some(vec![Gate { qubits, m }]);
    }
    let Some(mut m2) = op.mat.or_else(|| gate_matrix(&op.gate)) else {
        // an op with no matrix changes nothing
        return Some(Vec::new());
    };
    // `kernels::single` takes off-diagonals this small as zero; so does fusion
    let tiny = |c: C| c.re.abs() <= 1e-15 && c.im.abs() <= 1e-15;
    if tiny(m2[0][1]) && tiny(m2[1][0]) {
        m2[0][1] = C::ZERO;
        m2[1][0] = C::ZERO;
    }
    op.targets
        .iter()
        .map(|&t| controlled(&m2, &op.controls, t))
        .collect()
}

/// Largest fused block, in qubits, for an `n`-qubit state: `CLIQ_FUSION` (0 or 1 turns
/// fusion off; at most 5), else 4, or 5 when the state is bigger than the CPU caches and the
/// kernels run on several threads (a bigger block costs more arithmetic per amplitude,
/// which more cores pay for, and saves more passes over memory). Tuned on the benchmark
/// circuits (benchmarks/RESULTS.md).
pub(super) fn max_qubits(n: usize) -> usize {
    std::env::var("CLIQ_FUSION")
        .ok()
        .and_then(|v| v.trim().parse::<usize>().ok())
        .map_or_else(
            || {
                if super::par::threads() > 1 && n > 20 {
                    5
                } else {
                    4
                }
            },
            |v| v.min(5),
        )
}

struct Block {
    qubits: Vec<usize>,
    m: Vec<C>,
}

/// Open blocks waiting to be applied to a state.
pub(super) struct Fuser {
    max: usize,
    open: Vec<Block>,
}

impl Fuser {
    pub(super) fn new(max: usize) -> Fuser {
        Fuser {
            max,
            open: Vec::new(),
        }
    }

    pub(super) fn push(&mut self, st: &mut State, g: Gate) {
        let (hit, rest): (Vec<Block>, Vec<Block>) = std::mem::take(&mut self.open)
            .into_iter()
            .partition(|b| b.qubits.iter().any(|q| g.qubits.contains(q)));
        self.open = rest;
        let mut union: Vec<usize> = g.qubits.clone();
        for b in &hit {
            union.extend(&b.qubits);
        }
        union.sort_unstable();
        union.dedup();
        if union.len() > self.max.max(g.qubits.len()) {
            for b in hit {
                apply(st, &b);
            }
            self.open.push(Block {
                qubits: g.qubits,
                m: g.m,
            });
            return;
        }
        // the biggest block is embedded into the union, the rest are multiplied in
        let mut hit = hit;
        hit.sort_by_key(|b| std::cmp::Reverse(b.qubits.len()));
        let mut m = match hit.first() {
            Some(b) if b.qubits == union => std::mem::take(&mut hit[0].m),
            Some(b) => embed(&b.m, &b.qubits, &union),
            None => identity(1 << union.len()),
        };
        for b in hit.iter().skip(1) {
            apply_sub(&mut m, &union, &b.qubits, &b.m);
        }
        apply_sub(&mut m, &union, &g.qubits, &g.m);
        self.open.push(Block { qubits: union, m });
    }

    pub(super) fn flush(&mut self, st: &mut State) {
        for b in std::mem::take(&mut self.open) {
            apply(st, &b);
        }
    }
}

fn apply(st: &mut State, b: &Block) {
    let k = b.qubits.len();
    let dim = 1usize << k;
    let tbits: Vec<usize> = b.qubits.iter().map(|&q| st.bit(q)).collect();
    let all: usize = tbits.iter().sum();
    let idx: Vec<usize> = (0..dim)
        .map(|j| {
            tbits
                .iter()
                .enumerate()
                .filter(|(p, _)| j >> (k - 1 - p) & 1 == 1)
                .map(|(_, b)| b)
                .sum()
        })
        .collect();
    let diagonal = (0..dim).all(|r| (0..dim).all(|c| r == c || b.m[r * dim + c] == C::ZERO));
    if diagonal {
        let d: Vec<C> = (0..dim).map(|r| b.m[r * dim + r]).collect();
        if d.iter().all(|&x| x == C::ONE) {
            return;
        }
        kernels::diagonal(&mut st.amps, &d, &idx, all);
    } else {
        kernels::dense_fused(&mut st.amps, &b.m, &idx, all);
    }
}
