//! The hardware commands typed at the `cliq>` prompt (`cliq FILE.cliq`): `login ionq`,
//! `devices`, `device ionq:simulator`, `run 1000 hardware`, `job status last`, and the helper
//! commands (`estimate`, `stats`, `explain`, `tokens`, `doctor`, `preflight`) for the circuit the
//! prompt has loaded. Each one runs the same code as the matching `cliq ...` command, so what it
//! prints, what it asks and what it refuses are the same as on the command line.

use std::ffi::OsString;

use super::super::{BOLD, CYAN, GREEN, YELLOW};
use super::cmd::{paint, run as run_command};
use super::config::{self, ALL, Provider};
use super::parse_device;

/// What the prompt remembers between commands.
#[derive(Default)]
pub(crate) struct State {
    /// The device chosen with `device`, used by `run N hardware`.
    pub device: Option<String>,
}

/// Commands that take the loaded circuit as a file.
const FILE_COMMANDS: [&str; 6] = ["preflight", "estimate", "stats", "explain", "tokens", "run"];
/// Commands that pass what follows them straight to the matching `cliq` command.
const PLAIN_COMMANDS: [&str; 6] = ["login", "logout", "devices", "job", "jobs", "doctor"];

/// The lines `help` adds for the hardware commands.
pub(crate) const HELP: [(&str, &str); 9] = [
    (
        "login <provider>",
        "Save credentials for ibm, ionq or braket.",
    ),
    (
        "devices [provider]",
        "List the quantum computers you can use.",
    ),
    (
        "device <name>",
        "Choose one, for example 'device ionq:simulator' (free).",
    ),
    (
        "run <shots> hardware",
        "Run the circuit on the chosen device (asks first).",
    ),
    (
        "run <shots> on <name>",
        "Run on a named device, for example 'run 1000 on ionq:simulator'.",
    ),
    (
        "preflight [shots]",
        "Check the circuit for the chosen device; nothing is sent.",
    ),
    (
        "estimate | stats | explain | tokens",
        "Cost and time, statistics, a walk-through, the lexer tokens.",
    ),
    (
        "job status|results|wait|cancel <id|last>",
        "Follow a submitted job. Also: jobs",
    ),
    (
        "hardware",
        "Show what is set up and a first run, step by step.",
    ),
];

fn os(args: &[String]) -> Vec<OsString> {
    args.iter().map(OsString::from).collect()
}

fn say(text: &str) {
    println!("{text}");
}

fn provider_status() -> Vec<(Provider, bool)> {
    ALL.iter()
        .map(|&p| (p, config::missing(p).is_empty()))
        .collect()
}

/// `hardware`: what is set up and what to type next.
fn overview(state: &State) {
    say(&paint(BOLD, "Quantum hardware from this prompt"));
    for (p, ready) in provider_status() {
        let id = p.id();
        let title = format!("{:<14}", p.title());
        if ready {
            say(&format!(
                "  {} {title} credentials saved",
                paint(GREEN, "ok     ")
            ));
        } else {
            say(&format!(
                "  {} {title} not set up: type 'login {id}'",
                paint(YELLOW, "not set")
            ));
        }
    }
    match &state.device {
        Some(d) => say(&format!("  device: {}", paint(CYAN, d))),
        None => {
            say("  device: none chosen yet ('devices' lists them, 'device ionq:simulator' is free)")
        }
    }
    say("");
    say("A first run, in order:");
    say("  1. login ionq                   save your key (IonQ's simulator is free)");
    say("  2. devices ionq                 see what is available");
    say("  3. device ionq:simulator        choose one");
    say("  4. preflight                    check the circuit; nothing is sent");
    say("  5. run 1000 hardware            submit (it asks before it sends)");
    say("  6. job status last | job results last");
}

fn no_device(state: &State) {
    let _ = state;
    say(&paint(YELLOW, "No device chosen yet."));
    let ready: Vec<Provider> = provider_status()
        .into_iter()
        .filter(|x| x.1)
        .map(|x| x.0)
        .collect();
    if ready.is_empty() {
        say(
            "First save a key: 'login ionq', 'login ibm' or 'login braket' (IonQ's simulator is free).",
        );
    } else {
        let names: Vec<&str> = ready.iter().map(|p| p.id()).collect();
        say(&format!(
            "See what you can use with 'devices {}'.",
            names[0]
        ));
        if ready.contains(&Provider::Ionq) {
            say(
                "Then choose one, for example 'device ionq:simulator', or write 'run 1000 on ionq:simulator'.",
            );
        } else {
            say("Then choose one with 'device <name>', or write 'run 1000 on <name>'.");
        }
    }
}

/// Handles a prompt line when it is a hardware command. Returns false when it is not one (the
/// prompt then treats the line as it always did). `file` is the loaded circuit's file;
/// `current` says whether that file still holds what the prompt loaded.
pub(crate) fn command(
    state: &mut State,
    line: &str,
    file: &str,
    current: &dyn Fn() -> bool,
) -> bool {
    let words: Vec<String> = line.split_whitespace().map(String::from).collect();
    let Some(first) = words.first() else {
        return false;
    };
    let verb = first.to_ascii_lowercase();
    let rest = &words[1..];

    // `run`: only the forms with a device are hardware (`run 1000` is the simulator)
    if verb == "run" {
        return run_on_hardware(state, rest, file, current);
    }
    if verb == "hardware" && rest.is_empty() {
        overview(state);
        return true;
    }
    if verb == "device" {
        choose_device(state, rest);
        return true;
    }
    if PLAIN_COMMANDS.contains(&verb.as_str()) {
        if matches!(verb.as_str(), "login" | "logout") && rest.is_empty() {
            say(&format!("Usage: {verb} ibm | ionq | braket"));
            return true;
        }
        let mut args = vec![verb.clone()];
        args.extend(rest.iter().cloned());
        let _ = run_command(&os(&args));
        return true;
    }
    if FILE_COMMANDS.contains(&verb.as_str()) {
        if !current() {
            say(&paint(
                YELLOW,
                "The file has changed since it was loaded. Type 'recompile' first, so the prompt and this command use the same circuit.",
            ));
            return true;
        }
        // `preflight [shots]`, `estimate [device]` and the like
        let mut args = vec![verb.clone(), file.to_string()];
        let mut device_given = false;
        for w in rest {
            if w.chars().all(|c| c.is_ascii_digit()) && verb == "preflight" {
                args.extend(["--shots".into(), w.clone()]);
            } else if !w.starts_with('-') && parse_device(w).is_ok() {
                args.extend(["--device".into(), w.clone()]);
                device_given = true;
            } else {
                args.push(w.clone());
            }
        }
        if !device_given && matches!(verb.as_str(), "preflight" | "estimate") {
            if let Some(d) = &state.device {
                args.extend(["--device".into(), d.clone()]);
            } else if verb == "preflight" {
                no_device(state);
                return true;
            }
        }
        let _ = run_command(&os(&args));
        return true;
    }
    false
}

fn choose_device(state: &mut State, rest: &[String]) {
    match rest.first().map(String::as_str) {
        None => match &state.device {
            Some(d) => say(&format!(
                "Device: {}  ('run 1000 hardware' uses it; 'device none' clears it)",
                paint(CYAN, d)
            )),
            None => no_device(state),
        },
        Some("none" | "clear" | "off") => {
            state.device = None;
            say("No device chosen.");
        }
        Some(name) => match parse_device(name) {
            Ok((p, dev)) => {
                let shown = format!("{}:{dev}", p.id());
                state.device = Some(shown.clone());
                say(&format!("Device: {}", paint(CYAN, &shown)));
                if !config::missing(p).is_empty() {
                    say(&paint(
                        YELLOW,
                        &format!(
                            "No credentials for {} yet: type 'login {}'.",
                            p.title(),
                            p.id()
                        ),
                    ));
                } else {
                    say(
                        "Next: 'preflight' checks the circuit for it, 'run 1000 hardware' submits it.",
                    );
                }
            }
            Err(e) => say(&paint(YELLOW, &e)),
        },
    }
}

fn run_on_hardware(
    state: &mut State,
    rest: &[String],
    file: &str,
    current: &dyn Fn() -> bool,
) -> bool {
    // forms: run <shots> hardware | run <shots> on <device> | run hardware [shots] | run on <device>
    let lower: Vec<String> = rest.iter().map(|w| w.to_ascii_lowercase()).collect();
    let is_hw = lower
        .iter()
        .any(|w| w == "hardware" || w == "on" || w == "qpu");
    if !is_hw {
        return false;
    }
    let mut shots: Option<String> = None;
    let mut device: Option<String> = None;
    let mut extra: Vec<String> = Vec::new();
    let mut i = 0;
    while i < rest.len() {
        let w = &rest[i];
        match lower[i].as_str() {
            "hardware" | "qpu" => {}
            "on" => {
                i += 1;
                match rest.get(i) {
                    Some(d) => device = Some(d.clone()),
                    None => {
                        say(&paint(
                            YELLOW,
                            "Usage: run <shots> on <device>, for example 'run 1000 on ionq:simulator'.",
                        ));
                        return true;
                    }
                }
            }
            _ if w.chars().all(|c| c.is_ascii_digit()) => shots = Some(w.clone()),
            _ if w.starts_with('-') => {
                extra.push(w.clone());
                // options that take a value
                if matches!(w.as_str(), "--layout" | "--timeout" | "--minimize")
                    && let Some(v) = rest.get(i + 1)
                {
                    extra.push(v.clone());
                    i += 1;
                }
            }
            _ => {
                say(&paint(
                    YELLOW,
                    &format!(
                        "Did not understand '{w}'. Usage: run <shots> hardware, or run <shots> on <device>."
                    ),
                ));
                return true;
            }
        }
        i += 1;
    }
    if !current() {
        say(&paint(
            YELLOW,
            "The file has changed since it was loaded. Type 'recompile' first, so you submit the circuit you are looking at.",
        ));
        return true;
    }
    let Some(device) = device.or_else(|| state.device.clone()) else {
        no_device(state);
        return true;
    };
    let mut args = vec![
        "run".to_string(),
        file.to_string(),
        "--device".into(),
        device,
    ];
    args.extend(["--shots".into(), shots.unwrap_or_else(|| "1000".into())]);
    args.extend(extra);
    let _ = run_command(&os(&args));
    true
}
