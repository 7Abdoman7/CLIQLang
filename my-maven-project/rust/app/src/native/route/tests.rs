use super::*;
use crate::native::{C, api, hw, parse_circuit, tools};

const STAR: &str = "H [0]\nX [0] [1]\nX [0] [2]\nX [0] [3]\n";

fn star(head: &str) -> String {
    format!("{head}\n{STAR}")
}

fn state(c: &Circuit, seed: u64) -> Vec<C> {
    tools::final_run(c, seed, false).state.amps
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
fn noise_data_does_not_move_the_qubits() {
    // ibm_fez has broken links: the drawing must not fall back to a circle
    let plain = Chip::parse("ibm_fez").unwrap();
    let fewer = Chip::calibrated("ibm_fez", plain.n, plain.links[7..].to_vec());
    assert_eq!(fewer.positions(), plain.positions());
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
    // the SWAPs of a block are undone, so every pass pays for the whole way again
    let src = "CHIP line 1024\nMAP 0->0,1->1023\nMEASURE [0]\nfor i [range(100)]:\n  if [0] == 1:\n    X [0] [1]\n  end\nendfor\n";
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

// ---- The look-ahead and exact routers (ADR-069) -----------------------------------------------

fn numbers(mut seed: u64) -> impl FnMut(u64) -> u64 {
    move |n| {
        seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
        (seed >> 33) % n
    }
}

fn random_circuit(pick: &mut impl FnMut(u64) -> u64, qubits: u64, lines: usize) -> String {
    let mut src = String::new();
    for _ in 0..lines {
        let a = pick(qubits);
        let b = (a + 1 + pick(qubits - 1)) % qubits;
        let c = (0..qubits).find(|&c| c != a && c != b).unwrap();
        let line = match pick(8) {
            0 => format!("H [{a}]"),
            1 => format!("Ry(0.7) [{a}]"),
            2 => format!("RZZ(0.3) [] [{a},{b}]"),
            3 => format!("SWAP [] [{a},{b}]"),
            4 => format!("X [{a},{c}] [{b}]"),
            _ => format!("X [{a}] [{b}]"),
        };
        src.push_str(&line);
        src.push('\n');
    }
    src
}

#[test]
fn random_circuits_stay_the_same_on_every_chip() {
    let mut pick = numbers(11);
    for chip in [
        "line 6",
        "ring 6",
        "grid 2x3",
        "star 6",
        "links 0-1, 1-2, 1-3, 3-4, 4-5",
        "line 20",
    ] {
        for (minimize, map) in [
            (Minimize::Swaps, ""),
            (Minimize::Depth, ""),
            (Minimize::Swaps, "MAP 0->5, 1->0, 2->3\n"),
        ] {
            let body = random_circuit(&mut pick, 5, 24);
            let src = format!("CHIP {chip}\n{map}{body}");
            let circuit = parse_circuit(&src).unwrap();
            let ask = Ask {
                minimize,
                ..Ask::default()
            };
            let on = resolve(&circuit, &ask).unwrap().unwrap();
            let graph = on.chip.graph();
            // the steps of the prompt: the same state, numbered by circuit qubit
            let shown = marked(&circuit, &on).unwrap();
            assert!(
                state(&shown, 1)
                    .iter()
                    .zip(state(&circuit, 1))
                    .all(|(a, b)| close(*a, b)),
                "{src}"
            );
            // the program for the chip, CNOTs cancelled: the same amplitudes, global phase too
            let physical = route(&circuit, &on, true).unwrap();
            let (qasm, _) = qasm_of(&circuit, &ask, true).unwrap();
            if on.chip.n > 8 {
                continue;
            }
            let (back, _) = api::parse(Program {
                text: &qasm,
                qasm: true,
            })
            .unwrap_or_else(|e| panic!("{e}\n{qasm}"));
            for_each_group(&back.ops, &mut |op, g| {
                if g.len() == 2 {
                    assert!(graph.linked(g[0], g[1]), "{} {g:?}\n{src}", op.gate);
                }
            });
            let (want, got) = (state(&circuit, 1), state(&back, 1));
            let (n, m) = (circuit.qubits, on.chip.n);
            for (i, a) in want.iter().enumerate() {
                let j = (0..n)
                    .filter(|q| i >> (n - 1 - q) & 1 == 1)
                    .fold(0, |j, q| j | 1 << (m - 1 - physical.end[q]));
                assert!(close(*a, got[j]), "amplitude {i}\n{src}\n{qasm}");
            }
        }
    }
}

/// The fewest SWAPs from one start, by plain breadth first search (no shortcuts).
fn brute(links: &[(usize, usize)], gates: &[(usize, usize)], start: &[usize]) -> usize {
    let linked = |a: usize, b: usize| links.contains(&(a.min(b), a.max(b)));
    let advance = |at: &[usize], mut done: usize| {
        while done < gates.len() && linked(at[gates[done].0], at[gates[done].1]) {
            done += 1;
        }
        done
    };
    let mut seen = std::collections::BTreeSet::new();
    let mut now = vec![(start.to_vec(), advance(start, 0))];
    for swaps in 0.. {
        let mut next = Vec::new();
        for (at, done) in now {
            if done == gates.len() {
                return swaps;
            }
            for &(x, y) in links {
                let moved: Vec<usize> = at
                    .iter()
                    .map(|&p| {
                        if p == x {
                            y
                        } else if p == y {
                            x
                        } else {
                            p
                        }
                    })
                    .collect();
                let d = advance(&moved, done);
                if seen.insert((moved.clone(), d)) {
                    next.push((moved, d));
                }
            }
        }
        now = next;
    }
    unreachable!()
}

#[test]
fn exact_is_the_fewest_and_the_others_are_not_below_it() {
    let mut pick = numbers(5);
    for chip in ["line 5", "ring 5", "links 0-1, 1-2, 1-3, 3-4", "grid 2x3"] {
        for _ in 0..6 {
            let gates: Vec<(usize, usize)> = (0..7)
                .map(|_| {
                    let a = pick(4) as usize;
                    (a, (a + 1 + pick(3) as usize) % 4)
                })
                .collect();
            let body: String = gates
                .iter()
                .map(|(a, b)| format!("X [{a}] [{b}]\n"))
                .collect();
            let src = format!("CHIP {chip}\nMAP 0->3, 1->0, 2->2, 3->1\n{body}H [3]\n");
            let links = Chip::parse(chip).unwrap().links;
            let m = api::mapping_with(
                &src,
                None,
                None,
                api::MapOptions {
                    compare: true,
                    ..Default::default()
                },
            )
            .unwrap();
            let want = brute(&links, &gates, &[3, 0, 2, 1]);
            assert_eq!((m.swaps, m.exact), (want, true), "{src}");
            assert_eq!(m.link_swaps.iter().sum::<usize>(), m.swaps);
            assert_eq!(m.compare.len(), 3);
            for row in &m.compare {
                assert!(row.swaps >= want, "{row:?}\n{src}");
                assert_eq!(row.link_swaps.iter().sum::<usize>(), row.swaps);
            }
            // a free start can only do better
            let free = api::mapping(&src, None, Some("0->3")).unwrap();
            assert!(free.swaps <= want && free.exact, "{src}");
        }
    }
}

#[test]
fn the_same_circuit_routes_the_same_way_and_depth_mode_is_not_deeper() {
    let mut pick = numbers(23);
    let body = random_circuit(&mut pick, 12, 80);
    let src = format!("CHIP grid 4x4\n{body}");
    let map = |minimize| {
        api::mapping_with(
            &src,
            None,
            None,
            api::MapOptions {
                minimize,
                compare: false,
            },
        )
        .unwrap()
    };
    let swaps = map(Minimize::Swaps);
    assert_eq!(swaps, map(Minimize::Swaps));
    let depth = map(Minimize::Depth);
    assert_eq!(depth, map(Minimize::Depth));
    assert!(depth.depth_after <= swaps.depth_after);
    assert!(swaps.swaps <= depth.swaps);
    assert_eq!((depth.minimize.as_str(), depth.exact), ("depth", false));
    // the depth the router chose by is the depth that is reported
    let circuit = parse_circuit(&src).unwrap();
    let on = resolve(&circuit, &Ask::default()).unwrap().unwrap();
    let shared = Shared::new(&circuit, &on.chip);
    let run = |mode| run_router(&circuit, "", &shared, &on.at, &on.plan, mode).unwrap();
    assert_eq!(run(Mode::Quiet).depth, deepest(&run(Mode::Physical).ops));
    assert_eq!(run(Mode::Quiet).swaps, run(Mode::Physical).swaps);
}

#[test]
fn a_cnot_next_to_a_routing_swap_is_cancelled_only_in_the_export() {
    // the walk is SWAP 0-1, CNOT 1-2, SWAP ... : here the CNOT before the SWAP shares its pair
    let src = "CHIP line 3\nMAP 0->0, 1->1, 2->2\nX [0] [1]\nX [0] [2]\n";
    let m = api::mapping(src, None, None).unwrap();
    assert_eq!(m.swaps, 1);
    let text = api::mapped_qasm(src, None, None).unwrap();
    assert!(!text.contains("swap"), "{text}");
    // CNOT + SWAP + CNOT is 1 + 3 + 1, less the two that cancel
    assert_eq!(text.matches("cx ").count(), 3, "{text}");
    same_on_the_chip(src);
    // the circuit's own SWAP is left as it is
    let own = "CHIP line 3\nMAP 0->0, 1->1, 2->2\nX [0] [1]\nSWAP [] [0,1]\nH [2]\n";
    let text = api::mapped_qasm(own, None, None).unwrap();
    assert!(text.contains("swap"), "{text}");
}

#[test]
fn the_largest_chips_and_long_circuits_stay_bounded() {
    let mut pick = numbers(3);
    let mut src = "CHIP ibm_fez\n".to_string();
    for _ in 0..1500 {
        let a = pick(100);
        let b = (a + 1 + pick(99)) % 100;
        let _ = writeln!(src, "X [{a}] [{b}]");
    }
    let m = api::mapping(&src, None, None).unwrap();
    assert!(m.swaps > 0 && m.swaps <= MAX_SWAPS && !m.exact);
    let m = api::mapping("CHIP full 128\nX [0] [99]\n", None, None).unwrap();
    assert_eq!((m.swaps, m.exact), (0, true));
}

#[test]
fn a_longer_way_with_fewer_gates_done_is_not_dropped() {
    let src = "CHIP grid 2x3\nX [4] [1]\nX [0] [2]\nX [0] [2]\nX [3] [0]\nX [3] [1]\nX [0] [3]\n";
    let m = api::mapping(src, None, Some("1->0, 2->1, 0->2")).unwrap();
    assert_eq!((m.swaps, m.exact), (1, true));
}

#[test]
fn exact_matches_brute_force_from_any_start() {
    let mut pick = numbers(41);
    for chip in ["grid 2x3", "line 5", "links 0-1, 1-2, 1-3, 3-4"] {
        let c = Chip::parse(chip).unwrap();
        let (g, n) = (c.graph(), c.n as u64);
        for _ in 0..150 {
            let gates: Vec<(usize, usize)> = (0..6)
                .map(|_| {
                    let a = pick(5) as usize;
                    (a, (a + 1 + pick(4) as usize) % 5)
                })
                .collect();
            // some qubits pinned, the others wherever is best
            let mut pins: Vec<(usize, usize)> = Vec::new();
            for q in 0..3 {
                let p = pick(n) as usize;
                if !pins.iter().any(|x| x.1 == p) {
                    pins.push((q, p));
                }
            }
            let mut want = usize::MAX;
            let mut starts = vec![Vec::new()];
            for q in 0..5 {
                starts = starts
                    .into_iter()
                    .flat_map(|s: Vec<usize>| {
                        let pin = pins.iter().find(|x| x.0 == q).map(|x| x.1);
                        (0..c.n)
                            .filter(|p| pin.is_none_or(|x| x == *p))
                            .filter(|p| !s.contains(p))
                            .map(|p| [s.clone(), vec![p]].concat())
                            .collect::<Vec<_>>()
                    })
                    .collect();
            }
            for s in &starts {
                want = want.min(brute(&c.links, &gates, s));
                if want == 0 {
                    break;
                }
            }
            let lists: Vec<Vec<usize>> = gates.iter().map(|&(a, b)| vec![a, b]).collect();
            let got = fewest(&g, &lists, &starts[0], &pins).unwrap().1.swaps;
            assert_eq!(got, want, "{chip} {pins:?} {gates:?}");
        }
    }
}

/// `if`/`while` circuits on which looking ahead did worse than walking.
#[test]
fn the_used_routing_is_never_worse_than_the_walk() {
    let repro = "CHIP grid 2x2\nMAP 0->1, 1->2\nfor [3]:\nX [0] [1]\nMEASURE [1]\nMEASURE [1]\nendfor\nif [0] == 0:\nend\n";
    let both = |src: &str, minimize| {
        api::mapping_with(
            src,
            None,
            None,
            api::MapOptions {
                minimize,
                compare: true,
            },
        )
        .unwrap()
    };
    assert_eq!(both(repro, Minimize::Swaps).swaps, 1);
    let mut pick = numbers(9);
    for _ in 0..40 {
        let body = random_circuit(&mut pick, 4, 8);
        let src = format!("CHIP line 4\nMEASURE [0]\nif [0] == 0:\n{body}end\n{body}MEASURE [1]\n");
        for minimize in [Minimize::Swaps, Minimize::Depth] {
            let m = both(&src, minimize);
            let walk = &m.compare[0];
            assert!(
                minimize.cost(m.swaps, m.depth_after) <= minimize.cost(walk.swaps, walk.depth),
                "{src}"
            );
        }
        let (s, d) = (both(&src, Minimize::Swaps), both(&src, Minimize::Depth));
        assert!(d.depth_after <= s.depth_after, "{src}");
    }
}

#[test]
fn a_gate_with_very_many_controls_does_not_hang() {
    let controls: Vec<String> = (0..300).map(|q| q.to_string()).collect();
    let gate = format!("X [{}] [300]\n", controls.join(","));
    let started = std::time::Instant::now();
    for head in [
        "CHIP line 1024",
        // spread out: the gate does not fit and is gathered
        "CHIP line 1024\nMAP 0->1000, 300->500",
    ] {
        let options = api::MapOptions {
            minimize: Minimize::Depth,
            compare: true,
        };
        let m = api::mapping_with(&format!("{head}\n{gate}"), None, None, options);
        // past the width limit (ADR-103): refused, not searched
        assert!(m.unwrap_err().contains("at most 64"));
    }
    // generous: it took 23 s for 100 controls
    assert!(started.elapsed().as_secs() < 20);
}

#[test]
fn a_partial_map_is_not_called_the_best_of_all_mappings() {
    let src = star("CHIP line 4\nMAP 0->0");
    let m = api::mapping(&src, None, None).unwrap();
    assert!(m.exact && m.swaps > 0 && m.how == "mixed");
    assert!(
        m.notes.iter().any(|n| n.contains("from your mapping")),
        "{:?}",
        m.notes
    );
}

#[test]
fn the_exact_row_is_no_deeper_than_another_with_as_few_swaps() {
    let puzzle = "CHIP line 5\nMAP 0->0, 1->1, 2->2, 3->3, 4->4\nH [0,2]\nX [0] [4]\nX [2] [1]\nX [4] [3]\nX [0] [2]\nX [3] [1]\n";
    let options = api::MapOptions {
        compare: true,
        ..Default::default()
    };
    let m = api::mapping_with(puzzle, None, None, options).unwrap();
    let exact = m.compare.iter().find(|r| r.router == "exact").unwrap();
    for row in &m.compare {
        assert!(
            (exact.swaps, exact.depth) <= (row.swaps, row.depth),
            "{:?}",
            m.compare
        );
    }
    assert_eq!((m.swaps, m.depth_after), (exact.swaps, exact.depth));
}

#[test]
fn map_minimize_reaches_the_hardware_commands_of_the_prompt() {
    let file = std::env::temp_dir().join(format!("cliq-screen-{}.cliq", std::process::id()));
    std::fs::write(&file, DEEPER).unwrap();
    let path = file.to_str().unwrap().to_string();
    let run = |extra: &[&str]| {
        let mut args: Vec<String> = ["run", &path, "--device", "ibm:ibm_torino", "--dry-run"]
            .map(String::from)
            .to_vec();
        args.extend(extra.iter().map(|s| (*s).to_string()));
        api::hardware(&args, "").unwrap().stdout
    };
    let flagged = run(&["--minimize", "depth"]);
    let typed = on_screen(None, Minimize::Depth, || run(&[]));
    assert_eq!(typed, flagged);
    assert_ne!(typed, run(&[]));
    // at the prompt itself the option takes its value
    let mut state = hw::prompt::State::default();
    let (_, out, _) = hw::io::capture("", || {
        let line = "run 100 on ibm:ibm_torino --dry-run --minimize depth";
        assert!(hw::prompt::command(&mut state, line, &path, &|| true));
        std::process::ExitCode::SUCCESS
    });
    std::fs::remove_file(file).unwrap();
    assert!(
        out.contains("as sent") && !out.contains("Did not understand"),
        "{out}"
    );
}

const DEEPER: &str = "X [1] [4]\nX [4] [1]\nX [2] [4]\nX [3] [4]\nX [0] [4]\nX [0] [3]\nX [2] [4]\nX [1] [5]\nX [5] [3]\nX [4] [5]\nX [3] [5]\nX [5] [1]\n";

// ---- NOISE SWAP and NOISE LINK (ADR-070) ------------------------------------------------------

/// The circuit as the simulators run it.
fn noisy(src: &str) -> Circuit {
    with_swap_noise(parse_circuit(src).expect("parses"), &Ask::default()).unwrap()
}

/// The exact probability of each basis state.
fn exact(c: &Circuit) -> Vec<f64> {
    let rho = crate::native::density::run(c).unwrap();
    crate::native::density::probabilities(&rho.amps, c.qubits)
}

/// The share of each basis state in `shots` sampled runs.
fn sampled(src: &str, shots: usize) -> Vec<f64> {
    let run = api::simulate(src, 7, Some(shots), &[], false).unwrap();
    let mut p = vec![0.0; 1 << run.qubits];
    for i in run.samples.unwrap() {
        p[i] += 1.0 / shots as f64;
    }
    p
}

fn assert_probs(got: &[f64], want: &[f64], tol: f64, what: &str) {
    assert_eq!(got.len(), want.len(), "{what}");
    for (g, w) in got.iter().zip(want) {
        assert!((g - w).abs() < tol, "{what}: {got:?} not {want:?}");
    }
}

/// Two qubits at the ends of a line of three: one SWAP moves one of them to the empty middle.
const APART: &str = "CHIP line 3\nMAP 0->0, 1->2\nX [] [0]\nX [0] [1]\n";

#[test]
fn a_routing_swap_depolarizes_the_qubit_it_moves() {
    let p = 0.3;
    let src = format!("NOISE SWAP = {p}\n{APART}");
    let m = api::mapping(&src, None, None).unwrap();
    assert_eq!(m.swaps, 1);
    // an X or a Y (2 of the 3 Paulis) flips the moved qubit before the CNOT
    let flip = 2.0 * f64::from(p as f32) / 3.0;
    let moved_control = m.steps[0].swaps[0] == (0, 1);
    let want = if moved_control {
        [flip, 0.0, 0.0, 1.0 - flip]
    } else {
        [0.0, 0.0, flip, 1.0 - flip]
    };
    assert_probs(&exact(&noisy(&src)), &want, 1e-7, "density");
    assert_probs(&sampled(&src, 20_000), &want, 0.02, "shots");
    // one-shot runs, as --json without --shots and the prompt's steps
    let c = noisy(&src);
    let mut mean = vec![0.0; 4];
    // spread seeds: the first draw of small ones is nearly the same (as in Java)
    for seed in 0..4000 {
        for (m, a) in mean.iter_mut().zip(state(&c, tools::splitmix(seed))) {
            *m += a.mag2() / 4000.0;
        }
    }
    assert_probs(&mean, &want, 0.03, "runs");
}

#[test]
fn a_link_rate_wins_over_the_swap_rate() {
    let ideal = [0.0, 0.0, 0.0, 1.0];
    for head in [
        "NOISE SWAP = 0\n",
        "NOISE SWAP = 0.5\nNOISE LINK 0-1 = 0\nNOISE LINK 2 - 1 = 0\n",
        "DEFINE mid = 1\nNOISE LINK mid-0 = 0\nNOISE LINK 1-2 = 0\n",
    ] {
        assert_probs(
            &exact(&noisy(&format!("{head}{APART}"))),
            &ideal,
            1e-9,
            head,
        );
    }
    // and only the link named: with no NOISE SWAP the others have no error
    let m = api::mapping(APART, None, None).unwrap();
    let (a, b) = m.steps[0].swaps[0];
    let used = exact(&noisy(&format!("NOISE LINK {b}-{a} = 0.3\n{APART}")));
    assert!(used[3] < 0.81, "{used:?}");
    let other = if (a, b) == (0, 1) { "1-2" } else { "0-1" };
    let unused = exact(&noisy(&format!("NOISE LINK {other} = 0.3\n{APART}")));
    assert_probs(&unused, &ideal, 1e-9, "unused link");
}

#[test]
fn swap_noise_leaves_the_circuits_own_gates_alone() {
    // a SWAP the user wrote on joined qubits is not a routing SWAP
    let own = "CHIP line 2\nNOISE SWAP = 0.9\nX [] [0]\nSWAP [] [0,1]\n";
    assert_probs(&exact(&noisy(own)), &[0.0, 1.0, 0.0, 0.0], 1e-9, "own SWAP");
    // and NOISE DEP does not reach the routing SWAP: 2 gates, 3 qubit-noises, as without a chip
    let src = format!("NOISE DEP = 0.2\n{APART}");
    let plain = "NOISE DEP = 0.2\nX [] [0]\nX [0] [1]\n";
    assert_probs(
        &exact(&noisy(&src)),
        &exact(&noisy(plain)),
        1e-12,
        "DEP only",
    );
}

#[test]
fn swap_noise_in_blocks_and_loops_agrees_between_shots_and_density() {
    // the loop's SWAPs run every pass; readout error and a split line too
    let src = "CHIP line 4\nNOISE SWAP = 0.15\nNOISE MEAS_ERROR = 0.05\nX [] [0]\nfor i [range(2)]:\nX [0] [1,3]\nendfor\n";
    let c = noisy(src);
    let probs = crate::native::density::with_readout_error(&exact(&c), 4, |q| c.readout(q, 0));
    assert_probs(&sampled(src, 40_000), &probs, 0.015, "loop");
    // SWAPs inside an `if` happen only when it is taken (and are undone at its end)
    let taken = "CHIP line 3\nMAP 0->0, 1->2\nNOISE SWAP = 0.3\nX [] [0]\nMEASURE [0]\nif [0] == 1:\nX [0] [1]\nend\n";
    let skipped = taken.replace("X [] [0]\n", "");
    assert!(sampled(&skipped, 2000)[0] > 0.999, "no SWAP runs");
    assert!(sampled(taken, 4000)[3] < 0.95);
}

#[test]
fn swap_noise_lines_need_a_chip_and_a_real_link() {
    let err = |src: &str| api::simulate(src, 1, None, &[], false).err().unwrap();
    let e = err("NOISE SWAP = 0.1\nH [] [0]\n");
    assert!(e.contains("line 1") && e.contains("CHIP line 2"), "{e}");
    let e = err("H [] [0]\nNOISE LINK 0-1 = 0.1\n");
    assert!(e.contains("line 2") && e.contains("CHIP"), "{e}");
    let e = err("CHIP line 3\nNOISE LINK 0-2 = 0.1\nH [] [0]\n");
    assert!(e.contains("line 2") && e.contains("0-2"), "{e}");
    let e = err("CHIP line 3\nNOISE LINK 1-7 = 0\nH [] [0]\n");
    assert!(e.contains("line 2") && e.contains("1-7"), "{e}");
    for bad in [
        "NOISE LINK = 0.1",
        "NOISE LINK 0 = 0.1",
        "NOISE LINK 0-0 = 0.1",
        "NOISE LINK a-b = 0.1",
        "NOISE SWAP 0-1 = 0.1",
    ] {
        let e = err(&format!("CHIP line 3\n{bad}\nH [] [0]\n"));
        assert!(
            e.contains("line 2") && e.contains("NOISE LINK 0-1 ="),
            "{bad}: {e}"
        );
    }
    let e = err("CHIP line 3\nNOISE SWAP = 2\nH [] [0]\n");
    assert!(e.contains("from 0 to 1"), "{e}");
    // a chip given from outside is the one the link must be on
    let ask = Ask {
        chip: Some("line 4".into()),
        ..Ask::default()
    };
    let src = "CHIP ring 4\nNOISE LINK 0-3 = 0.1\nX [0] [3]\n";
    let c = outside(&ask, || parse_circuit(src)).unwrap();
    let e = with_swap_noise(c, &ask).err().unwrap();
    assert!(e.contains("0-3") && e.contains("line 4"), "{e}");
}

#[test]
fn the_map_report_shows_the_swap_noise() {
    let src = "CHIP line 3\nMAP 0->0, 1->2\nNOISE SWAP = 0.1\nNOISE LINK 1-2 = 0.25\nX [0] [1]\n";
    let m = api::mapping(src, None, None).unwrap();
    assert_eq!(m.link_noise, [f64::from(0.1f32), 0.25]);
    // one circuit qubit is moved over the link used
    let rate = if m.link_swaps[0] == 1 {
        m.link_noise[0]
    } else {
        0.25
    };
    assert!((m.no_swap_error.unwrap() - (1.0 - rate)).abs() < 1e-9);
    let on = resolve(&parse_circuit(src).unwrap(), &Ask::default())
        .unwrap()
        .unwrap();
    let text = report(&m, &on);
    assert!(
        text.contains("SWAP noise:") && text.contains("no SWAP error"),
        "{text}"
    );
    let json = api::mapping_json(&m);
    assert!(json.contains("\"link_noise\"") && json.contains("\"no_swap_error\""));
    let quiet = api::mapping(APART, None, None).unwrap();
    assert!(quiet.link_noise.is_empty() && quiet.no_swap_error.is_none());
    assert!(!api::mapping_json(&quiet).contains("noise"));
}
