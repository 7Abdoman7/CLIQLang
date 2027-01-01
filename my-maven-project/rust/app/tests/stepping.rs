//! Stepping at the prompt and counting shots (ADR-065): `f`, `b`, `run`, `frun` and `rrun` in any
//! order leave the step number and the state in agreement, `run <shots>` runs every block, and a
//! long `run` writes as it goes.

use std::io::{Read, Write};
use std::process::{Child, Command, Stdio};

/// A circuit file of its own for each call (the tests run in parallel).
fn circuit_file(src: &str) -> std::path::PathBuf {
    static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let id = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("cliq-stepping-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join(format!("{id}.cliq"));
    std::fs::write(&file, src).unwrap();
    file
}

fn spawn(mut cmd: Command) -> Child {
    cmd.env("CLIQ_SEED", "1")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap()
}

fn no_colour(s: &str) -> String {
    let mut out = String::new();
    let mut chars = s.chars();
    while let Some(c) = chars.next() {
        if c == '\u{1b}' {
            chars.by_ref().find(char::is_ascii_alphabetic);
        } else {
            out.push(c);
        }
    }
    out
}

/// What the prompt answers to each of `keys` (without colour), run through `cmd FILE`.
fn answers_from(mut cmd: Command, src: &str, keys: &[&str]) -> Vec<String> {
    cmd.arg(circuit_file(src));
    let mut child = spawn(cmd);
    let mut stdin = child.stdin.take().unwrap();
    let text = format!("{}\nexit\n", keys.join("\n"));
    let writer = std::thread::spawn(move || {
        let _ = stdin.write_all(text.as_bytes());
    });
    let out = child.wait_with_output().unwrap();
    writer.join().unwrap();
    let out = no_colour(&String::from_utf8_lossy(&out.stdout));
    let parts: Vec<String> = out.split("\ncliq> ").skip(1).map(String::from).collect();
    assert_eq!(parts.len(), keys.len() + 1, "{src}\n{keys:?}\n{out}");
    parts[..keys.len()].to_vec()
}

fn answers(src: &str, keys: &[&str]) -> Vec<String> {
    answers_from(Command::new(env!("CARGO_BIN_EXE_cliq")), src, keys)
}

/// The last answer: usually that of `state`.
fn last(src: &str, keys: &[&str]) -> String {
    answers(src, keys).pop().unwrap()
}

/// The kets a state listing shows.
fn kets(answer: &str) -> Vec<&str> {
    answer
        .lines()
        .filter_map(|l| l.trim_start().strip_prefix('|')?.split('\u{27e9}').next())
        .collect()
}

/// The bitstrings and counts of a `run <shots>` table.
fn table(answer: &str) -> Vec<(String, usize)> {
    let mut rows: Vec<(String, usize)> = answer
        .lines()
        .filter_map(|l| {
            let mut w = l.split_whitespace();
            let bits = w.next()?;
            let count = w.next()?.parse().ok()?;
            w.next()?.parse::<f64>().ok()?;
            Some((bits.to_string(), count))
        })
        .collect();
    rows.sort();
    rows
}

// ---- run <shots> ---------------------------------------------------------------------------------

/// "Repeat until 1", then copy it: every shot ends with qubits 0 and 1 at 1.
const REPEAT: &str =
    "while [0] == 0:\nH [0]\nMEASURE [0]\nend\nif [0] == 1:\nX [1]\nMEASURE [1]\nend\n";

#[test]
fn shots_run_every_block() {
    for noise in ["", "NOISE PHASEFLIP = 0.5\n"] {
        // 6 qubits took another path than 2 on a computer with few CPUs
        for (n, bits) in [(2, "11"), (6, "110000")] {
            let src = format!("{noise}{REPEAT}I [{}]\n", n - 1);
            for shots in [1usize, 10, 11, 999, 1000] {
                let got = table(&last(&src, &[&format!("run {shots}")]));
                assert_eq!(got, [(bits.to_string(), shots)], "run {shots} of\n{src}");

                let run = cliq::api::simulate(&src, 3, Some(shots), &[], false).unwrap();
                let index = usize::from_str_radix(bits, 2).unwrap();
                assert_eq!(run.samples.unwrap(), vec![index; shots], "{shots}: {src}");

                let out = Command::new(env!("CARGO_BIN_EXE_cliq"))
                    .arg(circuit_file(&src))
                    .args(["--json", "--seed", "3", "--shots", &shots.to_string()])
                    .output()
                    .unwrap();
                let json = String::from_utf8_lossy(&out.stdout).into_owned();
                let counts = format!("\"counts\": {{\"{bits}\": {shots}}}");
                assert!(json.contains(&counts), "{shots} shots of\n{src}\n{json}");
            }
        }
    }
}

/// A block that runs by chance: qubit 1 follows qubit 0, which is 1 in half of the shots.
#[test]
fn shots_of_a_block_follow_the_chances() {
    let src = "if [2] == 0:\nH [0]\nMEASURE [0]\nend\nif [0] == 1:\nX [1]\nend\nI [2]\n";
    let run = cliq::api::simulate(src, 5, Some(4000), &[], false).unwrap();
    let samples = run.samples.unwrap();
    let ones = samples.iter().filter(|&&i| i == 0b110).count();
    let zeros = samples.iter().filter(|&&i| i == 0).count();
    assert_eq!(ones + zeros, 4000);
    assert!((1840..=2160).contains(&ones), "{ones} of 4000");
}

/// The same seed gives the same table whatever the number of CPUs.
#[cfg(target_os = "linux")]
#[test]
fn shots_do_not_depend_on_the_cpus() {
    if Command::new("taskset").arg("--version").output().is_err() {
        return;
    }
    for src in ["H [0]\nX [0] [1]\nRy(0.7) [2]\n", REPEAT] {
        let keys = ["run 5", "run 100", "run 999", "run 2000"];
        let all = answers(src, &keys);
        let mut one = Command::new("taskset");
        one.args(["-c", &first_cpu(), env!("CARGO_BIN_EXE_cliq")]);
        assert_eq!(answers_from(one, src, &keys), all, "{src}");
    }
}

/// A CPU this process may run on.
#[cfg(target_os = "linux")]
fn first_cpu() -> String {
    let status = std::fs::read_to_string("/proc/self/status").unwrap();
    let list = status
        .lines()
        .find_map(|l| l.strip_prefix("Cpus_allowed_list:"))
        .unwrap();
    let digits = |c: char| !c.is_ascii_digit();
    list.trim().split(digits).next().unwrap().to_string()
}

// ---- f, b, run, frun, rrun -----------------------------------------------------------------------

#[test]
fn frun_goes_on_from_the_current_step() {
    let state = last("H [0]\nH [0]\n", &["f", "frun", "state"]);
    assert_eq!(kets(&state), ["0"], "{state}");
    // 12 qubits and more run fused
    let state = last("H [0]\nX [11]\nH [0]\n", &["f", "frun", "state"]);
    assert_eq!(kets(&state), ["000000000001"], "{state}");
    // 20 qubits and more keep no history
    let state = last("H [0]\nX [19]\nH [0]\n", &["f", "frun", "state"]);
    assert_eq!(kets(&state), ["00000000000000000001"], "{state}");
}

#[test]
fn frun_ends_at_the_last_step() {
    let src = "H [0]\nH [0]\nX [1]\n";
    let got = answers(
        src,
        &["frun", "state", "run", "state", "frun", "state", "f"],
    );
    assert!(got[1].contains("At end of circuit."), "{}", got[1]);
    assert_eq!(kets(&got[1]), ["01"], "{}", got[1]);
    assert_eq!(got[3], got[1]);
    assert_eq!(got[5], got[1]);
    assert!(got[6].contains("End of circuit reached."), "{}", got[6]);
}

#[test]
fn back_after_frun_undoes_one_gate() {
    let src = "H [0]\nS [0]\nX [1]\n";
    let got = answers(
        src,
        &["f", "f", "state", "r", "frun", "b", "state", "b", "b", "b"],
    );
    assert_eq!(got[6], got[2]);
    assert!(got[7].contains("<-- Reverting Step 2: "), "{}", got[7]);
    assert!(got[9].contains("Already at the start"), "{}", got[9]);
}

#[test]
fn back_returns_over_a_break_after_frun() {
    let src = "for [2]:\nbreak\nX [0]\nend\n";
    let want = answers(src, &["f", "f", "b", "state", "f", "state"]);
    let got = answers(src, &["frun", "b", "state", "f", "state"]);
    assert_eq!(got[2], want[3]);
    assert_eq!(got[4], want[5]);
    assert_eq!(kets(&got[4]), ["0"]);
}

#[test]
fn back_undoes_each_pass_of_a_while() {
    let src = "while [0] == 0:\nX [0]\nMEASURE [0]\nend\n";
    let got = answers(src, &["f", "f", "b", "state", "b", "state", "b"]);
    assert_eq!(kets(&got[3]), ["1"], "{}", got[3]);
    assert!(got[3].contains("Current step: 1/1"), "{}", got[3]);
    assert_eq!(kets(&got[5]), ["0"], "{}", got[5]);
    assert!(got[6].contains("Already at the start"), "{}", got[6]);
}

/// `frun` draws the noise of every gate, so it ends where `run` ends.
#[test]
fn frun_has_the_noise_of_run() {
    let gates = "X [0]\nX [0]\nH [1]\nRy(0.4) [1]\nS [1]\nX [0] [1]\nT [1]\nH [1]\n";
    let state = last("NOISE BITFLIP = 1\nX [0]\nX [0]\n", &["frun", "state"]);
    assert_eq!(kets(&state), ["0"], "{state}");
    for noise in [
        "NOISE BITFLIP = 0.5",
        "NOISE PHASEFLIP = 0.5",
        "NOISE DEP = 0.5",
        "NOISE FID = 0.7",
        "NOISE DAMP = 0.3",
        "NOISE MEAS_ERROR = 0.5",
        "NOISE BITFLIP = 0.4\nNOISE PHASEFLIP = 0.4\nNOISE DEP = 0.2",
    ] {
        let src = format!("{noise}\n{gates}MEASURE [0]\n");
        let read = cliq::api::simulate(&src, 1, None, &[], false).unwrap();
        assert!(read.warnings.is_empty(), "{:?}", read.warnings);
        let run = last(&src, &["run", "state"]);
        assert_eq!(last(&src, &["frun", "state"]), run, "{src}");
        assert_eq!(last(&src, &["f", "f", "f", "frun", "state"]), run, "{src}");
    }
}

#[test]
fn back_from_20_qubits_changes_nothing() {
    let src = "X [19]\nH [0]\n";
    for keys in [
        &["f", "b", "state"][..],
        &["f", "b", "b", "b", "state"],
        &["b", "f", "b", "state"],
    ] {
        let got = answers(src, keys);
        let state = got.last().unwrap();
        assert_eq!(kets(state), ["00000000000000000001"], "{keys:?}");
        assert!(state.contains("Current step: 2/2"), "{state}");
        assert!(got[keys.len() - 2].contains("Cannot step back"), "{got:?}");
    }
    let ends = last(src, &["run", "state"]);
    assert_eq!(last(src, &["f", "b", "run", "state"]), ends);
    assert_eq!(last(src, &["f", "b", "frun", "state"]), ends);
    assert!(last(src, &["b"]).contains("Already at the start"));
    // one pass of a `while` is a step too, even though the step number stays
    let src = "while [0] == 0:\nX [0]\nMEASURE [0]\nend\nI [19]\n";
    assert!(last(src, &["f", "b"]).contains("Cannot step back"));
}

/// A step back also takes back the bits it measured, so going on again takes the same branch.
#[test]
fn back_over_a_measurement_forgets_its_bit() {
    let src = "X [0]\nif [0] == 1:\nX [1]\nend\nMEASURE [0]\n";
    let got = answers(
        src,
        &[
            "f", "f", "f", "b", "b", "b", "f", "f", "state", "run", "state",
        ],
    );
    assert!(got[1].contains("Condition not met"), "{}", got[1]);
    assert_eq!(got[7], got[1]);
    assert_eq!(kets(&got[8]), ["10"], "{}", got[8]);
    assert_eq!(kets(&got[10]), ["10"], "{}", got[10]);
    // the bits from before the measurement are there again
    let src = "X [0]\nMEASURE [0]\nX [0]\nMEASURE [0]\nif [0] == 1:\nX [1]\nend\nI [11]\n";
    let keys = ["run", "b", "b", "b", "state"];
    assert_eq!(
        last(src, &["frun", "b", "b", "b", "state"]),
        last(src, &keys)
    );
    // frun goes on from the bits it finds
    let src = "MEASURE [0]\nif [0] == 0:\nX [1]\nend\nX [0]\nMEASURE [0]\n";
    for run in ["run", "frun"] {
        let state = last(src, &[run, "b", "b", "b", run, "state"]);
        assert_eq!(kets(&state), ["11"], "{run}: {state}");
    }
}

#[test]
fn back_counts_the_passes_of_a_while_down() {
    let src = "while [0] == 0:\nX [0] [1]\nX [1]\nMEASURE [0]\nend\n";
    let src = src.replace("X [0] [1]\nX [1]", "X [1] [0]\nX [1]");
    let got = answers(
        &src,
        &["f", "f", "b", "f", "b", "b", "f", "f", "f", "state"],
    );
    for (i, pass) in [(0, 1), (1, 2), (3, 2), (6, 1), (7, 2)] {
        let want = format!("[while] Iteration {pass} starting...");
        assert!(got[i].contains(&want), "{i}: {}", got[i]);
    }
    assert!(got[8].contains("While condition false"), "{}", got[8]);
    // a whole run in between leaves no count behind
    let again = answers(&src, &["f", "frun", "b", "f"]);
    assert!(again[3].contains("Iteration 2 starting"), "{}", again[3]);
}

/// The states `b` returns to fit in a fixed amount of memory; past it, `b` says so.
#[cfg(target_os = "linux")]
#[test]
fn back_keeps_a_bounded_number_of_states() {
    // 128 states of 19 qubits fit
    let src = format!("I [18]\n{}", "X [0]\n".repeat(150));
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_cliq"));
    cmd.arg(circuit_file(&src));
    let mut child = spawn(cmd);
    let mut stdin = child.stdin.take().unwrap();
    let keys = format!("frun\n{}state\n", "b\n".repeat(129));
    stdin.write_all(keys.as_bytes()).unwrap();
    let mut stdout = child.stdout.take().unwrap();
    let (mut buf, mut text) = (vec![0u8; 1 << 16], Vec::new());
    while no_colour(&String::from_utf8_lossy(&text))
        .matches("\ncliq> ")
        .count()
        < 132
    {
        let k = stdout.read(&mut buf).unwrap();
        assert_ne!(k, 0);
        text.extend_from_slice(&buf[..k]);
    }
    let peak = peak_kb(&child);
    stdin.write_all(b"exit\n").unwrap();
    assert!(child.wait().unwrap().success());
    let text = no_colour(&String::from_utf8_lossy(&text));
    let parts: Vec<&str> = text.split("\ncliq> ").skip(1).collect();
    assert!(
        parts[128].contains("<-- Reverting Step 24: "),
        "{}",
        parts[128]
    );
    assert!(
        parts[129]
            .contains("Cannot step back further: at 19 qubits CLIQ keeps the last 128 states."),
        "{}",
        parts[129]
    );
    assert!(
        parts[130].contains("Current step: 24/151"),
        "{}",
        parts[130]
    );
    assert!(peak < 1200 << 10, "{peak} kB");
}

struct Lcg(u64);

impl Lcg {
    fn below(&mut self, n: usize) -> usize {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1);
        ((self.0 >> 33) as usize) % n
    }
}

/// A random circuit without measurements on `n` qubits, with loops, `break`, `continue` and `if`.
fn random_circuit(r: &mut Lcg, n: usize) -> String {
    let gate = |r: &mut Lcg| {
        let q = r.below(n);
        let p = (q + 1 + r.below(n - 1)) % n;
        match r.below(7) {
            0 | 1 => format!("H [{q}]\n"),
            2 => format!("X [{q}]\n"),
            3 => format!("T [{q}]\n"),
            4 => format!("Ry(0.{}) [{q}]\n", 1 + r.below(9)),
            5 => format!("X [{q}] [{p}]\n"),
            _ => format!("SWAP [{q},{p}]\n"),
        }
    };
    let mut src = format!("I [{}]\n", n - 1);
    for _ in 0..3 + r.below(4) {
        match r.below(6) {
            0 => {
                src += &format!("for [{}]:\n", 1 + r.below(3));
                src += &gate(r);
                src += ["", "break\n", "continue\n"][r.below(3)];
                src += &gate(r);
                src += "end\n";
            }
            1 => src += &format!("if [0] == {}:\n{}{}end\n", r.below(2), gate(r), gate(r)),
            2 => src += &format!("while [0] == 0:\n{}break\n{}end\n", gate(r), gate(r)),
            _ => {
                src += &gate(r);
                src += &gate(r);
            }
        }
    }
    src
}

/// A random circuit that measures: qubits 0 and 1 are always 0 or 1, so every outcome is
/// certain, and `if` and `while` read them; the others hold any state.
fn random_measured_circuit(r: &mut Lcg, n: usize) -> String {
    let gate = |r: &mut Lcg| {
        let q = 2 + r.below(n - 2);
        match r.below(8) {
            0 => "X [0]\n".into(),
            1 => "X [1]\n".into(),
            2 => "X [0] [1]\n".into(),
            3 | 4 => format!("MEASURE [{}]\n", ["0", "1", "0,1"][r.below(3)]),
            5 => format!("H [{q}]\n"),
            6 => format!("Ry(0.{}) [{q}]\n", 1 + r.below(9)),
            _ => format!("X [{}] [{q}]\n", r.below(2)),
        }
    };
    let cond = |r: &mut Lcg| format!("[{}] == {}", r.below(2), r.below(2));
    let mut src = format!("I [{}]\n", n - 1);
    for _ in 0..3 + r.below(4) {
        match r.below(6) {
            0 => {
                let leave = ["", "break\n", "continue\n"][r.below(3)];
                let (count, c) = (1 + r.below(3), cond(r));
                src += &format!(
                    "for [{count}]:\n{}if {c}:\n{}{leave}end\n",
                    gate(r),
                    gate(r)
                );
                src += &gate(r);
                src += "end\n";
            }
            1 => src += &format!("if {}:\n{}{}end\n", cond(r), gate(r), gate(r)),
            2 | 3 => {
                // counts qubits 1 and 0 up to 11: up to three passes, and one more to leave
                let leave = ["", "break\n", "continue\n"][r.below(3)];
                let q = 2 + r.below(n - 2);
                src += "while [0] == 0 or [1] == 0:\nX [0] [1]\nX [0]\nMEASURE [0,1]\n";
                src += &format!("H [{q}]\nif {}:\n{leave}end\nT [{q}]\nend\n", cond(r));
            }
            _ => {
                src += &gate(r);
                src += &gate(r);
            }
        }
    }
    src
}

/// Random keys on random circuits against a model: stepping with `f` alone gives the list of
/// places (`state` at each), and every other key moves along that list.
#[test]
fn every_mix_of_keys_agrees_with_plain_stepping() {
    let mut r = Lcg(2026);
    for round in 0..240 {
        // mostly small, some at the sizes that run fused
        let n = if round % 10 == 9 { 12 } else { 2 + r.below(3) };
        // no blocks at 12 qubits every other time: blocks switch the fusion off
        let src = if round % 20 == 19 {
            format!(
                "H [0]\nX [0] [11]\nH [0]\nH [3]\nT [3]\nH [3]\nRy(0.{}) [5]\n",
                1 + r.below(9)
            )
        } else if round % 2 == 0 {
            random_measured_circuit(&mut r, n + 1)
        } else {
            random_circuit(&mut r, n)
        };
        let steps: Vec<&str> = std::iter::once("state")
            .chain([["f", "state"]; 40].into_iter().flatten())
            .collect();
        // what `f` prints from each place, and the places
        let walk = answers(&src, &steps);
        let end = walk
            .iter()
            .step_by(2)
            .position(|a| a.contains("At end of circuit."))
            .unwrap_or_else(|| panic!("{src}"));
        let place = |p: usize| &walk[2 * p];
        let forward = |p: usize| &walk[2 * p + 1];
        let step = |p: usize| place(p).lines().next();

        let mut keys = Vec::new();
        let mut want = Vec::new();
        let (mut at, mut undo) = (0, Vec::new());
        for _ in 0..30 {
            let key = ["f", "f", "f", "b", "b", "b", "run", "frun", "rrun", "r"][r.below(10)];
            let from = at;
            match key {
                "b" => at = undo.pop().unwrap_or(at),
                "f" if at < end => {
                    undo.push(at);
                    at += 1;
                }
                "f" => {}
                _ => {
                    if key.starts_with('r') && key != "run" {
                        (at, undo) = (0, Vec::new());
                    }
                    while key != "r" && at < end {
                        // to `frun` all passes of a `while` are one step
                        let pass = key == "frun" && at > from && step(at) == step(at - 1);
                        if !pass {
                            undo.push(at);
                        }
                        at += 1;
                    }
                }
            }
            keys.extend([key, "state"]);
            want.push((from, at));
        }
        let got = answers(&src, &keys);
        for (i, &(from, at)) in want.iter().enumerate() {
            let done = &keys[..=2 * i];
            assert_eq!(got[2 * i + 1], *place(at), "after {done:?} on\n{src}");
            if keys[2 * i] == "f" {
                // the same branch, the same pass of a `while`
                assert_eq!(got[2 * i], *forward(from), "{done:?} on\n{src}");
            }
        }
    }
}

// ---- a long run writes as it goes ----------------------------------------------------------------

/// Every amplitude of 12 qubits non-zero, then many gates: a `run` with 45 MB of text.
fn long_run() -> String {
    let mut src = String::from("H [0,1,2,3,4,5,6,7,8,9,10,11]\n");
    for i in 0..200 {
        src += &format!("Ry(0.1) [{}]\n", i % 12);
    }
    src
}

/// The most memory `child` has used, in kB.
#[cfg(target_os = "linux")]
fn peak_kb(child: &Child) -> usize {
    let status = std::fs::read_to_string(format!("/proc/{}/status", child.id())).unwrap();
    let line = status.lines().find_map(|l| l.strip_prefix("VmHWM:"));
    let kb = line.unwrap().trim().strip_suffix(" kB").unwrap();
    kb.parse().unwrap()
}

/// `run` does not hold its text back: with 45 MB printed the program stays small.
#[cfg(target_os = "linux")]
#[test]
fn run_does_not_collect_its_output() {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_cliq"));
    cmd.arg(circuit_file(&long_run()));
    let mut child = spawn(cmd);
    let mut stdin = child.stdin.take().unwrap();
    stdin.write_all(b"run\n").unwrap();
    let mut stdout = child.stdout.take().unwrap();
    let (mut buf, mut seen, mut tail) = (vec![0u8; 1 << 16], 0, Vec::new());
    // up to the prompt after the run
    while seen < 1 << 20 || !tail.ends_with(b"\ncliq> ") {
        let k = stdout.read(&mut buf).unwrap();
        assert_ne!(k, 0, "ended after {seen} bytes");
        seen += k;
        tail.extend_from_slice(&buf[..k]);
        tail.drain(..tail.len().saturating_sub(16));
    }
    let peak = peak_kb(&child);
    stdin.write_all(b"exit\n").unwrap();
    drop(stdin);
    std::io::copy(&mut stdout, &mut std::io::sink()).unwrap();
    assert!(child.wait().unwrap().success());
    assert!(seen > 40 << 20, "only {seen} bytes printed");
    assert!(
        peak < 40 << 10,
        "{peak} kB of memory for {seen} bytes of text"
    );
}

/// `cliq FILE | head`: once nobody reads the output, the session ends, without an error.
#[test]
fn a_closed_pipe_ends_the_session() {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_cliq"));
    cmd.arg(circuit_file(&long_run()));
    let mut child = spawn(cmd);
    // stays open: nothing but the closed output can end the session
    let mut stdin = child.stdin.take().unwrap();
    stdin.write_all(b"run\n").unwrap();
    let mut stdout = child.stdout.take().unwrap();
    let mut some = [0u8; 4096];
    stdout.read_exact(&mut some).unwrap();
    drop(stdout);
    let limit = std::time::Instant::now() + std::time::Duration::from_secs(60);
    let status = loop {
        if let Some(status) = child.try_wait().unwrap() {
            break status;
        }
        if std::time::Instant::now() > limit {
            child.kill().unwrap();
            panic!("still running after its output was closed");
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    };
    let mut err = String::new();
    child
        .stderr
        .take()
        .unwrap()
        .read_to_string(&mut err)
        .unwrap();
    assert!(status.success(), "{status}: {err}");
    assert!(!err.contains("panicked"), "{err}");
}

// ---- warnings through the library ----------------------------------------------------------------

/// What the parser skips is reported to the Python package, as the command line reports it.
#[test]
fn parser_warnings_reach_the_library() {
    use cliq::api;
    let src = "H [0]\nthis is no gate\nX [0] [1]\n";
    let want = ["Warning: Unrecognized syntax on line 2: this is no gate"];
    assert_eq!(
        api::simulate(src, 1, None, &[], false).unwrap().warnings,
        want
    );
    assert_eq!(api::cliq_to_qasm(src, true).unwrap().1, want);
    for backend in [
        api::Backend::StateVector,
        api::Backend::Density,
        api::Backend::Stabilizer,
        api::Backend::Mps,
    ] {
        let request = api::JsonRequest {
            on: Default::default(),
            mitigate: None,
            approximate: false,
            backend,
            seed: 1,
            shots: None,
            expect: vec![],
            qubits: None,
            memory: false,
            state: true,
            q0_right: false,
            bond_dim: None,
            cutoff: None,
        };
        assert_eq!(api::run_json(src, &request).unwrap().1, want, "{backend:?}");
    }
    let vqe = "Ry(@) [0]\nthis is no gate\n";
    let got = api::vqe(vqe, "Z0", 5, "bfgs", true, Some(1)).unwrap();
    assert_eq!(got.warnings, want);
    // OpenQASM text given as CLIQ source: nothing of it runs, and it must not be silent
    let qasm = "OPENQASM 2.0;\nqreg q[2];\nx q[0];\n";
    assert_eq!(
        api::simulate(qasm, 1, None, &[], false)
            .unwrap()
            .warnings
            .len(),
        3
    );
    // and a clean circuit has none
    assert!(
        api::simulate("H [0]\n", 1, None, &[], false)
            .unwrap()
            .warnings
            .is_empty()
    );
}
