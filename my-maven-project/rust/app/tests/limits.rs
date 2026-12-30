//! Limits on nesting and gate width, and messages that repeat a file (ADR-072).

use std::io::Write as _;
use std::process::{Command, Output, Stdio};

fn cliq(name: &str, text: &str, args: &[&str]) -> Output {
    let dir = std::env::temp_dir().join(format!("cliq-limits-{}-{name}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join(name);
    std::fs::File::create(&file)
        .unwrap()
        .write_all(text.as_bytes())
        .unwrap();
    let mut all: Vec<&str> = args.to_vec();
    let path = file.to_str().unwrap();
    all.insert(usize::from(args.first() == Some(&"map")), path);
    let out = Command::new(env!("CARGO_BIN_EXE_cliq"))
        .args(all)
        .stdin(Stdio::null())
        .output()
        .unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    out
}

fn stderr(o: &Output) -> String {
    String::from_utf8_lossy(&o.stderr).into_owned()
}

fn refused(name: &str, text: &str, what: &str) {
    let o = cliq(name, text, &["--json", "--shots", "1"]);
    let said = stderr(&o);
    assert_eq!(o.status.code(), Some(1), "{name}: {said}");
    assert!(said.contains(what), "{name}: {said}");
}

fn accepted(name: &str, text: &str) {
    let o = cliq(name, text, &["--json", "--shots", "1"]);
    assert!(o.status.success(), "{name}: {}", stderr(&o));
}

fn nest(open: &str, n: usize, inside: &str, close: &str) -> String {
    format!("{}{inside}{}", open.repeat(n), close.repeat(n))
}

const DEEP: &str = "nested more than 200 deep";
const BLOCKS: &str = "blocks are nested more than 64 deep";

#[test]
fn deep_expressions_are_refused_with_their_line() {
    let p = nest("(", 50_000, "1", ")");
    let signs = nest("-", 50_000, "1", "");
    let cases = [
        format!("MATRIX: M = [{p}, 0, 0, 1]\nH [] [0]\n"),
        format!("MATRIX: M = [{signs}, 0, 0, 1]\nH [] [0]\n"),
        format!(
            "MATRIX: M = [{}1, 0, 0, 1]\nH [] [0]\n",
            "2^".repeat(50_000)
        ),
        format!("Rx({p}) [] [0]\n"),
        format!("U3({p},0,0) [] [0]\n"),
        format!("H [] [{p}]\n"),
        format!("H [] [{signs}]\n"),
        format!("DEFINE n = {p}\nH [] [n]\n"),
        format!("for i [range({p})]:\n X [] [0]\nend\n"),
        format!(
            "MEASURE [0]\nif {}:\n X [] [0]\nend\n",
            nest("(", 50_000, "[0]==1", ")")
        ),
    ];
    for (k, text) in cases.iter().enumerate() {
        refused(&format!("deep{k}.cliq"), text, DEEP);
    }
    refused("line.cliq", &format!("H [] [0]\nH [] [{p}]\n"), "Line 2:");
    // each DEFINE is shallow and the line they add up to is not
    let a = nest("(", 150, "0", ")");
    let b = nest("(", 150, "a", ")");
    refused("sum.cliq", &format!("DEFINE a = {a}\nH [] [{b}]\n"), DEEP);
    accepted("ok.cliq", &format!("H [] [{}]\n", nest("(", 200, "0", ")")));
}

#[test]
fn a_long_chain_of_conditions_runs() {
    let chain = vec!["[0]==0"; 100_000].join(" && ");
    accepted(
        "chain.cliq",
        &format!("MEASURE [0]\nif {chain}:\n X [] [1]\nend\n"),
    );
}

#[test]
fn deep_blocks_are_refused() {
    for (k, open) in [
        "if [0]==0:\n",
        "for [1]:\n",
        "while [0]==1:\n",
        "WITH a=1:\n",
    ]
    .iter()
    .enumerate()
    {
        let text = nest(open, 20_000, "X [] [0]\n", "end\n");
        let o = cliq(
            &format!("b{k}.cliq"),
            &format!("MEASURE [0]\n{text}"),
            &["--json", "--shots", "1"],
        );
        // other blocks inside WITH are refused already; either way it is a plain error
        assert_eq!(o.status.code(), Some(1), "{open}: {}", stderr(&o));
    }
    let ifs = |n| {
        format!(
            "MEASURE [0]\n{}",
            nest("if [0]==0:\n", n, "X [] [0]\n", "end\n")
        )
    };
    accepted("if64.cliq", &ifs(64));
    refused("if65.cliq", &ifs(65), BLOCKS);
    refused(
        "for65.cliq",
        &nest("for [1]:\n", 65, "X [] [0]\n", "end\n"),
        BLOCKS,
    );
    // a macro adds its own blocks to those around the call
    let m = format!(
        "MACRO M[q]:\n{}endmacro\n{}",
        nest("for [1]:\n", 40, "X [] [q]\n", "end\n"),
        nest("for [1]:\n", 40, "M [0]\n", "end\n")
    );
    refused("macro.cliq", &m, BLOCKS);
}

#[test]
fn deep_openqasm_is_refused() {
    let head = "OPENQASM 3.0;\nqubit[1] q;\nbit[1] c;\n";
    let p = nest("(", 50_000, "1", ")");
    refused("p.qasm", &format!("{head}rx({p}) q[0];\n"), DEEP);
    refused(
        "s.qasm",
        &format!("{head}rx(1{}) q[0];\n", "+1".repeat(50_000)),
        DEEP,
    );
    let not = "!".repeat(50_000);
    refused("n.qasm", &format!("{head}if ({not}c[0]) x q[0];\n"), DEEP);
    let ifs = nest("if (c[0]==0) {", 20_000, "x q[0];", "}");
    refused("if.qasm", &format!("{head}{ifs}\n"), BLOCKS);
    // a wide register compared with a value is one condition over many qubits
    accepted(
        "wide.qasm",
        "OPENQASM 3.0;\nqubit[1] q;\nbit[50000] c;\nif (c == 0) x q[0];\n",
    );
}

#[test]
fn a_very_wide_gate_is_not_routed() {
    let list = |from: usize, n: usize| {
        let v: Vec<String> = (0..n).map(|k| (from + k).to_string()).collect();
        v.join(",")
    };
    let gate = |controls| format!("CHIP line 200\nX [{}] [100]\n", list(0, controls));
    let o = cliq("w65.cliq", &gate(64), &["map"]);
    let said = stderr(&o);
    assert_eq!(o.status.code(), Some(1), "{said}");
    assert!(
        said.contains("line 2: this gate acts on 65 qubits"),
        "{said}"
    );
    // one-qubit gates on many targets are not one wide gate
    let o = cliq(
        "h.cliq",
        &format!("CHIP line 200\nH [] [{}]\n", list(0, 100)),
        &["map"],
    );
    assert!(o.status.success(), "{}", stderr(&o));
}

#[test]
fn messages_do_not_repeat_control_characters() {
    let cases = [
        ("g.cliq", "\u{1b}]0;x\u{7} [] [0]\n"),
        ("c.cliq", "CHIP \u{1b}[2Jx\nH [] [0]\n"),
        ("m.cliq", "CHIP line 3\nMAP \u{1b}[2J->0\nH [] [0]\n"),
        ("w.cliq", "\u{1b}[2Jfoo bar\nH [] [0]\n"),
        (
            "q.qasm",
            "OPENQASM 2.0;\nqreg q[1];\ninclude \"\u{1b}[2J\";\n",
        ),
    ];
    for (name, text) in cases {
        let o = cliq(name, text, &["--json", "--shots", "1"]);
        let said = stderr(&o);
        assert!(
            !said.contains("\u{1b}]") && !said.contains("\u{1b}[2J"),
            "{said:?}"
        );
        assert!(!said.contains('\u{7}'), "{said:?}");
        assert!(said.contains("\\x1b"), "{name}: {said}");
    }
}

#[test]
fn noise_rates_in_json_read_as_written() {
    let o = cliq(
        "j.cliq",
        "CHIP line 3\nNOISE LINK 0-1 = 0.3\nX [0] [2]\n",
        &["map", "--json"],
    );
    let said = String::from_utf8_lossy(&o.stdout).into_owned();
    assert!(
        said.contains("0.3") && !said.contains("0.30000001"),
        "{said}"
    );
}

#[test]
fn a_closed_pipe_is_not_a_crash() {
    let mut child = Command::new(env!("CARGO_BIN_EXE_cliq"))
        .args(["check", "--list"])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    drop(child.stdout.take());
    let o = child.wait_with_output().unwrap();
    assert!(!stderr(&o).contains("panicked"), "{}", stderr(&o));
}

#[test]
fn a_long_else_if_chain_is_not_nesting() {
    let head = "OPENQASM 3.0;\nqubit[2] q;\nbit[1] c;\nc[0] = measure q[0];\n";
    let arms = "else if (c==1) { x q[0]; }\n".repeat(300);
    let text = format!("{head}if (c==1) {{ x q[0]; }}\n{arms}else {{ x q[1]; }}\n");
    accepted("chain.qasm", &text);
    // and what --to-cliq prints runs as it is
    let o = cliq("to.qasm", &text, &["--to-cliq"]);
    assert!(o.status.success(), "{}", stderr(&o));
    accepted("again.cliq", &String::from_utf8(o.stdout).unwrap());
}
