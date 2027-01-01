//! `NOISE` lines (ADR-074): rates for every gate, by gate, by qubit or both, in a line, a
//! `NOISE { ... }` block or a noise file, and the rate that holds for one qubit of one gate.

use std::cell::RefCell;
use std::io::Read as _;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use super::calibration;
use super::channels::{self, Channel};
use super::chip_noise::Chipped;
use super::{
    ALIASES, CUSTOM, Circuit, Line, Lines, Op, PARSE_WARNINGS, RED, Scope, check_depth, eval_entry,
    gates, java_double, noise_word, paint, parse_list, reading, route, set_fail, strip_comment,
};

/// `NOISE` settings for every gate and qubit, as the original's doubles (parsed through f32).
#[derive(Clone, Copy)]
pub(super) struct Noise {
    pub dep: f64,
    pub fid: f64,
    pub damp: f64,
    pub phase: f64,
    pub bit: f64,
    /// The chance that a 0 is read as 1.
    pub meas: f64,
    /// The chance that a 1 is read as 0 (the same unless the line gives two).
    pub meas1: f64,
    /// `NOISE T1`, `T2` or `IDLE` change something: gates are scheduled on a clock.
    pub timed: bool,
    /// `NOISE DEP2` or `CHANNEL` change something.
    pub joint: bool,
    /// `NOISE SWAP` or `NOISE LINK` gives some routing SWAP a chance of an error (the rates
    /// are with the chip, `route::SwapNoise`).
    pub routing: bool,
    /// Rates for one gate or qubit ([`Rules`]) change something.
    pub narrow: bool,
    /// `NOISE FROM` a chip: its errors come in addition (`chip_noise.rs`).
    pub chip: bool,
}

impl Noise {
    pub const NONE: Noise = Noise {
        dep: 0.0,
        fid: 1.0,
        damp: 0.0,
        phase: 0.0,
        bit: 0.0,
        meas: 0.0,
        meas1: 0.0,
        timed: false,
        joint: false,
        routing: false,
        narrow: false,
        chip: false,
    };

    pub fn any(&self) -> bool {
        self.dep != 0.0
            || self.fid != 1.0
            || self.damp != 0.0
            || self.phase != 0.0
            || self.bit != 0.0
            || self.meas != 0.0
            || self.meas1 != 0.0
            || self.timed
            || self.joint
            || self.routing
            || self.narrow
            || self.chip
    }

    fn slot(&mut self, kind: Kind) -> &mut f64 {
        match kind {
            Kind::Dep => &mut self.dep,
            Kind::Fid => &mut self.fid,
            Kind::Damp => &mut self.damp,
            Kind::Phase => &mut self.phase,
            Kind::Bit => &mut self.bit,
            Kind::Meas => &mut self.meas,
            _ => unreachable!("the rates of the other kinds are all kept as rules"),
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
    // the kinds below are kept as rules, also when they are for every gate and qubit
    Dep2,
    Idle,
    T1,
    T2,
    /// A `KRAUS:` channel, by its place in [`Rules::channels`].
    Channel(usize),
}

impl Kind {
    /// One of the kinds of [`KINDS`], with a field of [`Noise`] for every gate.
    fn plain(self) -> bool {
        matches!(
            self,
            Kind::Dep | Kind::Fid | Kind::Damp | Kind::Phase | Kind::Bit | Kind::Meas
        )
    }

    /// The kind as `draw` names it.
    fn words(self) -> &'static str {
        match self {
            Kind::Dep => "depolarizing",
            Kind::Fid => "gate fidelity",
            Kind::Damp => "damping",
            Kind::Phase => "phase flip",
            Kind::Bit => "bit flip",
            Kind::Meas => "readout error",
            Kind::Dep2 => "two-qubit depolarizing",
            Kind::Idle => "idle",
            Kind::T1 => "T1",
            Kind::T2 => "T2",
            Kind::Channel(_) => "channel",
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

/// The words of the kinds of ADR-075 that are rates (`TIME` is read apart).
const MORE_KINDS: [&str; 6] = ["T1", "T2", "IDLE", "DEP2", "CHANNEL", "TIME"];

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
        self.names(&op.gate, op.controls.len())
    }

    /// Whether this is the gate `name` with `controls` controls.
    fn names(&self, name: &str, controls: usize) -> bool {
        let base = name.split('(').next().unwrap_or(name);
        match self.controls {
            Some(n) => n == controls && base.eq_ignore_ascii_case(&self.base),
            None => base == self.base,
        }
    }
}

#[derive(Clone, PartialEq)]
struct Rule {
    kind: Kind,
    gate: Option<Gate>,
    qubit: Option<usize>,
    /// The rate; the chance of reading a 0 as 1 for `MEAS_ERROR`, nanoseconds for `T1`/`T2`.
    p: f64,
    /// The chance of reading a 1 as 0 (`MEAS_ERROR` only; else as `p`).
    p1: f64,
}

/// What a `NOISE TIME` line is for.
#[derive(Clone, PartialEq)]
enum Timed {
    /// Every gate on 1, 2, or 3 and more qubits (`1Q`, `2Q`, `3Q`).
    Size(usize),
    Meas,
    Gate(Gate),
}

#[derive(Clone, PartialEq)]
struct Time {
    what: Timed,
    /// The qubits of the gate, in order of number; `None`: any.
    qubits: Option<Vec<usize>>,
    ns: f64,
}

/// The rates for one gate, one qubit or both, one for each such key.
#[derive(Clone, Default, PartialEq)]
pub(super) struct Rules {
    list: Vec<Rule>,
    times: Vec<Time>,
    channels: Vec<Channel>,
    /// The chip of `NOISE FROM ibm_...`.
    pub chip: Option<Rc<Chipped>>,
}

/// Past this a file is a mistake, and looking a rate up would slow every gate down.
const MAX_RULES: usize = 10_000;

/// Past this every gate would look through a long list of channels.
const MAX_CHANNELS: usize = 64;

impl Rules {
    /// The most specific rate of `kind` for qubit `q` of `op` (`None`: of a final readout):
    /// gate and qubit, then qubit, then gate.
    fn rate(&self, kind: Kind, op: Option<&Op>, q: usize) -> Option<f64> {
        self.rule(kind, op, q).map(|r| r.p)
    }

    fn rule(&self, kind: Kind, op: Option<&Op>, q: usize) -> Option<&Rule> {
        self.list
            .iter()
            .filter(|r| {
                r.kind == kind
                    && r.qubit.is_none_or(|x| x == q)
                    && r.gate.as_ref().is_none_or(|g| op.is_some_and(|o| g.is(o)))
            })
            .max_by_key(|r| 2 * u8::from(r.qubit.is_some()) + u8::from(r.gate.is_some()))
    }

    fn set(&mut self, rule: Rule) {
        let same = |r: &Rule| r.kind == rule.kind && r.gate == rule.gate && r.qubit == rule.qubit;
        match self.list.iter_mut().find(|r| same(r)) {
            Some(r) => *r = rule,
            None => self.list.push(rule),
        }
    }

    /// Each rate in words, such as `bit flip 1 on CX qubit [0]`.
    pub fn described(&self, number: impl Fn(f64) -> String) -> impl Iterator<Item = String> {
        let chip = self.chip.iter().map(|c| c.listed());
        chip.chain(self.list.iter().map(move |r| {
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
            match r.kind {
                Kind::T1 | Kind::T2 => {
                    format!("{} {}{on}", r.kind.words(), channels::show_time(r.p))
                }
                Kind::Channel(i) => {
                    format!("channel {} {}{on}", self.channels[i].name, number(r.p))
                }
                Kind::Meas if r.p != r.p1 => format!(
                    "readout error {} (0 read as 1), {} (1 read as 0){on}",
                    number(r.p),
                    number(r.p1)
                ),
                _ => format!("{} {}{on}", r.kind.words(), number(r.p)),
            }
        }))
    }

    pub fn len(&self) -> usize {
        self.list.len() + usize::from(self.chip.is_some())
    }

    /// A rate for one gate or qubit of the kinds every gate has takes effect.
    fn noisy(&self) -> bool {
        self.list.iter().filter(|r| r.kind.plain()).any(|r| {
            r.p != if r.kind == Kind::Fid { 1.0 } else { 0.0 }
                || r.kind == Kind::Meas && r.p1 != 0.0
        })
    }

    fn any_of(&self, kind: impl Fn(Kind) -> bool) -> bool {
        self.list.iter().any(|r| kind(r.kind) && r.p > 0.0)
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

    /// The chances that qubit `q` is read wrong: `[0 read as 1, 1 read as 0]`, at the step
    /// `step` of a chip (0: at the end). A `MEAS_ERROR` line replaces the chip's values.
    pub(super) fn readout(&self, q: usize, step: u32) -> [f64; 2] {
        let own = self.rules.rule(Kind::Meas, None, q).map(|r| [r.p, r.p1]);
        let all = [self.noise.meas, self.noise.meas1];
        match &self.rules.chip {
            Some(chip) if own.is_none() && all == [0.0, 0.0] => chip.readout(q, step),
            _ => own.unwrap_or(all),
        }
    }

    pub(super) fn has_readout_error(&self) -> bool {
        (0..self.qubits).any(|q| self.readout(q, 0).iter().any(|&p| p > 0.0))
    }

    /// `T1` and `T2` of qubit `q` in nanoseconds, when it relaxes. Without a `T2` line there
    /// is no pure dephasing (`T2 = 2 T1`); without a `T1` line no decay. With a chip they are
    /// those of the chip qubit it sits on at `step` (0: at the end).
    pub(super) fn relaxation(&self, q: usize, step: u32) -> Option<(f64, f64)> {
        if !self.noise.timed {
            return None;
        }
        if let Some(chip) = &self.rules.chip {
            return chip.relaxation(q, step);
        }
        let t1 = self.rules.rate(Kind::T1, None, q);
        let t2 = self.rules.rate(Kind::T2, None, q);
        if t1.is_none() && t2.is_none() {
            return None;
        }
        let t1 = t1.unwrap_or(f64::INFINITY);
        Some((t1, t2.unwrap_or(2.0 * t1)))
    }

    /// `NOISE IDLE` of qubit `q`.
    pub(super) fn idle(&self, q: usize) -> f64 {
        self.rules.rate(Kind::Idle, None, q).unwrap_or(0.0)
    }

    /// `NOISE DEP2` of the gate `op`.
    pub(super) fn dep2(&self, op: &Op) -> f64 {
        self.rules
            .rate(Kind::Dep2, Some(op), usize::MAX)
            .unwrap_or(0.0)
    }

    /// The channels on `size` qubits that follow the gate `op` (on qubit `q`, for one-qubit
    /// channels), each with its chance, in the order their `KRAUS:` lines are read.
    pub(super) fn channels<'a>(
        &'a self,
        op: &'a Op,
        size: usize,
        q: usize,
    ) -> impl Iterator<Item = (&'a Channel, f64)> {
        self.rules
            .channels
            .iter()
            .enumerate()
            .filter(move |(_, c)| self.noise.joint && c.qubits == size)
            .filter_map(move |(i, c)| {
                let p = self.rules.rate(Kind::Channel(i), Some(op), q)?;
                (p > 0.0).then_some((c, p))
            })
    }

    /// How long the step `op` takes, in nanoseconds.
    pub(super) fn duration(&self, op: &Op) -> f64 {
        if let Some(ns) = self
            .rules
            .chip
            .as_ref()
            .and_then(|c| c.duration(op.chip_step))
        {
            return ns;
        }
        if channels::is_routing_step(op) {
            // three CNOTs between the chip's two qubits, one of which may hold none of the
            // circuit's
            let mut pair = op.targets.clone();
            pair.resize(2, usize::MAX);
            return 3.0 * self.time_of(Some(("X", 1)), &pair);
        }
        if op.measure {
            let each = op.targets.iter().map(|&q| self.time_of(None, &[q]));
            return each.fold(0.0, f64::max);
        }
        let each = channels::groups(op)
            .into_iter()
            .map(|g| self.time_of(Some((&op.gate, op.controls.len())), &g));
        if op.controls.is_empty() {
            each.fold(0.0, f64::max)
        } else {
            // gates that share their controls follow one another
            each.sum()
        }
    }

    /// The time of one gate on `qubits` (`None`: of a readout): the line for the gate and
    /// these qubits, then for the gate, then for its size, then the default.
    fn time_of(&self, gate: Option<(&str, usize)>, qubits: &[usize]) -> f64 {
        let size = qubits.len().clamp(1, 3);
        let mut sorted = qubits.to_vec();
        sorted.sort_unstable();
        let found = self
            .rules
            .times
            .iter()
            .filter(|t| t.qubits.as_ref().is_none_or(|q| *q == sorted))
            .filter_map(|t| {
                let rank = match (&t.what, gate) {
                    (Timed::Meas, None) => 1,
                    (Timed::Size(n), Some(_)) if *n == size => 0,
                    (Timed::Gate(g), Some((name, controls))) if g.names(name, controls) => 1,
                    _ => return None,
                };
                Some((2 * u8::from(t.qubits.is_some()) + rank, t.ns))
            })
            .max_by_key(|t| t.0);
        found.map_or(
            match (gate, size) {
                (None, _) => channels::TIME_MEAS,
                (_, 1) => channels::TIME_1Q,
                (_, 2) => channels::TIME_2Q,
                _ => channels::TIME_3Q,
            },
            |t| t.1,
        )
    }

    /// The gate times a run with `T1`/`T2` uses, in words.
    pub(super) fn times_used(&self) -> String {
        let size = |n: usize, default: f64| {
            let found = self
                .rules
                .times
                .iter()
                .rfind(|t| t.qubits.is_none() && t.what == Timed::Size(n));
            channels::show_time(found.map_or(default, |t| t.ns))
        };
        let mut said = format!(
            "Gate times: 1Q {}, 2Q {}, 3Q and more {}, readout {}",
            size(1, channels::TIME_1Q),
            size(2, channels::TIME_2Q),
            size(3, channels::TIME_3Q),
            channels::show_time(self.time_of(None, &[usize::MAX])),
        );
        let own = self
            .rules
            .times
            .iter()
            .filter(|t| matches!(t.what, Timed::Gate(_)) || t.qubits.is_some())
            .count();
        if own > 0 {
            said = format!("{said} ({own} more NOISE TIME for single gates or qubits)");
        }
        said
    }
}

// ---- Noise one source at a time -------------------------------------------------------------------

/// One thing that makes a circuit noisy, as the noise report turns it off.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Source {
    Dep,
    Fid,
    Damp,
    Phase,
    Bit,
    Readout,
    Dep2,
    Idle,
    /// `NOISE T1` and `T2` together: one without the other is another noise.
    Relaxation,
    Channel(usize),
    /// `NOISE SWAP` and `LINK`.
    Swap,
    ChipGates,
    ChipRelaxation,
    ChipReadout,
}

/// Clears the SWAP noise of the routing steps.
fn quiet_swaps(ops: &mut [Op]) {
    for op in ops {
        if let Some(c) = &mut op.cond {
            quiet_swaps(&mut c.body);
        } else if op.info.is_some() {
            op.params.clear();
        }
    }
}

fn noisy_swaps(ops: &[Op]) -> bool {
    ops.iter().any(|op| match &op.cond {
        Some(c) => noisy_swaps(&c.body),
        None => op.info.is_some() && op.params.first().is_some_and(|&p| p > 0.0),
    })
}

impl Circuit {
    /// The sources of noise this circuit has, each with the words for it.
    pub(super) fn noise_sources(&self) -> Vec<(String, Source)> {
        let mut out = Vec::new();
        if !self.noise.any() {
            return out;
        }
        let has = |kind: Kind| self.rules.any_of(|k| k == kind);
        let mut add = |yes: bool, name: &str, source| {
            if yes {
                out.push((name.to_string(), source));
            }
        };
        let ruled = |kind: Kind, none: f64| {
            self.rules
                .list
                .iter()
                .any(|r| r.kind == kind && (r.p != none || r.p1 != none))
        };
        let n = &self.noise;
        add(n.dep > 0.0 || has(Kind::Dep), "NOISE DEP", Source::Dep);
        add(
            n.fid != 1.0 || ruled(Kind::Fid, 1.0),
            "NOISE FID",
            Source::Fid,
        );
        add(n.damp > 0.0 || has(Kind::Damp), "NOISE DAMP", Source::Damp);
        add(
            n.phase > 0.0 || has(Kind::Phase),
            "NOISE PHASEFLIP",
            Source::Phase,
        );
        add(n.bit > 0.0 || has(Kind::Bit), "NOISE BITFLIP", Source::Bit);
        add(
            n.meas > 0.0 || n.meas1 > 0.0 || ruled(Kind::Meas, 0.0),
            "NOISE MEAS_ERROR",
            Source::Readout,
        );
        add(has(Kind::Dep2), "NOISE DEP2", Source::Dep2);
        add(has(Kind::Idle), "NOISE IDLE", Source::Idle);
        add(
            has(Kind::T1) || has(Kind::T2),
            "NOISE T1 and T2",
            Source::Relaxation,
        );
        for (i, c) in self.rules.channels.iter().enumerate() {
            add(
                has(Kind::Channel(i)),
                &format!("NOISE CHANNEL {}", c.name),
                Source::Channel(i),
            );
        }
        add(noisy_swaps(&self.ops), "NOISE SWAP and LINK", Source::Swap);
        if let Some(chip) = &self.rules.chip {
            let name = chip.name();
            add(true, &format!("gate errors of {name}"), Source::ChipGates);
            add(
                true,
                &format!("relaxation of {name} (T1, T2)"),
                Source::ChipRelaxation,
            );
            add(
                true,
                &format!("readout errors of {name}"),
                Source::ChipReadout,
            );
        }
        out
    }

    /// The circuit with one source of noise turned off.
    pub(super) fn without_noise_of(&self, source: Source) -> Circuit {
        let mut c = self.clone();
        let mut drop = |kinds: &[Kind]| c.rules.list.retain(|r| !kinds.contains(&r.kind));
        match source {
            Source::Dep => {
                drop(&[Kind::Dep]);
                c.noise.dep = 0.0;
            }
            Source::Fid => {
                drop(&[Kind::Fid]);
                c.noise.fid = 1.0;
            }
            Source::Damp => {
                drop(&[Kind::Damp]);
                c.noise.damp = 0.0;
            }
            Source::Phase => {
                drop(&[Kind::Phase]);
                c.noise.phase = 0.0;
            }
            Source::Bit => {
                drop(&[Kind::Bit]);
                c.noise.bit = 0.0;
            }
            Source::Readout => {
                drop(&[Kind::Meas]);
                c.noise.meas = 0.0;
                c.noise.meas1 = 0.0;
                // a chip would fill the gap with its own values, which are their own source
                if c.rules.chip.is_some() {
                    for q in 0..c.qubits {
                        c.rules.set(Rule {
                            kind: Kind::Meas,
                            gate: None,
                            qubit: Some(q),
                            p: 0.0,
                            p1: 0.0,
                        });
                    }
                }
            }
            Source::Dep2 => drop(&[Kind::Dep2]),
            Source::Idle => drop(&[Kind::Idle]),
            Source::Relaxation => drop(&[Kind::T1, Kind::T2]),
            Source::Channel(i) => drop(&[Kind::Channel(i)]),
            Source::Swap => quiet_swaps(&mut c.ops),
            Source::ChipGates | Source::ChipRelaxation | Source::ChipReadout => {
                if let Some(chip) = &mut c.rules.chip {
                    let chip = Rc::make_mut(chip);
                    match source {
                        Source::ChipGates => chip.gates_on = false,
                        Source::ChipRelaxation => chip.relax_on = false,
                        _ => chip.readout_on = false,
                    }
                }
            }
        }
        c.noise.timed = c.noise.chip
            || c.rules
                .any_of(|k| matches!(k, Kind::T1 | Kind::T2 | Kind::Idle));
        c.noise.joint = c
            .rules
            .any_of(|k| matches!(k, Kind::Dep2 | Kind::Channel(_)));
        c
    }

    /// The circuit as it would run on a perfect machine.
    pub(super) fn without_noise(&self) -> Circuit {
        let mut c = self.clone();
        c.noise = Noise::NONE;
        c.rules = Rules::default();
        quiet_swaps(&mut c.ops);
        c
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

    /// ` on line N`, or where in a noise file.
    fn on(&self) -> String {
        match *self {
            At::Circuit(n) => format!(" on line {n}"),
            At::File { name, line, .. } => format!(" (noise file '{name}', line {line})"),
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
    /// Where each `T1`, `T2` line is, for the message when they do not fit together.
    relaxed: Vec<(Kind, Option<usize>, String)>,
    /// The first circuit line with a `NOISE TIME`.
    timed_line: Option<usize>,
    /// The circuit's `NOISE TIME` lines for a gate or a qubit.
    timed: Vec<(usize, String, Time)>,
    /// The chip of `NOISE FROM ibm_...`, and its line (`None`: from `--noise`).
    chip: Option<(Rc<Chipped>, Option<usize>)>,
    /// Where the first `T1`, `T2` or `TIME` is written, which a chip has its own of.
    own_time: Option<(String, String)>,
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

/// The kinds a line can start with, and `SWAP` and `LINK`.
fn is_kind(word: &str) -> bool {
    kind_of(word).is_some()
        || is_routing(word)
        || MORE_KINDS.iter().any(|k| k.eq_ignore_ascii_case(word))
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
            relaxed: Vec::new(),
            timed_line: None,
            timed: Vec::new(),
            chip: None,
            own_time: None,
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
        let kind = is_kind(first);
        let split = rest.split_once('=');
        // `NOISE DEP: 0.5` would otherwise be skipped, and the circuit run without its noise
        if kind && split.is_none_or(|(key, _)| key.contains(':')) {
            let meant = match rest.split_once(':') {
                Some((key, value)) if split.is_none() => {
                    format!("NOISE {} = {}", key.trim(), value.trim())
                }
                _ if matches!(first.to_ascii_uppercase().as_str(), "T1" | "T2" | "TIME") => {
                    format!("NOISE {} = 100us", first.to_ascii_uppercase())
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
            let Some((key, value)) = text.split_once('=').filter(|_| is_kind(first)) else {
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
        if calibration::is_chip_name(&quoted.to_ascii_lowercase()) {
            return self.chip(&quoted.to_ascii_lowercase(), Some(no));
        }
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
            // `--noise ibm_fez` is the chip, unless a file (not a folder) has that name
            Some(name) if calibration::is_chip_name(&name) && !Path::new(&name).is_file() => {
                self.chip(&name, None)
            }
            Some(name) => self.file(Path::new(&name), &name, None, sink),
            None => Some(()),
        }
    }

    /// `NOISE FROM ibm_fez`.
    fn chip(&mut self, name: &str, line: Option<usize>) -> Option<()> {
        let from = line.map_or_else(
            || "--noise".to_string(),
            |n| format!("NOISE FROM on line {n}"),
        );
        let stop = |why: String| {
            let msg = format!("Error: {from}: {why}");
            set_fail(format!("{}\n", paint(RED, &msg)));
        };
        match &self.chip {
            Some((c, _)) if c.name() == name => Some(()),
            Some((c, _)) => {
                stop(format!(
                    "the noise is already that of {}: a circuit runs on one chip",
                    c.name()
                ));
                None
            }
            None => match Chipped::load(name) {
                Ok(c) => {
                    self.chip = Some((Rc::new(c), line));
                    Some(())
                }
                Err(e) => {
                    stop(e);
                    None
                }
            },
        }
    }

    /// The chip whose noise the circuit has, and its line.
    pub fn chip_used(&self) -> Option<(&Chipped, Option<usize>)> {
        self.chip.as_ref().map(|(c, line)| (&**c, *line))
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
        // channels first, as for the circuit: a rate may name one defined further down
        for (k, raw) in text.lines().enumerate() {
            let line = strip_comment(raw);
            if let Some(def) = line.strip_prefix("KRAUS:") {
                let at = At::File {
                    name,
                    line: k + 1,
                    import,
                };
                self.kraus(def, k + 1, &at)?;
            }
        }
        for (k, raw) in text.lines().enumerate() {
            let line = strip_comment(raw);
            let at = At::File {
                name,
                line: k + 1,
                import,
            };
            if line.is_empty() || line.starts_with("KRAUS:") {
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
            let Some((key, value)) = entry.split_once('=').filter(|_| is_kind(first)) else {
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

    /// A `KRAUS:` line of the circuit.
    pub fn channel_line(&mut self, def: &str, no: usize) -> Option<()> {
        check_depth(def, no)?;
        self.kraus(def, no, &At::Circuit(no))
    }

    fn kraus(&mut self, def: &str, line: usize, at: &At) -> Option<()> {
        check_depth(def, line)?;
        let channel = match Channel::parse(def) {
            Ok(c) => c,
            Err(why) => {
                at.fail(|on| format!("KRAUS{on} {why}"));
                return None;
            }
        };
        match self.rules.channels.iter().find(|c| c.name == channel.name) {
            Some(c) if *c == channel => {}
            Some(_) => {
                let shown = at.quote(&channel.name);
                at.fail(|on| {
                    format!(
                        "KRAUS{on} defines{shown} again with other operators: give it its own name"
                    )
                });
                return None;
            }
            None => {
                if self.rules.channels.len() >= MAX_CHANNELS {
                    at.fail(|on| format!("KRAUS{on}: more than {MAX_CHANNELS} channels"));
                    return None;
                }
                self.rules.channels.push(channel);
            }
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
        if kind == "T1" || kind == "T2" || kind == "TIME" {
            return self.time(&kind, &rest, list, value, at, sink);
        }
        // `MEAS_ERROR` may give two rates: 0 read as 1, then 1 read as 0
        let mut words = value.split_whitespace();
        let two = match (words.next(), words.next(), words.next()) {
            (Some(a), Some(b), None)
                if kind == "MEAS_ERROR" && number(a).is_some() && number(b).is_some() =>
            {
                Some((a, b))
            }
            _ => None,
        };
        let (value, second) = two.map_or((value, None), |(a, b)| (a, Some(b)));
        let rate = |value: &str| -> Option<f64> {
            let Some(v) = number(value) else {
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
            Some(v)
        };
        let v = rate(value)?;
        let v1 = match second {
            Some(s) => rate(s)?,
            None => v,
        };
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
        let mut rest = rest;
        let (kind_id, label) = match kind.as_str() {
            "IDLE" => (Kind::Idle, "Idle noise".to_string()),
            "DEP2" => (Kind::Dep2, "Two-qubit depolarization".to_string()),
            "CHANNEL" => {
                if rest.is_empty() {
                    at.fail(|on| {
                        format!("NOISE CHANNEL{on} needs the name of a KRAUS channel: write 'NOISE CHANNEL NAME = p'")
                    });
                    return None;
                }
                let name = rest.remove(0);
                let Some(i) = self.rules.channels.iter().position(|c| c.name == name) else {
                    let shown = at.quote(name);
                    at.fail(|on| {
                        format!(
                            "NOISE CHANNEL{on} names no channel{shown}: define it with 'KRAUS: NAME = [a b c d] [e f g h]'"
                        )
                    });
                    return None;
                };
                (Kind::Channel(i), format!("Noise channel {name}"))
            }
            _ => {
                let (id, label) = kind_of(&kind)?;
                (id, label.to_string())
            }
        };
        let form = || match kind_id {
            Kind::Idle => "'NOISE IDLE = p' or 'NOISE IDLE [0] = p'".to_string(),
            Kind::Dep2 => "'NOISE DEP2 = p' or 'NOISE DEP2 CNOT = p'".to_string(),
            _ => format!("'NOISE {kind} = p', 'NOISE {kind} CNOT = p' or 'NOISE {kind} [0] = p'"),
        };
        if rest.len() > 1 {
            at.fail(|on| format!("NOISE {kind}{on} takes one gate: write {}", form()));
            return None;
        }
        let gate = match rest.first() {
            None => None,
            Some(&name) => {
                if matches!(kind_id, Kind::Meas | Kind::Idle) {
                    let p = match at {
                        At::Circuit(_) => value,
                        At::File { .. } => "p",
                    };
                    at.fail(|on| {
                        format!("NOISE {kind}{on} takes a qubit, not a gate: write 'NOISE {kind} [0] = {p}'")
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
        let joint = match kind_id {
            Kind::Dep2 => true,
            Kind::Channel(i) => self.rules.channels[i].qubits == 2,
            _ => false,
        };
        if joint && list.is_some() {
            at.fail(|on| {
                format!("NOISE {kind}{on} is one error on both qubits of a gate, so it takes a gate and no qubit: write 'NOISE {kind}{} CNOT = p'", if kind == "CHANNEL" { " NAME" } else { "" })
            });
            return None;
        }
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
        let mut said = label;
        if let Some((_, name)) = &gate {
            said = format!("{said} for {name}");
        }
        if let Some(q) = &qubits {
            let q: Vec<String> = q.iter().map(usize::to_string).collect();
            said = format!("{said} on qubit [{}]", q.join(","));
        }
        let values = match second {
            Some(_) => format!("{} {}", java_double(v), java_double(v1)),
            None => java_double(v),
        };
        sink.prelude.push_str(&format!("{said} set to: {values}\n"));
        if kind_id == Kind::Dep2 && v > 15.0 / 16.0 {
            let shown = format!("NOISE {key}");
            let w = format!(
                "Warning: {shown}{}: above 15/16 a two-qubit depolarizing error mixes less again\n",
                at.on()
            );
            PARSE_WARNINGS.with(|all| all.borrow_mut().push_str(&w));
        }
        if kind_id.plain() && gate.is_none() && qubits.is_none() {
            *self.noise.slot(kind_id) = v;
            if kind_id == Kind::Meas {
                self.noise.meas1 = v1;
            }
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
                p1: v1,
            });
            if self.rules.list.len() > MAX_RULES {
                at.fail(|on| format!("NOISE{on}: more than {MAX_RULES} different rates"));
                return None;
            }
        }
        Some(())
    }

    /// `NOISE T1 [qubits] = 100us`, `T2`, and `NOISE TIME what [qubits] = 32ns`.
    fn time(
        &mut self,
        kind: &str,
        rest: &[&str],
        list: Option<&str>,
        value: &str,
        at: &At,
        sink: &mut Sink,
    ) -> Option<()> {
        let example = if kind == "TIME" {
            "NOISE TIME 2Q = 68ns"
        } else if kind == "T1" {
            "NOISE T1 = 100us"
        } else {
            "NOISE T2 = 80us"
        };
        // a gate may take no time at all (a virtual `Rz`); a T1 of zero is no T1
        let Some(ns) = channels::parse_time(value).filter(|&t| t > 0.0 || kind == "TIME") else {
            let shown = at.quote(value);
            at.fail(|on| {
                format!("NOISE {kind}{on} needs a time with its unit (ns, us or ms), such as '{example}', not{shown}{}", if shown.is_empty() { " what it has" } else { "" })
            });
            return None;
        };
        self.own_time
            .get_or_insert_with(|| (format!("NOISE {kind}"), at.on()));
        let what = match (kind, rest) {
            ("TIME", [name]) => Some(match name.to_ascii_uppercase().as_str() {
                "1Q" => Timed::Size(1),
                "2Q" => Timed::Size(2),
                "3Q" => Timed::Size(3),
                "MEAS" | "MEASURE" => Timed::Meas,
                _ => match gate_named(name) {
                    Some(g) => Timed::Gate(g),
                    None => {
                        let shown = at.quote(name);
                        at.fail(|on| {
                            format!("NOISE TIME{on} names no gate{shown}: write 1Q, 2Q, 3Q, MEAS or a gate such as H or CNOT")
                        });
                        return None;
                    }
                },
            }),
            ("TIME", _) => {
                at.fail(|on| {
                    format!("NOISE TIME{on} needs what takes that long: write '{example}', or 1Q, 3Q, MEAS or a gate in place of 2Q")
                });
                return None;
            }
            (_, []) => None,
            _ => {
                at.fail(|on| {
                    format!("NOISE {kind}{on} takes a qubit, not a gate: write 'NOISE {kind} [0] = 100us'")
                });
                return None;
            }
        };
        let qubits = match list {
            None => None,
            Some(l) => {
                let read = sink.scope.apply(l)?;
                let Some(q) = parse_list(read.trim()).filter(|q| !q.is_empty()) else {
                    at.fail(|on| {
                        format!("NOISE {kind}{on} needs qubit numbers, such as [0] or [0,1]")
                    });
                    return None;
                };
                Some(q)
            }
        };
        let mut said = match &what {
            None => kind.to_string(),
            Some(Timed::Size(n)) => format!("Gate time {n}Q"),
            Some(Timed::Meas) => "Readout time".into(),
            Some(Timed::Gate(_)) => format!("Gate time {}", rest[0]),
        };
        if let Some(q) = &qubits {
            let q: Vec<String> = q.iter().map(usize::to_string).collect();
            said = format!("{said} on qubit [{}]", q.join(","));
        }
        sink.prelude
            .push_str(&format!("{said} set to: {}\n", channels::show_time(ns)));
        let too_many =
            |at: &At| at.fail(|on| format!("NOISE{on}: more than {MAX_RULES} different rates"));
        let circuit_line = match *at {
            At::Circuit(line) => Some(line),
            At::File { .. } => None,
        };
        if let Some(what) = what {
            // the qubits of a TIME line are one gate's: which of them is which does not matter
            let mut qubits = qubits;
            if let Some(q) = &mut qubits {
                q.sort_unstable();
            }
            if matches!(what, Timed::Size(_)) && qubits.is_some() {
                at.fail(|on| {
                    format!("NOISE TIME{on}: 1Q, 2Q and 3Q are for every gate of that size; for some qubits name the gate, as in 'NOISE TIME CNOT [0,1] = 250ns'")
                });
                return None;
            }
            if let Some(line) = circuit_line {
                self.timed_line.get_or_insert(line);
                let gate = match &what {
                    Timed::Gate(g) => Some((g.clone(), rest[0].to_string())),
                    _ => None,
                };
                let shown = format!("NOISE TIME {}", rest[0]);
                for &q in qubits.iter().flatten() {
                    self.named.push(Named {
                        line,
                        shown: shown.clone(),
                        gate: gate.clone(),
                        qubit: Some(q),
                    });
                }
                if qubits.is_none() && gate.is_some() {
                    self.named.push(Named {
                        line,
                        shown,
                        gate,
                        qubit: None,
                    });
                }
            }
            // a list of readout qubits is each of them; a gate's list is its qubits
            let each = match (&what, &qubits) {
                (Timed::Meas, Some(q)) => q.iter().map(|&q| Some(vec![q])).collect(),
                _ => vec![qubits],
            };
            for qubits in each {
                let time = Time {
                    what: what.clone(),
                    qubits,
                    ns,
                };
                if let Some(line) = circuit_line
                    && !matches!(time.what, Timed::Size(_))
                    && time.qubits.is_some()
                {
                    let shown = format!("NOISE TIME {}", rest[0]);
                    self.timed.push((line, shown, time.clone()));
                }
                let times = &mut self.rules.times;
                match times
                    .iter_mut()
                    .find(|t| t.what == time.what && t.qubits == time.qubits)
                {
                    Some(t) => *t = time,
                    None => times.push(time),
                }
                if self.timed.len() > MAX_RULES {
                    break;
                }
            }
            if self.rules.times.len() > MAX_RULES || self.timed.len() > MAX_RULES {
                too_many(at);
                return None;
            }
            return Some(());
        }
        let id = if kind == "T1" { Kind::T1 } else { Kind::T2 };
        for qubit in qubits.map_or_else(|| vec![None], |q| q.into_iter().map(Some).collect()) {
            if let (Some(line), Some(_)) = (circuit_line, qubit) {
                self.named.push(Named {
                    line,
                    shown: format!("NOISE {kind}"),
                    gate: None,
                    qubit,
                });
            }
            self.relaxed.retain(|r| (r.0, r.1) != (id, qubit));
            self.relaxed.push((id, qubit, at.on()));
            self.rules.set(Rule {
                kind: id,
                gate: None,
                qubit,
                p: ns,
                p1: ns,
            });
            if self.rules.list.len() > MAX_RULES {
                too_many(at);
                return None;
            }
        }
        Some(())
    }

    /// `T2` can be at most `2 T1`: checked for each qubit a line names, and for the others.
    fn check_relaxation(&self, qubits: usize) -> Option<()> {
        let mut seen: Vec<usize> = self
            .relaxed
            .iter()
            .filter_map(|r| r.1)
            .filter(|&q| q < qubits)
            .collect();
        seen.sort_unstable();
        seen.dedup();
        let other = (0..qubits).find(|q| seen.binary_search(q).is_err());
        for q in seen.iter().copied().chain(other) {
            let (Some(t1), Some(t2)) = (
                self.rules.rate(Kind::T1, None, q),
                self.rules.rate(Kind::T2, None, q),
            ) else {
                continue;
            };
            if t2 > 2.0 * t1 * (1.0 + 1e-12) {
                let line = |kind| {
                    let own =
                        |at: Option<usize>| self.relaxed.iter().find(|r| r.0 == kind && r.1 == at);
                    own(Some(q))
                        .or_else(|| own(None))
                        .map_or("", |r| r.2.as_str())
                };
                let msg = format!(
                    "Error: NOISE T2 = {}{} is more than twice NOISE T1 = {}{} for qubit {q}: T2 can be at most {}",
                    channels::show_time(t2),
                    line(Kind::T2),
                    channels::show_time(t1),
                    line(Kind::T1),
                    channels::show_time(2.0 * t1),
                );
                set_fail(format!("{}\n", paint(RED, &msg)));
                return None;
            }
        }
        Some(())
    }

    /// `DEP2` and two-qubit channels are errors of two qubits: a gate on more of them, or a
    /// rate for a gate on one, is refused rather than guessed at.
    fn check_joint(&self, ops: &[Op]) -> Option<()> {
        for o in ops {
            if let Some(c) = &o.cond {
                self.check_joint(&c.body)?;
                continue;
            }
            if o.measure || o.info.is_some() {
                continue;
            }
            let Some(size) = channels::groups(o).first().map(Vec::len) else {
                continue;
            };
            if size == 2 {
                continue;
            }
            let joint = self.rules.channels.iter().enumerate();
            let kinds = joint
                .filter(|(_, c)| c.qubits == 2)
                .map(|(i, c)| (Kind::Channel(i), format!("CHANNEL {}", c.name)))
                .chain([(Kind::Dep2, "DEP2".to_string())]);
            for (kind, name) in kinds {
                let Some(r) = self.rules.rule(kind, Some(o), usize::MAX) else {
                    continue;
                };
                // a rate for every gate passes a one-qubit gate by
                if r.p > 0.0 && (size > 2 || r.gate.is_some()) {
                    let msg = format!(
                        "Error: NOISE {name} is a two-qubit error, but the gate on line {} acts on {size} qubit(s): give it to two-qubit gates only, as in 'NOISE {name} CNOT = p'",
                        o.line
                    );
                    set_fail(format!("{}\n", paint(RED, &msg)));
                    return None;
                }
            }
        }
        Some(())
    }

    /// Once the circuit is read: warns of its lines that name a qubit or a gate it does not
    /// have (a noise file may: one file serves many circuits).
    pub fn check(&mut self, ops: &[Op], qubits: usize, chip: bool) -> Option<()> {
        fn any(ops: &[Op], gate: &Gate) -> bool {
            ops.iter().any(|o| match &o.cond {
                Some(c) => any(&c.body, gate),
                None => !o.measure && o.info.is_none() && gate.is(o),
            })
        }
        // a rate of 0 for one gate matters too, when it takes that gate out of a global rate
        let plain = self.rules.list.iter().any(|r| r.kind.plain());
        let global = Noise {
            timed: false,
            joint: false,
            ..self.noise
        }
        .any();
        self.noise.narrow = plain && (global || self.rules.noisy());
        self.noise.timed = self
            .rules
            .any_of(|k| matches!(k, Kind::T1 | Kind::T2 | Kind::Idle));
        self.noise.joint = self
            .rules
            .any_of(|k| matches!(k, Kind::Dep2 | Kind::Channel(_)));
        if let Some((c, _)) = &self.chip {
            if let Some((what, on)) = &self.own_time {
                let msg = format!(
                    "Error: {what}{on} does not go with the noise of {}, which has its own times for every qubit and gate: remove one of the two",
                    c.name()
                );
                set_fail(format!("{}\n", paint(RED, &msg)));
                return None;
            }
            self.noise.chip = true;
            self.noise.timed = true;
            self.rules.chip = Some(c.clone());
        }
        self.check_relaxation(qubits)?;
        if self.noise.joint {
            self.check_joint(ops)?;
        }
        if let Some(line) = self.timed_line
            && !self.rules.any_of(|k| matches!(k, Kind::T1 | Kind::T2))
        {
            PARSE_WARNINGS.with(|w| {
                w.borrow_mut().push_str(&format!(
                    "Warning: NOISE TIME on line {line} changes nothing without NOISE T1 or NOISE T2\n"
                ));
            });
        }
        // whether a `NOISE TIME` line's qubits are those of some gate (or readout) it names
        fn timed_any(ops: &[Op], what: &Timed, qubits: &[usize]) -> bool {
            ops.iter().any(|o| match &o.cond {
                Some(c) => timed_any(&c.body, what, qubits),
                None if o.info.is_some() => false,
                None => match what {
                    Timed::Meas => o.measure && qubits.iter().all(|q| o.targets.contains(q)),
                    Timed::Gate(g) => {
                        !o.measure
                            && g.is(o)
                            && channels::groups(o).into_iter().any(|mut group| {
                                group.sort_unstable();
                                group == qubits
                            })
                    }
                    Timed::Size(_) => true,
                },
            })
        }
        // on a chip a routing SWAP is three CNOTs, on whichever qubits the router moves
        let swapped = |g: &Gate| chip && g.controls == Some(1) && g.base == "X";
        let mut said: Vec<String> = Vec::new();
        for (line, shown, t) in &self.timed {
            let wanted = t.qubits.as_deref().unwrap_or_default();
            // a qubit or a gate the circuit does not have at all is warned of below
            let known = wanted.iter().all(|&q| q < qubits)
                && match &t.what {
                    Timed::Gate(g) => any(ops, g),
                    _ => true,
                };
            let routed = matches!(&t.what, Timed::Gate(g) if swapped(g));
            if known && !routed && !timed_any(ops, &t.what, wanted) {
                let list: Vec<String> = wanted.iter().map(usize::to_string).collect();
                let w = format!(
                    "Warning: {shown} on line {line} is for no gate or readout on qubit [{}]: that time changes nothing\n",
                    list.join(",")
                );
                if !said.contains(&w) {
                    said.push(w);
                }
            }
        }
        for n in &self.named {
            let (line, shown) = (n.line, &n.shown);
            let why =
                if let Some(q) = n.qubit.filter(|&q| q >= qubits) {
                    let used = match qubits {
                        1 => "qubit 0".to_string(),
                        _ => format!("qubits 0 to {}", qubits - 1),
                    };
                    format!("names qubit {q}, but the circuit uses {used}")
                } else if let Some((_, name)) = n.gate.as_ref().filter(|(g, _)| {
                    !any(ops, g) && !(shown.starts_with("NOISE TIME") && swapped(g))
                }) {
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
        Some(())
    }
}

/// A rate as it is written: a number (noise values stay f32-parsed, ADR-055) or an expression.
fn number(value: &str) -> Option<f64> {
    value
        .parse::<f32>()
        .ok()
        .filter(|_| value.bytes().any(|b| b.is_ascii_digit()))
        .map(f64::from)
        .or_else(|| {
            let text = noise_word(value)?;
            let v = eval_entry(&text).filter(|v| v.im == 0.0)?;
            Some(f64::from(v.re as f32))
        })
}
