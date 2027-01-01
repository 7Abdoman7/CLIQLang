//! Stabilizer backend (`--backend stabilizer`, ADR-060): Clifford circuits on thousands of
//! qubits, with the Aaronson-Gottesman tableau (CHP, quant-ph/0406196).
//!
//! The tableau holds `2n + 1` rows of `(x | z | r)` bit-vectors packed into 64-bit words: the
//! `n` destabilizers, the `n` stabilizers and one scratch row. A row is the Hermitian Pauli
//! string `(-1)^r prod_q (X^x_q Z^z_q i^(x_q z_q))`. `H`, `S` and `CX` update every row in
//! `O(n)`; a measurement is `O(n^2 / 64)` per qubit (random outcome) or the same (determined
//! outcome, read off through the destabilizers).
//!
//! Gates are not matched by name. Any one- or two-qubit gate whose matrix conjugates the
//! Paulis to Paulis (within 5e-8, so `Rx(pi)` with the original's 9-digit pi still counts) is
//! a Clifford, and is turned into `H`/`S`/`CX` steps by a search over the 24 (one qubit) or
//! 11520 (two qubits) Cliffords, up to a global phase, which is built once. A gate outside
//! the group is an error that names the line.
//!
//! Shots of a circuit without measurements need one reference sample (every qubit measured
//! once) and then, per shot, a random XOR of the stabilizers' X parts: the outcomes of a
//! stabilizer state are uniform on `reference + span(X parts)`.

use std::collections::HashMap;
use std::sync::OnceLock;

use super::{C, Op, Rng, gate_matrix};

#[derive(Clone)]
pub(super) struct Tableau {
    n: usize,
    w: usize,
    x: Vec<u64>,
    z: Vec<u64>,
    r: Vec<bool>,
}

impl Tableau {
    pub(super) fn n(&self) -> usize {
        self.n
    }

    pub(super) fn new(n: usize) -> Self {
        let w = n.div_ceil(64).max(1);
        let rows = 2 * n + 1;
        let mut t = Tableau {
            n,
            w,
            x: vec![0; rows * w],
            z: vec![0; rows * w],
            r: vec![false; rows],
        };
        for q in 0..n {
            t.x[q * w + q / 64] |= 1 << (q % 64);
            t.z[(n + q) * w + q / 64] |= 1 << (q % 64);
        }
        t
    }

    fn bit(v: &[u64], w: usize, row: usize, q: usize) -> bool {
        v[row * w + q / 64] >> (q % 64) & 1 == 1
    }

    /// A Pauli error on qubit `q`: it flips the sign of every row that anticommutes with it.
    pub(super) fn pauli(&mut self, name: char, q: usize) {
        let w = self.w;
        for row in 0..2 * self.n {
            let (x, z) = (Self::bit(&self.x, w, row, q), Self::bit(&self.z, w, row, q));
            self.r[row] ^= match name {
                'X' => z,
                'Y' => x != z,
                _ => x,
            };
        }
    }

    pub(super) fn h(&mut self, q: usize) {
        let (w, m, k) = (self.w, 1u64 << (q % 64), q / 64);
        for row in 0..2 * self.n {
            let i = row * w + k;
            let (x, z) = (self.x[i] & m != 0, self.z[i] & m != 0);
            self.r[row] ^= x & z;
            if x != z {
                self.x[i] ^= m;
                self.z[i] ^= m;
            }
        }
    }

    pub(super) fn s(&mut self, q: usize) {
        let (w, m, k) = (self.w, 1u64 << (q % 64), q / 64);
        for row in 0..2 * self.n {
            let i = row * w + k;
            let (x, z) = (self.x[i] & m != 0, self.z[i] & m != 0);
            self.r[row] ^= x & z;
            if x {
                self.z[i] ^= m;
            }
        }
    }

    pub(super) fn cx(&mut self, a: usize, b: usize) {
        let (w, ma, ka, mb, kb) = (self.w, 1u64 << (a % 64), a / 64, 1u64 << (b % 64), b / 64);
        for row in 0..2 * self.n {
            let (ia, ib) = (row * w + ka, row * w + kb);
            let (xa, za) = (self.x[ia] & ma != 0, self.z[ia] & ma != 0);
            let (xb, zb) = (self.x[ib] & mb != 0, self.z[ib] & mb != 0);
            self.r[row] ^= xa & zb & (xb ^ za ^ true);
            if xa {
                self.x[ib] ^= mb;
            }
            if zb {
                self.z[ia] ^= ma;
            }
        }
    }

    /// Row `h` becomes row `i` times row `h` (with the phase).
    fn rowsum(&mut self, h: usize, i: usize) {
        let w = self.w;
        let mut sum: i64 = 0;
        for k in 0..w {
            let (x1, z1) = (self.x[i * w + k], self.z[i * w + k]);
            let (x2, z2) = (self.x[h * w + k], self.z[h * w + k]);
            let a = x1 & !z1;
            let b = !x1 & z1;
            let c = x1 & z1;
            let plus = (a & x2 & z2) | (b & x2 & !z2) | (c & !x2 & z2);
            let minus = (a & !x2 & z2) | (b & x2 & z2) | (c & x2 & !z2);
            sum += i64::from(plus.count_ones()) - i64::from(minus.count_ones());
        }
        let total = 2 * i64::from(self.r[h]) + 2 * i64::from(self.r[i]) + sum;
        self.r[h] = total.rem_euclid(4) == 2;
        for k in 0..w {
            self.x[h * w + k] ^= self.x[i * w + k];
            self.z[h * w + k] ^= self.z[i * w + k];
        }
    }

    /// Measures qubit `a` in the Z basis; `coin` is asked for the bit of a random outcome.
    pub(super) fn measure(&mut self, a: usize, coin: &mut dyn FnMut() -> bool) -> u8 {
        let (n, w) = (self.n, self.w);
        let p = (n..2 * n).find(|&p| Self::bit(&self.x, w, p, a));
        if let Some(p) = p {
            for i in 0..2 * n {
                if i != p && Self::bit(&self.x, w, i, a) {
                    self.rowsum(i, p);
                }
            }
            for k in 0..w {
                self.x[(p - n) * w + k] = self.x[p * w + k];
                self.z[(p - n) * w + k] = self.z[p * w + k];
                self.x[p * w + k] = 0;
                self.z[p * w + k] = 0;
            }
            self.r[p - n] = self.r[p];
            let out = coin();
            self.z[p * w + a / 64] |= 1 << (a % 64);
            self.r[p] = out;
            u8::from(out)
        } else {
            u8::from(self.determined(a))
        }
    }

    /// The outcome of measuring `a` when it is determined (no stabilizer has an X on it).
    fn determined(&mut self, a: usize) -> bool {
        let (n, w) = (self.n, self.w);
        let s = 2 * n;
        self.clear_scratch();
        for i in 0..n {
            if Self::bit(&self.x, w, i, a) {
                self.rowsum(s, i + n);
            }
        }
        self.r[s]
    }

    fn clear_scratch(&mut self) {
        let (s, w) = (2 * self.n, self.w);
        for k in 0..w {
            self.x[s * w + k] = 0;
            self.z[s * w + k] = 0;
        }
        self.r[s] = false;
    }

    /// `<P>` for a Pauli string (sorted or not, one entry per qubit): 0, +1 or -1.
    pub(super) fn expectation(&mut self, ops: &[(char, usize)]) -> f64 {
        let (n, w) = (self.n, self.w);
        let mut px = vec![0u64; w];
        let mut pz = vec![0u64; w];
        for &(p, q) in ops {
            let m = 1u64 << (q % 64);
            if matches!(p, 'X' | 'Y') {
                px[q / 64] ^= m;
            }
            if matches!(p, 'Z' | 'Y') {
                pz[q / 64] ^= m;
            }
        }
        let anti = |t: &Tableau, row: usize| -> bool {
            let mut par = 0u32;
            for k in 0..w {
                par ^= ((t.x[row * w + k] & pz[k]) ^ (t.z[row * w + k] & px[k])).count_ones() & 1;
            }
            par == 1
        };
        if (n..2 * n).any(|row| anti(self, row)) {
            return 0.0;
        }
        self.clear_scratch();
        for j in 0..n {
            if anti(self, j) {
                self.rowsum(2 * n, n + j);
            }
        }
        if self.r[2 * n] { -1.0 } else { 1.0 }
    }

    /// The stabilizer generators as `+XYZ...` strings.
    pub(super) fn stabilizers(&self) -> Vec<String> {
        (self.n..2 * self.n)
            .map(|row| {
                let mut s = String::with_capacity(self.n + 1);
                s.push(if self.r[row] { '-' } else { '+' });
                for q in 0..self.n {
                    s.push(
                        match (
                            Self::bit(&self.x, self.w, row, q),
                            Self::bit(&self.z, self.w, row, q),
                        ) {
                            (false, false) => 'I',
                            (true, false) => 'X',
                            (true, true) => 'Y',
                            (false, true) => 'Z',
                        },
                    );
                }
                s
            })
            .collect()
    }

    /// Samples `shots` basis states of the final state, as bit-vectors (bit `q` of the vector
    /// is qubit `q`): one reference sample, then random combinations of the stabilizers'
    /// X parts.
    pub(super) fn sample(&self, shots: usize, rng: &mut Rng) -> Vec<Vec<u64>> {
        let (n, w) = (self.n, self.w);
        let mut t = self.clone();
        let mut reference = vec![0u64; w];
        for q in 0..n {
            let mut coin = || rng.next_u64() & 1 == 1;
            if t.measure(q, &mut coin) == 1 {
                reference[q / 64] |= 1 << (q % 64);
            }
        }
        // a basis of the X parts keeps a shot at rank(X) coin flips instead of n
        let mut basis: Vec<Vec<u64>> = Vec::new();
        let mut pivots: Vec<usize> = Vec::new();
        for row in n..2 * n {
            let mut v: Vec<u64> = self.x[row * w..(row + 1) * w].to_vec();
            for (b, &p) in basis.iter().zip(&pivots) {
                if v[p / 64] >> (p % 64) & 1 == 1 {
                    for k in 0..w {
                        v[k] ^= b[k];
                    }
                }
            }
            if let Some(p) = (0..n).find(|&q| v[q / 64] >> (q % 64) & 1 == 1) {
                basis.push(v);
                pivots.push(p);
            }
        }
        (0..shots)
            .map(|_| {
                let mut out = reference.clone();
                let mut bits = 0u64;
                let mut left = 0;
                for b in &basis {
                    if left == 0 {
                        bits = rng.next_u64();
                        left = 64;
                    }
                    if bits & 1 == 1 {
                        for k in 0..w {
                            out[k] ^= b[k];
                        }
                    }
                    bits >>= 1;
                    left -= 1;
                }
                out
            })
            .collect()
    }

    /// Dense state vector (qubit 0 most significant), up to a global phase, for tests: the
    /// projector `prod (1 + g) / 2` onto the stabilizer group, applied to a basis state.
    #[cfg(test)]
    pub(super) fn statevector(&self) -> Vec<C> {
        let n = self.n;
        assert!(n <= 12);
        let dim = 1usize << n;
        for b in 0..dim {
            let mut v = vec![C::ZERO; dim];
            v[b] = C::ONE;
            for row in n..2 * n {
                let (mut x, mut z, mut ny) = (0usize, 0usize, 0u32);
                for q in 0..n {
                    let bitq = 1usize << (n - 1 - q);
                    let (xb, zb) = (
                        Self::bit(&self.x, self.w, row, q),
                        Self::bit(&self.z, self.w, row, q),
                    );
                    if xb {
                        x |= bitq;
                    }
                    if zb {
                        z |= bitq;
                    }
                    ny += u32::from(xb && zb);
                }
                let mut next = v.clone();
                for (j, a) in v.iter().enumerate() {
                    // P|j> = i^ny (-1)^|j&z| |j^x>
                    let mut ph = [
                        C::ONE,
                        C { re: 0.0, im: 1.0 },
                        C { re: -1.0, im: 0.0 },
                        C { re: 0.0, im: -1.0 },
                    ][(ny % 4) as usize];
                    if (j & z).count_ones() % 2 == 1 {
                        ph = C {
                            re: -ph.re,
                            im: -ph.im,
                        };
                    }
                    if self.r[row] {
                        ph = C {
                            re: -ph.re,
                            im: -ph.im,
                        };
                    }
                    let t = a.mul(ph);
                    next[j ^ x] = next[j ^ x].add(t);
                }
                v = next
                    .into_iter()
                    .map(|a| C {
                        re: a.re / 2.0,
                        im: a.im / 2.0,
                    })
                    .collect();
            }
            let norm: f64 = v.iter().map(|a| a.mag2()).sum();
            if norm > 1e-9 {
                let s = norm.sqrt();
                return v
                    .into_iter()
                    .map(|a| C {
                        re: a.re / s,
                        im: a.im / s,
                    })
                    .collect();
            }
        }
        unreachable!("a stabilizer state always overlaps some basis state")
    }
}

// ---- Clifford recognition and decomposition ----------------------------------------------------

/// A step of a decomposition, on local qubits 0 and 1.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Prim {
    H(u8),
    S(u8),
    Cx(u8, u8),
}

/// A signed Pauli on up to two local qubits: bit `i` of `x`/`z` is local qubit `i`.
type Img = (u8, u8, bool);

fn img_apply(p: Prim, (x, z, r): Img) -> Img {
    let bit = |v: u8, q: u8| v >> q & 1 == 1;
    match p {
        Prim::H(q) => {
            let (xb, zb) = (bit(x, q), bit(z, q));
            let m = 1 << q;
            let (x, z) = if xb != zb { (x ^ m, z ^ m) } else { (x, z) };
            (x, z, r ^ (xb & zb))
        }
        Prim::S(q) => {
            let (xb, zb) = (bit(x, q), bit(z, q));
            (x, if xb { z ^ (1 << q) } else { z }, r ^ (xb & zb))
        }
        Prim::Cx(a, b) => {
            let (xa, za, xb, zb) = (bit(x, a), bit(z, a), bit(x, b), bit(z, b));
            let r = r ^ (xa & zb & (xb ^ za ^ true));
            let x = if xa { x ^ (1 << b) } else { x };
            let z = if zb { z ^ (1 << a) } else { z };
            (x, z, r)
        }
    }
}

fn pack(images: &[Img]) -> u32 {
    images.iter().fold(0u32, |k, &(x, z, r)| {
        (k << 5) | u32::from(x) | u32::from(z) << 2 | u32::from(r) << 4
    })
}

/// Every Clifford on `k` qubits (up to phase) with a shortest `H`/`S`/`CX` sequence for it,
/// by breadth-first search over the images of `X_i` and `Z_i`.
fn table(k: usize) -> &'static HashMap<u32, Vec<Prim>> {
    static T1: OnceLock<HashMap<u32, Vec<Prim>>> = OnceLock::new();
    static T2: OnceLock<HashMap<u32, Vec<Prim>>> = OnceLock::new();
    let build = |k: usize| {
        let prims: Vec<Prim> = if k == 1 {
            vec![Prim::H(0), Prim::S(0)]
        } else {
            vec![
                Prim::H(0),
                Prim::H(1),
                Prim::S(0),
                Prim::S(1),
                Prim::Cx(0, 1),
                Prim::Cx(1, 0),
            ]
        };
        let mut start: Vec<Img> = Vec::new();
        for q in 0..k {
            start.push((1 << q, 0, false));
            start.push((0, 1 << q, false));
        }
        let mut seen: HashMap<u32, Vec<Prim>> = HashMap::new();
        seen.insert(pack(&start), Vec::new());
        let mut frontier = vec![start];
        while !frontier.is_empty() {
            let mut next = Vec::new();
            for imgs in frontier {
                let path = seen[&pack(&imgs)].clone();
                for &p in &prims {
                    let moved: Vec<Img> = imgs.iter().map(|&i| img_apply(p, i)).collect();
                    let key = pack(&moved);
                    if let std::collections::hash_map::Entry::Vacant(e) = seen.entry(key) {
                        let mut path = path.clone();
                        path.push(p);
                        e.insert(path);
                        next.push(moved);
                    }
                }
            }
            frontier = next;
        }
        seen
    };
    if k == 1 {
        T1.get_or_init(|| build(1))
    } else {
        T2.get_or_init(|| build(2))
    }
}

const TOL: f64 = 5e-8;

/// Matrix of the Hermitian Pauli with local-qubit masks `x`, `z` on `k` qubits (local qubit 0
/// is the most significant bit of a matrix index).
fn pauli_matrix(x: u8, z: u8, k: usize) -> Vec<C> {
    let d = 1usize << k;
    let flip = |m: u8| {
        (0..k)
            .filter(|&q| m >> q & 1 == 1)
            .fold(0usize, |a, q| a | 1 << (k - 1 - q))
    };
    let (xi, zi) = (flip(x), flip(z));
    let ny = (x & z).count_ones();
    let mut m = vec![C::ZERO; d * d];
    for j in 0..d {
        let mut ph = [
            C::ONE,
            C { re: 0.0, im: 1.0 },
            C { re: -1.0, im: 0.0 },
            C { re: 0.0, im: -1.0 },
        ][(ny % 4) as usize];
        if (j & zi).count_ones() % 2 == 1 {
            ph = C {
                re: -ph.re,
                im: -ph.im,
            };
        }
        m[(j ^ xi) * d + j] = ph;
    }
    m
}

fn matmul(a: &[C], b: &[C], d: usize) -> Vec<C> {
    let mut o = vec![C::ZERO; d * d];
    for i in 0..d {
        for k in 0..d {
            let aik = a[i * d + k];
            for j in 0..d {
                o[i * d + j] = o[i * d + j].add(aik.mul(b[k * d + j]));
            }
        }
    }
    o
}

fn dagger(a: &[C], d: usize) -> Vec<C> {
    let mut o = vec![C::ZERO; d * d];
    for i in 0..d {
        for j in 0..d {
            o[j * d + i] = C {
                re: a[i * d + j].re,
                im: -a[i * d + j].im,
            };
        }
    }
    o
}

/// The images of `X_i` and `Z_i` under `U`, when `U P U^dagger` is a signed Pauli for all of
/// them.
fn clifford_images(u: &[C], k: usize) -> Option<Vec<Img>> {
    let d = 1usize << k;
    let ud = dagger(u, d);
    let mut out = Vec::new();
    for q in 0..k {
        for (x, z) in [(1u8 << q, 0u8), (0, 1 << q)] {
            let g = pauli_matrix(x, z, k);
            let img = matmul(&matmul(u, &g, d), &ud, d);
            let mut found = None;
            'search: for qx in 0..(1u8 << k) {
                for qz in 0..(1u8 << k) {
                    let cand = pauli_matrix(qx, qz, k);
                    for (sign, r) in [(1.0, false), (-1.0, true)] {
                        let ok = img.iter().zip(&cand).all(|(a, b)| {
                            (a.re - sign * b.re).abs() < TOL && (a.im - sign * b.im).abs() < TOL
                        });
                        if ok {
                            found = Some((qx, qz, r));
                            break 'search;
                        }
                    }
                }
            }
            out.push(found?);
        }
    }
    Some(out)
}

/// The `H`/`S`/`CX` steps of the unitary `u` (`k` qubits), or `None` when it is not a Clifford.
fn decompose(u: &[C], k: usize) -> Option<Vec<Prim>> {
    let images = clifford_images(u, k)?;
    table(k).get(&pack(&images)).cloned()
}

impl Tableau {
    fn run_prims(&mut self, steps: &[Prim], qs: &[usize]) {
        for p in steps {
            match *p {
                Prim::H(a) => self.h(qs[a as usize]),
                Prim::S(a) => self.s(qs[a as usize]),
                Prim::Cx(a, b) => self.cx(qs[a as usize], qs[b as usize]),
            }
        }
    }
}

/// The backend: a tableau and the cached decompositions.
pub(super) struct Stabilizer {
    pub(super) t: Tableau,
    cache: HashMap<Vec<u64>, Option<Vec<Prim>>>,
}

impl Stabilizer {
    pub(super) fn new(n: usize) -> Self {
        Stabilizer {
            t: Tableau::new(n),
            cache: HashMap::new(),
        }
    }

    /// Applies the unitary `u` on `qs` (local order) or says why it cannot.
    fn unitary(&mut self, u: &[C], qs: &[usize], op: &Op) -> Result<(), String> {
        // the exact bits of the matrix: two gates share an entry only when they are equal
        let key: Vec<u64> = u
            .iter()
            .flat_map(|a| [a.re.to_bits(), a.im.to_bits()])
            .collect();
        let steps = match self.cache.get(&key) {
            Some(s) => s.clone(),
            None => {
                let s = decompose(u, qs.len());
                self.cache.insert(key, s.clone());
                s
            }
        };
        match steps {
            Some(s) => {
                self.t.run_prims(&s, qs);
                Ok(())
            }
            None => Err(format!(
                "the stabilizer backend only runs Clifford gates, and line {} ({}) is not one: use --backend mps (or the default state vector) for this circuit",
                op.line,
                op.label().split_once(": ").map_or("", |(_, g)| g)
            )),
        }
    }
}

pub(super) fn controlled(m: &[[C; 2]; 2]) -> Vec<C> {
    let mut u = vec![C::ZERO; 16];
    u[0] = C::ONE;
    u[5] = C::ONE;
    for r in 0..2 {
        for c in 0..2 {
            u[(2 + r) * 4 + 2 + c] = m[r][c];
        }
    }
    u
}

impl Stabilizer {
    /// The one-qubit gate of `op`, with its controls, on the target `t`.
    pub(super) fn apply_target(&mut self, op: &Op, t: usize) -> Result<(), String> {
        let Some(m) = op.mat.or_else(|| gate_matrix(&op.gate)) else {
            return Err(format!("line {}: unknown gate {}", op.line, op.gate));
        };
        match op.controls.as_slice() {
            [] => self.unitary(&[m[0][0], m[0][1], m[1][0], m[1][1]], &[t], op),
            [c] => self.unitary(&controlled(&m), &[*c, t], op),
            _ => Err(format!(
                "the stabilizer backend only runs Clifford gates, and line {} has {} controls: use --backend mps (or the default state vector) for this circuit",
                op.line,
                op.controls.len()
            )),
        }
    }

    pub(super) fn apply_op(&mut self, op: &Op) -> Result<(), String> {
        if op.gate == "SWAP" {
            if !op.controls.is_empty() {
                return Err(format!(
                    "the stabilizer backend only runs Clifford gates, and line {} (a controlled SWAP) is not one: use --backend mps (or the default state vector) for this circuit",
                    op.line
                ));
            }
            let (a, b) = (op.targets[0], op.targets[1]);
            self.t.cx(a, b);
            self.t.cx(b, a);
            self.t.cx(a, b);
            return Ok(());
        }
        if let Some(big) = &op.big {
            if !op.controls.is_empty() || op.targets.len() != 2 {
                return Err(format!(
                    "the stabilizer backend cannot run line {} (a MATRIX gate on {} qubits with {} controls): only one- and two-qubit Cliffords",
                    op.line,
                    op.targets.len(),
                    op.controls.len()
                ));
            }
            let mut qs = op.targets.clone();
            qs.sort_unstable();
            return self.unitary(big, &qs, op);
        }
        for &t in &op.targets {
            self.apply_target(op, t)?;
        }
        Ok(())
    }

    pub(super) fn measure_q(&mut self, q: usize, rng: &mut Rng) -> u8 {
        let mut coin = || rng.next_u64() & 1 == 1;
        self.t.measure(q, &mut coin)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tables_hold_every_clifford() {
        assert_eq!(table(1).len(), 24);
        assert_eq!(table(2).len(), 11520);
    }

    #[test]
    fn ghz_stabilizers_and_expectations() {
        let mut t = Tableau::new(3);
        t.h(0);
        t.cx(0, 1);
        t.cx(1, 2);
        assert_eq!(t.expectation(&[('Z', 0), ('Z', 1)]), 1.0);
        assert_eq!(t.expectation(&[('X', 0), ('X', 1), ('X', 2)]), 1.0);
        assert_eq!(t.expectation(&[('Z', 0)]), 0.0);
        assert_eq!(t.expectation(&[('Y', 0), ('Y', 1), ('X', 2)]), -1.0);
    }

    #[test]
    fn measuring_ghz_gives_equal_bits() {
        let mut rng = Rng(12345);
        for _ in 0..50 {
            let mut t = Tableau::new(70);
            t.h(0);
            for q in 1..70 {
                t.cx(q - 1, q);
            }
            let mut coin = || rng.next_u64() & 1 == 1;
            let first = t.measure(0, &mut coin);
            for q in 1..70 {
                assert_eq!(t.measure(q, &mut coin), first);
            }
        }
    }
}
