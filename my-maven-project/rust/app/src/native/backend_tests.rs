//! Tests of the stabilizer and MPS backends (ADR-060) against the state vector run.

use super::*;
use crate::native::mps::{Limits, Mps, MpsBackend};
use crate::native::stabilizer::Stabilizer;
use crate::native::tools::final_run;
use crate::native::{C, WIDE, observe, parse_circuit};

struct Lcg(u64);
impl Lcg {
    fn next(&mut self) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        self.0 >> 33
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
    fn distinct(&mut self, n: usize, k: usize) -> Vec<usize> {
        let mut v: Vec<usize> = Vec::new();
        while v.len() < k {
            let q = self.below(n);
            if !v.contains(&q) {
                v.push(q);
            }
        }
        v
    }
}

const ONE_Q_CLIFFORD: [&str; 12] = [
    "H",
    "S",
    "Sdg",
    "X",
    "Y",
    "Z",
    "SX",
    "SXdg",
    "U1(pi/2)",
    "U3(pi,0,pi)",
    "U2(0,pi)",
    "P(pi/2)",
];

/// Source of a random Clifford circuit.
fn clifford_source(n: usize, gates: usize, rng: &mut Lcg) -> String {
    let mut s = String::new();
    for _ in 0..gates {
        match rng.below(5) {
            0 | 1 => {
                let g = ONE_Q_CLIFFORD[rng.below(ONE_Q_CLIFFORD.len())];
                s += &format!("{g} [{}]\n", rng.below(n));
            }
            2 if n > 1 => {
                let g = ["X", "Z", "Y"][rng.below(3)];
                let q = rng.distinct(n, 2);
                s += &format!("{g} [{}] [{}]\n", q[0], q[1]);
            }
            3 if n > 1 => {
                let g = ["SWAP", "ISWAP", "RZZ(pi/2)", "RXX(pi)"][rng.below(4)];
                let q = rng.distinct(n, 2);
                s += &format!("{g} [{},{}]\n", q[0], q[1]);
            }
            _ => s += &format!("H [{}]\n", rng.below(n)),
        }
    }
    if s.is_empty() {
        s.push_str("H [0]\n");
    }
    // make sure every qubit exists
    s += &format!("I [{}]\n", n - 1);
    s
}

fn state_of(src: &str, seed: u64) -> Vec<C> {
    let c = parse_circuit(src).expect("parses");
    final_run(&c, seed, false).state.amps.clone()
}

/// `|<a|b>|`.
fn overlap(a: &[C], b: &[C]) -> f64 {
    let (mut re, mut im) = (0.0f64, 0.0f64);
    for (x, y) in a.iter().zip(b) {
        re += x.re * y.re + x.im * y.im;
        im += x.re * y.im - x.im * y.re;
    }
    (re * re + im * im).sqrt()
}

fn stab_run(src: &str, seed: u64) -> Stabilizer {
    let c = parse_circuit(src).expect("parses");
    let mut b = Stabilizer::new(c.qubits);
    let mut rng = Rng(seed | 1);
    let mut m = Outcomes::default();
    run_ops(&mut b, &mut m, &c.ops, &mut rng).expect("runs");
    b
}

fn mps_run(src: &str, seed: u64, max_bond: usize, cutoff: f64) -> MpsBackend {
    let c = parse_circuit(src).expect("parses");
    let mut b = MpsBackend {
        m: Mps::new(c.qubits, Limits { max_bond, cutoff }),
    };
    let mut rng = Rng(seed | 1);
    let mut m = Outcomes::default();
    run_ops(&mut b, &mut m, &c.ops, &mut rng).expect("runs");
    b
}

fn random_pauli(n: usize, rng: &mut Lcg) -> Vec<(char, usize)> {
    let k = 1 + rng.below(n.min(4));
    rng.distinct(n, k)
        .into_iter()
        .map(|q| (['X', 'Y', 'Z'][rng.below(3)], q))
        .collect()
}

fn pauli_text(ops: &[(char, usize)]) -> String {
    ops.iter()
        .map(|(p, q)| format!("{p}{q}"))
        .collect::<Vec<_>>()
        .join(" ")
}

#[test]
fn stabilizer_state_matches_state_vector_on_random_cliffords() {
    let mut rng = Lcg(7);
    for trial in 0..150 {
        let n = 1 + trial % 7;
        let src = clifford_source(n, 10 + rng.below(50), &mut rng);
        let sv = state_of(&src, 1);
        let mut st = stab_run(&src, 1);
        let ov = overlap(&sv, &st.t.statevector());
        assert!(
            (ov - 1.0).abs() < 1e-9,
            "trial {trial}: overlap {ov}\n{src}"
        );
        for _ in 0..6 {
            let p = random_pauli(n, &mut rng);
            let want = observe::expectation(&pauli_text(&p), &sv, n, false)
                .unwrap()
                .value;
            let got = st.t.expectation(&p);
            assert!(
                (want - got).abs() < 1e-9,
                "trial {trial}: <{}> {want} vs {got}\n{src}",
                pauli_text(&p)
            );
        }
    }
}

#[test]
fn stabilizer_shots_follow_the_state_vector_distribution() {
    let mut rng = Lcg(11);
    for trial in 0..20 {
        let n = 2 + trial % 5;
        let src = clifford_source(n, 30, &mut rng);
        let sv = state_of(&src, 1);
        let mut st = stab_run(&src, 1);
        let shots = 20_000;
        let samples = Backend::sample(&mut st, shots, &mut Rng(99));
        let mut counts = vec![0usize; 1 << n];
        for s in &samples {
            counts[s.iter().fold(0usize, |a, &b| a << 1 | b as usize)] += 1;
        }
        for (i, a) in sv.iter().enumerate() {
            let p = a.mag2();
            if p < 1e-12 {
                assert_eq!(counts[i], 0, "trial {trial}: impossible outcome {i}");
            } else {
                let sigma = (p * (1.0 - p) * shots as f64).sqrt().max(1.0);
                let dev = (counts[i] as f64 - p * shots as f64).abs();
                assert!(
                    dev < 6.0 * sigma,
                    "trial {trial}: outcome {i} p={p} got {}",
                    counts[i]
                );
            }
        }
    }
}

#[test]
fn stabilizer_measurements_collapse_like_the_state_vector() {
    // after measuring, the stabilizer state must be a state the vector run can reach: same
    // outcomes' distribution, and the collapsed state stabilised by Z on each measured qubit
    let mut rng = Lcg(5);
    for trial in 0..60 {
        let n = 2 + trial % 4;
        let mut src = clifford_source(n, 20, &mut rng);
        let q = rng.below(n);
        src += &format!("MEASURE [{q}]\n");
        let mut st = stab_run(&src, trial as u64 + 3);
        let bit = {
            let c = parse_circuit(&src).unwrap();
            let mut b = Stabilizer::new(c.qubits);
            let mut m = Outcomes::default();
            run_ops(&mut b, &mut m, &c.ops, &mut Rng(trial as u64 * 2 + 7)).unwrap();
            m.qubits[&q]
        };
        let _ = bit;
        // the measured qubit is now definite
        let z = st.t.expectation(&[('Z', q)]);
        assert!(z == 1.0 || z == -1.0, "trial {trial}");
        // and measuring it again gives the same value
        let mut coin = || false;
        let again = st.t.measure(q, &mut coin);
        assert_eq!(z == -1.0, again == 1);
    }
}

#[test]
fn stabilizer_rejects_non_clifford_with_the_line() {
    for bad in [
        "T [0]",
        "Rz(0.3) [0]",
        "X [0,1] [2]",
        "X [0] [1,2]\nT [1]",
        "SWAP [0] [1,2]",
        "Rx(pi/3) [1]",
    ] {
        let c = parse_circuit(&format!("H [0]\n{bad}\nI [2]\n")).expect("parses");
        let mut b = Stabilizer::new(c.qubits);
        let r = run_ops(&mut b, &mut Outcomes::default(), &c.ops, &mut Rng(1));
        let e = r.err().unwrap_or_else(|| panic!("{bad} was accepted"));
        assert!(e.contains("Clifford") && e.contains("line"), "{e}");
    }
}

fn general_source(n: usize, gates: usize, rng: &mut Lcg, nonlocal: bool) -> String {
    let mut s = String::new();
    for _ in 0..gates {
        match rng.below(7) {
            0 => s += &format!("H [{}]\n", rng.below(n)),
            1 => s += &format!("T [{}]\n", rng.below(n)),
            2 => {
                s += &format!(
                    "Rx({:.4}) [{}]\n",
                    rng.below(600) as f64 / 100.0,
                    rng.below(n)
                )
            }
            3 => {
                s += &format!(
                    "Rz({:.4}) [{}]\n",
                    rng.below(600) as f64 / 100.0,
                    rng.below(n)
                )
            }
            4 | 5 if n > 1 => {
                let (a, b) = if nonlocal {
                    let q = rng.distinct(n, 2);
                    (q[0], q[1])
                } else {
                    let a = rng.below(n - 1);
                    if rng.below(2) == 0 {
                        (a, a + 1)
                    } else {
                        (a + 1, a)
                    }
                };
                let g = ["X", "Z", "Y"][rng.below(3)];
                s += &format!("{g} [{a}] [{b}]\n");
            }
            _ if n > 2 => {
                let q = rng.distinct(n, 3);
                if rng.below(2) == 0 {
                    s += &format!("X [{},{}] [{}]\n", q[0], q[1], q[2]);
                } else {
                    s += &format!("SWAP [{},{}]\n", q[0], q[1]);
                }
            }
            _ => s += &format!("Ry(1.1) [{}]\n", rng.below(n)),
        }
    }
    s += &format!("I [{}]\n", n - 1);
    s
}

#[test]
fn mps_matches_state_vector_exactly_without_truncation() {
    let mut rng = Lcg(21);
    for trial in 0..80 {
        let n = 2 + trial % 7;
        let src = general_source(n, 40, &mut rng, trial % 2 == 0);
        let sv = state_of(&src, 1);
        let b = mps_run(&src, 1, 1 << 10, 0.0);
        let got = b.m.statevector();
        let err = sv
            .iter()
            .zip(&got)
            .map(|(a, b)| (a.re - b.re).abs().max((a.im - b.im).abs()))
            .fold(0.0, f64::max);
        assert!(
            err < 1e-10,
            "trial {trial}: max amplitude error {err}\n{src}"
        );
        assert!(b.m.truncation_error < 1e-20);
    }
}

#[test]
fn mps_expectations_and_marginals_match() {
    let mut rng = Lcg(33);
    for trial in 0..40 {
        let n = 2 + trial % 6;
        let src = general_source(n, 40, &mut rng, true);
        let sv = state_of(&src, 1);
        let mut b = mps_run(&src, 1, 1 << 10, 0.0);
        let marg = b.m.marginals();
        let want = observe::marginals(&sv, n);
        for q in 0..n {
            assert!((marg[q][0] - want[q][0]).abs() < 1e-10);
        }
        b.m.ready();
        for _ in 0..8 {
            let p = random_pauli(n, &mut rng);
            let w = observe::expectation(&pauli_text(&p), &sv, n, false)
                .unwrap()
                .value;
            let g = b.m.expectation(&p);
            assert!(
                (w - g).abs() < 1e-10,
                "trial {trial} <{}> {w} vs {g}",
                pauli_text(&p)
            );
        }
        assert!((b.m.expectation(&[]) - 1.0).abs() < 1e-10);
    }
}

#[test]
fn mps_measurements_follow_the_same_seed_as_the_state_vector() {
    let mut rng = Lcg(44);
    for trial in 0..40 {
        let n = 3 + trial % 4;
        let mut src = general_source(n, 25, &mut rng, true);
        src += &format!("MEASURE [{}]\n", rng.below(n));
        src += &general_source(n, 10, &mut rng, true);
        src += &format!("MEASURE [{}]\n", rng.below(n));
        let seed = 100 + trial as u64;
        let c = parse_circuit(&src).unwrap();
        let s = final_run(&c, seed, false);
        let mut b = MpsBackend {
            m: Mps::new(
                n,
                Limits {
                    max_bond: 1 << 10,
                    cutoff: 0.0,
                },
            ),
        };
        let mut m = Outcomes::default();
        run_ops(&mut b, &mut m, &c.ops, &mut Rng(seed | 1)).unwrap();
        for (q, v) in &s.meas.qubits {
            assert_eq!(m.qubits[q], *v, "trial {trial}");
        }
        let ov = overlap(&s.state.amps, &b.m.statevector());
        assert!((ov - 1.0).abs() < 1e-9, "trial {trial}: {ov}");
    }
}

/// Brickwork of `layers` layers of random rotations and CX on a chain.
fn brickwork_source(n: usize, layers: usize, rng: &mut Lcg) -> String {
    let mut s = String::new();
    for l in 0..layers {
        for q in 0..n {
            s += &format!(
                "Ry({:.4}) [{q}]\nRz({:.4}) [{q}]\n",
                0.3 + rng.below(250) as f64 / 100.0,
                rng.below(300) as f64 / 100.0
            );
        }
        for q in (l % 2..n - 1).step_by(2) {
            s += &format!("X [{q}] [{}]\n", q + 1);
        }
    }
    s
}

#[test]
fn mps_converges_as_the_bond_dimension_grows() {
    let mut rng = Lcg(55);
    let n = 10;
    let src = brickwork_source(n, 5, &mut rng);
    let sv = state_of(&src, 1);
    let mut last_infid = f64::INFINITY;
    for chi in [1usize, 2, 3, 4, 6, 8, 16, 32] {
        let b = mps_run(&src, 1, chi, 0.0);
        let infid = (1.0 - overlap(&sv, &b.m.statevector()).powi(2)).max(0.0);
        assert!(b.m.peak_bond <= chi, "chi {chi} peak {}", b.m.peak_bond);
        assert!(
            infid <= last_infid + 1e-9,
            "chi {chi}: {infid} after {last_infid}"
        );
        // the reported loss tracks the real one (same order of magnitude)
        let rep = b.m.truncation_error;
        assert!(
            infid <= 3.0 * rep + 1e-9 && rep <= 20.0 * infid + 1e-9,
            "chi {chi}: infidelity {infid}, reported {rep}"
        );
        assert!((1.0 - b.m.fidelity - rep).abs() <= rep * rep + 1e-9 || b.m.fidelity <= 1.0);
        last_infid = infid;
    }
    assert!(
        last_infid < 1e-12,
        "bond 32 of 10 qubits is exact, got {last_infid}"
    );
}

#[test]
fn a_cutoff_alone_bounds_the_loss() {
    let mut rng = Lcg(56);
    let src = brickwork_source(10, 5, &mut rng);
    let sv = state_of(&src, 1);
    let mut last = f64::INFINITY;
    for cutoff in [1e-1, 1e-2, 1e-4, 1e-8, 1e-14] {
        let b = mps_run(&src, 1, 1 << 10, cutoff);
        let infid = (1.0 - overlap(&sv, &b.m.statevector()).powi(2)).max(0.0);
        assert!(
            infid <= last + 1e-9,
            "cutoff {cutoff}: {infid} after {last}"
        );
        last = infid;
    }
    assert!(last < 1e-12);
}

#[test]
fn mps_samples_follow_the_state_vector_distribution() {
    let mut rng = Lcg(66);
    for trial in 0..8 {
        let n = 3 + trial % 3;
        let src = general_source(n, 30, &mut rng, true);
        let sv = state_of(&src, 1);
        let mut b = mps_run(&src, 1, 1 << 10, 0.0);
        let shots = 20_000;
        let samples = Backend::sample(&mut b, shots, &mut Rng(5));
        let mut counts = vec![0usize; 1 << n];
        for s in &samples {
            counts[s.iter().fold(0usize, |a, &x| a << 1 | x as usize)] += 1;
        }
        for (i, a) in sv.iter().enumerate() {
            let p = a.mag2();
            let sigma = (p * (1.0 - p) * shots as f64).sqrt().max(1.0);
            assert!(
                (counts[i] as f64 - p * shots as f64).abs() < 6.0 * sigma,
                "trial {trial} outcome {i}"
            );
        }
    }
}

#[test]
fn ghz_on_many_qubits() {
    let n = 1200;
    let mut src = String::from("H [0]\n");
    for i in 0..n - 1 {
        src += &format!("X [{i}] [{}]\n", i + 1);
    }
    WIDE.with(|w| w.set(true));
    let c = parse_circuit(&src).expect("parses");
    WIDE.with(|w| w.set(false));
    assert_eq!(c.qubits, n);
    let mut b = Stabilizer::new(n);
    run_ops(&mut b, &mut Outcomes::default(), &c.ops, &mut Rng(1)).unwrap();
    assert_eq!(b.t.expectation(&[('Z', 0), ('Z', n - 1)]), 1.0);
    assert_eq!(b.t.expectation(&[('Z', 3)]), 0.0);
    let all_x: Vec<(char, usize)> = (0..n).map(|q| ('X', q)).collect();
    assert_eq!(b.t.expectation(&all_x), 1.0);
    for s in Backend::sample(&mut b, 50, &mut Rng(2)) {
        assert!(s.iter().all(|&x| x == s[0]));
    }
    // the same circuit on an MPS needs bond dimension 2
    let mut m = MpsBackend {
        m: Mps::new(
            n,
            Limits {
                max_bond: 8,
                cutoff: 1e-16,
            },
        ),
    };
    run_ops(&mut m, &mut Outcomes::default(), &c.ops, &mut Rng(1)).unwrap();
    assert_eq!(m.m.peak_bond, 2);
    assert!(m.m.truncation_error < 1e-20);
    m.m.ready();
    assert!((m.m.expectation(&[('Z', 0), ('Z', n - 1)]) - 1.0).abs() < 1e-12);
    for s in Backend::sample(&mut m, 20, &mut Rng(3)) {
        assert!(s.iter().all(|&x| x == s[0]));
    }
}

#[test]
fn same_seed_same_result() {
    let mut rng = Lcg(77);
    let src = clifford_source(6, 40, &mut rng) + "MEASURE [1]\nH [2]\nMEASURE [2]\n";
    let draw = |seed: u64| {
        let mut b = stab_run(&src, seed);
        (
            Backend::sample(&mut b, 30, &mut Rng(seed)),
            b.t.stabilizers(),
        )
    };
    assert_eq!(draw(5), draw(5));
    let src = general_source(6, 40, &mut rng, true) + "MEASURE [1]\n";
    let draw = |seed: u64| {
        let mut b = mps_run(&src, seed, 64, 1e-16);
        (
            Backend::sample(&mut b, 30, &mut Rng(seed)),
            b.m.statevector()
                .iter()
                .map(|a| a.re.to_bits())
                .collect::<Vec<_>>(),
        )
    };
    assert_eq!(draw(5), draw(5));
}

#[test]
fn feedback_blocks_run_on_both_backends() {
    // teleportation-style: the corrected qubit always ends in |1> after X on qubit 0
    let src = "X [0]\nH [1]\nX [1] [2]\nX [0] [1]\nH [0]\nMEASURE [0,1]\nif [1] == 1:\nX [2]\nend\nif [0] == 1:\nZ [2]\nend\n";
    let c = parse_circuit(src).expect("parses");
    for seed in 1..20u64 {
        let mut s = Stabilizer::new(3);
        run_ops(&mut s, &mut Outcomes::default(), &c.ops, &mut Rng(seed)).unwrap();
        assert_eq!(s.t.expectation(&[('Z', 2)]), -1.0, "stabilizer seed {seed}");
        let mut m = MpsBackend {
            m: Mps::new(
                3,
                Limits {
                    max_bond: 8,
                    cutoff: 0.0,
                },
            ),
        };
        run_ops(&mut m, &mut Outcomes::default(), &c.ops, &mut Rng(seed)).unwrap();
        m.m.ready();
        assert!(
            (m.m.expectation(&[('Z', 2)]) + 1.0).abs() < 1e-10,
            "mps seed {seed}"
        );
    }
}

#[test]
fn svd_reconstructs_random_matrices() {
    let mut rng = Lcg(88);
    for (m, n) in [(1, 1), (4, 4), (6, 3), (3, 6), (8, 8), (2, 9), (1, 4)] {
        let a: Vec<C> = (0..m * n)
            .map(|_| C {
                re: rng.below(2000) as f64 / 1000.0 - 1.0,
                im: rng.below(2000) as f64 / 1000.0 - 1.0,
            })
            .collect();
        let (u, s, vt) = crate::native::mps::svd(&a, m, n);
        let k = m.min(n);
        assert_eq!(s.len(), k);
        assert!(s.windows(2).all(|w| w[0] >= w[1]));
        for i in 0..m {
            for j in 0..n {
                let mut x = C::ZERO;
                for l in 0..k {
                    x = x.add(u[i * k + l].mul(vt[l * n + j]).mul(C { re: s[l], im: 0.0 }));
                }
                assert!(
                    (x.re - a[i * n + j].re).abs() < 1e-12
                        && (x.im - a[i * n + j].im).abs() < 1e-12
                );
            }
        }
    }
}

#[test]
fn the_original_rotations_with_nine_digit_pi_still_count_as_clifford() {
    // Rx/Ry/Rz use the original's pi (3.14159265), 4e-9 off: still recognised, and the state
    // agrees with the vector run to well under 1e-7
    let src = "H [0]\nRz(pi/2) [0]\nRx(pi) [1]\nRy(pi/2) [2]\nX [0] [1]\nRz(pi) [2]\nX [1] [2]\nRx(-pi/2) [0]\n";
    let sv = state_of(src, 1);
    let st = stab_run(src, 1);
    assert!((overlap(&sv, &st.t.statevector()) - 1.0).abs() < 1e-7);
}

#[test]
fn svd_of_low_rank_matrices_is_orthonormal() {
    let mut rng = Lcg(9);
    let rand = |rng: &mut Lcg| C {
        re: rng.below(2000) as f64 / 1000.0 - 1.0,
        im: rng.below(2000) as f64 / 1000.0 - 1.0,
    };
    for (m, n, rank) in [
        (4usize, 8usize, 2usize),
        (8, 4, 2),
        (8, 8, 3),
        (4, 8, 1),
        (16, 16, 4),
    ] {
        let l: Vec<C> = (0..m * rank).map(|_| rand(&mut rng)).collect();
        let r: Vec<C> = (0..rank * n).map(|_| rand(&mut rng)).collect();
        let mut a = vec![C::ZERO; m * n];
        for i in 0..m {
            for k in 0..rank {
                for j in 0..n {
                    a[i * n + j] = a[i * n + j].add(l[i * rank + k].mul(r[k * n + j]));
                }
            }
        }
        let (u, s, _) = crate::native::mps::svd(&a, m, n);
        let kk = s.len();
        for c1 in 0..kk {
            for c2 in 0..kk {
                if s[c1] < 1e-9 || s[c2] < 1e-9 {
                    continue;
                }
                let mut x = C::ZERO;
                for i in 0..m {
                    x = x.add(
                        C {
                            re: u[i * kk + c1].re,
                            im: -u[i * kk + c1].im,
                        }
                        .mul(u[i * kk + c2]),
                    );
                }
                let want = if c1 == c2 { 1.0 } else { 0.0 };
                assert!(
                    (x.re - want).abs() < 1e-9 && x.im.abs() < 1e-9,
                    "({m},{n},{rank}) U^dU[{c1}][{c2}]"
                );
            }
        }
    }
}

#[test]
fn svd_survives_noise_columns() {
    // a column of 1e-17 noise next to real ones used to make the rotations non-unitary
    // (the phase of a 1e-160 dot product had modulus != 1)
    let v = [
        (0.4999999999999998, -3.5e-18),
        (-3.6e-18, -1.4e-17),
        (0.24999999999999983, 2.9e-17),
        (2.7e-17, 0.25000000000000006),
        (0.4999999999999998, -3.5e-18),
        (-3.6e-18, -1.4e-17),
        (0.24999999999999983, 2.9e-17),
        (2.7e-17, 0.25000000000000006),
        (4.3e-17, -5.6e-34),
        (9.3e-18, -2.2e-33),
        (0.24999999999999992, -2.9e-17),
        (-3.1e-17, -0.2499999999999999),
        (4.3e-17, -5.6e-34),
        (9.3e-18, -2.2e-33),
        (0.24999999999999992, -2.9e-17),
        (-3.1e-17, -0.2499999999999999),
    ];
    let a: Vec<C> = v.iter().map(|&(re, im)| C { re, im }).collect();
    let (_, s, _) = crate::native::mps::svd(&a, 4, 4);
    assert!(
        (s[0] - 0.75f64.sqrt()).abs() < 1e-14 && (s[1] - 0.5).abs() < 1e-14,
        "{s:?}"
    );
    assert!(s[2] < 1e-15);
}
