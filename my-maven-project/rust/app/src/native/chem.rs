//! Ansatz generators and Hamiltonian import for VQE (ADR-059): `cliq ansatz uccsd`,
//! `cliq ansatz qaoa`, `cliq hamiltonian --openfermion FILE` and `--maxcut EDGES`.
//!
//! The generators print ordinary CLIQ circuits whose gates share knobs by name (`@t0`), so the
//! result runs with `cliq file.cliq --vqe` like any hand-written ansatz.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::io::Write as _;
use std::process::ExitCode;

// ---- Pauli sums with complex coefficients (for the Jordan-Wigner transform) ---------------------

type PStr = Vec<u8>; // 0 = I, 1 = X, 2 = Y, 3 = Z
type Cx = (f64, f64);

fn cmul(a: Cx, b: Cx) -> Cx {
    (a.0 * b.0 - a.1 * b.1, a.0 * b.1 + a.1 * b.0)
}

/// `a * b` for single-qubit Paulis: the product and its phase as a power of `i`.
fn pauli_product(a: u8, b: u8) -> (u8, u32) {
    match (a, b) {
        (0, p) | (p, 0) => (p, 0),
        (p, q) if p == q => (0, 0),
        (1, 2) => (3, 1),
        (2, 1) => (3, 3),
        (2, 3) => (1, 1),
        (3, 2) => (1, 3),
        (3, 1) => (2, 1),
        (1, 3) => (2, 3),
        _ => unreachable!(),
    }
}

#[derive(Clone, Default)]
struct PauliSum(BTreeMap<PStr, Cx>);

impl PauliSum {
    fn one(n: usize) -> PauliSum {
        PauliSum(BTreeMap::from([(vec![0; n], (1.0, 0.0))]))
    }
    fn add(&mut self, s: PStr, c: Cx) {
        let e = self.0.entry(s).or_insert((0.0, 0.0));
        e.0 += c.0;
        e.1 += c.1;
    }
    fn mul(&self, o: &PauliSum) -> PauliSum {
        let mut out = PauliSum::default();
        for (a, ca) in &self.0 {
            for (b, cb) in &o.0 {
                let mut phase = 0u32;
                let s: PStr = a
                    .iter()
                    .zip(b)
                    .map(|(&x, &y)| {
                        let (p, k) = pauli_product(x, y);
                        phase += k;
                        p
                    })
                    .collect();
                let i_pow = match phase % 4 {
                    0 => (1.0, 0.0),
                    1 => (0.0, 1.0),
                    2 => (-1.0, 0.0),
                    _ => (0.0, -1.0),
                };
                out.add(s, cmul(cmul(*ca, *cb), i_pow));
            }
        }
        out
    }
    /// The Hermitian conjugate: every Pauli string is Hermitian, so only the coefficients change.
    fn dagger(&self) -> PauliSum {
        PauliSum(
            self.0
                .iter()
                .map(|(s, c)| (s.clone(), (c.0, -c.1)))
                .collect(),
        )
    }
    fn sub(&self, o: &PauliSum) -> PauliSum {
        let mut out = self.clone();
        for (s, c) in &o.0 {
            out.add(s.clone(), (-c.0, -c.1));
        }
        out
    }
}

/// Jordan-Wigner `a_p` (or `a_p^dagger`) on `n` qubits: `Z_0..Z_(p-1) (X_p -+ i Y_p) / 2`.
fn ladder(p: usize, n: usize, creation: bool) -> PauliSum {
    let mut base = vec![0u8; n];
    for q in base.iter_mut().take(p) {
        *q = 3;
    }
    let mut out = PauliSum::default();
    let mut x = base.clone();
    x[p] = 1;
    out.add(x, (0.5, 0.0));
    let mut y = base;
    y[p] = 2;
    out.add(y, (0.0, if creation { -0.5 } else { 0.5 }));
    out
}

// ---- UCCSD ---------------------------------------------------------------------------------------

/// A spin-conserving excitation of the reference: the spin orbitals it empties and fills.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Excitation {
    pub(super) from: Vec<usize>,
    pub(super) to: Vec<usize>,
}

/// Singles then doubles over `electrons` occupied spin orbitals (0..electrons) of `qubits`
/// spin orbitals, interleaved spin (`p % 2` is the spin, as OpenFermion numbers them), keeping
/// only excitations that conserve `S_z`. Occupied pairs and virtual pairs are in ascending
/// order, the outer loop over the occupied ones.
pub(super) fn excitations(electrons: usize, qubits: usize) -> Vec<Excitation> {
    let occ: Vec<usize> = (0..electrons).collect();
    let virt: Vec<usize> = (electrons..qubits).collect();
    let mut out = Vec::new();
    for &i in &occ {
        for &a in &virt {
            if i % 2 == a % 2 {
                out.push(Excitation {
                    from: vec![i],
                    to: vec![a],
                });
            }
        }
    }
    for (x, &i) in occ.iter().enumerate() {
        for &j in &occ[x + 1..] {
            for (y, &a) in virt.iter().enumerate() {
                for &b in &virt[y + 1..] {
                    if i % 2 + j % 2 == a % 2 + b % 2 {
                        out.push(Excitation {
                            from: vec![i, j],
                            to: vec![a, b],
                        });
                    }
                }
            }
        }
    }
    out
}

/// `T - T^dagger` for one excitation, as `sum_k i r_k P_k`: the strings and their real `r_k`.
/// `T = a^+_a a_i` (single) or `a^+_a a^+_b a_j a_i` (double).
pub(super) fn generator(e: &Excitation, n: usize) -> Vec<(Vec<u8>, f64)> {
    // a^+_a a^+_b a_j a_i: the creation operators in `to` order, then the annihilation
    // operators last-first, so a_i acts first
    let mut t2 = PauliSum::one(n);
    for &a in &e.to {
        t2 = t2.mul(&ladder(a, n, true));
    }
    for &i in e.from.iter().rev() {
        t2 = t2.mul(&ladder(i, n, false));
    }
    let g = t2.sub(&t2.dagger());
    g.0.into_iter()
        .filter_map(|(s, c)| {
            // the real part cancels; what is left is i * (2 Im c)
            (c.1.abs() > 1e-12).then_some((s, c.1))
        })
        .collect()
}

fn num(x: f64) -> String {
    format!("{x}")
}

fn support(s: &[u8]) -> Vec<usize> {
    s.iter()
        .enumerate()
        .filter(|(_, p)| **p != 0)
        .map(|(q, _)| q)
        .collect()
}

/// Gates for `exp(-i phi/2 P)` with `phi = coeff * knob`: basis changes, a CNOT ladder onto the
/// last qubit, `Rz`, and everything undone.
fn pauli_rotation(out: &mut String, s: &[u8], coeff: f64, knob: &str) {
    let q = support(s);
    let Some(&last) = q.last() else { return };
    for &k in &q {
        match s[k] {
            1 => {
                let _ = writeln!(out, "H [{k}]");
            }
            2 => {
                let _ = writeln!(out, "Rx({}) [{k}]", num(std::f64::consts::FRAC_PI_2));
            }
            _ => {}
        }
    }
    for w in q.windows(2) {
        let _ = writeln!(out, "X [{}] [{}]", w[0], w[1]);
    }
    let _ = writeln!(out, "Rz({}*@{knob}) [{last}]", num(coeff));
    for w in q.windows(2).rev() {
        let _ = writeln!(out, "X [{}] [{}]", w[0], w[1]);
    }
    for &k in &q {
        match s[k] {
            1 => {
                let _ = writeln!(out, "H [{k}]");
            }
            2 => {
                let _ = writeln!(out, "Rx({}) [{k}]", num(-std::f64::consts::FRAC_PI_2));
            }
            _ => {}
        }
    }
}

/// The UCCSD circuit: Hartree-Fock state, then `exp(t_k (T_k - T_k^+))` for each excitation in
/// `excitations` order, one knob `t<k>` each (first-order Trotter product, as Qiskit and
/// PennyLane do). Returns the CLIQ source and the number of knobs.
pub(super) fn uccsd_circuit(electrons: usize, qubits: usize) -> Result<(String, usize), String> {
    if qubits == 0 || qubits > 24 {
        return Err("--qubits must be between 1 and 24 (spin orbitals)".into());
    }
    if electrons == 0 || electrons >= qubits {
        return Err("--electrons must be at least 1 and less than --qubits".into());
    }
    let ex = excitations(electrons, qubits);
    if ex.is_empty() {
        return Err(
            "no spin-conserving excitation exists for this many electrons and spin orbitals".into(),
        );
    }
    let mut out = String::new();
    let _ = writeln!(
        out,
        "# UCCSD ansatz: {qubits} spin orbitals, {electrons} electrons, {} knobs (Jordan-Wigner, spin orbital 2p = up, 2p+1 = down)\n# run it with: cliq <this file> --vqe --init zero   (zero is the Hartree-Fock state)",
        ex.len()
    );
    for q in 0..electrons {
        let _ = writeln!(out, "X [{q}]");
    }
    for (k, e) in ex.iter().enumerate() {
        let _ = writeln!(out, "# excitation {k}: {:?} -> {:?}", e.from, e.to);
        for (s, r) in generator(e, qubits) {
            // exp(theta i r P) = exp(-i phi/2 P) with phi = -2 r theta
            pauli_rotation(&mut out, &s, -2.0 * r, &format!("t{k}"));
        }
    }
    Ok((out, ex.len()))
}

// ---- QAOA ----------------------------------------------------------------------------------------

/// `(weight, qubits)` of a diagonal Hamiltonian's terms.
pub(super) type ZTerms = Vec<(f64, Vec<usize>)>;

/// `"0-1,1-2:2.5"`: the weighted edges of a graph.
pub(super) fn parse_edges(text: &str) -> Result<Vec<(usize, usize, f64)>, String> {
    let mut edges = Vec::new();
    for item in text.split(',').map(str::trim).filter(|s| !s.is_empty()) {
        let (pair, w) = match item.split_once(':') {
            Some((p, w)) => (
                p,
                w.trim()
                    .parse::<f64>()
                    .ok()
                    .filter(|w| w.is_finite())
                    .ok_or(format!("Invalid edge weight in '{item}'"))?,
            ),
            None => (item, 1.0),
        };
        let (a, b) = pair
            .split_once('-')
            .ok_or(format!("Invalid edge '{item}': write it as 0-1 or 0-1:2.5"))?;
        let a: usize = a
            .trim()
            .parse()
            .map_err(|_| format!("Invalid edge '{item}'"))?;
        let b: usize = b
            .trim()
            .parse()
            .map_err(|_| format!("Invalid edge '{item}'"))?;
        if a == b {
            return Err(format!("Edge '{item}' joins a node to itself"));
        }
        if a > 999 || b > 999 {
            return Err(format!("Edge '{item}': node numbers go up to 999"));
        }
        edges.push((a, b, w));
    }
    if edges.is_empty() {
        return Err("no edges: give them as 0-1,1-2,0-2".into());
    }
    Ok(edges)
}

/// The MaxCut energy to minimise, `sum w/2 Z_i Z_j - sum w/2` (minus the cut value): the `ZZ`
/// terms and the constant.
pub(super) fn maxcut_terms(edges: &[(usize, usize, f64)]) -> (ZTerms, f64) {
    let terms = edges
        .iter()
        .map(|&(a, b, w)| (w / 2.0, vec![a.min(b), a.max(b)]))
        .collect();
    (terms, -edges.iter().map(|e| e.2 / 2.0).sum::<f64>())
}

pub(super) fn z_hamiltonian(terms: &ZTerms, constant: f64) -> String {
    let mut s = String::new();
    let mut push = |c: f64, body: String| {
        if s.is_empty() {
            let _ = write!(s, "{}*{body}", num(c));
        } else if c < 0.0 {
            let _ = write!(s, " - {}*{body}", num(-c));
        } else {
            let _ = write!(s, " + {}*{body}", num(c));
        }
    };
    for (w, qs) in terms {
        push(
            *w,
            qs.iter()
                .map(|q| format!("Z{q}"))
                .collect::<Vec<_>>()
                .join(" "),
        );
    }
    if constant != 0.0 {
        push(constant, "I".into());
    }
    s
}

/// The QAOA circuit for a diagonal Hamiltonian: `H` on every qubit, then per layer `l` the
/// cost unitary `exp(-i g_l H)` (knob `g<l>`) and the mixer `exp(-i b_l sum X)` (knob `b<l>`).
pub(super) fn qaoa_circuit(terms: &ZTerms, n: usize, layers: usize) -> String {
    let mut out = String::new();
    let _ = writeln!(
        out,
        "# QAOA ansatz: {n} qubits, {layers} layer(s), {} knobs: g<l> in the cost unitary, b<l> in the mixer",
        2 * layers
    );
    let all: Vec<String> = (0..n).map(|q| q.to_string()).collect();
    let _ = writeln!(out, "H [{}]", all.join(","));
    for l in 0..layers {
        for (w, qs) in terms {
            if qs.is_empty() {
                continue;
            }
            for pair in qs.windows(2) {
                let _ = writeln!(out, "X [{}] [{}]", pair[0], pair[1]);
            }
            let _ = writeln!(out, "Rz({}*@g{l}) [{}]", num(2.0 * w), qs[qs.len() - 1]);
            for pair in qs.windows(2).rev() {
                let _ = writeln!(out, "X [{}] [{}]", pair[0], pair[1]);
            }
        }
        let _ = writeln!(out, "Rx(2*@b{l}) [{}]", all.join(","));
    }
    out
}

// ---- OpenFermion import --------------------------------------------------------------------------

/// A coefficient as OpenFermion prints it: `0.5`, `-1e-3`, `(0.17+0j)`, `(-0.04-1e-18j)`.
fn parse_coefficient(text: &str) -> Result<f64, String> {
    let t = text
        .trim()
        .trim_start_matches('(')
        .trim_end_matches(')')
        .trim();
    if let Some(body) = t.strip_suffix('j') {
        // real +- imaginary j: the sign that splits them is the last one not after an exponent
        let bytes = body.as_bytes();
        let split = (1..bytes.len()).rev().find(|&i| {
            (bytes[i] == b'+' || bytes[i] == b'-') && !matches!(bytes[i - 1], b'e' | b'E')
        });
        let (re, im) = match split {
            Some(i) => (&body[..i], &body[i..]),
            None => ("0", body),
        };
        let re: f64 = re
            .parse()
            .map_err(|_| format!("Invalid coefficient '{text}'"))?;
        let im: f64 = im
            .parse()
            .map_err(|_| format!("Invalid coefficient '{text}'"))?;
        if im.abs() > 1e-9 * re.abs().max(1.0) {
            return Err(format!(
                "Coefficient '{text}' has an imaginary part: a Hamiltonian needs real coefficients"
            ));
        }
        return Ok(re);
    }
    t.parse::<f64>()
        .ok()
        .filter(|v| v.is_finite())
        .ok_or(format!("Invalid coefficient '{text}'"))
}

/// OpenFermion's `str(QubitOperator)` (`(0.17+0j) [Z0] +` lines, `[]` for the identity) as a
/// CLIQ Hamiltonian string.
pub(super) fn openfermion_to_hamiltonian(text: &str) -> Result<String, String> {
    let mut terms: Vec<(f64, String)> = Vec::new();
    let mut rest = text.trim();
    while !rest.is_empty() {
        let open = rest.find('[').ok_or("Expected '[' after a coefficient")?;
        let close = rest[open..]
            .find(']')
            .map(|c| c + open)
            .ok_or("Missing ']' in a term")?;
        let coeff_text = rest[..open].trim().trim_end_matches('+').trim();
        let coeff = parse_coefficient(coeff_text)?;
        let mut ops = Vec::new();
        for factor in rest[open + 1..close].split_whitespace() {
            let mut ch = factor.chars();
            let p = ch.next().unwrap_or(' ');
            let idx = ch.as_str();
            if !matches!(p, 'X' | 'Y' | 'Z')
                || idx.is_empty()
                || !idx.bytes().all(|b| b.is_ascii_digit())
            {
                return Err(format!("Invalid Pauli factor '{factor}'"));
            }
            ops.push(factor.to_string());
        }
        terms.push((
            coeff,
            if ops.is_empty() {
                "I".into()
            } else {
                ops.join(" ")
            },
        ));
        rest = rest[close + 1..]
            .trim_start()
            .trim_start_matches('+')
            .trim_start();
    }
    if terms.is_empty() {
        return Err("No terms found".into());
    }
    let mut out = String::new();
    for (c, body) in &terms {
        if out.is_empty() {
            let _ = write!(out, "{}*{body}", num(*c));
        } else if *c < 0.0 || (*c == 0.0 && c.is_sign_negative()) {
            let _ = write!(out, " - {}*{body}", num(-c));
        } else {
            let _ = write!(out, " + {}*{body}", num(*c));
        }
    }
    // a Hamiltonian with no X/Y/Z index (identity only) has no qubit to run on
    if !terms.iter().any(|(_, b)| b != "I") {
        out.push_str(" + 0*Z0");
    }
    Ok(out)
}

/// What a Hamiltonian file holds: OpenFermion's text, or a Hamiltonian written the CLIQ way.
pub(super) fn hamiltonian_from_text(text: &str) -> Result<String, String> {
    if text.contains('[') {
        openfermion_to_hamiltonian(text)
    } else {
        let one: String = text.split_whitespace().collect::<Vec<_>>().join(" ");
        if one.is_empty() {
            Err("The Hamiltonian file is empty".into())
        } else {
            Ok(one)
        }
    }
}

// ---- Command line --------------------------------------------------------------------------------

fn fail(msg: &str) -> ExitCode {
    let _ = writeln!(std::io::stderr().lock(), "Error: {msg}");
    ExitCode::from(1)
}

/// `--flag value` pairs after the subcommand; `Err` names what is wrong.
fn options(args: &[String], known: &[&str]) -> Result<BTreeMap<String, String>, String> {
    let mut map = BTreeMap::new();
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let (flag, inline) = match a.split_once('=') {
            Some((f, v)) => (f.to_string(), Some(v.to_string())),
            None => (a.clone(), None),
        };
        if !known.contains(&flag.as_str()) {
            return Err(format!("unknown option '{a}'"));
        }
        let value = inline
            .or_else(|| it.next().cloned())
            .ok_or(format!("{flag} needs a value"))?;
        map.insert(flag, value);
    }
    Ok(map)
}

fn number(opts: &BTreeMap<String, String>, key: &str) -> Result<Option<usize>, String> {
    opts.get(key)
        .map(|v| {
            v.parse::<usize>()
                .map_err(|_| format!("{key} needs a whole number, not '{v}'"))
        })
        .transpose()
}

const ANSATZ_USAGE: &str = "\
Usage: cliq ansatz uccsd --electrons E --qubits N
       cliq ansatz qaoa (--maxcut EDGES | --ising HAMILTONIAN) [--layers P] [--qubits N]

  uccsd   print the UCCSD circuit (Jordan-Wigner) for E electrons in N spin orbitals
  qaoa    print the QAOA circuit with P layers (default 1) for MaxCut on a graph
          (EDGES like 0-1,1-2:2.5) or for a Hamiltonian made of Z terms
          (like 'Z0 Z1 + 0.5*Z2'); with --ising, --qubits sets the register size
The circuit goes to standard output; run it with cliq FILE --vqe.";

const HAMILTONIAN_USAGE: &str = "\
Usage: cliq hamiltonian --openfermion FILE
       cliq hamiltonian --maxcut EDGES

  --openfermion FILE   convert an OpenFermion QubitOperator (the text of str(op))
  --maxcut EDGES       the MaxCut energy of a graph (EDGES like 0-1,1-2:2.5); its
                       lowest value is minus the largest cut
The Hamiltonian goes to standard output, ready for the VQE prompt. At that prompt,
@FILE reads a Hamiltonian (OpenFermion text or CLIQ syntax) from a file.";

pub(super) fn run_ansatz(args: &[String]) -> ExitCode {
    let Some(kind) = args.first() else {
        println!("{ANSATZ_USAGE}");
        return ExitCode::from(1);
    };
    let known: &[&str] = match kind.as_str() {
        "uccsd" => &["--electrons", "--qubits"],
        "qaoa" => &["--maxcut", "--ising", "--layers", "--qubits"],
        "--help" | "-h" => {
            println!("{ANSATZ_USAGE}");
            return ExitCode::SUCCESS;
        }
        other => {
            return fail(&format!(
                "unknown ansatz '{other}': use uccsd or qaoa\n{ANSATZ_USAGE}"
            ));
        }
    };
    let opts = match options(&args[1..], known) {
        Ok(o) => o,
        Err(e) => return fail(&format!("{e}\n{ANSATZ_USAGE}")),
    };
    let result = (|| -> Result<String, String> {
        if kind == "uccsd" {
            let e = number(&opts, "--electrons")?.ok_or("--electrons is required")?;
            let q = number(&opts, "--qubits")?.ok_or("--qubits is required")?;
            return uccsd_circuit(e, q).map(|(c, _)| c);
        }
        let layers = number(&opts, "--layers")?.unwrap_or(1);
        if layers == 0 || layers > 100 {
            return Err("--layers must be between 1 and 100".into());
        }
        let (terms, n) = match (opts.get("--maxcut"), opts.get("--ising")) {
            (Some(e), None) => {
                let edges = parse_edges(e)?;
                let n = edges.iter().map(|e| e.0.max(e.1)).max().unwrap_or(0) + 1;
                (maxcut_terms(&edges).0, n)
            }
            (None, Some(h)) => {
                let ham = super::vqe::parse_hamiltonian(h)?;
                let mut terms = ZTerms::new();
                for (c, ops) in &ham.terms {
                    if ops.iter().any(|&(p, _)| p != 'Z') {
                        return Err("QAOA's cost Hamiltonian must have Z terms only".into());
                    }
                    if !ops.is_empty() {
                        terms.push((*c, ops.iter().map(|&(_, q)| q).collect::<Vec<_>>()));
                    }
                }
                for t in &mut terms {
                    t.1.sort_unstable();
                }
                (terms, ham.qubits)
            }
            _ => return Err("give exactly one of --maxcut and --ising".into()),
        };
        let n = number(&opts, "--qubits")?.map_or(n, |q| q.max(n));
        if n > 24 {
            return Err("at most 24 qubits".into());
        }
        Ok(qaoa_circuit(&terms, n, layers))
    })();
    match result {
        Ok(c) => {
            print!("{c}");
            ExitCode::SUCCESS
        }
        Err(e) => fail(&e),
    }
}

pub(super) fn run_hamiltonian(args: &[String]) -> ExitCode {
    if args.first().is_some_and(|a| a == "--help" || a == "-h") {
        println!("{HAMILTONIAN_USAGE}");
        return ExitCode::SUCCESS;
    }
    let opts = match options(args, &["--openfermion", "--maxcut"]) {
        Ok(o) if o.len() == 1 => o,
        Ok(_) => {
            return fail(&format!(
                "give exactly one of --openfermion and --maxcut\n{HAMILTONIAN_USAGE}"
            ));
        }
        Err(e) => return fail(&format!("{e}\n{HAMILTONIAN_USAGE}")),
    };
    let result = if let Some(path) = opts.get("--openfermion") {
        std::fs::read_to_string(path)
            .map_err(|e| format!("cannot read {path}: {e}"))
            .and_then(|t| openfermion_to_hamiltonian(&t))
    } else {
        parse_edges(&opts["--maxcut"]).map(|edges| {
            let (terms, constant) = maxcut_terms(&edges);
            z_hamiltonian(&terms, constant)
        })
    };
    match result {
        Ok(h) => {
            println!("{h}");
            ExitCode::SUCCESS
        }
        Err(e) => fail(&e),
    }
}
