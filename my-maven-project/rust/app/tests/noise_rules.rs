//! Rates by gate and by qubit, noise blocks and files, and the seed of a noisy run (ADR-074).

use std::path::{Path, PathBuf};
use std::process::Command;

/// A folder of its own for one test, removed when it ends.
struct Dir(PathBuf);

impl Dir {
    fn new(name: &str) -> Dir {
        let d = std::env::temp_dir().join(format!("cliq-rules-{}-{name}", std::process::id()));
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

/// `cliq FILE args`: (success, stdout, stderr) without colours.
fn cliq(file: &Path, args: &[&str]) -> (bool, String, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_cliq"))
        .arg(file)
        .args(args)
        .env_remove("CLIQ_SEED")
        .env("CLIQ_COLOR", "never")
        .stdin(std::process::Stdio::null())
        .output()
        .unwrap();
    (
        out.status.success(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

/// The probabilities a JSON run prints under `key`.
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

/// The exact probabilities of `src` under its noise.
fn exact(dir: &Dir, src: &str, extra: &[&str]) -> Vec<f64> {
    let file = dir.write("c.cliq", src);
    let mut args = vec!["--json", "--density"];
    args.extend(extra);
    let (ok, out, err) = cliq(&file, &args);
    assert!(ok, "{err}\n{src}");
    list(&out, "probabilities")
}

/// Without its colours.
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

/// P(bits) is 1.
#[track_caller]
fn certain(p: &[f64], bits: &str) {
    let k = usize::from_str_radix(bits, 2).unwrap();
    assert!((p[k] - 1.0).abs() < 1e-9, "not |{bits}>: {p:?}");
}

#[test]
fn seeds_give_different_noise_histories() {
    let dir = Dir::new("seed");
    let file = dir.write("c.cliq", "NOISE BITFLIP = 0.3\nX [0]\n");
    let flipped = |seed: u64, legacy: bool| {
        let seed = seed.to_string();
        let mut args = vec!["--json", "--seed", &seed];
        if legacy {
            args.push("--legacy-seed");
        }
        let (ok, out, err) = cliq(&file, &args);
        assert!(ok, "{err}");
        list(&out, "probabilities")[0] > 0.5
    };
    let n = (1..=200).filter(|&s| flipped(s, false)).count();
    assert!((35..=85).contains(&n), "{n} flips in 200 seeds");
    let first: Vec<bool> = (1..=10).map(|s| flipped(s, false)).collect();
    assert!(first.contains(&true) && first.contains(&false), "{first:?}");
    // the old results: none of the small seeds ever flips
    assert!((1..=10).all(|s| !flipped(s, true)));
    // and one seed repeats
    assert_eq!(flipped(7, false), flipped(7, false));
}

#[test]
fn a_seed_without_noise_gives_what_it_always_gave() {
    let dir = Dir::new("noiseless");
    let file = dir.write("c.cliq", "H [0]\nMEASURE [0]\nH [1]\nMEASURE [1]\n");
    for seed in ["1", "2", "9"] {
        let a = cliq(&file, &["--json", "--seed", seed]);
        let b = cliq(&file, &["--json", "--seed", seed, "--legacy-seed"]);
        assert_eq!(a, b);
    }
}

#[test]
fn rates_by_gate_and_by_qubit() {
    let dir = Dir::new("rules");
    // only the gate with the name: CNOT is X with one control, however it is written
    for cnot in ["CNOT [0,1]", "CX [0,1]", "X [0] [1]"] {
        certain(
            &exact(
                &dir,
                &format!("NOISE BITFLIP CNOT = 1\nX [0]\n{cnot}\n"),
                &[],
            ),
            "00",
        );
    }
    // X is the X without controls
    certain(
        &exact(&dir, "NOISE BITFLIP X = 1\nX [0]\nCNOT [0,1]\n", &[]),
        "00",
    );
    certain(
        &exact(&dir, "NOISE BITFLIP cnot = 1\nX [0]\nCNOT [0,1]\n", &[]),
        "00",
    );
    // by qubit, as a target or a control
    certain(&exact(&dir, "NOISE BITFLIP [1] = 1\nI [0,1]\n", &[]), "01");
    certain(
        &exact(&dir, "NOISE BITFLIP [0] = 1\nCNOT [0,1]\n", &[]),
        "10",
    );
    certain(
        &exact(&dir, "NOISE BITFLIP [range(2)] = 1\nI [0,1,2]\n", &[]),
        "110",
    );
    certain(
        &exact(&dir, "DEFINE Q = 1\nNOISE BITFLIP [Q] = 1\nI [0,1]\n", &[]),
        "01",
    );
}

#[test]
fn the_most_specific_rate_wins() {
    let dir = Dir::new("precedence");
    // global 1, gate 0: the CZ is quiet, the I is not
    certain(
        &exact(
            &dir,
            "NOISE BITFLIP = 1\nNOISE BITFLIP CZ = 0\nCZ [0,1]\nI [0]\n",
            &[],
        ),
        "10",
    );
    // qubit over gate, in either order of the lines
    for lines in [
        "NOISE BITFLIP I = 1\nNOISE BITFLIP [0] = 0",
        "NOISE BITFLIP [0] = 0\nNOISE BITFLIP I = 1",
    ] {
        certain(&exact(&dir, &format!("{lines}\nI [0,1]\n"), &[]), "01");
    }
    // gate and qubit over qubit
    certain(
        &exact(
            &dir,
            "NOISE BITFLIP I [0] = 1\nNOISE BITFLIP [0] = 0\nI [0]\n",
            &[],
        ),
        "1",
    );
    // the later of two equal lines
    certain(
        &exact(
            &dir,
            "NOISE BITFLIP [0] = 1\nNOISE BITFLIP [0] = 0\nI [0]\n",
            &[],
        ),
        "0",
    );
}

#[test]
fn a_block_and_a_file() {
    let dir = Dir::new("files");
    certain(
        &exact(
            &dir,
            "NOISE {\n  BITFLIP [0] = 1   # a comment\n  DEP = 0\n}\nI [0,1]\n",
            &[],
        ),
        "10",
    );
    let noise = dir.write(
        "dev.noise",
        "# a device\nBITFLIP [1] = 1\nNOISE {\n  BITFLIP [7] = 1\n}\nNOISE BITFLIP CZ = 0\n",
    );
    // beside the circuit, whatever the working directory is
    certain(
        &exact(&dir, "NOISE FROM \"dev.noise\"\nI [0,1]\n", &[]),
        "01",
    );
    // on the command line, after the circuit's lines
    let path = noise.to_str().unwrap();
    certain(&exact(&dir, "I [0,1]\n", &["--noise", path]), "01");
    certain(
        &exact(&dir, "NOISE BITFLIP [1] = 0\nI [0,1]\n", &["--noise", path]),
        "01",
    );
    // a file's extra qubits are no complaint
    let file = dir.write("c.cliq", "NOISE FROM \"dev.noise\"\nI [0,1]\n");
    let (ok, _, err) = cliq(&file, &["--json", "--density"]);
    assert!(ok && err.is_empty(), "{err}");
}

#[test]
fn readout_error_by_qubit() {
    let dir = Dir::new("readout");
    let src = "NOISE MEAS_ERROR [1] = 1\nI [0,1]\n";
    let file = dir.write("c.cliq", src);
    let (_, out, err) = cliq(&file, &["--json", "--density"]);
    certain(&list(&out, "readout_probabilities"), "01");
    assert!(err.is_empty(), "{err}");
    let (_, out, _) = cliq(&file, &["--json", "--shots", "100", "--seed", "3"]);
    assert!(out.contains("\"counts\": {\"01\": 100}"), "{out}");
    // a measurement reports the misread value, and `if` sees it
    let file = dir.write(
        "m.cliq",
        "NOISE MEAS_ERROR [0] = 1\nMEASURE [0]\nif [0] == 1:\nX [1]\nend\n",
    );
    let (_, out, _) = cliq(&file, &["--json", "--seed", "3"]);
    assert_eq!(list(&out, "probabilities")[1], 1.0, "{out}");
}

#[test]
fn shots_agree_with_the_density_matrix() {
    let dir = Dir::new("agree");
    let src = "NOISE DEP = 0.02\nNOISE {\n DEP CNOT = 0.2\n DAMP [0] = 0.3\n BITFLIP H [1] = 0.25\n PHASEFLIP RY = 0.4\n FID CCX = 0.8\n MEAS_ERROR [2] = 0.15\n}\n\
               H [0,1]\nCNOT [0,1]\nRy(0.7) [2]\nCCX [0,1,2]\nH [1,2]\nfor [2]:\nCNOT [2,0]\nend\n";
    let file = dir.write("c.cliq", src);
    let (ok, out, err) = cliq(&file, &["--json", "--density"]);
    assert!(ok, "{err}");
    let p = list(&out, "readout_probabilities");
    let shots = 100_000;
    let (ok, out, err) = cliq(
        &file,
        &["--json", "--no-state", "--shots", "100000", "--seed", "11"],
    );
    assert!(ok, "{err}");
    for (k, &p) in p.iter().enumerate() {
        let key = format!("\"{k:03b}\": ");
        let got: f64 = out.split(&key).nth(1).map_or(0.0, |r| {
            r.split([',', '}']).next().unwrap().parse().unwrap()
        });
        let n = f64::from(shots);
        let sigma = (n * p * (1.0 - p)).sqrt();
        assert!(
            (got - n * p).abs() <= 5.0 * sigma + 1e-6,
            "{k:03b}: {got} vs {}",
            n * p
        );
    }
}

#[test]
fn the_prompt_steps_forward_and_back() {
    let dir = Dir::new("prompt");
    let file = dir.write("c.cliq", "NOISE BITFLIP CNOT = 1\nX [0]\nCNOT [0,1]\n");
    let mut child = Command::new(env!("CARGO_BIN_EXE_cliq"))
        .arg(&file)
        .env("CLIQ_COLOR", "never")
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    std::io::Write::write_all(
        &mut child.stdin.take().unwrap(),
        b"f\nf\nb\nf\nr\nfrun\nstate\nexit\n",
    )
    .unwrap();
    let out = child.wait_with_output().unwrap();
    let out = plain(&String::from_utf8_lossy(&out.stdout));
    assert!(
        out.contains("Bit flip probability for CNOT set to: 1.0"),
        "{out}"
    );
    assert!(
        out.contains("[bit-flip] Applied X on qubit [1] (p=1.0)"),
        "{out}"
    );
    assert!(
        !out.contains(
            "[bit-flip] Applied X on qubit [0] (p=1.0)\n  [bit-flip] Applied X on qubit [0]"
        ),
        "{out}"
    );
    // 10 after X, both flipped after the CNOT's 11: 00; back: 10
    let states: Vec<&str> = out.lines().filter(|l| l.contains("(P = ")).collect();
    let bits: Vec<&str> = states.iter().map(|l| &l.trim()[1..3]).collect();
    assert_eq!(bits, ["10", "00", "10", "00", "00", "00"], "{out}");
}

#[test]
fn mistakes_are_named() {
    let dir = Dir::new("mistakes");
    dir.write("empty.noise", "# nothing\n");
    dir.write("bad.noise", "DEP = 0.1\nsecret words\n");
    dir.write("nest.noise", "NOISE FROM \"empty.noise\"\n");
    dir.write("value.noise", "\nDEP [0] = 2\n");
    for (src, want) in [
        (
            "NOISE DEP CNTO = 0.1\nH [0]\n",
            "line 1 names no gate 'CNTO'",
        ),
        (
            "NOISE MEAS_ERROR CNOT = 0.1\nH [0]\n",
            "takes a qubit, not a gate",
        ),
        ("NOISE CNOT = 0.1\nH [0]\n", "write 'NOISE DEP CNOT = 0.1'"),
        ("NOISE DEP [a] = 0.1\nH [0]\n", "qubit numbers"),
        ("NOISE DEP CNOT [0] x = 0.1\nH [0]\n", "line 1"),
        ("NOISE DEP [0] = 2\nH [0]\n", "must be a number from 0 to 1"),
        ("NOISE {\n DEP = 0.1\nH [0]\n", "line 3"),
        ("NOISE {\n DEP = 0.1\n", "is missing its '}'"),
        ("NOISE {\n CNOT: 0.02\n}\nH [0]\n", "DEP CNOT = 0.02"),
        ("NOISE {\n FOO = 0.02\n}\nH [0]\n", "line 2"),
        ("NOISE FROM dev.noise\nH [0]\n", "NOISE FROM \"dev.noise\""),
        (
            "NOISE FROM \"none.noise\"\nH [0]\n",
            "cannot read noise file",
        ),
        ("NOISE FROM \"empty.noise\"\nH [0]\n", "has no noise lines"),
        (
            "NOISE FROM \"bad.noise\"\nH [0]\n",
            "line 2 is not a noise line",
        ),
        (
            "NOISE FROM \"nest.noise\"\nH [0]\n",
            "cannot import another",
        ),
        ("NOISE FROM \"value.noise\"\nH [0]\n", "line 2: NOISE DEP"),
    ] {
        let file = dir.write("c.cliq", src);
        let (ok, _, err) = cliq(&file, &["--json"]);
        assert!(
            !ok && err.contains(want),
            "{src}\nwanted: {want}\ngot: {err}"
        );
        assert!(!err.contains("secret"), "{err}");
    }
    // not errors, but not silent either
    for (src, want) in [
        ("NOISE DEP [5] = 0.1\nH [0]\n", "qubit 5"),
        ("NOISE DEP CZ = 0.1\nH [0]\n", "no CZ gate"),
    ] {
        let file = dir.write("c.cliq", src);
        let (ok, _, err) = cliq(&file, &["--json"]);
        assert!(
            ok && err.contains("Warning") && err.contains(want),
            "{src}\n{err}"
        );
    }
    let file = dir.write("c.cliq", "H [0]\n");
    for (args, want) in [
        (&["--noise", "nowhere.noise"][..], "cannot read noise file"),
        (&["--noise"][..], "--noise needs a file"),
        (&["--legacy-seed"][..], "only goes with --json or --expect"),
    ] {
        let (ok, _, err) = cliq(&file, args);
        assert!(!ok && err.contains(want), "{args:?}: {err}");
    }
}

/// The builder (ADR-071) runs the first steps of a circuit and edits it: a noise block stays
/// whole in both.
#[test]
fn the_diagram_keeps_a_noise_block() {
    let src = "H [0]\nNOISE {\n  DEP CZ = 0.1\n  DEP [1] = 0.2\n}\nX [1]\nCZ [0,1]\n";
    let cut = cliq::api::diagram_prefix(src, 1);
    assert!(
        cut.contains("\"ok\":true")
            && cut.contains("NOISE {\\n  DEP CZ = 0.1\\n  DEP [1] = 0.2\\n}"),
        "{cut}"
    );
    for edit in [
        r#"{"op":"insert","gate":"Z","targets":[0],"step":1}"#,
        r#"{"op":"insert","gate":"Z","targets":[0],"step":3}"#,
        r#"{"op":"delete","step":2}"#,
    ] {
        let out = cliq::api::diagram_edit(src, edit);
        assert!(out.contains("\"ok\":true"), "{edit}: {out}");
    }
}

/// What the prompt says to `keys`, without colours.
fn prompt(file: &Path, keys: &[u8]) -> String {
    let mut child = Command::new(env!("CARGO_BIN_EXE_cliq"))
        .arg(file)
        .env("CLIQ_COLOR", "never")
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    std::io::Write::write_all(&mut child.stdin.take().unwrap(), keys).unwrap();
    let out = child.wait_with_output().unwrap();
    plain(&String::from_utf8_lossy(&out.stdout))
}

/// `/proc` files say they are empty and go on for gigabytes.
#[cfg(target_os = "linux")]
#[test]
fn a_noise_file_is_read_no_further_than_its_limit() {
    let dir = Dir::new("endless");
    let file = dir.write("c.cliq", "H [0]\n");
    let (ok, _, err) = cliq(&file, &["--json", "--noise", "/proc/self/pagemap"]);
    assert!(!ok && err.contains("larger than 1 MB"), "{err}");
}

#[test]
fn draw_says_which_rates_are_narrower() {
    let dir = Dir::new("draw");
    let file = dir.write("c.cliq", "NOISE BITFLIP X = 1\nX [0]\n");
    let out = prompt(&file, b"draw\nexit\n");
    assert!(out.contains("bit flip 1 on X"), "{out}");
    assert!(!out.contains("after every gate"), "{out}");
    let file = dir.write(
        "c.cliq",
        "NOISE DEP = 0.1\nNOISE DEP X = 0\nNOISE MEAS_ERROR [0] = 0.2\nNOISE DEP CNOT [0] = 0.3\nX [0]\nCNOT [0,1]\n",
    );
    let out = prompt(&file, b"draw\nexit\n");
    for want in [
        "depolarizing 0.1",
        "depolarizing 0 on X",
        "readout error 0.2 on qubit [0]",
        "depolarizing 0.3 on CX qubit [0]",
    ] {
        assert!(out.contains(want), "{want}: {out}");
    }
    assert!(!out.contains("after every gate"), "{out}");
}

#[test]
fn a_kind_without_equals_is_an_error() {
    let dir = Dir::new("colon");
    for (line, want) in [
        ("NOISE DEP: 0.5", "write 'NOISE DEP = 0.5'"),
        ("NOISE DEP CNOT: 0.5", "write 'NOISE DEP CNOT = 0.5'"),
        ("NOISE DEP 0.5", "has no '='"),
        ("noise DEP", "has no '='"),
        ("NOISE bitflip [0] 0.5", "has no '='"),
        ("NOISE SWAP: 0.5", "write 'NOISE SWAP = 0.5'"),
        ("NOISE DEP: 0.5 = 1", "has no '='"),
    ] {
        let file = dir.write("c.cliq", &format!("{line}\nH [0]\n"));
        let (ok, _, err) = cliq(&file, &["--json"]);
        assert!(
            !ok && err.contains("line 1") && err.contains(want),
            "{line}: {err}"
        );
    }
}

#[test]
fn vqe_finds_the_noise_file() {
    let dir = Dir::new("vqe");
    dir.write("dev.noise", "DEP = 0.1\n");
    let file = dir.write("c.cliq", "NOISE FROM \"dev.noise\"\nRy(@) [0]\n");
    let mut child = Command::new(env!("CARGO_BIN_EXE_cliq"))
        .arg(&file)
        .arg("--vqe")
        .current_dir(file.parent().unwrap())
        .env("CLIQ_COLOR", "never")
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    let _ = std::io::Write::write_all(&mut child.stdin.take().unwrap(), b"Z0\n50\n10\nout.json\n");
    let out = child.wait_with_output().unwrap();
    let said = plain(&String::from_utf8_lossy(&out.stdout))
        + &plain(&String::from_utf8_lossy(&out.stderr));
    assert!(said.contains("Noisy Energy"), "{said}");
}

/// A file named by mistake, or by a stranger's circuit, is not printed back.
#[test]
fn a_noise_file_error_repeats_none_of_the_file() {
    let dir = Dir::new("echo");
    for line in [
        "dep = hunter2secret",
        "dep = 31337",
        "dep hunter2secret = 0.1",
        "dep [hunter2secret] = 0.1",
        "meas_error cz = hunter2secret",
        "meas_error cz = 0.31337",
        "dep hunter2secret extra = 0.1",
    ] {
        dir.write("s.env", line);
        let file = dir.write("c.cliq", "NOISE FROM \"s.env\"\nH [0]\n");
        let (ok, out, err) = cliq(&file, &["--json"]);
        assert!(!ok && err.contains("s.env', line 1"), "{line}: {err}");
        for secret in ["hunter2", "31337"] {
            assert!(
                !out.contains(secret) && !err.contains(secret),
                "{line}: {err}"
            );
        }
    }
}

/// A circuit may come from a stranger: its `NOISE FROM` reads only below its own folder, as a
/// `CHIP file` line does. `--noise` is the user's own. A network path is one of the absolute ones:
/// opening it would make Windows sign in to that server.
#[test]
fn a_noise_from_line_stays_in_its_folder() {
    let dir = Dir::new("confine");
    let inner = dir.0.join("in");
    std::fs::create_dir_all(inner.join("sub")).unwrap();
    let outside = dir.write("out.noise", "BITFLIP = 1\n");
    std::fs::write(inner.join("sub/d.noise"), "BITFLIP = 1\n").unwrap();
    let circuit = |name: &str| dir.write("in/c.cliq", &format!("NOISE FROM \"{name}\"\nI [0]\n"));
    for name in [
        "../out.noise",
        "sub/../../out.noise",
        outside.to_str().unwrap(),
        r"C:\a.noise",
        r"\\host\share\a.noise",
        "//host/share/a.noise",
        r"\??\UNC\host\share\a.noise",
    ] {
        let (ok, _, err) = cliq(&circuit(name), &["--json"]);
        assert!(!ok && err.contains("is not allowed"), "{name}: {err}");
    }
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(&outside, inner.join("out-link")).unwrap();
        std::os::unix::fs::symlink(&dir.0, inner.join("up")).unwrap();
        std::os::unix::fs::symlink("sub/d.noise", inner.join("in-link")).unwrap();
        for name in ["out-link", "up/out.noise"] {
            let (ok, _, err) = cliq(&circuit(name), &["--json"]);
            assert!(!ok && err.contains("is a link"), "{name}: {err}");
        }
        let (ok, _, err) = cliq(&circuit("in-link"), &["--json"]);
        assert!(ok, "{err}");
    }
    let (ok, _, err) = cliq(&circuit("sub/d.noise"), &["--json"]);
    assert!(ok, "{err}");
    let plain = dir.write("in/p.cliq", "I [0]\n");
    let (ok, _, err) = cliq(&plain, &["--json", "--noise", outside.to_str().unwrap()]);
    assert!(ok, "{err}");
}

/// A copy of a circuit made elsewhere (the builder panel of VS Code) says where it came from.
#[test]
fn a_copied_circuit_reads_beside_the_original() {
    let dir = Dir::new("copy");
    std::fs::create_dir_all(dir.0.join("home")).unwrap();
    std::fs::write(dir.0.join("home/d.noise"), "BITFLIP = 1\n").unwrap();
    std::fs::write(dir.0.join("home/c.txt"), "0-1\n").unwrap();
    let copy = dir.write(
        "copy.cliq",
        "CHIP file c.txt\nNOISE FROM \"d.noise\"\nI [0]\n",
    );
    let out = Command::new(env!("CARGO_BIN_EXE_cliq"))
        .arg(&copy)
        .arg("--json")
        .env("CLIQ_CIRCUIT_DIR", dir.0.join("home"))
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}

/// The prompt with `CLIQ_SEED` draws noise as `--seed` does (ADR-078): the table of `run <shots>`
/// and the history of `frun`. Without it the noise of the prompt stays fixed (ADR-011).
#[test]
fn the_prompt_takes_its_noise_from_the_seed() {
    use std::io::Write;

    let dir = Dir::new("prompt-seed");
    let file = dir.write("c.cliq", "NOISE BITFLIP = 0.3\nH [0]\nX [0] [1]\n");
    let prompt = |seed: Option<&str>, command: &str| {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_cliq"));
        cmd.arg(&file)
            .env_remove("CLIQ_SEED")
            .env("CLIQ_COLOR", "never")
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::null());
        if let Some(seed) = seed {
            cmd.env("CLIQ_SEED", seed);
        }
        let mut child = cmd.spawn().unwrap();
        writeln!(child.stdin.take().unwrap(), "{command}\nexit").unwrap();
        // the prompt colours its output whatever it writes to: take the codes out
        let text = String::from_utf8_lossy(&child.wait_with_output().unwrap().stdout).into_owned();
        let mut parts = text.split('\u{1b}');
        let mut plain = parts.next().unwrap_or_default().to_string();
        for part in parts {
            plain.push_str(part.split_once('m').map_or(part, |(_, rest)| rest));
        }
        plain
    };
    // the rows of the table, as (bitstring, count) in the order of the bitstrings
    let table = |out: &str| {
        let mut rows: Vec<(String, u64)> = out
            .lines()
            .filter_map(|line| {
                let mut words = line.split_whitespace();
                let bits = words.next()?;
                let count = words.next()?.parse().ok()?;
                (bits.len() == 2 && bits.bytes().all(|b| b == b'0' || b == b'1'))
                    .then(|| (bits.to_string(), count))
            })
            .collect();
        rows.sort();
        rows
    };
    let one = table(&prompt(Some("1"), "run 1000"));
    assert_eq!(one.len(), 4, "{one:?}");
    assert_eq!(one, table(&prompt(Some("1"), "run 1000")));
    assert_ne!(one, table(&prompt(Some("2"), "run 1000")));
    assert_eq!(
        table(&prompt(None, "run 1000")),
        table(&prompt(None, "run 1000"))
    );
    // the same counts as the command line
    let (ok, json, err) = cliq(&file, &["--json", "--shots", "1000", "--seed", "1"]);
    assert!(ok, "{err}");
    for (bits, count) in &one {
        assert!(json.contains(&format!("\"{bits}\": {count}")), "{json}");
    }
    // `frun` flips what `--seed` flips: one of the two Bell states' places, by the seed
    let shown = |out: &str| ["|00⟩", "|01⟩"].map(|ket| out.contains(ket));
    let mut seen = std::collections::BTreeSet::new();
    for seed in 1..=12 {
        let seed = seed.to_string();
        let (ok, json, err) = cliq(&file, &["--json", "--seed", &seed]);
        assert!(ok, "{err}");
        let p = list(&json, "probabilities");
        let state = shown(&prompt(Some(&seed), "frun\nstate"));
        assert_eq!(state, [p[0] > 0.25, p[1] > 0.25], "seed {seed}");
        seen.insert(state);
    }
    assert_eq!(seen.len(), 2);
}
