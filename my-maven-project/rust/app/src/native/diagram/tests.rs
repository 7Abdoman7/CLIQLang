use super::*;

fn run(text: &str, e: &str) -> Json {
    edit(text, &Json::parse(e).unwrap())
}

#[track_caller]
fn gives(text: &str, e: &str, want: &str) {
    let r = run(text, e);
    assert_eq!(r.get("text").and_then(Json::str), Some(want), "{r:?}");
    applied(text, &r);
}

#[track_caller]
fn refused(text: &str, e: &str, why: &str) {
    let r = run(text, e);
    assert_eq!(r.get("ok"), Some(&Json::Bool(false)), "{r:?}");
    let error = r.get("error").and_then(Json::str).unwrap();
    assert!(error.contains(why), "{error}");
}

/// The `TextEdit` of an answer gives its `text`.
#[track_caller]
fn applied(old: &str, r: &Json) {
    let te = r.get("edit").unwrap();
    let offset = |key: &str| {
        let line = te.path(&["range", key, "line"]).unwrap().num().unwrap() as usize;
        let ch = te
            .path(&["range", key, "character"])
            .unwrap()
            .num()
            .unwrap() as usize;
        let segs = split(old);
        let before: usize = segs
            .iter()
            .take(line)
            .map(|s| s.text.len() + s.end.len())
            .sum();
        let within: usize = segs.get(line).map_or(0, |s| {
            let mut units = 0;
            s.text
                .chars()
                .take_while(|c| {
                    units += c.len_utf16();
                    units <= ch
                })
                .map(char::len_utf8)
                .sum()
        });
        before + within
    };
    let mut new = old.to_string();
    new.replace_range(
        offset("start")..offset("end"),
        te.get("newText").unwrap().str().unwrap(),
    );
    assert_eq!(Some(new.as_str()), r.get("text").and_then(Json::str));
}

const BELL: &str = "# Bell pair\nH [0]   # superpose\n\n# entangle\nX [0] [1]\nMEASURE [0,1]\n";

fn columns(text: &str) -> Vec<Json> {
    describe(text)
        .get("columns")
        .unwrap()
        .arr()
        .unwrap()
        .to_vec()
}

fn text_of<'a>(c: &'a Json, key: &str) -> Option<&'a str> {
    c.get(key).and_then(Json::str)
}

#[test]
fn describes_a_bell_pair() {
    let d = describe(BELL);
    assert_eq!(d.get("qubits"), Some(&Json::n(2)));
    let c = columns(BELL);
    assert_eq!(c.len(), 3);
    assert_eq!(c[1].get("line"), Some(&Json::n(5)));
    assert_eq!(c[1].get("controls"), Some(&nums(&[0])));
    assert_eq!(c[0].get("comment"), Some(&Json::s("superpose")));
    assert!(c.iter().all(|c| c.get("locked") == Some(&Json::Null)));
    assert_eq!(c[2].get("splittable"), Some(&Json::Bool(true)));
    assert_eq!(d.get("insert_at"), Some(&nums(&[0, 1, 2, 3])));
}

#[test]
fn locks_what_loops_blocks_macros_and_oracles_write() {
    let text = "MACRO B [a]:\n H [a]\nend\nB [0]\nfor [2]:\n X [0]\nendfor\nMEASURE [0]\nif [0] == 1:\n Z [1]\nendif\nORACLE [0] [1] [1]\nwith a=1:\n H [a]\nend\n";
    let c = columns(text);
    for col in &c {
        let locked = col.get("locked") != Some(&Json::Null);
        assert_eq!(locked, col.get("line") != Some(&Json::n(8)), "{col:?}");
    }
    let kinds: Vec<&str> = c.iter().filter_map(|c| text_of(c, "kind")).collect();
    assert_eq!(
        kinds,
        [
            "gate", "loop", "gate", "loop", "gate", "measure", "if", "gate", "end", "gate", "gate"
        ]
    );
    assert!(
        text_of(&c[0], "locked")
            .unwrap()
            .contains("macro called on line 4")
    );
    refused(text, r#"{"op":"delete","step":0}"#, "locked");
    // between the two passes of the loop there is no line
    refused(
        text,
        r#"{"op":"insert","gate":"H","targets":[0],"at":3}"#,
        "cannot go there",
    );
    // but before and after the loop there is one
    gives(
        "for [2]:\n  X [0]\nendfor\n# last\n",
        r#"{"op":"insert","gate":"H","targets":[0],"at":4}"#,
        "for [2]:\n  X [0]\nendfor\nH [0]\n# last\n",
    );
}

#[test]
fn inserts_where_the_comments_stay_with_their_gates() {
    gives(
        BELL,
        r#"{"op":"insert","gate":"Z","targets":[1],"at":1}"#,
        "# Bell pair\nH [0]   # superpose\nZ [1]\n\n# entangle\nX [0] [1]\nMEASURE [0,1]\n",
    );
    gives("", r#"{"op":"insert","gate":"H","targets":[0]}"#, "H [0]\n");
    gives(
        "H [0]",
        r#"{"op":"insert","gate":"Rx","angle":"pi/4","controls":[0],"targets":[1]}"#,
        "H [0]\nRx(pi/4) [0] [1]\n",
    );
    gives(
        "H [0]\r\n",
        r#"{"op":"insert","gate":"SWAP","targets":[0,1],"at":0}"#,
        "SWAP [0,1]\r\nH [0]\r\n",
    );
    gives(
        "DEFINE alice = 0\nH [alice]\n",
        r#"{"op":"insert","gate":"X","controls":[0],"targets":[1]}"#,
        "DEFINE alice = 0\nH [alice]\nX [alice] [1]\n",
    );
}

#[test]
fn moves_and_keeps_the_form_and_the_comment() {
    gives(
        BELL,
        r#"{"op":"move","step":0,"targets":[1]}"#,
        "# Bell pair\nH [1]   # superpose\n\n# entangle\nX [0] [1]\nMEASURE [0,1]\n",
    );
    gives(
        BELL,
        r#"{"op":"move","step":0,"at":2}"#,
        "# Bell pair\n\n# entangle\nX [0] [1]\nH [0]   # superpose\nMEASURE [0,1]\n",
    );
    gives(
        "CX [0, 1]\n",
        r#"{"op":"move","step":0,"controls":[2],"targets":[1]}"#,
        "CX [2, 1]\n",
    );
    refused(
        "X [0] [1]\n",
        r#"{"op":"move","step":0,"targets":[0]}"#,
        "twice",
    );
}

#[test]
fn splits_a_line_on_several_targets() {
    gives(
        "H [0,1]  # both\n",
        r#"{"op":"delete","step":0,"target":0}"#,
        "H [1]  # both\n",
    );
    gives(
        "H [0,1]\nZ [0]\n",
        r#"{"op":"move","step":0,"target":1,"at":2}"#,
        "H [0]\nZ [0]\nH [1]\n",
    );
    gives(
        "H [0,1]\n",
        r#"{"op":"move","step":0,"target":1,"targets":[2]}"#,
        "H [0,2]\n",
    );
    gives(
        "X [0] [1,2]\n",
        r#"{"op":"move","step":0,"target":2,"controls":[3]}"#,
        "X [0] [1]\nX [3] [2]\n",
    );
    gives(
        "H [range(0,3)]\n",
        r#"{"op":"move","step":0,"target":1,"at":0,"targets":[4]}"#,
        "H [4]\nH [0,2]\n",
    );
    refused(
        "SWAP [] [0,1]\n",
        r#"{"op":"delete","step":0,"target":0}"#,
        "one gate",
    );
}

#[test]
fn deletes_duplicates_and_changes_angles() {
    gives(
        BELL,
        r#"{"op":"delete","step":0}"#,
        "# Bell pair\n# superpose\n\n# entangle\nX [0] [1]\nMEASURE [0,1]\n",
    );
    gives(
        "H [0]\nZ [0]\n",
        r#"{"op":"duplicate","step":0}"#,
        "H [0]\nH [0]\nZ [0]\n",
    );
    gives(
        "Rx( pi ) [0] # turn\n",
        r#"{"op":"angle","step":0,"angle":"pi/4"}"#,
        "Rx(pi/4) [0] # turn\n",
    );
    refused(
        "H [0]\n",
        r#"{"op":"angle","step":0,"angle":"pi"}"#,
        "no angle",
    );
    refused(
        "Rx(pi) [0]\n",
        r#"{"op":"angle","step":0,"angle":"1) [0]\nX [0] (1"}"#,
        "not an angle",
    );
    refused(
        "Rx(pi) [0]\n",
        r#"{"op":"angle","step":0,"angle":"banana"}"#,
        "banana",
    );
}

#[test]
fn refuses_what_it_cannot_do_safely() {
    // the qubit's name is only defined further down than where the gate would go
    refused(
        "H [0]\nDEFINE a = pi\nRx(a) [0]\n",
        r#"{"op":"move","step":1,"at":0}"#,
        "a",
    );
    refused(
        "DEFINE H = X\n",
        r#"{"op":"insert","gate":"H","targets":[0]}"#,
        "H",
    );
    refused(
        "H [a]\n",
        r#"{"op":"delete","step":0}"#,
        "fix the text first",
    );
    refused(
        "H [0]\n",
        r#"{"op":"insert","gate":"Nope","targets":[0]}"#,
        "Nope",
    );
    refused(
        "H [0]\n",
        r#"{"op":"insert","gate":"H","targets":[24]}"#,
        "0 to 23",
    );
    refused("H [0]\n", r#"{"op":"delete","step":7}"#, "file changed");
    refused(
        "H [0]\n",
        r#"{"op":"delete","step":0,"line":3}"#,
        "file changed",
    );
    gives(
        "CHIP line 2\nMAP 1->0\nH [1]\n",
        r#"{"op":"delete","step":0}"#,
        "CHIP line 2\n",
    );
    refused(
        &"H [0]\n".repeat(3000),
        r#"{"op":"delete","step":0}"#,
        "too long",
    );
}

#[test]
fn adds_a_unitary_matrix_and_refuses_the_rest() {
    let v = r#"{"op":"matrix","name":"V2","rows":[["1/sqrt2","1/sqrt2"],["1/sqrt2","-1/sqrt2"]]}"#;
    gives(
        "# mine\nH [0]\n",
        v,
        "# mine\nMATRIX: V2 = [1/sqrt2 1/sqrt2, 1/sqrt2 -1/sqrt2]\nH [0]\n",
    );
    let added = "MATRIX: V2 = [1/sqrt2 1/sqrt2, 1/sqrt2 -1/sqrt2]\nV2 [0]\n";
    assert!(text_of(&columns(added)[0], "locked").is_none());
    assert_eq!(
        describe(added)
            .get("matrices")
            .unwrap()
            .arr()
            .unwrap()
            .len(),
        1
    );
    refused(added, v, "already uses");
    refused(
        "",
        r#"{"op":"matrix","name":"A","rows":[["1","0"],["0","2"]]}"#,
        "not unitary",
    );
    refused(
        "",
        r#"{"op":"matrix","name":"A","rows":[["1","0"],["0","x"]]}"#,
        "row 2, column 2",
    );
    refused(
        "",
        r#"{"op":"matrix","name":"SX","rows":[["1","0"],["0","1"]]}"#,
        "taken",
    );
}

#[test]
fn knobs_and_openqasm() {
    let c = columns("Ry(@) [0]\n");
    assert_eq!(text_of(&c[0], "angle"), Some("@"));
    gives(
        "Ry(@) [0]\n",
        r#"{"op":"move","step":0,"targets":[1]}"#,
        "Ry(@) [1]\n",
    );
    refused("OPENQASM 2.0;\n", r#"{"op":"delete","step":0}"#, "OpenQASM");
}

#[test]
fn garbage_never_panics() {
    let texts = [
        "",
        "\n\n",
        "#",
        "H",
        "H [",
        "[0]",
        "for [3]:\n",
        "MATRIX: = [",
        "H (0)",
        "é [0]",
        "H [0] [",
        "DEFINE L = [0]\nH L\n",
        "H(((( [0]\n",
    ];
    let edits = [
        "{}",
        r#"{"op":"delete","step":0}"#,
        r#"{"op":"move","step":0,"at":99,"target":-1}"#,
        r#"{"op":"insert","gate":"H","targets":[0],"at":1e300}"#,
    ];
    for t in texts {
        describe(t).to_string_compact();
        for e in edits {
            run(t, e);
        }
    }
}

// ---- Random circuits and random edits ----------------------------------------------------------

struct Rng(u64);

impl Rng {
    fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % n.max(1) as u64) as usize
    }

    fn qubits(&mut self, k: usize) -> Vec<usize> {
        let mut all: Vec<usize> = (0..4).collect();
        (0..k).map(|_| all.remove(self.below(all.len()))).collect()
    }
}

fn list(v: &[usize]) -> String {
    format!("{v:?}").replace(' ', "")
}

fn random_line(r: &mut Rng) -> String {
    let q = r.qubits(3);
    let code = match r.below(13) {
        0 => format!("H {}", list(&q[..1])),
        1 => format!("H {}", list(&q)),
        2 => format!("X {} {}", list(&q[..1]), list(&q[1..])),
        3 => format!("CX [{}, {}]", q[0], q[1]),
        4 => format!("Rx(pi/{}) [{}]", 2 + r.below(4), q[0]),
        5 => format!("CRz(0.5) {}", list(&q[..2])),
        6 => format!("SWAP [] {}", list(&q[..2])),
        7 => format!("MEASURE {}", list(&q[..2])),
        8 => format!("DEFINE a = {0}\nT [a]", q[0]),
        9 => format!("for [2]:\n    T [{}]\nendfor", q[0]),
        10 => format!("if [{}] == 1:\n    Z [{}]\nendif", q[0], q[1]),
        11 => format!("X {} {}", list(&q[..2]), list(&q[2..])),
        _ => format!("U3(0.1, 0.2, 0.3) [{}]", q[0]),
    };
    if r.below(3) == 0 {
        format!("{code}  # note {}", r.below(1000))
    } else if r.below(5) == 0 {
        format!("\n# part {}\n{code}", r.below(1000))
    } else {
        code
    }
}

fn comments(text: &str) -> Vec<String> {
    let mut c: Vec<String> = text
        .lines()
        .filter_map(|l| l.split_once('#').map(|p| p.1.to_string()))
        .collect();
    c.sort();
    c
}

fn random_edit(r: &mut Rng, cols: &[Json], steps: usize) -> String {
    let at = r.below(steps + 1);
    let gate = ["H", "X", "Rz", "SWAP", "MEASURE", "Sdg"][r.below(6)];
    if cols.is_empty() || r.below(4) == 0 {
        let q = r.qubits(3);
        let (c, t) = match gate {
            "SWAP" => (vec![], q[..2].to_vec()),
            "X" => (q[..1].to_vec(), q[1..2].to_vec()),
            _ => (vec![], q[..1].to_vec()),
        };
        let angle = if gate == "Rz" { "pi/3" } else { "" };
        return format!(
            r#"{{"op":"insert","gate":"{gate}","angle":"{angle}","controls":{},"targets":{},"at":{at}}}"#,
            list(&c),
            list(&t)
        );
    }
    let col = &cols[r.below(cols.len())];
    let step = col.get("step").and_then(number).unwrap();
    let n = |key: &str| col.get(key).and_then(Json::arr).map_or(0, <[Json]>::len);
    let targets = col.get("targets").and_then(Json::arr).unwrap_or(&[]);
    let part = if targets.len() > 1 && r.below(2) == 0 {
        number(&targets[r.below(targets.len())])
    } else {
        None
    };
    let target = part.map_or(String::new(), |t| format!(r#","target":{t}"#));
    match r.below(5) {
        0 => format!(r#"{{"op":"delete","step":{step}{target}}}"#),
        1 => format!(r#"{{"op":"duplicate","step":{step}{target}}}"#),
        2 => format!(
            r#"{{"op":"angle","step":{step},"angle":"pi/{}"}}"#,
            2 + r.below(5)
        ),
        _ => {
            let (c, t) = (n("controls"), if part.is_some() { 1 } else { n("targets") });
            let q = r.qubits((c + t).min(4));
            let moved = if c + t <= 4 && r.below(2) == 0 {
                format!(
                    r#","controls":{},"targets":{}"#,
                    list(&q[..c]),
                    list(&q[c..])
                )
            } else {
                String::new()
            };
            format!(r#"{{"op":"move","step":{step},"at":{at}{target}{moved}}}"#)
        }
    }
}

#[test]
fn random_edit_sequences_stay_safe_and_keep_comments() {
    let (mut done, mut tried) = (0, 0);
    for seed in 1..=300u64 {
        let mut r = Rng(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15));
        let mut text: String = (0..r.below(8))
            .map(|_| random_line(&mut r) + "\n")
            .collect();
        if parse(&text).is_err() {
            continue;
        }
        for _ in 0..25 {
            let d = describe(&text);
            let cols: Vec<Json> = d
                .get("columns")
                .unwrap_or_else(|| panic!("seed {seed}: {d:?}\n{text}"))
                .arr()
                .unwrap()
                .iter()
                .filter(|c| c.get("locked") == Some(&Json::Null))
                .cloned()
                .collect();
            let steps = d.get("steps").and_then(number).unwrap();
            let e = random_edit(&mut r, &cols, steps);
            let a = run(&text, &e);
            tried += 1;
            let Some(new) = a.get("text").and_then(Json::str) else {
                continue;
            };
            done += 1;
            // `edit` has compared the circuits; here: it parses, and every comment is there
            assert!(parse(new).is_ok(), "seed {seed} {e}\n{text}->\n{new}");
            let (before, after) = (comments(&text), comments(new));
            assert_eq!(before, after, "seed {seed} {e}\n{text}->\n{new}");
            applied(&text, &a);
            text = new.to_string();
            if steps > 40 {
                break;
            }
        }
    }
    assert!(
        done * 3 > tried * 2,
        "only {done} of {tried} edits went through"
    );
}

/// Edits that only move independent gates or rewrite a line leave the state as it was.
#[test]
fn splitting_a_line_keeps_the_amplitudes() {
    let text = "H [0,1,2]\nX [0] [1,2]\nT [1]\n";
    let split = run(text, r#"{"op":"move","step":1,"target":2,"at":2}"#);
    let split = split.get("text").and_then(Json::str).unwrap().to_string();
    assert_eq!(split, "H [0,1,2]\nX [0] [1]\nX [0] [2]\nT [1]\n");
    let state = |t: &str| api::simulate(t, 1, None, &[], false).unwrap().statevector;
    assert_eq!(state(text), state(&split));
}

#[test]
fn the_language_server_answers_like_the_library() {
    use super::super::lsp::Server;
    let mut s = Server::new();
    let uri = Json::obj([("uri", Json::s("u"))]);
    let mut doc = uri.clone();
    if let Json::Obj(kv) = &mut doc {
        kv.push(("text".into(), Json::s(BELL)));
    }
    let message = |method: &str, params: Json| {
        Json::obj([
            ("id", Json::n(1)),
            ("method", Json::s(method)),
            ("params", params),
        ])
    };
    s.handle(&Json::obj([
        ("method", Json::s("textDocument/didOpen")),
        ("params", Json::obj([("textDocument", doc)])),
    ]));
    let ask = Json::obj([("textDocument", uri.clone())]);
    let r = s.handle(&message("cliq/diagram", ask));
    assert_eq!(r[0].get("result"), Some(&describe(BELL)));
    let e = Json::parse(r#"{"op":"delete","step":0}"#).unwrap();
    let ask = Json::obj([("textDocument", uri), ("edit", e.clone())]);
    let r = s.handle(&message("cliq/diagramEdit", ask));
    assert_eq!(r[0].get("result"), Some(&edit(BELL, &e)));
    let r = s.handle(&message("cliq/palette", Json::Null));
    assert_eq!(r[0].get("result"), Some(&palette()));
}

#[test]
fn every_gate_of_the_palette_can_be_inserted() {
    for p in palette().arr().unwrap() {
        let n = |k: &str| p.get(k).and_then(number).unwrap();
        let (c, t) = (n("controls"), n("targets"));
        let all: Vec<usize> = (0..c + t).collect();
        let angle = vec!["pi/4"; n("angles")].join(",");
        let e = format!(
            r#"{{"op":"insert","gate":"{}","angle":"{angle}","controls":{},"targets":{}}}"#,
            text_of(p, "gate").unwrap(),
            list(&all[..c]),
            list(&all[c..])
        );
        let r = run("", &e);
        assert_eq!(r.get("ok"), Some(&Json::Bool(true)), "{e}: {r:?}");
    }
}

#[track_caller]
fn first(text: &str, at: usize) -> String {
    let r = prefix(text, at);
    r.get("text")
        .and_then(Json::str)
        .unwrap_or_else(|| panic!("{r:?}"))
        .to_string()
}

#[test]
fn inserting_an_uncontrolled_gate_on_two_qubits_writes_one_list() {
    gives(
        "",
        r#"{"op":"insert","gate":"SWAP","targets":[0,1]}"#,
        "SWAP [0,1]\n",
    );
    gives(
        "",
        r#"{"op":"insert","gate":"RZZ","angle":"pi/2","targets":[1,0]}"#,
        "RZZ(pi/2) [1,0]\n",
    );
}

#[test]
fn cuts_the_text_after_n_steps() {
    assert_eq!(first("H [0]\nX [0] [1]\n", 1), "H [0]\n");
    assert_eq!(first("H [0]\n", 1), "H [0]\n");
    assert_eq!(first("H [0]\n", 0), "");
    assert_eq!(
        first("Mine [0]\nH [0]\nMATRIX: Mine = [0 1, 1 0]\n", 1),
        "Mine [0]\nMATRIX: Mine = [0 1, 1 0]\n"
    );
    // noise, the chip and the placing hold for the cut too; pairs of unused qubits go
    let text = "CHIP line 3\nMAP 0->1, 2->0\nH [0]\nH [2]\nNOISE DEP = 0.1\n";
    assert_eq!(
        first(text, 1),
        "CHIP line 3\nMAP 0->1\nH [0]\nNOISE DEP = 0.1\n"
    );
    let looped = "H [0]\nfor q [1,2]:\n    X [q]\nend\nZ [0]\n";
    let full = Model::new(looped).unwrap();
    for at in 0..=full.ops().len() {
        let r = prefix(looped, at);
        assert_eq!(
            r.get("ok"),
            Some(&Json::Bool(full.boundary(at))),
            "{at}: {r:?}"
        );
        if full.boundary(at) {
            let cut = first(looped, at);
            assert_eq!(
                sigs(&parse(&cut).unwrap().circuit),
                sigs(&full.parsed.circuit)[..at]
            );
        }
    }
    // the state is that of the first steps
    let state = |t: &str| api::simulate(t, 1, None, &[], false).unwrap().statevector;
    assert_eq!(
        state(&first("H [0]\nX [0] [1]\nZ [1]\n", 2)),
        state("H [0]\nX [0] [1]\n")
    );
}

#[test]
fn the_highest_mapped_qubit_can_be_emptied() {
    let text =
        "CHIP line 4\nMAP 0->1, 1->0, 2->2, 3->3  # mine\nH [0]\nX [0] [1]\nX [0] [2]\nX [0] [3]\n";
    gives(
        text,
        r#"{"op":"delete","step":3,"line":6}"#,
        "CHIP line 4\nMAP 0->1, 1->0, 2->2  # mine\nH [0]\nX [0] [1]\nX [0] [2]\n",
    );
    gives(
        text,
        r#"{"op":"move","step":3,"line":6,"targets":[1]}"#,
        "CHIP line 4\nMAP 0->1, 1->0, 2->2  # mine\nH [0]\nX [0] [1]\nX [0] [2]\nX [0] [1]\n",
    );
    // the last pair goes with its line
    gives(
        "CHIP line 2\nMAP 1->0\nH [1]\nH [0]\n",
        r#"{"op":"delete","step":0}"#,
        "CHIP line 2\nH [0]\n",
    );
}

#[test]
fn a_knob_is_not_slipped_into_a_plain_circuit() {
    refused(
        "H [0]\n",
        r#"{"op":"insert","gate":"Ry","targets":[0],"angle":"@k"}"#,
        "--vqe",
    );
    refused(
        "Ry(pi) [0]\n",
        r#"{"op":"angle","step":0,"angle":"@"}"#,
        "--vqe",
    );
    gives(
        "Ry(@) [0]\n",
        r#"{"op":"insert","gate":"Rz","targets":[0],"angle":"@"}"#,
        "Ry(@) [0]\nRz(@) [0]\n",
    );
}
