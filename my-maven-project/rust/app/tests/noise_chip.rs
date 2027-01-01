//! `NOISE FROM ibm_fez` and `cliq noise` (ADR-076): against Qiskit Aer's `from_backend` and
//! against circuits small enough to check by hand.

use std::path::PathBuf;
use std::process::Command;

/// A folder of its own for one test, removed when it ends.
struct Dir(PathBuf);

impl Dir {
    fn new(name: &str) -> Dir {
        let d = std::env::temp_dir().join(format!("cliq-chip-{}-{name}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        Dir(d)
    }

    fn write(&self, name: &str, text: &str) -> PathBuf {
        let p = self.0.join(name);
        std::fs::write(&p, text).unwrap();
        p
    }

    /// `cliq args` here: (success, stdout, stderr), with no saved copies of the user's.
    fn cliq(&self, args: &[&str]) -> (bool, String, String) {
        let out = Command::new(env!("CARGO_BIN_EXE_cliq"))
            .args(args)
            .current_dir(&self.0)
            .env("CLIQ_SEED", "1")
            .env("CLIQ_COLOR", "never")
            .env("CLIQ_CONFIG_DIR", self.0.join("cfg"))
            .output()
            .unwrap();
        (
            out.status.success(),
            String::from_utf8_lossy(&out.stdout).into_owned(),
            String::from_utf8_lossy(&out.stderr).into_owned(),
        )
    }

    fn ok(&self, args: &[&str]) -> (String, String) {
        let (ok, out, err) = self.cliq(args);
        assert!(ok, "{args:?}: {out}\n{err}");
        (out, err)
    }
}

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// The numbers after `"key": [` (or `"key":`) in CLIQ's JSON.
fn numbers(json: &str, key: &str) -> Vec<f64> {
    let at = json
        .find(&format!("\"{key}\":"))
        .unwrap_or_else(|| panic!("{key} in {json}"));
    let rest = json[at + key.len() + 3..].trim_start();
    let end = if rest.starts_with('[') {
        let mut depth = 0;
        rest.find(|c| {
            depth += i32::from(c == '[') - i32::from(c == ']');
            depth == 0
        })
        .unwrap()
    } else {
        rest.find([',', '}']).unwrap()
    };
    rest[..end]
        .split(['[', ']', ',', ' ', '\n'])
        .filter_map(|v| v.parse().ok())
        .collect()
}

fn near(a: f64, b: f64, tolerance: f64, what: &str) {
    assert!((a - b).abs() < tolerance, "{what}: {a} is not {b}");
}

/// Qiskit Aer 0.18.4, `NoiseModel.from_backend(FakeFez())` of qiskit-ibm-runtime 0.53.0, on
/// `rz sx rz` for each H and `cz`, density matrix before the readout. The bundled numbers have
/// six digits.
#[test]
fn the_density_matrix_is_that_of_aer_from_backend() {
    let d = Dir::new("aer");
    d.write(
        "c.cliq",
        "NOISE FROM ibm_fez\nH [] [0,1]\nZ [0] [1]\nH [] [0,1]\n",
    );
    let (out, err) = d.ok(&["c.cliq", "--json", "--density", "--qiskit-order"]);
    assert!(
        err.contains("data of 2025-02-26 (a snapshot, not today's machine)"),
        "{err}"
    );
    let p = numbers(&out, "probabilities");
    let aer = [
        0.250_290_844_184_477_9,
        0.249_998_747_086_033_3,
        0.250_001_106_214_699_3,
        0.249_709_302_514_791_2,
    ];
    for (got, want) in p.iter().zip(aer) {
        near(*got, want, 5e-8, "probability");
    }
    // 4 x 4 entries of (re, im)
    let rho = numbers(&out, "density_matrix");
    let entry = |r: usize, c: usize| rho[2 * (4 * r + c)];
    near(entry(0, 3), -0.245_551_113_391_647_2, 5e-8, "rho 03");
    near(entry(1, 2), 0.245_551_577_022_593_7, 5e-8, "rho 12");
    near(entry(0, 1), 0.246_544_425_175_532_55, 5e-8, "rho 01");
}

#[test]
fn readout_takes_the_chips_two_values_and_an_own_line_replaces_them() {
    let d = Dir::new("readout");
    // no pulse, no time: only the readout of fez qubit 0 (0 read as 1: 0.00537109, 1 as 0:
    // 0.0175781)
    d.write("zero.cliq", "NOISE FROM ibm_fez\nI [] [0]\n");
    let (out, _) = d.ok(&["zero.cliq", "--json", "--density"]);
    near(
        numbers(&out, "readout_probabilities")[1],
        0.005_371_09,
        1e-9,
        "0 as 1",
    );
    d.write(
        "own.cliq",
        "NOISE FROM ibm_fez\nNOISE MEAS_ERROR [0] = 0.5\nI [] [0]\n",
    );
    let (out, _) = d.ok(&["own.cliq", "--json", "--density"]);
    near(numbers(&out, "readout_probabilities")[1], 0.5, 1e-9, "own");
}

#[test]
fn a_chip_on_the_command_line_is_the_same_noise() {
    let d = Dir::new("flag");
    d.write("line.cliq", "NOISE FROM ibm_fez\nH [] [0]\nX [0] [2]\n");
    d.write("plain.cliq", "H [] [0]\nX [0] [2]\n");
    let (a, _) = d.ok(&["line.cliq", "--json", "--density"]);
    let (b, _) = d.ok(&["plain.cliq", "--json", "--density", "--noise", "ibm_fez"]);
    assert_eq!(a, b);
}

#[test]
fn sampled_shots_agree_with_the_density_matrix_on_a_routed_circuit() {
    let d = Dir::new("shots");
    // the qubits that share the last gate are pinned apart, so SWAPs are needed
    d.write(
        "c.cliq",
        "NOISE FROM ibm_torino\nMAP 0->0, 1->1, 2->2, 3->3\nH [] [0]\nX [0] [3]\nRy(0.7) [] [1]\nX [1,0] [2]\n",
    );
    let (exact, _) = d.ok(&["c.cliq", "--json", "--density"]);
    let exact = numbers(&exact, "readout_probabilities");
    let shots = 40_000;
    let (out, _) = d.ok(&[
        "noise", "c.cliq", "--shots", "40000", "--seed", "5", "--json",
    ]);
    let mut seen = 0;
    for part in out.split("{\"bits\":\"").skip(1) {
        let (bits, rest) = part.split_once('"').unwrap();
        let k = usize::from_str_radix(bits, 2).unwrap();
        let noisy: f64 = rest
            .split("\"noisy\":")
            .nth(1)
            .unwrap()
            .split(',')
            .next()
            .unwrap()
            .parse()
            .unwrap();
        let sigma = (exact[k] * (1.0 - exact[k]) / f64::from(shots)).sqrt();
        near(noisy, exact[k], 5.0 * sigma + 2e-4, bits);
        seen += 1;
    }
    assert!(seen >= 8, "{out}");
}

#[test]
fn the_report_by_hand() {
    let d = Dir::new("report");
    // P(1): 0.9 after the flip; read: 0.9 * 0.8 + 0.1 * 0.2 = 0.74. Without the readout error
    // 0.9, without the flip 0.8.
    d.write(
        "c.cliq",
        "NOISE BITFLIP = 0.1\nNOISE MEAS_ERROR = 0.2\nX [] [0]\n",
    );
    let (out, _) = d.ok(&["noise", "c.cliq", "--json"]);
    near(numbers(&out, "total_variation")[0], 0.26, 1e-7, "distance");
    near(
        numbers(&out, "hellinger_fidelity")[0],
        0.74,
        1e-7,
        "fidelity",
    );
    // before the readout
    near(numbers(&out, "state_fidelity")[0], 0.9, 1e-7, "state");
    let readout = out.find("NOISE MEAS_ERROR").unwrap();
    let flip = out.find("NOISE BITFLIP").unwrap();
    assert!(readout < flip, "largest first: {out}");
    let gains: Vec<f64> = out
        .split("\"gain\":")
        .skip(1)
        .map(|g| g.split(',').next().unwrap().parse().unwrap())
        .collect();
    near(gains[0], 0.16, 1e-7, "readout gain");
    near(gains[1], 0.06, 1e-7, "flip gain");
    let (text, _) = d.ok(&["noise", "c.cliq"]);
    assert!(text.contains("  1       1.0000   0.7400"), "{text}");
    assert!(text.contains("need not add up"), "{text}");
    // counted shots carry their error
    let (text, _) = d.ok(&["noise", "c.cliq", "--shots", "1000"]);
    assert!(
        text.contains("1000 shots, seed 1") && text.contains("+-"),
        "{text}"
    );
}

#[test]
fn mistakes_are_named() {
    let d = Dir::new("mistakes");
    for (text, want) in [
        (
            "NOISE FROM ibm_nowhere\nH [0]\n",
            "no noise data for 'ibm_nowhere'",
        ),
        (
            "NOISE FROM ibm_fez\nNOISE FROM ibm_torino\nH [0]\n",
            "a circuit runs on one chip",
        ),
        (
            "NOISE FROM ibm_fez\nCHIP line 3\nH [0]\n",
            "write 'CHIP ibm_fez'",
        ),
        (
            "NOISE FROM ibm_fez\nNOISE T1 = 100us\nH [0]\n",
            "NOISE T1 on line 2 does not go with",
        ),
        (
            "NOISE TIME 1Q = 10ns\nNOISE FROM ibm_fez\nH [0]\n",
            "NOISE TIME on line 1",
        ),
        (
            "NOISE FROM ibm_fez\nX [0,1,2] [3]\n",
            "line 2: chip noise does not know",
        ),
        (
            "NOISE FROM ibm_kingston\nMAP 0->146\nH [0]\n",
            "chip qubit 146 of ibm_kingston",
        ),
        ("NOISE FROM fez\nH [0]\n", "needs a file name in quotes"),
    ] {
        d.write("m.cliq", text);
        let (ok, out, err) = d.cliq(&["m.cliq", "--json"]);
        assert!(!ok && err.contains(want), "{text:?}: {out}\n{err}");
    }
    d.write("clean.cliq", "H [0]\n");
    let (ok, _, err) = d.cliq(&["noise", "clean.cliq"]);
    assert!(!ok && err.contains("has no noise"), "{err}");
    let (ok, _, err) = d.cliq(&["noise", "clean.cliq", "--shots", "0"]);
    assert!(!ok && err.contains("--shots needs"), "{err}");
}

#[test]
fn known_three_qubit_gates_and_measurements_run() {
    let d = Dir::new("gates");
    d.write(
        "c.cliq",
        "NOISE FROM ibm_brisbane\nH [0]\nCCX [0,1,2]\nCSWAP [0,1,2]\nMATRIX: M = [1,0,0,0, 0,0,1,0, 0,1,0,0, 0,0,0,1]\nM [] [0,1]\nMEASURE [0]\nfor [2]:\nif [0] == 1:\nCNOT [0,2]\nend\nend\n",
    );
    d.ok(&["c.cliq", "--json", "--shots", "50"]);
    let (out, _) = d.ok(&["noise", "c.cliq", "--shots", "200"]);
    assert!(out.contains("gate errors of ibm_brisbane"), "{out}");
}

impl Dir {
    /// `cliq args` here with `typed` at its prompt: stdout and stderr together.
    fn prompt(&self, args: &[&str], typed: &str) -> String {
        use std::io::Write as _;
        let mut child = Command::new(env!("CARGO_BIN_EXE_cliq"))
            .args(args)
            .current_dir(&self.0)
            .env("CLIQ_COLOR", "never")
            .env("CLIQ_CONFIG_DIR", self.0.join("cfg"))
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .spawn()
            .unwrap();
        let mut stdin = child.stdin.take().unwrap();
        stdin.write_all(typed.as_bytes()).unwrap();
        drop(stdin);
        let out = child.wait_with_output().unwrap();
        String::from_utf8_lossy(&out.stdout).into_owned() + &String::from_utf8_lossy(&out.stderr)
    }
}

#[test]
fn map_save_adds_the_map_line_when_the_chip_comes_from_the_noise() {
    let d = Dir::new("mapsave");
    let circuit = "NOISE FROM ibm_fez\r\nH [0]\r\nX [0] [1]";
    let file = d.write("b.cliq", circuit);
    let said = d.prompt(&["b.cliq"], "map save\nexit\n");
    assert!(said.contains("Saved line 2: MAP 0->"), "{said}");
    let text = std::fs::read_to_string(&file).unwrap();
    assert!(
        text.starts_with("NOISE FROM ibm_fez\r\nMAP 0->"),
        "{text:?}"
    );
    assert!(text.ends_with("\r\nH [0]\r\nX [0] [1]"), "{text:?}");
    d.ok(&["noise", "b.cliq"]);
    // the chip is only on the command line: a MAP line alone would not run without it
    let file = d.write("c.cliq", "H [0]\nX [0] [1]\n");
    let said = d.prompt(&["c.cliq", "--noise", "ibm_fez"], "map save\nexit\n");
    assert!(said.contains("add 'CHIP ibm_fez'"), "{said}");
    assert_eq!(std::fs::read_to_string(file).unwrap(), "H [0]\nX [0] [1]\n");
}

#[test]
fn a_folder_named_like_a_chip_does_not_hide_the_chip() {
    let d = Dir::new("chipdir");
    std::fs::create_dir(d.0.join("ibm_fez")).unwrap();
    d.write("a.cliq", "X [] [0]\n");
    let (out, _) = d.ok(&["noise", "a.cliq", "--noise", "ibm_fez"]);
    assert!(out.contains("noise of ibm_fez"), "{out}");
}

#[test]
fn a_wide_circuit_gets_fewer_shots_by_default_and_is_told_so() {
    let d = Dir::new("wide");
    // readout errors only, which cost next to nothing to simulate
    d.write("w.cliq", "NOISE MEAS_ERROR = 0.01\nX [] [14]\n");
    let (out, _) = d.ok(&["noise", "w.cliq", "--json"]);
    assert_eq!(numbers(&out, "shots"), [1000.0], "{out}");
    assert!(out.contains("1000 shots by default at 15 qubits"), "{out}");
    let (out, _) = d.ok(&["noise", "w.cliq", "--json", "--shots", "30"]);
    assert_eq!(numbers(&out, "shots"), [30.0], "{out}");
    assert!(!out.contains("by default"), "{out}");
}

#[test]
fn the_licence_of_the_chip_data_goes_with_every_package_that_carries_it() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..");
    let read = |p: &str| {
        std::fs::read_to_string(root.join(p))
            .unwrap_or_else(|e| panic!("{p}: {e}"))
            .replace("\r\n", "\n")
    };
    let name = "LICENSE-qiskit-ibm-runtime.txt";
    assert_eq!(
        read(&format!("python/{name}")),
        read(&format!(
            "my-maven-project/rust/app/src/native/ibm_noise/{name}"
        ))
    );
    assert!(read("python/pyproject.toml").contains(&format!("\"{name}\"]")));
    assert!(read("editors/playground/build.sh").contains(name));
    assert!(read(".github/workflows/pages.yml").contains(name));
    assert!(read("editors/playground/web/index.html").contains(name));
}
