use super::*;
use crate::native::parse_circuit;

fn placed(src: &str) -> Circuit {
    let c = parse_circuit(src).expect("parses");
    route::with_swap_noise(c, &route::Ask::default()).expect("placed")
}

fn t1_of(circuit: &Circuit, q: usize, step: u32) -> f64 {
    circuit.relaxation(q, step).expect("relaxes").0
}

#[test]
fn two_qubit_gate_counts() {
    let (o, z) = (C::ONE, C::ZERO);
    let m = C { re: -1.0, im: 0.0 };
    let i = C { re: 0.0, im: 1.0 };
    let cz: M4 = [[o, z, z, z], [z, o, z, z], [z, z, o, z], [z, z, z, m]];
    let cx: M4 = [[o, z, z, z], [z, o, z, z], [z, z, z, o], [z, z, o, z]];
    let swap: M4 = [[o, z, z, z], [z, z, o, z], [z, o, z, z], [z, z, z, o]];
    let iswap: M4 = [[o, z, z, z], [z, z, i, z], [z, i, z, z], [z, z, z, o]];
    // a controlled phase other than a half turn
    let cp: M4 = [[o, z, z, z], [z, o, z, z], [z, z, o, z], [z, z, z, i]];
    let one: M4 = [[o, z, z, z], [z, o, z, z], [z, z, o, z], [z, z, z, o]];
    for (u, want) in [(one, 0), (cz, 1), (cx, 1), (iswap, 2), (cp, 2), (swap, 3)] {
        assert_eq!(two_qubit_gates(&u), want);
    }
}

#[test]
fn depolarizing_is_what_relaxation_does_not_explain() {
    // without relaxation, an average error e of one qubit is a Pauli with chance 1.5 e, and of
    // two qubits with 1.25 e
    let still = (f64::INFINITY, f64::INFINITY);
    assert!((pauli_chance(0.002, 32.0, &[still]) - 0.003).abs() < 1e-12);
    assert!((pauli_chance(0.008, 68.0, &[still, still]) - 0.01).abs() < 1e-12);
    // an error below what relaxation alone costs leaves nothing to add
    assert_eq!(pauli_chance(1e-9, 1000.0, &[(1e5, 1e5)]), 0.0);
}

#[test]
fn the_rates_follow_a_qubit_through_swaps() {
    // 0 and 3 are brought together; q0 is read at the end where the SWAPs left it
    let c = placed("NOISE FROM ibm_fez\nMAP 0->0, 1->1, 2->2, 3->3\nX [0] [3]\n");
    let cal = calibration::load("ibm_fez").unwrap().0;
    let on = route::resolve(&c, &route::Ask::default()).unwrap().unwrap();
    let mut at = on.at.clone();
    let mut swaps = 0;
    for op in c.ops.iter().filter(|o| o.gate == route::ROUTE) {
        let (x, y) = op.targets_raw.split_once('-').unwrap();
        let (x, y): (usize, usize) = (x.parse().unwrap(), y.parse().unwrap());
        for p in &mut at {
            *p = if *p == x {
                y
            } else if *p == y {
                x
            } else {
                *p
            };
        }
        swaps += 1;
    }
    assert!(swaps > 0);
    for (q, &p) in at.iter().enumerate() {
        assert_eq!(
            t1_of(&c, q, 0),
            cal.qubits[p].t1_us.unwrap() * 1e3,
            "qubit {q}"
        );
    }
}

#[test]
fn swaps_undone_on_one_way_out_of_a_block_leave_the_other_where_it_was() {
    let c = placed(
        "NOISE FROM ibm_fez\nMAP 0->0, 1->1, 2->2, 3->3\nMEASURE [1]\nfor [2]:\nif [1] == 1:\nX [0] [3]\nbreak\nend\nX [0] [3]\nend\nI [] [0]\n",
    );
    let cal = calibration::load("ibm_fez").unwrap().0;
    // every SWAP of a loop with a break is undone, so the qubits end where they started
    for q in 0..4 {
        assert_eq!(
            t1_of(&c, q, 0),
            cal.qubits[q].t1_us.unwrap() * 1e3,
            "qubit {q}"
        );
    }
}
