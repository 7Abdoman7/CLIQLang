use super::*;
use crate::native::{C, api, parse_circuit, tools};

const STAR: &str = "H [0]\nX [0] [1]\nX [0] [2]\nX [0] [3]\n";

fn star(head: &str) -> String {
    format!("{head}\n{STAR}")
}

fn state(c: &Circuit, seed: u64) -> Vec<C> {
    tools::final_run(c, seed).state.amps
}

fn close(a: C, b: C) -> bool {
    (a.re - b.re).abs() < 1e-9 && (a.im - b.im).abs() < 1e-9
}

/// The mapped OpenQASM, read back and simulated, is the circuit's state with each circuit
/// qubit at the chip qubit it ended on.
fn same_on_the_chip(src: &str) -> String {
    let circuit = parse_circuit(src).expect("parses");
    let on = resolve(&circuit, &Ask::default()).unwrap().unwrap();
    let physical = route(&circuit, &on, true).unwrap();
    // every gate on the chip is on joined qubits
    let graph = on.chip.graph();
    for_each_group(&physical.ops, &mut |op, g| {
        if g.len() == 2 {
            assert!(graph.linked(g[0], g[1]), "{} {g:?}\n{src}", op.gate);
        } else if g.len() > 2 {
            let joined = g.iter().all(|&a| g.iter().any(|&b| graph.linked(a, b)));
            assert!(joined, "{g:?}\n{src}");
        }
    });
    let (qasm, _) = qasm_of(&circuit, &Ask::default(), true).unwrap();
    let (back, _) = api::parse(Program {
        text: &qasm,
        qasm: true,
    })
    .unwrap_or_else(|e| panic!("{e}\n{qasm}"));
    let (n, m) = (circuit.qubits, on.chip.n);
    assert_eq!(back.qubits, m, "{qasm}");
    for seed in 1..=8 {
        let want = state(&circuit, seed);
        let got = state(&back, seed);
        let mut seen = 0.0;
        for (i, a) in want.iter().enumerate() {
            let mut j = 0;
            for q in 0..n {
                if i >> (n - 1 - q) & 1 == 1 {
                    j |= 1 << (m - 1 - physical.end[q]);
                }
            }
            assert!(
                close(*a, got[j]),
                "amplitude {i} seed {seed}\n{src}\n{qasm}"
            );
            seen += got[j].mag2();
        }
        assert!((seen - 1.0).abs() < 1e-9, "{qasm}");
    }
    qasm
}

#[test]
fn a_bad_map_costs_more_than_a_good_one() {
    let swaps = |head: &str| api::mapping(&star(head), None, None).unwrap().swaps;
    assert_eq!(swaps("CHIP line 4\nMAP 0->0, 1->1, 2->2, 3->3"), 2);
    assert_eq!(swaps("CHIP line 4\nMAP 0->1, 1->0"), 1);
    assert_eq!(swaps("CHIP line 4"), 1);
    assert_eq!(swaps("CHIP full 4"), 0);
    let m = api::mapping(&star("CHIP line 4\nMAP 0->1"), None, None).unwrap();
    assert_eq!((m.how.as_str(), m.mapping[0]), ("mixed", 1));
    assert_eq!(m.map_line, map_text(&m.mapping));
    assert_eq!((m.depth_before, m.two_qubit_gates), (4, 3));
}

#[test]
fn chip_and_map_from_outside_win() {
    let src = star("CHIP line 2\nMAP 0->1");
    assert!(parse_circuit(&src).is_none(), "too small on its own");
    let m = api::mapping(&src, Some("line 4"), Some("0->2")).unwrap();
    assert_eq!((m.chip.as_str(), m.mapping[0]), ("line 4", 2));
    // a mapping for an OpenQASM file, which has no lines for it
    let qasm = "OPENQASM 2.0;\ninclude \"qelib1.inc\";\nqreg q[3];\nh q[0];\ncx q[0],q[2];\n";
    let program = Program {
        text: qasm,
        qasm: true,
    };
    let m = api::mapping(program, Some("line 3"), Some("0->0, 1->1, 2->2")).unwrap();
    assert_eq!(m.swaps, 1);
    assert!(
        api::mapping(program, None, None)
            .unwrap_err()
            .contains("no CHIP")
    );
}

#[test]
fn mistakes_are_named_with_their_line() {
    let why = |src: &str| api::mapping(src, None, None).unwrap_err();
    for (head, part) in [
        ("MAP 0->1", "MAP on line 1 needs a CHIP line"),
        ("CHIP line 4\nMAP 0->1, 1->1", "chip qubit 1 is used twice"),
        (
            "CHIP line 4\nMAP 0->1, 0->2",
            "circuit qubit 0 is placed twice",
        ),
        ("CHIP line 4\nMAP 0->9", "there is no chip qubit 9"),
        ("CHIP line 4\nMAP 7->0", "there is no circuit qubit 7"),
        ("CHIP line 4\nMAP x->0", "'x->0' is not a pair"),
        ("CHIP line 3", "CHIP on line 1: the chip is too small"),
        ("CHIP triangle 4", "CHIP on line 1: unknown chip"),
        ("CHIP ibm_nowhere", "no map of 'ibm_nowhere'"),
        ("CHIP line 4\nCHIP line 5", "a second CHIP line"),
        ("CHIP links 0-1, 2-3", "not connected on links 0-1, 2-3"),
        ("CHIP grid 2", "grid is written RxC"),
    ] {
        let e = why(&star(head));
        assert!(e.contains(part), "{head}: {e}");
    }
    assert!(api::diagnose("CHIP line 1\nX [0] [1]\n").0.is_some());
}

#[test]
fn simulation_does_not_see_the_chip() {
    let body = "H [0]\nX [0] [2]\nMEASURE [0]\nif [0] == 1:\n    X [1] [3]\nendif\nRy(0.3) [3]\nX [3] [0]\n";
    let with = format!("CHIP line 4\nMAP 0->3, 1->0, 2->1, 3->2\n{body}");
    let run = |s: &str| {
        let r = api::simulate(s, 7, Some(200), &[], false).unwrap();
        (r.statevector, r.samples, r.measured)
    };
    assert_eq!(run(&with), run(body));
    // the prompt's steps with the SWAPs in them end in the same state
    let circuit = parse_circuit(&with).unwrap();
    let on = resolve(&circuit, &Ask::default()).unwrap().unwrap();
    let shown = marked(&circuit, &on).unwrap();
    assert!(shown.ops.len() > circuit.ops.len());
    for seed in 1..6 {
        assert!(
            state(&shown, seed)
                .iter()
                .zip(state(&circuit, seed))
                .all(|(a, b)| close(*a, b))
        );
    }
}

#[test]
fn a_file_without_a_chip_is_as_before() {
    let circuit = parse_circuit(STAR).unwrap();
    assert!(circuit.design.chip.is_none());
    assert!(resolve(&circuit, &Ask::default()).unwrap().is_none());
    // a macro may still be called MAP
    let c = parse_circuit("MACRO MAP [a]:\n    X [a]\nend\nMAP [1]\n").unwrap();
    assert_eq!(c.ops.len(), 1);
}

#[test]
fn the_mapped_program_is_the_same_circuit_on_the_chip() {
    same_on_the_chip(&star("CHIP line 5\nMAP 0->0, 1->1, 2->2, 3->3"));
    for chip in [
        "line 5",
        "ring 5",
        "grid 2x3",
        "star 5",
        "links 0-1, 1-2, 1-3, 3-4",
    ] {
        same_on_the_chip(&format!(
            "CHIP {chip}\nH [0,1,2]\nRy(0.4) [3]\nX [0,1] [3]\nSWAP [] [0,3]\nRZZ(0.7) [] [1,3]\nH [2] [0,4]\nX [0,2,4] [1]\nX [4] [1]\nSWAP [3] [0,4]\nRy(1.1) [0]\n"
        ));
    }
}

#[test]
fn swaps_inside_blocks_and_loops_are_undone() {
    let block = same_on_the_chip(
        "CHIP line 4\nMAP 0->0, 1->1, 2->2, 3->3\nH [0]\nH [1]\nMEASURE [1]\nif [1] == 1:\n    X [0] [3]\nendif\nX [0] [2]\n",
    );
    let inside = block.split('{').nth(1).unwrap().split('}').next().unwrap();
    assert_eq!(inside.matches("swap").count(), 4, "{block}");
    let m = api::mapping(
        "CHIP line 3\nMAP 0->0, 1->1, 2->2\nH [0]\nfor i [3]:\n    X [0] [2]\n    MEASURE [1]\n    if [1] == 0:\n        break\n    endif\n    X [1] [2]\nendfor\nX [0] [2]\n",
        None,
        None,
    )
    .unwrap();
    assert!(m.steps.iter().any(|s| s.gate == "UNDO"));
    // whatever `break` skips, the last gate finds the qubits where they started
    let last = m.steps.last().unwrap();
    assert_eq!(
        (last.gate.as_str(), last.swaps.clone()),
        ("CX", vec![(0, 1)])
    );
}

#[test]
fn a_program_with_its_own_bits_keeps_them() {
    let qasm = "OPENQASM 3.0;\ninclude \"stdgates.inc\";\nqubit[3] q;\nbit[2] out;\nx q[0];\nout[1] = measure q[0];\nif (out[1] == 1) {\n  cx q[0], q[2];\n}\ncx q[0], q[2];\nout[0] = measure q[2];\n";
    let program = Program {
        text: qasm,
        qasm: true,
    };
    let text = api::mapped_qasm(program, Some("line 4"), None).unwrap();
    assert!(
        text.contains("qubit[4] q;") && text.contains("bit[2] out;"),
        "{text}"
    );
    let records = |p: Program| api::simulate(p, 3, Some(20), &[], false).unwrap().records;
    assert_eq!(
        records(program),
        records(Program {
            text: &text,
            qasm: true
        }),
        "{text}"
    );
}

#[test]
fn every_bundled_map_draws_as_a_grid() {
    for &(name, _, n, _) in ibm_maps::IBM {
        let chip = Chip::parse(name).unwrap();
        let cells = chip.cells().unwrap_or_else(|| panic!("{name}"));
        assert_eq!(cells.len(), n);
        for &(a, b) in &chip.links {
            let (a, b) = (cells[a], cells[b]);
            assert_eq!(
                a.0.abs_diff(b.0) + a.1.abs_diff(b.1),
                1,
                "{name} {a:?} {b:?}"
            );
        }
        let mut all = cells.clone();
        all.sort_unstable();
        all.dedup();
        assert_eq!(all.len(), n, "{name}: two qubits in one place");
        assert!(
            chip.positions()
                .iter()
                .all(|p| (0.0..=1.0).contains(&p.0) && (0.0..=1.0).contains(&p.1))
        );
    }
    assert_eq!(chips().len(), SHAPES.len() + ibm_maps::IBM.len());
}

#[test]
fn define_names_label_the_qubits() {
    let src = "CHIP line 3\nDEFINE alice = 0\nDEFINE bob = 2\nDEFINE turns = 1\nMAP bob->0\nfor [turns]:\n    H [alice]\nendfor\nX [alice] [bob]\n";
    let m = api::mapping(src, None, None).unwrap();
    assert_eq!(m.names, ["q0 alice", "q1", "q2 bob"]);
    assert_eq!(m.mapping[2], 0);
}

#[test]
fn saving_the_map_touches_one_line() {
    let text = "# mine\r\nCHIP line 3\r\n  MAP 0->0   # first try\r\nH [0]\r\n";
    let (new, no) = with_map_line(text, 3, 2, "MAP 0->2").unwrap();
    assert_eq!(no, 3);
    assert_eq!(
        new,
        "# mine\r\nCHIP line 3\r\n  MAP 0->2   # first try\r\nH [0]\r\n"
    );
    let (new, no) = with_map_line("CHIP line 3\nH [0]\n", 0, 1, "MAP 0->2").unwrap();
    assert_eq!((new.as_str(), no), ("CHIP line 3\nMAP 0->2\nH [0]\n", 2));
    let (new, _) = with_map_line("H [0]\nCHIP line 3", 0, 2, "MAP 0->2").unwrap();
    assert_eq!(new, "H [0]\nCHIP line 3\nMAP 0->2");
    assert!(with_map_line("H [0]\n", 1, 0, "MAP 0->0").is_none());
}

#[test]
fn saving_twice_with_a_move_between_keeps_one_map_line() {
    let path = std::env::temp_dir().join(format!("cliq-save-{}.cliq", std::process::id()));
    let mut loaded = "CHIP line 3\nH [0]\nX [0] [2]\n".to_string();
    std::fs::write(&path, &loaded).unwrap();
    let base = parse_circuit(&loaded).unwrap();
    let (mut board, _, _) = Board::new(&base, Ask::default());
    let file = path.to_str().unwrap();
    for args in ["save", "2 0", "save"] {
        match board.command(&base, args, file, false, &mut loaded) {
            Reply::Moved(new, _, _) => board = *new,
            Reply::Text(_) => {}
            Reply::Problem(e) => panic!("{e}"),
        }
    }
    let text = std::fs::read_to_string(&path).unwrap();
    std::fs::remove_file(path).unwrap();
    assert_eq!(text.matches("MAP").count(), 1, "{text}");
    assert_eq!(text, loaded);
    assert!(parse_circuit(&text).is_some(), "{text}");
}

/// The prompt's steps with their SWAPs, run and compared with the plain circuit.
fn same_when_marked(src: &str) -> Circuit {
    let circuit = parse_circuit(src).unwrap_or_else(|| panic!("{src}"));
    let on = resolve(&circuit, &Ask::default()).unwrap().unwrap();
    let shown = marked(&circuit, &on).unwrap();
    for seed in 1..=6 {
        let (want, got) = (state(&circuit, seed), state(&shown, seed));
        assert!(
            want.iter().zip(&got).all(|(a, b)| close(*a, *b)),
            "seed {seed}\n{src}"
        );
    }
    shown
}

#[test]
fn break_in_nested_loops_skips_the_same_steps() {
    same_when_marked(
        "CHIP line 3\nMAP 0->0, 1->1, 2->2\nfor [2]:\n  for [1]:\n    if [0] == 1:\n      break\n    end\n    X [0] [2]\n  endfor\n  X [1]\n  break\nendfor\n",
    );
    for (a, b) in [
        ("break", "break"),
        ("continue", "break"),
        ("break", "continue"),
    ] {
        for flip in ["I [0]", "X [0]"] {
            same_when_marked(&format!(
                "CHIP line 4\nMAP 0->0, 1->1, 2->2, 3->3\n{flip}\nMEASURE [0]\nfor [3]:\n  X [1] [3]\n  for [2]:\n    for [2]:\n      X [0] [2]\n      if [0] == 1:\n        {a}\n      end\n      X [3] [0]\n    endfor\n    X [1]\n    if [0] == 0:\n      {b}\n    end\n    X [2] [0]\n  endfor\n  X [2]\n  {a}\nendfor\nX [0] [3]\n"
            ));
        }
    }
}

/// The counts of the mapped OpenQASM are those of the plain export.
fn same_counts_when_mapped(src: &str) {
    let circuit = parse_circuit(src).unwrap_or_else(|| panic!("{src}"));
    let (plain, _) = super::super::qasm::export(&circuit, true).unwrap();
    let mapped = api::mapped_qasm(src, None, None).unwrap();
    let records = |text: &str| {
        let program = Program { text, qasm: true };
        api::simulate(program, 11, Some(64), &[], false).map(|r| r.records)
    };
    let Ok(want) = records(&plain) else {
        return; // a program CLIQ cannot read back even without a chip
    };
    let got = records(&mapped).unwrap_or_else(|e| panic!("{e}\n{src}\n{mapped}"));
    assert_eq!(want, got, "{src}\n{mapped}");
}

#[test]
fn measured_qubits_keep_their_place_in_a_circuit_with_conditions() {
    let repro = "CHIP line 4\nMAP 0->0,1->3,2->2\nH [2]\nMEASURE [0]\nif [0] == 1:\nMEASURE [0]\nH [2]\nMEASURE [2]\nwhile [2] == 1:\nX [0] [1,2]\nX [0,1] [2]\nH [] [1,0]\nRx(1.441) [0]\nH [2]\nMEASURE [2]\nendwhile\nendif\nH [] [1,0]\nfor [2]:\nMEASURE [2]\nendfor\nX [0,1] [2]\nX [0] [2,1]\n";
    same_counts_when_mapped(repro);
    same_when_marked(repro);
    // random circuits with measurements and blocks
    let mut seed = 7u64;
    let mut pick = move |n: u64| {
        seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
        (seed >> 33) % n
    };
    for _ in 0..150 {
        let mut src = "CHIP line 5\nMAP 0->0, 1->4, 2->2, 3->1\n".to_string();
        let mut open = 0;
        for _ in 0..14 {
            let a = pick(4);
            let b = (a + 1 + pick(3)) % 4;
            let c = (0..4).find(|&c| c != a && c != b).unwrap();
            let line = match pick(9) {
                0 => format!("H [{a}]"),
                1 => format!("Ry(1.1) [{a}]"),
                2 => format!("X [{a}] [{b}]"),
                3 => format!("X [{a}] [{b},{c}]"),
                4 => format!("MEASURE [{a}]"),
                5 => format!("MEASURE [{a},{b}]"),
                6 if open < 2 => {
                    open += 1;
                    format!("MEASURE [{a}]\nif [{a}] == 1:")
                }
                7 if open > 0 => {
                    open -= 1;
                    "end".to_string()
                }
                _ => format!("SWAP [] [{a},{b}]"),
            };
            src.push_str(&line);
            src.push('\n');
        }
        for _ in 0..open {
            src.push_str("H [0]\nend\n");
        }
        src.push_str("MEASURE [0,1,2,3]\n");
        same_counts_when_mapped(&src);
        same_when_marked(&src);
    }
}

#[test]
fn a_gate_on_two_targets_is_cut_where_a_swap_comes_between() {
    let src = "CHIP line 4\nMAP 0->0,1->1,2->2,3->3\nH [0]\nX [0] [1,3]\n";
    let shown = same_when_marked(src);
    let steps: Vec<String> = shown.ops.iter().map(Op::label).collect();
    assert!(steps[1].contains("X C[0] T[1]"), "{steps:?}");
    assert!(
        steps[2].contains("[route]") && steps[3].contains("[route]"),
        "{steps:?}"
    );
    assert!(steps[4].contains("X C[0] T[3]"), "{steps:?}");
    // no SWAP between them: the line stays one step
    let shown = same_when_marked("CHIP star 4\nX [0] [1,3]\n");
    assert_eq!(shown.ops.len(), 1);
    // the controls' noise comes once, as for the line written whole
    let noisy = format!("NOISE DEP = 0.3\nNOISE BITFLIP = 0.2\n{src}");
    same_when_marked(&noisy);
    let plain = noisy.replace("CHIP line 4\nMAP 0->0,1->1,2->2,3->3\n", "");
    let (a, b) = (
        parse_circuit(&plain).unwrap(),
        parse_circuit(&noisy).unwrap(),
    );
    let on = resolve(&b, &Ask::default()).unwrap().unwrap();
    let b = marked(&b, &on).unwrap();
    for seed in 0..40 {
        assert!(
            state(&a, seed)
                .iter()
                .zip(state(&b, seed))
                .all(|(a, b)| close(*a, b)),
            "seed {seed}"
        );
    }
}

#[test]
fn too_many_swaps_are_refused() {
    let src = "CHIP line 1024\nMAP 0->0,1->1023,2->512\nfor i [range(10000)]:\n  X [0] [1]\n  X [0] [2]\nendfor\n";
    let e = api::mapping(src, None, None).unwrap_err();
    assert!(e.contains("more than 100000 SWAPs"), "{e}");
    assert!(api::mapped_qasm(src, None, None).is_err());
}

#[test]
fn a_parse_that_died_leaves_nothing_behind() {
    // as after a WebAssembly trap: no clean-up ran
    OUTSIDE.with(|o| o.set(true));
    super::super::WIDE.with(|w| w.set(true));
    assert!(api::diagnose("CHIP line 1\nX [0] [1]\n").0.is_some());
    assert!(api::diagnose("H [99999]\n").0.is_some());
}

#[test]
fn qasm_2_on_the_chip_too() {
    let (text, _) = api::cliq_to_mapped_qasm(&star("CHIP line 4"), None, None, false).unwrap();
    assert!(
        text.starts_with("OPENQASM 2.0;") && text.contains("swap q["),
        "{text}"
    );
}

#[test]
fn a_bundled_chip_outside_the_catalog_is_placed_but_not_run() {
    let file = std::env::temp_dir().join(format!("cliq-brisbane-{}.cliq", std::process::id()));
    std::fs::write(&file, STAR).unwrap();
    let args = [
        "run",
        file.to_str().unwrap(),
        "--device",
        "ibm:ibm_brisbane",
        "--dry-run",
    ]
    .map(String::from);
    let out = api::hardware(&args, "").unwrap();
    std::fs::remove_file(file).unwrap();
    assert!(!out.ok);
    let text = format!("{}{}", out.stdout, out.stderr);
    assert!(text.contains("ECR") && text.contains("bundled"), "{text}");
    assert!(
        text.contains("1 swaps added") || text.contains("SWAPs"),
        "{text}"
    );
}

#[test]
fn json_has_the_fields_of_mapping() {
    let m = api::mapping(&star("CHIP line 4"), None, None).unwrap();
    let j = Json::parse(&api::mapping_json(&m)).unwrap();
    for key in [
        "chip",
        "chip_qubits",
        "links",
        "positions",
        "names",
        "mapping",
        "how",
        "swaps",
        "two_qubit_gates",
        "depth_before",
        "depth_after",
        "steps",
        "map_line",
        "notes",
    ] {
        assert!(j.get(key).is_some(), "{key}");
    }
}

#[test]
fn an_ibm_dry_run_places_and_uses_the_map() {
    let run = |src: &str, extra: &[&str]| {
        let file = std::env::temp_dir().join(format!(
            "cliq-route-{}-{}.cliq",
            std::process::id(),
            src.len() + extra.len()
        ));
        std::fs::write(&file, src).unwrap();
        let mut args: Vec<String> = [
            "run",
            file.to_str().unwrap(),
            "--device",
            "ibm:ibm_torino",
            "--dry-run",
            "--json",
        ]
        .map(String::from)
        .to_vec();
        args.extend(extra.iter().map(|s| (*s).to_string()));
        let out = api::hardware(&args, "").unwrap();
        std::fs::remove_file(file).unwrap();
        out.stdout
    };
    let src = star("CHIP ibm_torino\nMAP 0->1, 1->0, 2->2, 3->15");
    let out = run(&src, &[]);
    assert!(out.contains("the MAP line of the circuit"), "{out}");
    let out = run(&src, &["--layout", "0,1,2,3"]);
    assert!(out.contains("explicit layout"), "{out}");
    // a MAP for another chip is not a layout for this one
    let out = run(&star("CHIP ibm_fez\nMAP 0->1"), &[]);
    assert!(!out.contains("the MAP line"), "{out}");
}
