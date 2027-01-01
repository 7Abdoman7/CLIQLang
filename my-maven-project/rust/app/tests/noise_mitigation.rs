//! Noise on the stabilizer and MPS backends, noisy VQE and error mitigation (ADR-077), each
//! against the density matrix or a formula worked out here.

use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use cliq::api::{self, Backend, JsonRequest, Placement, VqeNoise};

fn request(backend: Backend, seed: u64, shots: Option<usize>) -> JsonRequest {
    JsonRequest {
        backend,
        seed,
        shots,
        expect: Vec::new(),
        qubits: None,
        memory: false,
        state: false,
        q0_right: false,
        bond_dim: None,
        cutoff: None,
        on: Placement::default(),
        mitigate: None,
        approximate: false,
    }
}

/// The text after `"key": ` up to the matching bracket (or the next comma).
fn value<'a>(json: &'a str, key: &str) -> &'a str {
    let start = format!("\"{key}\":");
    let at = json.find(&start).unwrap_or_else(|| panic!("{key}: {json}")) + start.len();
    let rest = json[at..].trim_start();
    let mut depth = 0;
    for (i, c) in rest.char_indices() {
        match c {
            '[' | '{' => depth += 1,
            ']' | '}' if depth > 1 => depth -= 1,
            ']' | '}' if depth == 1 => return &rest[..=i],
            ',' | '\n' | '}' if depth == 0 => return &rest[..i],
            _ => {}
        }
    }
    rest
}

fn numbers(text: &str) -> Vec<f64> {
    text.split(|c: char| "[]{}, \n".contains(c))
        .filter_map(|t| t.parse().ok())
        .collect()
}

/// The chance of each basis state as `--density` computes it, readout errors included.
fn exact(src: &str) -> Vec<f64> {
    let mut r = request(Backend::Density, 1, None);
    r.state = true;
    let json = api::run_json(src, &r).unwrap().0;
    let key = if json.contains("\"readout_probabilities\"") {
        "readout_probabilities"
    } else {
        "probabilities"
    };
    numbers(value(&json, key))
}

/// The shots of a noisy backend run follow the density matrix, within five standard errors.
fn follows_density(src: &str, backend: Backend, approximate: bool) {
    const SHOTS: usize = 60_000;
    let want = exact(src);
    let n = want.len().trailing_zeros() as usize;
    let mut r = request(backend, 7, Some(SHOTS));
    r.approximate = approximate;
    let json = api::run_json(src, &r).unwrap().0;
    let counts = value(&json, "counts");
    for (i, &p) in want.iter().enumerate() {
        let key = format!("\"{i:0n$b}\": ");
        let seen = counts.find(&key).map_or(0.0, |at| {
            let rest = &counts[at + key.len()..];
            rest.split([',', '}'])
                .next()
                .unwrap()
                .trim()
                .parse()
                .unwrap()
        }) / SHOTS as f64;
        let tolerance = 5.0 * (p * (1.0 - p) / SHOTS as f64).sqrt() + 1e-4;
        assert!(
            (seen - p).abs() <= tolerance,
            "{i:0n$b}: {seen} against {p} on {backend:?}\n{src}"
        );
    }
}

const CLIFFORD: &str = "H [0]\nX [0] [1,2]\nS [1]\nH [1]\nSWAP [0,2]\nZ [0] [2]\nH [0]\nH [2]\n";

#[test]
fn pauli_noise_on_both_backends_follows_the_density_matrix() {
    let src = format!(
        "NOISE DEP = 0.03\nNOISE FID CZ = 0.98\nNOISE PHASEFLIP [0] = 0.05\nNOISE BITFLIP SWAP [2] = 0.1\nNOISE DEP2 CNOT = 0.08\nNOISE IDLE = 0.02\nNOISE MEAS_ERROR [1] = 0.05 0.12\n{CLIFFORD}"
    );
    follows_density(&src, Backend::Mps, false);
    follows_density(&src, Backend::Stabilizer, false);
}

#[test]
fn relaxation_that_is_a_mixture_of_resets_is_exact_on_the_stabilizer_backend() {
    // T2 <= T1: resets and Z errors, with long idle waits
    let src = format!("NOISE T1 = 600ns\nNOISE T2 = 400ns\nNOISE MEAS_ERROR = 0.02\n{CLIFFORD}");
    follows_density(&src, Backend::Stabilizer, false);
    follows_density(&src, Backend::Mps, false);
    // dephasing alone (no T1) is a Pauli channel too
    follows_density(
        &format!("NOISE T2 = 500ns\n{CLIFFORD}"),
        Backend::Stabilizer,
        false,
    );
    let mut r = request(Backend::Stabilizer, 1, None);
    r.approximate = true;
    let json = api::run_json(src.as_str(), &r).unwrap().0;
    assert!(
        !json.contains("approximate"),
        "nothing was approximated: {json}"
    );
}

#[test]
fn damping_and_channels_on_mps_follow_the_density_matrix() {
    // a decay of one qubit, and a channel that flips two far-apart qubits' excitation
    let src = "KRAUS: DECAY = [1 0 0 0.9] [0 0.4358898943540674 0 0]\nKRAUS: PAIR = [1 0 0 0 0 0.8 0 0 0 0 0.8 0 0 0 0 1] [0 0.6 0 0 0 0 0 0 0 0 0 0 0 0 0 0] [0 0 0.6 0 0 0 0 0 0 0 0 0 0 0 0 0]\nNOISE CHANNEL DECAY H = 0.5\nNOISE CHANNEL PAIR CZ = 1\nNOISE DAMP CNOT = 0.15\nNOISE T1 = 900ns\nH [0]\nRy(1.1) [1]\nX [1] [2]\nZ [0] [2]\nRy(0.4) [0]\nX [0] [1]\nH [2]\n";
    follows_density(src, Backend::Mps, false);
}

#[test]
fn chip_noise_on_mps_follows_the_density_matrix() {
    follows_density(
        "NOISE FROM ibm_fez\nH [0]\nCNOT [0,1]\nCNOT [0,2]\nRy(0.6) [2]\n",
        Backend::Mps,
        false,
    );
}

#[test]
fn a_measurement_and_a_block_are_noisy_on_both_backends() {
    // X with bit flip 0.2, measured through a 0.1 readout error; the block flips qubit 1
    let src = "NOISE BITFLIP [0] = 0.2\nNOISE MEAS_ERROR [0] = 0.1\nX [0]\nMEASURE [0]\nif [0] == 1:\nX [1]\nend\n";
    // qubit 0 stays |1> with 0.8; read as 1 with 0.8*0.9 + 0.2*0.1
    let read_one = 0.8 * 0.9 + 0.2 * 0.1;
    for backend in [Backend::Stabilizer, Backend::Mps] {
        let json = api::run_json(src, &request(backend, 3, Some(40_000)))
            .unwrap()
            .0;
        let per = numbers(value(&json, "marginal_counts"));
        let one = per[3] / 40_000.0;
        assert!((one - read_one).abs() < 0.012, "{one} against {read_one}");
    }
}

#[test]
fn the_stabilizer_backend_refuses_what_a_tableau_cannot_hold() {
    let refused =
        |src: &str| api::run_json(src, &request(Backend::Stabilizer, 1, None)).unwrap_err();
    let e = refused("NOISE DAMP = 0.1\nX [0]\n");
    assert!(
        e.contains("NOISE DAMP") && e.contains("--backend mps"),
        "{e}"
    );
    let e = refused("KRAUS: K = [1 0 0 1]\nNOISE CHANNEL K = 1\nX [0]\n");
    assert!(e.contains("NOISE CHANNEL K"), "{e}");
    let e = refused("NOISE T1 = 1us\nX [0]\n");
    assert!(
        e.contains("qubit [0]") && e.contains("--approximate"),
        "{e}"
    );
    let mut r = request(Backend::Stabilizer, 1, None);
    r.approximate = true;
    let json = api::run_json("NOISE T1 = 1us\nX [0]\n", &r).unwrap().0;
    assert!(json.contains("\"approximate\": true"), "{json}");
    r.backend = Backend::Mps;
    assert!(api::run_json("X [0]\n", &r).is_err());
}

#[test]
fn a_noisy_seed_repeats_and_small_seeds_differ() {
    for backend in [Backend::Stabilizer, Backend::Mps] {
        let flips: Vec<String> = (1..=10)
            .map(|seed| {
                let json = api::run_json(
                    "NOISE BITFLIP = 0.3\nX [0]\n",
                    &request(backend, seed, None),
                )
                .unwrap()
                .0;
                value(&json, "marginals").to_string()
            })
            .collect();
        assert!(flips.iter().any(|f| f != &flips[0]), "{flips:?}");
        let again = api::run_json("NOISE BITFLIP = 0.3\nX [0]\n", &request(backend, 1, None))
            .unwrap()
            .0;
        assert_eq!(value(&again, "marginals"), flips[0]);
    }
}

#[test]
fn a_wide_noisy_circuit_runs_on_both_backends() {
    let mut src = String::from("NOISE DEP = 0.01\nH [0]\n");
    for q in 0..59 {
        src += &format!("CNOT [{q},{}]\n", q + 1);
    }
    for backend in [Backend::Stabilizer, Backend::Mps] {
        let json = api::run_json(src.as_str(), &request(backend, 1, Some(20)))
            .unwrap()
            .0;
        assert!(json.contains("\"qubits\": 60") && json.contains("\"shots\": 20"));
    }
}

// ---- mitigation ---------------------------------------------------------------------------------

/// `ideal, raw, raw_error, mitigated, mitigated_error` of one observable.
fn mitigated(src: &str, obs: &str, how: &str, shots: usize) -> [f64; 5] {
    let (json, _) = api::mitigate(
        src,
        &[obs.to_string()],
        how,
        Some(shots),
        1,
        false,
        &Placement::default(),
    )
    .unwrap();
    let get = |key: &str| numbers(value(&json, key))[0];
    [
        get("ideal"),
        get("raw"),
        get("raw_error"),
        get("mitigated"),
        get("mitigated_error"),
    ]
}

#[test]
fn readout_inversion_recovers_the_value_behind_asymmetric_errors() {
    // |1> read as 0 with 0.2: raw <Z> = -(1 - 0.4) = -0.6, corrected -1
    let [ideal, raw, _, fixed, error] = mitigated(
        "NOISE MEAS_ERROR = 0.05 0.2\nX [0]\n",
        "Z0",
        "readout",
        1_000_000,
    );
    assert!((ideal + 1.0).abs() < 1e-12);
    assert!((raw + 0.6).abs() < 0.005, "{raw}");
    assert!(
        (fixed + 1.0).abs() < 0.006 && error > 0.0,
        "{fixed} +- {error}"
    );
    // two qubits in a Bell pair: <ZZ> = 1 is read lower and comes back
    let [_, raw, _, fixed, error] = mitigated(
        "NOISE MEAS_ERROR = 0.04 0.1\nH [0]\nCNOT [0,1]\n",
        "Z0 Z1",
        "readout",
        1_000_000,
    );
    assert!(
        raw < 0.8 && (fixed - 1.0).abs() < 5.0 * error,
        "{raw} {fixed}"
    );
}

#[test]
fn zero_noise_extrapolation_is_richardson_of_the_folded_runs() {
    // X then depolarizing p: <Z> = -(1 - 4p/3), and k gates give -(1 - 4p/3)^k
    let p = f64::from(0.03f32);
    let keep = 1.0 - 4.0 * p / 3.0;
    let [_, raw, _, fixed, error] = mitigated("NOISE DEP = 0.03\nX [0]\n", "Z0", "zne", 4_000_000);
    assert!((raw + keep).abs() < 0.002, "{raw}");
    let want = -(15.0 * keep - 10.0 * keep.powi(3) + 3.0 * keep.powi(5)) / 8.0;
    assert!((fixed - want).abs() < 5.0 * error, "{fixed} against {want}");
    assert!((fixed + 1.0).abs() < (raw + 1.0).abs() / 4.0);
}

#[test]
fn folding_keeps_the_state_for_every_kind_of_gate() {
    // noise too weak to see: folded runs must still give the ideal value
    let src = "MATRIX: G = [0.6 -0.8 0.8 0.6]\nNOISE DEP = 0.000000001\nH [0]\nRy(0.7) [1]\nT [0]\nCNOT [0,1]\nSWAP [1,2]\nG [2]\nRx(1.3) [0] [2]\nCCX [0,1,2]\nS [2]\n";
    for obs in ["Z0", "X1", "Y2", "X0 Y1 Z2"] {
        let (json, _) = api::mitigate(
            src,
            &[obs.to_string()],
            "zne",
            Some(2_000_000),
            1,
            false,
            &Placement::default(),
        )
        .unwrap();
        let ideal = numbers(value(&json, "ideal"))[0];
        // the value of each folded run
        let scales = &json[json.find("\"scales\"").unwrap()..json.find("\"clipped\"").unwrap()];
        let n = numbers(
            &scales
                .replace("\"scale\":", " ")
                .replace("\"value\":", " ")
                .replace("\"error\":", " ")
                .replace("\"scales\":", " "),
        );
        for run in n.chunks(3) {
            assert!(
                (run[1] - ideal).abs() < 0.005,
                "{obs}: {run:?} against {ideal}"
            );
        }
    }
}

#[test]
fn mitigation_says_what_it_cannot_do() {
    let err = |src: &str, how: &str| {
        api::mitigate(
            src,
            &["Z0".into()],
            how,
            None,
            1,
            false,
            &Placement::default(),
        )
        .unwrap_err()
    };
    assert!(err("X [0]\n", "zne").contains("has none"));
    assert!(err("NOISE DEP = 0.1\nX [0]\n", "pec").contains("readout, zne"));
    assert!(err("NOISE DEP = 0.1\nX [13]\n", "zne").contains("13 qubits"));
    assert!(
        err(
            "NOISE DEP = 0.1\nX [0]\nMEASURE [0]\nif [0] == 1:\nX [0]\nend\n",
            "zne"
        )
        .contains("'if'")
    );
    assert!(err("NOISE MEAS_ERROR = 0.5\nX [0]\n", "readout").contains("cannot be inverted"));
}

// ---- VQE ----------------------------------------------------------------------------------------

fn vqe(src: &str, noise: &VqeNoise) -> api::VqeResult {
    api::vqe_with(src, "Z0", 100, "bfgs", false, None, noise).unwrap()
}

#[test]
fn noisy_vqe_reports_the_noisy_and_the_ideal_energy() {
    // Ry(t) with depolarizing p: <Z> = (1 - 4p/3) cos t, lowest at t = pi
    let p = f64::from(0.1f32);
    let r = vqe("NOISE DEP = 0.1\nRy(@) [0]\n", &VqeNoise::default());
    assert!(
        (r.energy + (1.0 - 4.0 * p / 3.0)).abs() < 1e-9,
        "{}",
        r.energy
    );
    assert!((r.ideal_energy.unwrap() + 1.0).abs() < 1e-6);
    assert!(r.mitigated.is_none());
    // without noise nothing changes
    let clean = api::vqe("Ry(@) [0]\n", "Z0", 100, "bfgs", false, None).unwrap();
    assert!(clean.ideal_energy.is_none() && (clean.energy + 1.0).abs() < 1e-9);
    let mitigated = vqe(
        "NOISE DEP = 0.1\nRy(@) [0]\n",
        &VqeNoise {
            mitigate: Some("zne".into()),
            shots: Some(400_000),
            ..VqeNoise::default()
        },
    );
    let (value, error) = mitigated.mitigated.unwrap();
    assert!(
        (value + 1.0).abs() < 0.03 && error > 0.0,
        "{value} +- {error}"
    );
}

#[test]
fn noise_moves_the_angle_when_it_should() {
    // damping pulls towards |0>: Ry(t) then gamma gives <Z> = gamma + (1 - gamma) cos t,
    // and <X> = sqrt(1 - gamma) sin t; for H = Z + X the best t is not the ideal one
    let g = f64::from(0.4f32);
    let src = "NOISE DAMP = 0.4\nRy(@) [0]\n";
    let r = api::vqe_with(
        src,
        "Z0 + X0",
        200,
        "bfgs",
        false,
        None,
        &VqeNoise::default(),
    )
    .unwrap();
    let want = g - (1.0 - g).hypot((1.0 - g).sqrt());
    assert!(
        (r.energy - want).abs() < 1e-8,
        "{} against {want}",
        r.energy
    );
    let t = r.theta[0];
    assert!((r.ideal_energy.unwrap() - (t.cos() + t.sin())).abs() < 1e-9);
}

#[test]
fn noisy_vqe_runs_on_a_chip_and_with_every_optimizer() {
    let src = "NOISE FROM ibm_fez\nRy(@) [0]\nCNOT [0,1]\nRy(@) [1]\n";
    for optimizer in ["bfgs", "lbfgs", "cobyla", "spsa"] {
        let r = api::vqe(src, "Z0 Z1 + 0.5*X0 X1", 60, optimizer, false, None).unwrap();
        let ideal = r.ideal_energy.unwrap();
        assert!(
            r.energy > ideal && r.energy < -0.9,
            "{optimizer}: {} {ideal}",
            r.energy
        );
    }
}

// ---- the command --------------------------------------------------------------------------------

struct Dir(PathBuf);

impl Dir {
    fn new(name: &str) -> Dir {
        let d = std::env::temp_dir().join(format!("cliq-mitigate-{}-{name}", std::process::id()));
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

fn cliq(file: &Path, args: &[&str], input: &str) -> (bool, String) {
    let mut child = Command::new(env!("CARGO_BIN_EXE_cliq"))
        .arg(file)
        .args(args)
        .env("CLIQ_SEED", "1")
        .env("CLIQ_COLOR", "never")
        .current_dir(file.parent().unwrap())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let _ = child.stdin.take().unwrap().write_all(input.as_bytes());
    let out = child.wait_with_output().unwrap();
    let mut text = String::new();
    let mut chars =
        String::from_utf8_lossy(&out.stdout).into_owned() + &String::from_utf8_lossy(&out.stderr);
    let mut it = std::mem::take(&mut chars)
        .chars()
        .collect::<Vec<_>>()
        .into_iter();
    while let Some(c) = it.next() {
        if c == '\u{1b}' {
            it.by_ref().find(char::is_ascii_alphabetic);
        } else {
            text.push(c);
        }
    }
    (out.status.success(), text)
}

#[test]
fn the_command_and_the_prompt_mitigate() {
    let dir = Dir::new("command");
    let bell = dir.write("bell.cliq", "NOISE DEP = 0.05\nH [0]\nCNOT [0,1]\n");
    let (ok, out) = cliq(&bell, &["--expect", "ZZ", "--mitigate", "readout,zne"], "");
    assert!(ok && out.contains("4096 shots per term (seed 1)"), "{out}");
    assert!(out.contains("mitigated") && out.contains("raw"), "{out}");
    let (ok, out) = cliq(
        &bell,
        &[
            "--json",
            "--expect",
            "ZZ",
            "--mitigate",
            "zne",
            "--shots",
            "100",
        ],
        "",
    );
    assert!(
        ok && out.contains("\"mitigation\": {\"method\":[\"zne\"],\"shots\":100"),
        "{out}"
    );
    let (ok, out) = cliq(
        &bell,
        &[],
        "mitigate zne Z0 Z1\nmitigate nope Z0\nmitigate\nexit\n",
    );
    assert!(ok && out.contains("<Z0 Z1> with noise"), "{out}");
    assert!(out.contains("'nope' is not a way to mitigate"), "{out}");
    assert!(out.contains("Usage: mitigate"), "{out}");
    for (args, said) in [
        (&["--mitigate", "zne"][..], "--expect"),
        (
            &["--expect", "ZZ", "--mitigate", "zne", "--backend", "mps"],
            "density matrix",
        ),
        (&["--json", "--approximate"], "--backend stabilizer"),
        (&["--vqe", "--json"], "--vqe runs"),
        (
            &["--expect", "ZZ", "--shots", "5"],
            "--shots only goes with --json",
        ),
    ] {
        let (ok, out) = cliq(&bell, args, "");
        assert!(!ok && out.contains(said), "{args:?}: {out}");
    }
}

#[test]
fn the_vqe_command_takes_a_noise_file_and_mitigation() {
    let dir = Dir::new("vqe");
    let c = dir.write("v.cliq", "Ry(@) [0]\n");
    dir.write("n.noise", "DEP = 0.1\n");
    let (ok, out) = cliq(
        &c,
        &["--vqe", "--noise", "n.noise", "--mitigate", "zne"],
        "Z0\n50\n1000\nout.json\n",
    );
    assert!(ok, "{out}");
    for line in [
        "Noisy Energy: -0.86666",
        "Ideal Energy (same angles): -1.0",
        "Noise Gap:",
        "Mitigated Energy:",
    ] {
        assert!(out.contains(line), "{line}: {out}");
    }
    let json = std::fs::read_to_string(dir.0.join("out.json")).unwrap();
    assert!(json.contains("\"ideal_energy\"") && json.contains("\"mitigated_energy\""));
    let (ok, out) = cliq(
        &c,
        &["--vqe", "--mitigate", "zne"],
        "Z0\n50\n1000\nout.json\n",
    );
    assert!(!ok && out.contains("has none"), "{out}");
    let wide = dir.write("w.cliq", "NOISE DEP = 0.1\nRy(@) [13]\n");
    let (ok, out) = cliq(&wide, &["--vqe"], "Z0\n50\n1000\nout.json\n");
    assert!(!ok && out.contains("at most 13 qubits"), "{out}");
}

#[test]
fn mps_shots_report_the_worst_truncation_of_every_history() {
    // X [0] happens in half of the histories; only those entangle qubits 1 and 2, which bond
    // dimension 1 cuts. With seed 2 the first history is not one of them.
    let src = "NOISE BITFLIP I = 0.5\nI [0]\nCH [0,1]\nCNOT [1,2]\n";
    let mut r = request(Backend::Mps, 2, None);
    r.bond_dim = Some(1);
    let one = api::run_json(src, &r).unwrap().0;
    assert_eq!(numbers(value(&one, "truncation_error")), [0.0], "{one}");
    r.shots = Some(2000);
    let json = api::run_json(src, &r).unwrap().0;
    let lost = numbers(value(&json, "truncation_error"))[0];
    let fidelity = numbers(value(&json, "fidelity_estimate"))[0];
    assert!((lost - 0.5).abs() < 1e-9, "{json}");
    assert!((fidelity - 0.5).abs() < 1e-9, "{json}");
    // measurements without noise make every shot its own run too
    let src = "H [0]\nMEASURE [0]\nCH [0,1]\nCNOT [1,2]\n";
    let mut r = request(Backend::Mps, 1, Some(200));
    r.bond_dim = Some(1);
    for seed in 0..4 {
        r.seed = seed;
        let json = api::run_json(src, &r).unwrap().0;
        let lost = numbers(value(&json, "truncation_error"))[0];
        assert!((lost - 0.5).abs() < 1e-9, "seed {seed}: {json}");
    }
}

#[test]
fn shots_that_all_agree_still_have_an_error_bar() {
    // qubit 0 is surely 1: the noise is on qubit 1, so all 1000 shots read -1. One shot in
    // 1002 reading +1 is the most that is still unremarkable: 2 sqrt(p (1-p) / 1000)
    let [_, raw, raw_error, fixed, error] =
        mitigated("NOISE BITFLIP [1] = 0.1\nX [0]\nI [1]\n", "Z0", "zne", 1000);
    let p: f64 = 1.0 / 1002.0;
    let floor = 2.0 * (p * (1.0 - p) / 1000.0).sqrt();
    assert_eq!((raw, fixed), (-1.0, -1.0));
    assert!((raw_error - floor).abs() < 1e-12, "{raw_error}");
    // Richardson's weights 15, -10, 3 over 8 of three such errors
    let want = floor * (15f64 * 15.0 + 100.0 + 9.0).sqrt() / 8.0;
    assert!((error - want).abs() < 1e-12, "{error}");
}

#[test]
fn a_readout_near_half_is_called_meaningless() {
    let how = |src: &str| {
        api::mitigate(
            src,
            &["Z0".into()],
            "readout",
            Some(1000),
            1,
            false,
            &Placement::default(),
        )
        .unwrap()
        .0
    };
    let bad = how("NOISE MEAS_ERROR = 0.48\nX [0]\n");
    assert!(
        bad.contains("\"warnings\"") && bad.contains("close to 50/50"),
        "{bad}"
    );
    assert!(!how("NOISE MEAS_ERROR = 0.1\nX [0]\n").contains("warnings"));
    let r = vqe(
        "NOISE MEAS_ERROR = 0.48\nRy(@) [0]\n",
        &VqeNoise {
            mitigate: Some("readout".into()),
            shots: Some(1000),
            ..VqeNoise::default()
        },
    );
    assert!(
        r.warnings.iter().any(|w| w.contains("close to 50/50")),
        "{:?}",
        r.warnings
    );
}

#[test]
fn vqe_shots_alone_give_the_measured_energy() {
    // <Z> = -1 read with 0.1 of errors each way: -0.8
    let r = vqe(
        "NOISE MEAS_ERROR = 0.1\nRy(@) [0]\n",
        &VqeNoise {
            shots: Some(100_000),
            ..VqeNoise::default()
        },
    );
    let (value, error) = r.measured.unwrap();
    assert!((value + 0.8).abs() < 5.0 * error, "{value} +- {error}");
    // the noisy energy is the state's, without the readout errors
    assert!((r.energy + 1.0).abs() < 1e-9, "{}", r.energy);
    assert!(r.mitigated.is_none());
    assert!(
        vqe("NOISE DEP = 0.1\nRy(@) [0]\n", &VqeNoise::default())
            .measured
            .is_none()
    );
}

#[test]
fn vqe_refuses_shots_on_the_command_line() {
    let dir = Dir::new("vqe-shots");
    let f = dir.write("v.cliq", "NOISE DEP = 0.1\nRy(@) [0]\n");
    for args in [
        &["--vqe", "--shots", "10"][..],
        &["--vqe", "--mitigate", "zne", "--shots", "10"],
    ] {
        let (ok, text) = cliq(&f, args, "Z0\n10\n100\nout.json\n");
        assert!(
            !ok && text.contains("leave --shots out"),
            "{args:?}: {text}"
        );
    }
}
