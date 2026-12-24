//! Counts of OpenQASM programs (ADR-067): over the bits the program measures into, in the order
//! it declares them, on every path that samples shots.

use std::io::Write;
use std::process::{Command, Output, Stdio};

fn run(name: &str, src: &str, args: &[&str], stdin: &str) -> Output {
    static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let id = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("cliq-classical-{}-{id}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join(name), src).unwrap();
    let mut child = Command::new(env!("CARGO_BIN_EXE_cliq"))
        .arg(name)
        .args(args)
        .current_dir(&dir)
        .env("CLIQ_SEED", "1")
        .env("NO_COLOR", "1")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(stdin.as_bytes())
        .unwrap();
    let out = child.wait_with_output().unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    out
}

fn json(src: &str, args: &[&str]) -> String {
    let mut all = vec!["--json", "--shots", "50", "--no-state"];
    all.extend(args);
    let out = run("p.qasm", src, &all, "");
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    assert!(
        out.status.success(),
        "{text}{}",
        String::from_utf8_lossy(&out.stderr)
    );
    text
}

/// The rest of the line that holds `"key": `.
fn field<'a>(json: &'a str, key: &str) -> &'a str {
    let start = format!("\"{key}\": ");
    let at = json
        .find(&start)
        .unwrap_or_else(|| panic!("no {key} in {json}"));
    json[at + start.len()..]
        .lines()
        .next()
        .unwrap()
        .trim_end_matches(',')
}

/// The rows of the prompt's `run 50` table, without colour.
fn table(src: &str) -> Vec<String> {
    let out = run("p.qasm", src, &[], "run 50\nexit\n");
    let text = String::from_utf8_lossy(&out.stdout);
    let mut plain = String::new();
    let mut chars = text.chars();
    while let Some(c) = chars.next() {
        if c == '\u{1b}' {
            chars.by_ref().find(char::is_ascii_alphabetic);
        } else {
            plain.push(c);
        }
    }
    let rows = plain.split("---\n").last().unwrap();
    rows.lines()
        .take_while(|l| l.starts_with("  "))
        .map(|l| {
            let words: Vec<&str> = l.split_whitespace().collect();
            words[..words.len() - 2].join(" ") // without the count and the probability
        })
        .collect()
}

const HEAD: &str = "OPENQASM 2.0;\ninclude \"qelib1.inc\";\n";

/// Programs whose every shot gives the same bits: the program, its counts as `c[0]` first,
/// and the registers.
fn certain() -> Vec<(String, &'static str, &'static str)> {
    let two = |s: &str| format!("{HEAD}{s}");
    let three = |s: &str| format!("OPENQASM 3.0;\ninclude \"stdgates.inc\";\n{s}");
    vec![
        // the bits cross over
        (
            two(
                "qreg q[3]; creg c[3]; x q[0];\nmeasure q[0] -> c[2]; measure q[1] -> c[0]; measure q[2] -> c[1];",
            ),
            "001",
            r#"[{"name": "c", "size": 3}]"#,
        ),
        // two registers, the second one first
        (
            two(
                "qreg q[3]; creg a[2]; creg b[1]; x q[0]; x q[2];\nmeasure q[2] -> b[0]; measure q[0] -> a[1]; measure q[1] -> a[0];",
            ),
            "01 1",
            r#"[{"name": "a", "size": 2}, {"name": "b", "size": 1}]"#,
        ),
        // some of the qubits, in a register with a bit to spare
        (
            two("qreg q[3]; creg c[2]; x q; h q[0]; measure q[2] -> c[0];"),
            "10",
            r#"[{"name": "c", "size": 2}]"#,
        ),
        // one qubit twice, with a gate between
        (
            two(
                "qreg q[1]; creg c[3]; x q[0]; measure q[0] -> c[0]; x q[0]; measure q[0] -> c[2];",
            ),
            "100",
            r#"[{"name": "c", "size": 3}]"#,
        ),
        // the same bit twice: the last one stays
        (
            two("qreg q[2]; creg c[1]; x q[0]; measure q[0] -> c[0]; measure q[1] -> c[0];"),
            "0",
            r#"[{"name": "c", "size": 1}]"#,
        ),
        // whole registers
        (
            three("qubit[2] q; bit[2] c; x q[1]; c = measure q;"),
            "01",
            r#"[{"name": "c", "size": 2}]"#,
        ),
        // in blocks: the branch taken writes, the other does not
        (
            three(
                "qubit[2] q; bit m; bit[2] c; x q[0]; m = measure q[0];\nif (m == 1) { x q[1]; c[1] = measure q[1]; } else { c[0] = measure q[0]; }",
            ),
            "1 01",
            r#"[{"name": "m", "size": 1}, {"name": "c", "size": 2}]"#,
        ),
    ]
}

#[test]
fn counts_are_over_the_programs_own_bits() {
    for (src, bits, registers) in certain() {
        let j = json(&src, &["--memory"]);
        assert_eq!(field(&j, "counts"), format!("{{\"{bits}\": 50}}"), "{src}");
        assert_eq!(field(&j, "registers"), registers, "{src}");
        let memory = vec![format!("\"{bits}\""); 50].join(", ");
        assert_eq!(field(&j, "memory"), format!("[{memory}]"), "{src}");
        // Qiskit's order is the same text from the other end, as its `get_counts` writes it
        let turned: String = bits.chars().rev().collect();
        let j = json(&src, &["--bit-order", "qiskit"]);
        assert_eq!(
            field(&j, "counts"),
            format!("{{\"{turned}\": 50}}"),
            "{src}"
        );
        assert_eq!(table(&src), [bits], "{src}");
        for backend in ["stabilizer", "mps"] {
            let j = json(&src, &["--backend", backend]);
            assert_eq!(
                field(&j, "counts"),
                format!("{{\"{bits}\": 50}}"),
                "{backend}: {src}"
            );
            assert_eq!(field(&j, "registers"), registers, "{backend}: {src}");
        }
    }
}

#[test]
fn the_density_matrix_counts_bits_when_the_end_state_tells_them() {
    for (src, bits, registers) in certain() {
        let src = src.replace("h q[0]; ", "");
        let args = ["--json", "--no-state", "--shots", "50", "--density"];
        let out = run("p.qasm", &src, &args, "");
        let text = String::from_utf8_lossy(&out.stdout);
        let err = String::from_utf8_lossy(&out.stderr);
        if src.contains("if (") {
            assert!(err.contains("'if' or 'while'"), "{src}\n{text}{err}");
        } else if src.contains("x q[0]; measure q[0] -> c[2]") {
            assert!(
                err.contains("qubit 0 is used again after the measurement into c[0]"),
                "{src}\n{text}{err}"
            );
        } else {
            assert_eq!(field(&text, "counts"), format!("{{\"{bits}\": 50}}"));
            assert_eq!(field(&text, "registers"), registers);
        }
    }
}

#[test]
fn qubit_results_stay_per_qubit() {
    let src = format!(
        "{HEAD}qreg q[3]; creg c[2]; x q[0]; x q[1];\nmeasure q[0] -> c[1]; measure q[2] -> c[0];"
    );
    let j = json(&src, &["--qubits", "2,1"]);
    assert_eq!(field(&j, "marginal_counts"), "[[0, 50], [0, 50], [50, 0]]");
    let subset = &j[j.find("\"subset\"").unwrap()..];
    assert_eq!(field(subset, "counts"), "{\"01\": 50}");
    assert_eq!(
        field(&j[j.find("\"shots\"").unwrap()..], "counts"),
        "{\"01\": 50}"
    );
}

#[test]
fn a_program_without_recorded_measurements_counts_its_qubits() {
    for src in [
        format!("{HEAD}qreg q[3]; creg c[1]; x q[1];"),
        "OPENQASM 3.0;\ninclude \"stdgates.inc\";\nqubit[3] q; x q[1]; measure q;".to_string(),
    ] {
        let j = json(&src, &[]);
        assert_eq!(field(&j, "counts"), "{\"010\": 50}", "{src}");
        assert!(!j.contains("registers"), "{j}");
        assert_eq!(table(&src), ["010"], "{src}");
    }
}

#[test]
fn the_prompt_says_which_bits_it_counts() {
    let (src, ..) = &certain()[1];
    let out = run("p.qasm", src, &[], "run 50\nexit\n");
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(text.contains("a[0..1] b[0]"), "{text}");
}

#[test]
fn a_program_can_have_more_bits_than_a_word() {
    let src = format!(
        "{HEAD}qreg q[1]; creg c[100]; x q[0]; measure q[0] -> c[0]; measure q[0] -> c[99];"
    );
    let bits = format!("1{}1", "0".repeat(98));
    assert_eq!(
        field(&json(&src, &[]), "counts"),
        format!("{{\"{bits}\": 50}}")
    );
    assert_eq!(table(&src), [bits]);
}
