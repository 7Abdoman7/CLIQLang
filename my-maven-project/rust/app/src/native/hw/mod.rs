//! Real quantum hardware (ADR-063): IBM Quantum, IonQ and Amazon Braket, built on CLIQ's
//! OpenQASM export. The commands are in [`cmd`]; this file holds what they share: devices and
//! their facts, the checks and rewriting that happen before anything is sent, and the
//! results.

pub mod braket;
pub mod cmd;
pub mod config;
pub mod http;
pub mod ibm;
pub mod inspect;
pub(crate) mod io;
pub mod ionq;
pub mod lower;
pub mod price;
pub(crate) mod prompt;
#[cfg(test)]
mod tests;

use super::route::Minimize;
use config::Provider;
use lower::{Counts, Dialect, Graph, HOp, Target};

use super::Circuit;
use super::json::Json;

// ---- Devices -----------------------------------------------------------------------------------------

/// One line of `cliq devices`.
#[derive(Clone, Debug)]
pub struct DeviceInfo {
    pub provider: Provider,
    /// The name to give `--device` (a Braket device's full ARN).
    pub name: String,
    pub status: String,
    pub online: bool,
    pub qubits: Option<usize>,
    /// Jobs waiting, when the provider says.
    pub queue: Option<u64>,
    pub simulator: bool,
    pub note: String,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Origin {
    /// Just fetched from the provider.
    Live,
    /// Fetched earlier (Unix seconds).
    Cache(u64),
    /// CLIQ's built-in list: sizes, and the bundled coupling map of the IBM chips.
    Catalog,
    /// Nothing known about this device.
    Unknown,
}

/// What CLIQ knows about a device, for the checks before a job is sent.
#[derive(Clone, Debug)]
pub struct Spec {
    pub provider: Provider,
    pub name: String,
    pub qubits: Option<usize>,
    /// The coupling map, when known (IBM).
    pub edges: Option<Vec<(usize, usize)>>,
    /// The native two-qubit gate is CZ (IBM Heron); otherwise CX.
    pub cz: bool,
    pub basis: Vec<String>,
    pub max_shots: Option<u64>,
    pub simulator: bool,
    pub origin: Origin,
}

impl Spec {
    pub fn origin_text(&self) -> String {
        match &self.origin {
            Origin::Live => "fetched from the provider just now".to_string(),
            Origin::Cache(t) => format!("saved from the provider on {}", config::utc(*t)),
            Origin::Catalog if self.edges.is_some() => {
                "CLIQ's built-in device list and bundled coupling map".to_string()
            }
            Origin::Catalog => {
                "CLIQ's built-in device list (sizes only; connectivity is not checked)".to_string()
            }
            Origin::Unknown => {
                "nothing is known about this device offline (only the circuit itself is checked)"
                    .to_string()
            }
        }
    }

    fn to_json(&self) -> Json {
        let edges = self.edges.as_ref().map(|e| {
            Json::Arr(
                e.iter()
                    .map(|&(a, b)| Json::Arr(vec![Json::n(a), Json::n(b)]))
                    .collect(),
            )
        });
        Json::obj([
            ("provider", Json::s(self.provider.id())),
            ("name", Json::s(self.name.clone())),
            ("qubits", self.qubits.map_or(Json::Null, Json::n)),
            ("edges", edges.unwrap_or(Json::Null)),
            ("cz", Json::Bool(self.cz)),
            (
                "basis",
                Json::Arr(self.basis.iter().map(|b| Json::s(b.clone())).collect()),
            ),
            (
                "max_shots",
                self.max_shots.map_or(Json::Null, |n| Json::Num(n as f64)),
            ),
            ("simulator", Json::Bool(self.simulator)),
            ("fetched", Json::Num(config::now() as f64)),
        ])
    }

    fn from_json(j: &Json) -> Option<Spec> {
        let provider = Provider::parse(j.get("provider")?.str()?)?;
        let edges = j.get("edges").and_then(Json::arr).map(|a| {
            a.iter()
                .filter_map(|e| {
                    let e = e.arr()?;
                    Some((e.first()?.num()? as usize, e.get(1)?.num()? as usize))
                })
                .collect::<Vec<_>>()
        });
        Some(Spec {
            provider,
            name: j.get("name")?.str()?.to_string(),
            qubits: j.get("qubits").and_then(Json::num).map(|n| n as usize),
            edges,
            cz: j.get("cz") != Some(&Json::Bool(false)),
            basis: j
                .get("basis")
                .and_then(Json::arr)
                .map(|a| a.iter().filter_map(|b| b.str().map(String::from)).collect())
                .unwrap_or_default(),
            max_shots: j.get("max_shots").and_then(Json::num).map(|n| n as u64),
            simulator: j.get("simulator") == Some(&Json::Bool(true)),
            origin: Origin::Cache(j.get("fetched").and_then(Json::num).unwrap_or(0.0) as u64),
        })
    }
}

fn cache_file(provider: Provider, name: &str) -> std::path::PathBuf {
    let safe: String = name
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == '.' {
                c
            } else {
                '_'
            }
        })
        .collect();
    config::dir()
        .join("devices")
        .join(format!("{}-{safe}.json", provider.id()))
}

pub fn save_spec(spec: &Spec) {
    let path = cache_file(spec.provider, &spec.name);
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let _ = std::fs::write(path, spec.to_json().to_string_compact());
}

pub fn cached_spec(provider: Provider, name: &str) -> Option<Spec> {
    let text = std::fs::read_to_string(cache_file(provider, name)).ok()?;
    Spec::from_json(&Json::parse(&text).ok()?)
}

/// The devices CLIQ knows by name without asking anyone: `(provider, name, qubits, simulator)`.
pub const CATALOG: &[(Provider, &str, usize, bool)] = &[
    (Provider::Ibm, "ibm_fez", 156, false),
    (Provider::Ibm, "ibm_marrakesh", 156, false),
    (Provider::Ibm, "ibm_kingston", 156, false),
    (Provider::Ibm, "ibm_pittsburgh", 156, false),
    (Provider::Ibm, "ibm_torino", 133, false),
    (Provider::Ionq, "simulator", 29, true),
    (Provider::Ionq, "qpu.forte-1", 36, false),
    (Provider::Ionq, "qpu.forte-enterprise-1", 36, false),
    (Provider::Ionq, "qpu.forte-enterprise-3", 36, false),
    (
        Provider::Braket,
        "arn:aws:braket:::device/quantum-simulator/amazon/sv1",
        34,
        true,
    ),
    (
        Provider::Braket,
        "arn:aws:braket:::device/quantum-simulator/amazon/dm1",
        17,
        true,
    ),
    (
        Provider::Braket,
        "arn:aws:braket:::device/quantum-simulator/amazon/tn1",
        50,
        true,
    ),
];

/// The bundled coupling map of an IBM chip: its pairs and its number of qubits (`ibm_maps.rs`).
pub fn bundled_map(name: &str) -> Option<(Vec<(usize, usize)>, usize)> {
    let (_, _, n, pairs) = super::ibm_maps::IBM.iter().find(|m| m.0 == name)?;
    let pairs = pairs
        .iter()
        .map(|&(a, b)| (usize::from(a), usize::from(b)))
        .collect();
    Some((pairs, *n))
}

pub fn catalog_spec(provider: Provider, name: &str) -> Option<Spec> {
    let listed = CATALOG.iter().find(|c| c.0 == provider && c.1 == name);
    let Some((_, n, q, sim)) = listed else {
        // an IBM chip with a bundled map only (ibm_brisbane): its two-qubit gate is ECR
        let (edges, qubits) = bundled_map(name).filter(|_| provider == Provider::Ibm)?;
        return Some(Spec {
            provider,
            name: name.to_string(),
            qubits: Some(qubits),
            edges: Some(edges),
            cz: false,
            basis: ["ecr", "id", "rz", "sx", "x"].map(String::from).to_vec(),
            max_shots: None,
            simulator: false,
            origin: Origin::Catalog,
        });
    };
    let edges = (provider == Provider::Ibm)
        .then(|| bundled_map(name))
        .flatten()
        .map(|m| m.0);
    Some(Spec {
        provider,
        name: n.to_string(),
        qubits: Some(*q),
        edges,
        cz: true,
        basis: if provider == Provider::Ibm {
            ["cz", "id", "rz", "sx", "x"]
                .iter()
                .map(|s| s.to_string())
                .collect()
        } else {
            Vec::new()
        },
        max_shots: None,
        simulator: *sim,
        origin: Origin::Catalog,
    })
}

/// A device's facts: the provider's answer when `network` and the credentials allow, else what
/// was saved earlier, else the built-in list.
pub fn find_spec(provider: Provider, name: &str, network: bool) -> Spec {
    let name = if provider == Provider::Braket {
        braket::expand(name)
    } else {
        name.to_string()
    };
    if network && config::missing(provider).is_empty() {
        let live = match provider {
            Provider::Ibm => ibm::spec(&name),
            Provider::Ionq => ionq::spec(&name),
            Provider::Braket => braket::spec(&name),
        };
        if let Ok(s) = live {
            save_spec(&s);
            return s;
        }
    }
    if let Some(s) = cached_spec(provider, &name) {
        return s;
    }
    if let Some(s) = catalog_spec(provider, &name) {
        return s;
    }
    let guess_ibm = provider == Provider::Ibm;
    Spec {
        provider,
        name,
        qubits: None,
        edges: None,
        cz: guess_ibm,
        basis: Vec::new(),
        max_shots: None,
        simulator: false,
        origin: Origin::Unknown,
    }
}

/// `provider:device`, `hardware:provider:device`, or a bare name the provider can be told from.
pub fn parse_device(text: &str) -> Result<(Provider, String), String> {
    let t = text.strip_prefix("hardware:").unwrap_or(text);
    if let Some((p, rest)) = t.split_once(':')
        && let Some(prov) = Provider::parse(p)
        && !rest.is_empty()
    {
        return Ok((prov, rest.to_string()));
    }
    let lower = t.to_ascii_lowercase();
    if lower.starts_with("ibm_") || lower.starts_with("ibmq_") {
        return Ok((Provider::Ibm, t.to_string()));
    }
    if lower == "simulator" || lower.starts_with("qpu.") {
        return Ok((Provider::Ionq, t.to_string()));
    }
    if lower.starts_with("arn:aws:braket") || matches!(lower.as_str(), "sv1" | "dm1" | "tn1") {
        return Ok((Provider::Braket, t.to_string()));
    }
    Err(format!(
        "cannot tell which provider '{text}' belongs to: write it as ibm:NAME, ionq:NAME or braket:ARN (see: cliq devices)"
    ))
}

// ---- Jobs and results --------------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq)]
pub enum JobState {
    Queued,
    Running,
    Done,
    Failed(String),
    Cancelled,
}

impl JobState {
    pub fn word(&self) -> &'static str {
        match self {
            JobState::Queued => "queued",
            JobState::Running => "running",
            JobState::Done => "completed",
            JobState::Failed(_) => "failed",
            JobState::Cancelled => "cancelled",
        }
    }
}

#[derive(Clone, Debug)]
pub struct Status {
    pub state: JobState,
    pub detail: String,
    pub device: String,
}

#[derive(Clone, Debug)]
pub struct HwResult {
    /// Bitstrings (the measured qubits, in the order the circuit measured them) and counts.
    pub counts: Vec<(String, u64)>,
    pub shots: u64,
    /// The counts were worked out from probabilities (IonQ) rather than counted shot by shot.
    pub approx: bool,
}

// ---- Wording -----------------------------------------------------------------------------------------

pub fn fmt_duration(secs: f64) -> String {
    if !secs.is_finite() || secs < 0.0 {
        return "unknown".to_string();
    }
    if secs < 1.0 {
        return format!("{:.0} ms", secs * 1000.0);
    }
    if secs < 90.0 {
        return format!("{secs:.1} s");
    }
    if secs < 5400.0 {
        return format!("{:.1} min", secs / 60.0);
    }
    format!("{:.1} h", secs / 3600.0)
}

pub fn missing_message(p: Provider) -> String {
    let keys = config::missing(p);
    let what: Vec<&str> = p
        .fields()
        .iter()
        .filter(|f| keys.contains(&f.0))
        .map(|f| f.2)
        .collect();
    let vars: Vec<String> = p
        .fields()
        .iter()
        .filter(|f| keys.contains(&f.0))
        .map(|f| f.3[0].to_string())
        .collect();
    if keys.is_empty() {
        return format!("{} credentials are set", p.title());
    }
    format!(
        "no {} credentials ({}). Set {} in the environment, or run: cliq login {}",
        p.title(),
        what.join("; "),
        vars.join(", "),
        p.id()
    )
}

// ---- Preparing a circuit for a device ----------------------------------------------------------------

pub struct Prepared {
    pub provider: Provider,
    pub device: String,
    pub spec: Spec,
    pub shots: u64,
    pub qasm: String,
    /// The logical qubit each classical bit reads.
    pub measured: Vec<usize>,
    pub qubits: usize,
    pub before: Counts,
    pub after: Counts,
    pub swaps: usize,
    pub placement: String,
    /// Physical qubit of each logical one (IBM), as written.
    pub layout: Vec<(usize, usize)>,
    pub implicit_measure: bool,
    pub errors: Vec<String>,
    pub warnings: Vec<String>,
    pub notes: Vec<String>,
}

/// Lowers `circuit` for the device and writes the program text, collecting every problem.
#[cfg(test)]
pub fn prepare(
    circuit: &Circuit,
    provider: Provider,
    device: &str,
    spec: &Spec,
    shots: u64,
    explicit_layout: Option<&[usize]>,
) -> Prepared {
    prepare_with(
        circuit,
        provider,
        device,
        spec,
        shots,
        explicit_layout,
        Minimize::default(),
    )
}

/// [`prepare`] with what the router keeps small (IBM).
pub fn prepare_with(
    circuit: &Circuit,
    provider: Provider,
    device: &str,
    spec: &Spec,
    shots: u64,
    explicit_layout: Option<&[usize]>,
    minimize: Minimize,
) -> Prepared {
    let mut p = Prepared {
        provider,
        device: device.to_string(),
        spec: spec.clone(),
        shots,
        qasm: String::new(),
        measured: Vec::new(),
        qubits: circuit.qubits,
        before: Counts::default(),
        after: Counts::default(),
        swaps: 0,
        placement: String::new(),
        layout: Vec::new(),
        implicit_measure: false,
        errors: Vec::new(),
        warnings: Vec::new(),
        notes: Vec::new(),
    };
    if shots == 0 {
        p.errors.push("--shots must be at least 1".to_string());
    }
    if let Some(max) = spec.max_shots
        && shots > max
    {
        p.errors.push(format!(
            "{shots} shots is more than {device} takes in one job ({max})"
        ));
    }
    if let Some(q) = spec.qubits
        && circuit.qubits > q
    {
        p.errors.push(format!(
            "the circuit has {} qubits and {device} has {q}",
            circuit.qubits
        ));
    }
    if circuit.qubits == 0 {
        p.errors.push("the circuit has no qubits".to_string());
    }
    if circuit.ops.iter().all(|o| o.info.is_some()) {
        p.errors.push("the circuit has no gates".to_string());
    }
    let lowered = match lower::lower(circuit) {
        Ok(l) => l,
        Err(mut e) => {
            p.errors.append(&mut e);
            return p;
        }
    };
    p.warnings.extend(lowered.warnings.iter().cloned());
    p.measured = lowered.measured.clone();
    p.implicit_measure = lowered.implicit;
    if lowered.implicit {
        p.notes.push(format!(
            "the circuit has no MEASURE: all {} qubits are measured at the end, as a simulator run would sample them",
            lowered.n
        ));
    }
    let merged = lower::merge(&lowered.ops);
    p.before = lower::count(&merged, false);
    if !p.errors.is_empty() {
        return p;
    }
    match provider {
        Provider::Ibm => {
            let graph = match (&spec.edges, spec.qubits) {
                (Some(e), Some(n)) => Graph::new(n, e),
                (None, Some(n)) => {
                    p.notes.push(format!(
                        "{device}'s connectivity is not known offline: qubits are placed as if every pair were coupled. Run `cliq devices ibm:{device}` once (with credentials) to save it, and the check and routing will use the real map"
                    ));
                    lower::all_to_all(n.min(1024))
                }
                _ => {
                    p.notes.push(format!(
                        "nothing is known about {device} offline: placement and connectivity are not checked"
                    ));
                    lower::all_to_all(lowered.n.max(2))
                }
            };
            if spec.origin == Origin::Catalog && spec.edges.is_some() {
                p.notes.push(format!(
                    "the coupling map of {device} is the copy bundled with CLIQ (from Qiskit's fake backends, {}); `cliq devices ibm:{device}` saves the current one",
                    super::ibm_maps::SNAPSHOT
                ));
            }
            // a `MAP` for this very chip is the layout, unless `--layout` says otherwise
            let mapped = if explicit_layout.is_none() && spec.edges.is_some() {
                match super::route::layout_for(circuit, device) {
                    Ok(at) => at,
                    Err(e) => {
                        p.errors.push(e);
                        return p;
                    }
                }
            } else {
                None
            };
            if mapped.is_some() {
                p.notes
                    .push("the qubits start where the circuit's MAP line puts them".to_string());
            }
            let explicit_layout = mapped.as_deref().or(explicit_layout);
            // with no real coupling map, qubit i stays on qubit i
            let identity: Vec<usize> = (0..lowered.n).collect();
            let offline_identity =
                explicit_layout.is_none() && spec.edges.is_none() && graph.n >= lowered.n;
            let explicit_layout = if offline_identity {
                Some(&identity[..])
            } else {
                explicit_layout
            };
            match lower::place_with(
                &merged,
                lowered.n,
                &graph,
                explicit_layout,
                minimize,
                spec.cz,
            ) {
                Ok((placed, pl)) => {
                    p.swaps = pl.swaps;
                    p.placement = if mapped.is_some() {
                        "the MAP line of the circuit".to_string()
                    } else if offline_identity {
                        "qubit i on physical qubit i; connectivity unknown offline".to_string()
                    } else {
                        pl.how.to_string()
                    };
                    p.layout = pl
                        .layout
                        .iter()
                        .enumerate()
                        .filter(|(_, q)| **q != usize::MAX)
                        .map(|(l, &q)| (l, q))
                        .collect();
                    let native = if spec.cz {
                        lower::cx_to_cz(&placed)
                    } else {
                        placed
                    };
                    let native = lower::merge(&native);
                    p.after = lower::count(&native, true);
                    let bits = lowered.measured.len();
                    p.qasm = lower::write_qasm(&native, &Target::Physical, Dialect::Std, bits);
                    if pl.swaps > 0 {
                        p.warnings.push(format!(
                            "the circuit's two-qubit gates do not fit {device}'s coupling map: {} SWAPs (3 CNOTs each, one less where it cancels a CNOT) were added. For deep circuits, compare with --to-qasm and Qiskit's transpiler",
                            pl.swaps
                        ));
                    }
                }
                Err(e) => p.errors.push(e),
            }
            let has = |g: &str| spec.basis.iter().any(|b| b == g);
            if has("ecr") && !has("cz") && !has("cx") {
                p.errors.push(format!(
                    "{device}'s two-qubit gate is ECR, which CLIQ does not write: it can place the circuit and count its SWAPs, not run it there (the Heron chips, such as ibm_fez and ibm_torino, work)"
                ));
            }
        }
        Provider::Ionq | Provider::Braket => {
            let dialect = if provider == Provider::Braket {
                Dialect::Braket
            } else {
                Dialect::Std
            };
            // Braket reports bits by qubit number, so measure in qubit order there
            let ops: Vec<HOp> = if provider == Provider::Braket {
                let mut m: Vec<HOp> = merged
                    .iter()
                    .filter(|o| !matches!(o, HOp::Measure(..)))
                    .cloned()
                    .collect();
                let mut ms: Vec<usize> = lowered.measured.clone();
                ms.sort_unstable();
                for q in ms {
                    m.push(HOp::Measure(q, 0));
                }
                m
            } else {
                merged.clone()
            };
            if provider == Provider::Braket {
                p.measured.sort_unstable();
            }
            p.after = lower::count(&ops, false);
            p.qasm = lower::write_qasm(
                &ops,
                &Target::Logical { n: lowered.n },
                dialect,
                lowered.measured.len(),
            );
            p.placement =
                "logical qubits (the provider compiles and routes for the device)".to_string();
        }
    }
    p
}

impl Prepared {
    pub fn ok(&self) -> bool {
        self.errors.is_empty()
    }

    /// The request that would be sent: method, URL and body (nothing secret in any of them).
    pub fn request(&self, name: &str) -> (String, String, String) {
        match self.provider {
            Provider::Ibm => ibm::payload(&self.device, &self.qasm, self.shots),
            Provider::Ionq => ionq::payload(&self.device, &self.qasm, self.shots, name),
            Provider::Braket => {
                let arn = braket::expand(&self.device);
                let bucket = config::value(Provider::Braket, "s3_bucket")
                    .unwrap_or_else(|| "<your-braket-bucket>".to_string());
                braket::payload(&arn, &self.qasm, self.shots, &bucket, "<client-token>")
            }
        }
    }
}
