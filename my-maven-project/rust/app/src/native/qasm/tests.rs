use super::super::{Outcomes, Rng, State, parse_circuit, run_plain};
use super::{export, to_cliq};

/// The final state of a CLIQ source with no measurements.
fn amps(cliq: &str) -> Vec<(f64, f64)> {
    let c = parse_circuit(cliq).unwrap_or_else(|| panic!("CLIQ did not parse:\n{cliq}"));
    let mut st = State::zero(c.qubits);
    let mut meas = Outcomes::default();
    run_plain(&mut st, &mut meas, &c.ops, &mut Rng(1));
    st.amps.iter().map(|a| (a.re, a.im)).collect()
}

fn import(qasm: &str) -> String {
    to_cliq(qasm).unwrap_or_else(|e| panic!("import failed: {e}\n{qasm}"))
}

fn export_of(cliq: &str, v3: bool) -> String {
    let c = parse_circuit(cliq).unwrap_or_else(|| panic!("CLIQ did not parse:\n{cliq}"));
    export(&c, v3)
        .unwrap_or_else(|e| panic!("export failed: {e}\n{cliq}"))
        .0
}

fn assert_same(a: &[(f64, f64)], b: &[(f64, f64)], what: &str) {
    assert_eq!(a.len(), b.len(), "{what}: sizes");
    for (i, (x, y)) in a.iter().zip(b).enumerate() {
        assert!(
            (x.0 - y.0).abs() < 1e-12 && (x.1 - y.1).abs() < 1e-12,
            "{what}: amplitude {i} is {x:?}, expected {y:?}"
        );
    }
}

fn import_err(qasm: &str) -> String {
    match to_cliq(qasm) {
        Ok(c) => panic!("expected an error, got:\n{c}"),
        Err(e) => e,
    }
}

/// Qiskit 2.3.0: `qiskit.qasm2.dumps(qc)` of a circuit over many standard gates, and
/// `Statevector(qc).data` (little-endian: index bit k is qubit k).
const QISKIT_QASM: &str = r#"OPENQASM 2.0;
include "qelib1.inc";
gate iswap q0,q1 { s q0; s q1; h q0; cx q0,q1; cx q1,q0; h q1; }
gate ryy(param0) q0,q1 { sxdg q0; sxdg q1; cx q0,q1; rz(param0) q1; cx q0,q1; sx q0; sx q1; }
qreg q[3];
h q[0];
u(0.3,1.1,-0.7) q[1];
cx q[0],q[2];
sxdg q[2];
cp(0.9) q[1],q[2];
iswap q[0],q[1];
rzz(0.4) q[1],q[2];
ccx q[0],q[1],q[2];
cu(0.5,0.6,0.7,0.8) q[2],q[0];
tdg q[1];
ryy(-1.3) q[0],q[2];
cswap q[1],q[0],q[2];
sx q[0];
"#;

const QISKIT_STATE: [(f64, f64); 8] = [
    (0.14655165239199242, 0.1241233186248148),
    (-0.15489728988676332, -0.4526588917131063),
    (0.07554526798375352, 0.15848516428935444),
    (0.2223826458982011, 0.49720369695290356),
    (-0.4276202168069315, 0.20965025102565077),
    (0.020610434227774227, 0.08358052833857031),
    (0.021467239526724538, 0.011988003931503816),
    (0.1493156194598223, 0.3867946469372212),
];

/// Qiskit's index order to CLIQ's (qubit 0 most significant).
fn from_qiskit(v: &[(f64, f64)], n: usize) -> Vec<(f64, f64)> {
    let mut out = vec![(0.0, 0.0); v.len()];
    for (i, &a) in v.iter().enumerate() {
        out[i.reverse_bits() >> (usize::BITS as usize - n)] = a;
    }
    out
}

#[test]
fn qiskit_circuit_gives_qiskits_state() {
    let cliq = import(QISKIT_QASM);
    assert_same(&amps(&cliq), &from_qiskit(&QISKIT_STATE, 3), "import");
    // and through CLIQ's own export, both versions
    for v3 in [false, true] {
        let back = import(&export_of(&cliq, v3));
        assert_same(&amps(&back), &from_qiskit(&QISKIT_STATE, 3), "re-import");
    }
}

/// QASM -> CLIQ -> QASM -> CLIQ -> QASM: the state is kept, and the second pass writes the
/// same text as the first.
fn round_trip(qasm: &str, versions: &[bool]) {
    let cliq1 = import(qasm);
    let state = amps(&cliq1);
    for &v3 in versions {
        let q1 = export_of(&cliq1, v3);
        let cliq2 = import(&q1);
        assert_same(&amps(&cliq2), &state, &format!("v3={v3}:\n{q1}"));
        let q2 = export_of(&cliq2, v3);
        assert_eq!(q1, q2, "export is not stable (v3={v3})");
        let body = |s: &str| s.lines().skip(1).collect::<Vec<_>>().join("\n");
        assert_eq!(body(&cliq2), body(&import(&q2)), "import is not stable");
    }
}

#[test]
fn round_trips_keep_the_state() {
    round_trip(
        "OPENQASM 2.0; include \"qelib1.inc\"; qreg q[3];
         h q[0]; cx q[0],q[1]; ccx q[0],q[1],q[2]; rx(pi/3) q[2]; ry(-0.25) q[1];
         rz(2*pi/5) q[0]; u3(0.1,0.2,0.3) q[1]; u2(pi/4,-pi) q[2]; u1(0.7) q[0];
         s q[0]; sdg q[1]; t q[2]; tdg q[0]; sx q[1]; sxdg q[2]; id q[0];
         cp(pi/8) q[0],q[2]; crx(0.3) q[2],q[0]; cry(0.4) q[1],q[2]; crz(0.5) q[0],q[1];
         cu3(0.1,0.2,0.3) q[2],q[1]; csx q[0],q[1]; cy q[1],q[0]; cz q[2],q[0]; ch q[0],q[2];
         swap q[0],q[2]; cswap q[1],q[0],q[2]; rxx(0.3) q[0],q[1]; rzz(0.6) q[1],q[2];",
        &[false, true],
    );
    round_trip(
        "OPENQASM 3.0; include \"stdgates.inc\"; qubit[4] q;
         h q; ctrl(2) @ h q[0], q[1], q[3]; negctrl @ x q[2], q[3]; inv @ t q[1];
         ctrl @ iswap q[3], q[0], q[1]; ryy(0.8) q[2], q[0]; inv @ iswap q[1], q[2];
         ctrl @ gphase(0.4) q[2]; gphase(-0.1); pow(2) @ s q[0];
         ctrl(3) @ rx(0.2) q[0], q[1], q[2], q[3];",
        // multi-controlled h, iswap, ... have no OpenQASM 2 gate
        &[true],
    );
}

#[test]
fn round_trips_with_measurements_and_conditions() {
    let q = "OPENQASM 3.0; include \"stdgates.inc\"; qubit[3] q; bit[3] c;
             h q[0]; c[0] = measure q[0];
             if (c[0] == 1) { x q[1]; } else { h q[2]; }
             c[1] = measure q[1];
             if (c[0] && !c[1]) z q[2];
             while (c[1] == 0) { h q[1]; c[1] = measure q[1]; }";
    let cliq = import(q);
    assert!(cliq.contains("if [0] == 1:"), "{cliq}");
    assert!(cliq.contains("if [0] != 1:"), "{cliq}");
    assert!(cliq.contains("if [0] == 1 and [1] != 1:"), "{cliq}");
    assert!(cliq.contains("while [1] == 0:"), "{cliq}");
    let q3 = export_of(&cliq, true);
    assert_eq!(q3, export_of(&import(&q3), true));
    // OpenQASM 2 has no while
    let c = parse_circuit(&cliq).unwrap();
    assert!(export(&c, false).unwrap_err().contains("needs OpenQASM 3"));
    // a simple condition does go to OpenQASM 2, with one register per qubit
    let simple = import(
        "OPENQASM 2.0; include \"qelib1.inc\"; qreg q[2]; creg c[2];
         h q[0]; measure q[0] -> c[0]; if(c==1) x q[1]; measure q[1] -> c[1];",
    );
    let q2 = export_of(&simple, false);
    assert!(
        q2.contains("creg c0[1];") && q2.contains("if(c0==1) x q[1];"),
        "{q2}"
    );
    assert_eq!(q2, export_of(&import(&q2), false));
}

#[test]
fn qasm2_register_conditions_read_every_bit() {
    let cliq = import(
        "OPENQASM 2.0; include \"qelib1.inc\"; qreg q[3]; creg c[2];
         measure q[0] -> c[0]; measure q[1] -> c[1]; if(c==2) x q[2];",
    );
    assert!(cliq.contains("if [0] == 0 and [1] == 1:"), "{cliq}");
    // a bit never written is 0: `c == 1` with c[1] unwritten reads only c[0]
    let cliq = import(
        "OPENQASM 2.0; qreg q[2]; creg c[2]; measure q[0] -> c[0]; if(c==1) U(pi,0,pi) q[1];",
    );
    assert!(cliq.contains("if [0] == 1:"), "{cliq}");
    // and `c == 2` can then never hold: the gate is dropped
    let cliq = import(
        "OPENQASM 2.0; qreg q[2]; creg c[2]; measure q[0] -> c[0]; if(c==2) U(pi,0,pi) q[1];",
    );
    assert!(!cliq.contains("if"), "{cliq}");
}

#[test]
fn imported_qubits_keep_their_declared_count() {
    let cliq = import("OPENQASM 2.0; qreg a[2]; qreg b[3]; U(pi,0,pi) a[1];");
    assert!(cliq.contains("# qubits: a = 0..1, b = 2..4"), "{cliq}");
    assert_eq!(parse_circuit(&cliq).unwrap().qubits, 5);
    // broadcast over a register
    let cliq = import("OPENQASM 2.0; include \"qelib1.inc\"; qreg a[2]; qreg b[2]; cx a, b;");
    assert!(
        cliq.contains("X [0] [2]") && cliq.contains("X [1] [3]"),
        "{cliq}"
    );
    // physical qubits
    let cliq = import("OPENQASM 3.0; include \"stdgates.inc\"; h $0; cx $0, $2;");
    assert_eq!(parse_circuit(&cliq).unwrap().qubits, 3);
}

#[test]
fn user_gates_expand_with_modifiers() {
    let def = "OPENQASM 3.0; include \"stdgates.inc\"; qubit[3] q;
               gate g(a) x, y { rx(a) x; cx x, y; rz(a/2) y; }";
    let plain = import(&format!(
        "{def} h q[0]; ctrl @ g(0.3) q[0], q[1], q[2]; inv @ g(0.3) q[1], q[2];"
    ));
    let manual = import(
        "OPENQASM 3.0; include \"stdgates.inc\"; qubit[3] q; h q[0];
         crx(0.3) q[0], q[1]; ccx q[0], q[1], q[2]; crz(0.15) q[0], q[2];
         rz(-0.15) q[2]; cx q[1], q[2]; rx(-0.3) q[1];",
    );
    assert_same(&amps(&plain), &amps(&manual), "ctrl/inv of a defined gate");
    // the exported definitions of iswap and friends come back as CLIQ's own gates
    let cliq = import(&export_of(
        "ISWAP [] [0,1]\nRYY(0.5) [] [1,2]\nRXX(0.1) [] [0,2]\n",
        true,
    ));
    assert!(
        cliq.contains("ISWAP [] [0,1]") && cliq.contains("RYY(0.5) [] [1,2]"),
        "{cliq}"
    );
}

#[test]
fn unsupported_constructs_are_named() {
    let cases = [
        (
            "OPENQASM 2.0; qreg q[1]; reset q[0];",
            "'reset' is not supported",
        ),
        (
            "OPENQASM 3.0; qubit q; for int i in [0:2] { }",
            "'for' loops are not supported",
        ),
        ("OPENQASM 2.0; qreg q[1]; foo q[0];", "unknown gate 'foo'"),
        (
            "OPENQASM 2.0; include \"mylib.inc\";",
            "only qelib1.inc and stdgates.inc",
        ),
        (
            "OPENQASM 2.0; qreg q[2]; U(0,0,0) q[2];",
            "q[2] is out of range",
        ),
        (
            "OPENQASM 2.0; qreg q[1]; opaque g a;",
            "'opaque' gates are not supported",
        ),
        (
            "OPENQASM 3.0; qubit q; float x = 1.0;",
            "classical variables ('float') are",
        ),
        (
            "OPENQASM 2.0; qreg q[1]; creg c[1]; while (c==0) { }",
            "'while' is OpenQASM 3",
        ),
        (
            "OPENQASM 2.0; include \"qelib1.inc\"; qreg q[2]; cx q[0], q[0];",
            "uses qubit 0 more than once",
        ),
        (
            "OPENQASM 2.0; include \"qelib1.inc\"; qreg q[1]; rx q[0];",
            "'rx' takes 1 angle(s)",
        ),
        (
            "OPENQASM 3.0; qubit q; pow(0.5) @ x q;",
            "only whole powers",
        ),
        (
            "OPENQASM 3.0; qubit q; delay[100ns] q;",
            "durations and imaginary numbers",
        ),
        ("OPENQASM 2.0; qreg q[1];\nh q[0]", "line 2: expected ';'"),
        (
            "OPENQASM 2.0; qreg q[2]; creg c[2]; measure q[0] -> c[0]; measure q[0] -> c[1]; if(c==1) U(0,0,0) q[1];",
            "has been measured again",
        ),
    ];
    for (src, want) in cases {
        let e = import_err(src);
        assert!(e.contains(want), "{src}\n  gave: {e}\n  expected: {want}");
    }
}

#[test]
fn unsupported_exports_are_named() {
    let c = parse_circuit("MATRIX: BIG = [1,0,0,0, 0,1,0,0, 0,0,0,1, 0,0,1,0]\nBIG [] [0,1]\n")
        .unwrap();
    assert!(export(&c, true).unwrap_err().contains("acts on 2 qubits"));
    let c = parse_circuit("H [0,1] [2]\n").unwrap();
    let e = export(&c, false).unwrap_err();
    assert!(e.contains("has no OpenQASM 2 gate"), "{e}");
    assert_eq!(
        export_of("H [0,1] [2]\n", true).lines().last(),
        Some("ctrl(2) @ h q[0], q[1], q[2];")
    );
}

#[test]
fn custom_and_legacy_gates_export_as_u() {
    // a 2x2 MATRIX gate and the original's fixed U/V gates become U(..) with their phase
    let src = "MATRIX: HALF = [0.5+0.5i, 0.5-0.5i, 0.5-0.5i, 0.5+0.5i]\nH [0]\nHALF [0] [1]\nU [1]\nV [0]\nRx(0.3) [1]\n";
    let want = amps(src);
    let back = import(&export_of(src, true));
    assert_same(&amps(&back), &want, "MATRIX/U/V through OpenQASM 3");
}

/// A decoder's long `else if` chain, on every arm of it and past them all.
#[test]
fn a_long_else_if_chain_runs_the_arm_that_holds() {
    let prepare = |value: usize| {
        let mut q = String::from("OPENQASM 3.0; include \"stdgates.inc\"; qubit[8] q; bit[8] c;\n");
        for k in (0..7).filter(|k| value >> k & 1 == 1) {
            q += &format!("x q[{k}];\n");
        }
        for k in 0..7 {
            q += &format!("c[{k}] = measure q[{k}];\n");
        }
        q
    };
    // the arms compare the seven bits with 0, 1, 2, ...
    let is = |k: usize| {
        (0..7)
            .map(|b| format!("c[{b}] == {}", k >> b & 1))
            .collect::<Vec<_>>()
            .join(" && ")
    };
    for value in [0, 1, 64, 99, 126, 127] {
        let mut chain = prepare(value);
        for k in 0..127 {
            let other = if k == 0 { "" } else { "else " };
            chain += &format!("{other}if ({}) {{ rx(0.0{k:03}1) q[7]; }}\n", is(k));
        }
        chain += "else { h q[7]; }\n";
        let arm = if value < 127 {
            format!("rx(0.0{value:03}1) q[7];\n")
        } else {
            "h q[7];\n".into()
        };
        let cliq = import(&chain);
        let direct = import(&(prepare(value) + &arm));
        assert_same(&amps(&cliq), &amps(&direct), &format!("value {value}"));
    }
}

#[test]
fn a_repeated_else_if_condition_stays_the_first_arm() {
    for (first, expected) in [("x q[0];", "x q[1];"), ("", "h q[1];")] {
        let head = format!(
            "OPENQASM 3.0; include \"stdgates.inc\"; qubit[2] q; bit[1] c; {first} c[0] = measure q[0];\n"
        );
        let chain = format!(
            "{head}if (c==1) {{ x q[1]; }}\n{}else {{ h q[1]; }}",
            "else if (c==1) { z q[1]; }\n".repeat(200)
        );
        let cliq = import(&chain);
        assert_same(
            &amps(&cliq),
            &amps(&import(&(head + expected))),
            "repeated arms",
        );
    }
    // conditions that can hold together: only the first true one runs
    let head = "OPENQASM 3.0; include \"stdgates.inc\"; qubit[3] q; bit[2] c; x q[0]; x q[1];
        c[0] = measure q[0]; c[1] = measure q[1];\n";
    let chain = format!(
        "{head}if (!c[0]) x q[2];\n{}else if (c[1]) ry(0.3) q[2];\nelse if (c[0]) h q[2];",
        "else if (c[0] != 1) z q[2];\n".repeat(70)
    );
    assert_same(
        &amps(&import(&chain)),
        &amps(&import(&format!("{head}ry(0.3) q[2];"))),
        "overlapping arms",
    );
}

#[test]
fn a_long_chain_whose_arms_measure_its_bits_is_refused() {
    let q = format!(
        "OPENQASM 3.0; qubit[3] q; bit[2] c; c[0] = measure q[0]; c[1] = measure q[1];\n\
         if (c[0]) {{ x q[2]; }}\nelse if (c[1]) {{ c[0] = measure q[2]; }}\n{}",
        "else if (c[1]) { x q[2]; }\n".repeat(70)
    );
    let e = import_err(&q);
    assert!(e.contains("too long to nest"), "{e}");
}
