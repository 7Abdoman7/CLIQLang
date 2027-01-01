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
/// Memory the optimiser's worker threads may use for state vectors together.
const MEMORY_BUDGET: usize = 4 << 30;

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
    let z = |c: C| Z::new(c.re, c.im);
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

    /// `d matrix(a) / da`.
    fn derivative(self, a: f64) -> M2 {
        let (c, s) = (a.cos(), a.sin());
        let (hc, hs) = ((a / 2.0).cos() / 2.0, (a / 2.0).sin() / 2.0);
        let z = Z::ZERO;
        match self {
            Kind::Ph => [[Z::new(-s, c), z], [z, Z::new(-s, c)]],
            Kind::Rph => [[z, z], [z, Z::new(-s, c)]],
            Kind::Rx => [
                [Z::new(-hs, 0.0), Z::new(0.0, -hc)],
                [Z::new(0.0, -hc), Z::new(-hs, 0.0)],
            ],
            Kind::Ry => [
                [Z::new(-hs, 0.0), Z::new(-hc, 0.0)],
                [Z::new(hc, 0.0), Z::new(-hs, 0.0)],
            ],
            Kind::Rz => [[Z::new(-hs, -hc), z], [z, Z::new(-hs, hc)]],
        }
    }
}

fn dagger(m: &M2) -> M2 {
    [
        [m[0][0].conj(), m[1][0].conj()],
        [m[0][1].conj(), m[1][1].conj()],
    ]
}

/// `<l| D |p>` with the 2x2 `D` acting on bit `tb` where every bit of `cmask` is set, and 0
/// elsewhere (the derivative of a controlled gate vanishes off its control subspace).
fn braket_single(l: &[Z], p: &[Z], d: &M2, tb: usize, cmask: usize) -> Z {
    let mut acc = Z::ZERO;
    for i in 0..p.len() {
        if i & tb == 0 && i & cmask == cmask {
            let (x, y) = (p[i], p[i | tb]);
            let u = d[0][0].mul(x).add(d[0][1].mul(y));
            let v = d[1][0].mul(x).add(d[1][1].mul(y));
            acc = acc.add(l[i].conj().mul(u)).add(l[i | tb].conj().mul(v));
        }
    }
    acc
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

/// The knob of an `@` gate: its parameter, the rotation, the angle expression over `@` (`"@"`
/// itself for the plain gate), and whether the gate named its knob (`@name`, ADR-059).
#[derive(Clone)]
struct Slot {
    k: usize,
    kind: Kind,
    expr: String,
    named: bool,
}

struct Step {
    slot: Option<Slot>,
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
    let mut steps = Vec::new();
    let mut params = 0;
    let mut names: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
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
            let (expr, tie) = split_knob_name(expr);
            let Some(kind) = Kind::of(name) else {
                return Err(format!(
                    "{name}(@) on line {} is not a parametric gate: '@' needs Rx, Ry, Rz, Ph or RPh",
                    op.line
                ));
            };
            // `@name` ties every gate that uses the name to one knob (ADR-059)
            let k = match &tie {
                Some(t) => *names.entry(t.clone()).or_insert_with(|| {
                    params += 1;
                    params - 1
                }),
                None => {
                    params += 1;
                    params - 1
                }
            };
            (
                Some(Slot {
                    k,
                    kind,
                    expr,
                    named: tie.is_some(),
                }),
                None,
            )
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

/// The angle of an `@` gate at `theta` and `d angle / d theta`. The expression is a short
/// formula over `@` (`@`, `2*@+0.5`, `-@/2`, `pi*@`); its slope is a central difference,
/// exact up to rounding for the linear forms.
fn angle_and_slope(expr: &str, theta: f64) -> (f64, f64) {
    if expr == "@" {
        return (theta, 1.0);
    }
    let h = 1e-5 * theta.abs().max(1.0);
    let at = |x: f64| angle_with(expr, x).unwrap_or(0.0);
    (at(theta), (at(theta + h) - at(theta - h)) / (2.0 * h))
}

/// `Ry(2*@g0+1)`'s expression with the knob name taken out: `("2*@+1", Some("g0"))`.
pub(super) fn split_knob_name(expr: &str) -> (String, Option<String>) {
    let Some(at) = expr.find('@') else {
        return (expr.to_string(), None);
    };
    let tail = &expr[at + 1..];
    let len = tail
        .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
        .unwrap_or(tail.len());
    if len == 0 {
        return (expr.to_string(), None);
    }
    (
        format!("{}@{}", &expr[..at], &tail[len..]),
        Some(tail[..len].to_string()),
    )
}

impl Slot {
    /// The angle at `theta` and `d angle / d theta`. A named knob's expression is tested for
    /// being linear (three points) and then differentiated exactly; the plain `@` keeps the
    /// central difference the recorded runs were made with.
    fn angle_and_slope(&self, theta: f64) -> (f64, f64) {
        if !self.named || self.expr == "@" {
            return angle_and_slope(&self.expr, theta);
        }
        let at = |x: f64| angle_with(&self.expr, x).unwrap_or(0.0);
        let (a0, a1, a2) = (at(0.0), at(1.0), at(2.0));
        let angle = at(theta);
        if (a2 - 2.0 * a1 + a0).abs() <= 1e-13 * (1.0 + a1.abs() + a0.abs()) {
            return (angle, a1 - a0);
        }
        let h = 1e-5 * theta.abs().max(1.0);
        (angle, (at(theta + h) - at(theta - h)) / (2.0 * h))
    }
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
                (Some(sl), _) => sl.kind.matrix(sl.angle_and_slope(theta[sl.k]).0),
                (None, Some(m)) => *m,
                _ => continue,
            };
            for &t in &s.targets {
                sv.single(&m, t, cmask);
            }
        }
        sv
    }

    /// The energy and its exact gradient by adjoint differentiation: one forward pass, one
    /// `H|psi>`, then one backward pass that undoes each gate on `|psi>` and on `H|psi>` and
    /// reads `dE/dtheta_k = 2 Re <lambda_k| dU_k |phi_(k-1)>`. About three state passes in all,
    /// against `2 * params` full energy evaluations for central differences.
    fn energy_and_gradient(&self, n: usize, h: &Compiled, theta: &[f64]) -> (f64, Vec<f64>) {
        let mut phi = self.prepare(n, theta);
        let mut lam = Sv {
            n,
            a: h.apply(&phi.a),
        };
        let e = dot(&phi.a, &lam.a).re + h.constant;
        let mut g = vec![0.0; self.params];
        for s in self.steps.iter().rev() {
            let cmask: usize = s.controls.iter().map(|&q| phi.bit(q)).sum();
            if s.swap {
                phi.swap(s.targets[0], s.targets[1], cmask);
                lam.swap(s.targets[0], s.targets[1], cmask);
                continue;
            }
            let (m, d) = match (&s.slot, &s.fixed) {
                (Some(sl), _) => {
                    let (a, slope) = sl.angle_and_slope(theta[sl.k]);
                    (
                        sl.kind.matrix(a),
                        Some((sl.k, sl.kind.derivative(a), slope)),
                    )
                }
                (None, Some(m)) => (*m, None),
                _ => continue,
            };
            let undo = dagger(&m);
            for &t in s.targets.iter().rev() {
                phi.single(&undo, t, cmask);
                if let Some((k, dm, slope)) = &d {
                    let tb = phi.bit(t);
                    g[*k] += 2.0 * slope * braket_single(&lam.a, &phi.a, dm, tb, cmask).re;
                }
                lam.single(&undo, t, cmask);
            }
        }
        (e, g)
    }

    /// Qubits the Hamiltonian acts on (non-identity) that no gate of the circuit touches.
    fn idle_qubits(&self, h: &Hamiltonian) -> Vec<usize> {
        let touched: std::collections::BTreeSet<usize> = self
            .steps
            .iter()
            .flat_map(|s| s.targets.iter().chain(&s.controls).copied())
            .collect();
        let acted: std::collections::BTreeSet<usize> = h
            .terms
            .iter()
            .flat_map(|(_, ops)| ops.iter().map(|&(_, q)| q))
            .collect();
        acted.difference(&touched).copied().collect()
    }

    /// The circuit as text with the optimised angles filled in.
    fn finalize(&self, theta: &[f64]) -> String {
        self.steps
            .iter()
            .map(|s| match &s.slot {
                Some(sl) => {
                    let name = format!("{:?}", sl.kind);
                    let rest = s.text.split_once(' ').map_or("", |p| p.1);
                    let angle = sl.angle_and_slope(theta[sl.k]).0;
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
pub(super) struct Hamiltonian {
    /// Qubits the Hamiltonian itself touches (highest index + 1; 1 for a bare identity).
    pub(super) qubits: usize,
    raw: String,
    pub(super) terms: Vec<(f64, Vec<(char, usize)>)>,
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

pub(super) fn parse_hamiltonian(text: &str) -> Result<Hamiltonian, String> {
    if text.trim().is_empty() {
        return Err("Hamiltonian string cannot be null or empty".into());
    }
    // The original's qubit count comes from `[XYZ]<digits>` anywhere in the text.
    let has_index = text
        .as_bytes()
        .windows(2)
        .any(|w| matches!(w[0], b'X'..=b'Z') && w[1].is_ascii_digit());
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
                || idx.len() > super::max_digits()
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

/// The Hamiltonian ready for repeated use: the identity terms summed, every Z-only term folded
/// into one diagonal (so a Hamiltonian with many `Z` terms costs one pass), the rest as strings.
struct Compiled {
    constant: f64,
    diag: Option<Vec<f64>>,
    off: Vec<Term>,
}

impl Compiled {
    fn new(terms: &[Term], n: usize) -> Compiled {
        let constant = terms
            .iter()
            .filter(|t| t.ops.is_empty())
            .map(|t| t.coeff)
            .sum();
        let mut diag: Option<Vec<f64>> = None;
        for t in terms.iter().filter(|t| !t.ops.is_empty() && t.x == 0) {
            let d = diag.get_or_insert_with(|| vec![0.0; 1 << n]);
            for (j, v) in d.iter_mut().enumerate() {
                if (j & t.z).count_ones().is_multiple_of(2) {
                    *v += t.coeff;
                } else {
                    *v -= t.coeff;
                }
            }
        }
        let off = terms.iter().filter(|t| t.x != 0).cloned().collect();
        Compiled {
            constant,
            diag,
            off,
        }
    }

    fn energy(&self, a: &[Z]) -> f64 {
        let diag = self.diag.as_ref().map_or(0.0, |d| {
            a.iter()
                .zip(d)
                .map(|(v, w)| (v.re * v.re + v.im * v.im) * w)
                .sum()
        });
        let off: f64 = self
            .off
            .iter()
            .map(|t| t.coeff * pauli_expectation(t, a))
            .sum();
        self.constant + diag + off
    }

    /// `(H - constant) |v>`.
    fn apply(&self, v: &[Z]) -> Vec<Z> {
        let mut out = match &self.diag {
            Some(d) => v
                .iter()
                .zip(d)
                .map(|(x, w)| Z::new(x.re * w, x.im * w))
                .collect(),
            None => vec![Z::ZERO; v.len()],
        };
        for t in &self.off {
            let ph = i_pow(t.ny);
            for (j, &x) in v.iter().enumerate() {
                let c = if (j & t.z).count_ones().is_multiple_of(2) {
                    t.coeff
                } else {
                    -t.coeff
                };
                let add = ph.mul(x);
                let k = j ^ t.x;
                out[k] = out[k].add(Z::new(add.re * c, add.im * c));
            }
        }
        out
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

/// Term-by-term energy: the plain definition, kept to check `Compiled` against.
#[cfg(test)]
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

pub(super) struct Rng64(u64);

impl Rng64 {
    pub(super) fn new(seed: u64) -> Rng64 {
        Rng64(seed)
    }
    pub(super) fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    pub(super) fn unit(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1u64 << 53) as f64
    }
}

use super::optim::{self, Run};

/// Which optimiser runs from each start (`--optimizer`, ADR-059) and how the first start is
/// chosen (`--init`). The default is what every recorded run used.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub(super) enum Optimizer {
    #[default]
    Bfgs,
    Lbfgs,
    Cobyla,
    Spsa,
}

impl Optimizer {
    pub(super) fn parse(name: &str) -> Option<Optimizer> {
        Some(match name.to_ascii_lowercase().as_str() {
            "bfgs" => Optimizer::Bfgs,
            "lbfgs" | "l-bfgs" => Optimizer::Lbfgs,
            "cobyla" => Optimizer::Cobyla,
            "spsa" => Optimizer::Spsa,
            _ => return None,
        })
    }
    fn name(self) -> &'static str {
        match self {
            Optimizer::Bfgs => "bfgs",
            Optimizer::Lbfgs => "lbfgs",
            Optimizer::Cobyla => "cobyla",
            Optimizer::Spsa => "spsa",
        }
    }
}

#[derive(Clone, Copy, Default, Debug)]
pub(super) struct Options {
    pub(super) optimizer: Optimizer,
    /// The first start is all zeros (the Hartree-Fock state for a UCCSD circuit).
    pub(super) zero_start: bool,
    /// `--mitigate`: correct the noisy energy (`mitigate.rs`).
    pub(super) mitigate: Option<mitigate::Method>,
}

impl Options {
    fn is_default(&self) -> bool {
        self.optimizer == Optimizer::Bfgs && !self.zero_start
    }
}

#[cfg(test)]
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

/// The energy and its gradient at a point.
type ValueAndGradient<'a> = dyn Fn(&[f64]) -> (f64, Vec<f64>) + 'a;

/// BFGS with an Armijo backtracking line search. `f` is the energy, `fg` the energy and its
/// gradient.
fn bfgs(f: &dyn Fn(&[f64]) -> f64, fg: &ValueAndGradient, start: Vec<f64>, max_iter: usize) -> Run {
    let n = start.len();
    let mut x = start;
    let (mut fx, mut g) = fg(&x);
    let mut evals = 1;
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
        let gn = fg(&xn).1;
        evals += 1;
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

/// Worker threads for the starts: one per core, at most one per start, and no more than fit
/// in `MEMORY_BUDGET` at about five state vectors each. `CLIQ_THREADS` overrides the count.
fn workers(n: usize) -> usize {
    let per_worker = (5 * std::mem::size_of::<Z>()) << n;
    let by_memory = (MEMORY_BUDGET / per_worker).max(1);
    let cores = std::env::var("CLIQ_THREADS")
        .ok()
        .and_then(|v| v.parse::<usize>().ok())
        .filter(|&v| v > 0)
        .unwrap_or_else(|| {
            std::thread::available_parallelism()
                .map_or(1, std::num::NonZero::get)
                .min(by_memory)
        });
    cores.clamp(1, STARTS)
}

/// The best of `STARTS` BFGS runs from seeded random angles. The starts are drawn up front and
/// run on worker threads; the result does not depend on the thread count (ties go to the
/// earliest start).
fn minimise(ansatz: &Ansatz, h: &Compiled, n: usize, max_iter: usize, rng: &mut Rng64) -> Run {
    minimise_on(ansatz, h, n, max_iter, rng, workers(n))
}

fn minimise_on(
    ansatz: &Ansatz,
    h: &Compiled,
    n: usize,
    max_iter: usize,
    rng: &mut Rng64,
    threads: usize,
) -> Run {
    minimise_with(ansatz, h, n, max_iter, rng, threads, Options::default())
}

fn minimise_with(
    ansatz: &Ansatz,
    h: &Compiled,
    n: usize,
    max_iter: usize,
    rng: &mut Rng64,
    threads: usize,
    opts: Options,
) -> Run {
    let f = |theta: &[f64]| h.energy(&ansatz.prepare(n, theta).a);
    let fg = |theta: &[f64]| ansatz.energy_and_gradient(n, h, theta);
    let mut starts: Vec<Vec<f64>> = (0..STARTS)
        .map(|_| {
            (0..ansatz.params)
                .map(|_| rng.unit() * std::f64::consts::TAU)
                .collect()
        })
        .collect();
    if opts.zero_start {
        starts[0] = vec![0.0; ansatz.params];
    }
    // SPSA draws its directions from one seed per start, taken after the starts
    let seeds: Vec<u64> = if opts.optimizer == Optimizer::Spsa {
        (0..STARTS).map(|_| rng.next()).collect()
    } else {
        Vec::new()
    };
    let next = std::sync::atomic::AtomicUsize::new(0);
    let slots: Vec<std::sync::Mutex<Option<Run>>> =
        (0..STARTS).map(|_| std::sync::Mutex::new(None)).collect();
    let work = || {
        loop {
            let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            if i >= STARTS {
                break;
            }
            let start = starts[i].clone();
            let run = match opts.optimizer {
                Optimizer::Bfgs => bfgs(&f, &fg, start, max_iter),
                Optimizer::Lbfgs => optim::lbfgs(&f, &fg, start, max_iter),
                Optimizer::Cobyla => optim::cobyla(
                    &f,
                    start,
                    max_iter,
                    optim::COBYLA_RHOBEG,
                    optim::COBYLA_RHOEND,
                ),
                Optimizer::Spsa => optim::spsa(&f, start, max_iter, seeds[i]),
            };
            *slots[i]
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(run);
        }
    };
    if threads <= 1 {
        // no thread to start: also what the browser build needs, which has none
        work();
    } else {
        std::thread::scope(|scope| {
            for _ in 0..threads {
                scope.spawn(work);
            }
        });
    }
    let mut best: Option<Run> = None;
    let (mut total_iter, mut total_evals) = (0, 0);
    for slot in slots {
        let run = slot
            .into_inner()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .expect("every start ran");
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

// ---- Noise (ADR-077) -----------------------------------------------------------------------------

/// The circuit of a noisy VQE: placed on its chip when it has one, with the angles of its `@`
/// gates to be filled in.
struct Noisy<'a> {
    ansatz: &'a Ansatz,
    circuit: std::cell::RefCell<Circuit>,
    terms: &'a [mitigate::Term],
}

impl<'a> Noisy<'a> {
    fn new(
        parsed: &Circuit,
        ansatz: &'a Ansatz,
        terms: &'a [mitigate::Term],
        n: usize,
        theta: &[f64],
    ) -> Result<Noisy<'a>, String> {
        let mut circuit = parsed.clone();
        circuit.qubits = n;
        // `steps` holds one step for each op that does something, in order
        let mut step = 0;
        for op in &mut circuit.ops {
            if op.info.is_some() {
                continue;
            }
            if ansatz.steps[step].slot.is_some() {
                op.params = vec![step as f64];
            }
            step += 1;
        }
        set_angles(&mut circuit, ansatz, theta);
        // a chip charges each gate by its matrix: the angles of the ideal optimum
        let circuit = route::with_swap_noise(circuit, &route::Ask::default())?;
        Ok(Noisy {
            ansatz,
            circuit: std::cell::RefCell::new(circuit),
            terms,
        })
    }

    /// The circuit at the angles `theta`.
    fn at(&self, theta: &[f64]) -> std::cell::Ref<'_, Circuit> {
        set_angles(&mut self.circuit.borrow_mut(), self.ansatz, theta);
        self.circuit.borrow()
    }

    /// `Tr(rho H)` of the noisy state (readout errors are not part of the state).
    fn energy(&self, theta: &[f64]) -> f64 {
        let circuit = self.at(theta);
        match density::run(&circuit) {
            Ok(rho) => self
                .terms
                .iter()
                .map(|(c, ops)| c * observe::pauli_expectation_rho(ops, &rho.amps, circuit.qubits))
                .sum(),
            // what cannot run was refused before the first call
            Err(_) => f64::INFINITY,
        }
    }
}

fn set_angles(circuit: &mut Circuit, ansatz: &Ansatz, theta: &[f64]) {
    for op in &mut circuit.ops {
        if op.info.is_some() {
            continue;
        }
        let slot = op
            .params
            .first()
            .and_then(|&step| ansatz.steps[step as usize].slot.as_ref());
        if let Some(slot) = slot {
            let m = slot.kind.matrix(slot.angle_and_slope(theta[slot.k]).0);
            op.mat = Some(m.map(|row| row.map(|z| C { re: z.re, im: z.im })));
        }
    }
}

/// What noise did to the optimum.
pub(super) struct Noisily {
    /// The energy of the ideal circuit at the angles found under noise.
    pub(super) ideal: f64,
    /// The lowest energy without noise (what the search started from).
    pub(super) ideal_optimum: f64,
    /// With `--mitigate`.
    pub(super) mitigated: Option<(mitigate::Method, mitigate::Estimate)>,
    /// The Hamiltonian as the noisy machine measures it, when shots were asked for.
    pub(super) measured: Option<mitigate::Measured>,
}

/// Refuses what noisy VQE cannot do, before the optimiser spends any time.
fn check_noisy(circuit: &Circuit, n: usize) -> Result<(), String> {
    if circuit.noise.any() && n > density::MAX_QUBITS {
        return Err(format!(
            "VQE with NOISE takes the energy from the density matrix: at most {} qubits, and this one has {n}",
            density::MAX_QUBITS
        ));
    }
    Ok(())
}

/// Goes on from the ideal optimum on the noisy energy, and puts the noisy angles, energy and
/// history into `run`. With `shots`, the Hamiltonian is also measured as a machine would.
#[allow(clippy::too_many_arguments)]
fn with_noise(
    circuit: &Circuit,
    ansatz: &Ansatz,
    hamiltonian: &Hamiltonian,
    compiled: &Compiled,
    n: usize,
    run: &mut Run,
    max_iter: usize,
    shots: Option<usize>,
    options: Options,
    seed: u64,
    progress: bool,
) -> Result<Noisily, String> {
    let ideal_optimum = run.energy;
    let noisy = Noisy::new(circuit, ansatz, &hamiltonian.terms, n, &run.theta)?;
    // one run checks that the density matrix takes the circuit, and times it
    // a browser has no clock: only a run that reports its progress reads it
    let started = progress.then(std::time::Instant::now);
    density::run(&noisy.at(&run.theta))?;
    let one = started.map_or(0.0, |s| s.elapsed().as_secs_f64());
    let per_step = one * (2 * ansatz.params + 2) as f64;
    if progress && per_step * max_iter.min(20) as f64 > 5.0 {
        let _ = writeln!(
            std::io::stderr().lock(),
            "Note: one noisy energy takes {one:.2} s, so each step of the search takes about {per_step:.0} s (up to {max_iter} steps; fewer iterations end sooner)"
        );
    }
    let f = |theta: &[f64]| noisy.energy(theta);
    let fg = |theta: &[f64]| {
        let h = 1e-5;
        let mut p = theta.to_vec();
        let g = (0..theta.len())
            .map(|i| {
                p[i] = theta[i] + h;
                let up = f(&p);
                p[i] = theta[i] - h;
                let down = f(&p);
                p[i] = theta[i];
                (up - down) / (2.0 * h)
            })
            .collect();
        (f(theta), g)
    };
    let start = run.theta.clone();
    let at_start = f(&start);
    let found = match options.optimizer {
        Optimizer::Bfgs => bfgs(&f, &fg, start.clone(), max_iter),
        Optimizer::Lbfgs => optim::lbfgs(&f, &fg, start.clone(), max_iter),
        Optimizer::Cobyla => optim::cobyla(
            &f,
            start.clone(),
            max_iter,
            optim::COBYLA_RHOBEG,
            optim::COBYLA_RHOEND,
        ),
        Optimizer::Spsa => optim::spsa(&f, start.clone(), max_iter, seed),
    };
    run.iterations += found.iterations;
    run.evals += found.evals;
    if found.energy <= at_start {
        run.theta = found.theta;
        run.energy = found.energy;
        run.history = found.history;
    } else {
        run.energy = at_start;
        run.history = vec![at_start];
    }
    let ideal = compiled.energy(&ansatz.prepare(n, &run.theta).a);
    let estimate = match shots {
        Some(shots) => {
            let method = options.mitigate.unwrap_or_default();
            let circuit = noisy.at(&run.theta);
            let terms = [hamiltonian.terms.clone()];
            mitigate::estimate(&circuit, &terms, method, shots, seed, progress)?.pop()
        }
        None => None,
    };
    Ok(Noisily {
        ideal,
        ideal_optimum,
        measured: estimate.as_ref().map(|e| e.raw),
        mitigated: options.mitigate.zip(estimate),
    })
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
    noisy: Option<&'a Noisily>,
    final_circuit: &'a str,
    elapsed_ms: u128,
    seed: u64,
    options: Options,
}

impl Report<'_> {
    fn json(&self) -> String {
        let abs_err = self.reference.map(|r| (self.energy - r).abs());
        let opt = |v: Option<f64>| v.map_or("null".into(), json_num);
        // new fields only for the new options, so default runs write what they always wrote
        let extra = if self.options.is_default() {
            String::new()
        } else {
            format!(
                "  \"optimizer\": \"{}\",\n  \"initial_point\": \"{}\",\n",
                self.options.optimizer.name(),
                if self.options.zero_start {
                    "zero"
                } else {
                    "random"
                }
            )
        };
        // new fields only for a circuit with noise
        let mut extra = extra;
        if let Some(noisy) = self.noisy {
            let _ = write!(
                extra,
                "  \"ideal_energy\": {},\n  \"noise_gap\": {},\n  \"ideal_optimum\": {},\n",
                json_num(noisy.ideal),
                json_num(self.energy - noisy.ideal),
                json_num(noisy.ideal_optimum),
            );
            if let Some((_, e)) = &noisy.mitigated {
                let _ = write!(
                    extra,
                    "  \"mitigated_energy\": {},\n  \"mitigated_error\": {},\n",
                    json_num(e.mitigated.value),
                    json_num(e.mitigated.error),
                );
            }
        }
        format!(
            "{{\n  \"hamiltonian\": {},\n  \"circuit\": {},\n  \"num_qubits\": {},\n  \"num_parameters\": {},\n  \"max_iterations\": {},\n  \"iterations_used\": {},\n  \"shots\": {},\n  \"seed\": {},\n  \"starts\": {},\n{}  \"optimized_energy\": {},\n  \"analytical_energy\": {},\n  \"absolute_error\": {},\n  \"shot_estimate\": {},\n  \"shot_standard_error\": {},\n  \"optimized_parameters\": {},\n  \"energy_history\": {},\n  \"final_circuit\": {},\n  \"execution_time_ms\": {}\n}}\n",
            json_str(self.hamiltonian),
            json_str(self.source),
            self.qubits,
            self.params,
            self.iterations_cap,
            self.iterations_used,
            self.shots,
            self.seed,
            STARTS,
            extra,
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
fn prompt(out: &mut String, lines: &mut dyn Iterator<Item = String>, text: &str) -> Option<String> {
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
pub(super) fn run(
    src: &str,
    lines: &mut dyn Iterator<Item = String>,
    options: Options,
) -> ExitCode {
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
        return finish(&out, &errors, 1);
    };
    let iterations = int_input(&mut out, &its_text, "iterations", 1, 10_000);
    let shots = int_input(&mut out, &shots_text, "shots", 1, 100_000);
    let (Some(iterations), Some(shots)) = (iterations, shots) else {
        return finish(&out, &errors, 1);
    };

    let _ = writeln!(out, "{}", info("\n\u{1f680} Starting VQE optimization..."));
    // `@file` reads the Hamiltonian from a file: OpenFermion's text or the CLIQ syntax (ADR-059)
    let ham_text = match ham_text.strip_prefix('@') {
        Some(path) => {
            let path = path.trim();
            match std::fs::read_to_string(path)
                .map_err(|e| format!("Could not read {path}: {e}"))
                .and_then(|t| super::chem::hamiltonian_from_text(&t))
            {
                Ok(t) => t,
                Err(msg) => {
                    let _ = writeln!(errors, "{RED}VQE execution error: {msg}{RESET}");
                    return finish(&out, &errors, 1);
                }
            }
        }
        None => ham_text,
    };
    let hamiltonian = match parse_hamiltonian(&ham_text) {
        Ok(h) => h,
        Err(msg) => {
            let _ = writeln!(errors, "{RED}VQE execution error: {msg}{RESET}");
            return finish(&out, &errors, 1);
        }
    };
    let started = std::time::Instant::now();
    let n = ansatz.qubits.max(hamiltonian.qubits);
    if n > MAX_QUBITS {
        let _ = writeln!(
            errors,
            "{RED}VQE execution error: {n} qubits is beyond the supported {MAX_QUBITS}{RESET}"
        );
        return finish(&out, &errors, 1);
    }
    if let Err(msg) = check_noisy(&circuit, n) {
        let _ = writeln!(errors, "{RED}VQE execution error: {msg}{RESET}");
        return finish(&out, &errors, 1);
    }
    if options.mitigate.is_some() && !circuit.noise.any() {
        let _ = writeln!(
            errors,
            "{RED}VQE execution error: mitigation takes noise back out, and this circuit has none: add NOISE lines or --noise FILE{RESET}"
        );
        return finish(&out, &errors, 1);
    }
    let terms = hamiltonian.compile(n);
    let compiled = Compiled::new(&terms, n);
    // `CLIQ_SEED` varies the starts and the shot sample; the default keeps runs repeatable.
    let seed = std::env::var("CLIQ_SEED")
        .ok()
        .and_then(|v| v.parse::<u64>().ok())
        .unwrap_or(SEED);
    let mut rng = Rng64::new(seed);
    let reference = ground_energy(&hamiltonian, n);
    let idle = ansatz.idle_qubits(&hamiltonian);
    if !idle.is_empty() {
        let list = idle
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join(", ");
        let _ = writeln!(
            errors,
            "{}",
            warning(&format!(
                "Warning: the Hamiltonian acts on qubit(s) {list}, which no gate in the circuit touches; they stay in |0> and the optimised energy cannot go below what that allows."
            ))
        );
    }
    let mut run = minimise_with(
        &ansatz,
        &compiled,
        n,
        iterations,
        &mut rng,
        workers(n),
        options,
    );
    let noisy = if circuit.noise.any() {
        let found = with_noise(
            &circuit,
            &ansatz,
            &hamiltonian,
            &compiled,
            n,
            &mut run,
            iterations,
            Some(shots),
            options,
            seed,
            true,
        );
        match found {
            Ok(x) => Some(x),
            Err(msg) => {
                let _ = writeln!(errors, "{RED}VQE execution error: {msg}{RESET}");
                return finish(&out, &errors, 1);
            }
        }
    } else {
        None
    };
    let (shot_energy, shot_error) = match noisy.as_ref().and_then(|x| x.measured) {
        Some(m) => (m.value, m.error),
        None => {
            let state = ansatz.prepare(n, &run.theta);
            shot_estimate(&terms, &state.a, shots, &mut rng)
        }
    };
    if let Some((_, e)) = noisy.as_ref().and_then(|x| x.mitigated.as_ref()) {
        for w in &e.warnings {
            let _ = writeln!(errors, "{}", warning(&format!("Warning: {w}")));
        }
    }
    let final_circuit = ansatz.finalize(&run.theta);
    let elapsed_ms = started.elapsed().as_millis();

    let _ = writeln!(out, "{}", success("\n=== VQE Final Results ==="));
    let line = |label: &str, value: &str| format!("{}{}", info(label), highlight(value));
    if let Some(noisy) = &noisy {
        for (label, value) in [
            ("Noisy Energy: ", run.energy),
            ("Ideal Energy (same angles): ", noisy.ideal),
            ("Noise Gap: ", run.energy - noisy.ideal),
            ("Best Energy without noise: ", noisy.ideal_optimum),
        ] {
            let _ = writeln!(out, "{}", line(label, &fmt_signed(value, 8)));
        }
    } else {
        let _ = writeln!(
            out,
            "{}",
            line("Optimized Energy: ", &fmt_signed(run.energy, 8))
        );
    }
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
    } else {
        let _ = writeln!(
            out,
            "{}",
            line(
                "Analytical Energy: ",
                &format!("not computed above {MAX_REFERENCE_QUBITS} qubits")
            )
        );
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
    if let Some((_, e)) = noisy.as_ref().and_then(|x| x.mitigated.as_ref()) {
        let _ = writeln!(
            out,
            "{}",
            line(
                "Mitigated Energy: ",
                &format!(
                    "{} \u{b1} {}",
                    fmt_signed(e.mitigated.value, 6),
                    fmt_f(e.mitigated.error, 6)
                )
            )
        );
        if !e.clipped.is_empty() {
            let _ = writeln!(
                out,
                "{}",
                line("Clipped to [-1, 1]: ", &e.clipped.join(", "))
            );
        }
    }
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
        noisy: noisy.as_ref(),
        final_circuit: &final_circuit,
        elapsed_ms,
        seed,
        options,
    };
    let saved = match std::fs::write(&file, report.json()) {
        Ok(()) => {
            let _ = writeln!(out, "{}", line("Results saved to: ", &file));
            true
        }
        Err(e) => {
            let _ = writeln!(errors, "{RED}Could not save results to {file}: {e}{RESET}");
            false
        }
    };
    let _ = writeln!(out, "{}", success("========================"));
    finish(&out, &errors, if saved { 0 } else { 1 })
}

/// Prints the session and exits: 0 when the results were computed and saved, 1 when the run
/// stopped on an error (bad input, input ending early, a Hamiltonian error, a failed save), so a
/// script can tell the two apart (ADR-052).
fn finish(out: &str, errors: &str, code: u8) -> ExitCode {
    let _ = std::io::stdout().lock().write_all(out.as_bytes());
    let _ = std::io::stdout().lock().flush();
    let _ = std::io::stderr().lock().write_all(errors.as_bytes());
    ExitCode::from(code)
}

/// For `cliq check`: what VQE reaches with the circuit in `src` on the Hamiltonian `ham`.
/// Returns the optimised energy, the exact ground energy (up to 16 qubits) and the circuit with
/// its knobs filled in. `Err(None)` means the circuit did not parse (the parser recorded why).
pub(super) fn reach(src: &str, ham: &str) -> Result<(f64, Option<f64>, String), Option<String>> {
    VQE_MODE.with(|m| m.set(true));
    let parsed = parse_circuit(src);
    VQE_MODE.with(|m| m.set(false));
    let circuit = parsed.ok_or(None)?;
    let ansatz = build_ansatz(&circuit).map_err(Some)?;
    if ansatz.params == 0 {
        return Err(Some(
            "The circuit has no knobs yet: mark the angles VQE may turn with @, as in Ry(@) [0]"
                .into(),
        ));
    }
    let h = parse_hamiltonian(ham).map_err(Some)?;
    let n = ansatz.qubits.max(h.qubits);
    if n > MAX_REFERENCE_QUBITS {
        return Err(Some(format!("{n} qubits is more than this exercise needs")));
    }
    let terms = h.compile(n);
    let run = minimise(
        &ansatz,
        &Compiled::new(&terms, n),
        n,
        300,
        &mut Rng64::new(SEED),
    );
    Ok((
        run.energy,
        ground_energy(&h, n),
        ansatz.finalize(&run.theta),
    ))
}

/// What `solve` found: the optimised energy, the exact ground energy (up to 16 qubits), the
/// angles, and the circuit with its knobs filled in.
pub(super) struct Solved {
    pub(super) qubits: usize,
    pub(super) params: usize,
    pub(super) energy: f64,
    pub(super) exact: Option<f64>,
    pub(super) theta: Vec<f64>,
    pub(super) iterations: usize,
    pub(super) evals: usize,
    pub(super) history: Vec<f64>,
    pub(super) circuit: String,
    /// With noise: `energy` is then the noisy one.
    pub(super) noisy: Option<Noisily>,
}

/// VQE on a parsed circuit with `@` knobs and a Hamiltonian, as the `--vqe` prompt does
/// (best of several seeded starts), for the Python API. `seed` varies the starts (`None` keeps the
/// default every recorded run used).
pub(super) fn solve(
    circuit: &Circuit,
    ham: &str,
    iterations: usize,
    options: Options,
    seed: Option<u64>,
    shots: Option<usize>,
) -> Result<Solved, String> {
    if !(1..=10_000).contains(&iterations) {
        return Err("iterations must be between 1 and 10000".into());
    }
    let ansatz = build_ansatz(circuit)?;
    if ansatz.params == 0 {
        return Err(
            "The circuit has no knobs: mark the angles VQE may turn with @, as in Ry(@) [0]".into(),
        );
    }
    let hamiltonian = parse_hamiltonian(ham)?;
    let n = ansatz.qubits.max(hamiltonian.qubits);
    if n > MAX_QUBITS {
        return Err(format!("{n} qubits is beyond the supported {MAX_QUBITS}"));
    }
    check_noisy(circuit, n)?;
    let noisy = circuit.noise.any();
    if !noisy && (options.mitigate.is_some() || shots.is_some()) {
        return Err("mitigate and shots are for a circuit with noise: add NOISE lines".into());
    }
    let terms = hamiltonian.compile(n);
    let compiled = Compiled::new(&terms, n);
    let mut rng = Rng64::new(seed.unwrap_or(SEED));
    let mut run = minimise_with(
        &ansatz,
        &compiled,
        n,
        iterations,
        &mut rng,
        workers(n),
        options,
    );
    // mitigation needs shots
    let shots = shots.or_else(|| options.mitigate.map(|_| mitigate::DEFAULT_SHOTS));
    let noisy = noisy
        .then(|| {
            with_noise(
                circuit,
                &ansatz,
                &hamiltonian,
                &compiled,
                n,
                &mut run,
                iterations,
                shots,
                options,
                seed.unwrap_or(SEED),
                false,
            )
        })
        .transpose()?;
    Ok(Solved {
        noisy,
        qubits: n,
        params: ansatz.params,
        energy: run.energy,
        exact: ground_energy(&hamiltonian, n),
        circuit: ansatz.finalize(&run.theta),
        theta: run.theta,
        iterations: run.iterations,
        evals: run.evals,
        history: run.history,
    })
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
                parse_hamiltonian(h)
                    .unwrap_err()
                    .starts_with("Complex coefficients"),
                "{h}"
            );
        }
        // identity, signs, repeated terms
        let h = parse_hamiltonian("-3*I - -Z0 + Z0").unwrap();
        assert_eq!(
            h.terms,
            vec![(-3.0, vec![]), (1.0, vec![('Z', 0)]), (1.0, vec![('Z', 0)])]
        );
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
        let run = minimise(&a, &Compiled::new(&terms, 2), 2, 100, &mut Rng64::new(SEED));
        assert!((run.energy - 4.0).abs() < 1e-8, "{}", run.energy);
        assert_eq!(a.params, 3);
    }

    fn vqe_circuit(src: &str) -> Ansatz {
        VQE_MODE.with(|m| m.set(true));
        let c = parse_circuit(src);
        VQE_MODE.with(|m| m.set(false));
        build_ansatz(&c.unwrap()).unwrap()
    }

    /// Controls, SWAP, a gate on two targets, every parametric kind, scaled and shifted `@`.
    const MIXED: &str = "H [0]\nRy(@) [1]\nRx(2*@+0.5) [0] [1]\nRPh(@) [1]\nPh(@) [0]\nSWAP [] [0,2]\nRz(-@/2) [1] [0]\nRy(@) [0,2]\nRy(pi*@) [2]\nX [2] [1]\nRx(@) [0,1] [2]\n";
    const MIXED_H: &str = "0.7*X0*Y1 - 1.3*Z0*Z2 + 0.4*Y2 + 0.25*X1*X2 + 2*I - 0.6*Z1";

    #[test]
    fn adjoint_gradient_matches_finite_differences_and_parameter_shift() {
        let a = vqe_circuit(MIXED);
        assert_eq!(a.params, 8);
        let h = parse_hamiltonian(MIXED_H).unwrap();
        let terms = h.compile(3);
        let c = Compiled::new(&terms, 3);
        let mut rng = Rng64::new(7);
        for _ in 0..5 {
            let theta: Vec<f64> = (0..a.params).map(|_| rng.unit() * 6.0 - 3.0).collect();
            let (e, g) = a.energy_and_gradient(3, &c, &theta);
            let plain = |t: &[f64]| energy(&terms, &a.prepare(3, t).a);
            assert!((e - plain(&theta)).abs() < 1e-12);
            assert!((c.energy(&a.prepare(3, &theta).a) - e).abs() < 1e-12);
            let fd = gradient(&mut |t: &[f64]| plain(t), &theta);
            for k in 0..a.params {
                assert!(
                    (g[k] - fd[k]).abs() < 1e-7,
                    "param {k}: adjoint {} fd {}",
                    g[k],
                    fd[k]
                );
            }
            // parameter shift is exact only for a plain `@` on one uncontrolled rotation target
            {
                let k = 0usize;
                let mut p = theta.clone();
                p[k] += std::f64::consts::FRAC_PI_2;
                let up = plain(&p);
                p[k] -= std::f64::consts::PI;
                let shift = (up - plain(&p)) / 2.0;
                assert!(
                    (g[k] - shift).abs() < 1e-12,
                    "param {k}: adjoint {} shift {shift}",
                    g[k]
                );
            }
        }
    }

    #[test]
    fn energy_is_variational_and_normalised() {
        let a = vqe_circuit(MIXED);
        let h = parse_hamiltonian(MIXED_H).unwrap();
        let ground = ground_energy(&h, 3).unwrap();
        let c = Compiled::new(&h.compile(3), 3);
        let mut rng = Rng64::new(11);
        for _ in 0..200 {
            let theta: Vec<f64> = (0..a.params).map(|_| rng.unit() * 20.0 - 10.0).collect();
            let sv = a.prepare(3, &theta);
            let norm: f64 = sv.a.iter().map(|z| z.re * z.re + z.im * z.im).sum();
            assert!((norm - 1.0).abs() < 1e-12);
            assert!(c.energy(&sv.a) >= ground - 1e-12);
        }
    }

    #[test]
    fn result_does_not_depend_on_thread_count() {
        let a = vqe_circuit(MIXED);
        let h = parse_hamiltonian(MIXED_H).unwrap();
        let c = Compiled::new(&h.compile(3), 3);
        let one = minimise_on(&a, &c, 3, 50, &mut Rng64::new(SEED), 1);
        let many = minimise_on(&a, &c, 3, 50, &mut Rng64::new(SEED), 8);
        assert_eq!(one.theta, many.theta);
        assert_eq!(one.energy, many.energy);
        assert_eq!(one.iterations, many.iterations);
        assert!(one.energy >= ground_energy(&h, 3).unwrap() - 1e-12);
    }

    #[test]
    fn shot_estimate_is_unbiased_with_the_reported_error() {
        // a state with no zero-variance term: Ry(1.1) on qubit 0, Rx(0.4) on qubit 1
        let a = vqe_circuit("Ry(@) [0]\nRx(@) [1]\n");
        let sv = a.prepare(2, &[1.1, 0.4]);
        let h = parse_hamiltonian("0.8*Z0 - 0.5*X0 + 1.5*Z0*Z1 + 0.3*Y1 + 1*I").unwrap();
        let terms = h.compile(2);
        let exact = energy(&terms, &sv.a);
        let trials = 2000;
        let (mut sum_z, mut sum_z2, mut within) = (0.0, 0.0, 0);
        for seed in 0..trials {
            let (est, err) = shot_estimate(&terms, &sv.a, 200, &mut Rng64::new(seed));
            let z = (est - exact) / err;
            sum_z += z;
            sum_z2 += z * z;
            within += usize::from(z.abs() < 1.96);
        }
        let mean = sum_z / trials as f64;
        let var = sum_z2 / trials as f64 - mean * mean;
        assert!(mean.abs() < 0.1, "bias {mean}");
        assert!((var - 1.0).abs() < 0.12, "z variance {var}");
        let cover = within as f64 / trials as f64;
        assert!((cover - 0.95).abs() < 0.02, "95% coverage {cover}");
    }

    #[test]
    fn idle_qubits_are_found() {
        let a = vqe_circuit("Ry(@) [0]\nX [0] [1]\n");
        let h = parse_hamiltonian("Z0 + Z1 + 0.5*X3 + 2*I").unwrap();
        assert_eq!(a.idle_qubits(&h), vec![3]);
    }

    #[test]
    fn java_exponent_format() {
        assert_eq!(fmt_e(4.98, 2), "4.98e+00");
        assert_eq!(fmt_e(0.0, 2), "0.00e+00");
        assert_eq!(fmt_e(0.00123, 2), "1.23e-03");
        assert_eq!(fmt_e(2.22e-16, 2), "2.22e-16");
    }
}

#[cfg(test)]
#[path = "vqe_extras_tests.rs"]
mod extras_tests;
