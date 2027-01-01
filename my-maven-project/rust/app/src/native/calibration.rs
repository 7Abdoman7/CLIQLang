//! What is known about the errors of a chip's qubits and links (ADR-076): the numbers behind
//! `NOISE FROM ibm_fez`.
//!
//! [`Calibration`] is plain data with no knowledge of circuits, so that another source (a chip
//! file) can fill it. It comes from a short text form (the bundled copies in `ibm_noise/`, and
//! the copy `cliq devices` saves) or from IBM's properties JSON ([`Calibration::from_ibm`]).
//! Every reader treats its input as hostile: sizes are bounded and every number is checked.

use std::fmt::Write as _;
use std::path::PathBuf;

use super::hw::config;
use super::json::Json;

/// The most qubits a chip may have (as `route.rs`).
const MAX_QUBITS: usize = 1024;

/// The largest calibration text or properties answer that is read.
const MAX_BYTES: usize = 8 << 20;

/// From this error on, IBM's data marks a gate as not working (it writes 1).
pub(super) const BROKEN: f64 = 0.5;

/// One qubit. A field is `None` when the data lacks it.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub(super) struct Qubit {
    /// Relaxation time in microseconds, as measured (it is clipped to `2 T1` when used).
    pub t1_us: Option<f64>,
    /// Coherence time in microseconds, as measured.
    pub t2_us: Option<f64>,
    /// The chance that a 0 is read as 1 (IBM's `prob_meas1_prep0`).
    pub read1_when_0: Option<f64>,
    /// The chance that a 1 is read as 0 (IBM's `prob_meas0_prep1`).
    pub read0_when_1: Option<f64>,
    /// How long a readout takes, in nanoseconds.
    pub readout_ns: Option<f64>,
    /// The average gate error of one `sx` (or `x`) pulse, relaxation included.
    pub pulse_error: Option<f64>,
    /// How long that pulse takes, in nanoseconds.
    pub pulse_ns: Option<f64>,
}

/// One joined pair of qubits and its native two-qubit gate (`a < b`).
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) struct Pair {
    pub a: usize,
    pub b: usize,
    /// The average gate error, relaxation included; [`BROKEN`] or more: the link does not work.
    pub error: f64,
    pub ns: f64,
}

#[derive(Clone, PartialEq, Debug)]
pub(super) struct Calibration {
    /// `ibm_fez`.
    pub name: String,
    /// The day the chip was measured, `YYYY-MM-DD`.
    pub date: String,
    /// Where the numbers come from, for the reader.
    pub source: String,
    /// The native two-qubit gate: `cz` or `ecr`.
    pub native: String,
    /// By chip qubit number.
    pub qubits: Vec<Qubit>,
    /// Sorted by `(a, b)`, each pair once.
    pub pairs: Vec<Pair>,
}

/// The chips whose numbers are part of CLIQ, from qiskit-ibm-runtime's property files
/// (Apache 2.0, see [`LICENSE`]), cut down to the fields of [`Calibration`].
const BUNDLED: [(&str, &str); 6] = [
    ("ibm_brisbane", include_str!("ibm_noise/ibm_brisbane.txt")),
    ("ibm_fez", include_str!("ibm_noise/ibm_fez.txt")),
    ("ibm_kingston", include_str!("ibm_noise/ibm_kingston.txt")),
    ("ibm_marrakesh", include_str!("ibm_noise/ibm_marrakesh.txt")),
    (
        "ibm_pittsburgh",
        include_str!("ibm_noise/ibm_pittsburgh.txt"),
    ),
    ("ibm_torino", include_str!("ibm_noise/ibm_torino.txt")),
];

/// The licence of the bundled numbers, carried in every binary that carries them.
pub(super) const LICENSE: &str = include_str!("ibm_noise/LICENSE-qiskit-ibm-runtime.txt");

/// A name that may stand after `NOISE FROM` without quotes: `ibm_` and letters, digits or `_`.
/// It is also a file name of the saved copies, so nothing else gets through.
pub(super) fn is_chip_name(name: &str) -> bool {
    name.len() <= 40
        && name
            .strip_prefix("ibm_")
            .is_some_and(|rest| !rest.is_empty())
        && name
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
}

/// Where `cliq devices` saves the copy of `name`.
pub(super) fn saved_path(name: &str) -> PathBuf {
    config::dir().join("noise").join(format!("{name}.txt"))
}

fn bundled(name: &str) -> Option<Calibration> {
    let text = BUNDLED.iter().find(|b| b.0 == name)?.1;
    Calibration::parse(text).ok()
}

/// The numbers of `name`: the saved copy when it is at least as new as the bundled one, else
/// the bundled one. `true` when it is the saved copy.
pub(super) fn load(name: &str) -> Result<(Calibration, bool), String> {
    let built_in = bundled(name);
    // no files in the browser
    let path = (!cfg!(target_family = "wasm")).then(|| saved_path(name));
    if let Some(path) = path.filter(|p| p.is_file()) {
        let fail = |why: String| {
            format!(
                "the saved copy of {name} cannot be used ({}): {why}; delete it, or save it again with 'cliq devices ibm:{name}'",
                path.display()
            )
        };
        let size = std::fs::metadata(&path).map_err(|e| fail(e.to_string()))?;
        if size.len() > MAX_BYTES as u64 {
            return Err(fail("it is too large".into()));
        }
        let bytes = std::fs::read(&path).map_err(|e| fail(e.to_string()))?;
        let saved = Calibration::parse(&String::from_utf8_lossy(&bytes)).map_err(fail)?;
        if saved.name != name {
            return Err(fail("it is for another chip".into()));
        }
        if built_in.as_ref().is_none_or(|b| saved.date >= b.date) {
            return Ok((saved, true));
        }
    }
    built_in.map(|c| (c, false)).ok_or_else(|| {
        let names: Vec<&str> = BUNDLED.iter().map(|b| b.0).collect();
        format!(
            "no noise data for '{name}' is built in or saved: use one of {}, or save it with 'cliq devices ibm:{name}' (needs an IBM account)",
            names.join(", ")
        )
    })
}

fn date_ok(d: &str) -> bool {
    d.len() == 10
        && d.bytes().enumerate().all(|(i, b)| match i {
            4 | 7 => b == b'-',
            _ => b.is_ascii_digit(),
        })
}

/// A value within `lo..=hi`, or a plain refusal naming `what`.
fn within(v: f64, lo: f64, hi: f64, what: &str) -> Result<f64, String> {
    if v.is_finite() && (lo..=hi).contains(&v) {
        Ok(v)
    } else {
        Err(format!("{what} is out of range"))
    }
}

/// The ranges of every field, in the order of [`Qubit`]: times in us, chances, times in ns.
const FIELDS: [(&str, f64, f64); 7] = [
    ("T1", 1e-6, 1e9),
    ("T2", 1e-6, 1e9),
    ("the readout error of 0", 0.0, 1.0),
    ("the readout error of 1", 0.0, 1.0),
    ("the readout time", 0.0, 1e9),
    ("a gate error", 0.0, 1.0),
    ("a gate time", 0.0, 1e9),
];

impl Qubit {
    fn fields(&self) -> [Option<f64>; 7] {
        [
            self.t1_us,
            self.t2_us,
            self.read1_when_0,
            self.read0_when_1,
            self.readout_ns,
            self.pulse_error,
            self.pulse_ns,
        ]
    }

    fn from_fields(f: [Option<f64>; 7]) -> Qubit {
        Qubit {
            t1_us: f[0],
            t2_us: f[1],
            read1_when_0: f[2],
            read0_when_1: f[3],
            readout_ns: f[4],
            pulse_error: f[5],
            pulse_ns: f[6],
        }
    }

    /// Whether the qubit can be used: everything is known and its pulses work.
    pub(super) fn usable(&self) -> bool {
        self.fields().iter().all(Option::is_some) && self.pulse_error.is_some_and(|e| e < BROKEN)
    }
}

impl Calibration {
    /// The pair of `a` and `b`, in either order.
    pub(super) fn pair(&self, a: usize, b: usize) -> Option<&Pair> {
        let ends = (a.min(b), a.max(b));
        let at = self.pairs.binary_search_by_key(&ends, |p| (p.a, p.b));
        at.ok().map(|i| &self.pairs[i])
    }

    /// The pairs that work and join two usable qubits.
    pub(super) fn good_links(&self) -> Vec<(usize, usize)> {
        let ok = |q: usize| self.qubits.get(q).is_some_and(Qubit::usable);
        self.pairs
            .iter()
            .filter(|p| p.error < BROKEN && ok(p.a) && ok(p.b))
            .map(|p| (p.a, p.b))
            .collect()
    }

    /// The text form of the bundled and saved copies.
    pub(super) fn text(&self) -> String {
        let number = |v: Option<f64>| v.map_or_else(|| "-".to_string(), |v| short(v).to_string());
        let mut out = format!(
            "cliq calibration 1\nchip {}\ndate {}\nsource {}\ntwo {}\n",
            self.name, self.date, self.source, self.native
        );
        for (k, q) in self.qubits.iter().enumerate() {
            let fields: Vec<String> = q.fields().into_iter().map(number).collect();
            let _ = writeln!(out, "q {k} {}", fields.join(" "));
        }
        for p in &self.pairs {
            let _ = writeln!(out, "p {} {} {} {}", p.a, p.b, short(p.error), short(p.ns));
        }
        out
    }

    /// Reads [`Calibration::text`].
    pub(super) fn parse(text: &str) -> Result<Calibration, String> {
        if text.len() > MAX_BYTES {
            return Err("it is too large".into());
        }
        let mut lines = text.lines();
        if lines.next() != Some("cliq calibration 1") {
            return Err("it does not start with 'cliq calibration 1'".into());
        }
        let mut head = |key: &str| -> Result<String, String> {
            let line = lines.next().unwrap_or("");
            line.strip_prefix(key)
                .and_then(|r| r.strip_prefix(' '))
                .map(|v| v.trim().to_string())
                .ok_or_else(|| format!("its '{key}' line is missing"))
        };
        let name = head("chip")?;
        let date = head("date")?;
        let source = head("source")?;
        let native = head("two")?;
        if !is_chip_name(&name) {
            return Err("its chip name is not one".into());
        }
        if !date_ok(&date) {
            return Err("its date is not YYYY-MM-DD".into());
        }
        if source.len() > 200 || source.chars().any(char::is_control) {
            return Err("its source line is not plain text".into());
        }
        if native != "cz" && native != "ecr" {
            return Err("its two-qubit gate is neither cz nor ecr".into());
        }
        let mut c = Calibration {
            name,
            date,
            source,
            native,
            qubits: Vec::new(),
            pairs: Vec::new(),
        };
        for (k, line) in lines.enumerate() {
            let bad = || format!("line {} is not a calibration line", k + 6);
            let w: Vec<&str> = line.split_ascii_whitespace().take(10).collect();
            let value = |s: &str| s.parse::<f64>().ok().ok_or_else(bad);
            let index = |s: &str| {
                s.parse::<usize>()
                    .ok()
                    .filter(|&q| q < MAX_QUBITS)
                    .ok_or_else(bad)
            };
            match w.as_slice() {
                ["q", at, rest @ ..] if rest.len() == FIELDS.len() => {
                    if index(at)? != c.qubits.len() {
                        return Err(bad());
                    }
                    let mut f = [None; 7];
                    for ((slot, s), (what, lo, hi)) in f.iter_mut().zip(rest).zip(FIELDS) {
                        if *s != "-" {
                            *slot = Some(within(value(s)?, lo, hi, what)?);
                        }
                    }
                    c.qubits.push(Qubit::from_fields(f));
                }
                ["p", a, b, error, ns] => {
                    let (a, b) = (index(a)?, index(b)?);
                    if a >= b || b >= c.qubits.len() {
                        return Err(bad());
                    }
                    if c.pairs.last().is_some_and(|p| (p.a, p.b) >= (a, b)) {
                        return Err(bad());
                    }
                    c.pairs.push(Pair {
                        a,
                        b,
                        error: within(value(error)?, 0.0, 1.0, "a gate error")?,
                        ns: within(value(ns)?, 0.0, 1e9, "a gate time")?,
                    });
                }
                _ => return Err(bad()),
            }
        }
        if c.qubits.is_empty() {
            return Err("it has no qubits".into());
        }
        Ok(c)
    }

    /// From IBM's backend properties (the REST answer, and the files of qiskit-ibm-runtime).
    pub(super) fn from_ibm(name: &str, json: &str, source: &str) -> Result<Calibration, String> {
        if json.len() > MAX_BYTES {
            return Err("IBM's calibration answer is too large".into());
        }
        let j = Json::parse(json).map_err(|_| "IBM's calibration answer is not JSON")?;
        let lacks = |what: &str| format!("IBM's calibration answer has no {what}");
        let date = j
            .get("last_update_date")
            .and_then(Json::str)
            .and_then(|d| d.get(..10))
            .filter(|d| date_ok(d))
            .ok_or_else(|| lacks("date"))?;
        let qubits = j
            .get("qubits")
            .and_then(Json::arr)
            .ok_or_else(|| lacks("qubits"))?;
        if qubits.is_empty() || qubits.len() > MAX_QUBITS {
            return Err(format!(
                "IBM's calibration answer has {} qubits",
                qubits.len()
            ));
        }
        // a value with its unit, in `unit`; `None` when it is absent or makes no sense
        let value = |list: &[Json], name: &str, unit: &str, field: usize| -> Option<f64> {
            let item = list
                .iter()
                .find(|i| i.get("name").and_then(Json::str) == Some(name))?;
            let v = item.get("value").and_then(Json::num)?;
            let scale = |u: &str| match u {
                "ns" => Some(1.0),
                "us" => Some(1e3),
                "ms" => Some(1e6),
                "s" => Some(1e9),
                _ => None,
            };
            let v = match (
                scale(item.get("unit").and_then(Json::str).unwrap_or("")),
                scale(unit),
            ) {
                (Some(from), Some(to)) => v * from / to,
                _ => v,
            };
            within(v, FIELDS[field].1, FIELDS[field].2, "").ok()
        };
        let mut c = Calibration {
            name: name.to_string(),
            date: date.to_string(),
            source: source.to_string(),
            native: "cz".into(),
            qubits: Vec::with_capacity(qubits.len()),
            pairs: Vec::new(),
        };
        for q in qubits {
            let q = q.arr().ok_or_else(|| lacks("list for a qubit"))?;
            c.qubits.push(Qubit {
                t1_us: value(q, "T1", "us", 0),
                t2_us: value(q, "T2", "us", 1),
                read1_when_0: value(q, "prob_meas1_prep0", "", 2)
                    .or_else(|| value(q, "readout_error", "", 2)),
                read0_when_1: value(q, "prob_meas0_prep1", "", 3)
                    .or_else(|| value(q, "readout_error", "", 3)),
                readout_ns: value(q, "readout_length", "ns", 4),
                pulse_error: None,
                pulse_ns: None,
            });
        }
        let gates = j
            .get("gates")
            .and_then(Json::arr)
            .ok_or_else(|| lacks("gates"))?;
        let ecr = gates
            .iter()
            .any(|g| g.get("gate").and_then(Json::str) == Some("ecr"));
        let cz = gates
            .iter()
            .any(|g| g.get("gate").and_then(Json::str) == Some("cz"));
        if !cz && !ecr {
            return Err(
                "the chip has neither a cz nor an ecr gate, which CLIQ's noise needs".into(),
            );
        }
        c.native = if cz { "cz" } else { "ecr" }.into();
        for g in gates {
            let Some(gate) = g.get("gate").and_then(Json::str) else {
                continue;
            };
            let on: Vec<usize> = g
                .get("qubits")
                .and_then(Json::arr)
                .unwrap_or(&[])
                .iter()
                .filter_map(Json::num)
                .filter(|v| *v >= 0.0 && v.fract() == 0.0 && *v < c.qubits.len() as f64)
                .map(|v| v as usize)
                .collect();
            let params = g.get("parameters").and_then(Json::arr).unwrap_or(&[]);
            let error = value(params, "gate_error", "", 5);
            let ns = value(params, "gate_length", "ns", 6);
            match (gate, on.as_slice()) {
                ("sx", &[q]) => {
                    c.qubits[q].pulse_error = error;
                    c.qubits[q].pulse_ns = ns;
                }
                (two, &[a, b]) if two == c.native && a != b => {
                    let (Some(error), Some(ns)) = (error, ns) else {
                        continue;
                    };
                    let (a, b) = (a.min(b), a.max(b));
                    match c.pairs.binary_search_by_key(&(a, b), |p| (p.a, p.b)) {
                        // both directions: the better one is the one a compiler picks
                        Ok(i) if error < c.pairs[i].error => c.pairs[i] = Pair { a, b, error, ns },
                        Ok(_) => {}
                        Err(_) if c.pairs.len() >= 8 * MAX_QUBITS => {
                            return Err("IBM's calibration answer has too many gates".into());
                        }
                        Err(i) => c.pairs.insert(i, Pair { a, b, error, ns }),
                    }
                }
                _ => {}
            }
        }
        // through the text form, so that what is kept is exactly what is read back
        Calibration::parse(&c.text())
    }

    /// Writes the copy that [`load`] prefers; returns where.
    pub(super) fn save(&self) -> Result<PathBuf, String> {
        let path = saved_path(&self.name);
        let fail = |e: std::io::Error| format!("cannot save {}: {e}", path.display());
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir).map_err(fail)?;
        }
        std::fs::write(&path, self.text()).map_err(fail)?;
        Ok(path)
    }
}

/// Six significant digits: more than the data is good for.
fn short(v: f64) -> f64 {
    format!("{v:.5e}").parse().unwrap_or(v)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SMALL: &str = "cliq calibration 1\nchip ibm_x\ndate 2026-01-02\nsource a test\ntwo cz\n\
        q 0 100 80 0.01 0.02 1500 0.001 32\nq 1 - 80 0.01 0.02 1500 0.001 32\np 0 1 0.01 68\n";

    #[test]
    fn the_text_form_reads_back_and_missing_values_make_a_qubit_unusable() {
        let c = Calibration::parse(SMALL).unwrap();
        assert_eq!(c.qubits[0].read0_when_1, Some(0.02));
        assert!(c.qubits[0].usable() && !c.qubits[1].usable());
        assert!(c.good_links().is_empty());
        assert_eq!(Calibration::parse(&c.text()).unwrap(), c);
        assert_eq!(c.pair(1, 0).map(|p| p.ns), Some(68.0));
    }

    #[test]
    fn hostile_text_is_refused_with_words() {
        let head = "cliq calibration 1\nchip ibm_x\ndate 2026-01-02\nsource s\ntwo cz\n";
        let q = "q 0 100 80 0.01 0.02 1500 0.001 32\n";
        for (text, want) in [
            ("{}".to_string(), "start with"),
            (head.to_string(), "no qubits"),
            (format!("{head}q 5 1 1 0 0 1 0 1\n"), "line 6"),
            (format!("{head}q 0 NaN 1 0 0 1 0 1\n"), "out of range"),
            (format!("{head}q 0 inf 1 0 0 1 0 1\n"), "out of range"),
            (format!("{head}q 0 1 1 2 0 1 0 1\n"), "out of range"),
            (format!("{head}{q}p 0 7 0.1 68\n"), "line 7"),
            (format!("{head}{q}p 0 0 0.1 68\n"), "line 7"),
            (head.replace("ibm_x", "ibm_../x"), "chip name"),
            (head.replace("2026-01-02", "today"), "date"),
            (head.replace("two cz", "two xx"), "neither"),
        ] {
            let err = Calibration::parse(&text).unwrap_err();
            assert!(err.contains(want), "{err} for {text}");
        }
        for (json, want) in [
            ("nonsense".to_string(), "not JSON"),
            ("[".repeat(100_000), "not JSON"),
            ("{}".to_string(), "no date"),
            (
                r#"{"last_update_date":"2026-01-02T0","qubits":[]}"#.to_string(),
                "0 qubits",
            ),
            (
                r#"{"last_update_date":"2026-01-02T0","qubits":[[]],"gates":[]}"#.to_string(),
                "neither",
            ),
        ] {
            let err = Calibration::from_ibm("ibm_x", &json, "s").unwrap_err();
            assert!(err.contains(want), "{err}");
        }
    }

    #[test]
    fn every_bundled_chip_reads() {
        for (name, text) in BUNDLED {
            let c = Calibration::parse(text).unwrap();
            assert_eq!(c.name, name);
            assert!(c.good_links().len() > 100, "{name}");
        }
        // qubit 0 of FakeFez, as its property file has it
        let fez = bundled("ibm_fez").unwrap();
        assert_eq!(fez.date, "2025-02-26");
        assert_eq!(fez.qubits[0].read1_when_0, Some(0.00537109));
        assert_eq!(fez.qubits[0].read0_when_1, Some(0.0175781));
        assert!(LICENSE.contains("Apache License"));
    }

    /// Writes `ibm_noise/*.txt` from a folder of qiskit-ibm-runtime's `props_*.json`:
    /// `CLIQ_IBM_PROPS=DIR cargo test regenerate_bundled -- --ignored`.
    #[test]
    #[ignore = "rewrites the bundled data"]
    fn regenerate_bundled() {
        let dir = std::env::var("CLIQ_IBM_PROPS").expect("CLIQ_IBM_PROPS");
        let source = "qiskit-ibm-runtime 0.53.0, reduced (Apache-2.0)";
        for (name, _) in BUNDLED {
            let short = name.trim_start_matches("ibm_");
            let json = std::fs::read_to_string(format!("{dir}/props_{short}.json")).unwrap();
            let c = Calibration::from_ibm(name, &json, source).unwrap();
            let out = format!(
                "{}/src/native/ibm_noise/{name}.txt",
                env!("CARGO_MANIFEST_DIR")
            );
            std::fs::write(out, c.text()).unwrap();
        }
    }
}
