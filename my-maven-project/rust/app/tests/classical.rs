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

#[test]
fn a_condition_reads_every_bit_of_a_wide_register() {
    // a register of 65 bits: its value has no bit 64, so that bit must be 0
    for (value, bits) in [(1, "11"), (0, "10")] {
        for size in [64, 65, 130] {
            let src = format!(
                "{HEAD}qreg q[2]; creg c[{size}]; x q[0]; measure q[0] -> c[0];\nif(c=={value}) x q[1];\nmeasure q[1] -> c[1];"
            );
            let want = format!("{{\"{bits}{}\": 50}}", "0".repeat(size - 2));
            assert_eq!(field(&json(&src, &[]), "counts"), want, "{src}");
        }
    }
    let src = format!(
        "{HEAD}qreg q[2]; creg c[65]; x q[0]; measure q[0] -> c[64];\nif(c==1) x q[1];\nmeasure q[1] -> c[1];"
    );
    let want = format!("{{\"{}1\": 50}}", "0".repeat(64));
    assert_eq!(field(&json(&src, &[]), "counts"), want, "{src}");
}

#[test]
fn a_program_has_a_limit_of_bits_and_qubits() {
    let error = |declare: &str| {
        let src = format!("{HEAD}{declare}\nx q[0]; measure q[0] -> c[0];");
        let out = run("p.qasm", &src, &["--json", "--no-state"], "");
        assert!(!out.status.success(), "{declare}");
        String::from_utf8_lossy(&out.stderr).into_owned() + &String::from_utf8_lossy(&out.stdout)
    };
    let bits = "line 4: the program declares more than 100000 classical bits";
    for many in ["100001", "999999999"] {
        let e = error(&format!("qreg q[1];\ncreg c[{many}];"));
        assert!(e.contains(bits), "{e}");
    }
    // the limit is for all registers together
    let e = error("qreg q[1]; creg c[60000];\ncreg d[60000];");
    assert!(e.contains(bits), "{e}");
    let e = error("creg c[1];\nqreg q[999999999];");
    assert!(
        e.contains("line 4: the program declares more than 100000 qubits"),
        "{e}"
    );
    // as many bits as a circuit can have qubits are fine
    let src = format!("{HEAD}qreg q[1]; creg c[100000]; x q[0]; measure q[0] -> c[99999];");
    let want = format!("{{\"{}1\": 50}}", "0".repeat(99_999));
    assert_eq!(field(&json(&src, &[]), "counts"), want);
}

#[test]
fn the_density_matrix_lets_a_measured_qubit_control_later_gates() {
    let density = |body: &str| {
        let src = format!("{HEAD}qreg q[3]; creg c[3]; {body}");
        let args = ["--json", "--no-state", "--shots", "50", "--density"];
        let out = run("p.qasm", &src, &args, "");
        String::from_utf8_lossy(&out.stdout).into_owned() + &String::from_utf8_lossy(&out.stderr)
    };
    for (body, bits) in [
        // only a control
        (
            "x q[0]; measure q[0] -> c[2]; cx q[0],q[1]; measure q[1] -> c[0];",
            "101",
        ),
        // a gate that is symmetric or diagonal does not change what was read either
        (
            "x q[0]; measure q[0] -> c[2]; cz q[1],q[0]; t q[0]; id q[0]; rz(0.3) q[0];",
            "001",
        ),
    ] {
        let j = density(body);
        assert_eq!(field(&j, "counts"), format!("{{\"{bits}\": 50}}"), "{body}");
    }
    for body in [
        "measure q[0] -> c[0]; h q[0];",
        "measure q[0] -> c[0]; cx q[1],q[0];",
        "measure q[0] -> c[0]; swap q[1],q[0];",
        "measure q[0] -> c[0]; rxx(0.3) q[1],q[0];",
    ] {
        let e = density(body);
        assert!(
            e.contains("qubit 0 is used again after the measurement into c[0]"),
            "{body}: {e}"
        );
    }
}

#[test]
fn a_register_without_bits_is_still_a_register() {
    // Qiskit's `get_counts()` writes `1 ` for it
    let src =
        format!("{HEAD}qreg z[0]; qreg q[2]; creg e[0]; creg c[1]; x q[0];\nmeasure q[0] -> c[0];");
    let j = json(&src, &["--bit-order", "qiskit"]);
    assert_eq!(field(&j, "counts"), "{\"1 \": 50}");
    assert_eq!(
        field(&j, "registers"),
        r#"[{"name": "e", "size": 0}, {"name": "c", "size": 1}]"#
    );
    let out = run("p.qasm", &src, &[], "run 50\nexit\n");
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(text.contains("e[] c[0]"), "{text}");
    let out = run("p.qasm", &src, &["--to-cliq"], "");
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(text.contains("# qubits: z = none, q = 0..1\n"), "{text}");
}

/// The program after `cliq --to-qasm` (or `--to-qasm2`), with what it wrote to stderr.
fn exported(src: &str, how: &str) -> (String, String) {
    let out = run("p.qasm", src, &[how], "");
    let err = String::from_utf8_lossy(&out.stderr).into_owned();
    assert!(out.status.success(), "{src}\n{err}");
    (String::from_utf8_lossy(&out.stdout).into_owned(), err)
}

#[test]
fn an_exported_program_counts_like_the_original() {
    for (src, bits, registers) in certain() {
        for how in ["--to-qasm", "--to-qasm2"] {
            if how == "--to-qasm2" && src.contains("if (") {
                continue; // an if block that measures needs OpenQASM 3
            }
            let (text, warnings) = exported(&src, how);
            assert_eq!(warnings, "", "{src}");
            let j = json(&text, &[]);
            assert_eq!(field(&j, "counts"), format!("{{\"{bits}\": 50}}"), "{text}");
            assert_eq!(field(&j, "registers"), registers, "{text}");
        }
    }
}

#[test]
fn an_exported_condition_reads_the_programs_bit() {
    let head = "OPENQASM 3.0;\ninclude \"stdgates.inc\";\nqubit[3] q; ";
    let src = format!(
        "{head}bit[2] c; bit m; x q[0]; c[1] = measure q[0];\nif (c[1]) x q[1]; m = measure q[1]; if (!m) x q[2]; c[0] = measure q[2];"
    );
    let (text, warnings) = exported(&src, "--to-qasm");
    assert_eq!(warnings, "");
    assert!(text.contains("if (c[1] == 1) {"), "{text}");
    assert_eq!(field(&json(&text, &[]), "counts"), "{\"01 1\": 50}");
    // OpenQASM 2 compares whole registers: every bit gets one of its own, in the same order
    let (text, warnings) = exported(&src, "--to-qasm2");
    assert!(warnings.contains("a register of its own"), "{warnings}");
    assert!(text.contains("if(c1==1) x q[1];"), "{text}");
    assert_eq!(field(&json(&text, &[]), "counts"), "{\"0 1 1\": 50}");
    // registers of one bit can stay as they are
    let src =
        format!("{head}bit m; bit k; x q[0]; m = measure q[0];\nif (m) x q[1]; k = measure q[1];");
    let (text, warnings) = exported(&src, "--to-qasm2");
    assert_eq!(warnings, "");
    assert!(
        text.contains("creg m[1];") && text.contains("if(m==1) x q[1];"),
        "{text}"
    );
    assert_eq!(field(&json(&text, &[]), "counts"), "{\"1 1\": 50}");
}

#[test]
fn an_exported_register_never_takes_a_name_that_means_something_else() {
    // `q` is what the export calls the qubits, `end` is a word of OpenQASM 3, `Out` no name in 2
    let src = "OPENQASM 2.0;\ninclude \"qelib1.inc\";\nqreg a[2]; creg q[1]; creg end[1]; x a[0]; measure a[0] -> q[0]; measure a[1] -> end[0];";
    let (text, warnings) = exported(src, "--to-qasm");
    assert!(
        warnings.contains("'q'") && warnings.contains("'end'"),
        "{warnings}"
    );
    assert_eq!(
        field(&json(&text, &[]), "counts"),
        "{\"1 0\": 50}",
        "{text}"
    );
    let src = "OPENQASM 3.0;\ninclude \"stdgates.inc\";\nqubit a; bit Out; x a; Out = measure a;";
    let (text, warnings) = exported(src, "--to-qasm2");
    assert!(warnings.contains("'Out'"), "{warnings}");
    assert_eq!(field(&json(&text, &[]), "counts"), "{\"1\": 50}", "{text}");
}

#[test]
fn a_result_nobody_keeps_stays_out_of_an_exported_program() {
    let src = "OPENQASM 3.0;\ninclude \"stdgates.inc\";\nqubit[2] q; bit c; x q; measure q[0]; c = measure q[1];";
    let (text, _) = exported(src, "--to-qasm");
    assert!(text.contains("\nmeasure q[0];\n"), "{text}");
    assert_eq!(field(&json(&text, &[]), "counts"), "{\"1\": 50}");
    // OpenQASM 2 has no such measurement
    let out = run("p.qasm", src, &["--to-qasm2"], "");
    let err =
        String::from_utf8_lossy(&out.stderr).into_owned() + &String::from_utf8_lossy(&out.stdout);
    assert!(
        !out.status.success() && err.contains("line 3") && err.contains("needs OpenQASM 3"),
        "{err}"
    );
}

#[test]
fn a_converted_program_says_that_it_counts_qubits() {
    let note = "# counts are over the qubits here: CLIQ's MEASURE has no classical bits\n";
    let to_cliq = |src: &str| {
        let out = run("p.qasm", src, &["--to-cliq"], "");
        String::from_utf8_lossy(&out.stdout).into_owned()
    };
    let src = format!("{HEAD}qreg q[2]; creg c[2]; x q[0];\nmeasure q[0] -> c[1];\nfoo q[0];\n");
    let good = src.replace("foo", "x");
    let text = to_cliq(&good);
    assert!(text.contains(note), "{text}");
    let out = run("p.cliq", &text, &["--json", "--shots", "50"], "");
    let j = String::from_utf8_lossy(&out.stdout);
    assert_eq!(field(&j, "counts"), "{\"00\": 50}", "{j}");
    // the lines are still the program's own
    let out = run("p.qasm", &good, &[], "run\nexit\n");
    let steps = String::from_utf8_lossy(&out.stdout);
    assert!(
        steps.contains("L4: MEASURE") && steps.contains("L5: X"),
        "{steps}"
    );
    let out = run("p.qasm", &src, &["--json"], "");
    let err =
        String::from_utf8_lossy(&out.stderr).into_owned() + &String::from_utf8_lossy(&out.stdout);
    assert!(err.contains("line 5"), "{err}");
    // nothing to say when no result is kept
    let text = to_cliq(&format!("{HEAD}qreg q[2]; creg c[2]; x q[0];"));
    assert!(!text.contains("counts"), "{text}");
}
