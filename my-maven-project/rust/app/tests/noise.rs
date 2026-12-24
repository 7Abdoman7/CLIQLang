//! Sampled noise against the exact density matrix (ADR-067): a gate's noise reaches its targets
//! and its controls, each once and in one order, and the shots of any noisy circuit, amplitude
//! damping included, average to what `--density` computes.

use std::io::Write;
use std::process::{Command, Stdio};

const SHOTS: usize = 100_000;

/// Runs `cliq FILE args` with `stdin`; the output (and what it says when it fails) without its
/// colours.
fn cliq(src: &str, args: &[&str], stdin: &str) -> String {
    static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let id = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let file = std::env::temp_dir().join(format!("cliq-noise-{}-{id}.cliq", std::process::id()));
    std::fs::write(&file, src).unwrap();
    let mut child = Command::new(env!("CARGO_BIN_EXE_cliq"))
        .arg(&file)
        .args(args)
        .env("CLIQ_SEED", "1")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    // a file with an error ends the program before it reads anything
    let _ = child.stdin.take().unwrap().write_all(stdin.as_bytes());
    let out = child.wait_with_output().unwrap();
    std::fs::remove_file(&file).unwrap();
    let mut text = String::from_utf8_lossy(&out.stdout).into_owned();
    if !out.status.success() {
        text += &String::from_utf8_lossy(&out.stderr);
    }
    let mut plain = String::new();
    let mut chars = text.chars();
    while let Some(c) = chars.next() {
        if c == '\u{1b}' {
            chars.by_ref().find(char::is_ascii_alphabetic);
        } else {
            plain.push(c);
        }
    }
    plain
}

/// The text between `"key": ` + `open` and `close` in a JSON document.
fn field<'a>(json: &'a str, key: &str, open: char, close: char) -> &'a str {
    let start = format!("\"{key}\": {open}");
    let at = json
        .find(&start)
        .unwrap_or_else(|| panic!("no {key} in {json}"))
        + start.len();
    let end = json[at..].find(close).unwrap();
    &json[at..at + end]
}

/// The probability of reading each basis state, from the density matrix.
fn exact(src: &str) -> Vec<f64> {
    let json = cliq(src, &["--json", "--density"], "");
    assert!(json.contains("probabilities"), "{json}\n{src}");
    let read = if json.contains("readout_probabilities") {
        "readout_probabilities"
    } else {
        "probabilities"
    };
    field(&json, read, '[', ']')
        .split(", ")
        .map(|p| p.parse().unwrap())
        .collect()
}

/// How often each basis state came out of `SHOTS` sampled runs.
fn sampled(src: &str, seed: &str) -> Vec<usize> {
    let shots = SHOTS.to_string();
    let args = ["--json", "--no-state", "--shots", &shots, "--seed", seed];
    let json = cliq(src, &args, "");
    let qubits: u32 = json.split("\"qubits\": ").nth(1).unwrap()[..1]
        .parse()
        .unwrap();
    let mut counts = vec![0; 1 << qubits];
    for entry in field(&json, "counts", '{', '}').split(", ") {
        let (bits, k) = entry.split_once(": ").unwrap();
        counts[usize::from_str_radix(bits.trim_matches('"'), 2).unwrap()] = k.parse().unwrap();
    }
    counts
}

/// Every outcome within five standard deviations of its probability (and never, where that
/// is 0).
fn agrees(src: &str, counts: &[usize], exact: &[f64]) {
    assert_eq!(counts.iter().sum::<usize>(), SHOTS);
    for (k, (&got, &p)) in counts.iter().zip(exact).enumerate() {
        let n = SHOTS as f64;
        let sigma = (n * p * (1.0 - p)).max(0.0).sqrt();
        assert!(
            (got as f64 - n * p).abs() <= 5.0 * sigma + 1e-6,
            "outcome {k:b}: {got} of {SHOTS}, expected {:.1} +- {sigma:.1}\n{src}\n{counts:?}\n{exact:?}",
            n * p,
        );
    }
}

/// Small deterministic generator for the circuits.
struct Dice(u64);

impl Dice {
    fn below(&mut self, n: usize) -> usize {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 33) as usize % n
    }

    fn angle(&mut self) -> f64 {
        self.below(6000) as f64 / 1000.0 - 3.0
    }

    /// The qubits in a random order.
    fn qubits(&mut self, n: usize) -> Vec<usize> {
        let mut q: Vec<usize> = (0..n).collect();
        for i in (1..n).rev() {
            q.swap(i, self.below(i + 1));
        }
        q
    }
}

/// `[a,b]`
fn list(q: &[usize]) -> String {
    let q: Vec<String> = q.iter().map(usize::to_string).collect();
    format!("[{}]", q.join(","))
}

/// Eight gates on `n` qubits: every other one controlled, some on two targets, SWAPs and
/// two-qubit matrices among them.
fn circuit(dice: &mut Dice, n: usize, noise: &str) -> String {
    let mut src = format!("MATRIX: MIX = [0.6 0 0 0.8i 0 1 0 0 0 0 1 0 0.8i 0 0 0.6]\n{noise}\n");
    for q in 0..n {
        src.push_str(&format!("Ry({}) [] [{q}]\n", dice.angle()));
    }
    for k in 0..8 {
        let q = dice.qubits(n);
        let controls = if k % 2 == 0 { 1 + dice.below(n - 1) } else { 0 };
        let (c, rest) = q.split_at(controls);
        let gate = match dice.below(6) {
            0 if rest.len() > 1 => "SWAP".to_string(),
            1 if rest.len() > 1 => "MIX".to_string(),
            2 => "H".to_string(),
            3 => "X".to_string(),
            4 => format!("Rx({})", dice.angle()),
            _ => format!("Ry({})", dice.angle()),
        };
        let two = gate == "SWAP" || gate == "MIX" || (rest.len() > 1 && dice.below(2) == 0);
        let t = &rest[..if two { 2 } else { 1 }];
        src.push_str(&format!("{gate} {} {}\n", list(c), list(t)));
    }
    src
}

#[test]
fn shots_of_random_circuits_average_to_the_density_matrix() {
    let mut dice = Dice(67);
    let all = "NOISE DEP = 0.06\nNOISE FID = 0.97\nNOISE BITFLIP = 0.05\nNOISE PHASEFLIP = 0.08\nNOISE DAMP = 0.15\nNOISE MEAS_ERROR = 0.04";
    let kinds = [
        "NOISE DEP = 0.1",
        "NOISE FID = 0.92",
        "NOISE BITFLIP = 0.1",
        "NOISE PHASEFLIP = 0.2",
        "NOISE DAMP = 0.2",
        "NOISE DAMP = 0.7",
        all,
    ];
    for round in 0..21 {
        let src = circuit(&mut dice, 2 + round % 3, kinds[round % kinds.len()]);
        agrees(&src, &sampled(&src, "5"), &exact(&src));
    }
}

/// What `f` prints for the last gate of `src` (with certain noise), and the state after it.
fn events(src: &str) -> (Vec<String>, String) {
    let out = cliq(src, &[], "run\nstate\nexit\n");
    let events = out
        .lines()
        .filter(|l| l.contains(" on qubit ["))
        .map(|l| l.trim().to_string())
        .collect();
    let state = out
        .lines()
        .rev()
        .find_map(|l| l.trim().strip_prefix('|')?.split('\u{27e9}').next())
        .unwrap();
    (events, state.to_string())
}

#[test]
fn noise_reaches_targets_then_controls_once_each() {
    // a bit flip that always happens turns over each qubit of the gate, and no other (the
    // measurement only makes the circuit four qubits wide)
    for (gate, order, state) in [
        ("I [] [2]", &[2][..], "0010"),
        ("I [] [2,0]", &[2, 0], "1010"),
        ("I [3] [1]", &[1, 3], "0101"),
        ("I [3,0] [2,1]", &[2, 1, 3, 0], "1111"),
        ("SWAP [] [3,1]", &[3, 1], "0101"),
        ("SWAP [2] [3,1]", &[3, 1, 2], "0111"),
        ("ONE [] [3,1]", &[3, 1], "0101"),
        ("ONE [0,2] [3,1]", &[3, 1, 0, 2], "1111"),
        ("CNOT [0,2]", &[2, 0], "1010"),
    ] {
        let src = format!(
            "MATRIX: ONE = [1 0 0 0 0 1 0 0 0 0 1 0 0 0 0 1]\nNOISE BITFLIP = 1\nMEASURE [3]\n{gate}\n"
        );
        let (events, after) = events(&src);
        let want: Vec<String> = order
            .iter()
            .map(|q| format!("[bit-flip] Applied X on qubit [{q}] (p=1.0)"))
            .collect();
        assert_eq!(events, want, "{gate}");
        assert_eq!(after, state, "{gate}");
        let p = exact(&src);
        assert!(
            (p[usize::from_str_radix(state, 2).unwrap()] - 1.0).abs() < 1e-12,
            "{gate}: {p:?}"
        );
    }
}

#[test]
fn damping_decays_by_the_chance_of_a_one_and_otherwise_leans_to_zero() {
    // after H: a jump with chance gamma P(1) = 0.3, or the no-jump state (1, sqrt(0.4)) / norm
    let src = "NOISE DAMP = 0.6\nH [] [0]\n";
    let mut jumps = 0;
    for seed in 1..=200 {
        let json = cliq(src, &["--json", "--seed", &(seed * 7919).to_string()], "");
        let p1: f64 = field(&json, "probabilities", '[', ']')
            .split(", ")
            .nth(1)
            .unwrap()
            .parse()
            .unwrap();
        if p1 == 0.0 {
            jumps += 1;
        } else {
            assert!((p1 - 0.4 / 1.4).abs() < 1e-7, "{json}");
        }
    }
    assert!((30..=90).contains(&jumps), "{jumps} jumps in 200 runs");
    // the coherence left is sqrt(1 - gamma), as in the standard channel
    let src = "NOISE DAMP = 0.6\nH [] [0]\nH [] [0]\n";
    agrees(src, &sampled(src, "9"), &exact(src));
    // certain damping always ends in |0>
    let src = "NOISE DAMP = 1\nH [] [0]\nX [0] [1]\nX [] [1]\n";
    assert_eq!(sampled(src, "3"), [SHOTS, 0, 0, 0]);
}

#[test]
fn a_seed_repeats_the_noise() {
    let src = "NOISE DAMP = 0.3\nNOISE DEP = 0.1\nH [] [0]\nX [0] [1]\nSWAP [0] [1,2]\n";
    assert_eq!(sampled(src, "4"), sampled(src, "4"));
    assert_ne!(sampled(src, "4"), sampled(src, "5"));
    let prompt = |keys: &str| cliq(src, &[], keys);
    assert_eq!(prompt("run 500\nexit\n"), prompt("run 500\nexit\n"));
}

#[test]
fn a_noise_rate_is_a_probability() {
    let kinds = [
        ("DEP", "Noise depolarization"),
        ("FID", "Gate fidelity"),
        ("DAMP", "Damping probability"),
        ("PHASEFLIP", "Phase flip probability"),
        ("BITFLIP", "Bit flip probability"),
        ("MEAS_ERROR", "Measurement error"),
    ];
    for (kind, label) in kinds {
        let run = |value: &str| {
            let src = format!("DEFINE P = 5e-2\nNOISE {kind} = {value}\nI [0]\n");
            cliq(&src, &[], "exit\n")
        };
        for (value, shown) in [
            ("0", "0.0"),
            ("1", "1.0"),
            ("0.25", "0.25"),
            (".5", "0.5"),
            ("1/4", "0.25"),
            ("25e-2", "0.25"),
            ("2.5E-1", "0.25"),
            ("1e-3", "0.0010000000474974513"),
            ("P", "0.05000000074505806"),
            ("e/10", "0.27182817459106445"),
        ] {
            let out = run(value);
            assert!(
                out.contains(&format!("{label} set to: {shown}\n")),
                "{kind} {value}: {out}"
            );
        }
        for value in ["2", "-0.5", "1.0001", "-1e-3", "1e3", "1e99", "0.5+0.6"] {
            let out = run(value);
            let error = format!(
                "Error: NOISE {kind} on line 2 is '{value}', but it must be a number from 0 to 1"
            );
            assert!(out.contains(&error), "{kind} {value}: {out}");
        }
        for value in [
            "50%",
            "abc",
            "nan",
            "NaN",
            "Infinity",
            "-Infinity",
            "true",
            "1e-3/2",
            "",
        ] {
            let out = run(value);
            let error = format!("Error: NOISE value '{value}' on line 2 is not a number");
            assert!(out.contains(&error), "{kind} {value}: {out}");
        }
    }
    // the rate in use: about 1 of 1,000 shots flips
    let flips = sampled("NOISE BITFLIP = 1e-3\nI [0]\n", "1")[1];
    assert!((50..150).contains(&flips), "{flips}");
}
