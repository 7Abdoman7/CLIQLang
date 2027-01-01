//! Circuits above 24 qubits at the prompt, chip files, imported and exported mappings, and
//! `cliq map --routed` (ADR-073).

use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use cliq::api;

/// A folder of its own for one test, removed when it ends.
struct Dir(PathBuf);

impl Dir {
    fn new(name: &str, files: &[(&str, &str)]) -> Dir {
        let dir = std::env::temp_dir().join(format!("cliq-wide-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        for (file, text) in files {
            let path = dir.join(file);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, text).unwrap();
        }
        Dir(dir)
    }

    fn cliq(&self, args: &[&str], keys: &str) -> (i32, String, String) {
        run_in(&self.0, args, keys)
    }
}

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn run_in(dir: &Path, args: &[&str], keys: &str) -> (i32, String, String) {
    let mut child = Command::new(env!("CARGO_BIN_EXE_cliq"))
        .args(args)
        .current_dir(dir)
        .env("HOME", dir)
        .env("CLIQ_HOME", dir)
        .env("XDG_CONFIG_HOME", dir)
        .env("APPDATA", dir)
        .env("CLIQ_COLOR", "never")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    // a run that fails at once does not read its input
    let _ = child.stdin.take().unwrap().write_all(keys.as_bytes());
    let out = child.wait_with_output().unwrap();
    (
        out.status.code().unwrap_or(-1),
        plain(&out.stdout),
        plain(&out.stderr),
    )
}

/// The text without its colour codes: the prompt paints whatever `CLIQ_COLOR` says.
fn plain(bytes: &[u8]) -> String {
    let text = String::from_utf8_lossy(bytes);
    let mut parts = text.split('\u{1b}');
    let mut out = parts.next().unwrap_or("").to_string();
    for part in parts {
        out.push_str(part.split_once('m').map_or("", |p| p.1));
    }
    out
}

/// q0 and q29 sit three SWAPs apart on the line.
const WIDE: &str = "CHIP line 30\nMAP 0->5, 29->1\nH [0]\nX [0] [29]\n";

#[test]
fn a_wide_circuit_opens_without_a_state() {
    let d = Dir::new("open", &[("w.cliq", WIDE)]);
    let (code, out, _) = d.cliq(
        &["w.cliq"],
        "f\nf\nb\nf\nf\nf\nf\nf\nstate\nrun\nrun 10\nfrun\nrrun\nshow 0\nexpect Z0\ndraw\nmap\nr\nmap auto\nhelp\nexit\n",
    );
    assert_eq!(code, 0, "{out}");
    assert_eq!(out.matches("is not simulated. draw").count(), 1, "{out}");
    assert!(out.contains("Step 2/5: L4: [route] SWAP"), "{out}");
    assert!(out.contains("Step 5/5: L4: X C[0] T[29]"), "{out}");
    assert!(out.contains("Back over Step 2:"), "{out}");
    assert_eq!(out.matches("needs the state").count(), 7, "{out}");
    assert!(out.contains("Circuit: 30 qubits"), "{out}");
    assert!(out.contains("Chip: line 30"), "{out}");
    assert!(!out.contains("State Vector"), "{out}");
}

#[test]
fn the_widest_design_circuit_and_one_past_it() {
    // 2^1024 amplitudes would not fit anywhere: opening this shows that none are made
    let d = Dir::new(
        "limit",
        &[
            ("w.cliq", "H [0]\nX [0] [1023]\n"),
            ("o.cliq", "H [0]\nX [0] [1024]\n"),
        ],
    );
    let (code, out, _) = d.cliq(&["w.cliq"], "f\nf\nstats\nestimate\nexplain\nexit\n");
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("Step 2/2"), "{out}");
    for args in [&["o.cliq"][..], &["draw", "o.cliq"]] {
        let (code, _, err) = d.cliq(args, "");
        assert_eq!(code, 1);
        assert!(err.contains("at most 1024"), "{err}");
    }
}

#[test]
fn draw_is_a_command_and_the_one_shot_runs_still_refuse() {
    let d = Dir::new(
        "draw",
        &[("w.cliq", WIDE), ("s.cliq", "H [0]\nX [0] [1]\n")],
    );
    let (code, out, _) = d.cliq(&["draw", "w.cliq", "60"], "");
    assert!(code == 0 && out.contains("q29"), "{out}");
    let (code, out, _) = d.cliq(&["draw", "s.cliq"], "");
    assert!(code == 0 && out.starts_with("Circuit: 2 qubits"), "{out}");
    for args in [
        &["w.cliq", "--json"][..],
        &["w.cliq", "--expect", "Z0"],
        &["w.cliq", "--json", "--shots", "3"],
    ] {
        let (code, _, err) = d.cliq(args, "");
        assert!(code == 1 && err.contains("at most 24"), "{args:?} {err}");
    }
    // a wrong line in a wide circuit is reported as that line
    std::fs::write(d.0.join("x.cliq"), "H [0]\nX [0] [29]\nH [a]\n").unwrap();
    let (code, _, err) = d.cliq(&["x.cliq"], "");
    assert!(code == 1 && err.contains("line 3"), "{err}");
}

#[test]
fn recompile_goes_from_narrow_to_wide() {
    let d = Dir::new("again", &[("w.cliq", "H [0]\n")]);
    let mut child = Command::new(env!("CARGO_BIN_EXE_cliq"))
        .arg("w.cliq")
        .current_dir(&d.0)
        .env("CLIQ_COLOR", "never")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let mut stdin = child.stdin.take().unwrap();
    // the prompt is there before the file changes
    let mut stdout = child.stdout.take().unwrap();
    let mut seen = Vec::new();
    let mut byte = [0u8; 1];
    while !seen.ends_with(b"cliq> ") {
        std::io::Read::read_exact(&mut stdout, &mut byte).unwrap();
        seen.push(byte[0]);
    }
    std::fs::write(d.0.join("w.cliq"), "H [0]\nH [39]\n").unwrap();
    stdin.write_all(b"recompile\nf\nstate\nexit\n").unwrap();
    drop(stdin);
    let mut rest = String::new();
    std::io::Read::read_to_string(&mut stdout, &mut rest).unwrap();
    assert!(child.wait().unwrap().success(), "{rest}");
    assert!(rest.contains("uses 40 qubits"), "{rest}");
    assert!(rest.contains("needs the state"), "{rest}");
}

/// The line 0-1-2 in every format, with the chip's own numbering.
#[test]
fn every_chip_format_gives_the_same_links() {
    let files = [
        (
            "qiskit.json",
            r#"{"n_qubits": 3, "coupling_map": [[0,1],[1,0],[2,1]]}"#,
        ),
        ("list.json", "[[1,0],[1,2],[0,1]]"),
        (
            "tket.json",
            r#"{"nodes":[["node",[0]],["node",[1]],["node",[2]]],"links":[{"link":[["node",[0]],["node",[1]]],"weight":1},{"link":[["node",[1]],["node",[2]]],"weight":1}]}"#,
        ),
        (
            "braket.json",
            r#"{"paradigm":{"qubitCount":3,"connectivity":{"fullyConnected":false,"connectivityGraph":{"0":["1"],"1":["0","2"]}}}}"#,
        ),
        (
            "part.json",
            r#"{"fullyConnected":false,"connectivityGraph":{"1":["0","2"]}}"#,
        ),
        ("pairs.txt", "# a line\n0-1, 1-2 # two\n"),
    ];
    let d = Dir::new("formats", &files);
    for (name, _) in files {
        let path = d.0.join(name);
        let m = api::mapping(
            "X [0] [2]\n",
            Some(path.to_str().unwrap()),
            Some("0->0,2->2"),
        )
        .unwrap_or_else(|e| panic!("{name}: {e}"));
        assert_eq!(m.links, vec![(0, 1), (1, 2)], "{name}");
        assert_eq!((m.chip_qubits, m.swaps), (3, 1), "{name}");
    }
}

#[test]
fn device_numbers_are_kept_and_gaps_stay_unused() {
    let d = Dir::new("gaps", &[("g.txt", "3-4, 4-7\n")]);
    let chip = d.0.join("g.txt");
    // q1 has no two-qubit gate: it must not be put on a number that is no qubit
    let m = api::mapping("H [1]\nX [0] [2]\n", chip.to_str(), None).unwrap();
    assert_eq!(m.chip_qubits, 8);
    assert!(
        m.mapping.iter().all(|p| [3, 4, 7].contains(p)),
        "{:?}",
        m.mapping
    );
    let e = api::mapping("H [3]\nX [0] [2]\n", chip.to_str(), None);
    assert!(e.err().unwrap().contains("has 3 qubits"));
}

#[test]
fn a_chip_line_stays_in_its_folder_and_shows_nothing_of_a_file() {
    let d = Dir::new(
        "safe",
        &[
            ("in/c.cliq", "CHIP file sub/c.txt\nX [0] [1]\n"),
            ("in/sub/c.txt", "0-1\n"),
            ("out.txt", "0-1\n"),
            ("secret.json", r#"{"password": "hunter2"}"#),
            ("secret.txt", "hunter2\n"),
        ],
    );
    // from another folder: the circuit's folder counts
    let (code, out, err) = d.cliq(&["map", "in/c.cliq"], "");
    assert!(code == 0 && out.contains("file sub/c.txt"), "{out}{err}");
    let outside = d.0.join("out.txt");
    for name in [
        "../out.txt",
        "sub/../../out.txt",
        outside.to_str().unwrap(),
        "C:\\c.txt",
    ] {
        std::fs::write(
            d.0.join("in/bad.cliq"),
            format!("CHIP file {name}\nH [0]\n"),
        )
        .unwrap();
        let (code, _, err) = d.cliq(&["in/bad.cliq"], "");
        assert!(code == 1 && err.contains("is not allowed"), "{name}: {err}");
    }
    for file in ["secret.json", "secret.txt"] {
        std::fs::write(d.0.join("s.cliq"), format!("CHIP file {file}\nH [0]\n")).unwrap();
        for args in [
            &["s.cliq"][..],
            &["map", "in/c.cliq", "--chip", file],
            &["map", "in/c.cliq", "--map", file],
        ] {
            let (code, out, err) = d.cliq(args, "");
            assert!(
                code == 1 && !format!("{out}{err}").contains("hunter2"),
                "{err}"
            );
        }
    }
}

#[test]
fn a_text_without_a_file_says_what_to_do_when_the_chip_is_needed() {
    let src = "CHIP file c.txt\nH [0]\nX [0] [1]\n";
    // the chip changes no result, so the run and the drawing still work
    assert!(api::simulate(src, 1, None, &[], false).is_ok());
    assert!(api::diagram(src).contains("\"qubits\""));
    let e = api::mapping(src, None, None).err().unwrap();
    assert!(e.contains("--chip") && e.contains("line 1"), "{e}");
    assert!(api::mapping(src, Some("line 2"), None).is_ok());
}

#[test]
fn layouts_come_in_and_go_out() {
    let d = Dir::new(
        "layout",
        &[
            ("c.cliq", "CHIP line 5\nH [0]\nX [0] [1]\n"),
            // Qiskit lists the ancillas after the circuit's qubits
            ("list.json", "[4, 3, 0, 1, 2]"),
            ("object.json", r#"{"0": 4, "1": 3}"#),
        ],
    );
    for file in ["list.json", "object.json"] {
        let (code, out, err) = d.cliq(
            &["map", "c.cliq", "--map", file, "--save-layout", "back.json"],
            "",
        );
        assert!(code == 0 && out.contains("q0 on 4, q1 on 3"), "{out}{err}");
        assert_eq!(
            std::fs::read_to_string(d.0.join("back.json")).unwrap(),
            "[4, 3]\n"
        );
    }
    let (code, _, err) = d.cliq(&["map", "c.cliq", "--save-layout", "./c.cliq"], "");
    assert!(code == 1 && err.contains("would overwrite"), "{err}");
    assert!(
        std::fs::read_to_string(d.0.join("c.cliq"))
            .unwrap()
            .starts_with("CHIP")
    );
}

#[test]
fn a_routed_program_is_counted_and_checked() {
    let qasm =
        "OPENQASM 3.0;\ninclude \"stdgates.inc\";\nsx $0;\ncx $0, $1;\nswap $1, $2;\ncx $0, $4;\n";
    let program = api::Program {
        text: qasm,
        qasm: true,
    };
    let r = api::routed(program, "line 5").unwrap();
    assert_eq!(r.chip_qubits, 5);
    assert_eq!(r.qubits_used, vec![0, 1, 2, 4]);
    assert_eq!(
        (r.two_qubit_gates, r.swaps, r.depth, r.ok),
        (3, 1, 3, false)
    );
    assert_eq!(r.off_link.len(), 1);
    assert_eq!(
        (r.off_link[0].line, r.off_link[0].qubits.clone()),
        (6, vec![0, 4])
    );
    // the program's own name for the gate
    assert_eq!(r.off_link[0].gate, "cx");
    assert_eq!(
        api::routed_json(&r),
        r#"{"chip":"line 5","chip_qubits":5,"qubits_used":[0,1,2,4],"two_qubit_gates":3,"swaps":1,"depth":3,"off_link":[{"line":6,"gate":"cx","qubits":[0,4]}],"ok":false}"#
    );
    assert!(api::routed(program, "full 5").unwrap().ok);
    let e = api::routed(program, "line 3").err().unwrap();
    assert!(e.contains("no chip qubit 4"), "{e}");
    let d = Dir::new("routed", &[("r.qasm", qasm)]);
    let (code, out, _) = d.cliq(&["map", "r.qasm", "--routed", "--chip", "line 5"], "");
    assert!(code == 1 && out.contains("line 6: cx on 0, 4"), "{out}");
    let (code, _, _) = d.cliq(&["map", "r.qasm", "--routed", "--chip", "full 5"], "");
    assert_eq!(code, 0);
}

#[test]
fn calls_that_only_parse_read_wide_circuits() {
    let src = "H [0]\nX [0] [30]\n";
    assert_eq!(api::qubits(src), Ok(31));
    assert_eq!(api::diagnose(src).0, None);
    assert!(api::diagram(src).contains("\"qubits\":31"));
    let edit = r#"{"op":"insert","gate":"H","targets":[40]}"#;
    assert!(api::diagram_edit(src, edit).contains("H [40]"));
    // a narrow circuit cannot be edited past what the simulator takes
    assert!(api::diagram_edit("H [0]\n", edit).contains("qubits 0 to 23"));
    assert!(api::diagram_prefix(src, 1).contains("\"ok\":true"));
    assert!(api::cliq_to_qasm(src, true).unwrap().0.contains("q[30]"));
    // simulation still refuses, after a parse-only call too
    let e = api::simulate(src, 1, None, &[], false).err().unwrap();
    assert!(e.contains("at most 24"), "{e}");
    assert!(
        api::qubits("H [1024]\n")
            .err()
            .unwrap()
            .contains("at most 1024")
    );
}

#[test]
fn a_chip_line_is_followed_for_a_call_that_names_its_file() {
    let d = Dir::new("folder", &[("c.txt", "0-1\n")]);
    let src = "CHIP file c.txt\nX [0] [1]\n";
    let file = d.0.join("x.cliq");
    let m = api::in_folder_of(&file, || api::mapping(src, None, None)).unwrap();
    assert_eq!(m.chip, "file c.txt");
    // and only for that call
    assert!(api::mapping(src, None, None).is_err());
}

#[cfg(unix)]
#[test]
fn a_link_cannot_lead_a_chip_line_out_of_the_folder() {
    let d = Dir::new("link", &[("out.txt", "0-1\n"), ("in/real.txt", "0-1\n")]);
    std::os::unix::fs::symlink(d.0.join("out.txt"), d.0.join("in/away.txt")).unwrap();
    std::os::unix::fs::symlink("real.txt", d.0.join("in/near.txt")).unwrap();
    let read = |name: &str| {
        let src = format!("CHIP file {name}\nX [0] [1]\n");
        api::in_folder_of(d.0.join("in/c.cliq"), || api::mapping(&src, None, None))
    };
    assert!(read("near.txt").is_ok());
    let e = read("away.txt").err().unwrap();
    assert!(e.contains("outside the circuit's folder"), "{e}");
}

#[test]
fn a_gate_or_measurement_on_a_gap_is_reported() {
    let r = api::routed("H [2]\nMEASURE [2]\nH [0]\n", "links 0-1, 1-3").unwrap();
    let off: Vec<_> = r
        .off_link
        .iter()
        .map(|o| (o.line, o.gate.as_str()))
        .collect();
    assert_eq!(off, [(1, "H"), (2, "MEASURE")]);
    assert!(!r.ok);
    assert!(api::routed("H [0]\n", "line 1").unwrap().ok);
}

/// A 2x2 grid of pytket nodes: numbered in the order of their indices, not as listed.
#[test]
fn pytket_grid_nodes_are_numbered_in_sorted_order() {
    let node = |r: u8, c: u8| format!(r#"["gridNode",[{r},{c},0]]"#);
    let link = |a: String, b: String| format!(r#"{{"link":[{a},{b}],"weight":1}}"#);
    let text = format!(
        r#"{{"nodes":[{},{},{},{}],"links":[{},{},{}]}}"#,
        node(1, 1),
        node(0, 0),
        node(1, 0),
        node(0, 1),
        link(node(0, 0), node(0, 1)),
        link(node(0, 0), node(1, 0)),
        link(node(1, 0), node(1, 1)),
    );
    let d = Dir::new("grid", &[("g.json", &text)]);
    let chip = d.0.join("g.json");
    let m = api::mapping("H [0]\n", chip.to_str(), None).unwrap();
    assert_eq!(m.links, vec![(0, 1), (0, 2), (2, 3)]);
}

fn program(text: &str) -> api::Program<'_> {
    api::Program { text, qasm: true }
}

#[test]
fn routed_adds_no_gate_of_its_own() {
    // three qubits declared, the last unused, and a register as wide as the chip
    let qasm = "OPENQASM 2.0;\ninclude \"qelib1.inc\";\nqreg q[3];\ncx q[0],q[1];\n";
    let d = Dir::new(
        "phantom",
        &[("c.json", r#"{"coupling_map":[[0,1]],"n_qubits":3}"#)],
    );
    let chip = d.0.join("c.json");
    let r = api::routed(program(qasm), chip.to_str().unwrap()).unwrap();
    assert!(r.ok, "{}", api::routed_json(&r));
    assert_eq!((r.qubits_used.clone(), r.depth), (vec![0, 1], 1));
    // a register larger than the chip is fine while its extra qubits stay unused
    let wide = qasm.replace("q[3]", "q[9]");
    assert!(api::routed(program(&wide), "line 2").unwrap().ok);
}

#[test]
fn routed_counts_a_gate_as_the_program_writes_it() {
    let qasm = "OPENQASM 3.0;\ninclude \"stdgates.inc\";\ngate ecr a, b { s a; sx b; cx a, b; x a; }\ngate rzz(p0) a, b { cx a, b; rz(p0) b; cx a, b; }\necr $0, $1;\nrzz(0.1) $1, $2;\n";
    let r = api::routed(program(qasm), "line 3").unwrap();
    assert_eq!((r.two_qubit_gates, r.depth, r.swaps, r.ok), (2, 2, 0, true));
    // off the chip's links: the line of each call, not of the definition
    let off = api::routed(program(&qasm.replace("$1;", "$2;")), "line 3").unwrap();
    assert_eq!(off.off_link.len(), 1);
    assert_eq!(
        (off.off_link[0].line, off.off_link[0].gate.as_str()),
        (5, "ecr")
    );
    // a gate wider than a device's is opened up, and its gates name the call
    let three = "OPENQASM 3.0;\ninclude \"stdgates.inc\";\ngate g a, b, c { cx a, b; cx b, c; }\ng $0, $2, $3;\n";
    let r = api::routed(program(three), "line 4").unwrap();
    assert_eq!(
        (r.two_qubit_gates, r.off_link.len(), r.off_link[0].line),
        (2, 1, 4)
    );
    // a program that does not read is still refused
    let bad = "OPENQASM 3.0;\ngate g a, b { nothing a; }\ng $0, $1;\n";
    assert!(api::routed(program(bad), "line 2").is_err());
}

#[test]
fn a_device_string_keeps_numbers_as_its_file_does() {
    let src = "H [0]\nH [1]\nH [2]\nH [3]\nX [0] [1]\n";
    let tket = r#"{"nodes":[["node",[10]],["node",[11]],["node",[12]],["node",[13]]],"links":[{"link":[["node",[10]],["node",[11]]],"weight":1},{"link":[["node",[11]],["node",[12]]],"weight":1},{"link":[["node",[12]],["node",[13]]],"weight":1}]}"#;
    let d = Dir::new("device", &[("a.json", tket)]);
    let file = api::mapping(src, d.0.join("a.json").to_str(), None).unwrap();
    let text = api::mapping(src, Some("device 10-11, 11-12, 12-13"), None).unwrap();
    assert_eq!(file.mapping, text.mapping);
    assert!(text.mapping.iter().all(|&p| p >= 10), "{:?}", text.mapping);
    // qubits named alone are real: used once the joined ones run out, never before
    let five = "device 0-1, 1-2, 3, 4";
    let m = api::mapping("H [4]\nX [0] [1]\n", Some(five), None).unwrap();
    assert_eq!(m.chip_qubits, 5);
    let mut at = m.mapping.clone();
    at.sort_unstable();
    assert_eq!(at, [0, 1, 2, 3, 4]);
    let m = api::mapping("H [2]\nX [0] [1]\n", Some(five), None).unwrap();
    assert!(m.mapping.iter().all(|&p| p < 3), "{:?}", m.mapping);
    assert!(api::routed("H [4]\n", five).unwrap().ok);
    assert!(!api::routed("H [3]\n", "device 0-1, 4").unwrap().ok);
    assert!(api::mapping("H [0]\n", Some("device 0-0"), None).is_err());
    // `links` stays as it was: every number below the highest is a qubit to place on
    let m = api::mapping("H [2]\nX [0] [1]\n", Some("links 0-1, 3-4"), None).unwrap();
    assert_eq!(m.mapping, [0, 1, 2]);
}

#[test]
fn pytket_fully_connected_has_no_links() {
    let d = Dir::new(
        "allpairs",
        &[(
            "f.json",
            r#"{"nodes":[["fcNode",[0]],["fcNode",[1]],["fcNode",[2]]]}"#,
        )],
    );
    let m = api::mapping("H [0]\n", d.0.join("f.json").to_str(), None).unwrap();
    assert_eq!(m.links, vec![(0, 1), (0, 2), (1, 2)]);
}

#[test]
fn a_long_list_of_pairs_is_counted_in_messages() {
    let pairs: Vec<String> = (0..200).map(|i| format!("{i}-{}", i + 1)).collect();
    let chip = format!("links {}", pairs.join(", "));
    let e = api::mapping("H [300]\n", Some(&chip), None).err().unwrap();
    assert!(e.contains("links (200 pairs) has 201 qubits"), "{e}");
}

#[test]
fn a_wide_circuit_says_what_is_wrong_with_its_chip() {
    let d = Dir::new(
        "badchip",
        &[
            ("c.cliq", "CHIP line 5\nH [30]\n"),
            ("m.cliq", "MAP 0->1\nH [30]\n"),
        ],
    );
    let (_, _, said) = d.cliq(&["map", "c.cliq"], "");
    assert!(said.contains("the chip is too small"), "{said}");
    for (file, words) in [
        ("c.cliq", "the chip is too small"),
        ("m.cliq", "needs a CHIP line"),
    ] {
        for args in [&[file][..], &["draw", file]] {
            let (code, _, err) = d.cliq(args, "");
            assert!(code == 1 && err.contains(words), "{args:?} {err}");
        }
    }
}

#[test]
fn draw_takes_knobs_and_refuses_a_picture_too_big() {
    let d = Dir::new(
        "big",
        &[
            ("k.cliq", "Ry(@) [0]\n"),
            (
                "m.cliq",
                "H [1023]\nfor [20000]:\n    X [0] [1023]\nendfor\n",
            ),
            ("w.cliq", "H [30]\nfor [2001]:\n    H [0]\nendfor\n"),
        ],
    );
    let (code, out, err) = d.cliq(&["draw", "k.cliq"], "");
    assert!(code == 0 && out.contains("Ry(@)"), "{out}{err}");
    for file in ["m.cliq", "w.cliq"] {
        let (code, out, err) = d.cliq(&["draw", file], "");
        assert!(
            code == 1 && out.is_empty() && err.contains("too big"),
            "{err}"
        );
        let (_, out, _) = d.cliq(&[file], "draw\nhelp\nexit\n");
        assert!(
            out.contains("too big") && out.contains("Go to the next gate"),
            "{out}"
        );
        for gone in [
            "Run full circuit",
            "show <qubits>",
            "  state",
            "frun",
            "expect <obs>",
        ] {
            assert!(
                !out.split("Available commands")
                    .nth(1)
                    .unwrap()
                    .contains(gone),
                "{gone}: {out}"
            );
        }
    }
}

#[test]
fn a_saved_layout_keeps_off_the_circuits_own_chip_file() {
    let d = Dir::new(
        "keep",
        &[
            ("c.cliq", "CHIP file own.txt\nH [0]\nX [0] [1]\n"),
            ("own.txt", "0-1\n"),
        ],
    );
    let (code, _, err) = d.cliq(
        &[
            "map",
            "c.cliq",
            "--chip",
            "line 3",
            "--save-layout",
            "own.txt",
        ],
        "",
    );
    assert!(code == 1 && err.contains("would overwrite"), "{err}");
    let (code, _, err) = d.cliq(&["map", "c.cliq", "--save-layout", "--json"], "");
    assert!(code == 1 && err.contains("needs a value"), "{err}");
    assert!(!d.0.join("--json").exists());
    assert_eq!(
        std::fs::read_to_string(d.0.join("own.txt")).unwrap(),
        "0-1\n"
    );
}

#[test]
fn noise_files_go_with_chip_files_and_wide_circuits() {
    let bell = "H [0]\nCNOT [0,2]\n";
    let rates = "DEP CNOT = 0.02\nLINK 0-1 = 0.3\n";
    let inline = format!("CHIP line 3\nNOISE DEP CNOT = 0.02\nNOISE LINK 0-1 = 0.3\n{bell}");
    let d = Dir::new(
        "noise",
        &[
            ("in/bell.cliq", bell),
            ("in/inline.cliq", &inline),
            (
                "in/lines.cliq",
                &format!("CHIP file chip.txt\nNOISE FROM \"dev.noise\"\n{bell}"),
            ),
            ("in/chip.txt", "0-1\n1-2\n"),
            ("in/dev.noise", rates),
            (
                "in/wide.cliq",
                "CHIP line 30\nH [0]\nX [0] [29]\nNOISE FROM \"dev.noise\"\n",
            ),
        ],
    );
    // the same rates on the same chip, however both are given: the same density matrix
    let rho = |args: &[&str]| {
        let mut all = args.to_vec();
        all.extend(["--density", "--json", "--seed", "1"]);
        let (code, out, err) = d.cliq(&all, "");
        assert_eq!(code, 0, "{err}");
        out
    };
    let expected = rho(&["in/inline.cliq"]);
    assert_eq!(rho(&["in/lines.cliq"]), expected);
    let flags = [
        "in/bell.cliq",
        "--chip",
        "in/chip.txt",
        "--noise",
        "in/dev.noise",
    ];
    assert_eq!(rho(&flags), expected);
    assert_ne!(rho(&["in/bell.cliq"]), expected);

    // a wide circuit is drawn and mapped with its noise file, found beside it
    for command in ["draw", "map"] {
        let (code, _, err) = d.cliq(&[command, "in/wide.cliq"], "");
        assert_eq!(code, 0, "{command}: {err}");
    }
    let (code, out, err) = d.cliq(&["in/wide.cliq"], "exit\n");
    assert_eq!(code, 0, "{err}");
    assert!(out.contains("Noise depolarization for CNOT"), "{out}");
    // and so is it through the api, which Python calls
    let file = d.0.join("in/wide.cliq");
    let src = std::fs::read_to_string(&file).unwrap();
    let n = api::in_folder_of(&file, || api::qubits(src.as_str()));
    assert_eq!(n, Ok(30));
}

#[test]
fn noise_over_time_goes_with_chip_files() {
    // device numbers 10 to 13: the SWAPs, and the clock, are those of the same line by hand
    let d = Dir::new(
        "time",
        &[
            ("c.cliq", "H [0]\nCNOT [0,2]\nX [1]\n"),
            ("chip.txt", "10-11\n11-12\n12-13\n"),
            ("t.noise", "T1 = 1us\nIDLE = 0.05\nLINK 10-11 = 0.1\n"),
        ],
    );
    let rho = |chip: &str| {
        let args = [
            "c.cliq",
            "--noise",
            "t.noise",
            "--chip",
            chip,
            "--density",
            "--json",
            "--seed",
            "1",
        ];
        let (code, out, err) = d.cliq(&args, "");
        assert_eq!(code, 0, "{err}");
        out
    };
    assert_eq!(rho("chip.txt"), rho("device 10-11, 11-12, 12-13"));
}

#[test]
fn the_noise_report_and_real_chips_go_with_chip_files_and_wide_circuits() {
    let d = Dir::new(
        "report",
        &[
            (
                "in/c.cliq",
                "CHIP file chip.txt\nH [0]\nCNOT [0,2]\nNOISE LINK 0-1 = 0.2\n",
            ),
            ("in/chip.txt", "0-1\n1-2\n"),
            ("in/wide.cliq", "NOISE FROM ibm_fez\nH [0]\nCNOT [0,29]\n"),
        ],
    );
    // the chip file is found beside the circuit, from another folder too
    let (code, out, err) = d.cliq(&["noise", "in/c.cliq"], "");
    assert_eq!(code, 0, "{err}");
    assert!(out.contains("Total variation distance"), "{out}");
    // a real chip's noise on a wide circuit: drawn and mapped, no report
    let (code, out, err) = d.cliq(&["draw", "in/wide.cliq"], "");
    assert_eq!(code, 0, "{err}");
    assert!(out.contains("from ibm_fez"), "{out}");
    let (code, out, err) = d.cliq(&["map", "in/wide.cliq"], "");
    assert_eq!(code, 0, "{err}");
    assert!(out.contains("Chip: ibm_fez"), "{out}");
    let (code, _, err) = d.cliq(&["noise", "in/wide.cliq"], "");
    assert!(code == 1 && err.contains("at most 24"), "{err}");
    // and it is not the noise of a chip from a file
    let args = ["in/c.cliq", "--noise", "ibm_fez", "--json"];
    let (code, _, err) = d.cliq(&args, "");
    assert!(code == 1 && err.contains("write 'CHIP ibm_fez'"), "{err}");
}
