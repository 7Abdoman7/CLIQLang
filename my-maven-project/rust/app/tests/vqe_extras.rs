//! End-to-end checks of the VQE extras (ADR-059) through the real command line: the generators,
//! `--optimizer`, `--init`, `@file` Hamiltonians and the JSON they write.

use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};

fn dir(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("cliq-extras-{}-{tag}", std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn cliq(args: &[&str], stdin: &str, cwd: &PathBuf, seed: Option<&str>) -> (String, String, bool) {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_cliq"));
    cmd.args(args)
        .current_dir(cwd)
        .env_remove("CLIQ_SEED")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    if let Some(s) = seed {
        cmd.env("CLIQ_SEED", s);
    }
    let mut child = cmd.spawn().unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(stdin.as_bytes())
        .unwrap();
    let out = child.wait_with_output().unwrap();
    (
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
        out.status.success(),
    )
}

fn field(json: &str, key: &str) -> String {
    let k = format!("\"{key}\": ");
    let at = json
        .find(&k)
        .unwrap_or_else(|| panic!("no {key} in {json}"))
        + k.len();
    let rest = &json[at..];
    rest[..rest.find('\n').unwrap_or(rest.len())]
        .trim_end_matches(',')
        .to_string()
}

fn without_time(json: &str) -> String {
    json.lines()
        .filter(|l| !l.contains("execution_time_ms"))
        .collect::<Vec<_>>()
        .join("\n")
}

const H2: &str = include_str!("fixtures/h2.of");
const H2_FCI: f64 = -1.1372838344885015;

/// Writes the UCCSD circuit and the H2 Hamiltonian into `d`, runs the session, returns the JSON.
fn h2_run(d: &PathBuf, flags: &[&str], iterations: &str, seed: Option<&str>) -> String {
    let (circuit, _, ok) = cliq(
        &["ansatz", "uccsd", "--electrons", "2", "--qubits", "4"],
        "",
        d,
        None,
    );
    assert!(ok);
    std::fs::write(d.join("uccsd.cliq"), circuit).unwrap();
    std::fs::write(d.join("h2.of"), H2).unwrap();
    let mut args = vec!["uccsd.cliq", "--vqe"];
    args.extend(flags);
    let (out, err, ok) = cliq(
        &args,
        &format!("@h2.of\n{iterations}\n500\nout.json\n"),
        d,
        seed,
    );
    assert!(ok, "{out}\n{err}");
    std::fs::read_to_string(d.join("out.json")).unwrap()
}

#[test]
fn h2_from_openfermion_reaches_fci_with_every_optimiser() {
    let d = dir("h2");
    for (opt, iters, tol) in [
        ("bfgs", "200", 1e-9),
        ("lbfgs", "200", 1e-9),
        ("cobyla", "3000", 1e-9),
        ("spsa", "1500", 1e-5),
    ] {
        let json = h2_run(&d, &["--init", "zero", "--optimizer", opt], iters, None);
        let e: f64 = field(&json, "optimized_energy").parse().unwrap();
        assert!((e - H2_FCI).abs() < tol, "{opt}: {e}");
        assert_eq!(field(&json, "optimizer"), format!("\"{opt}\""));
        assert_eq!(field(&json, "initial_point"), "\"zero\"");
        let exact: f64 = field(&json, "analytical_energy").parse().unwrap();
        assert!((exact - H2_FCI).abs() < 1e-9);
    }
}

#[test]
fn default_runs_write_the_json_they_always_wrote() {
    let d = dir("default");
    std::fs::write(d.join("c.cliq"), "Ry(@) [0]\n").unwrap();
    let (_, _, ok) = cliq(&["c.cliq", "--vqe"], "Z0\n100\n100\nout.json\n", &d, None);
    assert!(ok);
    let json = std::fs::read_to_string(d.join("out.json")).unwrap();
    assert!(
        !json.contains("optimizer") && !json.contains("initial_point"),
        "{json}"
    );
}

#[test]
fn runs_repeat_exactly_and_the_seed_changes_them() {
    let d = dir("seed");
    for opt in ["bfgs", "lbfgs", "cobyla", "spsa"] {
        let flags = ["--optimizer", opt];
        let a = without_time(&h2_run(&d, &flags, "300", Some("5")));
        let b = without_time(&h2_run(&d, &flags, "300", Some("5")));
        let c = without_time(&h2_run(&d, &flags, "300", Some("6")));
        assert_eq!(a, b, "{opt} does not repeat");
        assert_ne!(a, c, "{opt} ignores CLIQ_SEED");
    }
}

#[test]
fn thread_count_does_not_change_the_answer() {
    let d = dir("threads");
    for opt in ["lbfgs", "cobyla", "spsa"] {
        let flags = ["--optimizer", opt];
        let run = |t: &str| {
            std::fs::write(d.join("h2.of"), H2).unwrap();
            let (circuit, _, _) = cliq(
                &["ansatz", "uccsd", "--electrons", "2", "--qubits", "4"],
                "",
                &d,
                None,
            );
            std::fs::write(d.join("uccsd.cliq"), circuit).unwrap();
            let mut cmd = Command::new(env!("CARGO_BIN_EXE_cliq"));
            let mut child = cmd
                .args(["uccsd.cliq", "--vqe"])
                .args(flags)
                .current_dir(&d)
                .env("CLIQ_THREADS", t)
                .stdin(Stdio::piped())
                .stdout(Stdio::null())
                .spawn()
                .unwrap();
            child
                .stdin
                .take()
                .unwrap()
                .write_all(b"@h2.of\n200\n100\nthr.json\n")
                .unwrap();
            assert!(child.wait().unwrap().success());
            without_time(&std::fs::read_to_string(d.join("thr.json")).unwrap())
        };
        assert_eq!(run("1"), run("8"), "{opt}");
    }
}

#[test]
fn qaoa_maxcut_pipeline() {
    let d = dir("qaoa");
    let edges = "0-1,1-2,2-3,3-4,4-0";
    let (circuit, _, ok) = cliq(
        &["ansatz", "qaoa", "--maxcut", edges, "--layers", "2"],
        "",
        &d,
        None,
    );
    assert!(ok);
    std::fs::write(d.join("q.cliq"), circuit).unwrap();
    let (ham, _, ok) = cliq(&["hamiltonian", "--maxcut", edges], "", &d, None);
    assert!(ok);
    let (out, err, ok) = cliq(
        &["q.cliq", "--vqe"],
        &format!("{}\n400\n100\nout.json\n", ham.trim()),
        &d,
        None,
    );
    assert!(ok, "{out}{err}");
    let json = std::fs::read_to_string(d.join("out.json")).unwrap();
    // a 5-cycle has maximum cut 4; two layers can reach it (Qiskit/NumPy scan), but eight
    // starts may end in a local minimum on another platform, so only require a good cut
    let exact: f64 = field(&json, "analytical_energy").parse().unwrap();
    let e: f64 = field(&json, "optimized_energy").parse().unwrap();
    assert!((exact + 4.0).abs() < 1e-9);
    assert!(e >= exact - 1e-9 && e <= -3.5, "{e}");
    assert_eq!(field(&json, "num_parameters"), "4");
}

#[test]
fn bad_options_are_errors_not_file_names() {
    let d = dir("bad");
    std::fs::write(d.join("c.cliq"), "Ry(@) [0]\n").unwrap();
    for (args, text) in [
        (
            vec!["c.cliq", "--vqe", "--optimizer", "adam"],
            "unknown optimizer",
        ),
        (vec!["c.cliq", "--vqe", "--init"], "needs a value"),
        (vec!["c.cliq", "--optimizer", "spsa"], "need --vqe"),
        (vec!["ansatz"], "Usage"),
        (vec!["ansatz", "qaoa", "--maxcut", "0-0"], "itself"),
        (vec!["ansatz", "qaoa", "--ising", "X0"], "Z terms only"),
        (
            vec!["hamiltonian", "--openfermion", "missing.of"],
            "cannot read",
        ),
    ] {
        let (out, err, ok) = cliq(&args, "", &d, None);
        assert!(!ok, "{args:?}");
        assert!(format!("{out}{err}").contains(text), "{args:?}: {out}{err}");
    }
}
