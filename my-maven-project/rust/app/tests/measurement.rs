//! End-to-end checks of `--expect`, the `expect` prompt command and the measurement fields of
//! `--json` (ADR-057), against exact values.

use std::io::Write;
use std::process::{Command, Stdio};

fn cliq(src: &str, args: &[&str]) -> (String, String, bool) {
    let dir = std::env::temp_dir().join(format!(
        "cliq-measure-{}-{}",
        std::process::id(),
        src.len() + args.len() * 1000 + args.iter().map(|a| a.len()).sum::<usize>()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("c.cliq");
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

const BELL: &str = "H [0]\nX [0] [1]\n";
const NOISY_GHZ: &str = "NOISE DEPOLARIZING 0.05\nH [0]\nX [0] [1]\nX [1] [2]\n";

/// The number after `"key": ` on the line that holds it.
fn field<'a>(json: &'a str, key: &str) -> &'a str {
    let k = format!("\"{key}\": ");
    let at = json
        .find(&k)
        .unwrap_or_else(|| panic!("no {key} in {json}"))
        + k.len();
    let rest = &json[at..];
    &rest[..rest.find('\n').unwrap_or(rest.len())]
}

#[test]
fn expect_prints_exact_values() {
    let (out, _, ok) = cliq(BELL, &["--expect", "ZZ + 0.5 X0", "--expect", "YY"]);
    assert!(ok);
    assert_eq!(
        out,
        "<ZZ + 0.5 X0> = 1\n        +1 * <Z0 Z1> = 1\n      +0.5 * <X0>    = 0\n<YY> = -1\n"
    );
    // Ry(1)|0>: <Z> = cos 1, <X> = sin 1 (CLIQ's `pi` is the original's f32 value, so the
    // angle here is a plain number)
    let (out, _, _) = cliq("Ry(1) [0]\n", &["--expect", "Z0", "--expect", "X0"]);
    assert_eq!(out, "<Z0> = 0.540302305868\n<X0> = 0.841470984808\n");
}

#[test]
fn expect_in_json_has_every_digit() {
    let (out, _, ok) = cliq("Ry(1) [0]\n", &["--json", "--expect", "X0"]);
    assert!(ok);
    let v: f64 = field(&out, "value")
        .split(',')
        .next()
        .unwrap()
        .parse()
        .unwrap();
    assert!((v - 1f64.sin()).abs() < 1e-15, "{v}");
}

#[test]
fn compact_strings_follow_the_bit_order() {
    // X on qubit 0: |10>, so <ZI> = -1 in CLIQ's order and <IZ> = -1 in Qiskit's
    let (out, _, _) = cliq("X [0]\nI [1]\n", &["--expect", "ZI", "--expect", "IZ"]);
    assert_eq!(out, "<ZI> = -1\n<IZ> = 1\n");
    let (out, _, _) = cliq(
        "X [0]\nI [1]\n",
        &[
            "--bit-order",
            "q0-right",
            "--expect",
            "ZI",
            "--expect",
            "IZ",
        ],
    );
    assert_eq!(out, "<ZI> = 1\n<IZ> = -1\n");
}

#[test]
fn bad_observables_fail_with_a_reason() {
    let (_, err, ok) = cliq(BELL, &["--expect", "ZZZ"]);
    assert!(!ok);
    assert!(err.contains("3 Pauli letters"), "{err}");
    let (_, err, ok) = cliq(BELL, &["--expect", "Z5"]);
    assert!(!ok);
    assert!(err.contains("uses qubit 5"), "{err}");
}

#[test]
fn marginals_subsets_and_memory() {
    // X on qubit 1 of three: qubit 1 is always 1
    let (out, _, ok) = cliq(
        "H [0]\nX [1]\nI [2]\n",
        &[
            "--json", "--qubits", "1,0", "--shots", "50", "--memory", "--seed", "4",
        ],
    );
    assert!(ok, "{out}");
    assert_eq!(
        field(&out, "marginals"),
        "[[0.4999999999999999, 0.4999999999999999], [0.0, 0.9999999999999998], [0.9999999999999998, 0.0]],"
            .replace("0.4999999999999999", &format!("{:?}", 0.5f64.sqrt().powi(2)))
            .replace("0.9999999999999998", &format!("{:?}", 2.0 * 0.5f64.sqrt().powi(2)))
    );
    // subset over [1, 0]: bit strings start with qubit 1, so only 10 and 11 occur
    let p = field(&out, "probabilities");
    let subset = &out[out.find("\"subset\"").unwrap()..];
    let sp = field(subset, "probabilities");
    assert!(sp.starts_with("[0.0, 0.0, "), "{sp} / {p}");
    let mc = field(&out, "marginal_counts");
    assert!(mc.contains("[0, 50]"), "{mc}");
    let memory = field(&out, "memory");
    assert_eq!(memory.matches('"').count(), 100);
    assert!(
        memory
            .split('"')
            .skip(1)
            .step_by(2)
            .all(|b| b.len() == 3 && &b[1..2] == "1")
    );
}

#[test]
fn one_seed_fixes_every_random_choice() {
    for src in [
        BELL,
        NOISY_GHZ,
        "H [0]\nMEASURE [0]\nif [0] = 1:\n  X [1]\nend\n",
    ] {
        let run = |seed: &str| {
            let (out, _, ok) = cliq(src, &["--json", "--shots", "300", "--seed", seed]);
            assert!(ok);
            (
                field(&out, "counts").to_string(),
                field(&out, "measured").to_string(),
            )
        };
        assert_eq!(run("11"), run("11"));
        let differs = ["12", "13", "14"].iter().any(|s| run(s).0 != run("11").0);
        assert!(differs, "seed has no effect on {src}");
    }
}

#[test]
fn json_reports_the_seed_it_used() {
    let (out, _, _) = cliq(BELL, &["--json"]);
    let seed: u64 = field(&out, "seed").trim_end_matches(',').parse().unwrap();
    let again = |s: &str| {
        let (o, _, _) = cliq(BELL, &["--json", "--shots", "100", "--seed", s]);
        field(&o, "counts").to_string()
    };
    assert_eq!(again(&seed.to_string()), again(&seed.to_string()));
}

#[test]
fn prompt_expect_command() {
    let mut child = Command::new(env!("CARGO_BIN_EXE_cliq"))
        .arg({
            let p = std::env::temp_dir().join(format!("cliq-prompt-{}.cliq", std::process::id()));
            std::fs::write(&p, BELL).unwrap();
            p
        })
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(b"expect Z0\nfrun\nexpect XX - YY\nexit\n")
        .unwrap();
    let out = String::from_utf8(child.wait_with_output().unwrap().stdout).unwrap();
    assert!(out.contains("<Z0> = 1\n"), "{out}");
    assert!(out.contains("<XX - YY> = 2\n"), "{out}");
}

#[test]
fn no_state_leaves_out_the_vectors_only() {
    let args = [
        "--json", "--seed", "11", "--expect", "Z0 Z1", "--shots", "20", "--qubits", "0",
    ];
    let (full, _, ok) = cliq(NOISY_GHZ, &args);
    assert!(ok);
    let (lean, _, ok) = cliq(NOISY_GHZ, &[&args[..], &["--no-state"]].concat());
    assert!(ok);
    // (the `subset` object has a "probabilities" of its own, which stays)
    let top = |j: &str, key: &str| j.lines().any(|l| l.starts_with(&format!("  \"{key}\"")));
    assert!(top(&full, "statevector") && top(&full, "probabilities"));
    assert!(!top(&lean, "statevector") && !top(&lean, "probabilities"));
    assert!(lean.contains("\"expectations\"") && lean.contains("\"counts\""));
    // everything else is the same document, line for line
    let rest: Vec<&str> = full
        .lines()
        .filter(|l| !l.starts_with("  \"statevector\"") && !l.starts_with("  \"probabilities\""))
        .collect();
    assert_eq!(rest, lean.lines().collect::<Vec<_>>());

    let (_, err, ok) = cliq(BELL, &["--no-state"]);
    assert!(!ok);
    assert!(err.contains("--no-state only goes with --json"), "{err}");
}
