//! From a CLIQ circuit to what a quantum computer accepts: lowering to one-qubit gates and
//! CNOTs, placing the qubits on a device and routing around its connectivity, rewriting to its
//! native gates, and writing the OpenQASM text a provider takes.
//!
//! Everything is checked against CLIQ's own simulator in the tests: the lowered, placed and
//! rewritten circuit has the same state (up to a global phase) as the circuit it came from.

use std::f64::consts::PI;

use super::super::route::{Minimize, Routing, route_pairs};

use super::super::qasm::{Kind, classify};
use super::super::{Circuit, Mat2, Op, gates};

// ---- Small complex 2x2 matrices -------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Z {
    pub re: f64,
    pub im: f64,
}

pub const fn z(re: f64, im: f64) -> Z {
    Z { re, im }
}

impl Z {
    pub fn mul(self, o: Z) -> Z {
        z(
            self.re * o.re - self.im * o.im,
            self.re * o.im + self.im * o.re,
        )
    }
    pub fn add(self, o: Z) -> Z {
        z(self.re + o.re, self.im + o.im)
    }
    pub fn conj(self) -> Z {
        z(self.re, -self.im)
    }
    pub fn mag2(self) -> f64 {
        self.re * self.re + self.im * self.im
    }
    pub fn scale(self, k: f64) -> Z {
        z(self.re * k, self.im * k)
    }
}

pub fn cis(x: f64) -> Z {
    z(x.cos(), x.sin())
}

pub type M = [[Z; 2]; 2];

pub fn eye() -> M {
    [[z(1.0, 0.0), z(0.0, 0.0)], [z(0.0, 0.0), z(1.0, 0.0)]]
}

pub fn mm(a: &M, b: &M) -> M {
    let mut r = [[z(0.0, 0.0); 2]; 2];
    for i in 0..2 {
        for j in 0..2 {
            r[i][j] = a[i][0].mul(b[0][j]).add(a[i][1].mul(b[1][j]));
        }
    }
    r
}

pub fn dagger(a: &M) -> M {
    [
        [a[0][0].conj(), a[1][0].conj()],
        [a[0][1].conj(), a[1][1].conj()],
    ]
}

pub fn from_c(m: &Mat2) -> M {
    let f = |c: super::super::C| z(c.re, c.im);
    [[f(m[0][0]), f(m[0][1])], [f(m[1][0]), f(m[1][1])]]
}

pub fn to_c(m: &M) -> Mat2 {
    let f = |c: Z| super::super::C { re: c.re, im: c.im };
    [[f(m[0][0]), f(m[0][1])], [f(m[1][0]), f(m[1][1])]]
}

pub fn rz(t: f64) -> M {
    [[cis(-t / 2.0), z(0.0, 0.0)], [z(0.0, 0.0), cis(t / 2.0)]]
}

pub fn ry(t: f64) -> M {
    let (c, s) = ((t / 2.0).cos(), (t / 2.0).sin());
    [[z(c, 0.0), z(-s, 0.0)], [z(s, 0.0), z(c, 0.0)]]
}

pub fn rx(t: f64) -> M {
    let (c, s) = ((t / 2.0).cos(), (t / 2.0).sin());
    [[z(c, 0.0), z(0.0, -s)], [z(0.0, -s), z(c, 0.0)]]
}

pub fn phase(l: f64) -> M {
    [[z(1.0, 0.0), z(0.0, 0.0)], [z(0.0, 0.0), cis(l)]]
}

pub fn u3(t: f64, p: f64, l: f64) -> M {
    from_c(&gates::u3(t, p, l))
}

pub fn hadamard() -> M {
    let h = std::f64::consts::FRAC_1_SQRT_2;
    [[z(h, 0.0), z(h, 0.0)], [z(h, 0.0), z(-h, 0.0)]]
}

pub fn pauli_x() -> M {
    [[z(0.0, 0.0), z(1.0, 0.0)], [z(1.0, 0.0), z(0.0, 0.0)]]
}

pub fn pauli_z() -> M {
    [[z(1.0, 0.0), z(0.0, 0.0)], [z(0.0, 0.0), z(-1.0, 0.0)]]
}

/// Whether two matrices are equal up to a global phase.
pub fn same_up_to_phase(a: &M, b: &M) -> bool {
    // the phase that takes b to a: from the largest entry of b
    let mut best = (0, 0);
    for i in 0..2 {
        for j in 0..2 {
            if b[i][j].mag2() > b[best.0][best.1].mag2() {
                best = (i, j);
            }
        }
    }
    let (bi, bj) = best;
    if b[bi][bj].mag2() < 1e-12 {
        return false;
    }
    // ph = a / b at that entry
    let d = b[bi][bj].mag2();
    let ph = a[bi][bj].mul(b[bi][bj].conj()).scale(1.0 / d);
    if (ph.mag2() - 1.0).abs() > 1e-6 {
        return false;
    }
    (0..2).all(|i| {
        (0..2).all(|j| {
            let e = ph.mul(b[i][j]);
            (e.re - a[i][j].re).abs() < 1e-7 && (e.im - a[i][j].im).abs() < 1e-7
        })
    })
}

/// A square root of a 2x2 unitary: `v * v == m`.
pub fn sqrt_unitary(m: &M) -> M {
    let tr = m[0][0].add(m[1][1]);
    let det = m[0][0].mul(m[1][1]).add(m[0][1].mul(m[1][0]).scale(-1.0));
    // eigenvalues of a unitary are on the unit circle: e^{i a}, e^{i b}
    let disc = tr.mul(tr).add(det.scale(-4.0));
    let (sr, si) = csqrt(disc.re, disc.im);
    let l1 = z((tr.re + sr) / 2.0, (tr.im + si) / 2.0);
    let l2 = z((tr.re - sr) / 2.0, (tr.im - si) / 2.0);
    if (l1.re - l2.re).abs() < 1e-12 && (l1.im - l2.im).abs() < 1e-12 {
        // a multiple of the identity
        let a = l1.im.atan2(l1.re);
        return [[cis(a / 2.0), z(0.0, 0.0)], [z(0.0, 0.0), cis(a / 2.0)]];
    }
    let vec_for = |l: Z| -> (Z, Z) {
        let (a, b, c, d) = (m[0][0], m[0][1], m[1][0], m[1][1]);
        let sub = |x: Z, y: Z| z(x.re - y.re, x.im - y.im);
        let (v0, v1) = if b.mag2() > 1e-18 {
            (b, sub(l, a))
        } else if c.mag2() > 1e-18 {
            (sub(l, d), c)
        } else if (a.re - l.re).abs() < 1e-12 && (a.im - l.im).abs() < 1e-12 {
            (z(1.0, 0.0), z(0.0, 0.0))
        } else {
            (z(0.0, 0.0), z(1.0, 0.0))
        };
        let n = (v0.mag2() + v1.mag2()).sqrt();
        (v0.scale(1.0 / n), v1.scale(1.0 / n))
    };
    let (u1, u2) = (vec_for(l1), vec_for(l2));
    let s1 = cis(l1.im.atan2(l1.re) / 2.0);
    let s2 = cis(l2.im.atan2(l2.re) / 2.0);
    let term = |v: (Z, Z), s: Z| -> M {
        let col = [v.0, v.1];
        let mut r = [[z(0.0, 0.0); 2]; 2];
        for i in 0..2 {
            for j in 0..2 {
                r[i][j] = col[i].mul(col[j].conj()).mul(s);
            }
        }
        r
    };
    let (a, b) = (term(u1, s1), term(u2, s2));
    [
        [a[0][0].add(b[0][0]), a[0][1].add(b[0][1])],
        [a[1][0].add(b[1][0]), a[1][1].add(b[1][1])],
    ]
}

fn csqrt(re: f64, im: f64) -> (f64, f64) {
    let r = (re * re + im * im).sqrt();
    let a = ((r + re) / 2.0).max(0.0).sqrt();
    let b = ((r - re) / 2.0).max(0.0).sqrt();
    (a, if im < 0.0 { -b } else { b })
}

// ---- The lowered circuit ----------------------------------------------------------------------------

/// A circuit of one-qubit unitaries, CNOTs and measurements. Measurement `(q, bit)` reads qubit
/// `q` into classical bit `bit`.
#[derive(Clone, Debug)]
pub enum HOp {
    G1(usize, M),
    Cx(usize, usize),
    /// A controlled-Z (only after [`cx_to_cz`]).
    Cz(usize, usize),
    Measure(usize, usize),
}

pub struct Lowered {
    pub ops: Vec<HOp>,
    /// Qubits of the circuit.
    pub n: usize,
    /// The measured qubits in the order of the classical bits (bit `j` is qubit `measured[j]`).
    pub measured: Vec<usize>,
    pub warnings: Vec<String>,
    /// No MEASURE in the circuit: every qubit is measured at the end.
    pub implicit: bool,
}

const MAX_CONTROLS: usize = 5;

struct Lower {
    out: Vec<HOp>,
    errors: Vec<String>,
    warnings: Vec<String>,
}

impl Lower {
    fn g1(&mut self, q: usize, m: M) {
        self.out.push(HOp::G1(q, m));
    }

    fn cx(&mut self, c: usize, t: usize) {
        self.out.push(HOp::Cx(c, t));
    }

    /// A controlled `m` with any number of controls (Barenco et al., lemma 7.5: with a square
    /// root of `m` and ancilla-free recursion).
    fn mcu(&mut self, cs: &[usize], t: usize, m: &M) {
        match cs {
            [] => self.g1(t, *m),
            [c] => self.cu(*c, t, m),
            _ => {
                let (last, rest) = cs.split_last().expect("two or more controls");
                if same_up_to_phase(m, &pauli_x()) && cs.len() == 2 && is_exact_x(m) {
                    self.toffoli(cs[0], cs[1], t);
                    return;
                }
                let v = sqrt_unitary(m);
                let vd = dagger(&v);
                self.cu(*last, t, &v);
                self.mcu(rest, *last, &pauli_x());
                self.cu(*last, t, &vd);
                self.mcu(rest, *last, &pauli_x());
                self.mcu(rest, t, &v);
            }
        }
    }

    /// The textbook six-CNOT Toffoli.
    fn toffoli(&mut self, c1: usize, c2: usize, t: usize) {
        let tg = phase(PI / 4.0);
        let tdg = phase(-PI / 4.0);
        self.g1(t, hadamard());
        self.cx(c2, t);
        self.g1(t, tdg);
        self.cx(c1, t);
        self.g1(t, tg);
        self.cx(c2, t);
        self.g1(t, tdg);
        self.cx(c1, t);
        self.g1(c2, tg);
        self.g1(t, tg);
        self.g1(t, hadamard());
        self.cx(c1, c2);
        self.g1(c1, tg);
        self.g1(c2, tdg);
        self.cx(c1, c2);
    }

    /// One control: CNOT, CZ, or the A-B-C construction.
    fn cu(&mut self, c: usize, t: usize, m: &M) {
        if is_exact_x(m) {
            self.cx(c, t);
            return;
        }
        if is_exact_z(m) {
            self.g1(t, hadamard());
            self.cx(c, t);
            self.g1(t, hadamard());
            return;
        }
        let tm = to_c(m);
        let Some((theta, phi, lambda, gamma)) = gates::zyz(&tm) else {
            self.errors
                .push("a controlled gate's matrix is not unitary".to_string());
            return;
        };
        // m = e^{i alpha} Rz(phi) Ry(theta) Rz(lambda)
        let alpha = gamma + (phi + lambda) / 2.0;
        // time order: C, CX, B, CX, A, then the phase on the control
        self.g1(t, rz((lambda - phi) / 2.0));
        self.cx(c, t);
        self.g1(t, mm(&ry(-theta / 2.0), &rz(-(phi + lambda) / 2.0)));
        self.cx(c, t);
        self.g1(t, mm(&rz(phi), &ry(theta / 2.0)));
        if alpha.abs() > 1e-12 {
            self.g1(c, phase(alpha));
        }
    }

    fn swap(&mut self, a: usize, b: usize) {
        self.cx(a, b);
        self.cx(b, a);
        self.cx(a, b);
    }

    fn op(&mut self, op: &Op) {
        let line = op.line;
        if op.info.is_some() {
            return;
        }
        if super::super::is_loop_control_gate(&op.gate) {
            self.errors.push(format!(
                "line {line}: BREAK/CONTINUE cannot run on hardware"
            ));
            return;
        }
        if op.cond.is_some() {
            self.errors.push(format!(
                "line {line}: IF and WHILE blocks (classical feedback) are not supported on hardware yet; measure at the end and branch on the counts instead"
            ));
            return;
        }
        if op.measure {
            for &t in &op.targets {
                self.out.push(HOp::Measure(t, usize::MAX));
            }
            return;
        }
        let kind = match classify(op) {
            Ok(k) => k,
            Err(e) => {
                self.errors.push(e);
                return;
            }
        };
        let cs = op.controls.clone();
        if cs.len() > MAX_CONTROLS {
            self.errors.push(format!(
                "line {line}: {} controls is too many to lower for hardware (the limit is {MAX_CONTROLS})",
                cs.len()
            ));
            return;
        }
        match kind {
            Kind::One { name, params } => match named(name, &params) {
                Some(m) => {
                    for &t in &op.targets {
                        self.mcu(&cs, t, &m);
                    }
                }
                None => self
                    .errors
                    .push(format!("line {line}: the gate '{name}' has no matrix here")),
            },
            Kind::Generic([t, p, l, g]) => {
                let mut m = u3(t, p, l);
                let ph = cis(g);
                for row in &mut m {
                    for e in row.iter_mut() {
                        *e = e.mul(ph);
                    }
                }
                for &tq in &op.targets {
                    self.mcu(&cs, tq, &m);
                }
            }
            Kind::Phase(g) => {
                if let Some((last, rest)) = cs.split_last() {
                    for _ in &op.targets {
                        self.mcu(rest, *last, &phase(g));
                    }
                } else {
                    self.warnings.push(format!(
                        "line {line}: a global phase changes no measurement result and is dropped"
                    ));
                }
            }
            Kind::Swap => {
                if let [a, b] = op.targets[..] {
                    if cs.is_empty() {
                        self.swap(a, b);
                    } else {
                        // controlled swap: CX(b,a), controlled-X from cs and a onto b, CX(b,a)
                        self.cx(b, a);
                        let mut all = cs.clone();
                        all.push(a);
                        self.mcu(&all, b, &pauli_x());
                        self.cx(b, a);
                    }
                } else {
                    self.errors
                        .push(format!("line {line}: SWAP needs two targets"));
                }
            }
            Kind::Two(name, ps) => {
                if !cs.is_empty() {
                    self.errors.push(format!(
                        "line {line}: a controlled {name} has no lowering for hardware yet"
                    ));
                    return;
                }
                let [a, b] = op.targets[..] else {
                    self.errors
                        .push(format!("line {line}: {name} needs two targets"));
                    return;
                };
                self.two(name, &ps, a, b);
            }
        }
    }

    fn two(&mut self, name: &str, ps: &[f64], a: usize, b: usize) {
        let th = ps.first().copied().unwrap_or(0.0);
        match name {
            "rzz" => {
                self.cx(a, b);
                self.g1(b, rz(th));
                self.cx(a, b);
            }
            "rxx" => {
                self.g1(a, hadamard());
                self.g1(b, hadamard());
                self.two("rzz", ps, a, b);
                self.g1(a, hadamard());
                self.g1(b, hadamard());
            }
            "ryy" => {
                self.g1(a, rx(PI / 2.0));
                self.g1(b, rx(PI / 2.0));
                self.two("rzz", ps, a, b);
                self.g1(a, rx(-PI / 2.0));
                self.g1(b, rx(-PI / 2.0));
            }
            "iswap" => {
                let s = phase(PI / 2.0);
                self.g1(a, s);
                self.g1(b, s);
                self.g1(a, hadamard());
                self.cx(a, b);
                self.cx(b, a);
                self.g1(b, hadamard());
            }
            other => self
                .errors
                .push(format!("the two-qubit gate '{other}' has no lowering")),
        }
    }
}

fn is_exact_x(m: &M) -> bool {
    let x = pauli_x();
    (0..2).all(|i| {
        (0..2).all(|j| {
            (m[i][j].re - x[i][j].re).abs() < 1e-9 && (m[i][j].im - x[i][j].im).abs() < 1e-9
        })
    })
}

fn is_exact_z(m: &M) -> bool {
    let x = pauli_z();
    (0..2).all(|i| {
        (0..2).all(|j| {
            (m[i][j].re - x[i][j].re).abs() < 1e-9 && (m[i][j].im - x[i][j].im).abs() < 1e-9
        })
    })
}

/// The matrix of a named one-qubit gate (the names `classify` gives).
pub fn named(name: &str, p: &[f64]) -> Option<M> {
    let fixed = |n: &str| -> Option<M> {
        match gates::fixed(n)? {
            (_, gates::Std::One(m)) => Some(from_c(&m)),
            _ => None,
        }
    };
    Some(match (name, p) {
        ("h", []) => hadamard(),
        ("x", []) => pauli_x(),
        ("y", []) => [[z(0.0, 0.0), z(0.0, -1.0)], [z(0.0, 1.0), z(0.0, 0.0)]],
        ("z", []) => pauli_z(),
        ("s", []) => phase(PI / 2.0),
        ("t", []) => phase(PI / 4.0),
        ("id", []) => eye(),
        ("sdg" | "tdg" | "sx" | "sxdg", []) => fixed(name)?,
        ("rx", [t]) => rx(*t),
        ("ry", [t]) => ry(*t),
        ("rz", [t]) => rz(*t),
        ("p", [l]) => phase(*l),
        ("u2", [f, l]) => u3(PI / 2.0, *f, *l),
        ("u3", [t, f, l]) => u3(*t, *f, *l),
        _ => return None,
    })
}

/// Lowers a parsed circuit. Every problem is collected, not just the first.
pub fn lower(circuit: &Circuit) -> Result<Lowered, Vec<String>> {
    let mut l = Lower {
        out: Vec::new(),
        errors: Vec::new(),
        warnings: Vec::new(),
    };
    for op in &circuit.ops {
        l.op(op);
    }
    if circuit.noise.any() {
        l.warnings.push(
            "NOISE settings are simulator settings: the hardware has its own noise, so they are not sent"
                .to_string(),
        );
    }
    if !l.errors.is_empty() {
        return Err(l.errors);
    }
    let mut ops = l.out;
    let n = circuit.qubits;
    let mut measured: Vec<usize> = Vec::new();
    let mut implicit = false;
    let mut mid = false;
    let mut seen_measure_of: Vec<bool> = vec![false; n.max(1)];
    for op in &ops {
        match op {
            HOp::Measure(q, _) => {
                if *q < seen_measure_of.len() && seen_measure_of[*q] {
                    return Err(vec![format!(
                        "qubit {q} is measured more than once; hardware runs here keep one result per qubit (measure at the end)"
                    )]);
                }
                if *q < seen_measure_of.len() {
                    seen_measure_of[*q] = true;
                }
            }
            HOp::G1(q, _) | HOp::Cx(_, q) | HOp::Cz(_, q) => {
                if *q < seen_measure_of.len() && seen_measure_of[*q] {
                    mid = true;
                }
            }
        }
        if let HOp::Cx(c, _) | HOp::Cz(c, _) = op
            && *c < seen_measure_of.len()
            && seen_measure_of[*c]
        {
            mid = true;
        }
    }
    if mid {
        l.warnings.push(
            "a qubit is used after it is measured (mid-circuit measurement): IBM supports it, IonQ only on some devices, so check the provider before running"
                .to_string(),
        );
    }
    let has_measure = ops.iter().any(|o| matches!(o, HOp::Measure(..)));
    if !has_measure {
        implicit = true;
        for q in 0..n {
            ops.push(HOp::Measure(q, usize::MAX));
        }
    }
    for op in &mut ops {
        if let HOp::Measure(q, bit) = op {
            *bit = measured.len();
            measured.push(*q);
        }
    }
    Ok(Lowered {
        ops,
        n,
        measured,
        warnings: l.warnings,
        implicit,
    })
}

// ---- Peephole: merge one-qubit gates ------------------------------------------------------------------

/// Merges runs of one-qubit gates on a qubit into one matrix and drops identities.
pub fn merge(ops: &[HOp]) -> Vec<HOp> {
    let mut pending: std::collections::BTreeMap<usize, M> = std::collections::BTreeMap::new();
    let mut out: Vec<HOp> = Vec::new();
    let flush =
        |q: usize, pending: &mut std::collections::BTreeMap<usize, M>, out: &mut Vec<HOp>| {
            if let Some(m) = pending.remove(&q)
                && !same_up_to_phase(&m, &eye())
            {
                out.push(HOp::G1(q, m));
            }
        };
    for op in ops {
        match op {
            HOp::G1(q, m) => {
                let cur = pending.get(q).copied().unwrap_or_else(eye);
                pending.insert(*q, mm(m, &cur));
            }
            HOp::Cx(c, t) | HOp::Cz(c, t) => {
                flush(*c, &mut pending, &mut out);
                flush(*t, &mut pending, &mut out);
                out.push(op.clone());
            }
            HOp::Measure(q, _) => {
                flush(*q, &mut pending, &mut out);
                out.push(op.clone());
            }
        }
    }
    let rest: Vec<usize> = pending.keys().copied().collect();
    for q in rest {
        flush(q, &mut pending, &mut out);
    }
    out
}

// ---- One-qubit gates as named gates -------------------------------------------------------------------

/// A named gate: `(name, angles)`.
pub type Named = (&'static str, Vec<f64>);

fn wrap(a: f64) -> f64 {
    let mut x = a % (2.0 * PI);
    if x > PI {
        x -= 2.0 * PI;
    }
    if x <= -PI {
        x += 2.0 * PI;
    }
    x
}

fn near(a: f64, b: f64) -> bool {
    wrap(a - b).abs() < 1e-9
}

/// The one-qubit gate `m` (up to a global phase) as OpenQASM gates in time order, written with
/// the usual names (`h`, `x`, `s`, `t`, `sx`, `rx`, `ry`, `rz`, ...); anything else becomes
/// `rz ry rz`.
pub fn as_named(m: &M) -> Vec<Named> {
    let Some((theta, phi, lambda, _)) = gates::zyz(&to_c(m)) else {
        return Vec::new();
    };
    let theta = theta.abs();
    if theta < 1e-9 {
        let a = wrap(phi + lambda);
        return rotation_z(a);
    }
    if near(theta, PI) {
        if near(phi, 0.0) && near(lambda, PI) {
            return vec![("x", vec![])];
        }
        if near(phi, PI / 2.0) && near(lambda, PI / 2.0) {
            return vec![("y", vec![])];
        }
    }
    if near(theta, PI / 2.0) {
        if near(phi, 0.0) && near(lambda, PI) {
            return vec![("h", vec![])];
        }
        if near(phi, -PI / 2.0) && near(lambda, PI / 2.0) {
            return vec![("sx", vec![])];
        }
    }
    if near(phi, -PI / 2.0) && near(lambda, PI / 2.0) {
        return vec![("rx", vec![theta])];
    }
    if near(phi, 0.0) && near(lambda, 0.0) {
        return vec![("ry", vec![theta])];
    }
    let mut v = Vec::new();
    v.extend(rotation_z(wrap(lambda)));
    v.push(("ry", vec![theta]));
    v.extend(rotation_z(wrap(phi)));
    v
}

fn rotation_z(a: f64) -> Vec<Named> {
    if near(a, 0.0) {
        Vec::new()
    } else if near(a, PI) {
        vec![("z", vec![])]
    } else if near(a, PI / 2.0) {
        vec![("s", vec![])]
    } else if near(a, -PI / 2.0) {
        vec![("sdg", vec![])]
    } else if near(a, PI / 4.0) {
        vec![("t", vec![])]
    } else if near(a, -PI / 4.0) {
        vec![("tdg", vec![])]
    } else {
        vec![("rz", vec![wrap(a)])]
    }
}

/// The one-qubit gate `m` (up to a global phase) in the IBM native gates `rz`, `sx`, `x`, in
/// time order.
pub fn as_isa(m: &M) -> Vec<Named> {
    let Some((theta, phi, lambda, _)) = gates::zyz(&to_c(m)) else {
        return Vec::new();
    };
    let theta = theta.abs();
    let rzs = |a: f64| -> Vec<Named> {
        let a = wrap(a);
        if near(a, 0.0) {
            Vec::new()
        } else {
            vec![("rz", vec![a])]
        }
    };
    let mut v = Vec::new();
    if theta < 1e-9 {
        return rzs(phi + lambda);
    }
    if near(theta, PI) {
        // U(pi, phi, lambda) = Rz(phi + pi) X Rz(lambda), up to a phase
        v.extend(rzs(lambda));
        v.push(("x", vec![]));
        v.extend(rzs(phi + PI));
        return v;
    }
    if near(theta, PI / 2.0) {
        // U(pi/2, phi, lambda) = Rz(phi + pi/2) SX Rz(lambda - pi/2), up to a phase
        v.extend(rzs(lambda - PI / 2.0));
        v.push(("sx", vec![]));
        v.extend(rzs(phi + PI / 2.0));
        return v;
    }
    // U(theta, phi, lambda) = Rz(phi + pi) SX Rz(theta + pi) SX Rz(lambda), up to a phase
    v.extend(rzs(lambda));
    v.push(("sx", vec![]));
    v.extend(rzs(theta + PI));
    v.push(("sx", vec![]));
    v.extend(rzs(phi + PI));
    v
}

// ---- Devices: layout and routing ---------------------------------------------------------------------

/// The undirected coupling graph of a device.
#[derive(Clone, Debug, Default)]
pub struct Graph {
    pub n: usize,
    pub adj: Vec<Vec<usize>>,
}

impl Graph {
    pub fn new(n: usize, edges: &[(usize, usize)]) -> Graph {
        let mut adj = vec![Vec::new(); n];
        for &(a, b) in edges {
            if a < n && b < n && a != b {
                if !adj[a].contains(&b) {
                    adj[a].push(b);
                }
                if !adj[b].contains(&a) {
                    adj[b].push(a);
                }
            }
        }
        for a in &mut adj {
            a.sort_unstable();
        }
        Graph { n, adj }
    }

    pub fn linked(&self, a: usize, b: usize) -> bool {
        self.adj.get(a).is_some_and(|v| v.contains(&b))
    }

    pub(crate) fn path(&self, from: usize, to: usize) -> Option<Vec<usize>> {
        let mut prev = vec![usize::MAX; self.n];
        let mut seen = vec![false; self.n];
        let mut q = std::collections::VecDeque::new();
        seen[from] = true;
        q.push_back(from);
        while let Some(x) = q.pop_front() {
            if x == to {
                let mut p = vec![to];
                let mut c = to;
                while c != from {
                    c = prev[c];
                    p.push(c);
                }
                p.reverse();
                return Some(p);
            }
            for &y in &self.adj[x] {
                if !seen[y] {
                    seen[y] = true;
                    prev[y] = x;
                    q.push_back(y);
                }
            }
        }
        None
    }
}

/// How the circuit was put on the device.
#[derive(Clone, Debug, Default)]
pub struct Placement {
    /// Physical qubit of each logical qubit (`usize::MAX` for one the circuit never uses).
    pub layout: Vec<usize>,
    pub swaps: usize,
    /// "found an exact fit", "explicit layout" or "greedy placement with swaps".
    pub how: &'static str,
}

fn interactions(ops: &[HOp]) -> Vec<(usize, usize)> {
    let mut e: Vec<(usize, usize)> = ops
        .iter()
        .filter_map(|o| match o {
            HOp::Cx(a, b) => Some((*a.min(b), *a.max(b))),
            _ => None,
        })
        .collect();
    e.sort_unstable();
    e.dedup();
    e
}

/// Looks for an assignment of logical to physical qubits with every CNOT on a coupled pair,
/// keeping the `(logical, physical)` pairs of `fixed`.
pub(crate) fn embed(
    used: &[usize],
    edges: &[(usize, usize)],
    g: &Graph,
    fixed: &[(usize, usize)],
    budget: &mut u64,
) -> Option<Vec<usize>> {
    // logical order: breadth first from the busiest qubit, so each one is next to a placed one
    let mut deg = std::collections::BTreeMap::new();
    for &(a, b) in edges {
        *deg.entry(a).or_insert(0usize) += 1;
        *deg.entry(b).or_insert(0usize) += 1;
    }
    let mut order: Vec<usize> = Vec::new();
    let mut rest: Vec<usize> = used.to_vec();
    rest.sort_by_key(|q| std::cmp::Reverse(deg.get(q).copied().unwrap_or(0)));
    while let Some(&start) = rest.first() {
        let mut queue = std::collections::VecDeque::from([start]);
        rest.retain(|&q| q != start);
        while let Some(x) = queue.pop_front() {
            order.push(x);
            let mut nb: Vec<usize> = edges
                .iter()
                .filter_map(|&(a, b)| {
                    if a == x {
                        Some(b)
                    } else if b == x {
                        Some(a)
                    } else {
                        None
                    }
                })
                .filter(|q| rest.contains(q))
                .collect();
            nb.sort_by_key(|q| std::cmp::Reverse(deg.get(q).copied().unwrap_or(0)));
            for q in nb {
                rest.retain(|&r| r != q);
                queue.push_back(q);
            }
        }
    }
    let mut assign: std::collections::BTreeMap<usize, usize> = std::collections::BTreeMap::new();
    let mut taken = vec![false; g.n];
    fn go(
        i: usize,
        order: &[usize],
        edges: &[(usize, usize)],
        g: &Graph,
        assign: &mut std::collections::BTreeMap<usize, usize>,
        taken: &mut Vec<bool>,
        budget: &mut u64,
    ) -> bool {
        if i == order.len() {
            return true;
        }
        if *budget == 0 {
            return false;
        }
        *budget -= 1;
        let l = order[i];
        // a fixed qubit was checked against the other fixed ones before the search
        if assign.contains_key(&l) && taken[assign[&l]] {
            return go(i + 1, order, edges, g, assign, taken, budget);
        }
        let placed: Vec<usize> = edges
            .iter()
            .filter_map(|&(a, b)| {
                if a == l {
                    Some(b)
                } else if b == l {
                    Some(a)
                } else {
                    None
                }
            })
            .filter_map(|o| assign.get(&o).copied())
            .collect();
        let need = edges.iter().filter(|&&(a, b)| a == l || b == l).count();
        let cands: Vec<usize> = if let Some(&first) = placed.first() {
            g.adj[first].clone()
        } else {
            (0..g.n).collect()
        };
        for p in cands {
            if taken[p] || g.adj[p].len() < need {
                continue;
            }
            if !placed.iter().all(|&q| g.linked(p, q)) {
                continue;
            }
            assign.insert(l, p);
            taken[p] = true;
            if go(i + 1, order, edges, g, assign, taken, budget) {
                return true;
            }
            taken[p] = false;
            assign.remove(&l);
        }
        false
    }
    for &(l, p) in fixed {
        assign.insert(l, p);
        taken[p] = true;
    }
    let apart = edges.iter().any(
        |(a, b)| matches!((assign.get(a), assign.get(b)), (Some(&x), Some(&y)) if !g.linked(x, y)),
    );
    if !apart && go(0, &order, edges, g, &mut assign, &mut taken, budget) {
        let n = used.iter().chain(assign.keys()).max().map_or(0, |m| m + 1);
        let mut layout = vec![usize::MAX; n];
        for (l, p) in assign {
            layout[l] = p;
        }
        Some(layout)
    } else {
        None
    }
}

/// Places the circuit on the device and routes it: the ops come back on physical qubits, with
/// SWAPs (three CNOTs each) added where two coupled qubits were needed and were not next to
/// each other.
#[cfg(test)]
pub fn place(
    ops: &[HOp],
    n: usize,
    g: &Graph,
    explicit: Option<&[usize]>,
) -> Result<(Vec<HOp>, Placement), String> {
    place_with(ops, n, g, explicit, Minimize::default(), false)
}

/// [`place`] with what the router keeps small. With `Depth`, the routing whose written program
/// is the shallowest wins (`cz`: the device's two-qubit gate is CZ).
pub fn place_with(
    ops: &[HOp],
    n: usize,
    g: &Graph,
    explicit: Option<&[usize]>,
    minimize: Minimize,
    cz: bool,
) -> Result<(Vec<HOp>, Placement), String> {
    let mut used: Vec<usize> = Vec::new();
    for o in ops {
        let qs: Vec<usize> = match o {
            HOp::G1(q, _) | HOp::Measure(q, _) => vec![*q],
            HOp::Cx(a, b) | HOp::Cz(a, b) => vec![*a, *b],
        };
        for q in qs {
            if !used.contains(&q) {
                used.push(q);
            }
        }
    }
    used.sort_unstable();
    if used.len() > g.n {
        return Err(format!(
            "the circuit uses {} qubits and the device has {}",
            used.len(),
            g.n
        ));
    }
    let edges = interactions(ops);
    let mut how = "found an exact fit";
    let mut layout: Vec<usize> = vec![usize::MAX; n.max(1)];
    if let Some(list) = explicit {
        how = "explicit layout";
        if list.len() < n {
            return Err(format!(
                "--layout lists {} qubits but the circuit has {n}",
                list.len()
            ));
        }
        let mut seen = std::collections::BTreeSet::new();
        for (l, &p) in list.iter().enumerate().take(n) {
            if p >= g.n {
                return Err(format!(
                    "--layout names physical qubit {p}, but the device has {}",
                    g.n
                ));
            }
            if !seen.insert(p) {
                return Err(format!("--layout uses physical qubit {p} twice"));
            }
            layout[l] = p;
        }
    } else if edges.is_empty() {
        let mut next = 0usize;
        for &l in &used {
            layout[l] = next;
            next += 1;
        }
        how = "no two-qubit gates: any qubits will do";
    } else {
        let mut budget = 200_000u64;
        // qubits with no two-qubit gate are placed afterwards, on free qubits
        let linked: Vec<usize> = used
            .iter()
            .copied()
            .filter(|q| edges.iter().any(|&(a, b)| a == *q || b == *q))
            .collect();
        if let Some(found) = embed(&linked, &edges, g, &[], &mut budget) {
            let mut taken = vec![false; g.n];
            for (l, &p) in found.iter().enumerate() {
                if p != usize::MAX {
                    layout[l] = p;
                    taken[p] = true;
                }
            }
            for &l in &used {
                if layout[l] == usize::MAX {
                    let p = (0..g.n).find(|&p| !taken[p]).ok_or("no free qubit left")?;
                    taken[p] = true;
                    layout[l] = p;
                }
            }
        } else {
            how = "greedy placement with swaps";
            greedy(&used, &edges, g, &mut layout)?;
        }
    }
    // route: the qubits in use, numbered from 0
    let local = |q: usize| used.binary_search(&q).unwrap_or_default();
    let pairs: Vec<(usize, usize)> = ops
        .iter()
        .filter_map(|o| match o {
            HOp::Cx(a, b) => Some((local(*a), local(*b))),
            _ => None,
        })
        .collect();
    let base: Vec<usize> = used.iter().map(|&q| layout[q]).collect();
    let fixed = explicit.is_some();
    let Some(mut routings) = route_pairs(g, &pairs, &base, fixed, minimize) else {
        let (pa, pb) = pairs
            .iter()
            .map(|&(a, b)| (base[a], base[b]))
            .find(|&(a, b)| g.path(a, b).is_none())
            .unwrap_or_default();
        return Err(format!(
            "physical qubits {pa} and {pb} are not connected on this device"
        ));
    };
    let apart = edges.iter().any(|&(a, b)| !g.linked(layout[a], layout[b]));
    let written = |routing: Routing| -> Result<(Vec<HOp>, Placement), String> {
        let (start, script) = routing;
        let mut layout = layout.clone();
        let mut how = how;
        if start != base && apart {
            how = "searched placement with swaps";
        }
        for (i, &q) in used.iter().enumerate() {
            layout[q] = start[i];
        }
        let mut l2p = layout.clone();
        let mut p2l: Vec<usize> = vec![usize::MAX; g.n];
        for (l, &p) in l2p.iter().enumerate() {
            if p != usize::MAX {
                p2l[p] = l;
            }
        }
        let mut out = Emitted::new(g.n);
        let mut swaps = 0usize;
        let mut script = script.into_iter();
        for o in ops {
            match o {
                HOp::G1(q, m) => out.push(HOp::G1(l2p[*q], *m)),
                HOp::Measure(q, b) => out.push(HOp::Measure(l2p[*q], *b)),
                HOp::Cz(..) => {
                    return Err("internal error: place expects CNOT circuits".to_string());
                }
                HOp::Cx(a, b) => {
                    for (x, y) in script.next().unwrap_or_default() {
                        out.swap(x, y);
                        swaps += 1;
                        let (lx, ly) = (p2l[x], p2l[y]);
                        p2l[x] = ly;
                        p2l[y] = lx;
                        if lx != usize::MAX {
                            l2p[lx] = y;
                        }
                        if ly != usize::MAX {
                            l2p[ly] = x;
                        }
                    }
                    out.cx(l2p[*a], l2p[*b]);
                }
            }
        }
        // the measurements were placed where each qubit was at the time: that is where it is read
        Ok((out.finish(), Placement { layout, swaps, how }))
    };
    if routings.len() == 1 {
        return written(routings.remove(0));
    }
    let mut best: Option<((usize, usize), (Vec<HOp>, Placement))> = None;
    for routing in routings {
        let (out, placement) = written(routing)?;
        let native = if cz { cx_to_cz(&out) } else { out.clone() };
        let cost = (count(&merge(&native), true).depth, placement.swaps);
        if best.as_ref().is_none_or(|b| cost < b.0) {
            best = Some((cost, (out, placement)));
        }
    }
    best.map(|b| b.1)
        .ok_or_else(|| "internal error: no routing".to_string())
}

/// The routed circuit as it is written: a CNOT that meets a routing SWAP's CNOT on the same
/// two qubits, with nothing between, cancels with it.
struct Emitted {
    ops: Vec<Option<HOp>>,
    /// The last op on each qubit.
    last: Vec<usize>,
    /// The first of the three CNOTs of the SWAP that ends at each op.
    swap: std::collections::HashMap<usize, usize>,
}

impl Emitted {
    fn new(n: usize) -> Emitted {
        Emitted {
            ops: Vec::new(),
            last: vec![usize::MAX; n],
            swap: Default::default(),
        }
    }

    fn push(&mut self, op: HOp) {
        let at = self.ops.len();
        match op {
            HOp::G1(q, _) | HOp::Measure(q, _) => self.last[q] = at,
            HOp::Cx(a, b) | HOp::Cz(a, b) => {
                self.last[a] = at;
                self.last[b] = at;
            }
        }
        self.ops.push(Some(op));
    }

    /// The op just before on both `a` and `b`.
    fn before(&self, a: usize, b: usize) -> Option<usize> {
        let i = self.last[a];
        (i != usize::MAX && self.last[b] == i).then_some(i)
    }

    fn cx_at(&self, i: usize) -> Option<(usize, usize)> {
        match self.ops[i] {
            Some(HOp::Cx(c, t)) => Some((c, t)),
            _ => None,
        }
    }

    fn swap(&mut self, x: usize, y: usize) {
        let on_pair = |p: (usize, usize)| p == (x, y) || p == (y, x);
        let met = self
            .before(x, y)
            .filter(|i| !self.swap.contains_key(i))
            .and_then(|i| self.cx_at(i).filter(|&p| on_pair(p)).map(|p| (i, p)));
        if let Some((i, (c, t))) = met {
            self.ops[i] = None;
            self.push(HOp::Cx(t, c));
            self.push(HOp::Cx(c, t));
            return;
        }
        let first = self.ops.len();
        self.push(HOp::Cx(x, y));
        self.push(HOp::Cx(y, x));
        self.push(HOp::Cx(x, y));
        self.swap.insert(first + 2, first);
    }

    fn cx(&mut self, c: usize, t: usize) {
        let met = self
            .before(c, t)
            .and_then(|i| self.swap.get(&i).map(|&first| (i, first)));
        if let Some((end, first)) = met
            && let Some((x, y)) = self.cx_at(end)
            && ((x, y) == (c, t) || (x, y) == (t, c))
        {
            self.ops[first] = None;
            self.ops[first + 1] = None;
            self.ops[end] = None;
            self.swap.remove(&end);
            self.push(HOp::Cx(c, t));
            self.push(HOp::Cx(t, c));
            return;
        }
        self.push(HOp::Cx(c, t));
    }

    fn finish(self) -> Vec<HOp> {
        self.ops.into_iter().flatten().collect()
    }
}

pub(crate) fn greedy(
    used: &[usize],
    edges: &[(usize, usize)],
    g: &Graph,
    layout: &mut [usize],
) -> Result<(), String> {
    let mut deg = std::collections::BTreeMap::new();
    for &(a, b) in edges {
        *deg.entry(a).or_insert(0usize) += 1;
        *deg.entry(b).or_insert(0usize) += 1;
    }
    let mut logical: Vec<usize> = used.to_vec();
    logical.sort_by_key(|q| std::cmp::Reverse(deg.get(q).copied().unwrap_or(0)));
    // physical qubits in breadth-first order from the best connected one
    let start = (0..g.n)
        .max_by_key(|&p| g.adj[p].len())
        .ok_or("the device has no qubits")?;
    let mut phys: Vec<usize> = Vec::new();
    let mut seen = vec![false; g.n];
    let mut q = std::collections::VecDeque::from([start]);
    seen[start] = true;
    while let Some(x) = q.pop_front() {
        phys.push(x);
        for &y in &g.adj[x] {
            if !seen[y] {
                seen[y] = true;
                q.push_back(y);
            }
        }
    }
    for p in 0..g.n {
        if !seen[p] {
            phys.push(p);
        }
    }
    // the logical qubits in the same breadth-first order over the circuit's own graph
    let mut order: Vec<usize> = Vec::new();
    let mut left = logical.clone();
    while let Some(&s) = left.first() {
        let mut qu = std::collections::VecDeque::from([s]);
        left.retain(|&x| x != s);
        while let Some(x) = qu.pop_front() {
            order.push(x);
            for &(a, b) in edges {
                let o = if a == x {
                    b
                } else if b == x {
                    a
                } else {
                    continue;
                };
                if left.contains(&o) {
                    left.retain(|&r| r != o);
                    qu.push_back(o);
                }
            }
        }
    }
    for (l, p) in order.into_iter().zip(phys) {
        layout[l] = p;
    }
    Ok(())
}

/// A line (0-1-2-...) or an all-to-all graph for devices whose connectivity is not listed.
pub fn all_to_all(n: usize) -> Graph {
    let mut edges = Vec::new();
    for a in 0..n {
        for b in a + 1..n {
            edges.push((a, b));
        }
    }
    Graph::new(n, &edges)
}

// ---- Native two-qubit gate ---------------------------------------------------------------------------

/// Rewrites CNOTs as CZ with Hadamards (for devices whose two-qubit gate is CZ).
pub fn cx_to_cz(ops: &[HOp]) -> Vec<HOp> {
    let mut out = Vec::new();
    for o in ops {
        match o {
            HOp::Cx(c, t) => {
                out.push(HOp::G1(*t, hadamard()));
                out.push(HOp::Cz(*c, *t));
                out.push(HOp::G1(*t, hadamard()));
            }
            other => out.push(other.clone()),
        }
    }
    out
}

// ---- OpenQASM text -----------------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Dialect {
    /// stdgates names, `qubit[n] q;`, `bit[m] c;`, `c[j] = measure q[i];`
    Std,
    /// The spelling Amazon Braket documents: `si`, `ti`, `v`, `cnot`, no include, bare `measure`.
    Braket,
}

pub enum Target {
    /// Logical qubits `q[i]`, with the gates written by name.
    Logical { n: usize },
    /// Physical qubits `$i`, with only the device's native gates (`rz`, `sx`, `x`, `cz`/`cx`).
    Physical,
}

pub(super) fn angle(a: f64) -> String {
    // exact multiples of pi/4 read better as pi fractions
    let k = a / (PI / 4.0);
    if (k - k.round()).abs() < 1e-12 && k.round().abs() <= 16.0 {
        let k = k.round() as i64;
        return match k {
            0 => "0".into(),
            4 => "pi".into(),
            -4 => "-pi".into(),
            8 => "2*pi".into(),
            2 => "pi/2".into(),
            -2 => "-pi/2".into(),
            1 => "pi/4".into(),
            -1 => "-pi/4".into(),
            _ if k % 4 == 0 => format!("{}*pi", k / 4),
            _ if k % 2 == 0 => format!("{}*pi/2", k / 2),
            _ => format!("{k}*pi/4"),
        };
    }
    format!("{a:.15}")
        .trim_end_matches('0')
        .trim_end_matches('.')
        .to_string()
}

/// The program text. `ops` are the (already placed and rewritten) ops; `bits` the number of
/// classical bits.
pub fn write_qasm(ops: &[HOp], target: &Target, dialect: Dialect, bits: usize) -> String {
    let mut s = String::new();
    let std = dialect == Dialect::Std;
    s.push_str(if std {
        "OPENQASM 3.0;\n"
    } else {
        "OPENQASM 3;\n"
    });
    if std && matches!(target, Target::Physical) {
        s.push_str("include \"stdgates.inc\";\n");
    }
    let q = |i: usize| match target {
        Target::Logical { .. } => format!("q[{i}]"),
        Target::Physical => format!("${i}"),
    };
    if let Target::Logical { n } = target {
        s.push_str(&format!("qubit[{n}] q;\n"));
    }
    if std && bits > 0 {
        s.push_str(&format!("bit[{bits}] c;\n"));
    }
    // Gates are written as named gates for a logical target, as rz/sx/x for a physical one.
    for op in ops {
        match op {
            HOp::G1(i, m) => {
                let seq = if matches!(target, Target::Physical) {
                    as_isa(m)
                } else {
                    as_named(m)
                };
                for (name, p) in seq {
                    let name = if std {
                        name.to_string()
                    } else {
                        match name {
                            "sdg" => "si".into(),
                            "tdg" => "ti".into(),
                            "sx" => "v".into(),
                            n => n.to_string(),
                        }
                    };
                    if p.is_empty() {
                        s.push_str(&format!("{name} {};\n", q(*i)));
                    } else {
                        s.push_str(&format!("{name}({}) {};\n", angle(p[0]), q(*i)));
                    }
                }
            }
            HOp::Cx(a, b) => {
                let name = if std { "cx" } else { "cnot" };
                s.push_str(&format!("{name} {}, {};\n", q(*a), q(*b)));
            }
            HOp::Cz(a, b) => s.push_str(&format!("cz {}, {};\n", q(*a), q(*b))),
            HOp::Measure(i, bit) => {
                if std {
                    s.push_str(&format!("c[{bit}] = measure {};\n", q(*i)));
                } else {
                    s.push_str(&format!("measure {};\n", q(*i)));
                }
            }
        }
    }
    s
}

/// The counts of each kind of op, for reports.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Counts {
    pub one: usize,
    pub two: usize,
    pub measure: usize,
    pub depth: usize,
}

/// Gate counts and circuit depth of lowered ops, counting one named gate per `G1`.
pub fn count(ops: &[HOp], isa: bool) -> Counts {
    let mut c = Counts::default();
    let mut level: std::collections::BTreeMap<usize, usize> = std::collections::BTreeMap::new();
    for op in ops {
        match op {
            HOp::G1(q, m) => {
                let k = if isa {
                    as_isa(m).len()
                } else {
                    as_named(m).len()
                };
                c.one += k;
                *level.entry(*q).or_insert(0) += k;
            }
            HOp::Cx(a, b) | HOp::Cz(a, b) => {
                c.two += 1;
                let d = level
                    .get(a)
                    .copied()
                    .unwrap_or(0)
                    .max(level.get(b).copied().unwrap_or(0))
                    + 1;
                level.insert(*a, d);
                level.insert(*b, d);
            }
            // readout comes last on every qubit and is not counted in the depth
            HOp::Measure(..) => c.measure += 1,
        }
    }
    c.depth = level.values().copied().max().unwrap_or(0);
    c
}
