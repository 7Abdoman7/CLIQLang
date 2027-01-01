//! `NOISE` lines (ADR-074): rates for every gate, by gate, by qubit or both, in a line, a
//! `NOISE { ... }` block or a noise file, and the rate that holds for one qubit of one gate.

use std::cell::RefCell;
use std::io::Read as _;
use std::path::{Path, PathBuf};

use super::{
    ALIASES, CUSTOM, Circuit, Line, Lines, Op, PARSE_WARNINGS, RED, Scope, eval_entry, gates,
    java_double, noise_word, paint, parse_list, reading, route, set_fail, strip_comment,
};

/// `NOISE` settings for every gate and qubit, as the original's doubles (parsed through f32).
#[derive(Clone, Copy)]
pub(super) struct Noise {
    pub dep: f64,
    pub fid: f64,
    pub damp: f64,
    pub phase: f64,
    pub bit: f64,
    pub meas: f64,
    /// `NOISE SWAP` or `NOISE LINK` gives some routing SWAP a chance of an error (the rates
    /// are with the chip, `route::SwapNoise`).
    pub routing: bool,
    /// Rates for one gate or qubit ([`Rules`]) change something.
    pub narrow: bool,
}

impl Noise {
    pub const NONE: Noise = Noise {
        dep: 0.0,
        fid: 1.0,
        damp: 0.0,
        phase: 0.0,
        bit: 0.0,
        meas: 0.0,
        routing: false,
        narrow: false,
    };

    pub fn any(&self) -> bool {
        self.dep != 0.0
            || self.fid != 1.0
            || self.damp != 0.0
            || self.phase != 0.0
            || self.bit != 0.0
            || self.meas != 0.0
            || self.routing
            || self.narrow
    }

    fn slot(&mut self, kind: Kind) -> &mut f64 {
        match kind {
            Kind::Dep => &mut self.dep,
            Kind::Fid => &mut self.fid,
            Kind::Damp => &mut self.damp,
            Kind::Phase => &mut self.phase,
            Kind::Bit => &mut self.bit,
            Kind::Meas => &mut self.meas,
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Dep,
    Fid,
    Damp,
    Phase,
    Bit,
    Meas,
}

impl Kind {
    /// The kind as `draw` names it.
    fn words(self) -> &'static str {
        match self {
            Kind::Dep => "depolarizing",
            Kind::Fid => "gate fidelity",
            Kind::Damp => "damping",
            Kind::Phase => "phase flip",
            Kind::Bit => "bit flip",
            Kind::Meas => "readout error",
        }
    }
}

/// Every kind a rate can be written for: its word, and what CLIQ calls it.
const KINDS: [(&str, Kind, &str); 6] = [
    ("DEP", Kind::Dep, "Noise depolarization"),
    ("FID", Kind::Fid, "Gate fidelity"),
    ("DAMP", Kind::Damp, "Damping probability"),
    ("PHASEFLIP", Kind::Phase, "Phase flip probability"),
    ("BITFLIP", Kind::Bit, "Bit flip probability"),
    ("MEAS_ERROR", Kind::Meas, "Measurement error"),
];

/// The gate a rate is for.
#[derive(Clone, PartialEq)]
struct Gate {
    /// The gate's name without its controls (`X` for `CNOT`), or a `MATRIX:` name.
    base: String,
    /// How many controls it has (`None`: a `MATRIX:` gate, with any number).
    controls: Option<usize>,
}

impl Gate {
    fn is(&self, op: &Op) -> bool {
        let base = op.gate.split('(').next().unwrap_or(&op.gate);
        match self.controls {
            Some(n) => n == op.controls.len() && base.eq_ignore_ascii_case(&self.base),
            None => base == self.base,
        }
    }
}

#[derive(Clone, PartialEq)]
struct Rule {
    kind: Kind,
    gate: Option<Gate>,
    qubit: Option<usize>,
    p: f64,
}

/// The rates for one gate, one qubit or both, one for each such key.
#[derive(Clone, Default, PartialEq)]
pub(super) struct Rules(Vec<Rule>);

/// Past this a file is a mistake, and looking a rate up would slow every gate down.
const MAX_RULES: usize = 10_000;

impl Rules {
    /// The most specific rate of `kind` for qubit `q` of `op` (`None`: of a final readout):
    /// gate and qubit, then qubit, then gate.
    fn rate(&self, kind: Kind, op: Option<&Op>, q: usize) -> Option<f64> {
        self.0
            .iter()
            .filter(|r| {
                r.kind == kind
                    && r.qubit.is_none_or(|x| x == q)
                    && r.gate.as_ref().is_none_or(|g| op.is_some_and(|o| g.is(o)))
            })
            .max_by_key(|r| 2 * u8::from(r.qubit.is_some()) + u8::from(r.gate.is_some()))
            .map(|r| r.p)
    }

    fn set(&mut self, rule: Rule) {
        let same = |r: &Rule| r.kind == rule.kind && r.gate == rule.gate && r.qubit == rule.qubit;
        match self.0.iter_mut().find(|r| same(r)) {
            Some(r) => *r = rule,
            None => self.0.push(rule),
        }
    }

    /// Each rate in words, such as `bit flip 1 on CX qubit [0]`.
    pub fn described(&self, number: impl Fn(f64) -> String) -> impl Iterator<Item = String> {
        self.0.iter().map(move |r| {
            let mut on = String::new();
            if let Some(g) = &r.gate {
                let alias = ALIASES
                    .iter()
                    .find(|a| g.controls == Some(a.2) && a.1.eq_ignore_ascii_case(&g.base));
                on = format!(" on {}", alias.map_or(g.base.as_str(), |a| a.0));
            }
            if let Some(q) = r.qubit {
                let word = if r.gate.is_some() { "" } else { " on" };
                on = format!("{on}{word} qubit [{q}]");
            }
            format!("{} {}{on}", r.kind.words(), number(r.p))
        })
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }

    fn noisy(&self) -> bool {
        self.0
            .iter()
            .any(|r| r.p != if r.kind == Kind::Fid { 1.0 } else { 0.0 })
    }
}

impl Circuit {
    /// The rates that hold for qubit `q` of the gate `op`.
    pub(super) fn noise_on(&self, op: &Op, q: usize) -> Noise {
        let mut n = self.noise;
        if n.narrow {
            for (_, kind, _) in KINDS {
                if let Some(p) = self.rules.rate(kind, Some(op), q) {
                    *n.slot(kind) = p;
                }
            }
        }
        n
    }

    /// The chance that qubit `q` is read as the other value.
    pub(super) fn readout(&self, q: usize) -> f64 {
        self.rules
            .rate(Kind::Meas, None, q)
            .unwrap_or(self.noise.meas)
    }

    pub(super) fn has_readout_error(&self) -> bool {
        (0..self.qubits).any(|q| self.readout(q) > 0.0)
    }
}

// ---- Where noise files are ----------------------------------------------------------------------

/// What the parser needs to find noise files.
#[derive(Clone, Default)]
pub(super) struct Files {
    /// Where the paths of `NOISE FROM` start (the circuit file's folder); the working
    /// directory without it.
    pub dir: Option<PathBuf>,
    /// The noise file of `--noise`, read after the circuit.
    pub extra: Option<String>,
}

impl Files {
    /// For the circuit file at `path`.
    pub fn beside(path: impl AsRef<Path>) -> Files {
        Files {
            dir: path.as_ref().parent().map(Path::to_path_buf),
            extra: None,
        }
    }

    /// Holds for every parse on this thread until the guard is dropped.
    #[must_use]
    pub fn enter(self) -> Guard {
        Guard(FILES.with(|f| f.replace(self)))
    }
}

thread_local! {
    static FILES: RefCell<Files> = RefCell::new(Files::default());
}

/// Puts back what held before [`Files::enter`].
pub(super) struct Guard(Files);

impl Drop for Guard {
    fn drop(&mut self) {
        let before = std::mem::take(&mut self.0);
        FILES.with(|f| *f.borrow_mut() = before);
    }
}

/// A noise file is a short list of rates.
const MAX_FILE: u64 = 1 << 20;

fn read(path: &Path) -> Result<String, String> {
    if cfg!(target_family = "wasm") {
        return Err(
            "there are no files here: write the NOISE lines into the circuit instead".into(),
        );
    }
    // not a device or a pipe, which may never end (and opening a pipe waits for a writer)
    if !std::fs::metadata(path)
        .map_err(|e| e.to_string())?
        .is_file()
    {
        return Err("it is not a file".into());
    }
    // counted while reading: a file under /proc says it is empty and goes on for gigabytes.
    // Eight bytes over, as such a file may only be read in whole words.
    let mut bytes = Vec::new();
    std::fs::File::open(path)
        .and_then(|f| f.take(MAX_FILE + 8).read_to_end(&mut bytes))
        .map_err(|e| e.to_string())?;
    if bytes.len() as u64 > MAX_FILE {
        return Err("it is larger than 1 MB".into());
    }
    let text = String::from_utf8_lossy(&bytes);
    Ok(text.strip_prefix('\u{feff}').unwrap_or(&text).to_string())
}

/// Whether the line is `NOISE FROM ...`: the one line of code that may hold any characters.
pub(super) fn is_import(line: &str) -> bool {
    let mut words = line.split_whitespace();
    words
        .next()
        .is_some_and(|w| w.eq_ignore_ascii_case("noise"))
        && words.next().is_some_and(|w| w.eq_ignore_ascii_case("from"))
}

/// Which lines of code (comments removed) belong to a `NOISE { ... }` block.
pub(super) fn block_lines<'a>(code: impl Iterator<Item = &'a str>) -> Vec<bool> {
    let mut inside = false;
    code.map(|l| {
        let l = l.trim();
        let opens = !inside && opens_block(l);
        let belongs = inside || opens;
        inside = belongs && l != "}";
        belongs
    })
    .collect()
}

/// `NOISE {`
fn opens_block(line: &str) -> bool {
    after_noise(line) == Some("{")
}

/// What follows the word `NOISE` at the start of a line.
fn after_noise(line: &str) -> Option<&str> {
    let word = line.get(..5)?;
    let rest = &line[5..];
    (word.eq_ignore_ascii_case("noise")
        && rest.starts_with(|c: char| c.is_whitespace() || c == '{'))
    .then(|| rest.trim())
}

// ---- Reading --------------------------------------------------------------------------------------

/// Where an entry is written.
enum At<'a> {
    Circuit(usize),
    File {
        name: &'a str,
        line: usize,
        /// The circuit's `NOISE FROM` line; `None` for `--noise`.
        import: Option<usize>,
    },
}

impl At<'_> {
    /// Stops the load; `say` gets ` on line N` for a line of the circuit (a file's line is
    /// named in front).
    fn fail(&self, say: impl FnOnce(String) -> String) {
        let (front, on) = match *self {
            At::Circuit(n) => (String::new(), format!(" on line {n}")),
            At::File { name, line, import } => {
                let from = import.map_or_else(String::new, |n| format!("Line {n}: "));
                (
                    format!("{from}noise file '{name}', line {line}: "),
                    String::new(),
                )
            }
        };
        let msg = format!("Error: {front}{}", say(on));
        set_fail(format!("{}\n", paint(RED, &msg)));
    }

    /// ` 'text'` for a message, and nothing for a file's line: the file may be any file, and
    /// its words are not for printing.
    fn quote(&self, text: &str) -> String {
        match self {
            At::Circuit(_) => format!(" '{text}'"),
            At::File { .. } => String::new(),
        }
    }

    /// The line `route.rs` names for a `SWAP` or `LINK` rate (0: from `--noise`).
    fn line(&self) -> usize {
        match *self {
            At::Circuit(n) => n,
            At::File { import, .. } => import.unwrap_or(0),
        }
    }
}

/// A circuit line that names a qubit or a gate, checked once the circuit is read.
struct Named {
    line: usize,
    shown: String,
    gate: Option<(Gate, String)>,
    qubit: Option<usize>,
}

/// The noise of the circuit being read.
pub(super) struct Reader {
    pub noise: Noise,
    pub rules: Rules,
    named: Vec<Named>,
}

/// What the parser lends the reader for one line.
pub(super) struct Sink<'a, 'b> {
    pub scope: Scope<'a>,
    pub design: &'b mut route::Raw,
    pub prelude: &'b mut String,
}

fn unrecognized(line_no: usize, line: &str) {
    PARSE_WARNINGS.with(|w| {
        w.borrow_mut().push_str(&format!(
            "Warning: Unrecognized syntax on line {line_no}: {line}\n"
        ));
    });
}

fn kind_of(word: &str) -> Option<(Kind, &'static str)> {
    KINDS
        .iter()
        .find(|k| k.0.eq_ignore_ascii_case(word))
        .map(|k| (k.1, k.2))
}

fn is_routing(word: &str) -> bool {
    ["SWAP", "LINK"]
        .iter()
        .any(|k| k.eq_ignore_ascii_case(word))
}

/// The gate a rate names: a `MATRIX:` gate, an alias such as `CNOT`, or a gate CLIQ knows.
fn gate_named(name: &str) -> Option<Gate> {
    if CUSTOM.with(|c| c.borrow().contains_key(name)) {
        return Some(Gate {
            base: name.to_string(),
            controls: None,
        });
    }
    let plain = |base: &str, controls| {
        Some(Gate {
            base: base.to_ascii_uppercase(),
            controls: Some(controls),
        })
    };
    if let Some(a) = ALIASES.iter().find(|a| a.0.eq_ignore_ascii_case(name)) {
        return plain(a.1, a.2);
    }
    let one = [
        "H", "X", "Y", "Z", "S", "T", "I", "U", "V", "SWAP", "RX", "RY", "RZ", "PH", "RPH",
    ];
    let known = one.iter().any(|g| g.eq_ignore_ascii_case(name))
        || gates::fixed(name).is_some()
        || gates::arity(name).is_some();
    if known { plain(name, 0) } else { None }
}

impl Reader {
    pub fn new() -> Reader {
        Reader {
            noise: Noise::NONE,
            rules: Rules::default(),
            named: Vec::new(),
        }
    }

    /// A line of the circuit that starts with `noise`, and the lines of its block. `None`
    /// stops the load.
    pub fn statement(&mut self, top: &Line, lines: &mut Lines, sink: &mut Sink) -> Option<()> {
        let (line, no) = (top.text.as_str(), top.no);
        let Some(rest) = after_noise(line) else {
            // `NOISEDEP = 0.5`: not a NOISE line
            unrecognized(no, line);
            return Some(());
        };
        if rest.starts_with('{') {
            return self.block(rest, no, lines, sink);
        }
        if is_import(line) {
            return self.import(rest[4..].trim(), no, sink);
        }
        let first = rest
            .split(|c: char| c.is_whitespace() || "[=:".contains(c))
            .next()
            .unwrap_or("");
        let kind = kind_of(first).is_some() || is_routing(first);
        let split = rest.split_once('=');
        // `NOISE DEP: 0.5` would otherwise be skipped, and the circuit run without its noise
        if kind && split.is_none_or(|(key, _)| key.contains(':')) {
            let meant = match rest.split_once(':') {
                Some((key, value)) if split.is_none() => {
                    format!("NOISE {} = {}", key.trim(), value.trim())
                }
                _ => format!("NOISE {} = 0.01", first.to_ascii_uppercase()),
            };
            At::Circuit(no).fail(|on| format!("NOISE {first}{on} has no '=': write '{meant}'"));
            return None;
        }
        let Some((key, value)) = split else {
            unrecognized(no, line);
            return Some(());
        };
        if kind {
            return self.entry(key, value, &At::Circuit(no), sink);
        }
        if gate_named(first).is_some() {
            let (key, value) = (key.trim(), value.trim());
            At::Circuit(no).fail(|on| {
                format!(
                    "NOISE{on} names a gate but no kind of noise: write 'NOISE DEP {key} = {value}'"
                )
            });
            return None;
        }
        unrecognized(no, line);
        Some(())
    }

    fn block(&mut self, rest: &str, no: usize, lines: &mut Lines, sink: &mut Sink) -> Option<()> {
        if rest != "{" {
            At::Circuit(no).fail(|on| {
                format!("NOISE {{{on}: write each rate on its own line after 'NOISE {{', then '}}'")
            });
            return None;
        }
        loop {
            let Some(inner) = lines.next() else {
                At::Circuit(no).fail(|on| format!("NOISE {{{on} is missing its '}}'"));
                return None;
            };
            reading(&inner);
            let text = inner.text.trim();
            if text == "}" {
                return Some(());
            }
            let at = At::Circuit(inner.no);
            let text = after_noise(text).unwrap_or(text);
            let first = text
                .split(|c: char| c.is_whitespace() || "[=:".contains(c))
                .next()
                .unwrap_or("");
            let Some((key, value)) = text
                .split_once('=')
                .filter(|_| kind_of(first).is_some() || is_routing(first))
            else {
                let shown = text.to_string();
                at.fail(|on| {
                    format!(
                        "'{shown}'{on} is not a rate of the NOISE block from line {no}: write the kind and '=', for example 'DEP CNOT = 0.02', or close the block with '}}'"
                    )
                });
                return None;
            };
            self.entry(key, value, &at, sink)?;
        }
    }

    /// `NOISE FROM "file"`.
    fn import(&mut self, quoted: &str, no: usize, sink: &mut Sink) -> Option<()> {
        let name = quoted
            .strip_prefix('"')
            .and_then(|q| q.strip_suffix('"'))
            .filter(|n| !n.is_empty() && !n.contains('"'));
        let Some(name) = name else {
            let bare = quoted.trim_matches('"');
            At::Circuit(no).fail(|on| {
                format!("NOISE FROM{on} needs a file name in quotes: write 'NOISE FROM \"{bare}\"'")
            });
            return None;
        };
        // the circuit may be a stranger's: confined as a `CHIP file` line is (a network path is
        // absolute, and opening one would make Windows sign in to that server)
        if super::route::leaves(name) {
            At::Circuit(no).fail(|on| {
                format!("NOISE FROM{on} '{name}' is not allowed: it takes a path below the circuit's folder, without '..' (copy the noise file next to the circuit, or give it with --noise)")
            });
            return None;
        }
        // without a folder of its own, the one a `CHIP file` line starts from, or the working one
        let dir = super::route::original()
            .or_else(|| FILES.with(|f| f.borrow().dir.clone()))
            .or_else(super::route::folder)
            .filter(|d| !d.as_os_str().is_empty())
            .unwrap_or_else(|| PathBuf::from("."));
        match super::route::below(&dir, name) {
            Ok(Some(path)) => self.file(&path, name, Some(no), sink),
            Ok(None) => {
                At::Circuit(no).fail(|on| {
                    format!("NOISE FROM{on} '{name}' is not allowed: it is a link to a file outside the circuit's folder (copy the noise file next to the circuit, or give it with --noise)")
                });
                None
            }
            Err(e) => {
                let path = dir.join(name);
                let msg = format!(
                    "Error: Line {no}: cannot read noise file '{name}' ({}): {e}",
                    path.display()
                );
                set_fail(format!("{}\n", paint(RED, &msg)));
                None
            }
        }
    }

    /// The `--noise` file, if one is given: its rates come after the circuit's.
    pub fn extra(&mut self, sink: &mut Sink) -> Option<()> {
        match FILES.with(|f| f.borrow().extra.clone()) {
            Some(name) => self.file(Path::new(&name), &name, None, sink),
            None => Some(()),
        }
    }

    fn file(
        &mut self,
        path: &Path,
        name: &str,
        import: Option<usize>,
        sink: &mut Sink,
    ) -> Option<()> {
        let from = import.map_or_else(String::new, |n| format!("Line {n}: "));
        let stop = |why: String| {
            let msg = format!("Error: {from}{why}");
            set_fail(format!("{}\n", paint(RED, &msg)));
        };
        let text = match read(path) {
            Ok(t) => t,
            Err(e) => {
                stop(format!(
                    "cannot read noise file '{name}' ({}): {e}",
                    path.display()
                ));
                return None;
            }
        };
        sink.prelude.push_str(&format!("Noise file: {name}\n"));
        // a noise file stands on its own: the circuit's DEFINEs are not for it
        let macros = std::collections::HashMap::new();
        let mut sink = Sink {
            scope: Scope {
                defines: &[],
                macros: &macros,
            },
            design: &mut *sink.design,
            prelude: &mut *sink.prelude,
        };
        let (mut rates, mut block) = (0usize, None);
        for (k, raw) in text.lines().enumerate() {
            let line = strip_comment(raw);
            let at = At::File {
                name,
                line: k + 1,
                import,
            };
            if line.is_empty() {
                continue;
            }
            if is_import(line) {
                at.fail(|_| "a noise file cannot import another one".into());
                return None;
            }
            if block.is_none() && (line == "{" || opens_block(line)) {
                block = Some(k + 1);
                continue;
            }
            if block.is_some() && line == "}" {
                block = None;
                continue;
            }
            let entry = after_noise(line).unwrap_or(line);
            let first = entry
                .split(|c: char| c.is_whitespace() || "[=".contains(c))
                .next()
                .unwrap_or("");
            let Some((key, value)) = entry
                .split_once('=')
                .filter(|_| kind_of(first).is_some() || is_routing(first))
            else {
                // not repeated: the file may not be a noise file at all
                let msg = format!(
                    "Error: {from}noise file '{name}': line {} is not a noise line; a noise file holds lines such as 'DEP = 0.01' or 'DEP CNOT = 0.02'",
                    k + 1
                );
                set_fail(format!("{}\n", paint(RED, &msg)));
                return None;
            };
            self.entry(key, value, &at, &mut sink)?;
            rates += 1;
        }
        if let Some(n) = block {
            stop(format!(
                "noise file '{name}': the NOISE block from line {n} is missing its '}}'"
            ));
            return None;
        }
        if rates == 0 {
            stop(format!("noise file '{name}' has no noise lines"));
            return None;
        }
        Some(())
    }

    /// `KIND [GATE] [qubits] = value`, or `SWAP = value`, or `LINK a-b = value`.
    fn entry(&mut self, key: &str, value: &str, at: &At, sink: &mut Sink) -> Option<()> {
        let key = key.trim();
        let (words, list) = match key.find('[') {
            Some(i) => (&key[..i], Some(key[i..].trim())),
            None => (key, None),
        };
        let mut words = words.split_whitespace();
        let kind = words.next().unwrap_or("").to_ascii_uppercase();
        let rest: Vec<&str> = words.collect();
        // the original substitutes DEFINEs into the value before evaluating it
        let value = sink.scope.apply(value.trim())?;
        let value = value.trim();
        // a number (noise values stay f32-parsed, ADR-055) or an expression
        let number = value.parse::<f32>().ok();
        let v = number
            .filter(|_| value.bytes().any(|b| b.is_ascii_digit()))
            .map(f64::from)
            .or_else(|| {
                let text = noise_word(value)?;
                let v = eval_entry(&text).filter(|v| v.im == 0.0)?;
                Some(f64::from(v.re as f32))
            });
        let Some(v) = v else {
            let shown = at.quote(value);
            at.fail(|on| format!("NOISE value{shown}{on} is not a number"));
            return None;
        };
        if !(0.0..=1.0).contains(&v) {
            let shown = at.quote(value);
            let is = if shown.is_empty() {
                String::new()
            } else {
                format!(" is{shown}, but it")
            };
            at.fail(|on| format!("NOISE {kind}{on}{is} must be a number from 0 to 1"));
            return None;
        }
        if is_routing(&kind) {
            let pair = format!("{}{}", rest.concat(), list.unwrap_or(""));
            let said = sink
                .design
                .swap_noise(&kind, &pair, v, sink.scope.defines, at.line());
            match said {
                Ok(said) => sink
                    .prelude
                    .push_str(&format!("{said} set to: {}\n", java_double(v))),
                Err(e) => {
                    set_fail(format!("{}\n", paint(RED, &format!("Error: {e}"))));
                    return None;
                }
            }
            return Some(());
        }
        let (kind_id, label) = kind_of(&kind)?;
        let form =
            || format!("'NOISE {kind} = p', 'NOISE {kind} CNOT = p' or 'NOISE {kind} [0] = p'");
        if rest.len() > 1 {
            at.fail(|on| format!("NOISE {kind}{on} takes one gate: write {}", form()));
            return None;
        }
        let gate = match rest.first() {
            None => None,
            Some(&name) => {
                if kind_id == Kind::Meas {
                    let p = match at {
                        At::Circuit(_) => value,
                        At::File { .. } => "p",
                    };
                    at.fail(|on| {
                        format!("NOISE MEAS_ERROR{on} takes a qubit, not a gate: write 'NOISE MEAS_ERROR [0] = {p}'")
                    });
                    return None;
                }
                let Some(g) = gate_named(name) else {
                    let shown = at.quote(name);
                    at.fail(|on| {
                        format!(
                            "NOISE {kind}{on} names no gate{shown}: write a gate such as H, X, CNOT, CZ, SWAP, Rx or a MATRIX: name, or a qubit as [0]"
                        )
                    });
                    return None;
                };
                Some((g, name.to_string()))
            }
        };
        let qubits = match list {
            None => None,
            Some(l) => {
                let read = sink.scope.apply(l)?;
                let q = parse_list(read.trim()).filter(|q| !q.is_empty());
                let Some(q) = q else {
                    let not = match at.quote(l) {
                        shown if shown.is_empty() => shown,
                        shown => format!(", not{shown}"),
                    };
                    at.fail(|on| {
                        format!("NOISE {kind}{on} needs qubit numbers, such as [0], [0,2] or [range(3)]{not}")
                    });
                    return None;
                };
                Some(q)
            }
        };
        let mut said = label.to_string();
        if let Some((_, name)) = &gate {
            said = format!("{said} for {name}");
        }
        if let Some(q) = &qubits {
            let q: Vec<String> = q.iter().map(usize::to_string).collect();
            said = format!("{said} on qubit [{}]", q.join(","));
        }
        sink.prelude
            .push_str(&format!("{said} set to: {}\n", java_double(v)));
        if gate.is_none() && qubits.is_none() {
            *self.noise.slot(kind_id) = v;
            return Some(());
        }
        for qubit in qubits.map_or_else(|| vec![None], |q| q.into_iter().map(Some).collect()) {
            if let At::Circuit(line) = *at {
                self.named.push(Named {
                    line,
                    shown: format!("NOISE {key}"),
                    gate: gate.clone(),
                    qubit,
                });
            }
            self.rules.set(Rule {
                kind: kind_id,
                gate: gate.as_ref().map(|g| g.0.clone()),
                qubit,
                p: v,
            });
            if self.rules.0.len() > MAX_RULES {
                at.fail(|on| format!("NOISE{on}: more than {MAX_RULES} different rates"));
                return None;
            }
        }
        Some(())
    }

    /// Once the circuit is read: warns of its lines that name a qubit or a gate it does not
    /// have (a noise file may: one file serves many circuits).
    pub fn check(&mut self, ops: &[Op], qubits: usize) {
        fn any(ops: &[Op], gate: &Gate) -> bool {
            ops.iter().any(|o| match &o.cond {
                Some(c) => any(&c.body, gate),
                None => !o.measure && o.info.is_none() && gate.is(o),
            })
        }
        // a rate of 0 for one gate matters too, when it takes that gate out of a global rate
        self.noise.narrow = !self.rules.0.is_empty() && (self.noise.any() || self.rules.noisy());
        let mut said: Vec<String> = Vec::new();
        for n in &self.named {
            let (line, shown) = (n.line, &n.shown);
            let why = if let Some(q) = n.qubit.filter(|&q| q >= qubits) {
                let used = match qubits {
                    1 => "qubit 0".to_string(),
                    _ => format!("qubits 0 to {}", qubits - 1),
                };
                format!("names qubit {q}, but the circuit uses {used}")
            } else if let Some((_, name)) = n.gate.as_ref().filter(|(g, _)| !any(ops, g)) {
                format!("is for a gate the circuit does not have (no {name} gate)")
            } else {
                continue;
            };
            let w = format!("Warning: {shown} on line {line} {why}: that rate changes nothing\n");
            if !said.contains(&w) {
                said.push(w);
            }
        }
        PARSE_WARNINGS.with(|w| said.iter().for_each(|s| w.borrow_mut().push_str(s)));
    }
}
