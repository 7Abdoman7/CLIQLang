//! Line numbers are those of the user's own file (ADR-066): in every step, message and mark in
//! the editor, through loops, blocks, `WITH`, macros, comments, empty lines and OpenQASM.

use std::io::Write;
use std::process::{Command, Stdio};

/// `cliq FILE ARGS` with `keys` typed at the prompt: stdout and stderr, without colour.
fn cliq(name: &str, src: &str, args: &[&str], keys: &str) -> (String, String) {
    static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let id = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("cliq-lines-{}-{id}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join(name), src).unwrap();
    let mut child = Command::new(env!("CARGO_BIN_EXE_cliq"))
        .args(args.iter().filter(|a| COMMANDS.contains(a)))
        .arg(name)
        .args(args.iter().filter(|a| !COMMANDS.contains(a)))
        .current_dir(&dir)
        .env("CLIQ_SEED", "1")
        .env("CLIQ_COLOR", "never")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let _ = child.stdin.take().unwrap().write_all(keys.as_bytes());
    let out = child.wait_with_output().unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    let text = |b: &[u8]| {
        let (mut plain, mut chars) = (String::new(), std::str::from_utf8(b).unwrap().chars());
        while let Some(c) = chars.next() {
            if c == '\u{1b}' {
                chars.by_ref().find(char::is_ascii_alphabetic);
            } else {
                plain.push(c);
            }
        }
        plain
    };
    (text(&out.stdout), text(&out.stderr))
}

const COMMANDS: [&str; 2] = ["explain", "preflight"];

/// The line number of every step a `run` shows, the steps inside blocks included.
fn lines_of(name: &str, src: &str) -> Vec<usize> {
    let (out, err) = cliq(name, src, &[], "run\nexit\n");
    assert!(out.contains("Final State Vector"), "{src}\n{out}\n{err}");
    out.lines()
        .filter(|l| {
            l.contains("--> Applying") || l.contains("] -> L") || l.starts_with("      -> L")
        })
        .map(|l| {
            let at = l
                .rfind(": L")
                .unwrap_or_else(|| l.find("-> L").unwrap() + 1);
            let digits = &l[at + 3..];
            digits[..digits.find(':').unwrap()].parse().unwrap()
        })
        .collect()
}

#[test]
fn a_step_shows_the_line_it_was_written_on() {
    for (what, src, want) in [
        (
            "each pass of a loop, past comments and empty lines",
            "# a loop\nfor [2]:\n\n  # flip\n  H [0]\n  X [1]  # and this\nend\nX [0]\n",
            vec![2, 5, 6, 2, 5, 6, 8],
        ),
        (
            "a loop in a loop",
            "for i [0,1]:\n  H [i]\n\n  for [2]:\n    X [i]\n  end\n  Z [i]\nend\n",
            vec![1, 2, 4, 5, 4, 5, 7, 1, 2, 4, 5, 4, 5, 7],
        ),
        (
            "an if",
            "X [0]\nMEASURE [0]\nif [0] == 1:\n\n  # yes\n  X [1]\n\n  Z [1]\nend\nH [0]\n",
            vec![1, 2, 3, 6, 8, 10],
        ),
        (
            "a while with an if and a loop inside",
            "while [0] == 0:\n\n  X [0]\n  if [0] == 0:\n    # inner\n    Z [0]\n  end\n  for [2]:\n\n    X [1]\n  end\n  MEASURE [0]\nend\n",
            vec![1, 3, 4, 6, 8, 10, 8, 10, 12, 1],
        ),
        (
            "WITH",
            "WITH a=0, b=1:\n\n  H [a]\n  # copy\n  X [a] [b]\nend\nZ [0]\n",
            vec![3, 5, 7],
        ),
        (
            "blocks in a loop",
            "for i [0,1]:\n  WITH q=2:\n\n    X [q]\n  end\n  if [i] == 0:\n\n    X [i]\n  end\n  ORACLE [0,1] [2] [3]\nend\n",
            vec![1, 4, 6, 8, 10, 1, 4, 6, 8, 10],
        ),
        (
            "macros show the line in their definition",
            "MACRO BELL[a, b]:\n  # entangle\n  H [a]\n\n  X [a] [b]\nend\nBELL [0, 1]\nZ [0]\nBELL [1, 2]\n",
            vec![3, 5, 8, 3, 5],
        ),
        (
            "a macro in a macro in a loop",
            "MACRO FLIP[q]:\n  X [q]\nend\nMACRO TWO[p]:\n\n  FLIP [p]\n  for [2]:\n    H [p]\n  end\nend\nfor [2]:\n  TWO [0]\nend\n",
            vec![11, 2, 7, 8, 7, 8, 11, 2, 7, 8, 7, 8],
        ),
        (
            "break and continue",
            "for i [0,1,2]:\n\n  X [i]\n  if [0] == 0:\n    # out\n    break\n  end\nend\nH [0]\n",
            vec![1, 3, 4, 6, 9],
        ),
    ] {
        assert_eq!(lines_of("c.cliq", src), want, "{what}:\n{src}");
    }
}

/// A line with a mistake, put in every kind of block: the message names that line.
#[test]
fn a_mistake_is_reported_on_its_own_line() {
    let mistakes = [
        "FOO [1]",
        "H [abc]",
        "H [1,1]",
        "X [1] [1]",
        "SWAP [0]",
        "CX [0]",
        "Rx(1/0) [0]",
        "U3(1) [0]",
        "ORACLE [0,1] [1] [1]",
        "ORACLE [0] [1] [x]",
        "BIG [0]",
        "for [99999999]:\nend",
        "WITH a=range(3):\nend",
    ];
    // {} is the line with the mistake; comments and empty lines before it on purpose
    let places = [
        "H [0]\n{}\n",
        "for [2]:\n\n  # c\n  H [0]\n  {}\nend\n",
        "for i [0,1]:\n  for [2]:\n    # c\n\n    {}\n  end\nend\n",
        "WITH a=1:\n  # c\n\n  {}\nend\n",
        "if [0] == 0:\n  # c\n\n  H [0]\n  {}\nend\n",
        "while [0] == 1:\n\n  {}\nend\n",
        "for [3]:\n  if [0] == 0:\n\n    X [0]\n    # c\n    {}\n  end\nend\n",
        "if [0] == 0:\n  # c\n  while [0] == 1:\n\n    {}\n  end\nend\n",
        "MACRO M[q]:\n  # c\n\n  H [q]\n  {}\nend\nH [0]\nM [0] # the call\n",
        "MACRO M[q]:\n\n  for [2]:\n    # c\n    {}\n  end\nend\nfor [2]:\n  M [0] # the call\nend\n",
    ];
    for place in places {
        for mistake in mistakes {
            // the matrix is on line 1, so everything moves down by one
            let src = format!("MATRIX: BIG = [0 1 0 0 1 0 0 0 0 0 1 0 0 0 0 1]\n{place}");
            let line = 1 + src[..src.find("{}").unwrap()].matches('\n').count();
            let src = src.replace("{}", mistake);
            let (error, _) = cliq::api::diagnose(&src);
            let error = error.unwrap_or_else(|| panic!("no error in\n{src}"));
            let named: Vec<&str> = error
                .split("line ")
                .skip(1)
                .map(|t| t.split(|c: char| !c.is_ascii_digit()).next().unwrap())
                .filter(|n| !n.is_empty())
                .collect();
            let mut want = vec![line.to_string()];
            if let Some(call) = src.find("# the call") {
                // in a macro the call may be what is wrong: its line comes second
                want.push((1 + src[..call].matches('\n').count()).to_string());
            }
            assert_eq!(named, want, "{error}\n{src}");
        }
    }
    // a wrong call is a mistake in the call, not in the macro
    let src = "MACRO M[a, b]:\n  X [a] [b]\nend\nfor [2]:\n\n  M [0]\nend\n";
    let (error, _) = cliq::api::diagnose(src);
    assert!(error.as_ref().unwrap().contains("at line 6"), "{error:?}");
    // a wrong value is found where the macro uses it; the calls that led there are named after
    let src = "MACRO IN[a]:\n  H [a]\nend\nMACRO OUT[b]:\n  IN [b]\nend\nX [0]\nOUT [x]\n";
    let (error, _) = cliq::api::diagnose(src);
    let error = error.unwrap();
    let at = |s: &str| error.find(s).unwrap_or_else(|| panic!("{s}: {error}"));
    assert!(at("line 2") < at("IN was called on line 5"));
    assert!(at("IN was called on line 5") < at("OUT was called on line 8"));
}

/// A skipped line is named by its own number too.
#[test]
fn a_warning_names_its_own_line() {
    let src = "MACRO M[q]:\n\n  # c\n  break\n  H [q]\nend\nM [0]\nnot a gate\n";
    let (error, warnings) = cliq::api::diagnose(src);
    assert_eq!(error, None);
    assert_eq!(
        warnings,
        [
            "Warning: Unrecognized syntax on line 4: break",
            "Warning: Unrecognized syntax on line 8: not a gate"
        ]
    );
}

// ---- OpenQASM ------------------------------------------------------------------------------------

const QASM: &str = r#"OPENQASM 3.0;
include "stdgates.inc";

// a comment
gate pair a, b {
  s a;

  cx a, b;
}
qubit[3] q;
bit[2] c;
x q[0]; z q[0];
pair
  q[0], q[1];
c[0] = measure q[0];
if (c[0] == 1) {

  x q[1];
} else {
  z q[1];
}
rccx q[0], q[1], q[2];
negctrl @ x q[0], q[1];
"#;

#[test]
fn an_openqasm_step_shows_the_openqasm_line() {
    // the lines of `pair` are those of its definition, a built-in gate's are the call's
    let mut want = vec![12, 12, 6, 8, 15, 16, 18, 19];
    want.extend([22; 9]);
    want.extend([23; 3]);
    assert_eq!(lines_of("c.qasm", QASM), want, "{QASM}");
    // the step that keeps an untouched qubit belongs to its declaration
    let src = "OPENQASM 2.0;\nqreg q[1];\nqreg r[1];\ncreg c[1];\nU(0,0,0) q[0];\n";
    assert_eq!(lines_of("c.qasm", src), [3, 5]);
}

#[test]
fn an_openqasm_mistake_names_the_openqasm_line() {
    let head = "OPENQASM 3.0;\nqubit[3] q;\nbit[3] c;\n";
    for (bad, line) in [
        ("\n\nfoo q[0];\n", 6),
        ("\nx q[7];\nh q[0];\n", 5),
        ("h q[0];\nqubit q;\n\nh q[0];\n", 5),
        ("bit c;\n\n\nh q[0];\n", 4),
        ("gate g a, a {\n h a;\n}\n\nh q[0];\n", 4),
        ("cx q[0],\n q[0];\n", 4),
        ("\nif (c == 2) {\n reset q[0];\n}\n", 6),
        ("gate g a {\n h a;\n foo a;\n}\n\ng q[0];\n", 6),
        ("\necr q[1], q[1];\n", 5),
        ("OPENQASM 3.0;\n", 4),
    ] {
        let (_, err) = cliq("c.qasm", &format!("{head}{bad}"), &[], "exit\n");
        assert!(
            err.contains(&format!("OpenQASM line {line}: ")),
            "{bad}\n{err}"
        );
    }
    // messages from the simulators, from `explain` and from the hardware checks
    let src = "OPENQASM 2.0;\ninclude \"qelib1.inc\";\nqreg q[2];\ncreg c[2];\nh q[0];\n\n// not Clifford\nt q[0];\nmeasure q[0] -> c[0];\nif (c == 1) x q[1];\n";
    let (_, err) = cliq("c.qasm", src, &["--backend", "stabilizer", "--json"], "");
    assert!(err.contains("line 8"), "{err}");
    let (out, _) = cliq("c.qasm", src, &["explain"], "");
    for step in [
        "1. line 5: H",
        "2. line 8: T",
        "3. line 9: measure",
        "4. line 10: If",
    ] {
        assert!(out.contains(step), "{step}\n{out}");
    }
    let (out, err) = cliq(
        "c.qasm",
        src,
        &["preflight", "--device", "ionq:simulator"],
        "",
    );
    assert!(format!("{out}{err}").contains("line 10"), "{out}{err}");
    // `recompile` reads the file again, with its lines
    let (out, _) = cliq("c.qasm", src, &[], "recompile\nf\nexit\n");
    assert!(out.contains("L5: H"), "{out}");
}

// ---- the words that close a block ----------------------------------------------------------------

/// `end` closes any block and `endfor`, `endif`, `endwhile`, `endwith` their own kind, however
/// the blocks are nested.
#[test]
fn every_block_closes_with_end_or_its_own_word() {
    let blocks = [
        ("for [2]:", "endfor"),
        ("if [0] == 0:", "endif"),
        ("while [0] == 1:", "endwhile"),
        ("WITH a=1:", "endwith"),
    ];
    let mut wrong = Vec::new();
    for outer in blocks {
        for middle in blocks {
            for inner in blocks {
                let build = |closers: [&str; 3]| {
                    format!(
                        "{}\n{}\n{}\nX [1]\n{}\nH [1]\n{}\nT [1]\nH [2]\n{}\nY [2]\n",
                        outer.0, middle.0, inner.0, closers[0], closers[1], closers[2]
                    )
                };
                let plain = cliq::api::simulate(&build(["end"; 3]), 1, None, &[], false);
                for k in 1..8 {
                    let pick = |bit: usize, own| if k >> bit & 1 == 1 { own } else { "end" };
                    let src = build([pick(0, inner.1), pick(1, middle.1), pick(2, outer.1)]);
                    let run = cliq::api::simulate(&src, 1, None, &[], false);
                    match (&plain, run) {
                        (Ok(a), Ok(b)) => assert_eq!(a.statevector, b.statevector, "{src}"),
                        (Err(_), Err(_)) => {}
                        (_, other) => wrong.push(format!("{src}-> {:?}\n", other.err())),
                    }
                }
            }
        }
    }
    assert!(
        wrong.is_empty(),
        "{} wrong:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
}

/// A closing word for a block that is not open is still a mistake.
#[test]
fn a_wrong_closing_word_is_an_error() {
    for src in [
        "for [2]:\nX [0]\nendif\n",
        "if [0] == 0:\nX [0]\nendwhile\n",
        "if [0] == 0:\nfor [2]:\nX [0]\nendif\nend\n",
        "while [0] == 1:\nX [0]\nendfor\n",
    ] {
        assert!(cliq::api::diagnose(src).0.is_some(), "{src}");
    }
}
