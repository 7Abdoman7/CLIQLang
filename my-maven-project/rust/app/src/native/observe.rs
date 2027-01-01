//! Observables and per-qubit statistics of a state vector (ADR-057): Pauli-sum expectation
//! values for `--expect` and the `expect` prompt command, and marginal probabilities.
//!
//! An observable is written as the VQE Hamiltonian is (`Z0 Z1 + 0.5*X0`), and may also use
//! compact Pauli strings with one letter per qubit (`ZZ + 0.5 XI`). A compact string is read
//! qubit 0 first, or qubit 0 last when the results use Qiskit's bit order.

use super::C;
use super::vqe::parse_hamiltonian;

/// One Pauli string of an observable, with its coefficient and expectation value.
pub(super) struct TermValue {
    pub coeff: f64,
    /// `Z0 Z1`, or `I` for the identity.
    pub label: String,
    pub value: f64,
}

pub(super) struct Expectation {
    pub value: f64,
    pub terms: Vec<TermValue>,
}

/// Rewrites every compact Pauli string (a run of `I`/`X`/`Y`/`Z` letters with no qubit
/// number after it) as indexed factors, so `0.5ZZ` becomes `0.5 Z0 Z1`.
fn expand_compact(text: &str, n: usize, q0_right: bool) -> Result<String, String> {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::new();
    let mut i = 0;
    while i < chars.len() {
        if !chars[i].is_ascii_alphabetic() {
            out.push(chars[i]);
            i += 1;
            continue;
        }
        let start = i;
        while i < chars.len() && chars[i].is_ascii_alphabetic() {
            i += 1;
        }
        let run: String = chars[start..i].iter().collect();
        let indexed = chars.get(i).is_some_and(char::is_ascii_digit);
        let after_number =
            start > 0 && (chars[start - 1].is_ascii_digit() || chars[start - 1] == '.');
        let pauli = run.chars().all(|c| matches!(c, 'I' | 'X' | 'Y' | 'Z'));
        // `1e-3` keeps its exponent; `Z0` keeps its index
        let exponent = after_number && (run == "e" || run == "E");
        if !pauli || indexed || exponent {
            out.push_str(&run);
            continue;
        }
        if run == "I" {
            // a lone `I` is the identity on every qubit
            out.push_str(" I0 ");
            continue;
        }
        if run.len() != n {
            return Err(format!(
                "'{run}' has {} Pauli letters but the circuit has {n} qubit{}: write one letter per qubit, or number the qubits (for example Z0 Z1)",
                run.len(),
                if n == 1 { "" } else { "s" }
            ));
        }
        let factors: Vec<String> = run
            .chars()
            .enumerate()
            .map(|(k, p)| {
                let q = if q0_right { n - 1 - k } else { k };
                format!("{p}{q}")
            })
            .collect();
        out.push(' ');
        out.push_str(&factors.join(" "));
        out.push(' ');
    }
    Ok(out)
}

/// A running sum with Neumaier's compensation: the rounding error of every addition is kept
/// and added back at the end, so summing 2^n terms of the same size does not drift (a plain
/// sum lost ~4e-10 on a 24-qubit QFT state).
#[derive(Clone, Copy, Default)]
struct Sum {
    sum: f64,
    comp: f64,
}

impl Sum {
    fn add(&mut self, x: f64) {
        let t = self.sum + x;
        if self.sum.abs() >= x.abs() {
            self.comp += (self.sum - t) + x;
        } else {
            self.comp += (x - t) + self.sum;
        }
        self.sum = t;
    }

    fn value(self) -> f64 {
        self.sum + self.comp
    }
}

/// `<psi| P |psi>` for the Pauli string `ops` on an `n`-qubit state (qubit 0 is the most
/// significant bit of the basis index).
fn pauli_expectation(ops: &[(char, usize)], amps: &[C], n: usize) -> f64 {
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
    // P|j> = i^ny (-1)^popcount(j & z) |j ^ x>, so <psi|P|psi> = sum_j conj(a[j^x]) a[j] ...
    let (mut re, mut im) = (Sum::default(), Sum::default());
    for (j, a) in amps.iter().enumerate() {
        let b = amps[j ^ x];
        let (tr, ti) = (b.re * a.re + b.im * a.im, b.re * a.im - b.im * a.re);
        if (j & z).count_ones().is_multiple_of(2) {
            re.add(tr);
            im.add(ti);
        } else {
            re.add(-tr);
            im.add(-ti);
        }
    }
    let (re, im) = (re.value(), im.value());
    match ny % 4 {
        0 => re,
        1 => -im,
        2 => -re,
        _ => im,
    }
}

/// The expectation value of the observable `text` in the state `amps` of `n` qubits.
pub(super) fn expectation(
    text: &str,
    amps: &[C],
    n: usize,
    q0_right: bool,
) -> Result<Expectation, String> {
    let norm = || {
        let mut total = Sum::default();
        for a in amps {
            total.add(a.mag2());
        }
        total.value()
    };
    expectation_with(text, n, q0_right, &|ops: &[(char, usize)]| {
        if ops.is_empty() {
            norm()
        } else {
            pauli_expectation(ops, amps, n)
        }
    })
}

/// The expectation value of `text` in the density matrix `rho` of `n` qubits, stored as
/// `rho[(row << n) | col]` (`density.rs`): `Tr(rho P)` for each Pauli string `P`.
pub(super) fn expectation_rho(
    text: &str,
    rho: &[C],
    n: usize,
    q0_right: bool,
) -> Result<Expectation, String> {
    expectation_with(text, n, q0_right, &|ops: &[(char, usize)]| {
        pauli_expectation_rho(ops, rho, n)
    })
}

/// `Tr(rho P)`: P|k> = i^ny (-1)^popcount(k & z) |k ^ x>, so the trace is the sum over k of
/// that phase times rho[k][k ^ x].
pub(super) fn pauli_expectation_rho(ops: &[(char, usize)], rho: &[C], n: usize) -> f64 {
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
    let (mut re, mut im) = (Sum::default(), Sum::default());
    for k in 0..1usize << n {
        let a = rho[(k << n) | (k ^ x)];
        if (k & z).count_ones().is_multiple_of(2) {
            re.add(a.re);
            im.add(a.im);
        } else {
            re.add(-a.re);
            im.add(-a.im);
        }
    }
    let (re, im) = (re.value(), im.value());
    match ny % 4 {
        0 => re,
        1 => -im,
        2 => -re,
        _ => im,
    }
}

/// `expectation`, with each Pauli string's value (the identity's too, as an empty string)
/// from `value`.
pub(super) fn expectation_with(
    text: &str,
    n: usize,
    q0_right: bool,
    value: &(dyn Fn(&[(char, usize)]) -> f64 + Sync),
) -> Result<Expectation, String> {
    if text.trim().is_empty() {
        return Err("The observable is empty: write a Pauli sum such as 'Z0 Z1 + 0.5*X0'".into());
    }
    let expanded = expand_compact(text, n, q0_right)?;
    // The VQE parser wants at least one X, Y or Z; an identity-only observable gets a
    // `Z0` term that is taken off again.
    let identity_only = !expanded
        .as_bytes()
        .windows(2)
        .any(|w| matches!(w[0], b'X'..=b'Z') && w[1].is_ascii_digit())
        && expanded.contains("I0");
    let parsed = if identity_only {
        parse_hamiltonian(&format!("{expanded} + Z0")).map(|mut h| {
            h.terms.pop();
            h
        })
    } else {
        parse_hamiltonian(&expanded)
    };
    let h = parsed.map_err(|e| {
        e.replace(
            "Hamiltonian string cannot be null or empty",
            "The observable is empty",
        )
        .replace("in Hamiltonian", "in the observable")
        .replace("Hamiltonian coefficients", "Observable coefficients")
    })?;
    if h.qubits > n {
        return Err(format!(
            "The observable uses qubit {} but the circuit has {n} qubit{} (0..{})",
            h.qubits - 1,
            if n == 1 { "" } else { "s" },
            n.saturating_sub(1)
        ));
    }
    // each term is one pass over the state; on a big state the terms run on the pool
    // (every term is still summed in its own order, so the values do not change)
    let big = n >= 40 || (1usize << n) >= super::kernels::PAR_FROM;
    let values = super::par::map(h.terms.len(), big, &|i| {
        let mut ops = h.terms[i].1.clone();
        ops.sort_by_key(|&(_, q)| q);
        value(&ops)
    });
    let terms: Vec<TermValue> = h
        .terms
        .iter()
        .zip(values)
        .map(|((coeff, ops), value)| {
            let mut ops = ops.clone();
            ops.sort_by_key(|&(_, q)| q);
            let label = if ops.is_empty() {
                "I".to_string()
            } else {
                ops.iter()
                    .map(|(p, q)| format!("{p}{q}"))
                    .collect::<Vec<_>>()
                    .join(" ")
            };
            TermValue {
                coeff: *coeff,
                label,
                value,
            }
        })
        .collect();
    let mut value = Sum::default();
    for t in &terms {
        value.add(t.coeff * t.value);
    }
    let value = value.value();
    Ok(Expectation { value, terms })
}

/// `[P(qubit q = 0), P(qubit q = 1)]` for every qubit.
pub(super) fn marginals(amps: &[C], n: usize) -> Vec<[f64; 2]> {
    let mut m = vec![[0.0f64; 2]; n];
    for (i, a) in amps.iter().enumerate() {
        let p = a.mag2();
        if p == 0.0 {
            continue;
        }
        for (q, slot) in m.iter_mut().enumerate() {
            slot[(i >> (n - 1 - q)) & 1] += p;
        }
    }
    m
}

/// The bits of basis index `i` (qubit 0 the most significant) on `qubits`, in that order.
pub(super) fn sub_index(i: usize, n: usize, qubits: &[usize]) -> usize {
    qubits
        .iter()
        .fold(0, |acc, &q| (acc << 1) | ((i >> (n - 1 - q)) & 1))
}

/// A number for people: exact to about 12 digits, no `-0`, no trailing zeros.
pub(super) fn short(x: f64) -> String {
    if x.abs() < 5e-13 {
        return "0".into();
    }
    if x.abs() >= 1e12 || x.abs() < 1e-6 {
        return format!("{x:.6e}");
    }
    let s = format!("{x:.12}");
    s.trim_end_matches('0').trim_end_matches('.').to_string()
}

/// The text the `expect` prompt command and `--expect` print.
pub(super) fn describe(text: &str, e: &Expectation) -> String {
    let mut s = format!("<{}> = {}\n", text.trim(), short(e.value));
    if e.terms.len() > 1 {
        let w = e.terms.iter().map(|t| t.label.len()).max().unwrap_or(1);
        for t in &e.terms {
            let coeff = short(t.coeff);
            let coeff = if coeff.starts_with('-') {
                coeff
            } else {
                format!("+{coeff}")
            };
            let bracketed = format!("<{}>", t.label);
            s.push_str(&format!(
                "  {coeff:>8} * {bracketed:<w$} = {}\n",
                short(t.value),
                w = w + 2
            ));
        }
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    const H: f64 = std::f64::consts::FRAC_1_SQRT_2;

    fn c(re: f64, im: f64) -> C {
        C { re, im }
    }

    fn ev(text: &str, amps: &[C], n: usize) -> f64 {
        expectation(text, amps, n, false).unwrap().value
    }

    fn close(a: f64, b: f64) {
        assert!((a - b).abs() < 1e-14, "{a} != {b}");
    }

    /// A state whose amplitudes all have the same size (the QFT of a basis state) makes a
    /// plain running sum drift: each of the 2^n terms rounds the same way. Every qubit of this
    /// product state is (|0> + e^{i phi_q}|1>)/sqrt(2), so <X_q> = cos(phi_q) and
    /// <Y_q> = sin(phi_q) exactly. A plain sum was off by ~1e-11 here (8e-11 at 22 qubits,
    /// 4e-10 at 24); a compensated one stays at rounding level.
    #[test]
    fn equal_magnitude_state_sums_without_drift() {
        let n = 20;
        let len = 1usize << n;
        let x = 0b0101_0101_0101_0101_0101usize;
        let norm = 1.0 / (len as f64).sqrt();
        let amps: Vec<C> = (0..len)
            .map(|k| {
                // the phase of k, reduced exactly, so the state itself carries no drift
                let a = 2.0 * std::f64::consts::PI * ((x * k) % len) as f64 / len as f64;
                c(norm * a.cos(), norm * a.sin())
            })
            .collect();
        let mut worst = 0.0f64;
        for q in 0..n {
            let phi = 2.0 * std::f64::consts::PI * ((x << (n - 1 - q)) % len) as f64 / len as f64;
            for (p, want) in [('X', phi.cos()), ('Y', phi.sin())] {
                let got = ev(&format!("{p}{q}"), &amps, n);
                worst = worst.max((got - want).abs());
            }
        }
        assert!(worst < 1e-14, "worst |<P> - exact| = {worst:e}");
    }

    #[test]
    fn bell_state_correlations() {
        let bell = [c(H, 0.0), c(0.0, 0.0), c(0.0, 0.0), c(H, 0.0)];
        close(ev("ZZ", &bell, 2), 1.0);
        close(ev("XX", &bell, 2), 1.0);
        close(ev("YY", &bell, 2), -1.0);
        close(ev("Z0", &bell, 2), 0.0);
        close(ev("X1", &bell, 2), 0.0);
        close(ev("ZZ + 0.5 X0", &bell, 2), 1.0);
        close(ev("XX - YY + ZZ", &bell, 2), 3.0);
        close(ev("2*I + Z0*Z1", &bell, 2), 3.0);
        close(ev("ZI", &bell, 2), 0.0);
        close(ev("-2*I", &bell, 2), -2.0);
        close(ev("0.5 II", &bell, 2), 0.5);
    }

    #[test]
    fn single_qubit_rotations() {
        // Ry(t)|0> = cos(t/2)|0> + sin(t/2)|1>: <Z> = cos t, <X> = sin t, <Y> = 0
        // Rx(t)|0> = cos(t/2)|0> - i sin(t/2)|1>: <Y> = -sin t
        for k in 0..12 {
            let t = k as f64 * 0.37;
            let (co, si) = ((t / 2.0).cos(), (t / 2.0).sin());
            let ry = [c(co, 0.0), c(si, 0.0)];
            close(ev("Z", &ry, 1), t.cos());
            close(ev("X0", &ry, 1), t.sin());
            close(ev("Y0", &ry, 1), 0.0);
            let rx = [c(co, 0.0), c(0.0, -si)];
            close(ev("Y", &rx, 1), -t.sin());
            close(ev("Z0", &rx, 1), t.cos());
        }
    }

    #[test]
    fn qubit_order_of_compact_strings() {
        // |10>: qubit 0 is 1, qubit 1 is 0
        let s = [c(0.0, 0.0), c(0.0, 0.0), c(1.0, 0.0), c(0.0, 0.0)];
        close(ev("ZI", &s, 2), -1.0);
        close(ev("IZ", &s, 2), 1.0);
        close(ev("Z0", &s, 2), -1.0);
        // Qiskit order: the rightmost letter is qubit 0
        close(expectation("IZ", &s, 2, true).unwrap().value, -1.0);
        close(expectation("Z0", &s, 2, true).unwrap().value, -1.0);
    }

    #[test]
    fn y_phases_on_three_qubits() {
        // (|000> + i|111>)/sqrt2: <XXY> = Re(<psi|XXY|psi>); XXY|000> = i|111>, XXY|111> = -i|000>
        let mut a = vec![c(0.0, 0.0); 8];
        a[0] = c(H, 0.0);
        a[7] = c(0.0, H);
        close(ev("XXY", &a, 3), 1.0);
        close(ev("YXX", &a, 3), 1.0);
        close(ev("XXX", &a, 3), 0.0);
        close(ev("YYY", &a, 3), -1.0);
        close(ev("ZZI", &a, 3), 1.0);
    }

    #[test]
    fn errors_say_what_is_wrong() {
        let a = [c(1.0, 0.0), c(0.0, 0.0), c(0.0, 0.0), c(0.0, 0.0)];
        let err = |t: &str| expectation(t, &a, 2, false).err().unwrap();
        assert!(err("ZZZ").contains("3 Pauli letters"), "{}", err("ZZZ"));
        assert!(err("Z2").contains("uses qubit 2"));
        assert!(err("").contains("empty"));
        assert!(err("W0").contains("No qubit indices") || err("W0").contains("Invalid"));
        assert!(err("1i*Z0").starts_with("Complex coefficients"));
        // exponents are numbers, not Pauli letters
        close(ev("1e-1 ZZ", &a, 2), 0.1);
        close(ev("2.5E+0*Z0", &a, 2), 2.5);
    }

    #[test]
    fn marginals_and_subsets() {
        // 0.6|00> + 0.8i|10>
        let a = [c(0.6, 0.0), c(0.0, 0.0), c(0.0, 0.8), c(0.0, 0.0)];
        let m = marginals(&a, 2);
        close(m[0][0], 0.36);
        close(m[0][1], 0.64);
        close(m[1][0], 1.0);
        close(m[1][1], 0.0);
        assert_eq!(sub_index(0b101, 3, &[0, 2]), 0b11);
        assert_eq!(sub_index(0b100, 3, &[2, 0]), 0b01);
    }

    #[test]
    fn short_numbers() {
        assert_eq!(short(0.9999999999999998), "1");
        assert_eq!(short(-1e-17), "0");
        assert_eq!(short(0.5), "0.5");
        assert_eq!(short(-0.25), "-0.25");
    }
}
