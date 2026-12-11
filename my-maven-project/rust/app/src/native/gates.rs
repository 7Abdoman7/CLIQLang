//! The standard gates OpenQASM's `qelib1.inc` and `stdgates.inc` name, beyond the original
//! CLIQ set (ADR-056). Matrices follow Qiskit's definitions, global phase included, so a
//! circuit imported from OpenQASM gives the same state vector as Qiskit's `Statevector`.
//!
//! Two-qubit gates are row-major 4x4 matrices in the basis |q_a q_b> with the lower-numbered
//! qubit as the most significant bit, the layout `State::apply_big` uses. Every two-qubit gate
//! here is symmetric under swapping its qubits, so the order the targets are written in does not
//! matter.

use super::{C, Mat2};

/// A standard gate's matrix: on each target in turn, or across exactly two targets.
pub(super) enum Std {
    One(Mat2),
    Two(Vec<C>),
}

fn c(re: f64, im: f64) -> C {
    C { re, im }
}

/// `e^{i x}`.
fn cis(x: f64) -> C {
    c(x.cos(), x.sin())
}

/// Gates without a parameter, by CLIQ name (case-insensitive): the name as CLIQ shows it.
pub(super) fn fixed(name: &str) -> Option<(&'static str, Std)> {
    let o = C::ONE;
    let z = C::ZERO;
    Some(match name.to_ascii_uppercase().as_str() {
        "SDG" => ("Sdg", Std::One([[o, z], [z, c(0.0, -1.0)]])),
        "TDG" => (
            "Tdg",
            Std::One([[o, z], [z, cis(-std::f64::consts::FRAC_PI_4)]]),
        ),
        "SX" => (
            "SX",
            Std::One([[c(0.5, 0.5), c(0.5, -0.5)], [c(0.5, -0.5), c(0.5, 0.5)]]),
        ),
        "SXDG" => (
            "SXdg",
            Std::One([[c(0.5, -0.5), c(0.5, 0.5)], [c(0.5, 0.5), c(0.5, -0.5)]]),
        ),
        "ISWAP" => {
            let i = c(0.0, 1.0);
            #[rustfmt::skip]
            let m = vec![
                o, z, z, z,
                z, z, i, z,
                z, i, z, z,
                z, z, z, o,
            ];
            ("ISWAP", Std::Two(m))
        }
        _ => return None,
    })
}

/// How many angles a parametric standard gate takes, and the name CLIQ shows for it.
pub(super) fn arity(name: &str) -> Option<(&'static str, usize)> {
    Some(match name.to_ascii_uppercase().as_str() {
        "P" => ("P", 1),
        "U1" => ("U1", 1),
        "U2" => ("U2", 2),
        "U3" => ("U3", 3),
        "U" => ("U", 3),
        "RXX" => ("RXX", 1),
        "RYY" => ("RYY", 1),
        "RZZ" => ("RZZ", 1),
        _ => return None,
    })
}

/// Qiskit's `UGate(theta, phi, lambda)`.
pub(super) fn u3(theta: f64, phi: f64, lambda: f64) -> Mat2 {
    let (co, si) = ((theta / 2.0).cos(), (theta / 2.0).sin());
    let s = |z: C, k: f64| c(z.re * k, z.im * k);
    [
        [c(co, 0.0), s(cis(lambda), -si)],
        [s(cis(phi), si), s(cis(phi + lambda), co)],
    ]
}

/// A parametric standard gate (name as `arity` knows it) at the given angles.
pub(super) fn parametric(name: &str, p: &[f64]) -> Option<Std> {
    let (canon, n) = arity(name)?;
    if p.len() != n {
        return None;
    }
    let (o, z) = (C::ONE, C::ZERO);
    Some(match canon {
        "P" | "U1" => Std::One([[o, z], [z, cis(p[0])]]),
        "U2" => Std::One(u3(std::f64::consts::FRAC_PI_2, p[0], p[1])),
        "U3" | "U" => Std::One(u3(p[0], p[1], p[2])),
        "RXX" | "RYY" | "RZZ" => {
            let (co, si) = ((p[0] / 2.0).cos(), (p[0] / 2.0).sin());
            let cc = c(co, 0.0);
            let m = c(0.0, -si);
            let pl = c(0.0, si);
            #[rustfmt::skip]
            let v = match canon {
                "RXX" => vec![
                    cc, z, z, m,
                    z, cc, m, z,
                    z, m, cc, z,
                    m, z, z, cc,
                ],
                "RYY" => vec![
                    cc, z, z, pl,
                    z, cc, m, z,
                    z, m, cc, z,
                    pl, z, z, cc,
                ],
                _ => {
                    let (a, b) = (cis(-p[0] / 2.0), cis(p[0] / 2.0));
                    vec![
                        a, z, z, z,
                        z, b, z, z,
                        z, z, b, z,
                        z, z, z, a,
                    ]
                }
            };
            Std::Two(v)
        }
        _ => return None,
    })
}

/// `(theta, phi, lambda, gamma)` with `m = e^{i gamma} U(theta, phi, lambda)`, for a unitary
/// `m`; `None` when `m` is not unitary (to 1e-9).
pub(super) fn zyz(m: &Mat2) -> Option<(f64, f64, f64, f64)> {
    let [[a, b], [cc, d]] = *m;
    let col0 = a.mag2() + cc.mag2();
    let col1 = b.mag2() + d.mag2();
    let dot = C {
        re: a.re * b.re + a.im * b.im + cc.re * d.re + cc.im * d.im,
        im: a.re * b.im - a.im * b.re + cc.re * d.im - cc.im * d.re,
    };
    if (col0 - 1.0).abs() > 1e-9 || (col1 - 1.0).abs() > 1e-9 || dot.mag2() > 1e-18 {
        return None;
    }
    let arg = |z: C| z.im.atan2(z.re);
    let theta = 2.0 * cc.mag2().sqrt().atan2(a.mag2().sqrt());
    // det = e^{2i gamma} e^{i(phi+lambda)}
    let (gamma, phi, lambda);
    if a.mag2() > 1e-24 && cc.mag2() > 1e-24 {
        let g = arg(a);
        gamma = g;
        phi = arg(cc) - g;
        lambda = arg(C {
            re: -b.re,
            im: -b.im,
        }) - g;
    } else if a.mag2() > 1e-24 {
        // diagonal: phi + lambda is fixed, put it all in lambda
        gamma = arg(a);
        phi = 0.0;
        lambda = arg(d) - gamma;
    } else {
        // anti-diagonal
        gamma = arg(cc);
        phi = 0.0;
        lambda = arg(C {
            re: -b.re,
            im: -b.im,
        }) - gamma;
    }
    Some((theta, phi, lambda, gamma))
}

#[cfg(test)]
mod tests {
    //! Reference matrices from Qiskit 2.3.0 (`Operator(gate).data`), printed by
    //! `experiments/qasm_gate_reference.py`. Two-qubit matrices are converted from Qiskit's
    //! little-endian layout to CLIQ's (qubit 0 most significant), which for these symmetric
    //! gates leaves them unchanged.
    use super::*;

    type Ref = &'static [(f64, f64)];

    fn assert_close(got: &[C], want: Ref, what: &str) {
        assert_eq!(got.len(), want.len(), "{what}: size");
        for (k, (g, w)) in got.iter().zip(want).enumerate() {
            assert!(
                (g.re - w.0).abs() < 1e-12 && (g.im - w.1).abs() < 1e-12,
                "{what}: entry {k} is {}+{}i, Qiskit has {}+{}i",
                g.re,
                g.im,
                w.0,
                w.1
            );
        }
    }

    fn flat(s: Std) -> Vec<C> {
        match s {
            Std::One(m) => m.iter().flatten().copied().collect(),
            Std::Two(v) => v,
        }
    }

    include!("gates_reference.rs");

    #[test]
    fn matrices_match_qiskit() {
        for (name, params, want) in REFERENCE {
            // the new gates here, the original ones through the CLIQ parser's own tables
            let got = if params.is_empty() {
                fixed(name)
                    .map(|(_, s)| s)
                    .or_else(|| super::super::gate_matrix(name).map(Std::One))
            } else {
                parametric(name, params).or_else(|| {
                    super::super::parametric(&format!("{name}({})", params[0]))
                        .map(|(_, m, _)| Std::One(m))
                })
            };
            let got = got.unwrap_or_else(|| panic!("{name} is not a known gate"));
            assert_close(&flat(got), want, name);
        }
    }

    #[test]
    fn zyz_recovers_the_matrix() {
        let samples = [
            (0.3, 1.1, -0.7),
            (0.0, 0.0, 1.2),
            (std::f64::consts::PI, 0.4, 0.9),
            (2.5, -3.0, 3.0),
        ];
        for (t, p, l) in samples {
            for g in [0.0, 0.8, -2.1] {
                let mut m = u3(t, p, l);
                for row in &mut m {
                    for e in row.iter_mut() {
                        *e = e.mul(cis(g));
                    }
                }
                let (t2, p2, l2, g2) = zyz(&m).expect("unitary");
                let mut back = u3(t2, p2, l2);
                for row in &mut back {
                    for e in row.iter_mut() {
                        *e = e.mul(cis(g2));
                    }
                }
                for r in 0..2 {
                    for k in 0..2 {
                        let d = C {
                            re: back[r][k].re - m[r][k].re,
                            im: back[r][k].im - m[r][k].im,
                        };
                        assert!(d.mag2() < 1e-20, "U({t},{p},{l}) e^i{g}");
                    }
                }
            }
        }
        assert!(zyz(&[[C::ONE, C::ONE], [C::ZERO, C::ONE]]).is_none());
    }
}
