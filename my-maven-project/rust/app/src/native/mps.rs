//! Matrix product state backend (`--backend mps`, ADR-060): circuits of low entanglement on
//! many more qubits than a state vector holds.
//!
//! Qubit `i` is site `i` of a chain of tensors `A[l][p][r]` (`p` the physical index). The
//! state is kept in mixed canonical form around `center`: sites left of it are left
//! orthonormal, sites right of it right orthonormal, so the singular values of a cut made at
//! the center are the true Schmidt coefficients and truncating them is the best low-rank
//! approximation (the discarded weight is the exact loss of fidelity at that cut).
//!
//! A gate on `m` qubits moves them next to each other with adjacent swaps, contracts the
//! block, applies the `2^m` matrix and splits it again with SVDs, truncating to `max_bond`
//! values and to a relative discarded weight of `cutoff` at every cut; the swaps are undone
//! afterwards. The SVD is one-sided Jacobi (no dependency, full relative accuracy).
//! `truncation_error` is the sum of the discarded weights, and `fidelity` the product of
//! their complements (TeNPy's estimate).

use super::{C, Op, Rng, gate_matrix};

/// Most qubits one gate (controls included) may touch: its matrix has `4^m` entries.
pub(super) const MAX_GATE_QUBITS: usize = 8;

fn cadd(a: C, b: C) -> C {
    C {
        re: a.re + b.re,
        im: a.im + b.im,
    }
}
fn cscale(a: C, k: f64) -> C {
    C {
        re: a.re * k,
        im: a.im * k,
    }
}
fn cconj(a: C) -> C {
    C {
        re: a.re,
        im: -a.im,
    }
}
fn cmul(a: C, b: C) -> C {
    a.mul(b)
}

/// Thin SVD `A = U diag(s) Vt` of a row-major `m x n` matrix, singular values descending;
/// `U` is `m x k`, `Vt` is `k x n`, `k = min(m, n)`.
pub(super) fn svd(a: &[C], m: usize, n: usize) -> (Vec<C>, Vec<f64>, Vec<C>) {
    if m < n {
        // A^dagger = U' S V'^dagger  =>  A = V' S U'^dagger
        let mut t = vec![C::ZERO; m * n];
        for i in 0..m {
            for j in 0..n {
                t[j * m + i] = cconj(a[i * n + j]);
            }
        }
        let (u2, s, vt2) = svd(&t, n, m);
        let k = m;
        // U = V' = (Vt')^dagger : (m x k), Vt = U'^dagger : (k x n)
        let mut u = vec![C::ZERO; m * k];
        for i in 0..m {
            for j in 0..k {
                u[i * k + j] = cconj(vt2[j * m + i]);
            }
        }
        let mut vt = vec![C::ZERO; k * n];
        for i in 0..k {
            for j in 0..n {
                vt[i * n + j] = cconj(u2[j * k + i]);
            }
        }
        return (u, s, vt);
    }
    // columns of A and of V
    let mut col: Vec<Vec<C>> = (0..n)
        .map(|j| (0..m).map(|i| a[i * n + j]).collect())
        .collect();
    let mut v: Vec<Vec<C>> = (0..n)
        .map(|j| {
            (0..n)
                .map(|i| if i == j { C::ONE } else { C::ZERO })
                .collect()
        })
        .collect();
    for _sweep in 0..60 {
        let mut rotated = false;
        for p in 0..n {
            for q in p + 1..n {
                let (mut alpha, mut beta) = (0.0f64, 0.0f64);
                let mut g = C::ZERO;
                for i in 0..m {
                    alpha += col[p][i].mag2();
                    beta += col[q][i].mag2();
                    g = cadd(g, cmul(cconj(col[p][i]), col[q][i]));
                }
                // hypot: a plain sqrt of re^2 + im^2 underflows for the noise columns, and a
                // phase that is not of modulus 1 would make the rotation non-unitary
                let gm = g.re.hypot(g.im);
                if gm <= 1e-15 * alpha.sqrt() * beta.sqrt() || gm < 1e-250 {
                    continue;
                }
                rotated = true;
                // e^{-i phi}
                let ph = C {
                    re: g.re / gm,
                    im: -g.im / gm,
                };
                let zeta = (beta - alpha) / (2.0 * gm);
                let t = zeta.signum() / (zeta.abs() + (1.0 + zeta * zeta).sqrt());
                let t = if zeta == 0.0 { 1.0 } else { t };
                let c = 1.0 / (1.0 + t * t).sqrt();
                let s = c * t;
                let (cp, cq) = split_pair(&mut col, p, q);
                for i in 0..m {
                    let qq = cmul(cq[i], ph);
                    let pp = cp[i];
                    cp[i] = cadd(cscale(pp, c), cscale(qq, -s));
                    cq[i] = cadd(cscale(pp, s), cscale(qq, c));
                }
                let (vp, vq) = split_pair(&mut v, p, q);
                for i in 0..n {
                    let qq = cmul(vq[i], ph);
                    let pp = vp[i];
                    vp[i] = cadd(cscale(pp, c), cscale(qq, -s));
                    vq[i] = cadd(cscale(pp, s), cscale(qq, c));
                }
            }
        }
        if !rotated {
            break;
        }
    }
    let norms: Vec<f64> = col
        .iter()
        .map(|c| c.iter().map(|x| x.mag2()).sum::<f64>().sqrt())
        .collect();
    let mut order: Vec<usize> = (0..n).collect();
    order.sort_by(|&x, &y| norms[y].total_cmp(&norms[x]));
    let mut u = vec![C::ZERO; m * n];
    let mut vt = vec![C::ZERO; n * n];
    let mut s = Vec::with_capacity(n);
    for (k, &j) in order.iter().enumerate() {
        s.push(norms[j]);
        if norms[j] > 0.0 {
            for i in 0..m {
                u[i * n + k] = cscale(col[j][i], 1.0 / norms[j]);
            }
        }
        for i in 0..n {
            vt[k * n + i] = cconj(v[j][i]);
        }
    }
    (u, s, vt)
}

fn split_pair(v: &mut [Vec<C>], p: usize, q: usize) -> (&mut Vec<C>, &mut Vec<C>) {
    let (a, b) = v.split_at_mut(q);
    (&mut a[p], &mut b[0])
}

/// Truncation settings and what was lost so far.
#[derive(Clone, Copy)]
pub(super) struct Limits {
    pub max_bond: usize,
    pub cutoff: f64,
}

pub(super) struct Mps {
    n: usize,
    a: Vec<Vec<C>>,
    /// `bond[i]` is the left dimension of site `i`; `bond[n]` is 1.
    bond: Vec<usize>,
    center: usize,
    lim: Limits,
    pub(super) truncation_error: f64,
    pub(super) fidelity: f64,
    pub(super) peak_bond: usize,
}

impl Mps {
    pub(super) fn new(n: usize, lim: Limits) -> Self {
        let a = (0..n).map(|_| vec![C::ONE, C::ZERO]).collect();
        Mps {
            n,
            a,
            bond: vec![1; n + 1],
            center: 0,
            lim,
            truncation_error: 0.0,
            fidelity: 1.0,
            peak_bond: 1,
        }
    }

    pub(super) fn bonds(&self) -> Vec<usize> {
        self.bond[1..self.n].to_vec()
    }

    /// Keeps the largest singular values that `limits` allow: the number kept and, when
    /// `count`, the loss is recorded. The kept values are rescaled to the norm they had.
    fn truncate(&mut self, s: &mut [f64], limits: Limits, count: bool) -> usize {
        let total: f64 = s.iter().map(|x| x * x).sum();
        let mut keep = s.len();
        let mut lost = 0.0;
        while keep > 1 {
            let w = s[keep - 1] * s[keep - 1];
            let free = w <= 1e-28 * total;
            if free || (lost + w <= limits.cutoff * total) || keep > limits.max_bond {
                lost += w;
                keep -= 1;
            } else {
                break;
            }
        }
        if count && total > 0.0 && lost > 0.0 {
            let rel = lost / total;
            self.truncation_error += rel;
            self.fidelity *= 1.0 - rel;
        }
        let kept = total - lost;
        if lost > 0.0 && kept > 0.0 {
            let f = (total / kept).sqrt();
            for x in s.iter_mut().take(keep) {
                *x *= f;
            }
        }
        keep
    }

    const EXACT: Limits = Limits {
        max_bond: usize::MAX,
        cutoff: 0.0,
    };

    /// Moves the center one site to the right (`false`) or left (`true`) without loss.
    fn shift(&mut self, left: bool) {
        let i = self.center;
        if !left {
            let (dl, dr) = (self.bond[i], self.bond[i + 1]);
            let (u, mut s, vt) = svd(&self.a[i], dl * 2, dr);
            let k = self.truncate(&mut s, Self::EXACT, false);
            let kk = s.len();
            let mut un = vec![C::ZERO; dl * 2 * k];
            for r in 0..dl * 2 {
                un[r * k..r * k + k].copy_from_slice(&u[r * kk..r * kk + k]);
            }
            // next site: (S Vt) A_{i+1}
            let dn = self.bond[i + 2];
            let mut svt = vec![C::ZERO; k * dr];
            for r in 0..k {
                for c in 0..dr {
                    svt[r * dr + c] = cscale(vt[r * dr + c], s[r]);
                }
            }
            let next = matmul(&svt, &self.a[i + 1], k, dr, 2 * dn);
            self.a[i] = un;
            self.a[i + 1] = next;
            self.bond[i + 1] = k;
            self.center = i + 1;
        } else {
            let (dl, dr) = (self.bond[i], self.bond[i + 1]);
            let (u, mut s, vt) = svd(&self.a[i], dl, 2 * dr);
            let k = self.truncate(&mut s, Self::EXACT, false);
            let kk = s.len();
            let cols = 2 * dr;
            let mut vn = vec![C::ZERO; k * cols];
            for r in 0..k {
                vn[r * cols..(r + 1) * cols].copy_from_slice(&vt[r * cols..(r + 1) * cols]);
            }
            let mut us = vec![C::ZERO; dl * k];
            for r in 0..dl {
                for c in 0..k {
                    us[r * k + c] = cscale(u[r * kk + c], s[c]);
                }
            }
            let dp = self.bond[i - 1];
            let prev = matmul(&self.a[i - 1], &us, dp * 2, dl, k);
            self.a[i] = vn;
            self.a[i - 1] = prev;
            self.bond[i] = k;
            self.center = i - 1;
        }
    }

    pub(super) fn move_center(&mut self, to: usize) {
        while self.center < to {
            self.shift(false);
        }
        while self.center > to {
            self.shift(true);
        }
    }

    /// A one-site matrix on site `i` (`2 x 2`, row-major); keeps canonical form.
    fn apply1(&mut self, i: usize, g: &[C]) {
        let (dl, dr) = (self.bond[i], self.bond[i + 1]);
        let old = std::mem::take(&mut self.a[i]);
        let mut new = vec![C::ZERO; old.len()];
        for l in 0..dl {
            for p in 0..2 {
                for q in 0..2 {
                    let gv = g[p * 2 + q];
                    for r in 0..dr {
                        let t = cmul(gv, old[(l * 2 + q) * dr + r]);
                        let d = &mut new[(l * 2 + p) * dr + r];
                        *d = cadd(*d, t);
                    }
                }
            }
        }
        self.a[i] = new;
    }

    /// `g` (`2^m x 2^m`, first site most significant) on the sites `start..start + m`.
    fn apply_block(&mut self, start: usize, m: usize, g: &[C]) {
        if m == 1 {
            self.apply1(start, g);
            return;
        }
        self.move_center(start);
        let d = 1usize << m;
        // contract the block: T[l][a][r]
        let dl = self.bond[start];
        let mut t = std::mem::take(&mut self.a[start]);
        let mut dd = 2usize;
        let mut dr = self.bond[start + 1];
        for j in 1..m {
            let site = &self.a[start + j];
            let dn = self.bond[start + j + 1];
            let mut nt = vec![C::ZERO; dl * dd * 2 * dn];
            for l in 0..dl {
                for a in 0..dd {
                    for r in 0..dr {
                        let x = t[(l * dd + a) * dr + r];
                        if x.re == 0.0 && x.im == 0.0 {
                            continue;
                        }
                        for p in 0..2 {
                            for r2 in 0..dn {
                                let y = cmul(x, site[(r * 2 + p) * dn + r2]);
                                let dst = &mut nt[(l * dd * 2 + a * 2 + p) * dn + r2];
                                *dst = cadd(*dst, y);
                            }
                        }
                    }
                }
            }
            t = nt;
            dd *= 2;
            dr = dn;
        }
        // apply g on the physical index
        let mut gt = vec![C::ZERO; t.len()];
        for l in 0..dl {
            for a in 0..d {
                for b in 0..d {
                    let gv = g[a * d + b];
                    if gv.re == 0.0 && gv.im == 0.0 {
                        continue;
                    }
                    for r in 0..dr {
                        let y = cmul(gv, t[(l * d + b) * dr + r]);
                        let dst = &mut gt[(l * d + a) * dr + r];
                        *dst = cadd(*dst, y);
                    }
                }
            }
        }
        // split from the left
        let mut rem = gt;
        let mut ldim = dl;
        let mut dcur = d;
        for j in 0..m - 1 {
            let rows = ldim * 2;
            let cols = (dcur / 2) * dr;
            let (u, mut s, vt) = svd(&rem, rows, cols);
            let kk = s.len();
            let lim = self.lim;
            let k = self.truncate(&mut s, lim, true);
            let mut un = vec![C::ZERO; rows * k];
            for r in 0..rows {
                un[r * k..r * k + k].copy_from_slice(&u[r * kk..r * kk + k]);
            }
            self.a[start + j] = un;
            self.bond[start + j + 1] = k;
            self.peak_bond = self.peak_bond.max(k);
            let mut nr = vec![C::ZERO; k * cols];
            for r in 0..k {
                for c in 0..cols {
                    nr[r * cols + c] = cscale(vt[r * cols + c], s[r]);
                }
            }
            rem = nr;
            ldim = k;
            dcur /= 2;
        }
        self.a[start + m - 1] = rem;
        self.center = start + m - 1;
    }

    /// `g` on `qs` (local order: `qs[0]` most significant) at any positions.
    pub(super) fn apply_unitary(&mut self, qs: &[usize], g: &[C]) {
        let m = qs.len();
        let d = 1usize << m;
        let mut sorted = qs.to_vec();
        sorted.sort_unstable();
        // local index with bits in `qs` order -> the same with bits in ascending order
        let rank: Vec<usize> = qs
            .iter()
            .map(|q| sorted.iter().position(|s| s == q).unwrap_or(0))
            .collect();
        let remap = |a: usize| -> usize {
            (0..m)
                .filter(|&i| a >> (m - 1 - i) & 1 == 1)
                .fold(0usize, |acc, i| acc | 1 << (m - 1 - rank[i]))
        };
        let mut gs = vec![C::ZERO; d * d];
        for a in 0..d {
            for b in 0..d {
                gs[remap(a) * d + remap(b)] = g[a * d + b];
            }
        }
        // bring the qubits next to the first one
        let mut swaps: Vec<usize> = Vec::new();
        for j in 1..m {
            let target = sorted[0] + j;
            let mut pos = sorted[j];
            while pos > target {
                swaps.push(pos - 1);
                pos -= 1;
            }
        }
        for &p in &swaps {
            self.apply_block(p, 2, &SWAP);
        }
        self.apply_block(sorted[0], m, &gs);
        for &p in swaps.iter().rev() {
            self.apply_block(p, 2, &SWAP);
        }
    }

    /// Measures qubit `q` in the Z basis (the center moves there), collapsing the state.
    pub(super) fn measure(&mut self, q: usize, rng: &mut Rng) -> u8 {
        self.move_center(q);
        let (dl, dr) = (self.bond[q], self.bond[q + 1]);
        let mut w = [0.0f64; 2];
        for l in 0..dl {
            for p in 0..2 {
                for r in 0..dr {
                    w[p] += self.a[q][(l * 2 + p) * dr + r].mag2();
                }
            }
        }
        let total = w[0] + w[1];
        let to_zero = rng.next_f64() * total < w[0];
        let (keep, kw) = if to_zero { (0, w[0]) } else { (1, w[1]) };
        let f = if kw > 0.0 { 1.0 / kw.sqrt() } else { 0.0 };
        for l in 0..dl {
            for p in 0..2 {
                for r in 0..dr {
                    let x = &mut self.a[q][(l * 2 + p) * dr + r];
                    *x = if p == keep { cscale(*x, f) } else { C::ZERO };
                }
            }
        }
        keep as u8
    }

    /// A Pauli error on qubit `q`.
    pub(super) fn pauli(&mut self, name: char, q: usize) {
        self.apply1(q, &pauli2(name));
    }

    /// The weight of 0 and of 1 on qubit `q`, with the center moved there.
    fn weights(&mut self, q: usize) -> [f64; 2] {
        self.move_center(q);
        let (dl, dr) = (self.bond[q], self.bond[q + 1]);
        let mut w = [0.0f64; 2];
        for l in 0..dl {
            for p in 0..2 {
                for r in 0..dr {
                    w[p] += self.a[q][(l * 2 + p) * dr + r].mag2();
                }
            }
        }
        w
    }

    /// Amplitude damping with `gamma`: one of its two operators, as the state vector run
    /// samples it (`r` uniform in `[0, 1)`).
    pub(super) fn damp(&mut self, q: usize, gamma: f64, r: f64) {
        let [w0, w1] = self.weights(q);
        if w1 <= 0.0 {
            return;
        }
        let p1 = w1 / (w0 + w1);
        let real = |re: f64| C { re, im: 0.0 };
        let m = if 1.0 - r <= gamma * p1 {
            let f = 1.0 / (p1).sqrt();
            [C::ZERO, real(f), C::ZERO, C::ZERO]
        } else {
            let f = 1.0 / (1.0 - gamma * p1).sqrt();
            [real(f), C::ZERO, C::ZERO, real(f * (1.0 - gamma).sqrt())]
        };
        self.apply1(q, &m);
    }

    /// One operator of a channel on one or two qubits (`qs[0]` the most significant), drawn
    /// with the chance the state gives it, and the state normalised.
    pub(super) fn kraus(&mut self, qs: &[usize], ops: &[Vec<C>], r: f64) {
        let d = 1usize << qs.len();
        // the qubits' reduced density matrix
        let rho: Vec<C> = if let [q] = *qs {
            self.move_center(q);
            let (dl, dr) = (self.bond[q], self.bond[q + 1]);
            let mut rho = vec![C::ZERO; 4];
            for l in 0..dl {
                for x in 0..dr {
                    for i in 0..2 {
                        for j in 0..2 {
                            let a = self.a[q][(l * 2 + i) * dr + x];
                            let b = self.a[q][(l * 2 + j) * dr + x];
                            rho[i * 2 + j] = cadd(rho[i * 2 + j], cmul(a, cconj(b)));
                        }
                    }
                }
            }
            rho
        } else {
            // two qubits may be far apart: from the 16 expectation values of their Paulis
            self.ready();
            let names = ['I', 'X', 'Y', 'Z'];
            let mut rho = vec![C::ZERO; 16];
            for (a, &pa) in names.iter().enumerate() {
                for (b, &pb) in names.iter().enumerate() {
                    let mut on = Vec::new();
                    if a > 0 {
                        on.push((pa, qs[0]));
                    }
                    if b > 0 {
                        on.push((pb, qs[1]));
                    }
                    let value = self.expectation(&on) / 4.0;
                    let (ma, mb) = (pauli2(pa), pauli2(pb));
                    for i in 0..4 {
                        for j in 0..4 {
                            let e = cmul(ma[(i >> 1) * 2 + (j >> 1)], mb[(i & 1) * 2 + (j & 1)]);
                            rho[i * 4 + j] = cadd(rho[i * 4 + j], cscale(e, value));
                        }
                    }
                }
            }
            rho
        };
        // Tr(K rho K^dag)
        let weights: Vec<f64> = ops
            .iter()
            .map(|k| {
                let mut w = 0.0;
                for row in 0..d {
                    for i in 0..d {
                        for j in 0..d {
                            let t = cmul(k[row * d + i], rho[i * d + j]);
                            w += cmul(t, cconj(k[row * d + j])).re;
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
        // the state's norm is 1 before and after
        let trace: f64 = (0..d).map(|i| rho[i * d + i].re).sum();
        let f = (trace / weights[pick]).sqrt();
        let m: Vec<C> = ops[pick].iter().map(|&v| cscale(v, f)).collect();
        if let [q] = *qs {
            self.apply1(q, &m);
        } else {
            self.apply_unitary(qs, &m);
        }
    }

    /// `[P(0), P(1)]` of every qubit.
    pub(super) fn marginals(&mut self) -> Vec<[f64; 2]> {
        let mut out = Vec::with_capacity(self.n);
        for q in 0..self.n {
            self.move_center(q);
            let (dl, dr) = (self.bond[q], self.bond[q + 1]);
            let mut w = [0.0f64; 2];
            for l in 0..dl {
                for p in 0..2 {
                    for r in 0..dr {
                        w[p] += self.a[q][(l * 2 + p) * dr + r].mag2();
                    }
                }
            }
            let t = w[0] + w[1];
            out.push([w[0] / t, w[1] / t]);
        }
        out
    }

    /// Puts the center at site 0 (everything else right orthonormal), the form `expectation`
    /// and `sample` read.
    pub(super) fn ready(&mut self) {
        self.move_center(0);
    }

    /// `<P>` for a Pauli string, with the center at site 0 (`ready`).
    pub(super) fn expectation(&self, ops: &[(char, usize)]) -> f64 {
        debug_assert_eq!(self.center, 0);
        let last = ops.iter().map(|&(_, q)| q).max();
        let sites = last.map_or(1, |l| l + 1);
        let mut e = vec![C::ONE];
        let mut dl = 1usize;
        for i in 0..sites {
            let dr = self.bond[i + 1];
            let op = ops.iter().find(|&&(_, q)| q == i).map(|&(p, _)| p);
            let a = &self.a[i];
            // B = O A
            let mut b = a.clone();
            if let Some(p) = op {
                let o = pauli2(p);
                for l in 0..dl {
                    for r in 0..dr {
                        let (a0, a1) = (a[(l * 2) * dr + r], a[(l * 2 + 1) * dr + r]);
                        b[(l * 2) * dr + r] = cadd(cmul(o[0], a0), cmul(o[1], a1));
                        b[(l * 2 + 1) * dr + r] = cadd(cmul(o[2], a0), cmul(o[3], a1));
                    }
                }
            }
            // X[l'][p][r] = sum_l E[l][l'] B[l][p][r]
            let mut x = vec![C::ZERO; dl * 2 * dr];
            for l in 0..dl {
                for l2 in 0..dl {
                    let el = e[l * dl + l2];
                    if el.re == 0.0 && el.im == 0.0 {
                        continue;
                    }
                    for p in 0..2 {
                        for r in 0..dr {
                            let t = cmul(el, b[(l * 2 + p) * dr + r]);
                            let d = &mut x[(l2 * 2 + p) * dr + r];
                            *d = cadd(*d, t);
                        }
                    }
                }
            }
            // E'[r][r'] = sum_{l',p} X[l'][p][r] conj(A[l'][p][r'])
            let mut ne = vec![C::ZERO; dr * dr];
            for lp in 0..dl * 2 {
                for r in 0..dr {
                    let xv = x[lp * dr + r];
                    if xv.re == 0.0 && xv.im == 0.0 {
                        continue;
                    }
                    for r2 in 0..dr {
                        let t = cmul(xv, cconj(a[lp * dr + r2]));
                        ne[r * dr + r2] = cadd(ne[r * dr + r2], t);
                    }
                }
            }
            e = ne;
            dl = dr;
        }
        (0..dl).map(|r| e[r * dl + r].re).sum()
    }

    /// Basis states drawn from the state (bit `q` of a sample is qubit `q`), with the center
    /// at 0 (`ready`).
    pub(super) fn sample(&self, shots: usize, rng: &mut Rng) -> Vec<Vec<u8>> {
        (0..shots)
            .map(|_| {
                let mut bits = vec![0u8; self.n];
                let mut v = vec![C::ONE];
                for i in 0..self.n {
                    let (dl, dr) = (self.bond[i], self.bond[i + 1]);
                    let mut w = [vec![C::ZERO; dr], vec![C::ZERO; dr]];
                    for p in 0..2 {
                        for l in 0..dl {
                            for r in 0..dr {
                                w[p][r] =
                                    cadd(w[p][r], cmul(v[l], self.a[i][(l * 2 + p) * dr + r]));
                            }
                        }
                    }
                    let p: Vec<f64> = w.iter().map(|x| x.iter().map(|c| c.mag2()).sum()).collect();
                    let pick = usize::from(rng.next_f64() * (p[0] + p[1]) >= p[0]);
                    let pick = if p[pick] == 0.0 { 1 - pick } else { pick };
                    let f = 1.0 / p[pick].sqrt();
                    v = w[pick].iter().map(|&c| cscale(c, f)).collect();
                    bits[i] = pick as u8;
                }
                bits
            })
            .collect()
    }

    /// The full state vector (qubit 0 most significant); small circuits only.
    pub(super) fn statevector(&self) -> Vec<C> {
        let mut cur: Vec<Vec<C>> = vec![vec![C::ONE]];
        for i in 0..self.n {
            let (dl, dr) = (self.bond[i], self.bond[i + 1]);
            let mut next = Vec::with_capacity(cur.len() * 2);
            for v in &cur {
                for p in 0..2 {
                    let mut w = vec![C::ZERO; dr];
                    for l in 0..dl {
                        for r in 0..dr {
                            w[r] = cadd(w[r], cmul(v[l], self.a[i][(l * 2 + p) * dr + r]));
                        }
                    }
                    next.push(w);
                }
            }
            cur = next;
        }
        cur.into_iter().map(|v| v[0]).collect()
    }
}

fn matmul(a: &[C], b: &[C], m: usize, k: usize, n: usize) -> Vec<C> {
    let mut o = vec![C::ZERO; m * n];
    for i in 0..m {
        for l in 0..k {
            let x = a[i * k + l];
            if x.re == 0.0 && x.im == 0.0 {
                continue;
            }
            for j in 0..n {
                o[i * n + j] = cadd(o[i * n + j], cmul(x, b[l * n + j]));
            }
        }
    }
    o
}

fn pauli2(p: char) -> [C; 4] {
    let (o, z) = (C::ONE, C::ZERO);
    match p {
        'X' => [z, o, o, z],
        'Y' => [z, C { re: 0.0, im: -1.0 }, C { re: 0.0, im: 1.0 }, z],
        'Z' => [o, z, z, C { re: -1.0, im: 0.0 }],
        _ => [o, z, z, o],
    }
}

const SWAP: [C; 16] = {
    let (o, z) = (C::ONE, C::ZERO);
    [o, z, z, z, z, z, o, z, z, o, z, z, z, z, z, o]
};

/// `u` (`2^k` square) acting when all `c` controls are 1, as a `2^(c+k)` matrix with the
/// controls most significant.
pub(super) fn controlled_matrix(c: usize, u: &[C], k: usize) -> Vec<C> {
    let (dk, d) = (1usize << k, 1usize << (c + k));
    let mut g = vec![C::ZERO; d * d];
    for i in 0..d - dk {
        g[i * d + i] = C::ONE;
    }
    for r in 0..dk {
        for s in 0..dk {
            g[(d - dk + r) * d + d - dk + s] = u[r * dk + s];
        }
    }
    g
}

pub(super) struct MpsBackend {
    pub(super) m: Mps,
}

impl MpsBackend {
    /// The one-qubit gate of `op`, with its controls, on the target `t`.
    pub(super) fn apply_target(&mut self, op: &Op, t: usize) -> Result<(), String> {
        let mut one = op.clone();
        one.targets = vec![t];
        self.apply_op(&one)
    }

    pub(super) fn apply_op(&mut self, op: &Op) -> Result<(), String> {
        let c = op.controls.len();
        let check = |qs: &[usize]| -> Result<(), String> {
            if qs.len() > MAX_GATE_QUBITS {
                return Err(format!(
                    "line {}: the gate touches {} qubits with its controls; the MPS backend takes at most {MAX_GATE_QUBITS}",
                    op.line,
                    qs.len()
                ));
            }
            let mut s = qs.to_vec();
            s.sort_unstable();
            if s.windows(2).any(|w| w[0] == w[1]) {
                return Err(format!(
                    "line {}: a qubit appears twice in the gate",
                    op.line
                ));
            }
            Ok(())
        };
        if op.gate == "SWAP" {
            let mut qs = op.controls.clone();
            qs.extend(&op.targets);
            check(&qs)?;
            self.m.apply_unitary(&qs, &controlled_matrix(c, &SWAP, 2));
            return Ok(());
        }
        if let Some(big) = &op.big {
            let mut t = op.targets.clone();
            t.sort_unstable();
            let mut qs = op.controls.clone();
            qs.extend(&t);
            check(&qs)?;
            self.m
                .apply_unitary(&qs, &controlled_matrix(c, big, t.len()));
            return Ok(());
        }
        let Some(m) = op.mat.or_else(|| gate_matrix(&op.gate)) else {
            return Err(format!("line {}: unknown gate {}", op.line, op.gate));
        };
        let u = [m[0][0], m[0][1], m[1][0], m[1][1]];
        for &t in &op.targets {
            let mut qs = op.controls.clone();
            qs.push(t);
            check(&qs)?;
            self.m.apply_unitary(&qs, &controlled_matrix(c, &u, 1));
        }
        Ok(())
    }
}
