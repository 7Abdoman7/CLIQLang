//! Tests of the lowering, placement, routing and program text: each circuit is run through the
//! whole pipeline and its state compared with CLIQ's own simulator on the original.

use std::f64::consts::PI;

use super::lower::*;
use super::{Origin, Spec, config::Provider, find_spec, prepare, prepare_with};
use crate::native::route::Minimize;

/// Amplitudes of `n` qubits after the ops, from |0..0>, in CLIQ's order (qubit 0 is the most
/// significant bit of the index). Measurements do nothing.
fn simulate(ops: &[HOp], n: usize) -> Vec<Z> {
    let dim = 1usize << n;
    let mut s = vec![z(0.0, 0.0); dim];
    s[0] = z(1.0, 0.0);
    let bit = |q: usize| 1usize << (n - 1 - q);
    for op in ops {
        match op {
            HOp::G1(q, m) => {
                let b = bit(*q);
                for i in 0..dim {
                    if i & b == 0 {
                        let (a0, a1) = (s[i], s[i | b]);
                        s[i] = m[0][0].mul(a0).add(m[0][1].mul(a1));
                        s[i | b] = m[1][0].mul(a0).add(m[1][1].mul(a1));
                    }
                }
            }
            HOp::Cx(c, t) => {
                let (bc, bt) = (bit(*c), bit(*t));
                for i in 0..dim {
                    if i & bc != 0 && i & bt == 0 {
                        s.swap(i, i | bt);
                    }
                }
            }
            HOp::Cz(c, t) => {
                let (bc, bt) = (bit(*c), bit(*t));
                for (i, a) in s.iter_mut().enumerate() {
                    if i & bc != 0 && i & bt != 0 {
                        *a = a.scale(-1.0);
                    }
                }
            }
            HOp::Measure(..) => {}
        }
    }
    s
}

fn same_state(a: &[Z], b: &[Z]) -> bool {
    assert_eq!(a.len(), b.len());
    let k = (0..a.len())
        .max_by(|&x, &y| a[x].mag2().partial_cmp(&a[y].mag2()).unwrap())
        .unwrap();
    if a[k].mag2() < 1e-12 || b[k].mag2() < 1e-12 {
        return false;
    }
    // phase taking b to a
    let ph = a[k].mul(b[k].conj()).scale(1.0 / b[k].mag2());
    a.iter().zip(b).all(|(x, y)| {
        let e = ph.mul(*y);
        (e.re - x.re).abs() < 1e-7 && (e.im - x.im).abs() < 1e-7
    })
}

fn reference(src: &str) -> (Vec<Z>, usize) {
    let run = crate::api::simulate(src, 1, None, &[], false).expect("circuit runs");
    (
        run.statevector.iter().map(|&(re, im)| z(re, im)).collect(),
        run.qubits,
    )
}

fn circuit(src: &str) -> super::super::Circuit {
    super::super::api::parse(src).expect("circuit parses").0
}

/// The state of the circuit's `n` logical qubits read from the placed ops on `phys` qubits:
/// logical qubit `measured[j]` sits where `Measure(_, j)` reads.
fn unplace(state: &[Z], n_log: usize, phys: usize, ops: &[HOp], measured: &[usize]) -> Vec<Z> {
    let mut at = vec![usize::MAX; n_log];
    for op in ops {
        if let HOp::Measure(p, bit) = op {
            at[measured[*bit]] = *p;
        }
    }
    let mut out = vec![z(0.0, 0.0); 1 << n_log];
    for (l_idx, slot) in out.iter_mut().enumerate() {
        // physical index: logical qubit q (MSB first) goes to the physical qubit at[q]
        let mut p_idx = 0usize;
        for q in 0..n_log {
            if (l_idx >> (n_log - 1 - q)) & 1 == 1 {
                p_idx |= 1 << (phys - 1 - at[q]);
            }
        }
        *slot = state[p_idx];
    }
    out
}

const CIRCUITS: &[&str] = &[
    "H [0]\nX [0] [1]",
    "H [0]\nH [1]\nX [0,1] [2]",
    "H [0]\nH [1]\nRy(0.7) [0,1] [2]",
    "H [0]\nH [1]\nH [2]\nX [0,1,2] [3]",
    "H [0]\nH [1]\nH [2]\nRx(1.1) [0,1,2] [3]",
    "H [0]\nRy(0.3) [1]\nSWAP [] [0,2]",
    "H [0]\nH [1]\nRy(0.5) [2]\nSWAP [0] [1,2]",
    "H [0]\nH [1]\nRXX(0.4) [] [0,1]",
    "H [0]\nH [1]\nRYY(0.9) [] [0,1]",
    "H [0]\nH [1]\nRZZ(1.3) [] [0,1]",
    "H [0]\nRy(0.4) [1]\nISWAP [] [0,1]",
    "H [0]\nH [1]\nSX [0] [1]",
    "H [0]\nH [1]\nZ [0] [1]",
    "H [0]\nH [1]\nY [0] [1]",
    "H [0]\nH [1]\nS [0] [1]",
    "U3(0.4,0.5,0.6) [0]\nH [1]\nU3(0.1,0.2,0.3) [1] [0]",
    "H [0]\nH [1]\nRz(0.8) [0] [1]\nP(0.6) [1] [0]",
    "T [0]\nH [0]\nS [0]\nRx(2.2) [0]\nRy(-1.4) [0]\nRz(0.1) [0]",
    "H [0]\nH [1]\nH [2]\nX [0] [1]\nX [1] [2]\nT [2]\nX [1] [2]\nX [0] [1]\nH [0]",
    "MATRIX: Half = [1/sqrt(2) 1/sqrt(2), 1/sqrt(2) -1/sqrt(2)]\nHalf [0]\nX [0] [1]",
    "H [0]\nH [1]\nPh(0.7) [0] [1]",
    "Ry(pi/3) [0]\nH [1]\nX [1] [2]\nX [0] [1]\nH [0]\nSWAP [] [0,2]",
];

fn lowered_ops(src: &str) -> (Lowered, super::super::Circuit) {
    let c = circuit(src);
    (lower(&c).expect("lowers"), c)
}

#[test]
fn lowering_keeps_the_state() {
    for src in CIRCUITS {
        let (want, n) = reference(src);
        let (l, _) = lowered_ops(src);
        let got = simulate(&l.ops, n);
        assert!(same_state(&want, &got), "lowered state differs for:\n{src}");
        let merged = merge(&l.ops);
        let got = simulate(&merged, n);
        assert!(same_state(&want, &got), "merged state differs for:\n{src}");
    }
}

#[test]
fn the_ibm_pipeline_keeps_the_state_on_a_line() {
    for src in CIRCUITS {
        let (want, n) = reference(src);
        let (l, _) = lowered_ops(src);
        let merged = merge(&l.ops);
        let phys = n + 2;
        let line: Vec<(usize, usize)> = (0..phys - 1).map(|i| (i, i + 1)).collect();
        let g = Graph::new(phys, &line);
        let (placed, pl) = place(&merged, n, &g, None).expect("places");
        // every CNOT is on a coupled pair
        for op in &placed {
            if let HOp::Cx(a, b) = op {
                assert!(g.linked(*a, *b), "CX {a},{b} not coupled for:\n{src}");
            }
        }
        let native = merge(&cx_to_cz(&placed));
        let got = simulate(&native, phys);
        let back = unplace(&got, n, phys, &native, &l.measured);
        assert!(
            same_state(&want, &back),
            "state differs after placing ({} swaps) for:\n{src}",
            pl.swaps
        );
        // and the program text uses only the native gates
        let text = write_qasm(&native, &Target::Physical, Dialect::Std, l.measured.len());
        for line in text.lines().filter(|l| l.contains('$')) {
            let name = line.split([' ', '(']).next().unwrap();
            assert!(
                ["rz", "sx", "x", "cz"].contains(&name) || line.contains("measure"),
                "{line}"
            );
        }
    }
}

#[test]
fn the_logical_pipeline_keeps_the_state() {
    for src in CIRCUITS {
        let (want, n) = reference(src);
        let (l, _) = lowered_ops(src);
        let merged = merge(&l.ops);
        let got = simulate(&merged, n);
        assert!(same_state(&want, &got), "{src}");
        let text = write_qasm(
            &merged,
            &Target::Logical { n },
            Dialect::Std,
            l.measured.len(),
        );
        for line in text.lines().skip(3) {
            let name = line.split([' ', '(']).next().unwrap();
            assert!(
                [
                    "h", "x", "y", "z", "s", "sdg", "t", "tdg", "sx", "rx", "ry", "rz", "cx", "cz",
                    "c", "bit[3]"
                ]
                .contains(&name)
                    || line.starts_with("bit")
                    || line.starts_with("c["),
                "unexpected gate in: {line}"
            );
        }
    }
}

#[test]
fn explicit_layouts_are_used_and_checked() {
    let (l, _) = lowered_ops("H [0]\nX [0] [1]");
    let m = merge(&l.ops);
    let g = Graph::new(6, &[(0, 1), (1, 2), (2, 3), (3, 4), (4, 5)]);
    let (placed, pl) = place(&m, 2, &g, Some(&[4, 5])).unwrap();
    assert_eq!(pl.how, "explicit layout");
    assert_eq!(pl.swaps, 0);
    assert!(placed.iter().any(|o| matches!(o, HOp::Cx(4, 5))));
    assert!(place(&m, 2, &g, Some(&[4])).is_err());
    assert!(place(&m, 2, &g, Some(&[4, 4])).is_err());
    assert!(place(&m, 2, &g, Some(&[4, 9])).is_err());
    // not coupled: a swap is routed
    let (_, pl) = place(&m, 2, &g, Some(&[0, 3])).unwrap();
    assert_eq!(pl.swaps, 2);
}

#[test]
fn a_chain_fits_a_line_with_no_swaps_and_a_triangle_does_not() {
    let g = Graph::new(5, &[(0, 1), (1, 2), (2, 3), (3, 4)]);
    let (chain, _) = lowered_ops("H [0]\nX [0] [1]\nX [1] [2]\nX [2] [3]");
    let (_, pl) = place(&merge(&chain.ops), 4, &g, None).unwrap();
    assert_eq!(pl.swaps, 0);
    assert_eq!(pl.how, "found an exact fit");
    let (tri, _) = lowered_ops("H [0]\nX [0] [1]\nX [1] [2]\nX [0] [2]");
    let (_, pl) = place(&merge(&tri.ops), 3, &g, None).unwrap();
    assert!(pl.swaps >= 1);
    assert_eq!(pl.how, "greedy placement with swaps");
}

#[test]
fn too_many_qubits_for_the_device_is_an_error() {
    let g = Graph::new(2, &[(0, 1)]);
    let (l, _) = lowered_ops("H [0]\nX [0] [1]\nX [1] [2]");
    assert!(
        place(&merge(&l.ops), 3, &g, None)
            .unwrap_err()
            .contains("3 qubits")
    );
}

#[test]
fn a_disconnected_device_cannot_route() {
    let g = Graph::new(4, &[(0, 1), (2, 3)]);
    let (l, _) = lowered_ops("H [0]\nX [0] [1]\nX [1] [2]\nX [0] [2]");
    let r = place(&merge(&l.ops), 3, &g, Some(&[0, 1, 2]));
    assert!(r.is_err());
}

fn rand_unitary(k: u64) -> M {
    let f = |x: u64| ((x.wrapping_mul(2654435761) % 10_000) as f64) / 10_000.0 * 2.0 * PI - PI;
    let g = (f(k) / 3.0).abs();
    let mut m = u3(f(k + 1), f(k + 2), f(k + 3));
    let ph = cis(g);
    for row in &mut m {
        for e in row.iter_mut() {
            *e = e.mul(ph);
        }
    }
    m
}

fn product(seq: &[Named]) -> M {
    let mut m = eye();
    for (name, p) in seq {
        let g = named(name, p).unwrap_or_else(|| panic!("no matrix for {name}"));
        m = mm(&g, &m);
    }
    m
}

#[test]
fn one_qubit_gates_become_native_gates() {
    let mut cases: Vec<M> = (0..200).map(rand_unitary).collect();
    cases.extend([
        eye(),
        hadamard(),
        pauli_x(),
        pauli_z(),
        rz(0.3),
        ry(PI),
        ry(PI / 2.0),
        rx(PI / 2.0),
        rx(PI),
        u3(PI / 2.0, 0.4, 1.1),
        u3(PI, 0.4, 1.1),
        phase(PI / 4.0),
        phase(-PI / 2.0),
        rx(1.0),
        ry(0.5),
        named("sx", &[]).unwrap(),
        named("sxdg", &[]).unwrap(),
        named("y", &[]).unwrap(),
    ]);
    for (i, m) in cases.iter().enumerate() {
        let isa = as_isa(m);
        assert!(
            isa.iter().all(|(n, _)| ["rz", "sx", "x"].contains(n)),
            "case {i}: {isa:?}"
        );
        assert!(
            same_up_to_phase(&product(&isa), m),
            "isa differs, case {i}: {isa:?}"
        );
        let named_seq = as_named(m);
        assert!(
            same_up_to_phase(&product(&named_seq), m),
            "names differ, case {i}: {named_seq:?}"
        );
    }
}

#[test]
fn common_gates_get_their_names() {
    let n = |m: M| as_named(&m).iter().map(|(n, _)| *n).collect::<Vec<_>>();
    assert_eq!(n(hadamard()), vec!["h"]);
    assert_eq!(n(pauli_x()), vec!["x"]);
    assert_eq!(n(phase(PI / 2.0)), vec!["s"]);
    assert_eq!(n(phase(-PI / 4.0)), vec!["tdg"]);
    assert_eq!(n(eye()), Vec::<&str>::new());
    assert_eq!(n(rz(0.3)), vec!["rz"]);
    assert_eq!(n(rx(0.3)), vec!["rx"]);
    assert_eq!(n(ry(0.3)), vec!["ry"]);
    assert_eq!(n(named("sx", &[]).unwrap()), vec!["sx"]);
}

#[test]
fn square_roots_square_back() {
    for k in 0..100 {
        let m = rand_unitary(k);
        let v = sqrt_unitary(&m);
        let vv = mm(&v, &v);
        for i in 0..2 {
            for j in 0..2 {
                assert!(
                    (vv[i][j].re - m[i][j].re).abs() < 1e-8
                        && (vv[i][j].im - m[i][j].im).abs() < 1e-8,
                    "k={k}"
                );
            }
        }
    }
    for m in [eye(), pauli_x(), pauli_z(), hadamard(), phase(PI)] {
        let v = sqrt_unitary(&m);
        let vv = mm(&v, &v);
        for i in 0..2 {
            for j in 0..2 {
                assert!(
                    (vv[i][j].re - m[i][j].re).abs() < 1e-8
                        && (vv[i][j].im - m[i][j].im).abs() < 1e-8
                );
            }
        }
    }
}

#[test]
fn what_cannot_run_is_reported_with_its_line() {
    let c = circuit("H [0]\nMEASURE [0]\nif [0] == 1:\n    X [1]\nendif");
    let e = lower(&c).err().expect("refused");
    assert!(e.iter().any(|m| m.contains("classical feedback")), "{e:?}");
    let c = circuit("H [0]\nMEASURE [0]\nMEASURE [0]");
    let e = lower(&c).err().expect("refused");
    assert!(e[0].contains("measured more than once"), "{e:?}");
}

#[test]
fn a_circuit_without_measure_measures_everything() {
    let (l, _) = lowered_ops("H [0]\nX [0] [1]");
    assert!(l.implicit);
    assert_eq!(l.measured, vec![0, 1]);
    let (l, _) = lowered_ops("H [0]\nX [0] [1]\nMEASURE [1]");
    assert!(!l.implicit);
    assert_eq!(l.measured, vec![1]);
}

#[test]
fn mid_circuit_measurement_and_noise_warn() {
    let (l, _) = lowered_ops("H [0]\nMEASURE [0]\nX [0]");
    assert!(l.warnings.iter().any(|w| w.contains("mid-circuit")));
    let (l, _) = lowered_ops("NOISE BITFLIP = 0.1\nH [0]");
    assert!(
        l.warnings.iter().any(|w| w.contains("NOISE")),
        "{:?}",
        l.warnings
    );
}

fn spec(provider: Provider, qubits: Option<usize>) -> Spec {
    Spec {
        provider,
        name: "dev".into(),
        qubits,
        edges: None,
        cz: true,
        basis: Vec::new(),
        max_shots: Some(1000),
        simulator: false,
        origin: Origin::Catalog,
    }
}

#[test]
fn preparing_checks_qubits_and_shots() {
    let c = circuit("H [0]\nX [0] [1]\nX [1] [2]");
    let p = prepare(
        &c,
        Provider::Ionq,
        "dev",
        &spec(Provider::Ionq, Some(2)),
        5000,
        None,
    );
    assert!(!p.ok());
    assert!(
        p.errors.iter().any(|e| e.contains("5000 shots")),
        "{:?}",
        p.errors
    );
    assert!(
        p.errors
            .iter()
            .any(|e| e.contains("3 qubits and dev has 2")),
        "{:?}",
        p.errors
    );
    let p = prepare(
        &c,
        Provider::Ionq,
        "dev",
        &spec(Provider::Ionq, Some(5)),
        100,
        None,
    );
    assert!(p.ok(), "{:?}", p.errors);
    assert!(p.qasm.contains("qubit[3] q;"));
    assert!(p.qasm.contains("c[2] = measure q[2];"));
    let p = prepare(
        &c,
        Provider::Ionq,
        "dev",
        &spec(Provider::Ionq, Some(5)),
        0,
        None,
    );
    assert!(p.errors.iter().any(|e| e.contains("at least 1")));
}

#[test]
fn braket_programs_use_braket_spellings() {
    let c = circuit("H [0]\nX [0] [1]\nS [1]\nMEASURE [1]\nMEASURE [0]");
    let p = prepare(
        &c,
        Provider::Braket,
        "arn:x",
        &spec(Provider::Braket, Some(34)),
        10,
        None,
    );
    assert!(p.ok(), "{:?}", p.errors);
    assert!(p.qasm.starts_with("OPENQASM 3;\n"));
    assert!(p.qasm.contains("cnot q[0], q[1];"), "{}", p.qasm);
    assert!(
        p.qasm.contains("measure q[0];\nmeasure q[1];"),
        "{}",
        p.qasm
    );
    assert!(!p.qasm.contains("include"));
    assert_eq!(p.measured, vec![0, 1]);
}

#[test]
fn ibm_programs_are_physical_and_native() {
    let c = circuit("H [0]\nX [0] [1]");
    let mut s = spec(Provider::Ibm, Some(4));
    s.edges = Some(vec![(0, 1), (1, 0), (1, 2), (2, 1), (2, 3), (3, 2)]);
    let p = prepare(&c, Provider::Ibm, "ibm_x", &s, 100, Some(&[2, 3]));
    assert!(p.ok(), "{:?}", p.errors);
    assert!(p.qasm.contains("cz $2, $3;"), "{}", p.qasm);
    assert!(p.qasm.contains("c[0] = measure $2;"), "{}", p.qasm);
    assert!(!p.qasm.contains("qubit["));
    assert_eq!(p.swaps, 0);
}

#[test]
fn unknown_devices_are_still_checked_against_the_circuit() {
    let c = circuit("H [0]\nX [0] [1]");
    let p = prepare(
        &c,
        Provider::Ibm,
        "ibm_new",
        &spec(Provider::Ibm, None),
        10,
        None,
    );
    assert!(p.ok(), "{:?}", p.errors);
    assert!(p.notes.iter().any(|n| n.contains("nothing is known")));
}

#[test]
fn devices_are_told_from_their_names() {
    use super::parse_device;
    assert_eq!(
        parse_device("ibm:ibm_fez").unwrap(),
        (Provider::Ibm, "ibm_fez".into())
    );
    assert_eq!(parse_device("ibm_fez").unwrap().0, Provider::Ibm);
    assert_eq!(
        parse_device("hardware:ionq:qpu.forte-1").unwrap(),
        (Provider::Ionq, "qpu.forte-1".into())
    );
    assert_eq!(parse_device("qpu.forte-1").unwrap().0, Provider::Ionq);
    assert_eq!(parse_device("braket:sv1").unwrap().1, "sv1");
    assert_eq!(
        parse_device("arn:aws:braket:::device/quantum-simulator/amazon/sv1")
            .unwrap()
            .0,
        Provider::Braket
    );
    assert_eq!(
        parse_device("braket:arn:aws:braket:us-east-1::device/qpu/ionq/Forte-1")
            .unwrap()
            .1,
        "arn:aws:braket:us-east-1::device/qpu/ionq/Forte-1"
    );
    assert!(parse_device("mystery").is_err());
}

#[test]
fn durations_read_naturally() {
    use super::fmt_duration;
    assert_eq!(fmt_duration(0.25), "250 ms");
    assert_eq!(fmt_duration(12.0), "12.0 s");
    assert_eq!(fmt_duration(300.0), "5.0 min");
    assert_eq!(fmt_duration(7200.0), "2.0 h");
}

#[test]
fn angles_print_as_pi_fractions_when_exact() {
    assert_eq!(angle_text(PI / 2.0), "pi/2");
    assert_eq!(angle_text(-PI / 4.0), "-pi/4");
    assert_eq!(angle_text(3.0 * PI / 4.0), "3*pi/4");
    assert_eq!(angle_text(0.3), "0.3");
}

fn angle_text(a: f64) -> String {
    angle(a)
}

// ---- the commands called from a program (the Python package) ------------------------------------

#[test]
fn captured_commands_return_their_output_and_never_use_colour() {
    let dir = std::env::temp_dir().join(format!("cliq-capture-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("bell.cliq");
    std::fs::write(&file, "H [0]\nX [0] [1]\n").unwrap();
    let f = file.to_string_lossy().into_owned();
    let args = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    let r = crate::api::hardware(&args(&["stats", &f, "--json"]), "").unwrap();
    assert!(
        r.ok && r.stdout.contains("\"qubits\":2") && r.stderr.is_empty(),
        "{}",
        r.stdout
    );
    let r = crate::api::hardware(&args(&["explain", &f]), "").unwrap();
    assert!(r.ok && !r.stdout.contains('\u{1b}'), "{}", r.stdout);
    let r = crate::api::hardware(&args(&["stats", "/no/such/file.cliq"]), "").unwrap();
    assert!(!r.ok && r.stderr.contains("Error:"), "{}", r.stderr);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_captured_run_is_refused_without_yes_even_on_the_free_simulator() {
    let dir = std::env::temp_dir().join(format!("cliq-capture-run-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("bell.cliq");
    std::fs::write(&file, "H [0]\nX [0] [1]\n").unwrap();
    // an unreachable provider: if the refusal failed, the submit would fail instead of refusing
    let args: Vec<String> = ["run", &file.to_string_lossy(), "--device", "ionq:simulator"]
        .iter()
        .map(|s| s.to_string())
        .collect();
    let r = crate::api::hardware(&args, "").unwrap();
    assert!(!r.ok);
    assert!(
        r.stderr.contains("without confirmation") || r.stderr.contains("IONQ_API_KEY"),
        "{}",
        r.stderr
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn only_hardware_commands_run_through_the_program_interface() {
    assert!(crate::api::hardware(&["rm".to_string()], "").is_err());
    assert!(crate::api::hardware(&[], "").is_err());
    assert!(crate::api::hardware(&["hardware".to_string()], "").is_err());
}

#[test]
fn a_cnot_next_to_a_swap_cancels_and_the_state_is_kept() {
    let line = Graph::new(4, &[(0, 1), (1, 2), (2, 3)]);
    // the second CNOT needs a SWAP on the pair of the first
    let (l, _) = lowered_ops("H [0]\nX [0] [1]\nX [0] [2]");
    let (placed, pl) = place(&merge(&l.ops), 3, &line, Some(&[0, 1, 2])).unwrap();
    assert_eq!(pl.swaps, 1);
    let cx = placed.iter().filter(|o| matches!(o, HOp::Cx(..))).count();
    assert_eq!(cx, 3, "{placed:?}");
    for src in CIRCUITS {
        let (want, n) = reference(src);
        let (l, _) = lowered_ops(src);
        let merged = merge(&l.ops);
        let layout: Vec<usize> = (0..n).map(|q| (q * 3) % 4).collect();
        let (placed, _) = place(&merged, n, &line, Some(&layout)).unwrap();
        let native = merge(&cx_to_cz(&placed));
        let back = unplace(&simulate(&native, 4), n, 4, &native, &l.measured);
        assert!(same_state(&want, &back), "{src}");
    }
}

#[test]
fn depth_mode_is_never_deeper_as_sent() {
    let mut seed = 3u64;
    let mut pick = move |n: u64| {
        seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
        ((seed >> 33) % n) as usize
    };
    let mut sources = vec![
        "X [1] [2]\nX [3] [1]\nX [1] [0]\nX [1] [3]\nX [0] [1]\nX [1] [0]\nX [0] [1]\nX [1] [0]\nX [2] [3]".to_string(),
    ];
    for _ in 0..30 {
        let gates: Vec<String> = (0..10)
            .map(|_| {
                let a = pick(5);
                format!("X [{a}] [{}]", (a + 1 + pick(4)) % 5)
            })
            .collect();
        sources.push(gates.join("\n"));
    }
    let torino = find_spec(Provider::Ibm, "ibm_torino", false);
    for src in &sources {
        let c = circuit(src);
        let depth = |minimize| {
            let p = prepare_with(&c, Provider::Ibm, "ibm_torino", &torino, 1, None, minimize);
            assert!(p.ok(), "{:?}", p.errors);
            p.after.depth
        };
        let (swaps, depth) = (depth(Minimize::Swaps), depth(Minimize::Depth));
        assert!(depth <= swaps, "{depth} > {swaps}\n{src}");
    }
}
