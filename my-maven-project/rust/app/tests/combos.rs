//! Feature combinations and edge cases that single-feature tests do not reach: the same circuit
//! through different paths (OpenQASM round trip, simulator switches, bit orders, backends), and
//! the odd inputs (empty files, comments only, CRLF, skipped lines).

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

struct Run {
    out: String,
    err: String,
    ok: bool,
}

fn scratch(name: &str, src: &str) -> String {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let dir = std::env::temp_dir().join(format!("cliq-combos-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join(format!("{}-{name}", NEXT.fetch_add(1, Ordering::Relaxed)));
    std::fs::write(&file, src).unwrap();
    file.to_string_lossy().into_owned()
}

fn run_path(path: &str, args: &[&str], env: &[(&str, &str)]) -> Run {
    let mut c = Command::new(env!("CARGO_BIN_EXE_cliq"));
    c.arg(path)
        .args(args)
        .env_remove("CLIQ_SEED")
        .env("CLIQ_COLOR", "never");
    for (k, v) in env {
        c.env(k, v);
    }
    let o = c.output().unwrap();
    Run {
        out: String::from_utf8_lossy(&o.stdout).into_owned(),
        err: String::from_utf8_lossy(&o.stderr).into_owned(),
        ok: o.status.success(),
    }
}

fn run(name: &str, src: &str, args: &[&str]) -> Run {
    run_path(&scratch(name, src), args, &[])
}

/// The numbers `<observable> = value` printed by `--expect`.
fn expect_values(out: &str) -> Vec<f64> {
    out.lines()
        .filter_map(|l| l.rsplit_once(" = "))
        .map(|(_, v)| v.trim().parse().unwrap())
        .collect()
}

/// Every number on the line of the JSON that starts with `"key"`.
fn numbers_of(json: &str, key: &str) -> Vec<f64> {
    let line = json
        .lines()
        .find(|l| l.trim_start().starts_with(&format!("\"{key}\"")))
        .unwrap_or_else(|| panic!("no {key}"));
    let body = line.split_once(':').unwrap().1;
    body.split(|c: char| !(c.is_ascii_digit() || matches!(c, '.' | '-' | 'e' | 'E' | '+')))
        .filter(|t| t.chars().any(|c| c.is_ascii_digit()))
        .map(|t| t.parse().unwrap())
        .collect()
}

fn close(a: &[f64], b: &[f64], tol: f64, what: &str) {
    assert_eq!(a.len(), b.len(), "{what}: {a:?} vs {b:?}");
    for (x, y) in a.iter().zip(b) {
        assert!((x - y).abs() <= tol, "{what}: {x} vs {y}");
    }
}

fn repo() -> PathBuf {
    {
        // no `\\?\` prefix on Windows: it stops `..` from being resolved
        let p = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../..")
            .canonicalize()
            .unwrap();
        PathBuf::from(p.to_string_lossy().trim_start_matches(r"\\?\"))
    }
}

/// A 16-qubit circuit with every kind of gate the fuser and the kernels special-case.
fn busy_circuit() -> String {
    let mut s = String::from("H [range(16)]\n");
    for i in 0..15 {
        s += &format!(
            "X [{i}] [{}]\nRz(pi/{}) [{}]\nRy(0.3) [{}]\n",
            i + 1,
            i + 3,
            i,
            i + 1
        );
    }
    s += "SWAP [] [0,15]\nX [0,1] [7]\nISWAP [] [3,9]\nT [5]\nSX [6]\nRZZ(0.7) [] [2,12]\nU3(0.4, 1.1, 2.2) [8]\n";
    s
}

#[test]
fn threads_fusion_and_simd_agree_on_a_busy_circuit() {
    let path = scratch("busy.cliq", &busy_circuit());
    let obs = ["Z0", "Z7 Z8", "X3 X4", "Y1 Z2 Z15", "0.5*Z0 + 0.25*X15"];
    let mut args: Vec<&str> = vec![];
    for o in obs {
        args.extend(["--expect", o]);
    }
    let base = expect_values(&run_path(&path, &args, &[]).out);
    assert!(base.len() >= obs.len(), "{base:?}");
    for env in [
        vec![("CLIQ_FUSION", "0")],
        vec![("CLIQ_FUSION", "2")],
        vec![("CLIQ_FUSION", "5")],
        vec![("CLIQ_NO_SIMD", "1")],
        vec![("CLIQ_THREADS", "1")],
        vec![
            ("CLIQ_THREADS", "3"),
            ("CLIQ_FUSION", "0"),
            ("CLIQ_NO_SIMD", "1"),
        ],
    ] {
        let r = run_path(&path, &args, &env);
        assert!(r.ok, "{env:?}: {}", r.err);
        close(&expect_values(&r.out), &base, 1e-9, &format!("{env:?}"));
    }
}

#[test]
fn json_probabilities_do_not_depend_on_threads_or_fusion() {
    let path = scratch("busy2.cliq", &busy_circuit());
    let a = run_path(
        &path,
        &["--json", "--seed", "5"],
        &[("CLIQ_THREADS", "1"), ("CLIQ_FUSION", "0")],
    );
    let b = run_path(&path, &["--json", "--seed", "5"], &[("CLIQ_THREADS", "4")]);
    assert!(a.ok && b.ok, "{}{}", a.err, b.err);
    close(
        &numbers_of(&a.out, "marginals"),
        &numbers_of(&b.out, "marginals"),
        1e-12,
        "marginals",
    );
    close(
        &numbers_of(&a.out, "probabilities"),
        &numbers_of(&b.out, "probabilities"),
        1e-12,
        "probabilities",
    );
}

#[test]
fn every_deterministic_example_survives_an_openqasm_round_trip() {
    let mut checked = 0;
    for dir in ["docs/examples", "book/examples", "test"] {
        let mut files: Vec<_> = std::fs::read_dir(repo().join(dir))
            .map(|rd| rd.flatten().map(|e| e.path()).collect())
            .unwrap_or_default();
        files.sort();
        for p in files
            .into_iter()
            .filter(|p| p.extension().is_some_and(|e| e == "cliq"))
        {
            let src = std::fs::read_to_string(&p).unwrap();
            // measurements, noise, knobs, user matrices and oracles do not travel through OpenQASM
            let skip = [
                "MEASURE", "NOISE", "@", "MATRIX", "ORACLE", "while", "if ", "if[", "break",
                "continue",
            ];
            if skip.iter().any(|k| src.contains(k)) {
                continue;
            }
            let path = p.to_string_lossy().into_owned();
            let name = p.file_name().unwrap().to_string_lossy().into_owned();
            let direct = run_path(&path, &["--json", "--seed", "1"], &[]);
            if !direct.ok {
                continue; // covered by the examples test
            }
            for flag in ["--to-qasm", "--to-qasm2"] {
                let q = run_path(&path, &[flag], &[]);
                assert!(q.ok, "{name} {flag}: {}", q.err);
                let qpath = scratch("rt.qasm", &q.out);
                let back = run_path(&qpath, &["--json", "--seed", "1"], &[]);
                assert!(back.ok, "{name} {flag} then run: {}", back.err);
                close(
                    &numbers_of(&back.out, "marginals"),
                    &numbers_of(&direct.out, "marginals"),
                    1e-9,
                    &format!("{name} {flag}"),
                );
            }
            checked += 1;
        }
    }
    assert!(checked >= 10, "only {checked} examples were round-tripped");
}

#[test]
fn bit_order_flips_compact_pauli_strings_in_every_mode() {
    let src = "H [0]\nX [0] [1]\nX [1] [2]\nRy(0.7) [2]\n";
    let mut cases: Vec<Vec<&str>> = vec![vec![], vec!["--density"], vec!["--backend", "mps"]];
    // the stabilizer backend takes Clifford gates only
    let clifford = "H [0]\nX [0] [1]\nS [1]\nX [1] [2]\n";
    for args in cases.drain(..) {
        let left = run(
            "bo.cliq",
            src,
            &[&["--expect", "ZII", "--expect", "IIX"][..], &args].concat(),
        );
        let right = run(
            "bo.cliq",
            src,
            &[
                &[
                    "--bit-order",
                    "q0-right",
                    "--expect",
                    "IIZ",
                    "--expect",
                    "XII",
                ][..],
                &args,
            ]
            .concat(),
        );
        assert!(left.ok && right.ok, "{args:?}: {}{}", left.err, right.err);
        close(
            &expect_values(&left.out),
            &expect_values(&right.out),
            1e-12,
            &format!("{args:?}"),
        );
    }
    let left = run(
        "bs.cliq",
        clifford,
        &[
            "--backend",
            "stabilizer",
            "--expect",
            "ZII",
            "--expect",
            "IYI",
        ],
    );
    let right = run(
        "bs.cliq",
        clifford,
        &[
            "--backend",
            "stabilizer",
            "--qiskit-order",
            "--expect",
            "IIZ",
            "--expect",
            "IYI",
        ],
    );
    assert!(left.ok && right.ok, "{}{}", left.err, right.err);
    close(
        &expect_values(&left.out),
        &expect_values(&right.out),
        1e-12,
        "stabilizer",
    );
}

#[test]
fn the_same_seed_gives_the_same_shots_in_every_backend_and_a_different_one_does_not() {
    let src = "H [range(4)]\nX [0] [1]\nS [2]\nX [2] [3]\n"; // Clifford, so all three run it
    for backend in ["statevector", "stabilizer", "mps"] {
        let a = run(
            "sd.cliq",
            src,
            &[
                "--backend",
                backend,
                "--json",
                "--no-state",
                "--shots",
                "50",
                "--seed",
                "11",
            ],
        );
        let b = run(
            "sd.cliq",
            src,
            &[
                "--backend",
                backend,
                "--json",
                "--no-state",
                "--shots",
                "50",
                "--seed",
                "11",
            ],
        );
        let c = run(
            "sd.cliq",
            src,
            &[
                "--backend",
                backend,
                "--json",
                "--no-state",
                "--shots",
                "50",
                "--seed",
                "12",
            ],
        );
        assert!(a.ok && b.ok && c.ok, "{backend}: {}", a.err);
        assert_eq!(a.out, b.out, "{backend} repeats");
        assert_ne!(a.out, c.out, "{backend} varies with the seed");
    }
}

#[test]
fn density_matches_the_exact_noisy_average_of_many_sampled_runs() {
    // one noisy X: the qubit ends as 1 with probability 0.9, so <Z0> = -0.8
    let src = "NOISE BITFLIP = 0.1\nX [0]\n";
    let exact = run("dn.cliq", src, &["--density", "--expect", "Z0"]);
    assert!(
        (expect_values(&exact.out)[0] + 0.8).abs() < 1e-6,
        "{}",
        exact.out
    );
    // the sampled shots (each runs the whole circuit with its own noise) agree within noise
    let sampled = run(
        "dn.cliq",
        src,
        &["--json", "--no-state", "--shots", "4000", "--seed", "3"],
    );
    assert!(sampled.ok, "{}", sampled.err);
    let ones = numbers_of(&sampled.out, "marginal_counts");
    let p1 = ones[1] / (ones[0] + ones[1]);
    assert!((p1 - 0.9).abs() < 0.03, "sampled P(1) = {p1}");
}

#[test]
fn skipped_lines_are_reported_by_every_one_shot_mode() {
    let src = "H 0\nCNOT 0 1\nX [0]\n";
    for args in [
        &["--json", "--no-state"][..],
        &["--expect", "Z0"],
        &["--to-qasm"],
        &["--density", "--expect", "Z0"],
    ] {
        let r = run("skip.cliq", src, args);
        assert!(r.ok, "{args:?}: {}", r.err);
        assert!(
            r.err.contains("Unrecognized syntax on line 1"),
            "{args:?} should warn on stderr: {}",
            r.err
        );
        assert!(r.err.contains("line 2"), "{args:?}: {}", r.err);
    }
}

#[test]
fn odd_files_are_handled() {
    // empty and comment-only files are a one-qubit circuit that does nothing
    for (name, src) in [
        ("empty.cliq", ""),
        ("comment.cliq", "# nothing here\n\n   \n"),
    ] {
        let r = run(name, src, &["--expect", "Z0"]);
        assert!(r.ok, "{name}: {}", r.err);
        assert_eq!(expect_values(&r.out), vec![1.0], "{name}");
    }
    // Windows line endings, tabs, trailing comments and blank lines
    let r = run(
        "crlf.cliq",
        "H [0]\r\n\tX [0] [1]   # bell\r\n\r\n",
        &["--expect", "Z0 Z1", "--expect", "X0 X1"],
    );
    assert!(r.ok, "{}", r.err);
    close(&expect_values(&r.out), &[1.0, 1.0], 1e-9, "bell with CRLF");
    // a missing file is an error that names it, with any options
    let r = run_path("/no/such/file.cliq", &["--json"], &[]);
    assert!(!r.ok && r.err.contains("/no/such/file.cliq"), "{}", r.err);
}

#[test]
fn option_combinations_that_make_no_sense_are_refused_with_a_reason() {
    let src = "H [0]\nX [0] [1]\n";
    for (args, needle) in [
        (&["--shots", "5"][..], "--shots only goes with --json"),
        (&["--json", "--shots", "0"], "positive whole number"),
        (&["--density", "--backend", "mps", "--json"], "density"),
        (&["--backend", "gpu", "--json"], "gpu"),
        (
            &["--backend", "stabilizer", "--json", "--qubits", "0"],
            "qubits",
        ),
    ] {
        let r = run("bad.cliq", src, args);
        assert!(!r.ok, "{args:?} should fail");
        assert!(
            r.err.to_lowercase().contains(&needle.to_lowercase()),
            "{args:?}: wanted `{needle}` in {}",
            r.err
        );
    }
}

#[test]
fn openqasm_runs_on_every_simulator() {
    let qasm = "OPENQASM 3.0;\ninclude \"stdgates.inc\";\nqubit[3] q;\nh q[0];\ncx q[0], q[1];\ncx q[1], q[2];\n";
    let path = scratch("ghz.qasm", qasm);
    for args in [
        &[][..],
        &["--density"],
        &["--backend", "stabilizer"],
        &["--backend", "mps"],
    ] {
        let r = run_path(
            &path,
            &[&["--expect", "Z0 Z2", "--expect", "X0 X1 X2"][..], args].concat(),
            &[],
        );
        assert!(r.ok, "{args:?}: {}", r.err);
        close(
            &expect_values(&r.out),
            &[1.0, 1.0],
            1e-9,
            &format!("{args:?}"),
        );
    }
}

// Standard controlled gates by name, written with one flat qubit list (controls first).

fn counts_of(src: &str) -> String {
    let r = run(
        "alias.cliq",
        src,
        &["--json", "--no-state", "--shots", "50", "--seed", "3"],
    );
    assert!(r.ok, "{src}: {}", r.err);
    let at = r.out.find("\"counts\"").expect("counts");
    r.out[at..].lines().next().unwrap().to_string()
}

#[test]
fn controlled_gate_aliases_match_the_two_list_form() {
    let pairs = [
        ("H [0]\nCX [0,1]\n", "H [0]\nX [0] [1]\n"),
        ("H [0]\nCNOT [0,1]\n", "H [0]\nX [0] [1]\n"),
        ("H [0,1]\nCZ [0,1]\nH [1]\n", "H [0,1]\nZ [0] [1]\nH [1]\n"),
        (
            "H [0,1,2]\nCCZ [0,1,2]\nH [2]\n",
            "H [0,1,2]\nZ [0,1] [2]\nH [2]\n",
        ),
        ("X [0,1]\nCCX [0,1,2]\n", "X [0,1]\nX [0,1] [2]\n"),
        ("X [0,1]\nTOFFOLI [0,1,2]\n", "X [0,1]\nX [0,1] [2]\n"),
        (
            "X [0]\nH [1]\nCSWAP [0,1,2]\n",
            "X [0]\nH [1]\nSWAP [0] [1,2]\n",
        ),
        ("X [0]\nCH [0,1]\n", "X [0]\nH [0] [1]\n"),
        ("X [0]\nCRy(pi/2) [0,1]\n", "X [0]\nRy(pi/2) [0] [1]\n"),
        ("X [0]\ncrx(pi) [0,1]\n", "X [0]\nRx(pi) [0] [1]\n"),
        ("H [0,1]\nCP(pi/3) [0,1]\n", "H [0,1]\nP(pi/3) [0] [1]\n"),
    ];
    for (alias, plain) in pairs {
        assert_eq!(counts_of(alias), counts_of(plain), "{alias}");
    }
}

#[test]
fn controlled_gate_aliases_work_in_blocks_and_export() {
    // two CNOTs cancel
    assert_eq!(
        counts_of("X [0]\nfor [2]:\n  CX [0,1]\nendfor\n"),
        "\"counts\": {\"10\": 50},".to_string()
    );
    let q = run(
        "alias.cliq",
        "H [0]\nCCZ [0,1,2]\nCRz(pi/2) [0,1]\n",
        &["--to-qasm"],
    );
    assert!(q.ok, "{}", q.err);
    assert!(q.out.contains("ctrl(2) @ z q[0], q[1], q[2]"), "{}", q.out);
    assert!(q.out.contains("crz("), "{}", q.out);
}

#[test]
fn controlled_gate_alias_mistakes_are_explained() {
    let r = run("a.cliq", "CCZ [0,1]\n", &["--json"]);
    assert!(!r.ok);
    assert!(r.err.contains("CCZ on line 1 needs 3 qubits"), "{}", r.err);
    let r = run("a.cliq", "CRZ [0,1]\n", &["--json"]);
    assert!(!r.ok);
    assert!(r.err.contains("CRZ needs an angle"), "{}", r.err);
    let r = run("a.cliq", "CH(0.5) [0,1]\n", &["--json"]);
    assert!(!r.ok);
    assert!(r.err.contains("CH takes no angle"), "{}", r.err);
}

#[test]
fn a_matrix_named_like_an_alias_wins() {
    let src = "MATRIX: CH = [0 1, 1 0]\nCH [0]\n";
    let r = run(
        "a.cliq",
        src,
        &["--json", "--no-state", "--shots", "5", "--seed", "1"],
    );
    assert!(r.ok, "{}", r.err);
    assert!(r.out.contains("\"1\": 5"), "{}", r.out);
}
