//! Relaxation over time, idle layers, two-qubit errors, one-sided readout errors and `KRAUS:`
//! channels (ADR-075), against their formulas, and the sampled shots against the density matrix.

use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// A folder of its own for one test, removed when it ends.
struct Dir(PathBuf);

impl Dir {
    fn new(name: &str) -> Dir {
        let d = std::env::temp_dir().join(format!("cliq-channels-{}-{name}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        Dir(d)
    }

    fn write(&self, name: &str, text: &str) -> PathBuf {
        let p = self.0.join(name);
        std::fs::write(&p, text).unwrap();
        p
    }
}

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// `cliq FILE args` with `input` typed: (success, stdout, stderr) without colours.
fn cliq(file: &Path, args: &[&str], input: &str) -> (bool, String, String) {
    let mut child = Command::new(env!("CARGO_BIN_EXE_cliq"))
        .arg(file)
        .args(args)
        .env("CLIQ_SEED", "1")
        .env("CLIQ_COLOR", "never")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    // a run that ends at once does not read it
    let _ = child.stdin.take().unwrap().write_all(input.as_bytes());
    let out = child.wait_with_output().unwrap();
    (
        out.status.success(),
        plain(&String::from_utf8_lossy(&out.stdout)),
        plain(&String::from_utf8_lossy(&out.stderr)),
    )
}

fn plain(text: &str) -> String {
    let mut out = String::new();
    let mut chars = text.chars();
    while let Some(c) = chars.next() {
        if c == '\u{1b}' {
            chars.by_ref().find(char::is_ascii_alphabetic);
        } else {
            out.push(c);
        }
    }
    out
}

/// The numbers a JSON run prints under `key`.
fn list(json: &str, key: &str) -> Vec<f64> {
    let start = format!("\"{key}\": [");
    let at = json
        .find(&start)
        .unwrap_or_else(|| panic!("no {key} in {json}"))
        + start.len();
    let end = at + json[at..].find(']').unwrap();
    json[at..end]
        .split(", ")
        .map(|p| p.parse().unwrap())
        .collect()
}

/// `key` of the density matrix run of `src`.
fn exact(dir: &Dir, src: &str, key: &str) -> Vec<f64> {
    let file = dir.write("c.cliq", src);
    let (ok, out, err) = cliq(&file, &["--json", "--density"], "");
    assert!(ok, "{err}\n{src}");
    list(&out, key)
}

#[track_caller]
fn near(got: &[f64], want: &[f64]) {
    assert!(
        got.len() == want.len() && got.iter().zip(want).all(|(a, b)| (a - b).abs() < 1e-7),
        "got {got:?}, want {want:?}"
    );
}

/// What stops `src`.
fn refused(dir: &Dir, src: &str) -> String {
    let file = dir.write("bad.cliq", src);
    let (ok, out, err) = cliq(&file, &["--json"], "");
    assert!(!ok, "accepted:\n{src}\n{out}");
    err
}

#[test]
fn t1_takes_the_excited_state_to_zero() {
    let dir = Dir::new("t1");
    let p = (-0.1f64).exp();
    let src = "NOISE T1 = 100us\nNOISE TIME 1Q = 10us\nX [0]\n";
    near(&exact(&dir, src, "probabilities"), &[1.0 - p, p]);
    // three slots for q1: q0 waits two of them, and decays all the while
    let src = "NOISE T1 = 100us\nNOISE TIME 1Q = 10us\nX [0]\nH [1]\nH [1]\nH [1]\n";
    let p = (-0.3f64).exp();
    let got = exact(&dir, src, "probabilities");
    near(&[got[2] + got[3]], &[p]);
    // without a T1 line nothing decays
    let src = "NOISE T2 = 1us\nNOISE TIME 1Q = 1ms\nX [0]\n";
    near(&exact(&dir, src, "probabilities"), &[0.0, 1.0]);
}

#[test]
fn t2_shrinks_the_coherence() {
    let dir = Dir::new("t2");
    for (lines, t1, t2) in [
        ("NOISE T1 = 100us\nNOISE T2 = 80us\n", 100.0, 80.0),
        ("NOISE T1 = 100us\nNOISE T2 = 200us\n", 100.0, 200.0),
        ("NOISE T1 = 100us\n", 100.0, 200.0),
        ("NOISE T2 = 80us\n", f64::INFINITY, 80.0),
    ] {
        let src = format!("{lines}NOISE TIME 1Q = 20us\nH [0]\n");
        // rho = [[1 - p1, c], [c, p1]]
        let p1 = 0.5 * (-20.0f64 / t1).exp();
        let c = 0.5 * (-20.0f64 / t2).exp();
        let rho = exact(&dir, &src, "probabilities");
        near(&rho, &[1.0 - p1, p1]);
        let file = dir.write("c.cliq", &src);
        let (ok, out, err) = cliq(&file, &["--json", "--density", "--expect", "X0"], "");
        assert!(ok, "{err}");
        let at = out.find("\"value\": ").unwrap() + 9;
        let x: f64 = out[at..at + out[at..].find(',').unwrap()].parse().unwrap();
        near(&[x], &[2.0 * c]);
    }
}

#[test]
fn gate_and_readout_times_are_the_defaults_or_the_lines() {
    let dir = Dir::new("times");
    let one = |t: f64| (-t / 10_000.0).exp();
    let q0 = |src: &str| {
        let p = exact(&dir, src, "probabilities");
        p[p.len() / 2..].iter().sum::<f64>()
    };
    let t1 = "NOISE T1 = 10us\n";
    near(&[q0(&format!("{t1}X [0]\n"))], &[one(32.0)]);
    // the readout of another qubit is waited for; a qubit's own changes nothing of it
    near(&[q0(&format!("{t1}X [0]\nMEASURE [1]\n"))], &[one(2300.0)]);
    near(
        &[q0(&format!("{t1}X [0]\nMEASURE [0]\nH [1]\nH [1]\n"))],
        &[one(32.0)],
    );
    // CNOT: 68 ns; for q0, q1 it is what the narrowest line says
    let cnot = format!("{t1}X [0]\nX [1] [0]\n");
    let after = |lines: &str| q0(&format!("{lines}{cnot}"));
    near(&[after("")], &[one(100.0)]);
    near(&[after("NOISE TIME 2Q = 1us\n")], &[one(1032.0)]);
    let narrow = "NOISE TIME CNOT [0,1] = 250ns\nNOISE TIME CNOT = 1us\nNOISE TIME 2Q = 2us\n";
    near(&[after(narrow)], &[one(282.0)]);
    // a Toffoli takes six two-qubit gates
    let src = format!("{t1}X [0]\nCCX [1,2,0]\n");
    near(&[q0(&src)], &[one(32.0 + 408.0)]);

    let file = dir.write("c.cliq", "NOISE T1 = 10us\nX [0]\n");
    let (_, out, _) = cliq(&file, &[], "draw\nexit\n");
    let said = "Gate times: 1Q 32ns, 2Q 68ns, 3Q and more 408ns, readout 2.3us";
    assert!(out.contains(said) && out.contains("T1 10us"), "{out}");
}

#[test]
fn idle_noise_hits_the_layers_a_qubit_waits() {
    let dir = Dir::new("idle");
    let p = f64::from(0.3f32);
    let q0 = |src: &str| {
        let p = exact(&dir, src, "probabilities");
        p[p.len() / 2..].iter().sum::<f64>()
    };
    // one layer of waiting: X or Y (two of the three) flip the qubit back
    near(
        &[q0("NOISE IDLE = 0.3\nX [0]\nH [1]\nH [1]\n")],
        &[1.0 - 2.0 * p / 3.0],
    );
    let flip = 2.0 * p / 3.0;
    let twice = 2.0 * flip * (1.0 - flip);
    near(
        &[q0("NOISE IDLE [0] = 0.3\nX [0]\nH [1]\nH [1]\nH [1]\n")],
        &[1.0 - twice],
    );
    near(&[q0("NOISE IDLE [1] = 0.3\nX [0]\nH [1]\nH [1]\n")], &[1.0]);
}

#[test]
fn dep2_is_the_fifteen_pauli_pairs() {
    let dir = Dir::new("dep2");
    let p = f64::from(0.3f32);
    let (same, other) = (1.0 - p + p * 3.0 / 15.0, p * 4.0 / 15.0);
    near(
        &exact(&dir, "NOISE DEP2 CNOT = 0.3\nCNOT [0,1]\n", "probabilities"),
        &[same, other, other, other],
    );
    // a global one leaves one-qubit gates alone
    near(
        &exact(&dir, "NOISE DEP2 = 0.3\nH [0]\nH [0]\n", "probabilities"),
        &[1.0, 0.0],
    );
    // on each gate of a line with a shared control
    let two = "NOISE DEP2 = 0.3\nCNOT [0,1]\nCNOT [0,2]\n";
    let one = "NOISE DEP2 = 0.3\nX [0] [1,2]\n";
    near(
        &exact(&dir, one, "probabilities"),
        &exact(&dir, two, "probabilities"),
    );
}

#[test]
fn readout_errors_for_zero_and_one_differ() {
    let dir = Dir::new("readout");
    let (a, b) = (f64::from(0.02f32), f64::from(0.05f32));
    for lines in [
        "NOISE MEAS_ERROR = 0.02 0.05\n",
        "NOISE MEAS_ERROR [0,1] = 0.02 0.05\n",
    ] {
        let src = format!("{lines}X [0]\nI [1]\n");
        near(
            &exact(&dir, &src, "readout_probabilities"),
            &[b * (1.0 - a), b * a, (1.0 - b) * (1.0 - a), (1.0 - b) * a],
        );
    }
    // a measurement in the circuit reads with the same two chances
    let file = dir.write("c.cliq", "NOISE MEAS_ERROR = 0 1\nX [0]\nMEASURE [0,1]\n");
    let (ok, out, err) = cliq(&file, &["--json"], "");
    assert!(
        ok && out.contains("\"measured\": {\"0\": 0, \"1\": 0}"),
        "{err}{out}"
    );
}

const DECAY: &str = "KRAUS: MYDECAY = [1 0 0 0.9] [0 0.4358898943540674 0 0]\n";

#[test]
fn a_kraus_channel_is_applied_as_written() {
    let dir = Dir::new("kraus");
    let src = format!("{DECAY}NOISE CHANNEL MYDECAY X [0] = 1\nX [0]\n");
    near(&exact(&dir, &src, "probabilities"), &[0.19, 0.81]);
    // with chance one half; the KRAUS line may follow
    let src = format!("NOISE CHANNEL MYDECAY = 0.5\nX [0]\n{DECAY}");
    near(&exact(&dir, &src, "probabilities"), &[0.095, 0.905]);
    // on two qubits the lower number is the operator's first bit
    let flip = "KRAUS: FLIPFIRST = [0 0 1 0 0 0 0 1 1 0 0 0 0 1 0 0]\n";
    let src = format!("{flip}NOISE CHANNEL FLIPFIRST CNOT = 1\nCNOT [1,0]\n");
    near(&exact(&dir, &src, "probabilities"), &[0.0, 0.0, 1.0, 0.0]);
    // in a noise file, with its own channel
    dir.write("d.noise", &format!("{DECAY}CHANNEL MYDECAY = 1\n"));
    near(
        &exact(&dir, "NOISE FROM \"d.noise\"\nX [0]\n", "probabilities"),
        &[0.19, 0.81],
    );
}

#[test]
fn mistakes_are_named() {
    let dir = Dir::new("mistakes");
    for (src, words) in [
        (
            "NOISE T1 = 10us\nNOISE T2 = 25us\nH [0]\n",
            "T2 can be at most 20us",
        ),
        ("NOISE T2 [1] = 25us\nNOISE T1 = 10us\nH [1]\n", "on line 1"),
        ("NOISE T1 = 100\nH [0]\n", "unit"),
        ("NOISE T1 = 0us\nH [0]\n", "unit"),
        ("NOISE T1 H = 1us\nH [0]\n", "NOISE T1 [0] = 100us"),
        ("NOISE T1: 1us\nH [0]\n", "NOISE T1 = 1us"),
        ("NOISE TIME = 1us\nH [0]\n", "NOISE TIME 2Q = 68ns"),
        ("NOISE TIME FOO = 1us\nH [0]\n", "names no gate"),
        ("NOISE TIME 2Q [0,1] = 1us\nH [0]\n", "CNOT [0,1]"),
        ("NOISE IDLE CNOT = 0.1\nH [0]\n", "takes a qubit"),
        ("NOISE IDLE = 2\nH [0]\n", "from 0 to 1"),
        ("NOISE DEP2 [0] = 0.1\nH [0]\n", "no qubit"),
        (
            "NOISE DEP2 = 0.1\nCCX [0,1,2]\n",
            "on line 2 acts on 3 qubit",
        ),
        ("NOISE DEP2 H = 0.1\nH [0]\n", "two-qubit error"),
        ("NOISE CHANNEL NONE = 1\nH [0]\n", "KRAUS:"),
        ("NOISE CHANNEL = 1\nH [0]\n", "name"),
        (
            "KRAUS: BAD = [1 0 0 0.9]\nH [0]\n",
            "off from the identity by 1.900e-1",
        ),
        ("KRAUS: BAD = [1 0 0]\nH [0]\n", "3 numbers"),
        ("KRAUS: BAD = [1e999 0 0 1]\nH [0]\n", "not a number"),
        (
            "KRAUS: BAD = [99999999999999999999 0 0 99999999999999999999]\nH [0]\n",
            "identity",
        ),
        ("KRAUS: BAD = 1 0 0 1\nH [0]\n", "row of lists"),
        (
            "KRAUS: A = [1 0 0 1]\nKRAUS: A = [0 1 1 0]\nH [0]\n",
            "again",
        ),
        ("NOISE MEAS_ERROR = 0.1 0.2 0.3\nH [0]\n", "not a number"),
        ("NOISE DEP = 0.1 0.2\nH [0]\n", "not a number"),
    ] {
        let err = refused(&dir, src);
        assert!(err.contains(words), "{src} -> {err}");
    }
    let many = format!("KRAUS: M = {}\nH [0]\n", "[1 0 0 1] ".repeat(10_000));
    assert!(refused(&dir, &many).contains("more than 16"));
    let deep = format!("KRAUS: D = [{}1 0 0 1]\nH [0]\n", "(".repeat(100_000));
    refused(&dir, &deep);
    let lines: String = (0..100)
        .map(|k| format!("KRAUS: C{k} = [1 0 0 1]\n"))
        .collect();
    assert!(refused(&dir, &format!("{lines}H [0]\n")).contains("channels"));

    // a file's words are not repeated
    dir.write("x.noise", "CHANNEL hunter2 = 1\n");
    let err = refused(&dir, "NOISE FROM \"x.noise\"\nH [0]\n");
    assert!(!err.contains("hunter2") && err.contains("line 1"), "{err}");

    let file = dir.write("w.cliq", "NOISE DEP2 = 0.95\nNOISE TIME 1Q = 1us\nH [0]\n");
    let (ok, _, err) = cliq(&file, &["--json"], "");
    assert!(
        ok && err.contains("15/16") && err.contains("without NOISE T1"),
        "{err}"
    );
}

/// Every new channel at once, and some old noise, ending in gates that turn phases into
/// probabilities.
const ALL: &str = "\
KRAUS: MYDECAY = [1 0 0 0.9] [0 0.4358898943540674 0 0]
KRAUS: ZZ = [0.9 0 0 0 0 0.9 0 0 0 0 0.9 0 0 0 0 0.9] [0.4358898943540674 0 0 0 0 -0.4358898943540674 0 0 0 0 -0.4358898943540674 0 0 0 0 0.4358898943540674]
NOISE T1 = 3us
NOISE T2 = 2us
NOISE T1 [2] = 1us
NOISE TIME 1Q = 200ns
NOISE TIME CNOT = 400ns
NOISE IDLE = 0.03
NOISE DEP2 CNOT = 0.08
NOISE DEP H = 0.02
NOISE CHANNEL MYDECAY H = 0.6
NOISE CHANNEL ZZ CNOT [] = 0
NOISE CHANNEL ZZ = 0.5
NOISE MEAS_ERROR = 0.02 0.07
H [0]
Ry(0.7) [] [2]
CNOT [0,1]
X [0] [1,2]
MEASURE [1]
SWAP [] [1,2]
S [0]
H [0]
Rx(1.1) [] [1]
H [2]
";

#[test]
fn sampled_shots_agree_with_the_density_matrix() {
    let dir = Dir::new("agree");
    let all = ALL.replace("NOISE CHANNEL ZZ CNOT [] = 0\n", "");
    // Pauli errors only, without a measurement: the shots that draw their errors first
    let pauli = "NOISE T2 = 1us\nNOISE IDLE = 0.05\nNOISE DEP2 = 0.1\nNOISE DEP = 0.02\n\
                 NOISE MEAS_ERROR = 0.02 0.07\nNOISE TIME 1Q = 300ns\n\
                 H [0]\nCNOT [0,1]\nH [2]\nH [2]\nH [2]\nCNOT [1,2]\nH [0]\nH [1]\n";
    for src in [all.as_str(), pauli] {
        let want = exact(&dir, src, "readout_probabilities");
        let file = dir.write("c.cliq", src);
        let shots = 60_000.0;
        let (ok, out, err) = cliq(
            &file,
            &["--json", "--seed", "4", "--shots", "60000", "--memory"],
            "",
        );
        assert!(ok, "{err}");
        let at = out.find("\"counts\": {").unwrap() + 11;
        let counts = &out[at..at + out[at..].find('}').unwrap()];
        let mut got = vec![0.0; want.len()];
        for pair in counts.split(", ") {
            let (bits, n) = pair.split_once(": ").unwrap();
            let k = usize::from_str_radix(bits.trim_matches('"'), 2).unwrap();
            got[k] = n.parse::<f64>().unwrap() / shots;
        }
        for (g, w) in got.iter().zip(&want) {
            let sigma = (w * (1.0 - w) / shots).sqrt();
            assert!(
                (g - w).abs() < 5.0 * sigma + 1e-4,
                "{got:?}\n{want:?}\n{src}"
            );
        }
    }
}

/// The state printed last.
fn last_state(out: &str) -> String {
    let at = out.rfind("|0").unwrap();
    let start = out[..at].rfind(':').unwrap_or(0);
    let from = out[..start].rfind("State").unwrap();
    out[from..]
        .lines()
        .filter(|l| l.contains("(P = "))
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn run_frun_and_stepping_back_agree() {
    let dir = Dir::new("stepping");
    // 12 qubits: `frun` keeps no history and rebuilds it for `b`
    for extra in ["", "H [11]\n"] {
        let src = format!(
            "{}{extra}",
            ALL.replace("NOISE CHANNEL ZZ CNOT [] = 0\n", "")
        );
        let file = dir.write("c.cliq", &src);
        let state = |input: &str| {
            let (ok, out, err) = cliq(&file, &[], &format!("{input}state\nexit\n"));
            assert!(ok, "{err}");
            last_state(&out)
        };
        let steps = src
            .lines()
            .filter(|l| l.contains('[') && !l.starts_with("NOISE") && !l.starts_with("KRAUS"))
            .count();
        let ran = state("run\n");
        assert_eq!(ran, state("frun\n"));
        let before = state(&"f\n".repeat(steps - 1));
        assert_ne!(before, ran);
        assert_eq!(before, state("run\nb\n"));
        assert_eq!(before, state("frun\nb\n"));
    }
}

#[test]
fn an_unused_feature_changes_nothing() {
    let dir = Dir::new("unused");
    let run = |src: &str| {
        let file = dir.write("c.cliq", src);
        let (ok, out, err) = cliq(&file, &["--json", "--seed", "3", "--shots", "200"], "");
        assert!(ok, "{err}");
        out
    };
    let base = "NOISE DEP = 0.1\nH [0]\nCNOT [0,1]\n";
    let with = format!("{DECAY}NOISE IDLE = 0\nNOISE DEP2 = 0\nNOISE TIME 1Q = 1us\n{base}");
    assert_eq!(run(base), run(&with));
}

/// P(bits) of the exact run of `src` with `args`, and what it warns of.
fn chance(dir: &Dir, src: &str, args: &[&str], bits: &str) -> (f64, String) {
    let file = dir.write("c.cliq", src);
    let mut all = vec!["--json", "--density"];
    all.extend(args);
    let (ok, out, err) = cliq(&file, &all, "");
    assert!(ok, "{err}\n{src}");
    let k = usize::from_str_radix(bits, 2).unwrap();
    (list(&out, "probabilities")[k], err)
}

#[test]
fn routing_swaps_take_time_without_swap_noise() {
    let dir = Dir::new("routing");
    let circuit = "NOISE T1 = 1us\nX [0]\nCNOT [0,2]\n";
    let chip = format!("CHIP line 3\nMAP 0->0, 1->1, 2->2\n{circuit}");
    // one SWAP of qubits 1 and 2 beside the X, then the CNOT: qubit 0 waits 204 ns for it
    // and spends 68 ns in it, qubit 2 the 68 ns
    let p = |src: &str, args: &[&str]| chance(&dir, src, args, "101").0;
    near(&[p(&chip, &[])], &[(-0.340f64).exp()]);
    let noisy = p(&format!("NOISE SWAP = 1e-7\n{chip}"), &[]);
    assert!((noisy - p(&chip, &[])).abs() < 1e-6, "{noisy}");
    // the chip and the mapping from the command line
    let args = ["--chip", "line 3", "--map", "0->0, 1->1, 2->2"];
    near(&[p(circuit, &args)], &[(-0.340f64).exp()]);
    // a SWAP is three CNOTs, at the time the lines give one
    for line in ["NOISE TIME 2Q = 100ns\n", "NOISE TIME CNOT = 100ns\n"] {
        near(&[p(&format!("{line}{chip}"), &[])], &[(-0.5f64).exp()]);
    }
    // sampled, the same
    let file = dir.write("s.cliq", &chip);
    let (ok, out, err) = cliq(&file, &["--json", "--seed", "3", "--shots", "40000"], "");
    assert!(ok, "{err}");
    let at = out.find("\"101\": ").unwrap() + 7;
    let n: f64 = out[at..at + out[at..].find([',', '}']).unwrap()]
        .parse()
        .unwrap();
    assert!((n / 40_000.0 - (-0.340f64).exp()).abs() < 0.012, "{n}");
}

#[test]
fn a_time_for_qubits_no_gate_is_on_warns() {
    let dir = Dir::new("unused-time");
    let warned = |src: &str| chance(&dir, src, &[], "000").1.contains("changes nothing");
    let t1 = "NOISE T1 = 10us\n";
    let gates = "CNOT [0,1]\nX [2]\n";
    assert!(warned(&format!("{t1}NOISE TIME CNOT [0,2] = 1us\n{gates}")));
    assert!(!warned(&format!(
        "{t1}NOISE TIME CNOT [1,0] = 1us\n{gates}"
    )));
    assert!(warned(&format!(
        "{t1}NOISE TIME MEAS [1] = 1us\nMEASURE [0]\n{gates}"
    )));
    // on a chip a routing SWAP is three CNOTs, which may be on any pair
    let chip = "CHIP line 3\n";
    assert!(!warned(&format!(
        "{chip}{t1}NOISE TIME CNOT = 1us\nH [0]\nH [2]\n"
    )));
    // a list of readout qubits is each of them
    let src = format!("{t1}NOISE TIME MEAS [0,1] = 1us\nX [2]\nMEASURE [0]\n");
    near(&[chance(&dir, &src, &[], "001").0], &[(-0.1f64).exp()]);
}

#[test]
fn a_line_cut_by_a_swap_has_the_control_noise_once() {
    let dir = Dir::new("split");
    let src =
        "CHIP line 3\nMAP 0->0, 1->1, 2->2\nNOISE DEP = 0.3\nNOISE SWAP = 1e-7\nX [0] [1,2]\n";
    let file = dir.write("c.cliq", src);
    let (ok, out, err) = cliq(&file, &["--json", "--density"], "");
    assert!(ok, "{err}");
    let p = list(&out, "probabilities");
    // the control stays |0> but for one error
    let want = 2.0 * f64::from(0.3f32) / 3.0;
    assert!((p[4..].iter().sum::<f64>() - want).abs() < 1e-6, "{p:?}");
}
