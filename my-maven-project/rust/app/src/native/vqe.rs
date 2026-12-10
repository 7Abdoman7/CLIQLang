//! VQE mode (`cliq <file> --vqe`): the session the original runs from `runVQESession`, with the
//! numerics rebuilt. Decisions and the list of original bugs it fixes: ADR-016, VQE_AUDIT.md.
//!
//! Pipeline: parse the circuit with `@` slots, read the four prompts, build the Hamiltonian as
//! Pauli strings, minimise the exact f64 energy, compare with the exact ground energy, write the
//! JSON file. Anything outside the subset returns `None` before output, as the rest of `native`.

#![allow(clippy::needless_range_loop)]

use super::*;

const BRIGHT_GREEN: &str = "\u{1b}[92m";
const SEED: u64 = 42;
/// Largest register the exact reference is computed for.
const MAX_REFERENCE_QUBITS: usize = 16;
/// Dense diagonalisation up to this many qubits; Lanczos above it.
const MAX_DENSE_QUBITS: usize = 7;
const STARTS: usize = 8;

// ---- f64 complex numbers and state vector -------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Debug)]
struct Z {
    re: f64,
    im: f64,
}

impl Z {
    const ZERO: Z = Z { re: 0.0, im: 0.0 };
    const ONE: Z = Z { re: 1.0, im: 0.0 };
    fn new(re: f64, im: f64) -> Z {
        Z { re, im }
    }
    fn mul(self, o: Z) -> Z {
        Z::new(
            self.re * o.re - self.im * o.im,
            self.re * o.im + self.im * o.re,
        )
    }
    fn add(self, o: Z) -> Z {
        Z::new(self.re + o.re, self.im + o.im)
    }
    fn conj(self) -> Z {
        Z::new(self.re, -self.im)
    }
}

type M2 = [[Z; 2]; 2];

fn widen(m: &Mat2) -> M2 {
    let z = |c: C| Z::new(f64::from(c.re), f64::from(c.im));
    [[z(m[0][0]), z(m[0][1])], [z(m[1][0]), z(m[1][1])]]
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Kind {
    Rx,
    Ry,
    Rz,
    Ph,
    Rph,
}

impl Kind {
    fn of(name: &str) -> Option<Kind> {
        Some(match name.to_ascii_uppercase().as_str() {
            "RX" => Kind::Rx,
            "RY" => Kind::Ry,
            "RZ" => Kind::Rz,
            "PH" => Kind::Ph,
            "RPH" => Kind::Rph,
            _ => return None,
        })
    }

    /// The matrices of `parametric` (QuantumGates.*Map), in f64.
    fn matrix(self, a: f64) -> M2 {
        let (c, s) = (a.cos(), a.sin());
        let (hc, hs) = ((a / 2.0).cos(), (a / 2.0).sin());
        let z = Z::ZERO;
        match self {
            Kind::Ph => [[Z::new(c, s), z], [z, Z::new(c, s)]],
            Kind::Rph => [[Z::ONE, z], [z, Z::new(c, s)]],
            Kind::Rx => [
                [Z::new(hc, 0.0), Z::new(0.0, -hs)],
                [Z::new(0.0, -hs), Z::new(hc, 0.0)],
            ],
            Kind::Ry => [
                [Z::new(hc, 0.0), Z::new(-hs, 0.0)],
                [Z::new(hs, 0.0), Z::new(hc, 0.0)],
            ],
            Kind::Rz => [[Z::new(hc, -hs), z], [z, Z::new(hc, hs)]],
        }
    }
}

struct Sv {
    n: usize,
    a: Vec<Z>,
}

impl Sv {
    fn zero(n: usize) -> Sv {
        let mut a = vec![Z::ZERO; 1 << n];
        a[0] = Z::ONE;
        Sv { n, a }
    }

    fn bit(&self, q: usize) -> usize {
        1 << (self.n - 1 - q)
    }

    fn single(&mut self, m: &M2, t: usize, cmask: usize) {
        let tb = self.bit(t);
        for i in 0..self.a.len() {
            if i & tb == 0 && i & cmask == cmask {
                let (x, y) = (self.a[i], self.a[i | tb]);
                self.a[i] = m[0][0].mul(x).add(m[0][1].mul(y));
                self.a[i | tb] = m[1][0].mul(x).add(m[1][1].mul(y));
            }
        }
    }

    fn swap(&mut self, p: usize, q: usize, cmask: usize) {
        let (pb, qb) = (self.bit(p), self.bit(q));
        for i in 0..self.a.len() {
            if i & cmask == cmask && i & pb != 0 && i & qb == 0 {
                self.a.swap(i, (i ^ pb) | qb);
            }
        }
    }
}

fn fixed_matrix(op: &Op) -> Option<M2> {
    op.mat.as_ref().map(widen).or_else(|| {
        let h = std::f64::consts::FRAC_1_SQRT_2;
        let t = std::f64::consts::FRAC_PI_4;
        let (zr, o) = (Z::ZERO, Z::ONE);
        Some(match op.gate.as_str() {
            "H" => [
                [Z::new(h, 0.0), Z::new(h, 0.0)],
                [Z::new(h, 0.0), Z::new(-h, 0.0)],
            ],
            "X" => [[zr, o], [o, zr]],
            "Y" => [[zr, Z::new(0.0, -1.0)], [Z::new(0.0, 1.0), zr]],
            "Z" => [[o, zr], [zr, Z::new(-1.0, 0.0)]],
            "S" => [[o, zr], [zr, Z::new(0.0, 1.0)]],
            "I" => [[o, zr], [zr, o]],
            "U" => [[Z::new(-1.0, 0.0), zr], [zr, o]],
            "V" => [[Z::new(-1.0, 0.0), zr], [zr, Z::new(-1.0, 0.0)]],
            "T" => [[o, zr], [zr, Z::new(t.cos(), t.sin())]],
            _ => return None,
        })
    })
}

// ---- Circuit with parameter slots -------------------------------------------------------------

struct Step {
    /// Slot of the parameter this gate takes, if it is an `@` gate, and the angle expression
    /// over `@` (`"@"` itself for the plain gate).
    slot: Option<(usize, Kind, String)>,
    fixed: Option<M2>,
    swap: bool,
    controls: Vec<usize>,
    targets: Vec<usize>,
    text: String,
}

struct Ansatz {
    qubits: usize,
    params: usize,
    steps: Vec<Step>,
}

/// `Err(message)` for what a VQE circuit may not hold.
fn build_ansatz(circuit: &Circuit) -> Result<Ansatz, String> {
    if circuit.noise.any() {
        return Err("VQE circuits cannot use NOISE: the energy of a noisy circuit is not defined".into());
    }
    let mut steps = Vec::new();
    let mut params = 0;
    for op in &circuit.ops {
        if op.measure {
            return Err(format!(
                "VQE circuits cannot contain MEASURE (line {}): the energy is taken on the final state",
                op.line
            ));
        }
        if op.cond.is_some() {
            return Err(format!(
                "VQE circuits cannot contain if/while blocks (line {}): the circuit must not depend on measurements",
                op.line
            ));
        }
        if op.big.is_some() {
            return Err(format!(
                "VQE circuits cannot use a MATRIX gate across several qubits (line {})",
                op.line
            ));
        }
        if op.info.is_some() {
            continue;
        }
        let swap = op.gate == "SWAP";
        let parametric = op
            .gate
            .split_once('(')
            .filter(|(_, rest)| rest.contains('@'))
            .and_then(|(name, rest)| Some((name, rest.strip_suffix(')')?)));
        let (slot, fixed) = if let Some((name, expr)) = parametric {
            params += 1;
            let Some(kind) = Kind::of(name) else {
                return Err(format!(
                    "{name}(@) on line {} is not a parametric gate: '@' needs Rx, Ry, Rz, Ph or RPh",
                    op.line
                ));
            };
            (Some((params - 1, kind, expr.to_string())), None)
        } else if swap {
            (None, None)
        } else {
            let Some(m) = fixed_matrix(op) else {
                return Err(format!(
                    "VQE circuits cannot use the gate {} (line {})",
                    op.label(),
                    op.line
                ));
            };
            (None, Some(m))
        };
        steps.push(Step {
            slot,
            fixed,
            swap,
            controls: op.controls.clone(),
            targets: op.targets.clone(),
            text: format!("{} {} {}", op.gate, op.controls_raw, op.targets_raw),
        });
    }
    Ok(Ansatz {
        qubits: circuit.qubits,
        params,
        steps,
    })
}

impl Ansatz {
    fn prepare(&self, n: usize, theta: &[f64]) -> Sv {
        let mut sv = Sv::zero(n);
        for s in &self.steps {
            let cmask: usize = s.controls.iter().map(|&q| sv.bit(q)).sum();
            if s.swap {
                sv.swap(s.targets[0], s.targets[1], cmask);
                continue;
            }
            let m = match (&s.slot, &s.fixed) {
                (Some((k, kind, expr)), _) => kind.matrix(angle_with(expr, theta[*k]).unwrap_or(0.0)),
                (None, Some(m)) => *m,
                _ => continue,
            };
            for &t in &s.targets {
                sv.single(&m, t, cmask);
            }
        }
        sv
    }

    /// The circuit as text with the optimised angles filled in.
    fn finalize(&self, theta: &[f64]) -> String {
        self.steps
            .iter()
            .map(|s| match &s.slot {
                Some((k, kind, expr)) => {
                    let name = format!("{kind:?}");
                    let rest = s.text.split_once(' ').map_or("", |p| p.1);
                    let angle = angle_with(expr, theta[*k]).unwrap_or(0.0);
                    format!("{name}({angle:.6}) {rest}")
                }
                None => s.text.clone(),
            })
            .collect::<Vec<_>>()
            .join("\n")
    }
}

// ---- Hamiltonian ---------------------------------------------------------------------------------

/// One Pauli string: `P|j> = i^ny (-1)^popcount(j & z) |j ^ x>`.
#[derive(Clone, Debug, PartialEq)]
struct Term {
    coeff: f64,
    x: usize,
    z: usize,
    ny: u32,
    ops: Vec<(char, usize)>,
}

#[derive(Debug)]
struct Hamiltonian {
    /// Qubits the Hamiltonian itself touches (highest index + 1; 1 for a bare identity).
    qubits: usize,
    raw: String,
    terms: Vec<(f64, Vec<(char, usize)>)>,
}

fn split_terms(s: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let chars: Vec<char> = s.chars().collect();
    for (i, &c) in chars.iter().enumerate() {
        let exponent = (c == '+' || c == '-')
            && i > 0
            && matches!(chars[i - 1], 'e' | 'E')
            && i > 1
            && (chars[i - 2].is_ascii_digit() || chars[i - 2] == '.')
            && chars.get(i + 1).is_some_and(char::is_ascii_digit);
        if (c == '+' || c == '-')
            && !exponent
            && !cur.trim().trim_matches(['+', '-']).trim().is_empty()
        {
            out.push(std::mem::take(&mut cur));
        }
        cur.push(c);
    }
    if !cur.trim().is_empty() {
        out.push(cur);
    }
    out
}

fn parse_hamiltonian(text: &str) -> Result<Hamiltonian, String> {
    if text.trim().is_empty() {
        return Err("Hamiltonian string cannot be null or empty".into());
    }
    // The original's qubit count comes from `[XYZ]<digits>` anywhere in the text.
    let has_index = text
        .as_bytes()
        .windows(2)
        .any(|w| matches!(w[0], b'X' | b'Y' | b'Z') && w[1].is_ascii_digit());
    if !has_index {
        return Err(format!("No qubit indices found in Hamiltonian: {text}"));
    }
    let mut terms = Vec::new();
    let mut highest: Option<usize> = None;
    for raw in split_terms(text) {
        let mut t = raw.trim();
        let mut sign = 1.0;
        while let Some(rest) = t.strip_prefix(['+', '-']) {
            if t.starts_with('-') {
                sign = -sign;
            }
            t = rest.trim_start();
        }
        // Coefficient: a leading number, optionally followed by `*`.
        let end = t
            .char_indices()
            .find(|&(i, c)| {
                !(c.is_ascii_digit()
                    || c == '.'
                    || ((c == 'e' || c == 'E')
                        && i > 0
                        && t[..i].chars().all(|d| d.is_ascii_digit() || d == '.')
                        && t[i + 1..]
                            .trim_start_matches(['+', '-'])
                            .starts_with(|d: char| d.is_ascii_digit()))
                    || ((c == '+' || c == '-')
                        && i > 0
                        && matches!(t.as_bytes()[i - 1], b'e' | b'E')))
            })
            .map_or(t.len(), |(i, _)| i);
        let (num, rest) = t.split_at(end);
        let coeff = if num.is_empty() {
            1.0
        } else {
            num.parse::<f64>()
                .map_err(|_| format!("Invalid coefficient: {num}"))?
        };
        if !coeff.is_finite() {
            return Err(format!("Coefficient out of range: {num}"));
        }
        let rest = rest.trim_start().trim_start_matches('*').trim();
        let mut ops: Vec<(char, usize)> = Vec::new();
        for factor in rest.split(|c: char| c == '*' || c.is_whitespace()) {
            if factor.is_empty() {
                continue;
            }
            if factor == "I" {
                continue;
            }
            let mut chars = factor.chars();
            let p = chars.next().unwrap_or(' ');
            let idx = chars.as_str();
            if factor.starts_with('(') || factor.contains(['i', 'j']) {
                return Err(format!(
                    "Complex coefficients are not supported ('{}'): a Pauli-sum Hamiltonian needs real coefficients to be Hermitian",
                    raw.trim()
                ));
            }
            if !matches!(p, 'X' | 'Y' | 'Z' | 'I')
                || idx.is_empty()
                || !idx.bytes().all(|b| b.is_ascii_digit())
                || idx.len() > 3
            {
                return Err(format!("Invalid Pauli term: {factor}"));
            }
            let q: usize = idx
                .parse()
                .map_err(|_| format!("Invalid Pauli term: {factor}"))?;
            highest = Some(highest.map_or(q, |h| h.max(q)));
            if p == 'I' {
                continue;
            }
            if ops.iter().any(|&(_, oq)| oq == q) {
                return Err(format!("Qubit {q} appears twice in term '{}'", raw.trim()));
            }
            ops.push((p, q));
        }
        if num.is_empty() && rest.is_empty() {
            return Err(format!("Invalid term: '{}'", raw.trim()));
        }
        terms.push((sign * coeff, ops));
    }
    if terms.is_empty() {
        return Err(format!(
            "No valid Pauli operators found in Hamiltonian: {text}"
        ));
    }
    if !terms.iter().map(|(c, _)| c.abs()).sum::<f64>().is_finite() {
        return Err("Hamiltonian coefficients are too large: their sum overflows".into());
    }
    Ok(Hamiltonian {
        qubits: highest.map_or(1, |h| h + 1),
        raw: text.trim().to_string(),
        terms,
    })
}

impl Hamiltonian {
    fn compile(&self, n: usize) -> Vec<Term> {
        self.terms
            .iter()
            .map(|(coeff, ops)| {
                let (mut x, mut z, mut ny) = (0usize, 0usize, 0u32);
                for &(p, q) in ops {
                    let b = 1usize << (n - 1 - q);
                    match p {
                        'X' => x |= b,
                        'Z' => z |= b,
                        _ => {
                            x |= b;
                            z |= b;
                            ny += 1;
                        }
                    }
                }
                Term {
                    coeff: *coeff,
                    x,
                    z,
                    ny,
                    ops: ops.clone(),
                }
            })
            .collect()
    }
}

fn i_pow(k: u32) -> Z {
    match k % 4 {
        0 => Z::ONE,
        1 => Z::new(0.0, 1.0),
        2 => Z::new(-1.0, 0.0),
        _ => Z::new(0.0, -1.0),
    }
}

/// `<psi| P |psi>` for one Pauli string (real for a Hermitian P).
fn pauli_expectation(t: &Term, a: &[Z]) -> f64 {
    let ph = i_pow(t.ny);
    let mut acc = Z::ZERO;
    for (j, &v) in a.iter().enumerate() {
        let sign = if (j & t.z).count_ones().is_multiple_of(2) {
            1.0
        } else {
            -1.0
        };
        let term = a[j ^ t.x].conj().mul(v);
        acc = acc.add(Z::new(term.re * sign, term.im * sign));
    }
    acc.mul(ph).re
}

fn energy(terms: &[Term], a: &[Z]) -> f64 {
    terms
        .iter()
        .map(|t| {
            if t.ops.is_empty() {
                t.coeff
            } else {
                t.coeff * pauli_expectation(t, a)
            }
        })
        .sum()
}

// ---- Exact reference energy ----------------------------------------------------------------------

/// Eigenvalues of a real symmetric matrix (cyclic Jacobi), ascending.
fn jacobi_eigenvalues(mut m: Vec<Vec<f64>>) -> Vec<f64> {
    let n = m.len();
    for _ in 0..100 {
        let mut off = 0.0;
        for i in 0..n {
            for j in i + 1..n {
                off += m[i][j] * m[i][j];
            }
        }
        if off < 1e-26 {
            break;
        }
        for p in 0..n {
            for q in p + 1..n {
                if m[p][q].abs() < 1e-300 {
                    continue;
                }
                let theta = (m[q][q] - m[p][p]) / (2.0 * m[p][q]);
                let t = theta.signum() / (theta.abs() + (theta * theta + 1.0).sqrt());
                let t = if theta == 0.0 { 1.0 } else { t };
                let c = 1.0 / (t * t + 1.0).sqrt();
                let s = t * c;
                for k in 0..n {
                    let (kp, kq) = (m[k][p], m[k][q]);
                    m[k][p] = c * kp - s * kq;
                    m[k][q] = s * kp + c * kq;
                }
                for k in 0..n {
                    let (pk, qk) = (m[p][k], m[q][k]);
                    m[p][k] = c * pk - s * qk;
                    m[q][k] = s * pk + c * qk;
                }
            }
        }
    }
    let mut ev: Vec<f64> = (0..n).map(|i| m[i][i]).collect();
    ev.sort_by(f64::total_cmp);
    ev
}

fn apply_h(terms: &[Term], v: &[Z]) -> Vec<Z> {
    let mut out = vec![Z::ZERO; v.len()];
    for t in terms {
        let ph = i_pow(t.ny);
        for (j, &x) in v.iter().enumerate() {
            let sign = if (j & t.z).count_ones().is_multiple_of(2) {
                t.coeff
            } else {
                -t.coeff
            };
            let add = ph.mul(x);
            let k = j ^ t.x;
            out[k] = out[k].add(Z::new(add.re * sign, add.im * sign));
        }
    }
    out
}

fn dot(a: &[Z], b: &[Z]) -> Z {
    a.iter()
        .zip(b)
        .fold(Z::ZERO, |acc, (x, y)| acc.add(x.conj().mul(*y)))
}

fn lowest_eigenvalues_dense(terms: &[Term], n: usize) -> Vec<f64> {
    let dim = 1usize << n;
    // Real symmetric embedding [[A, -B], [B, A]] of H = A + iB.
    let mut m = vec![vec![0.0; 2 * dim]; 2 * dim];
    for t in terms {
        let ph = i_pow(t.ny);
        for j in 0..dim {
            let sign = if (j & t.z).count_ones().is_multiple_of(2) {
                t.coeff
            } else {
                -t.coeff
            };
            let (re, im) = (ph.re * sign, ph.im * sign);
            let i = j ^ t.x;
            m[i][j] += re;
            m[dim + i][dim + j] += re;
            m[dim + i][j] += im;
            m[i][dim + j] -= im;
        }
    }
    let mut ev = jacobi_eigenvalues(m);
    // Each eigenvalue of H appears twice in the embedding.
    ev.dedup_by(|a, b| (*a - *b).abs() < 0.0);
    ev.into_iter().step_by(2).collect()
}

fn lanczos_lowest(terms: &[Term], n: usize, rng: &mut Rng64) -> f64 {
    let dim = 1usize << n;
    let mut v: Vec<Z> = (0..dim)
        .map(|_| Z::new(rng.unit() - 0.5, rng.unit() - 0.5))
        .collect();
    let norm = dot(&v, &v).re.sqrt();
    for x in &mut v {
        *x = Z::new(x.re / norm, x.im / norm);
    }
    let mut basis = vec![v];
    let (mut alpha, mut beta): (Vec<f64>, Vec<f64>) = (Vec::new(), Vec::new());
    let mut last = f64::INFINITY;
    let max_steps = dim.min(250);
    for k in 0..max_steps {
        let mut w = apply_h(terms, &basis[k]);
        let a = dot(&basis[k], &w).re;
        alpha.push(a);
        // Full reorthogonalisation, twice for stability.
        for _ in 0..2 {
            for b in &basis {
                let c = dot(b, &w);
                for (wi, bi) in w.iter_mut().zip(b) {
                    let p = c.mul(*bi);
                    *wi = Z::new(wi.re - p.re, wi.im - p.im);
                }
            }
        }
        let bn = dot(&w, &w).re.sqrt();
        if k >= 5 || bn < 1e-10 {
            let sz = alpha.len();
            let mut t = vec![vec![0.0; sz]; sz];
            for i in 0..sz {
                t[i][i] = alpha[i];
                if i + 1 < sz {
                    t[i][i + 1] = beta[i];
                    t[i + 1][i] = beta[i];
                }
            }
            let low = jacobi_eigenvalues(t)[0];
            if (low - last).abs() < 1e-12 || bn < 1e-10 {
                return low;
            }
            last = low;
        }
        if bn < 1e-10 {
            break;
        }
        beta.push(bn);
        basis.push(w.iter().map(|x| Z::new(x.re / bn, x.im / bn)).collect());
    }
    last
}

fn ground_energy(h: &Hamiltonian, n: usize) -> Option<f64> {
    if n > MAX_REFERENCE_QUBITS {
        return None;
    }
    let terms = h.compile(n);
    if n <= MAX_DENSE_QUBITS {
        return lowest_eigenvalues_dense(&terms, n).first().copied();
    }
    Some(lanczos_lowest(&terms, n, &mut Rng64::new(SEED)))
}

// ---- Optimiser -----------------------------------------------------------------------------------

struct Rng64(u64);

impl Rng64 {
    fn new(seed: u64) -> Rng64 {
        Rng64(seed)
    }
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    fn unit(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1u64 << 53) as f64
    }
}

struct Run {
    theta: Vec<f64>,
    energy: f64,
    iterations: usize,
    evals: usize,
    history: Vec<f64>,
}

fn gradient(f: &mut dyn FnMut(&[f64]) -> f64, x: &[f64]) -> Vec<f64> {
    let h = 1e-6;
    let mut g = vec![0.0; x.len()];
    let mut p = x.to_vec();
    for i in 0..x.len() {
        p[i] = x[i] + h;
        let up = f(&p);
        p[i] = x[i] - h;
        let down = f(&p);
        p[i] = x[i];
        g[i] = (up - down) / (2.0 * h);
    }
    g
}

fn bfgs(f: &mut dyn FnMut(&[f64]) -> f64, start: Vec<f64>, max_iter: usize) -> Run {
    let n = start.len();
    let mut x = start;
    let mut fx = f(&x);
    let mut evals = 1;
    let mut g = gradient(f, &x);
    evals += 2 * n;
    let mut inv: Vec<Vec<f64>> = (0..n)
        .map(|i| (0..n).map(|j| if i == j { 1.0 } else { 0.0 }).collect())
        .collect();
    let mut history = vec![fx];
    let mut iterations = 0;
    for _ in 0..max_iter {
        let gnorm = g.iter().map(|v| v * v).sum::<f64>().sqrt();
        if gnorm < 1e-9 {
            break;
        }
        iterations += 1;
        let mut d: Vec<f64> = (0..n)
            .map(|i| -(0..n).map(|j| inv[i][j] * g[j]).sum::<f64>())
            .collect();
        let mut slope: f64 = d.iter().zip(&g).map(|(a, b)| a * b).sum();
        if slope >= 0.0 {
            inv = (0..n)
                .map(|i| (0..n).map(|j| if i == j { 1.0 } else { 0.0 }).collect())
                .collect();
            d = g.iter().map(|v| -v).collect();
            slope = -gnorm * gnorm;
        }
        let mut step = 1.0;
        let mut xn = x.clone();
        let mut fnew = fx;
        let mut accepted = false;
        for _ in 0..40 {
            for i in 0..n {
                xn[i] = x[i] + step * d[i];
            }
            fnew = f(&xn);
            evals += 1;
            if fnew <= fx + 1e-4 * step * slope {
                accepted = true;
                break;
            }
            step *= 0.5;
        }
        if !accepted {
            break;
        }
        let gn = gradient(f, &xn);
        evals += 2 * n;
        let s: Vec<f64> = (0..n).map(|i| xn[i] - x[i]).collect();
        let y: Vec<f64> = (0..n).map(|i| gn[i] - g[i]).collect();
        let sy: f64 = s.iter().zip(&y).map(|(a, b)| a * b).sum();
        if sy > 1e-12 {
            let iy: Vec<f64> = (0..n)
                .map(|i| (0..n).map(|j| inv[i][j] * y[j]).sum())
                .collect();
            let yiy: f64 = y.iter().zip(&iy).map(|(a, b)| a * b).sum();
            for i in 0..n {
                for j in 0..n {
                    inv[i][j] +=
                        (1.0 + yiy / sy) * s[i] * s[j] / sy - (iy[i] * s[j] + s[i] * iy[j]) / sy;
                }
            }
        }
        let improvement = fx - fnew;
        x = xn.clone();
        fx = fnew;
        g = gn;
        history.push(fx);
        if improvement.abs() < 1e-13 {
            break;
        }
    }
    Run {
        theta: x,
        energy: fx,
        iterations,
        evals,
        history,
    }
}

fn minimise(ansatz: &Ansatz, terms: &[Term], n: usize, max_iter: usize, rng: &mut Rng64) -> Run {
    let mut f = |theta: &[f64]| energy(terms, &ansatz.prepare(n, theta).a);
    let mut best: Option<Run> = None;
    let (mut total_iter, mut total_evals) = (0, 0);
    for _ in 0..STARTS {
        let start: Vec<f64> = (0..ansatz.params)
            .map(|_| rng.unit() * std::f64::consts::TAU)
            .collect();
        let run = bfgs(&mut f, start, max_iter);
        total_iter += run.iterations;
        total_evals += run.evals;
        if best.as_ref().is_none_or(|b| run.energy < b.energy) {
            best = Some(run);
        }
    }
    let mut best = best.expect("at least one start");
    best.iterations = total_iter;
    best.evals = total_evals;
    best
}

// ---- Shot estimate -------------------------------------------------------------------------------

/// Energy estimated from `shots` measurements per Pauli term (each term in its own eigenbasis,
/// so one +-1 outcome per shot) and the standard error of that estimate.
fn shot_estimate(terms: &[Term], a: &[Z], shots: usize, rng: &mut Rng64) -> (f64, f64) {
    let (mut total, mut var) = (0.0, 0.0);
    for t in terms {
        if t.ops.is_empty() {
            total += t.coeff;
            continue;
        }
        let e = pauli_expectation(t, a).clamp(-1.0, 1.0);
        let p_plus = (1.0 + e) / 2.0;
        let plus = (0..shots).filter(|_| rng.unit() < p_plus).count();
        let mean = (2 * plus) as f64 / shots as f64 - 1.0;
        total += t.coeff * mean;
        var += t.coeff * t.coeff * (1.0 - e * e) / shots as f64;
    }
    (total, var.sqrt())
}

// ---- Output formatting -----------------------------------------------------------------------------

/// Java `%.<dec>f`, sign included (`fmt_f` is the unsigned core).
fn fmt_signed(x: f64, dec: usize) -> String {
    if x.is_sign_negative() {
        format!("-{}", fmt_f(-x, dec))
    } else {
        fmt_f(x, dec)
    }
}

/// Java `%.<prec>e`: `4.98e+00`.
fn fmt_e(x: f64, prec: usize) -> String {
    if x == 0.0 {
        return format!("{:.prec$}e+00", 0.0);
    }
    let s = format!("{x:.prec$e}");
    let (mant, exp) = s.split_once('e').unwrap_or((&s, "0"));
    let e: i32 = exp.parse().unwrap_or(0);
    format!("{mant}e{}{:02}", if e < 0 { '-' } else { '+' }, e.abs())
}

fn json_str(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn json_num(x: f64) -> String {
    if x.is_finite() {
        format!("{x}")
    } else {
        "null".into()
    }
}

fn json_list(v: &[f64]) -> String {
    format!(
        "[{}]",
        v.iter()
            .map(|x| json_num(*x))
            .collect::<Vec<_>>()
            .join(", ")
    )
}

struct Report<'a> {
    hamiltonian: &'a str,
    source: &'a str,
    qubits: usize,
    params: usize,
    iterations_cap: usize,
    iterations_used: usize,
    shots: usize,
    energy: f64,
    reference: Option<f64>,
    shot_energy: f64,
    shot_error: f64,
    theta: &'a [f64],
    history: &'a [f64],
    final_circuit: &'a str,
    elapsed_ms: u128,
}

impl Report<'_> {
    fn json(&self) -> String {
        let abs_err = self.reference.map(|r| (self.energy - r).abs());
        let opt = |v: Option<f64>| v.map_or("null".into(), json_num);
        format!(
            "{{\n  \"hamiltonian\": {},\n  \"circuit\": {},\n  \"num_qubits\": {},\n  \"num_parameters\": {},\n  \"max_iterations\": {},\n  \"iterations_used\": {},\n  \"shots\": {},\n  \"optimized_energy\": {},\n  \"analytical_energy\": {},\n  \"absolute_error\": {},\n  \"shot_estimate\": {},\n  \"shot_standard_error\": {},\n  \"optimized_parameters\": {},\n  \"energy_history\": {},\n  \"final_circuit\": {},\n  \"execution_time_ms\": {}\n}}\n",
            json_str(self.hamiltonian),
            json_str(self.source),
            self.qubits,
            self.params,
            self.iterations_cap,
            self.iterations_used,
            self.shots,
            json_num(self.energy),
            opt(self.reference),
            opt(abs_err),
            json_num(self.shot_energy),
            json_num(self.shot_error),
            json_list(self.theta),
            json_list(self.history),
            json_str(self.final_circuit),
            self.elapsed_ms,
        )
    }
}

// ---- Session -----------------------------------------------------------------------------------------

/// Asks for one value: the question is written out before the answer is read.
fn prompt(
    out: &mut String,
    lines: &mut dyn Iterator<Item = String>,
    text: &str,
) -> Option<String> {
    let _ = writeln!(out, "{BRIGHT_GREEN}{text}{RESET}");
    let _ = write!(out, "{BRIGHT_GREEN}> {RESET}");
    let mut stdout = std::io::stdout().lock();
    let _ = stdout.write_all(out.as_bytes());
    let _ = stdout.flush();
    out.clear();
    lines.next().map(|l| l.trim().to_string())
}

/// `parseIntInput`: the value, or `None` after the warning the original prints.
fn int_input(out: &mut String, text: &str, name: &str, min: i32, max: i32) -> Option<usize> {
    match text.strip_prefix('+').unwrap_or(text).parse::<i32>() {
        Ok(v) if (min..=max).contains(&v) => Some(v as usize),
        Ok(_) => {
            let _ = writeln!(
                out,
                "{}",
                warning(&format!(
                    "\u{26a0}\u{fe0f}  {name} must be between {min} and {max}"
                ))
            );
            None
        }
        Err(_) => {
            let _ = writeln!(
                out,
                "{}",
                warning(&format!(
                    "\u{26a0}\u{fe0f}  Invalid {name}. Please enter a valid integer."
                ))
            );
            None
        }
    }
}

/// Runs the VQE session, reading its answers from `lines`.
pub(super) fn run(src: &str, lines: &mut dyn Iterator<Item = String>) -> ExitCode {
    VQE_MODE.with(|m| m.set(true));
    let parsed = parse_circuit(src);
    VQE_MODE.with(|m| m.set(false));
    let Some(circuit) = parsed else {
        return report_parse_failure();
    };
    let ansatz = match build_ansatz(&circuit) {
        Ok(a) => a,
        Err(msg) => {
            let mut e = std::io::stderr().lock();
            let _ = e.write_all(circuit.warnings.as_bytes());
            let _ = writeln!(e, "{RED}Error: {msg}{RESET}");
            return ExitCode::from(1);
        }
    };
    if ansatz.params == 0 {
        let stderr = std::io::stderr();
        let mut e = stderr.lock();
        let _ = e.write_all(circuit.warnings.as_bytes());
        let _ = writeln!(
            e,
            "{RED}Error: --vqe flag is used but no parameterized gates ('@') were found in the circuit.{RESET}"
        );
        let _ = writeln!(
            e,
            "{}",
            info("VQE mode requires at least one parameterized gate (e.g., Rx(@)).")
        );
        return ExitCode::from(1);
    }

    let mut out = String::new();
    let _ = writeln!(out, "BLAS Optimization: ENABLED");
    let _ = writeln!(out, "SIMD Optimization: ENABLED");
    out.push_str(&circuit.prelude);
    let _ = writeln!(out, "{}", info("=== VQE Mode ==="));
    let _ = writeln!(out, "{}", info("Circuit Analysis:"));
    let _ = writeln!(
        out,
        "  Number of qubits: {}",
        highlight(&ansatz.qubits.to_string())
    );
    let _ = writeln!(
        out,
        "  Number of parameters (@): {}",
        highlight(&ansatz.params.to_string())
    );
    let _ = writeln!(out, "  Measurements found: {}", success("\u{2713} No"));
    out.push('\n');

    let mut errors = circuit.warnings.clone();
    let session = (|| {
        let ham = prompt(
            &mut out,
            lines,
            "Enter Hamiltonian (e.g., \"Z0 Z1 + 0.5*X0 X1\"):",
        )?;
        let its = prompt(&mut out, lines, "Number of iterations:")?;
        let shots = prompt(&mut out, lines, "Number of shots:")?;
        let file = prompt(&mut out, lines, "Output JSON file:")?;
        Some((ham, its, shots, file))
    })();
    let Some((ham_text, its_text, shots_text, file)) = session else {
        let _ = writeln!(errors, "{RED}VQE command failed: No line found{RESET}");
        return finish(&out, &errors, 0);
    };
    let iterations = int_input(&mut out, &its_text, "iterations", 1, 10_000);
    let shots = int_input(&mut out, &shots_text, "shots", 1, 100_000);
    let (Some(iterations), Some(shots)) = (iterations, shots) else {
        return finish(&out, &errors, 0);
    };

    let _ = writeln!(out, "{}", info("\n\u{1f680} Starting VQE optimization..."));
    let hamiltonian = match parse_hamiltonian(&ham_text) {
        Ok(h) => h,
        Err(msg) => {
            let _ = writeln!(errors, "{RED}VQE execution error: {msg}{RESET}");
            return finish(&out, &errors, 0);
        }
    };
    let started = std::time::Instant::now();
    let n = ansatz.qubits.max(hamiltonian.qubits);
    if n > 20 {
        let _ = writeln!(
            errors,
            "{RED}VQE execution error: {n} qubits is beyond the supported 20{RESET}"
        );
        return finish(&out, &errors, 0);
    }
    let terms = hamiltonian.compile(n);
    let mut rng = Rng64::new(SEED);
    let reference = ground_energy(&hamiltonian, n);
    let run = minimise(&ansatz, &terms, n, iterations, &mut rng);
    let state = ansatz.prepare(n, &run.theta);
    let (shot_energy, shot_error) = shot_estimate(&terms, &state.a, shots, &mut rng);
    let final_circuit = ansatz.finalize(&run.theta);
    let elapsed_ms = started.elapsed().as_millis();

    let _ = writeln!(out, "{}", success("\n=== VQE Final Results ==="));
    let line = |label: &str, value: &str| format!("{}{}", info(label), highlight(value));
    let _ = writeln!(
        out,
        "{}",
        line("Optimized Energy: ", &fmt_signed(run.energy, 8))
    );
    if let Some(r) = reference {
        let err = (run.energy - r).abs();
        let _ = writeln!(out, "{}", line("Analytical Energy: ", &fmt_signed(r, 8)));
        let _ = writeln!(out, "{}", line("Absolute Error: ", &fmt_e(err, 2)));
        let rel = if r.abs() > 1e-12 {
            format!("{}%", fmt_f(err / r.abs() * 100.0, 6))
        } else {
            "n/a".to_string()
        };
        let _ = writeln!(out, "{}", line("Relative Error: ", &rel));
    }
    let _ = writeln!(
        out,
        "{}",
        line(
            &format!("Shot Estimate ({shots} shots): "),
            &format!(
                "{} \u{b1} {}",
                fmt_signed(shot_energy, 6),
                fmt_f(shot_error, 6)
            )
        )
    );
    let _ = writeln!(out, "{}", line("Iterations: ", &run.iterations.to_string()));
    let _ = writeln!(
        out,
        "{}",
        line("Execution Time: ", &format!("{elapsed_ms} ms"))
    );
    let report = Report {
        hamiltonian: &hamiltonian.raw,
        source: src,
        qubits: n,
        params: ansatz.params,
        iterations_cap: iterations,
        iterations_used: run.iterations,
        shots,
        energy: run.energy,
        reference,
        shot_energy,
        shot_error,
        theta: &run.theta,
        history: &run.history,
        final_circuit: &final_circuit,
        elapsed_ms,
    };
    match std::fs::write(&file, report.json()) {
        Ok(()) => {
            let _ = writeln!(out, "{}", line("Results saved to: ", &file));
        }
        Err(e) => {
            let _ = writeln!(errors, "{RED}Could not save results to {file}: {e}{RESET}");
        }
    }
    let _ = writeln!(out, "{}", success("========================"));
    finish(&out, &errors, 0)
}

fn finish(out: &str, errors: &str, code: u8) -> ExitCode {
    let _ = std::io::stdout().lock().write_all(out.as_bytes());
    let _ = std::io::stdout().lock().flush();
    let _ = std::io::stderr().lock().write_all(errors.as_bytes());
    ExitCode::from(code)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ground(h: &str, n: usize) -> f64 {
        ground_energy(&parse_hamiltonian(h).unwrap(), n).unwrap()
    }

    #[test]
    fn hamiltonian_syntax() {
        let h = parse_hamiltonian("Z0 Z1 + 0.5*X0 X1").unwrap();
        assert_eq!(h.qubits, 2);
        assert_eq!(h.terms.len(), 2);
        assert_eq!(h.terms[1].0, 0.5);
        let h = parse_hamiltonian("-X0 - 2*Y1*Z0 + 1e-3 Z2").unwrap();
        assert_eq!(h.terms[0].0, -1.0);
        assert_eq!(h.terms[1].0, -2.0);
        assert_eq!(h.terms[2].0, 1e-3);
        assert_eq!(h.qubits, 3);
        assert!(parse_hamiltonian("0.4*Z0 + -0.4*Z1").is_ok());
        assert!(
            parse_hamiltonian("W0")
                .unwrap_err()
                .starts_with("No qubit indices")
        );
        assert!(parse_hamiltonian("Z0*Z0").is_err());
        assert!(parse_hamiltonian("5*I").is_err());
    }

    #[test]
    fn hamiltonian_edge_cases() {
        // `1.e-3` is one number, not `1.e` minus `3`
        let h = parse_hamiltonian("1.e-3*Z0 + 2.E+1 X1").unwrap();
        assert_eq!(h.terms[0].0, 1e-3);
        assert_eq!(h.terms[1].0, 20.0);
        // a coefficient that overflows f64 used to give NaN energies and an exit code of 0
        assert!(
            parse_hamiltonian("1e400*Z0")
                .unwrap_err()
                .starts_with("Coefficient out of range")
        );
        assert!(parse_hamiltonian("1e308*Z0 + 1e308*Z1").is_err());
        // complex coefficients get a message that says why
        for h in ["(0.5+1i)*Z0", "1i*Z0", "2j*X0"] {
            assert!(
                parse_hamiltonian(h).unwrap_err().starts_with("Complex coefficients"),
                "{h}"
            );
        }
        // identity, signs, repeated terms
        let h = parse_hamiltonian("-3*I - -Z0 + Z0").unwrap();
        assert_eq!(h.terms, vec![(-3.0, vec![]), (1.0, vec![('Z', 0)]), (1.0, vec![('Z', 0)])]);
    }

    #[test]
    fn reference_energies() {
        assert!((ground("Z0*Z1+5*I", 2) - 4.0).abs() < 1e-12);
        assert!((ground("Z0 Z1 + 0.5*X0 X1", 2) + 1.5).abs() < 1e-12);
        assert!((ground("X0*X1+Y0*Y1+Z0*Z1", 2) + 3.0).abs() < 1e-12);
        // the 3-qubit case the original reported as -1.4976
        assert!((ground("Z0*Z1+Z1*Z2+0.5*X0*X1*X2", 3) + 2.5).abs() < 1e-12);
        // Lanczos path (8 qubits) against a case with a known answer: sum of Z_i
        let z8 = (0..8)
            .map(|q| format!("Z{q}"))
            .collect::<Vec<_>>()
            .join(" + ");
        assert!((ground(&z8, 8) + 8.0).abs() < 1e-9);
    }

    #[test]
    fn pauli_expectations() {
        // |+> : <X> = 1, <Z> = 0 ; |0> after Ry(pi/2) on qubit 0 of 1 qubit
        let c = {
            VQE_MODE.with(|m| m.set(true));
            let c = parse_circuit("Ry(@) [] [0]\n");
            VQE_MODE.with(|m| m.set(false));
            c.unwrap()
        };
        let a = build_ansatz(&c).unwrap();
        let sv = a.prepare(1, &[std::f64::consts::FRAC_PI_2]);
        let h = parse_hamiltonian("X0 + 2*Z0").unwrap();
        let e = energy(&h.compile(1), &sv.a);
        assert!((e - 1.0).abs() < 1e-12);
        let y = parse_hamiltonian("Y0").unwrap();
        assert!(energy(&y.compile(1), &sv.a).abs() < 1e-12);
    }

    #[test]
    fn optimiser_reaches_ground_state() {
        VQE_MODE.with(|m| m.set(true));
        let c = parse_circuit("Ry(@) [] [0]\nRy(@) [] [1]\nX [0] [1]\nRy(@) [] [0]\n").unwrap();
        VQE_MODE.with(|m| m.set(false));
        let a = build_ansatz(&c).unwrap();
        let h = parse_hamiltonian("Z0*Z1+5*I").unwrap();
        let terms = h.compile(2);
        let run = minimise(&a, &terms, 2, 100, &mut Rng64::new(SEED));
        assert!((run.energy - 4.0).abs() < 1e-8, "{}", run.energy);
        assert_eq!(a.params, 3);
    }

    #[test]
    fn java_exponent_format() {
        assert_eq!(fmt_e(4.98, 2), "4.98e+00");
        assert_eq!(fmt_e(0.0, 2), "0.00e+00");
        assert_eq!(fmt_e(0.00123, 2), "1.23e-03");
        assert_eq!(fmt_e(2.22e-16, 2), "2.22e-16");
    }
}
