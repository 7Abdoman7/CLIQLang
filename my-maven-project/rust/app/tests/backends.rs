//! End-to-end checks of `--backend stabilizer|mps` (ADR-060).

use std::process::Command;

fn cliq_file(name: &str, src: &str, args: &[&str]) -> (String, String, bool) {
    let dir = std::env::temp_dir().join(format!("cliq-backends-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    // one file per call: the tests run in parallel
    static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let id = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let file = dir.join(format!("{id}-{name}"));
    std::fs::write(&file, src).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_cliq"))
        .arg(&file)
        .args(args)
        .env_remove("CLIQ_SEED")
        .output()
        .unwrap();
    (
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
        out.status.success(),
    )
}

fn ghz(n: usize) -> String {
    let mut s = String::from("H [0]\n");
    for i in 0..n - 1 {
        s += &format!("X [{i}] [{}]\n", i + 1);
    }
    s
}

fn field<'a>(json: &'a str, key: &str) -> &'a str {
    let k = format!("\"{key}\": ");
    let at = json
        .find(&k)
        .unwrap_or_else(|| panic!("no {key} in {json}"))
        + k.len();
    let rest = &json[at..];
    &rest[..rest.find('\n').unwrap_or(rest.len())]
}

/// The keys of the `counts` object.
fn count_keys(json: &str) -> Vec<String> {
    let at = json.find("\"counts\": {").unwrap() + "\"counts\": {".len();
    let body = &json[at..json[at..].find('}').unwrap() + at];
    body.split(", ")
        .map(|e| e.split('"').nth(1).unwrap().to_string())
        .collect()
}

#[test]
fn stabilizer_runs_a_ghz_state_of_2000_qubits() {
    let (out, err, ok) = cliq_file(
        "ghz.cliq",
        &ghz(2000),
        &[
            "--backend",
            "stabilizer",
            "--json",
            "--shots",
            "200",
            "--seed",
            "4",
            "--expect",
            "Z0 Z1999",
            "--no-state",
        ],
    );
    assert!(ok, "{err}");
    assert!(out.contains("\"mode\": \"stabilizer\"") && out.contains("\"qubits\": 2000"));
    let keys = count_keys(&out);
    assert!(
        keys.iter()
            .all(|k| k.len() == 2000
                && (k.bytes().all(|b| b == b'0') || k.bytes().all(|b| b == b'1')))
    );
    assert_eq!(keys.len(), 2, "200 shots of a GHZ state show both outcomes");
    assert!(out.contains("\"value\": 1.0, \"terms\""));
}

#[test]
fn stabilizer_lists_its_generators() {
    let (out, _, ok) = cliq_file(
        "bell.cliq",
        "H [0]\nX [0] [1]\n",
        &["--backend", "stabilizer", "--json"],
    );
    assert!(ok);
    assert_eq!(field(&out, "stabilizers"), "[\"+XX\", \"+ZZ\"],");
}

#[test]
fn a_non_clifford_gate_is_an_error_naming_the_line() {
    let (out, err, ok) = cliq_file(
        "t.cliq",
        "H [0]\nX [0] [1]\nT [1]\n",
        &["--backend", "stabilizer", "--json"],
    );
    assert!(!ok && out.is_empty());
    assert!(
        err.contains("Clifford") && err.contains("line 3") && err.contains("--backend mps"),
        "{err}"
    );
}

#[test]
fn mps_runs_a_ghz_state_of_60_qubits_with_bond_dimension_two() {
    let (out, err, ok) = cliq_file(
        "ghz60.cliq",
        &ghz(60),
        &[
            "--backend",
            "mps",
            "--json",
            "--shots",
            "100",
            "--seed",
            "9",
            "--expect",
            "Z0 Z59",
        ],
    );
    assert!(ok, "{err}");
    assert_eq!(field(&out, "max_bond"), "2,");
    assert!(
        field(&out, "truncation_error").starts_with("0.0")
            || field(&out, "truncation_error").starts_with("1")
    );
    assert!(
        !out.contains("\"statevector\""),
        "no state vector past 20 qubits"
    );
    assert!(
        count_keys(&out)
            .iter()
            .all(|k| k.bytes().all(|b| b == b'0') || k.bytes().all(|b| b == b'1'))
    );
    assert!(out.contains("\"value\": 1.0") || out.contains("\"value\": 0.99999999999999"));
}

#[test]
fn mps_reports_truncation() {
    let mut src = String::new();
    for q in 0..12 {
        src += &format!("Ry({}) [{q}]\n", 0.4 + q as f64 / 5.0);
    }
    for layer in 0..4 {
        for q in (layer % 2..11).step_by(2) {
            src += &format!("X [{q}] [{}]\n", q + 1);
            src += &format!("Rz(0.{}) [{q}]\n", 3 + layer);
        }
    }
    let (full, _, _) = cliq_file(
        "lim.cliq",
        &src,
        &["--backend", "mps", "--json", "--no-state"],
    );
    let (cut, _, ok) = cliq_file(
        "lim.cliq",
        &src,
        &[
            "--backend",
            "mps",
            "--json",
            "--no-state",
            "--bond-dim",
            "2",
        ],
    );
    assert!(ok);
    let e_full: f64 = field(&full, "truncation_error")
        .trim_end_matches(',')
        .parse()
        .unwrap();
    let e_cut: f64 = field(&cut, "truncation_error")
        .trim_end_matches(',')
        .parse()
        .unwrap();
    assert!(e_full < 1e-12 && e_cut > 1e-4, "{e_full} {e_cut}");
    assert_eq!(field(&cut, "max_bond"), "2,");
}

#[test]
fn seeds_repeat_and_differ() {
    let a = [
        "--backend",
        "stabilizer",
        "--json",
        "--shots",
        "50",
        "--memory",
        "--no-state",
    ];
    let run = |seed: &str| {
        cliq_file(
            "b.cliq",
            "H [0]\nH [1]\nH [2]\nX [0] [3]\n",
            &[a.as_slice(), &["--seed", seed]].concat(),
        )
        .0
    };
    assert_eq!(run("1"), run("1"));
    assert_ne!(run("1"), run("2"));
    let b = [
        "--backend",
        "mps",
        "--json",
        "--shots",
        "50",
        "--memory",
        "--no-state",
    ];
    let run = |seed: &str| {
        cliq_file(
            "b.cliq",
            "H [0]\nH [1]\nH [2]\nX [0] [3]\n",
            &[b.as_slice(), &["--seed", seed]].concat(),
        )
        .0
    };
    assert_eq!(run("1"), run("1"));
    assert_ne!(run("1"), run("2"));
}

#[test]
fn openqasm_goes_into_both_backends() {
    let mut q =
        String::from("OPENQASM 2.0;\ninclude \"qelib1.inc\";\nqreg q[40];\ncreg c[40];\nh q[0];\n");
    for i in 0..39 {
        q += &format!("cx q[{i}],q[{}];\n", i + 1);
    }
    for backend in ["stabilizer", "mps"] {
        let (out, err, ok) = cliq_file(
            "w.qasm",
            &q,
            &[
                "--backend",
                backend,
                "--json",
                "--shots",
                "20",
                "--seed",
                "3",
                "--no-state",
            ],
        );
        assert!(ok, "{backend}: {err}");
        assert!(out.contains("\"qubits\": 40"));
        assert!(count_keys(&out).iter().all(
            |k| k.len() == 40 && (k.bytes().all(|b| b == b'0') || k.bytes().all(|b| b == b'1'))
        ));
    }
}

#[test]
fn options_are_checked() {
    let (_, e, ok) = cliq_file(
        "o.cliq",
        "H [0]\n",
        &["--backend", "stabilizer", "--json", "--bond-dim", "4"],
    );
    assert!(
        !ok && e.contains("--bond-dim only goes with --backend mps"),
        "{e}"
    );
    let (_, e, ok) = cliq_file("o.cliq", "H [0]\n", &["--bond-dim", "4", "--json"]);
    assert!(!ok && e.contains("only goes with --backend mps"), "{e}");
    let (_, e, ok) = cliq_file("o.cliq", "H [0]\n", &["--backend", "gpu", "--json"]);
    assert!(!ok && e.contains("statevector, stabilizer or mps"), "{e}");
    let (_, e, ok) = cliq_file(
        "o.cliq",
        "NOISE DAMP = 0.1\nH [0]\n",
        &["--backend", "stabilizer", "--json"],
    );
    assert!(!ok && e.contains("NOISE DAMP"), "{e}");
    let (_, e, ok) = cliq_file(
        "o.cliq",
        "H [0]\n",
        &["--backend", "mps", "--density", "--json"],
    );
    assert!(!ok && e.contains("--density"), "{e}");
    let (_, e, ok) = cliq_file("o.cliq", "H [0]\n", &["--backend", "mps"]);
    assert!(!ok && e.contains("--json or --expect"), "{e}");
}

#[test]
fn the_default_backend_keeps_its_limits() {
    let (_, e, ok) = cliq_file("w.cliq", "H [30]\n", &["--json"]);
    assert!(!ok && e.contains("at most 24"), "{e}");
    let (_, e, ok) = cliq_file("w.cliq", "H [1000]\n", &["--json"]);
    assert!(!ok, "{e}");
    let (out, _, ok) = cliq_file(
        "w.cliq",
        "H [1000]\n",
        &["--backend", "stabilizer", "--json", "--no-state"],
    );
    assert!(ok && out.contains("\"qubits\": 1001"));
}

#[test]
fn bit_order_and_expectations_agree_between_backends() {
    let src = "H [0]\nX [0] [1]\nS [1]\nX [2]\n";
    let args = [
        "--json",
        "--no-state",
        "--shots",
        "30",
        "--seed",
        "2",
        "--bit-order",
        "q0-right",
        "--expect",
        "XXI + 0.5 IIZ",
    ];
    let (sv, _, _) = cliq_file("b.cliq", src, &args);
    let (st, _, _) = cliq_file(
        "b.cliq",
        src,
        &[&["--backend", "stabilizer"], args.as_slice()].concat(),
    );
    let (mp, _, _) = cliq_file(
        "b.cliq",
        src,
        &[&["--backend", "mps"], args.as_slice()].concat(),
    );
    for j in [&sv, &st, &mp] {
        // both outcomes of the Bell pair, with qubit 2 always 1 (the leftmost bit in q0-right)
        assert!(count_keys(j).iter().all(|k| k.starts_with('1')), "{j}");
    }
    let value = |j: &str| -> f64 {
        let at = j.find("\"observable\"").unwrap();
        let v = &j[at..];
        let v = &v[v.find("\"value\": ").unwrap() + 9..];
        v[..v.find(',').unwrap()].parse().unwrap()
    };
    assert!((value(&sv) - value(&st)).abs() < 1e-12 && (value(&sv) - value(&mp)).abs() < 1e-12);
}
