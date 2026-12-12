//! State-vector kernels (PERF_PLAN.md, ADR-058). Each kernel visits only the amplitudes its
//! gate changes: the bits a gate fixes (its target and control bits) are inserted into a
//! counter, so a controlled gate never looks at the indices whose controls are 0, and the
//! indices between two fixed bits form contiguous runs the compiler vectorises.
//!
//! The arithmetic per amplitude is the one `State` always used (`C::mul` then `C::add`, no
//! fused multiply-add), so results are bit-for-bit those of the plain loops.
//!
//! `present` is the original's "an amplitude object exists" flag, read only by amplitude
//! damping; an empty slice means the state does not track it.

use super::{C, Mat2};

/// Raw pointer to the state, shared by the workers of one kernel. Every worker writes a
/// disjoint set of indices (each run belongs to one worker), so the writes never race.
#[derive(Clone, Copy)]
struct Ptr<T>(*mut T);
unsafe impl<T> Send for Ptr<T> {}
unsafe impl<T> Sync for Ptr<T> {}

/// `x` with a 0 bit inserted at each of `bits` (ascending positions).
#[inline(always)]
fn insert_zeros(mut x: usize, bits: &[u32]) -> usize {
    for &p in bits {
        let low = x & ((1usize << p) - 1);
        x = ((x >> p) << (p + 1)) | low;
    }
    x
}

/// Positions of the set bits of `mask`, ascending.
fn bit_positions(mask: usize) -> Vec<u32> {
    (0..usize::BITS).filter(|p| mask >> p & 1 == 1).collect()
}

/// Smallest number of amplitudes worth a task of its own.
const PAR_GRAIN: usize = 1 << 13;

/// Calls `f(start, len)` for every run of indices `< total` whose `fixed` bits are all 0:
/// `start` has those bits clear and `start..start + len` are all such indices. The runs are
/// cut into tasks for the worker threads when the state is large enough (`par::threads`).
fn for_each_run(total: usize, fixed: usize, f: &(dyn Fn(usize, usize) + Sync)) {
    let bits = bit_positions(fixed);
    let low = bits.first().copied().unwrap_or(usize::BITS - total.leading_zeros() - 1);
    let run = 1usize << low;
    let count = total >> (low + bits.len() as u32); // number of runs
    let threads = super::par::threads();
    let work = count * run;
    if threads <= 1 || work < 2 * PAR_GRAIN {
        for k in 0..count {
            f(insert_zeros(k << low, &bits), run);
        }
        return;
    }
    // pieces per run, so that there are a few tasks per thread and none below the grain
    let want = (threads * 4).div_ceil(count).next_power_of_two();
    let per = want.min(run / PAR_GRAIN).max(1);
    let step = run / per; // both are powers of two
    super::par::split(count * per, threads, &|a, b| {
        for t in a..b {
            let (k, piece) = (t / per, t % per);
            f(insert_zeros(k << low, &bits) + piece * step, step);
        }
    });
}

#[inline(always)]
fn dense_pair(m: &Mat2, a0: C, a1: C) -> (C, C) {
    (
        m[0][0].mul(a0).add(m[0][1].mul(a1)),
        m[1][0].mul(a0).add(m[1][1].mul(a1)),
    )
}

/// A 2x2 matrix on the qubit with bit `tb`, on the indices where every `cmask` bit is 1.
pub(super) fn single(amps: &mut [C], present: &mut [bool], m: &Mat2, tb: usize, cmask: usize) {
    let tiny = |c: C| c.re.abs() <= 1e-15 && c.im.abs() <= 1e-15;
    if tiny(m[0][1]) && tiny(m[1][0]) {
        // Diagonal: only the amplitudes are scaled (the original never creates one here).
        for (bit, d) in [(0, m[0][0]), (tb, m[1][1])] {
            if d != C::ONE {
                phase(amps, d, bit | cmask, cmask | tb);
            }
        }
        return;
    }
    let total = amps.len();
    let p = Ptr(amps.as_mut_ptr());
    let pr = Ptr(present.as_mut_ptr());
    let track = !present.is_empty();
    let fixed = tb | cmask;
    let anti = m[0][0] == C::ZERO && m[1][1] == C::ZERO;
    let swap = anti && m[0][1] == C::ONE && m[1][0] == C::ONE;
    let m = *m;
    for_each_run(total, fixed, &move |start, len| {
        let (p, pr) = (p, pr);
        let base = start | cmask;
        // SAFETY: `base + j` and `base + j + tb` are in bounds (their fixed bits are a
        // subset of the index range), and no other run touches them.
        unsafe {
            let lo = std::slice::from_raw_parts_mut(p.0.add(base), len);
            let hi = std::slice::from_raw_parts_mut(p.0.add(base | tb), len);
            if swap {
                lo.swap_with_slice(hi);
            } else if anti {
                for (x, y) in lo.iter_mut().zip(hi.iter_mut()) {
                    let (a0, a1) = (*x, *y);
                    *x = m[0][1].mul(a1);
                    *y = m[1][0].mul(a0);
                }
            } else {
                for (x, y) in lo.iter_mut().zip(hi.iter_mut()) {
                    (*x, *y) = dense_pair(&m, *x, *y);
                }
            }
            if track {
                std::slice::from_raw_parts_mut(pr.0.add(base), len).fill(true);
                std::slice::from_raw_parts_mut(pr.0.add(base | tb), len).fill(true);
            }
        }
    });
}

/// Multiplies by `d` every amplitude whose `fixed` bits equal those of `want`
/// (`want` is a subset of `fixed`).
pub(super) fn phase(amps: &mut [C], d: C, want: usize, fixed: usize) {
    let total = amps.len();
    let p = Ptr(amps.as_mut_ptr());
    for_each_run(total, fixed, &move |start, len| {
        let p = p;
        // SAFETY: as in `single`.
        let s = unsafe { std::slice::from_raw_parts_mut(p.0.add(start | want), len) };
        for a in s {
            *a = d.mul(*a);
        }
    });
}

/// Swaps qubits with bits `a` and `b` where every `cmask` bit is 1.
pub(super) fn swap(amps: &mut [C], present: &mut [bool], a: usize, b: usize, cmask: usize) {
    let total = amps.len();
    let p = Ptr(amps.as_mut_ptr());
    let pr = Ptr(present.as_mut_ptr());
    let track = !present.is_empty();
    for_each_run(total, a | b | cmask, &move |start, len| {
        let (p, pr) = (p, pr);
        let (i, j) = (start | cmask | a, start | cmask | b);
        // SAFETY: as in `single`.
        unsafe {
            std::slice::from_raw_parts_mut(p.0.add(i), len)
                .swap_with_slice(std::slice::from_raw_parts_mut(p.0.add(j), len));
            if track {
                std::slice::from_raw_parts_mut(pr.0.add(i), len)
                    .swap_with_slice(std::slice::from_raw_parts_mut(pr.0.add(j), len));
            }
        }
    });
}

/// A row-major `dim x dim` matrix `m` on the amplitudes at `base | idx[r]`, for every
/// `base` with the `all` bits clear and the `cmask` bits set.
pub(super) fn dense(
    amps: &mut [C],
    present: &mut [bool],
    m: &[C],
    idx: &[usize],
    all: usize,
    cmask: usize,
) {
    let total = amps.len();
    let dim = idx.len();
    let p = Ptr(amps.as_mut_ptr());
    let pr = Ptr(present.as_mut_ptr());
    let track = !present.is_empty();
    for_each_run(total, all | cmask, &move |start, len| {
        let (p, pr) = (p, pr);
        let mut stack = [C::ZERO; 16];
        let mut heap = Vec::new();
        let v: &mut [C] = if dim <= 16 {
            &mut stack[..dim]
        } else {
            heap.resize(dim, C::ZERO);
            &mut heap
        };
        for j in 0..len {
            let base = (start + j) | cmask;
            // SAFETY: as in `single`; `base | idx[r]` only sets bits of `all`.
            unsafe {
                for (slot, d) in v.iter_mut().zip(idx) {
                    *slot = *p.0.add(base | d);
                }
                for (r, d) in idx.iter().enumerate() {
                    let row = &m[r * dim..(r + 1) * dim];
                    let mut acc = C::ZERO;
                    for (c, x) in row.iter().zip(v.iter()) {
                        acc = acc.add(c.mul(*x));
                    }
                    *p.0.add(base | d) = acc;
                    if track {
                        *pr.0.add(base | d) = true;
                    }
                }
            }
        }
    });
}
