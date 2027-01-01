//! The hardware commands: `cliq run`, `devices`, `job`, `jobs`, `login`, `logout`, `preflight`.
//!
//! Nothing is sent to a provider except by `run` (and not at all with `--dry-run`), and `run`
//! asks first: at a terminal it shows the estimate and waits for `y`, and without a terminal it
//! refuses unless `--yes` is given.

use std::ffi::OsString;
use std::io::Write as _;
use std::process::ExitCode;
use std::time::{Duration, Instant};

use super::super::calibration;
use super::super::json::Json;
use super::super::route::{self, Minimize};
use super::super::{BOLD, CYAN, GREEN, RED, RESET, WHITE, YELLOW};
use super::config::{self, Entry, Provider};
use super::io::{self, eprint, eprintln, print, println};
use super::lower::Counts;
use super::{
    HwResult, JobState, Origin, Prepared, braket, find_spec, fmt_duration, ibm, ionq, parse_device,
    prepare_with, price,
};

/// Colour only at a terminal, never in captured output.
fn use_color() -> bool {
    !io::capturing() && super::super::draw::color()
}

pub(crate) fn paint(color: &str, text: &str) -> String {
    if use_color() {
        format!("{color}{text}{RESET}")
    } else {
        text.to_string()
    }
}

fn eprint_line(text: &str) {
    eprintln!("{text}");
}

pub(crate) fn error(msg: &str) -> ExitCode {
    let msg = config::redact(msg);
    let msg = crate::native::limits::visible(&msg);
    eprint_line(&paint(RED, &format!("Error: {msg}")));
    ExitCode::from(1)
}

const COMMANDS: [&str; 13] = [
    "run",
    "devices",
    "job",
    "jobs",
    "login",
    "logout",
    "preflight",
    "hardware",
    "tokens",
    "stats",
    "estimate",
    "explain",
    "doctor",
];

/// Whether the command line is a hardware command.
pub fn wanted(args: &[OsString]) -> bool {
    let first = args.first().map(|a| a.to_string_lossy().into_owned());
    if let Some(f) = &first
        && COMMANDS.contains(&f.as_str())
    {
        return true;
    }
    args.iter().enumerate().any(|(i, a)| {
        let s = a.to_string_lossy();
        s == "--device"
            || s.starts_with("--device=")
            || (s == "--backend"
                && args
                    .get(i + 1)
                    .is_some_and(|v| v.to_string_lossy().starts_with("hardware:")))
            || s.starts_with("--backend=hardware:")
    })
}

pub const USAGE: &str = "\
Hardware commands:
  cliq run FILE --device ibm:ibm_fez        run a circuit on IBM Quantum
  cliq run FILE --device ionq:qpu.forte-1   ... on IonQ
  cliq run FILE --device braket:sv1         ... on Amazon Braket (a name or a device ARN)
  cliq FILE --backend hardware:ibm:ibm_fez  the same, spelled as a backend
      --shots N        shots (default 1000)
      --dry-run        check the circuit and show what would be sent; no network, no
                       credentials, nothing submitted
      --yes            do not ask before submitting (needed without a terminal)
      --no-wait        submit, print the job id and stop
      --timeout SECS   stop waiting after this long (default 3600; the job keeps running)
      --layout LIST    IBM: physical qubit for each circuit qubit, for example 5,6,7
      --minimize M     IBM: what the router keeps small: swaps (default) or depth
      --online         with --dry-run: fetch the device's real facts (needs credentials)
      --json           print the result as JSON, in the simulator's format
  cliq preflight FILE --device D            the same as run --dry-run
  cliq devices [PROVIDER | PROVIDER:DEVICE] [--json]
                                            list devices, or show one device's facts
  cliq job status|results|wait|cancel ID    ID is provider:id, as `cliq run` printed it, or `last`
  cliq jobs                                 jobs submitted from this computer
  cliq login PROVIDER [--stdin]             save credentials (never printed or logged)
  cliq logout PROVIDER                      forget them

Credentials come from the environment or `cliq login`: IBM_QUANTUM: IQP_API_TOKEN, CLIQ_IBM_CRN;
IonQ: IONQ_API_KEY; Braket: AWS_ACCESS_KEY_ID, AWS_SECRET_ACCESS_KEY, CLIQ_BRAKET_S3_BUCKET.
";

/// What the command line asked for.
#[derive(Default, Clone)]
pub(crate) struct Opts {
    pub file: Option<String>,
    pub device: Option<String>,
    pub shots: Option<u64>,
    pub dry_run: bool,
    pub yes: bool,
    pub no_wait: bool,
    pub timeout: Option<u64>,
    pub layout: Option<Vec<usize>>,
    pub minimize: Option<Minimize>,
    pub online: bool,
    pub json: bool,
    pub qasm: bool,
    pub full: bool,
    pub stdin: bool,
    pub sim: bool,
    pub rest: Vec<String>,
}

pub(crate) fn parse_opts(args: &[String]) -> Result<Opts, String> {
    let mut o = Opts::default();
    let mut it = args.iter().cloned();
    while let Some(a) = it.next() {
        let (key, inline) = match a.split_once('=') {
            Some((k, v)) if k.starts_with("--") => (k.to_string(), Some(v.to_string())),
            _ => (a.clone(), None),
        };
        let mut value = |what: &str| -> Result<String, String> {
            inline
                .clone()
                .or_else(|| it.next())
                .ok_or_else(|| format!("{key} needs {what}"))
        };
        match key.as_str() {
            "--device" => o.device = Some(value("a device, for example ibm:ibm_fez")?),
            "--backend" => {
                let v = value("hardware:PROVIDER:DEVICE")?;
                match v.strip_prefix("hardware:") {
                    Some(rest) => o.device = Some(rest.to_string()),
                    None => {
                        return Err(format!(
                            "--backend {v} is not a hardware backend (hardware:ibm:ibm_fez)"
                        ));
                    }
                }
            }
            "--shots" => {
                let v = value("a number")?;
                o.shots =
                    Some(v.parse().ok().filter(|&n: &u64| n > 0).ok_or_else(|| {
                        format!("--shots needs a positive whole number, not '{v}'")
                    })?);
            }
            "--timeout" => {
                let v = value("a number of seconds")?;
                o.timeout = Some(v.parse().map_err(|_| {
                    format!("--timeout needs a whole number of seconds, not '{v}'")
                })?);
            }
            "--layout" => {
                let v = value("physical qubits, for example 5,6,7")?;
                let l: Option<Vec<usize>> = v.split(',').map(|t| t.trim().parse().ok()).collect();
                o.layout = Some(l.filter(|l| !l.is_empty()).ok_or_else(|| {
                    format!("--layout needs physical qubit numbers separated by commas, not '{v}'")
                })?);
            }
            "--minimize" => o.minimize = Some(Minimize::parse(&value("swaps or depth")?)?),
            "--dry-run" => o.dry_run = true,
            "--yes" | "-y" => o.yes = true,
            "--no-wait" => o.no_wait = true,
            "--online" => o.online = true,
            "--json" => o.json = true,
            "--qasm" => o.qasm = true,
            "--full" => o.full = true,
            "--stdin" => o.stdin = true,
            "--sim-only" => o.sim = true,
            k if k.starts_with('-') && k.len() > 1 => {
                return Err(format!("Unknown option '{a}' (see cliq --help)"));
            }
            _ => {
                if o.file.is_none() {
                    o.file = Some(a.clone());
                }
                o.rest.push(a);
            }
        }
    }
    Ok(o)
}

/// Reads a circuit file (CLIQ or OpenQASM) into a parsed circuit.
pub(crate) fn load(file: &str, qasm: bool) -> Result<(super::super::Circuit, Vec<String>), String> {
    let path = std::path::Path::new(file);
    if !path.exists() {
        return Err(format!("File not found: {file}"));
    }
    let bytes = std::fs::read(path).map_err(|e| format!("Error reading circuit file: {e}"))?;
    let text = String::from_utf8_lossy(&bytes).into_owned();
    let qasm = qasm || file.to_ascii_lowercase().ends_with(".qasm");
    let src = super::super::Source::new(text, qasm)?;
    let _folder = route::Folder::of(path);
    let _files = super::super::noise::Files::beside(path).enter();
    // hardware circuits may be wider than the 24 qubits the simulator holds
    super::super::WIDE.with(|w| w.set(true));
    let parsed = super::super::api::parse_source(&src);
    super::super::WIDE.with(|w| w.set(false));
    parsed
}

/// Output piped into `head` closes early; end quietly instead of printing a panic.
fn quiet_broken_pipe() {
    let default = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let text = info.to_string();
        if text.contains("Broken pipe") {
            std::process::exit(0);
        }
        default(info);
    }));
}

pub fn run(args: &[OsString]) -> ExitCode {
    if !io::capturing() {
        quiet_broken_pipe();
    }
    let mut a: Vec<String> = args
        .iter()
        .map(|a| a.to_string_lossy().into_owned())
        .collect();
    if a.first().is_some_and(|f| f == "hardware") {
        a.remove(0);
        if a.is_empty() {
            print!("{USAGE}\n{}", super::inspect::USAGE);
            return ExitCode::SUCCESS;
        }
    }
    if a.iter().any(|x| x == "--help" || x == "-h")
        && a.first().is_some_and(|f| !f.starts_with('-'))
    {
        if a.first()
            .is_some_and(|f| super::inspect::COMMANDS.contains(&f.as_str()))
        {
            print!("{}", super::inspect::USAGE);
        } else {
            print!("{USAGE}");
        }
        return ExitCode::SUCCESS;
    }
    let sub = a
        .first()
        .filter(|f| COMMANDS.contains(&f.as_str()))
        .cloned();
    match sub.as_deref() {
        Some("devices") => devices(&a[1..]),
        Some("job") => job(&a[1..]),
        Some("jobs") => jobs(&a[1..]),
        Some("login") => login(&a[1..]),
        Some("logout") => logout(&a[1..]),
        Some("preflight") => run_flow(&a[1..], true),
        Some(s) if super::inspect::COMMANDS.contains(&s) => super::inspect::run(s, &a[1..]),
        Some("run") => run_flow(&a[1..], false),
        _ => run_flow(&a, false),
    }
}

// ---- run ----------------------------------------------------------------------------------------------

fn counts_line(c: &Counts) -> String {
    format!(
        "{} gates ({} one-qubit, {} two-qubit), depth {}",
        c.one + c.two,
        c.one,
        c.two,
        c.depth
    )
}

fn job_name(file: &str) -> String {
    let base = std::path::Path::new(file)
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    format!("cliq: {base}")
}

fn request_json(p: &Prepared, name: &str) -> Json {
    let (m, url, body) = p.request(name);
    Json::obj([
        ("method", Json::s(m)),
        ("url", Json::s(url)),
        (
            "authentication",
            Json::s("added at submit time from your credentials; never shown"),
        ),
        ("body", Json::parse(&body).unwrap_or(Json::Null)),
    ])
}

fn estimate_for(p: &Prepared, online: bool) -> price::Estimate {
    let mut e = price::offline(p.provider, &p.device, p.shots, &p.after);
    if online && config::missing(p.provider).is_empty() {
        enrich(p, &mut e);
    }
    e
}

/// Replaces the built-in figures with the provider's own where its API gives them (IonQ's job
/// estimate, IBM's queue length). A failed call leaves the estimate as it was.
pub(crate) fn enrich(p: &Prepared, e: &mut price::Estimate) {
    match p.provider {
        Provider::Ionq => {
            if let Ok((cost, unit, run, queue)) =
                ionq::estimate(&p.device, p.qubits, p.shots, p.after.one, p.after.two)
            {
                e.run_s = run;
                e.queue_s = Some(queue);
                e.live = true;
                if unit.to_ascii_lowercase().contains("usd") || unit.is_empty() {
                    e.cost_usd = Some(cost);
                    e.basis =
                        "IonQ's own estimate for your account (API: jobs/estimate)".to_string();
                } else {
                    e.cost_usd = None;
                    e.basis = format!("IonQ's own estimate for your account: {cost} {unit}");
                }
            }
        }
        Provider::Ibm => {
            if let Ok(n) = ibm::queue_length(&p.device) {
                e.basis.push_str(&format!(
                    "; {n} jobs are queued on the device now (IBM does not predict the wait)"
                ));
                e.live = true;
            }
        }
        Provider::Braket => {}
    }
}

fn print_report(p: &Prepared, est: &price::Estimate, file: &str, dry: bool, full: bool) {
    let title = format!(
        "{} {} -> {} ({})",
        if dry { "Dry run:" } else { "Run:" },
        file,
        p.device,
        p.provider.title()
    );
    println!("{}", paint(CYAN, &title));
    println!("  device facts: {}", p.spec.origin_text());
    if let Some(q) = p.spec.qubits {
        let basis = if p.spec.basis.is_empty() {
            String::new()
        } else {
            format!(", native gates {}", p.spec.basis.join(" "))
        };
        println!("  device:       {q} qubits{basis}");
    }
    println!();
    println!("{}", paint(BOLD, "Checks"));
    if p.errors.is_empty() {
        println!(
            "  {} the circuit can run on this device",
            paint(GREEN, "ok")
        );
    }
    for e in &p.errors {
        println!("  {} {e}", paint(RED, "error"));
    }
    for w in &p.warnings {
        println!("  {} {w}", paint(YELLOW, "warning"));
    }
    for n in &p.notes {
        println!("  note: {n}");
    }
    if !p.ok() {
        println!();
        println!("Nothing was sent.");
        return;
    }
    println!();
    println!("{}", paint(BOLD, "Circuit"));
    println!("  as written:  {}", counts_line(&p.before));
    println!(
        "  as sent:     {}{}",
        counts_line(&p.after),
        if p.swaps > 0 {
            format!(", {} swaps added", p.swaps)
        } else {
            String::new()
        }
    );
    println!(
        "  qubits:      {} used, {} measured ({})",
        p.qubits,
        p.measured.len(),
        p.placement
    );
    if !p.layout.is_empty() && p.provider == Provider::Ibm {
        let l: Vec<String> = p.layout.iter().map(|(l, q)| format!("q{l}->{q}")).collect();
        println!("  layout:      {}", l.join(" "));
    }
    println!("  shots:       {}", p.shots);
    println!();
    println!("{}", paint(BOLD, "Estimate (an estimate, not a quote)"));
    println!("  {}", est.line());
    println!(
        "  basis: {} (rates as of {})",
        est.basis,
        price::RATES_AS_OF
    );
    if dry {
        let (m, url, body) = p.request("cliq");
        println!();
        println!("{}", paint(BOLD, "What would be sent"));
        println!("  {m} {url}");
        println!("  authentication: added at submit time from your credentials (never shown)");
        let shown: String = if full || body.len() <= 600 {
            body
        } else {
            format!(
                "{}... ({} bytes)",
                &body[..body.char_indices().take(600).last().map_or(0, |(i, _)| i)],
                body.len()
            )
        };
        println!("  body: {shown}");
        println!();
        println!("{}", paint(BOLD, "Program"));
        for l in p.qasm.lines() {
            println!("  {l}");
        }
        println!();
        println!("Nothing was sent. Run without --dry-run to submit.");
    }
}

fn dry_json(p: &Prepared, est: &price::Estimate, file: &str) -> Json {
    let strs = |v: &[String]| Json::Arr(v.iter().map(|s| Json::s(s.clone())).collect());
    Json::obj([
        ("dry_run", Json::Bool(true)),
        ("valid", Json::Bool(p.ok())),
        ("provider", Json::s(p.provider.id())),
        ("device", Json::s(p.device.clone())),
        ("file", Json::s(file)),
        ("shots", Json::Num(p.shots as f64)),
        ("device_facts", Json::s(p.spec.origin_text())),
        ("errors", strs(&p.errors)),
        ("warnings", strs(&p.warnings)),
        ("notes", strs(&p.notes)),
        (
            "circuit",
            Json::obj([
                ("qubits", Json::n(p.qubits)),
                (
                    "measured",
                    Json::Arr(p.measured.iter().map(|&q| Json::n(q)).collect()),
                ),
                ("gates_as_written", Json::n(p.before.one + p.before.two)),
                ("gates_as_sent", Json::n(p.after.one + p.after.two)),
                ("two_qubit_gates_as_sent", Json::n(p.after.two)),
                ("depth_as_sent", Json::n(p.after.depth)),
                ("swaps_added", Json::n(p.swaps)),
                ("placement", Json::s(p.placement.clone())),
            ]),
        ),
        (
            "estimate",
            Json::obj([
                ("label", Json::s("estimate, not a quote")),
                ("run_seconds", Json::Num(est.run_s)),
                ("queue_seconds", est.queue_s.map_or(Json::Null, Json::Num)),
                ("cost_usd", est.cost_usd.map_or(Json::Null, Json::Num)),
                ("basis", Json::s(est.basis.clone())),
                ("rates_as_of", Json::s(price::RATES_AS_OF)),
            ]),
        ),
        ("request", request_json(p, "cliq")),
        ("qasm", Json::s(p.qasm.clone())),
        ("sent", Json::Bool(false)),
    ])
}

fn confirm(question: &str) -> bool {
    eprint!("{question} [y/N] ");
    let _ = std::io::stderr().flush();
    let mut line = String::new();
    if std::io::stdin().read_line(&mut line).is_err() {
        return false;
    }
    matches!(line.trim().to_ascii_lowercase().as_str(), "y" | "yes")
}

fn run_flow(args: &[String], force_dry: bool) -> ExitCode {
    let o = match parse_opts(args) {
        Ok(o) => o,
        Err(e) => return error(&e),
    };
    let dry = o.dry_run || force_dry;
    let Some(file) = o.file.clone() else {
        return error(
            "give a circuit file: cliq run FILE --device ibm:ibm_fez (see cliq hardware)",
        );
    };
    let device_text = o
        .device
        .clone()
        .or_else(|| std::env::var("CLIQ_DEVICE").ok().filter(|d| !d.is_empty()));
    let Some(device_text) = device_text else {
        return error(
            "name a device: --device ibm:ibm_fez, ionq:simulator or braket:sv1 (list them with: cliq devices), or set CLIQ_DEVICE",
        );
    };
    let (provider, device) = match parse_device(&device_text) {
        Ok(d) => d,
        Err(e) => return error(&e),
    };
    let device = if provider == Provider::Braket {
        braket::expand(&device)
    } else {
        device
    };
    let (circuit, warnings) = match load(&file, o.qasm) {
        Ok(c) => c,
        Err(e) => return error(&e),
    };
    for w in &warnings {
        eprint_line(&paint(YELLOW, w));
    }
    let shots = o.shots.unwrap_or(1000);
    // a dry run touches no network unless --online is given
    let network = !dry || o.online;
    if o.online && config::missing(provider).is_empty() {
        // fine
    } else if o.online {
        return error(&super::missing_message(provider));
    }
    let spec = find_spec(provider, &device, network);
    let p = prepare_with(
        &circuit,
        provider,
        &device,
        &spec,
        shots,
        o.layout.as_deref(),
        o.minimize.unwrap_or_else(route::screen_minimize),
    );
    let est = estimate_for(&p, network);
    if dry {
        if o.json {
            println!("{}", dry_json(&p, &est, &file).to_string_compact());
        } else {
            print_report(&p, &est, &file, true, o.full);
        }
        return if p.ok() {
            ExitCode::SUCCESS
        } else {
            ExitCode::from(1)
        };
    }
    // ---- a real submission
    if !p.ok() {
        for e in &p.errors {
            eprint_line(&paint(RED, &format!("Error: {e}")));
        }
        eprint_line("Nothing was sent. (cliq preflight shows the full report.)");
        return ExitCode::from(1);
    }
    if !config::missing(provider).is_empty() {
        return error(&super::missing_message(provider));
    }
    if o.json {
        eprint_line(&format!(
            "Submitting {file} to {device} ({}): {}",
            provider.title(),
            est.line()
        ));
    } else {
        print_report(&p, &est, &file, false, false);
    }
    for w in &p.warnings {
        if o.json {
            eprint_line(&paint(YELLOW, &format!("warning: {w}")));
        }
    }
    let free_sim = provider == Provider::Ionq && device.starts_with("simulator");
    if !o.yes && (!free_sim || io::capturing()) {
        if !io::stdin_is_terminal() {
            return error(
                "refusing to submit without confirmation: this is not a terminal, so add --yes (use --dry-run to see what would be sent)",
            );
        }
        let q = format!(
            "Submit this job to {device} now? It {}.",
            match est.cost_usd {
                Some(c) => format!("may cost about {}", price::dollars(c)),
                None => "may be billed (the price is unknown)".to_string(),
            }
        );
        if !confirm(&q) {
            eprint_line("Not submitted.");
            return ExitCode::from(1);
        }
    }
    let name = job_name(&file);
    let id = match provider {
        Provider::Ibm => ibm::submit(&device, &p.qasm, shots),
        Provider::Ionq => ionq::submit(&device, &p.qasm, shots, &name),
        Provider::Braket => braket::submit(&device, &p.qasm, shots),
    };
    let id = match id {
        Ok(id) => id,
        Err(e) => return error(&format!("the job was not accepted: {e}")),
    };
    let full_id = format!("{}:{id}", provider.id());
    config::record(&Entry {
        id: full_id.clone(),
        device: device.clone(),
        shots,
        submitted: config::now(),
        file: file.clone(),
        measured: p.measured.clone(),
        qubits: p.qubits,
    });
    eprint_line(&paint(GREEN, &format!("Submitted: {full_id}")));
    eprint_line(&format!(
        "  cliq job status {full_id}   cliq job results {full_id}   cliq job cancel {full_id}   (also: cliq job status last)"
    ));
    if o.no_wait {
        if o.json {
            println!(
                "{}",
                Json::obj([
                    ("submitted", Json::Bool(true)),
                    ("job_id", Json::s(full_id)),
                    ("device", Json::s(device))
                ])
                .to_string_compact()
            );
        }
        return ExitCode::SUCCESS;
    }
    eprint_line(
        "Waiting for the result. Ctrl-C stops waiting; the job keeps running and can be fetched later.",
    );
    let meta = Meta {
        provider,
        device,
        id: full_id.clone(),
        qubits: p.qubits,
        measured: p.measured.clone(),
        shots,
    };
    match wait(&meta, o.timeout.unwrap_or(3600)) {
        Ok(()) => fetch_and_print(&meta, o.json),
        Err(e) => {
            eprint_line(&paint(RED, &format!("Error: {}", config::redact(&e))));
            ExitCode::from(1)
        }
    }
}

struct Meta {
    provider: Provider,
    device: String,
    id: String,
    qubits: usize,
    measured: Vec<usize>,
    shots: u64,
}

fn raw_id(full: &str) -> &str {
    full.split_once(':').map_or(full, |(_, r)| r)
}

fn poll_interval(attempt: u32) -> Duration {
    if let Some(ms) = std::env::var("CLIQ_POLL_MS")
        .ok()
        .and_then(|v| v.parse::<u64>().ok())
    {
        return Duration::from_millis(ms);
    }
    Duration::from_millis((2000.0 * 1.4f64.powi(attempt as i32)).min(15_000.0) as u64)
}

fn status_of(provider: Provider, id: &str) -> Result<super::Status, String> {
    match provider {
        Provider::Ibm => ibm::status(id),
        Provider::Ionq => ionq::status(id),
        Provider::Braket => braket::status(id),
    }
}

/// Polls until the job ends. Prints progress to stderr: a line each time the state changes, and
/// a ticking line at a terminal.
fn wait(m: &Meta, timeout_s: u64) -> Result<(), String> {
    let start = Instant::now();
    let tty = io::stderr_is_terminal();
    let mut last = String::new();
    let mut attempt = 0u32;
    let mut errors = 0;
    loop {
        match status_of(m.provider, raw_id(&m.id)) {
            Ok(s) => {
                errors = 0;
                let line = format!(
                    "{}{}",
                    s.state.word(),
                    if s.detail.is_empty() {
                        String::new()
                    } else {
                        format!(" ({})", s.detail)
                    }
                );
                let elapsed = fmt_duration(start.elapsed().as_secs_f64());
                if tty {
                    eprint!("\r  [{elapsed}] {line}          ");
                    let _ = std::io::stderr().flush();
                } else if line != last {
                    eprint_line(&format!("  [{elapsed}] {line}"));
                }
                last = line;
                match s.state {
                    JobState::Done => {
                        if tty {
                            eprintln!();
                        }
                        return Ok(());
                    }
                    JobState::Failed(why) => {
                        if tty {
                            eprintln!();
                        }
                        return Err(format!("the job failed: {why}"));
                    }
                    JobState::Cancelled => {
                        if tty {
                            eprintln!();
                        }
                        return Err("the job was cancelled".to_string());
                    }
                    _ => {}
                }
            }
            Err(e) => {
                errors += 1;
                if errors >= 3 {
                    return Err(format!(
                        "{e} (the job is still on its way: cliq job status {})",
                        m.id
                    ));
                }
            }
        }
        if start.elapsed().as_secs() >= timeout_s {
            if tty {
                eprintln!();
            }
            return Err(format!(
                "stopped waiting after {timeout_s} s; the job is not cancelled: cliq job wait {id}  or  cliq job results {id}",
                id = m.id
            ));
        }
        std::thread::sleep(poll_interval(attempt));
        attempt += 1;
    }
}

fn fetch(m: &Meta) -> Result<HwResult, String> {
    let id = raw_id(&m.id);
    match m.provider {
        Provider::Ibm => ibm::results(id, &m.measured),
        Provider::Ionq => ionq::results(id, &m.measured, m.qubits, m.shots),
        Provider::Braket => braket::results(id, &m.measured),
    }
}

fn fetch_and_print(m: &Meta, json: bool) -> ExitCode {
    match fetch(m) {
        Ok(r) => {
            print_result(m, &r, json);
            ExitCode::SUCCESS
        }
        Err(e) => error(&e),
    }
}

/// The result in the simulator's formats: the `run <shots>` table, or `--json`.
fn print_result(m: &Meta, r: &HwResult, json: bool) {
    let mut rows = r.counts.clone();
    rows.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    let total: u64 = rows.iter().map(|x| x.1).sum::<u64>().max(1);
    if json {
        let mut by_key = r.counts.clone();
        by_key.sort_by(|a, b| a.0.cmp(&b.0));
        let counts = Json::Obj(
            by_key
                .iter()
                .map(|(k, v)| (k.clone(), Json::Num(*v as f64)))
                .collect(),
        );
        let mut marginal: Vec<Json> = Vec::new();
        for q in 0..m.qubits {
            match m.measured.iter().position(|&x| x == q) {
                Some(bit) => {
                    let (mut z, mut o) = (0u64, 0u64);
                    for (k, v) in &r.counts {
                        if k.as_bytes().get(bit) == Some(&b'1') {
                            o += v;
                        } else {
                            z += v;
                        }
                    }
                    marginal.push(Json::Arr(vec![Json::Num(z as f64), Json::Num(o as f64)]));
                }
                None => marginal.push(Json::Null),
            }
        }
        let j = Json::obj([
            ("cliq_version", Json::s(env!("CARGO_PKG_VERSION"))),
            ("qubits", Json::n(m.qubits)),
            ("bit_order", Json::s("q0_leftmost")),
            ("shots", Json::Num(r.shots as f64)),
            ("counts", counts),
            ("marginal_counts", Json::Arr(marginal)),
            (
                "hardware",
                Json::obj([
                    ("provider", Json::s(m.provider.id())),
                    ("device", Json::s(m.device.clone())),
                    ("job_id", Json::s(m.id.clone())),
                    (
                        "measured_qubits",
                        Json::Arr(m.measured.iter().map(|&q| Json::n(q)).collect()),
                    ),
                    ("counts_derived_from_probabilities", Json::Bool(r.approx)),
                ]),
            ),
        ]);
        println!("{}", j.to_string_compact());
        return;
    }
    let pad_r = |s: &str, w: usize| format!("{s:<w$}");
    let pad_l = |s: &str, w: usize| format!("{s:>w$}");
    println!(
        "{}{}",
        paint(CYAN, "Hardware: "),
        format!("{} on {} (job {})", m.provider.title(), m.device, m.id)
    );
    println!("{}{}", paint(CYAN, "Shots: "), r.shots);
    println!("{}{}", paint(CYAN, "Qubits: "), m.qubits);
    println!("{}", paint(CYAN, "Results:"));
    let w = m.measured.len().max(9);
    println!(
        "  {}  {}  {}",
        pad_r(
            &paint(BOLD, "bitstring"),
            w + if use_color() { 8 } else { 0 }
        ),
        pad_l("count", 10),
        pad_l("probability", 12)
    );
    println!(
        "  {}  {}  {}",
        "-".repeat(w),
        "-".repeat(10),
        "-".repeat(12)
    );
    for (k, v) in &rows {
        println!(
            "  {}  {}  {:>12.6}",
            pad_r(&paint(WHITE, k), w + if use_color() { 9 } else { 0 }),
            pad_l(&v.to_string(), 10),
            *v as f64 / total as f64
        );
    }
    if r.approx {
        println!(
            "{}",
            paint(
                YELLOW,
                "Note: IonQ returns probabilities, so these counts are the probabilities times the shots."
            )
        );
    }
}

// ---- job / jobs ---------------------------------------------------------------------------------------

fn resolve_job(text: &str) -> Result<(Provider, String, Option<Entry>), String> {
    let hist = config::history();
    let entry = if text == "last" {
        hist.last()
            .cloned()
            .ok_or("no jobs have been submitted from this computer yet")?
    } else if let Some(e) = hist
        .iter()
        .rev()
        .find(|e| e.id == text || raw_id(&e.id) == text)
    {
        e.clone()
    } else {
        let (p, rest) = text
            .split_once(':')
            .ok_or_else(|| format!("'{text}' is not a job id: write it as provider:id (ibm:..., ionq:..., braket:arn:...), as `cliq run` printed it"))?;
        let provider =
            Provider::parse(p).ok_or_else(|| format!("unknown provider '{p}' in the job id"))?;
        return Ok((provider, rest.to_string(), None));
    };
    let (p, rest) = entry
        .id
        .split_once(':')
        .ok_or("the saved job id has no provider")?;
    let provider = Provider::parse(p).ok_or("the saved job id has an unknown provider")?;
    Ok((provider, rest.to_string(), Some(entry)))
}

fn job(args: &[String]) -> ExitCode {
    let o = match parse_opts(args) {
        Ok(o) => o,
        Err(e) => return error(&e),
    };
    let (Some(action), Some(idtext)) = (o.rest.first().cloned(), o.rest.get(1).cloned()) else {
        return error(
            "usage: cliq job status|results|wait|cancel ID   (ID is provider:id, or `last`)",
        );
    };
    let (provider, id, entry) = match resolve_job(&idtext) {
        Ok(x) => x,
        Err(e) => return error(&e),
    };
    if !config::missing(provider).is_empty() {
        return error(&super::missing_message(provider));
    }
    let full = format!("{}:{id}", provider.id());
    let meta = Meta {
        provider,
        device: entry.as_ref().map(|e| e.device.clone()).unwrap_or_default(),
        id: full.clone(),
        qubits: entry.as_ref().map_or(0, |e| e.qubits),
        measured: entry
            .as_ref()
            .map(|e| e.measured.clone())
            .unwrap_or_default(),
        shots: entry.as_ref().map_or(0, |e| e.shots),
    };
    match action.as_str() {
        "status" => match status_of(provider, &id) {
            Ok(s) => {
                if o.json {
                    println!(
                        "{}",
                        Json::obj([
                            ("job_id", Json::s(full)),
                            ("state", Json::s(s.state.word())),
                            (
                                "reason",
                                match &s.state {
                                    JobState::Failed(w) => Json::s(w.clone()),
                                    _ => Json::Null,
                                }
                            ),
                            ("detail", Json::s(s.detail.clone())),
                            ("device", Json::s(s.device.clone())),
                        ])
                        .to_string_compact()
                    );
                } else {
                    let why = if let JobState::Failed(w) = &s.state {
                        format!(": {w}")
                    } else {
                        String::new()
                    };
                    println!(
                        "{full}  {}{why}{}",
                        s.state.word(),
                        if s.detail.is_empty() {
                            String::new()
                        } else {
                            format!("  ({})", s.detail)
                        }
                    );
                }
                ExitCode::SUCCESS
            }
            Err(e) => error(&e),
        },
        "wait" => match wait(&meta, o.timeout.unwrap_or(3600)) {
            Ok(()) => {
                eprint_line(
                    "completed; fetch it with: cliq job results "
                        .to_string()
                        .as_str(),
                );
                println!("{full}  completed");
                ExitCode::SUCCESS
            }
            Err(e) => error(&e),
        },
        "results" => {
            let mut meta = meta;
            if entry.is_none() {
                // not submitted from here: read the result without the circuit's own shape
                meta.shots = o.shots.unwrap_or(0);
                if provider == Provider::Ionq && meta.shots == 0 {
                    return error(
                        "this job was not submitted from this computer: add --shots N (the shots it was run with) so IonQ's probabilities can become counts",
                    );
                }
                let bits = o.layout.as_ref().map_or(0, |l| l.len());
                meta.measured = (0..bits).collect();
                meta.qubits = bits;
                if provider != Provider::Braket && bits == 0 {
                    return error(
                        "this job was not submitted from this computer: say how many qubits it measured with --layout 0,1,... (one entry per measured qubit)",
                    );
                }
            }
            match status_of(provider, &id) {
                Ok(s) if s.state != JobState::Done => {
                    return error(&format!(
                        "the job is {}{}; use cliq job wait {full}",
                        s.state.word(),
                        if s.detail.is_empty() {
                            String::new()
                        } else {
                            format!(" ({})", s.detail)
                        }
                    ));
                }
                Err(e) => return error(&e),
                _ => {}
            }
            fetch_and_print(&meta, o.json)
        }
        "cancel" => {
            let r = match provider {
                Provider::Ibm => ibm::cancel(&id),
                Provider::Ionq => ionq::cancel(&id),
                Provider::Braket => braket::cancel(&id),
            };
            match r {
                Ok(()) => {
                    println!("cancel requested for {full}");
                    ExitCode::SUCCESS
                }
                Err(e) => error(&e),
            }
        }
        other => error(&format!(
            "unknown job action '{other}': status, results, wait or cancel"
        )),
    }
}

fn jobs(args: &[String]) -> ExitCode {
    let o = match parse_opts(args) {
        Ok(o) => o,
        Err(e) => return error(&e),
    };
    let h = config::history();
    if o.json {
        let arr = Json::Arr(
            h.iter()
                .map(|e| {
                    Json::obj([
                        ("job_id", Json::s(e.id.clone())),
                        ("device", Json::s(e.device.clone())),
                        ("shots", Json::Num(e.shots as f64)),
                        ("submitted", Json::s(config::utc(e.submitted))),
                        ("file", Json::s(e.file.clone())),
                    ])
                })
                .collect(),
        );
        println!("{}", arr.to_string_compact());
        return ExitCode::SUCCESS;
    }
    if h.is_empty() {
        println!("No jobs have been submitted from this computer. (cliq run FILE --device ...)");
        return ExitCode::SUCCESS;
    }
    for e in &h {
        println!(
            "{}  {}  {} shots  {}  {}",
            config::utc(e.submitted),
            e.id,
            e.shots,
            e.device,
            e.file
        );
    }
    ExitCode::SUCCESS
}

// ---- devices ------------------------------------------------------------------------------------------

fn devices(args: &[String]) -> ExitCode {
    let o = match parse_opts(args) {
        Ok(o) => o,
        Err(e) => return error(&e),
    };
    let which = o.rest.first().cloned();
    // one device: its facts
    if let Some(w) = &which
        && w.contains(':')
        && Provider::parse(w.split(':').next().unwrap_or("")).is_some()
        && w.split_once(':').is_some_and(|(_, r)| !r.is_empty())
    {
        return device_detail(w, o.json);
    }
    let providers: Vec<Provider> = match &which {
        Some(w) => match Provider::parse(w) {
            Some(p) => vec![p],
            None => match parse_device(w) {
                Ok((p, _)) => {
                    return device_detail(
                        &format!(
                            "{}:{}",
                            p.id(),
                            parse_device(w).map(|d| d.1).unwrap_or_default()
                        ),
                        o.json,
                    );
                }
                Err(e) => return error(&e),
            },
        },
        None => super::config::ALL.to_vec(),
    };
    let mut all = Vec::new();
    let mut json_rows = Vec::new();
    let mut failed = false;
    for p in providers {
        if !config::missing(p).is_empty() {
            let cat: Vec<_> = super::CATALOG.iter().filter(|c| c.0 == p).collect();
            if !o.json {
                println!(
                    "{}  (not signed in: {})",
                    paint(BOLD, p.title()),
                    super::missing_message(p)
                );
                println!("  built-in list (sizes, may be out of date):");
                for c in cat {
                    println!(
                        "    {}:{}  {} qubits{}",
                        p.id(),
                        c.1,
                        c.2,
                        if c.3 { "  (simulator)" } else { "" }
                    );
                }
                println!();
            }
            continue;
        }
        let r = match p {
            Provider::Ibm => ibm::devices(),
            Provider::Ionq => ionq::devices(),
            Provider::Braket => braket::devices(),
        };
        match r {
            Ok(list) => all.extend(list),
            Err(e) => {
                failed = true;
                eprint_line(&paint(
                    RED,
                    &format!("Error: {}: {}", p.title(), config::redact(&e)),
                ));
            }
        }
    }
    if o.json {
        for d in &all {
            json_rows.push(Json::obj([
                ("provider", Json::s(d.provider.id())),
                ("device", Json::s(d.name.clone())),
                ("status", Json::s(d.status.clone())),
                ("online", Json::Bool(d.online)),
                ("qubits", d.qubits.map_or(Json::Null, Json::n)),
                ("queue", d.queue.map_or(Json::Null, |n| Json::Num(n as f64))),
                ("simulator", Json::Bool(d.simulator)),
                ("note", Json::s(d.note.clone())),
            ]));
        }
        println!("{}", Json::Arr(json_rows).to_string_compact());
    } else {
        let mut cur: Option<Provider> = None;
        for d in &all {
            if cur != Some(d.provider) {
                cur = Some(d.provider);
                println!("{}", paint(BOLD, d.provider.title()));
            }
            println!(
                "  {}:{}  {}{}{}{}{}",
                d.provider.id(),
                d.name,
                if d.online {
                    paint(GREEN, &d.status)
                } else {
                    paint(YELLOW, &d.status)
                },
                d.qubits.map_or(String::new(), |q| format!("  {q} qubits")),
                d.queue.map_or(String::new(), |n| format!("  {n} queued")),
                if d.simulator { "  (simulator)" } else { "" },
                if d.note.trim().is_empty() {
                    String::new()
                } else {
                    format!("  {}", d.note.trim())
                },
            );
        }
        if !all.is_empty() {
            println!();
            println!(
                "Show one device's facts (and save them for offline checks): cliq devices ibm:ibm_fez"
            );
        }
    }
    if failed {
        ExitCode::from(1)
    } else {
        ExitCode::SUCCESS
    }
}

fn device_detail(text: &str, json: bool) -> ExitCode {
    let (provider, name) = match parse_device(text) {
        Ok(d) => d,
        Err(e) => return error(&e),
    };
    let net = config::missing(provider).is_empty();
    let spec = find_spec(provider, &name, net);
    // the numbers behind `NOISE FROM`, kept on this machine only
    let noise = (net && provider == Provider::Ibm && calibration::is_chip_name(&spec.name))
        .then(|| save_noise(&spec.name));
    if let Some(Err(e)) = &noise {
        eprint_line(&paint(
            YELLOW,
            &format!("Noise data of {} was not saved: {e}", spec.name),
        ));
    }
    if !net
        && matches!(
            spec.origin,
            Origin::Cache(_) | Origin::Catalog | Origin::Unknown
        )
    {
        eprint_line(&paint(
            YELLOW,
            &format!(
                "Not signed in to {}: showing {}.",
                provider.title(),
                spec.origin_text()
            ),
        ));
    }
    // JSON has no line for it, and writing a file is never silent
    if json && let Some(Ok((date, path))) = &noise {
        eprint_line(&format!(
            "Noise data of {date}, saved for NOISE FROM {} in {}",
            spec.name,
            path.display()
        ));
    }
    if json {
        println!(
            "{}",
            Json::obj([
                ("provider", Json::s(provider.id())),
                ("device", Json::s(spec.name.clone())),
                ("qubits", spec.qubits.map_or(Json::Null, Json::n)),
                (
                    "basis_gates",
                    Json::Arr(spec.basis.iter().map(|b| Json::s(b.clone())).collect())
                ),
                (
                    "couplings",
                    Json::n(spec.edges.as_ref().map_or(0, |e| e.len()))
                ),
                (
                    "max_shots",
                    spec.max_shots.map_or(Json::Null, |n| Json::Num(n as f64))
                ),
                ("simulator", Json::Bool(spec.simulator)),
                ("facts", Json::s(spec.origin_text())),
            ])
            .to_string_compact()
        );
        return ExitCode::SUCCESS;
    }
    println!("{}:{}", provider.id(), spec.name);
    println!("  facts:      {}", spec.origin_text());
    println!(
        "  qubits:     {}",
        spec.qubits.map_or("unknown".to_string(), |q| q.to_string())
    );
    if !spec.basis.is_empty() {
        println!("  native:     {}", spec.basis.join(" "));
    }
    if let Some(e) = &spec.edges {
        println!("  couplings:  {} directed pairs", e.len());
    }
    if let Some(m) = spec.max_shots {
        println!("  max shots:  {m} per job");
    }
    if matches!(spec.origin, Origin::Live) {
        println!(
            "  saved for offline checks in {}",
            config::dir().join("devices").display()
        );
    }
    if let Some(Ok((date, path))) = &noise {
        println!(
            "  noise data: of {date}, saved for NOISE FROM {} in {}",
            spec.name,
            path.display()
        );
    }
    ExitCode::SUCCESS
}

/// Saves the device's calibration for `NOISE FROM`: the day it was measured and where it is.
fn save_noise(name: &str) -> Result<(String, std::path::PathBuf), String> {
    let json = super::ibm::properties(name)?;
    let source = "your IBM Quantum account (cliq devices)";
    let cal = calibration::Calibration::from_ibm(name, &json, source)?;
    let path = cal.save()?;
    Ok((cal.date, path))
}

// ---- login / logout -----------------------------------------------------------------------------------

fn read_secret(prompt: &str, hide: bool) -> String {
    eprint!("{prompt}");
    let _ = std::io::stderr().flush();
    let hid = hide && io::stdin_is_terminal() && stty(false);
    let mut line = String::new();
    let _ = std::io::stdin().read_line(&mut line);
    if hid {
        stty(true);
        eprintln!();
    }
    line.trim().to_string()
}

#[cfg(unix)]
fn stty(echo: bool) -> bool {
    std::process::Command::new("stty")
        .arg(if echo { "echo" } else { "-echo" })
        .stdin(std::process::Stdio::inherit())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

/// Turns the console's echo on or off; false when standard input is not a console.
#[cfg(windows)]
fn stty(echo: bool) -> bool {
    use std::ffi::c_void;
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetStdHandle(which: u32) -> *mut c_void;
        fn GetConsoleMode(handle: *mut c_void, mode: *mut u32) -> i32;
        fn SetConsoleMode(handle: *mut c_void, mode: u32) -> i32;
    }
    const STD_INPUT_HANDLE: u32 = -10i32 as u32;
    const ENABLE_ECHO_INPUT: u32 = 0x0004;
    // SAFETY: plain Win32 calls; `mode` outlives the call that writes it, and a handle that is
    // not a console makes them return 0.
    unsafe {
        let handle = GetStdHandle(STD_INPUT_HANDLE);
        let mut mode = 0;
        if GetConsoleMode(handle, &mut mode) == 0 {
            return false;
        }
        let mode = if echo {
            mode | ENABLE_ECHO_INPUT
        } else {
            mode & !ENABLE_ECHO_INPUT
        };
        SetConsoleMode(handle, mode) != 0
    }
}

#[cfg(not(any(unix, windows)))]
fn stty(_echo: bool) -> bool {
    false
}

fn login(args: &[String]) -> ExitCode {
    let o = match parse_opts(args) {
        Ok(o) => o,
        Err(e) => return error(&e),
    };
    let Some(name) = o.rest.first() else {
        println!("Credentials ({}):", config::credentials_path().display());
        for p in config::ALL {
            let miss = config::missing(p);
            println!(
                "  {}: {}",
                p.title(),
                if miss.is_empty() {
                    "ready".to_string()
                } else {
                    format!("missing {}", miss.join(", "))
                }
            );
            for f in p.fields() {
                if let Some((v, src)) = config::get(p, f.0) {
                    let shown = if matches!(f.0, "region" | "s3_bucket" | "s3_prefix") {
                        v
                    } else {
                        config::mask(&v)
                    };
                    println!("      {} = {} ({})", f.0, shown, src.describe());
                }
            }
        }
        println!("Sign in with: cliq login ibm | ionq | braket");
        return ExitCode::SUCCESS;
    };
    let Some(p) = Provider::parse(name) else {
        return error(&format!("unknown provider '{name}': ibm, ionq or braket"));
    };
    let mut values: Vec<(String, String)> = Vec::new();
    if o.stdin {
        // key=value lines
        let text = io::read_stdin_all();
        for l in text.lines() {
            if let Some((k, v)) = l.split_once('=') {
                if p.fields().iter().any(|f| f.0 == k.trim()) {
                    values.push((k.trim().to_string(), v.trim().to_string()));
                } else {
                    return error(&format!(
                        "'{}' is not a {} setting ({})",
                        k.trim(),
                        p.title(),
                        p.fields()
                            .iter()
                            .map(|f| f.0)
                            .collect::<Vec<_>>()
                            .join(", ")
                    ));
                }
            }
        }
    } else {
        if !io::stdin_is_terminal() {
            return error(
                "cliq login asks questions: run it in a terminal, or pipe key=value lines with --stdin",
            );
        }
        eprintln!(
            "Signing in to {}. Values are saved to {} (readable only by you).",
            p.title(),
            config::credentials_path().display()
        );
        for f in p.fields() {
            let secret = !matches!(f.0, "region" | "s3_bucket" | "s3_prefix" | "crn");
            let current = config::get(p, f.0).map(|(v, _)| v);
            let hint = match &current {
                Some(v) if secret => format!(" [Enter keeps {}]", config::mask(v)),
                Some(v) => format!(" [Enter keeps {v}]"),
                None if f.1 => String::new(),
                None => " [optional]".to_string(),
            };
            let v = read_secret(&format!("{}{hint}: ", f.2), secret);
            if v.is_empty() {
                if let Some(c) = current {
                    values.push((f.0.to_string(), c));
                } else if f.1 {
                    return error(&format!("{} is required", f.0));
                }
            } else {
                values.push((f.0.to_string(), v));
            }
        }
    }
    if values.is_empty() {
        return error("nothing to save");
    }
    match config::save(p, &values) {
        Ok(path) => {
            println!("Saved {} settings to {}", p.title(), path.display());
            let miss = config::missing(p);
            if !miss.is_empty() {
                println!("Still missing: {}", miss.join(", "));
            }
            ExitCode::SUCCESS
        }
        Err(e) => error(&e),
    }
}

fn logout(args: &[String]) -> ExitCode {
    let o = match parse_opts(args) {
        Ok(o) => o,
        Err(e) => return error(&e),
    };
    let Some(p) = o.rest.first().and_then(|n| Provider::parse(n)) else {
        return error("usage: cliq logout ibm|ionq|braket");
    };
    match config::save(p, &[]) {
        Ok(path) => {
            println!(
                "Removed the saved {} settings from {} (environment variables are not touched).",
                p.title(),
                path.display()
            );
            ExitCode::SUCCESS
        }
        Err(e) => error(&e),
    }
}
