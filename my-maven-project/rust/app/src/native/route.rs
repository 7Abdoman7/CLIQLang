//! `CHIP` and `MAP`: a circuit on a chip shape, the SWAPs that costs, and how to show them
//! (ADR-068).
//!
//! A routing SWAP moves a qubit on the chip and changes nothing else: the simulators keep the
//! circuit's own numbering, so the state and the counts are the same with or without a chip.
//! The router looks ahead (`route/look.rs`), or searches for the fewest SWAPs on a small chip
//! (`route/exact.rs`); both keep the gates in the source's order (ADR-069). The first router,
//! which walks one qubit along a shortest path, is kept for `cliq map --compare`.
//! Inside an `if`/`while` body, and in a `for` loop with `break`/`continue`, the SWAPs are
//! undone at the end so that the mapping afterwards is the same whatever ran.

use super::limits::MAX_ROUTED_QUBITS;
use std::cell::{Cell, RefCell};
use std::collections::{BTreeSet, HashMap};
use std::fmt::Write as _;
use std::rc::Rc;

use super::api::{CompareRow, MapStep, Mapping, Program};
use super::hw::{self, config::Provider, lower::Graph};
use super::json::Json;
use super::{Circuit, Cond, Op, Register, ibm_maps};

mod exact;
mod files;
mod look;
mod routed;

use look::{Distances, Layout, Params, Random};

pub(super) use files::{Folder, below, copy_of, folder, leaves, original};
pub use look::Minimize;

/// The most chip qubits a shape may have.
const MAX_CHIP: usize = 1024;
/// `full N` has N(N-1)/2 links.
const MAX_FULL: usize = 128;

const SHAPES: [(&str, &str); 7] = [
    ("line N", "N qubits in a row"),
    ("ring N", "N qubits in a circle"),
    ("grid RxC", "R rows of C qubits, joined to their neighbours"),
    ("star N", "N qubits, all joined to qubit 0 only"),
    ("full N", "N qubits, every pair joined (never needs a SWAP)"),
    (
        "links 0-1, 1-2",
        "your own chip, one a-b pair per joined pair",
    ),
    (
        "device 0-1, 1-2, 3",
        "a device's own numbers: a number alone has no link, one left out is no qubit",
    ),
];

/// The most SWAPs one circuit is routed with: a long loop on a long chip would otherwise take
/// all the memory.
const MAX_SWAPS: usize = 100_000;

thread_local! {
    /// The chip and start of each qubit that a prompt session shows, while one of its hardware
    /// commands runs.
    static SCREEN: RefCell<Option<(String, Vec<usize>)>> = const { RefCell::new(None) };
    /// What `map minimize` set in that session.
    static SCREEN_MINIMIZE: Cell<Minimize> = const { Cell::new(Minimize::Swaps) };
    /// Set while a circuit is read with a chip or mapping given from outside: the file's own
    /// lines are then not checked against the circuit, [`resolve`] does that.
    static OUTSIDE: Cell<bool> = const { Cell::new(false) };
    /// Set with it when the chip is the one given from outside.
    static OUTSIDE_CHIP: Cell<bool> = const { Cell::new(false) };
}

// ---- Chips ------------------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Shape {
    Line,
    Ring,
    Grid(usize, usize),
    Star,
    Full,
    Links,
    Ibm,
    /// From a file: device numbers kept, so some may be unjoined.
    File,
}

#[derive(Debug)]
pub(super) struct Chip {
    pub name: String,
    pub n: usize,
    /// Each joined pair once, smaller number first, sorted.
    pub links: Vec<(usize, usize)>,
    shape: Shape,
    /// The file it was read from.
    pub source: Option<std::path::PathBuf>,
    /// Of a chip that keeps device numbers: the qubits it names that may have no link.
    pub lone: Vec<usize>,
}

fn known() -> String {
    let shapes: Vec<&str> = SHAPES.iter().map(|s| s.0).collect();
    let ibm: Vec<&str> = ibm_maps::IBM.iter().map(|m| m.0).collect();
    format!(
        "Use {}, or one of {} (cliq map --chips)",
        shapes.join(", "),
        ibm.join(", ")
    )
}

fn tidy(edges: impl IntoIterator<Item = (usize, usize)>) -> Vec<(usize, usize)> {
    let set: BTreeSet<(usize, usize)> = edges
        .into_iter()
        .filter(|(a, b)| a != b)
        .map(|(a, b)| (a.min(b), a.max(b)))
        .collect();
    set.into_iter().collect()
}

impl Chip {
    /// A chip from the words after `CHIP`.
    pub(super) fn parse(text: &str) -> Result<Chip, String> {
        let text = text.trim();
        let (word, rest) = text
            .split_once(char::is_whitespace)
            .map_or((text, ""), |(a, b)| (a, b.trim()));
        let word = word.to_ascii_lowercase();
        let number = |s: &str, most: usize| -> Result<usize, String> {
            s.trim()
                .parse::<usize>()
                .ok()
                .filter(|&n| (1..=most).contains(&n))
                .ok_or_else(|| {
                    format!("{word} needs a number of qubits from 1 to {most}, not '{s}'")
                })
        };
        let make = |name: String, n: usize, links: Vec<(usize, usize)>, shape: Shape| Chip {
            name,
            n,
            links: tidy(links),
            shape,
            source: None,
            lone: Vec::new(),
        };
        Ok(match word.as_str() {
            "line" => {
                let n = number(rest, MAX_CHIP)?;
                let links = (1..n).map(|i| (i - 1, i)).collect();
                make(format!("line {n}"), n, links, Shape::Line)
            }
            "ring" => {
                let n = number(rest, MAX_CHIP)?;
                let links = (0..n).map(|i| (i, (i + 1) % n)).collect();
                make(format!("ring {n}"), n, links, Shape::Ring)
            }
            "star" => {
                let n = number(rest, MAX_CHIP)?;
                let links = (1..n).map(|i| (0, i)).collect();
                make(format!("star {n}"), n, links, Shape::Star)
            }
            "full" => {
                let n = number(rest, MAX_FULL)?;
                let links = (0..n)
                    .flat_map(|a| (a + 1..n).map(move |b| (a, b)))
                    .collect();
                make(format!("full {n}"), n, links, Shape::Full)
            }
            "grid" => {
                let parts: Vec<&str> = rest.split(['x', 'X']).map(str::trim).collect();
                let size = match parts.as_slice() {
                    [r, c] => r.parse::<usize>().ok().zip(c.parse::<usize>().ok()),
                    _ => None,
                };
                let Some((r, c)) = size.filter(|&(r, c)| {
                    r > 0 && c > 0 && r.checked_mul(c).is_some_and(|n| n <= MAX_CHIP)
                }) else {
                    return Err(format!(
                        "grid is written RxC with at most {MAX_CHIP} qubits, for example grid 2x3, not '{rest}'"
                    ));
                };
                let mut links = Vec::new();
                for i in 0..r * c {
                    if i % c + 1 < c {
                        links.push((i, i + 1));
                    }
                    if i + c < r * c {
                        links.push((i, i + c));
                    }
                }
                make(format!("grid {r}x{c}"), r * c, links, Shape::Grid(r, c))
            }
            "links" => {
                let mut links = Vec::new();
                for pair in rest.split(',').map(str::trim).filter(|p| !p.is_empty()) {
                    let ends = pair.split_once('-').and_then(|(a, b)| {
                        a.trim()
                            .parse::<usize>()
                            .ok()
                            .zip(b.trim().parse::<usize>().ok())
                    });
                    match ends {
                        Some((a, b)) if a != b && a < MAX_CHIP && b < MAX_CHIP => {
                            links.push((a, b));
                        }
                        _ => {
                            return Err(format!(
                                "links are pairs of two different chip qubits below {MAX_CHIP}, like links 0-1, 1-2, not '{pair}'"
                            ));
                        }
                    }
                }
                let Some(n) = links.iter().map(|&(a, b)| a.max(b) + 1).max() else {
                    return Err("links needs pairs, for example links 0-1, 1-2".to_string());
                };
                let links = tidy(links);
                let list: Vec<String> = links.iter().map(|(a, b)| format!("{a}-{b}")).collect();
                make(format!("links {}", list.join(", ")), n, links, Shape::Links)
            }
            "device" => {
                let mut links = Vec::new();
                let mut lone = Vec::new();
                let qubit = |s: &str| s.trim().parse::<usize>().ok().filter(|&q| q < MAX_CHIP);
                for item in rest.split(',').map(str::trim).filter(|p| !p.is_empty()) {
                    match item.split_once('-') {
                        Some((a, b)) => match qubit(a).zip(qubit(b)) {
                            Some((a, b)) if a != b => links.push((a, b)),
                            _ => return Err(files::device_item(item)),
                        },
                        None => lone.push(qubit(item).ok_or_else(|| files::device_item(item))?),
                    }
                }
                let highest = links
                    .iter()
                    .flat_map(|&(a, b)| [a, b])
                    .chain(lone.iter().copied());
                let Some(n) = highest.max().map(|q| q + 1) else {
                    return Err(
                        "device needs pairs and qubits, for example device 0-1, 1-2, 3".into(),
                    );
                };
                let links = tidy(links);
                let mut items: Vec<String> =
                    links.iter().map(|(a, b)| format!("{a}-{b}")).collect();
                items.extend(lone.iter().map(usize::to_string));
                let mut chip = make(
                    format!("device {}", items.join(", ")),
                    n,
                    links,
                    Shape::File,
                );
                chip.lone = lone;
                chip
            }
            _ if word.starts_with("ibm") && rest.is_empty() => Chip::ibm(&word)?,
            _ if files::names_file(text) => {
                return Err(format!(
                    "unknown chip '{text}': write 'file {text}' for a chip file"
                ));
            }
            _ => return Err(format!("unknown chip '{text}'. {}", known())),
        })
    }

    /// The map saved by `cliq devices`, else the bundled one.
    fn ibm(name: &str) -> Result<Chip, String> {
        let saved = hw::cached_spec(Provider::Ibm, name).and_then(|s| s.edges.zip(s.qubits));
        let found = saved.or_else(|| hw::bundled_map(name));
        let Some((edges, n)) = found else {
            return Err(format!(
                "no map of '{name}' is bundled or saved (cliq devices ibm:{name} saves it). {}",
                known()
            ));
        };
        let n = n.min(MAX_CHIP);
        Ok(Chip {
            name: name.to_string(),
            n,
            links: tidy(edges.into_iter().filter(|&(a, b)| a < n && b < n)),
            shape: Shape::Ibm,
            source: None,
            lone: Vec::new(),
        })
    }

    /// An IBM chip with the links that noise data says work.
    pub(super) fn calibrated(name: &str, n: usize, links: Vec<(usize, usize)>) -> Chip {
        Chip {
            name: name.to_string(),
            n: n.min(MAX_CHIP),
            links: tidy(links),
            shape: Shape::Ibm,
            source: None,
            lone: Vec::new(),
        }
    }

    pub(super) fn graph(&self) -> Graph {
        Graph::new(self.n, &self.links)
    }

    /// Integer drawing places (column, row) of the shapes that lie on a text grid.
    fn cells(&self) -> Option<Vec<(usize, usize)>> {
        match self.shape {
            Shape::Line => Some((0..self.n).map(|i| (i, 0)).collect()),
            Shape::Grid(_, c) => Some((0..self.n).map(|i| (i % c, i / c)).collect()),
            // Noise data drops broken links, which would hide the rows: place the qubits
            // by the chip's full map.
            Shape::Ibm => {
                let full = Chip::ibm(&self.name).ok().filter(|full| full.n == self.n);
                heavy_hex(&full.as_ref().unwrap_or(self).graph())
            }
            _ => None,
        }
    }

    /// Where to draw each qubit, x and y in 0..=1.
    pub(super) fn positions(&self) -> Vec<(f64, f64)> {
        if let Some(cells) = self.cells() {
            let wide = cells.iter().map(|c| c.0).max().unwrap_or(0);
            let high = cells.iter().map(|c| c.1).max().unwrap_or(0);
            let at = |v: usize, most: usize| {
                if most == 0 {
                    0.5
                } else {
                    v as f64 / most as f64
                }
            };
            return cells
                .iter()
                .map(|&(x, y)| (at(x, wide), at(y, high)))
                .collect();
        }
        let circle = |i: usize, of: usize| {
            let a = std::f64::consts::TAU * i as f64 / of.max(1) as f64;
            let round = |v: f64| (v * 1e6).round() / 1e6;
            (round(0.5 + 0.5 * a.sin()), round(0.5 - 0.5 * a.cos()))
        };
        match self.shape {
            Shape::Star => (0..self.n)
                .map(|i| {
                    if i == 0 {
                        (0.5, 0.5)
                    } else {
                        circle(i - 1, self.n - 1)
                    }
                })
                .collect(),
            _ => (0..self.n).map(|i| circle(i, self.n)).collect(),
        }
    }
}

/// The rows of a heavy-hex chip: runs of consecutive numbers are rows, the single qubits
/// between them join a row to the next, and fix where that one starts. `None` when the map
/// does not look like that.
fn heavy_hex(g: &Graph) -> Option<Vec<(usize, usize)>> {
    let mut runs: Vec<(usize, usize)> = Vec::new();
    let mut start = 0;
    for i in 1..=g.n {
        if i == g.n || !g.linked(i - 1, i) {
            runs.push((start, i));
            start = i;
        }
    }
    let mut at: Vec<Option<(i64, usize)>> = vec![None; g.n];
    let mut row = 0;
    let mut last_was_row = false;
    for &(a, b) in &runs {
        if b - a > 2 {
            // a row: placed under the connector above it, the first one at 0
            let offset = (a..b)
                .find_map(|q| {
                    g.adj[q]
                        .iter()
                        .filter(|&&c| c < a)
                        .find_map(|&c| at[c].map(|(x, _)| x - (q - a) as i64))
                })
                .unwrap_or(0);
            if a > 0 {
                row += 1;
            }
            for q in a..b {
                at[q] = Some((offset + (q - a) as i64, row));
            }
            last_was_row = true;
        } else {
            if last_was_row {
                row += 1;
            }
            last_was_row = false;
            for q in a..b {
                let x = g.adj[q].iter().filter(|&&c| c < a).find_map(|&c| at[c])?.0;
                at[q] = Some((x, row));
            }
        }
    }
    let min = at.iter().flatten().map(|p| p.0).min()?;
    at.into_iter()
        .map(|p| p.map(|(x, y)| ((x - min) as usize, y)))
        .collect()
}

pub(super) fn chips() -> Vec<(String, String)> {
    let shapes = SHAPES.iter().map(|&(a, b)| (a.to_string(), b.to_string()));
    let ibm = ibm_maps::IBM.iter().map(|&(name, processor, n, _)| {
        (
            name.to_string(),
            format!(
                "{n} qubits, {processor} (map bundled {})",
                ibm_maps::SNAPSHOT
            ),
        )
    });
    shapes.chain(ibm).collect()
}

// ---- The file's lines -------------------------------------------------------------------------

/// What a circuit file says about its chip.
#[derive(Clone, Default)]
pub(super) struct Design {
    pub chip: Option<Rc<Chip>>,
    /// `MAP` pairs `(circuit qubit, chip qubit)`.
    pub pins: Option<Vec<(usize, usize)>>,
    /// The line of `MAP`.
    pub map_line: usize,
    /// The line of `CHIP`.
    pub chip_line: usize,
    /// `DEFINE` names whose value is a whole number.
    pub defines: Vec<(String, usize)>,
    /// The names among them that the circuit uses as qubits: `(qubit, name)`.
    pub labels: Vec<(usize, String)>,
    /// `NOISE SWAP` and `NOISE LINK`.
    pub noise: SwapNoise,
    /// Why a `CHIP file` line gave no chip, said when one is needed.
    pub chip_error: Option<String>,
    /// The file a `CHIP file` line names, which nothing may write over.
    pub chip_file: Option<std::path::PathBuf>,
}

/// The chance of an error after a routing SWAP (ADR-070).
#[derive(Clone, Default)]
pub(super) struct SwapNoise {
    /// `NOISE SWAP = p` and its line.
    all: Option<(f64, usize)>,
    /// `NOISE LINK a-b = p`: the chip qubits (smaller first), `p` and the line.
    links: Vec<((usize, usize), f64, usize)>,
}

/// Where a `SWAP` or `LINK` rate is written: a line of the circuit, or (0) the `--noise` file.
fn written_at(line: usize) -> String {
    if line == 0 {
        "in the --noise file".into()
    } else {
        format!("on line {line}")
    }
}

impl SwapNoise {
    /// Whether the file has no such line.
    pub(super) fn is_empty(&self) -> bool {
        self.all.is_none() && self.links.is_empty()
    }

    /// Whether some SWAP can go wrong.
    pub(super) fn positive(&self) -> bool {
        self.all.is_some_and(|a| a.0 > 0.0) || self.links.iter().any(|l| l.1 > 0.0)
    }

    /// The chance for a SWAP of chip qubits `x` and `y`.
    fn rate(&self, x: usize, y: usize) -> f64 {
        let pair = (x.min(y), x.max(y));
        self.links
            .iter()
            .find(|l| l.0 == pair)
            .map(|l| l.1)
            .or_else(|| self.all.map(|a| a.0))
            .unwrap_or(0.0)
    }

    /// What `draw` lists under the picture: nothing, or one line of items.
    pub(super) fn describe(&self) -> Option<Vec<String>> {
        if !self.positive() {
            return None;
        }
        let number = super::draw::short_number;
        let mut parts = vec!["Noise after every routing SWAP:".to_string()];
        if let Some((p, _)) = self.all {
            parts.push(format!("depolarizing {}", number(p)));
        }
        for &((a, b), p, _) in &self.links {
            parts.push(format!("(link {a}-{b}: {})", number(p)));
        }
        Some(parts)
    }

    /// The line of the first of these lines.
    fn first_line(&self) -> Option<(&'static str, usize)> {
        let all = self.all.iter().map(|a| ("SWAP", a.1));
        let links = self.links.iter().map(|l| ("LINK", l.2));
        all.chain(links).min_by_key(|x| x.1)
    }

    /// Every `NOISE LINK` must be a link of `chip`.
    fn check(&self, chip: &Chip) -> Result<(), String> {
        for &((a, b), _, line) in &self.links {
            if chip.links.binary_search(&(a, b)).is_err() {
                let example = chip
                    .links
                    .first()
                    .map_or_else(String::new, |l| format!(", for example {}-{}", l.0, l.1));
                return Err(format!(
                    "NOISE LINK {}: {a}-{b} is not a link of {}: name two joined chip qubits{example}",
                    written_at(line),
                    files::short(&chip.name)
                ));
            }
        }
        Ok(())
    }
}

/// `CHIP` and `MAP` lines as the parser collects them.
#[derive(Default)]
pub(super) struct Raw {
    chip: Option<(Chip, usize)>,
    /// `CHIP file NAME` and its line, read once the file is parsed.
    file: Option<(String, usize)>,
    map: Option<(String, usize)>,
    noise: SwapNoise,
}

/// The word and the rest of a `CHIP` or `MAP` line; `None` for every other line (a gate line
/// has its brackets right after the name).
pub(super) fn keyword(line: &str) -> Option<(&'static str, &str)> {
    let (word, rest) = line
        .split_once(char::is_whitespace)
        .map_or((line, ""), |(a, b)| (a, b.trim()));
    let word = match word {
        "CHIP" => "CHIP",
        "MAP" => "MAP",
        _ => return None,
    };
    (!rest.starts_with(['[', '('])).then_some((word, rest))
}

impl Raw {
    /// The chip of `NOISE FROM ibm_...`, for a file without a `CHIP` line.
    pub(super) fn set_chip(&mut self, chip: Chip, line: usize) {
        self.chip = Some((chip, line));
    }

    /// Whether the file has a `CHIP` line.
    pub(super) fn has_chip(&self) -> bool {
        self.chip.is_some()
    }

    pub(super) fn line(&mut self, word: &str, rest: &str, no: usize) -> Result<(), String> {
        if word == "CHIP" {
            let first = self.chip.as_ref().map(|c| c.1);
            if let Some(first) = first.or_else(|| self.file.as_ref().map(|f| f.1)) {
                return Err(format!(
                    "line {no}: a second CHIP line (the first is line {first})"
                ));
            }
            if let Some(name) = files::file_word(rest) {
                self.file = Some((name.to_string(), no));
            } else {
                let chip = Chip::parse(rest).map_err(|e| format!("CHIP on line {no}: {e}"))?;
                self.chip = Some((chip, no));
            }
        } else {
            if let Some((_, first)) = self.map {
                return Err(format!(
                    "line {no}: a second MAP line (the first is line {first}): write all pairs on one"
                ));
            }
            self.map = Some((rest.to_string(), no));
        }
        Ok(())
    }

    /// A `NOISE SWAP` (`pair` empty) or `NOISE LINK pair` line with the rate `p`; returns what
    /// the parser says it set. A later line for the same thing wins, as for other `NOISE`.
    pub(super) fn swap_noise(
        &mut self,
        kind: &str,
        pair: &str,
        p: f64,
        defines: &[(String, String)],
        no: usize,
    ) -> Result<String, String> {
        if kind == "SWAP" {
            if !pair.is_empty() {
                return Err(format!(
                    "NOISE SWAP on line {no} takes no qubits: write 'NOISE SWAP = p' for every link, or 'NOISE LINK 0-1 = p' for one"
                ));
            }
            self.noise.all = Some((p, no));
            return Ok("SWAP noise".into());
        }
        let value = |s: &str| -> Option<usize> {
            s.parse().ok().or_else(|| {
                let found = defines.iter().find(|d| d.0 == s);
                found.and_then(|d| d.1.trim().parse().ok())
            })
        };
        let ends = pair
            .split_once('-')
            .and_then(|(a, b)| value(a).zip(value(b)))
            .filter(|(a, b)| a != b);
        let Some((a, b)) = ends else {
            return Err(format!(
                "NOISE LINK on line {no} needs the two chip qubits of a link: write 'NOISE LINK 0-1 = p'"
            ));
        };
        let ends = (a.min(b), a.max(b));
        self.noise.links.retain(|l| l.0 != ends);
        self.noise.links.push((ends, p, no));
        Ok(format!("Noise of SWAPs on link {}-{}", ends.0, ends.1))
    }

    /// The design, once the whole file is read and the circuit has `qubits` qubits.
    pub(super) fn finish<'a>(
        mut self,
        outside: bool,
        defines: &[(String, String)],
        qubits: usize,
        lines: impl Iterator<Item = &'a str>,
    ) -> Result<Design, String> {
        let given = OUTSIDE_CHIP.take();
        let mut chip_error = None;
        let mut chip_file = None;
        if let Some((name, no)) = self.file.take() {
            chip_file = files::beside(&name);
            match files::in_circuit(&name) {
                Ok(chip) => self.chip = Some((chip, no)),
                Err(e) => {
                    let e = format!("CHIP on line {no}: {e}");
                    // a text without a file can still be simulated and drawn
                    if files::has_folder() && !given {
                        return Err(e);
                    }
                    chip_error = Some(e);
                }
            }
        }
        let no_chip_line = self.chip.is_none() && chip_error.is_none();
        if no_chip_line && self.map.is_none() && self.noise.is_empty() {
            return Ok(Design::default());
        }
        if let Some((kind, no)) = self.noise.first_line()
            && no_chip_line
            && !outside
        {
            return Err(format!(
                "NOISE {kind} {} is noise on the SWAPs a chip needs, so it needs a CHIP line: add one, for example 'CHIP line {}', or remove the NOISE {kind} line",
                written_at(no),
                qubits.max(2)
            ));
        }
        let defines: Vec<(String, usize)> = defines
            .iter()
            .filter_map(|(k, v)| v.trim().parse().ok().map(|v| (k.clone(), v)))
            .collect();
        let mut design = Design {
            defines,
            chip_error,
            chip_file,
            ..Design::default()
        };
        if let Some((text, no)) = &self.map {
            let pins =
                parse_pins(text, &design.defines).map_err(|e| format!("MAP on line {no}: {e}"))?;
            design.pins = Some(pins);
            design.map_line = *no;
            if no_chip_line && !outside {
                return Err(format!(
                    "MAP on line {no} needs a CHIP line: add one, for example 'CHIP line {}', or remove the MAP line",
                    qubits.max(2)
                ));
            }
        }
        if let Some((chip, no)) = self.chip {
            design.chip_line = no;
            if !outside {
                check_fits(&chip, qubits).map_err(|e| format!("CHIP on line {no}: {e}"))?;
                if let Some(pins) = &design.pins {
                    check_pins(&chip, qubits, pins)
                        .map_err(|e| format!("MAP on line {}: {e}", design.map_line))?;
                }
            }
            design.chip = Some(Rc::new(chip));
        }
        if let Some(chip) = design.chip.as_ref().filter(|_| !outside) {
            self.noise.check(chip)?;
        }
        design.noise = self.noise;
        design.labels = labels(&design.defines, lines);
        Ok(design)
    }
}

/// `0->2, alice->0`: circuit qubit to chip qubit.
fn parse_pins(text: &str, defines: &[(String, usize)]) -> Result<Vec<(usize, usize)>, String> {
    let value = |s: &str| -> Option<usize> {
        let s = s.trim();
        s.parse()
            .ok()
            .or_else(|| defines.iter().find(|d| d.0 == s).map(|d| d.1))
    };
    let mut pins: Vec<(usize, usize)> = Vec::new();
    for pair in text.split(',').map(str::trim).filter(|p| !p.is_empty()) {
        let ends = pair
            .split_once("->")
            .and_then(|(a, b)| value(a).zip(value(b)));
        let Some((q, p)) = ends else {
            return Err(format!(
                "'{pair}' is not a pair: write circuit qubit -> chip qubit, for example 0->2 (numbers or DEFINE names)"
            ));
        };
        if pins.iter().any(|x| x.0 == q) {
            return Err(format!("circuit qubit {q} is placed twice"));
        }
        if pins.iter().any(|x| x.1 == p) {
            return Err(format!("chip qubit {p} is used twice"));
        }
        pins.push((q, p));
    }
    if pins.is_empty() {
        return Err("it needs pairs like 0->2, 1->0".to_string());
    }
    Ok(pins)
}

fn check_fits(chip: &Chip, qubits: usize) -> Result<(), String> {
    if qubits > chip.n {
        return Err(format!(
            "the chip is too small: {} has {} qubits and the circuit uses {qubits}",
            files::short(&chip.name),
            chip.n
        ));
    }
    Ok(())
}

fn check_pins(chip: &Chip, qubits: usize, pins: &[(usize, usize)]) -> Result<(), String> {
    for &(q, p) in pins {
        if q >= qubits {
            return Err(format!(
                "there is no circuit qubit {q}: the circuit has qubits 0 to {}",
                qubits.saturating_sub(1)
            ));
        }
        if p >= chip.n {
            return Err(format!(
                "there is no chip qubit {p}: {} has qubits 0 to {}",
                files::short(&chip.name),
                chip.n - 1
            ));
        }
    }
    Ok(())
}

/// The `DEFINE` names written alone inside a qubit list.
fn labels<'a>(
    defines: &[(String, usize)],
    lines: impl Iterator<Item = &'a str>,
) -> Vec<(usize, String)> {
    let mut out: Vec<(usize, String)> = Vec::new();
    for line in lines {
        // a `for` header and `range(..)` hold counts, not qubits
        let first = line.split_whitespace().next().unwrap_or("");
        if first.eq_ignore_ascii_case("for") || line.contains("range") {
            continue;
        }
        let mut lists: Vec<&str> = line
            .split('[')
            .skip(1)
            .filter_map(|s| s.split_once(']').map(|p| p.0))
            .collect();
        let pairs;
        if let Some(("MAP", rest)) = keyword(line) {
            pairs = rest.replace("->", ",");
            lists.push(&pairs);
        }
        for item in lists.iter().flat_map(|l| l.split(',')) {
            if let Some((name, q)) = defines.iter().find(|d| d.0 == item.trim())
                && !out.iter().any(|x| x.0 == *q)
            {
                out.push((*q, name.clone()));
            }
        }
    }
    out
}

/// `q0`, or `q0 alice`.
pub(super) fn names(design: &Design, qubits: usize) -> Vec<String> {
    (0..qubits)
        .map(|q| match design.labels.iter().find(|l| l.0 == q) {
            Some((_, name)) => format!("q{q} {name}"),
            None => format!("q{q}"),
        })
        .collect()
}

// ---- Gates on the chip ------------------------------------------------------------------------

fn is_gate(op: &Op) -> bool {
    op.info.is_none() && op.cond.is_none() && !super::is_loop_control_gate(&op.gate)
}

/// The sets of qubits one gate line acts on together: a controlled gate on several targets is
/// one gate per target, and `H [] [0,1]` is two one-qubit gates.
fn groups(op: &Op) -> Vec<Vec<usize>> {
    if !is_gate(op) {
        return Vec::new();
    }
    if !op.measure && (op.big.is_some() || op.gate == "SWAP") {
        return vec![op.controls.iter().chain(&op.targets).copied().collect()];
    }
    op.targets
        .iter()
        .map(|&t| op.controls.iter().copied().chain([t]).collect())
        .collect()
}

fn for_each_group(ops: &[Op], f: &mut impl FnMut(&Op, Vec<usize>)) {
    for op in ops {
        if let Some(c) = &op.cond {
            for_each_group(&c.body, f);
        }
        for g in groups(op) {
            f(op, g);
        }
    }
}

/// Refuses a gate too wide to route: the search grows too fast with the qubits of one gate.
fn check_width(ops: &[Op]) -> Result<(), String> {
    let mut wide = None;
    for_each_group(ops, &mut |op, g| {
        if g.len() > MAX_ROUTED_QUBITS && wide.is_none() {
            wide = Some((op.line, g.len()));
        }
    });
    match wide {
        Some((line, k)) => Err(format!(
            "line {line}: this gate acts on {k} qubits and the router takes at most {MAX_ROUTED_QUBITS} in one gate; write it as smaller gates, or remove the CHIP line"
        )),
        None => Ok(()),
    }
}

/// Pairs of circuit qubits that should be coupled, with how many gates need each.
fn interactions(circuit: &Circuit) -> Vec<(usize, usize, usize)> {
    let mut seen: std::collections::BTreeMap<(usize, usize), usize> = Default::default();
    for_each_group(&circuit.ops, &mut |_, g| {
        // for three or more, joining every other qubit to the target keeps them connected
        if let Some((&t, rest)) = g.split_last() {
            for &c in rest {
                *seen.entry((c.min(t), c.max(t))).or_default() += 1;
            }
        }
    });
    seen.into_iter().map(|((a, b), w)| (a, b, w)).collect()
}

/// Chip distances from `from` (`usize::MAX` where there is no way).
fn distances(g: &Graph, from: usize) -> Vec<usize> {
    let mut d = vec![usize::MAX; g.n];
    d[from] = 0;
    let mut queue = std::collections::VecDeque::from([from]);
    while let Some(x) = queue.pop_front() {
        for &y in &g.adj[x] {
            if d[y] == usize::MAX {
                d[y] = d[x] + 1;
                queue.push_back(y);
            }
        }
    }
    d
}

/// A chip qubit for every circuit qubit, the pinned ones where `pins` says: an exact fit (no
/// SWAPs) when one is found, else greedy.
fn place(circuit: &Circuit, g: &Graph, pins: &[(usize, usize)]) -> Result<Vec<usize>, String> {
    let n = circuit.qubits;
    let weighted = interactions(circuit);
    let edges: Vec<(usize, usize)> = weighted.iter().map(|&(a, b, _)| (a, b)).collect();
    let mut at = vec![usize::MAX; n];
    for &(q, p) in pins {
        at[q] = p;
    }
    let linked: Vec<usize> = (0..n)
        .filter(|q| edges.iter().any(|e| e.0 == *q || e.1 == *q))
        .collect();
    // keeping every qubit on its own number reads best, when that already fits
    let identity = pins.iter().all(|&(q, p)| q == p) && edges.iter().all(|&(a, b)| g.linked(a, b));
    if identity {
        return Ok((0..n).collect());
    }
    if !linked.is_empty() {
        let mut budget = 200_000u64;
        if let Some(found) = hw::lower::embed(&linked, &edges, g, pins, &mut budget) {
            for (q, &p) in found.iter().enumerate() {
                if p != usize::MAX {
                    at[q] = p;
                }
            }
        } else if pins.is_empty() {
            hw::lower::greedy(&linked, &edges, g, &mut at)?;
        } else {
            fill_near(&weighted, &linked, g, &mut at);
        }
    }
    let mut taken = vec![false; g.n];
    for &p in at.iter().filter(|&&p| p != usize::MAX) {
        taken[p] = true;
    }
    for a in at.iter_mut().filter(|a| **a == usize::MAX) {
        let p = (0..g.n).find(|&p| !taken[p]).ok_or("no free chip qubit")?;
        taken[p] = true;
        *a = p;
    }
    Ok(at)
}

/// Greedy placement around pinned qubits: the qubit most tied to the placed ones goes to the
/// free chip qubit nearest to them.
fn fill_near(weighted: &[(usize, usize, usize)], linked: &[usize], g: &Graph, at: &mut [usize]) {
    let dist: Vec<Vec<usize>> = (0..g.n).map(|p| distances(g, p)).collect();
    loop {
        let ties = |q: usize, at: &[usize]| -> Vec<(usize, usize)> {
            weighted
                .iter()
                .filter_map(|&(a, b, w)| {
                    let other = if a == q {
                        b
                    } else if b == q {
                        a
                    } else {
                        return None;
                    };
                    (at[other] != usize::MAX).then_some((at[other], w))
                })
                .collect()
        };
        let next = linked
            .iter()
            .copied()
            .filter(|&q| at[q] == usize::MAX)
            .max_by_key(|&q| {
                (
                    ties(q, at).iter().map(|t| t.1).sum::<usize>(),
                    std::cmp::Reverse(q),
                )
            });
        let Some(q) = next else {
            return;
        };
        let near = ties(q, at);
        let best = (0..g.n).filter(|p| !at.contains(p)).min_by_key(|&p| {
            let cost = near.iter().fold(0usize, |s, &(o, w)| {
                s.saturating_add(dist[o][p].saturating_mul(w))
            });
            (cost, std::cmp::Reverse(g.adj[p].len()), p)
        });
        match best {
            Some(p) => at[q] = p,
            None => return,
        }
    }
}

// ---- Routing ----------------------------------------------------------------------------------

struct Router<'a> {
    g: Graph,
    chip: &'a str,
    names: &'a [String],
    /// Chip qubit of each circuit qubit now.
    at: Vec<usize>,
    /// Chip qubit of each circuit qubit at the start.
    home: Vec<usize>,
    /// The circuit has an `if` or a `while`.
    feedback: bool,
    /// Circuit qubit on each chip qubit now.
    who: Vec<Option<usize>>,
    /// Rewrite for the chip (real SWAP gates on chip qubits) instead of marked steps.
    physical: bool,
    /// The SWAPs made and not undone, oldest first.
    done: Vec<(usize, usize)>,
    /// `(loop id, length of done)` for the loops being run.
    loops: Vec<(u32, usize)>,
    /// Loops that hold a `break` or `continue`.
    leaves: BTreeSet<u32>,
    steps: Vec<MapStep>,
    swaps: usize,
    /// For the chip rewrite of a program with its own bits: the bit holding each qubit's last
    /// result, and whether there are such bits.
    last: HashMap<usize, usize>,
    registers: bool,
    /// How the SWAPs before each two-qubit gate are chosen.
    plan: &'a Plan,
    ahead: &'a Upcoming,
    dist: &'a Distances,
    /// What `NOISE SWAP` and `LINK` put on the marked steps.
    noise: &'a SwapNoise,
    random: Random,
    /// The gates on 2+ qubits met so far.
    met: usize,
    /// Layers used on each chip qubit.
    level: Vec<usize>,
    /// Count only: no program is written.
    quiet: bool,
}

/// Where the SWAPs come from.
#[derive(Clone, Debug)]
enum Plan {
    /// Walk the first qubit along a shortest path (the first router).
    Walk,
    Look(Params),
    /// Found beforehand: the SWAPs before each gate on 2+ qubits.
    Script(Rc<Vec<Vec<(usize, usize)>>>),
}

/// The gates on 2+ qubits, in the order the router meets them.
#[derive(Default)]
struct Upcoming {
    gates: Vec<Vec<usize>>,
    /// Each gate as a pair (the first control and the target).
    pairs: Vec<(usize, usize)>,
    /// How far the router may look from each gate: the end of its stretch of straight code.
    until: Vec<usize>,
}

impl Upcoming {
    fn new(ops: &[Op], leaves: &BTreeSet<u32>) -> Upcoming {
        let mut out = Upcoming::default();
        out.add(ops, leaves);
        out.close();
        out
    }

    /// No gate met so far may look past here: a block or a pass of a loop with `break` ends
    /// with the qubits put back.
    fn close(&mut self) {
        let end = self.pairs.len();
        for u in self
            .until
            .iter_mut()
            .rev()
            .take_while(|u| **u == usize::MAX)
        {
            *u = end;
        }
    }

    fn add(&mut self, ops: &[Op], leaves: &BTreeSet<u32>) {
        let mut open: Vec<(u32, u32)> = Vec::new();
        for op in ops {
            let now: Vec<(u32, u32)> = op
                .loops
                .iter()
                .filter(|t| leaves.contains(&t.0))
                .copied()
                .collect();
            if now != open {
                self.close();
                open = now;
            }
            if let Some(c) = &op.cond {
                self.close();
                self.add(&c.body, leaves);
                self.close();
                continue;
            }
            for g in groups(op) {
                if let [first, .., last] = g[..] {
                    self.pairs.push((first, last));
                    self.until.push(usize::MAX);
                    self.gates.push(g);
                }
            }
        }
    }
}

fn leaving_loops(ops: &[Op], out: &mut BTreeSet<u32>) {
    for op in ops {
        if let Some(c) = &op.cond {
            leaving_loops(&c.body, out);
        }
        if super::is_loop_control_gate(&op.gate)
            && let Some(id) = op.loop_id
        {
            out.insert(id);
        }
    }
}

fn blank_op(gate: &str, line: usize, targets: Vec<usize>, loops: Vec<(u32, u32)>) -> Op {
    Op {
        gate: gate.to_string(),
        mat: None,
        measure: false,
        controls_raw: "[]".into(),
        targets_raw: "[]".into(),
        controls: Vec::new(),
        targets,
        into: Vec::new(),
        line,
        info: None,
        cond: None,
        big: None,
        split: false,
        loop_id: None,
        loops,
        params: Vec::new(),
        chip_step: 0,
    }
}

/// The step `[route] ...` that the prompt and `draw` show.
pub(super) const ROUTE: &str = "ROUTE";

impl Router<'_> {
    /// Swaps what is on chip qubits `x` and `y`, without writing anything.
    fn exchange(&mut self, x: usize, y: usize) {
        let (a, b) = (self.who[x], self.who[y]);
        look::bump(&mut self.level, x, y);
        self.who[x] = b;
        self.who[y] = a;
        if let Some(a) = a {
            self.at[a] = y;
        }
        if let Some(b) = b {
            self.at[b] = x;
        }
    }

    /// One SWAP as an op.
    fn swap_op(&self, x: usize, y: usize, back: bool, line: usize, loops: &[(u32, u32)]) -> Op {
        if self.physical {
            let mut op = blank_op("SWAP", line, vec![x, y], loops.to_vec());
            op.targets_raw = format!("[{x},{y}]");
            // tells these apart from the circuit's own SWAPs
            op.controls_raw = ROUTE.into();
            return op;
        }
        let moved: Vec<usize> = [self.who[x], self.who[y]].into_iter().flatten().collect();
        let mut text = format!("[route] SWAP chip qubits {x} and {y}");
        for (k, &q) in moved.iter().enumerate() {
            let to = if self.who[x] == Some(q) { y } else { x };
            let sep = if k == 0 { ": " } else { ", " };
            let _ = write!(text, "{sep}{} moves to {to}", self.names[q]);
        }
        if back {
            text.push_str(" (putting it back)");
        }
        let mut op = blank_op(ROUTE, line, moved, loops.to_vec());
        // the chip pair, for the picture
        op.targets_raw = format!("{x}-{y}");
        op.info = Some(text);
        let p = self.noise.rate(x, y);
        if p > 0.0 {
            op.params = vec![p];
        }
        op
    }

    /// Writes the SWAPs that take the mapping back to where `done` had `keep` of them, and
    /// forgets them when `forget` is set.
    fn undo(
        &mut self,
        keep: usize,
        forget: bool,
        line: usize,
        loops: &[(u32, u32)],
        out: &mut Vec<Op>,
    ) {
        let back: Vec<(usize, usize)> = self.done[keep..].iter().rev().copied().collect();
        if back.is_empty() {
            return;
        }
        let saved = (!forget).then(|| (self.at.clone(), self.who.clone()));
        for &(x, y) in &back {
            self.emit((x, y), true, line, loops, out);
            // undone on one way out of the block only: the steps after it do not see it
            if !forget
                && !self.quiet
                && let Some(op) = out.last_mut()
            {
                op.split = true;
            }
            self.exchange(x, y);
        }
        self.swaps += back.len();
        self.steps.push(MapStep {
            line,
            gate: "UNDO".into(),
            qubits: Vec::new(),
            swaps: back,
        });
        match saved {
            Some((at, who)) => (self.at, self.who) = (at, who),
            None => self.done.truncate(keep),
        }
    }

    fn within_budget(&self, line: usize) -> Result<(), String> {
        if self.swaps > MAX_SWAPS {
            return Err(format!(
                "line {line}: this mapping needs more than {MAX_SWAPS} SWAPs on {}: put the qubits that share gates closer together, or make the circuit shorter",
                self.chip
            ));
        }
        Ok(())
    }

    /// Writes one SWAP, unless only counting.
    fn emit(
        &self,
        (x, y): (usize, usize),
        back: bool,
        line: usize,
        loops: &[(u32, u32)],
        out: &mut Vec<Op>,
    ) {
        if !self.quiet {
            out.push(self.swap_op(x, y, back, line, loops));
        }
    }

    fn swap(&mut self, x: usize, y: usize, line: usize, loops: &[(u32, u32)], out: &mut Vec<Op>) {
        self.emit((x, y), false, line, loops, out);
        self.exchange(x, y);
        self.done.push((x, y));
        self.swaps += 1;
    }

    /// Whether the chip qubits of `group` form one connected piece.
    fn joined(&self, group: &[usize]) -> bool {
        connected(&self.g, group.iter().map(|&q| self.at[q]))
    }

    fn apart(&self, a: usize, b: usize, line: usize) -> String {
        format!(
            "line {line}: {} and {} sit on chip qubits {} and {}, which are not connected on {}",
            self.names[a],
            self.names[b],
            self.at[a],
            self.at[b],
            files::short(self.chip)
        )
    }

    /// Moves the qubits of `group` until they are connected on the chip.
    fn connect(
        &mut self,
        group: &[usize],
        line: usize,
        loops: &[(u32, u32)],
        out: &mut Vec<Op>,
    ) -> Result<(), String> {
        if group.len() < 2 {
            return Ok(());
        }
        let nth = self.met;
        self.met += 1;
        let (plan, ahead) = (self.plan, self.ahead);
        if let Plan::Script(script) = plan {
            for &(x, y) in script.get(nth).into_iter().flatten() {
                self.swap(x, y, line, loops, out);
            }
            debug_assert!(self.joined(group), "the script does not fit");
            return Ok(());
        }
        if self.joined(group) {
            return Ok(());
        }
        if let (Plan::Look(params), [a, b]) = (plan, group) {
            let mut layout = Layout {
                at: self.at.clone(),
                who: self.who.clone(),
            };
            let until = ahead.until.get(nth).copied().unwrap_or(0);
            let later = ahead.pairs.get(nth + 1..until).unwrap_or_default();
            let made = look::swaps_for(
                &self.g,
                self.dist,
                &mut layout,
                &mut self.level.clone(),
                (*a, *b),
                later,
                *params,
                &mut self.random,
            )
            .ok_or_else(|| self.apart(*a, *b, line))?;
            for (x, y) in made {
                self.swap(x, y, line, loops, out);
            }
            return Ok(());
        }
        if let [a, b] = group[..] {
            // the first qubit (the control) walks until it is next to the other
            let path = self
                .g
                .path(self.at[a], self.at[b])
                .ok_or_else(|| self.apart(a, b, line))?;
            for w in path[..path.len() - 1].windows(2) {
                self.swap(w[0], w[1], line, loops, out);
            }
            return Ok(());
        }
        // three or more: gather them round the one that is nearest to the others
        for &q in group {
            if let Some(&o) = group
                .iter()
                .find(|&&o| !self.dist.reaches(self.at[q], self.at[o]))
            {
                return Err(self.apart(q, o, line));
            }
        }
        let centre = (0..group.len())
            .rev()
            .min_by_key(|&i| {
                let from = self.at[group[i]];
                group
                    .iter()
                    .map(|&o| self.dist.get(from, self.at[o]))
                    .sum::<usize>()
            })
            .map_or(group[0], |i| group[i]);
        let mut cluster = vec![centre];
        while cluster.len() < group.len() {
            // the shortest way from a qubit outside to any qubit of the cluster
            let mut best: Option<(usize, usize, usize)> = None;
            for &q in group.iter().filter(|q| !cluster.contains(q)) {
                for &c in &cluster {
                    let d = self.dist.get(self.at[q], self.at[c]);
                    if best.is_none_or(|b| d < b.0) {
                        best = Some((d, q, c));
                    }
                }
            }
            let Some((_, q, c)) = best else { break };
            let path = self
                .g
                .path(self.at[q], self.at[c])
                .ok_or_else(|| self.apart(q, c, line))?;
            for w in path[..path.len() - 1].windows(2) {
                self.swap(w[0], w[1], line, loops, out);
            }
            cluster.push(q);
        }
        Ok(())
    }

    /// A condition of a program with its own bits, rewritten to name bits instead of qubits.
    fn on_bits(&self, c: &Cond, line: usize) -> Result<Cond, String> {
        Ok(match c {
            Cond::Never => Cond::Never,
            Cond::Term(q, eq, v) => {
                let bit = self.last.get(q).ok_or_else(|| {
                    format!("line {line}: the condition reads a qubit that was not measured")
                })?;
                Cond::Term(*bit, *eq, *v)
            }
            Cond::And(a, b) => Cond::And(
                Box::new(self.on_bits(a, line)?),
                Box::new(self.on_bits(b, line)?),
            ),
            Cond::Or(a, b) => Cond::Or(
                Box::new(self.on_bits(a, line)?),
                Box::new(self.on_bits(b, line)?),
            ),
        })
    }

    /// In a circuit with `if`/`while`, a qubit is measured where it started (SWAPs there and
    /// back), so that each bit is always read from the same chip qubit: an OpenQASM reader can
    /// follow that, and CLIQ's own does. Returns the SWAPs to make afterwards.
    fn go_home(
        &mut self,
        q: usize,
        op: &Op,
        out: &mut Vec<Op>,
    ) -> Result<Vec<(usize, usize)>, String> {
        let (from, to) = (self.at[q], self.home[q]);
        if !self.feedback || from == to {
            return Ok(Vec::new());
        }
        let path = self
            .g
            .path(from, to)
            .ok_or_else(|| self.apart(q, q, op.line))?;
        let there: Vec<(usize, usize)> = path.windows(2).map(|w| (w[0], w[1])).collect();
        for &(x, y) in &there {
            self.emit((x, y), false, op.line, &op.loops, out);
            self.exchange(x, y);
        }
        let back: Vec<(usize, usize)> = there.iter().rev().copied().collect();
        self.swaps += there.len() + back.len();
        self.steps.push(MapStep {
            line: op.line,
            gate: "MEASURE".into(),
            qubits: vec![q],
            swaps: there.iter().chain(&back).copied().collect(),
        });
        Ok(back)
    }

    fn come_back(&mut self, back: &[(usize, usize)], op: &Op, out: &mut Vec<Op>) {
        for &(x, y) in back {
            self.emit((x, y), true, op.line, &op.loops, out);
            self.exchange(x, y);
        }
    }

    /// Counts a gate on these circuit qubits into the layers.
    fn ran(&mut self, qubits: &[usize]) {
        let next = qubits
            .iter()
            .map(|&q| self.level[self.at[q]])
            .max()
            .unwrap_or(0)
            + 1;
        for &q in qubits {
            self.level[self.at[q]] = next;
        }
    }

    /// The part of `op` on the targets `targets` (their places in the line).
    fn part(op: &Op, targets: std::ops::Range<usize>) -> Op {
        let mut new = op.clone();
        new.split = targets.end < op.targets.len();
        new.into = op.into.get(targets.clone()).unwrap_or_default().to_vec();
        new.targets = op.targets[targets].to_vec();
        new.targets_raw = list(&new.targets);
        new
    }

    /// A gate line as the prompt steps through it: whole, or cut before each target that needs
    /// a SWAP after an earlier one ran, as the program for the chip has it.
    fn mark(&mut self, op: &Op, out: &mut Vec<Op>) -> Result<(), String> {
        let joint = !op.measure && (op.big.is_some() || op.gate == "SWAP");
        if joint {
            for group in groups(op) {
                self.one(op, group.clone(), out)?;
                self.ran(&group);
            }
            if !self.quiet {
                out.push(op.clone());
            }
            return Ok(());
        }
        let mut from = 0;
        for (k, &t) in op.targets.iter().enumerate() {
            self.within_budget(op.line)?;
            let mut swaps = Vec::new();
            let mut back = Vec::new();
            if op.measure {
                back = self.go_home(t, op, &mut swaps)?;
                self.ran(&[t]);
            } else {
                let group: Vec<usize> = op.controls.iter().copied().chain([t]).collect();
                self.one(op, group.clone(), &mut swaps)?;
                self.ran(&group);
            }
            if self.quiet {
                self.come_back(&back, op, out);
                continue;
            }
            if !swaps.is_empty() && k > from {
                out.push(Self::part(op, from..k));
                from = k;
            }
            out.append(&mut swaps);
            if !back.is_empty() {
                out.push(Self::part(op, from..k + 1));
                from = k + 1;
                self.come_back(&back, op, out);
            }
        }
        if self.quiet {
        } else if from == 0 {
            out.push(op.clone());
        } else if from < op.targets.len() {
            out.push(Self::part(op, from..op.targets.len()));
        }
        Ok(())
    }

    /// The gate on the chip's qubit numbers, one op per target of a controlled gate.
    fn moved(&mut self, op: &Op, out: &mut Vec<Op>) -> Result<(), String> {
        let joint = !op.measure && (op.big.is_some() || op.gate == "SWAP");
        let each: Vec<Vec<usize>> = if joint {
            vec![op.targets.clone()]
        } else {
            op.targets.iter().map(|&t| vec![t]).collect()
        };
        for (k, targets) in each.iter().enumerate() {
            self.within_budget(op.line)?;
            let mut back = Vec::new();
            if op.measure {
                back = self.go_home(targets[0], op, out)?;
                self.ran(targets);
            } else {
                let group: Vec<usize> = op.controls.iter().chain(targets).copied().collect();
                self.one(op, group.clone(), out)?;
                self.ran(&group);
            }
            let mut new = op.clone();
            new.controls = op.controls.iter().map(|&q| self.at[q]).collect();
            new.targets = targets.iter().map(|&q| self.at[q]).collect();
            new.controls_raw = list(&new.controls);
            new.targets_raw = list(&new.targets);
            if op.measure {
                let q = targets[0];
                if self.registers {
                    new.into = op.into.get(k).copied().into_iter().collect();
                    match op.into.get(k) {
                        Some(&b) => self.last.insert(q, b),
                        None => self.last.remove(&q),
                    };
                } else {
                    new.into = vec![q];
                }
            }
            out.push(new);
            self.come_back(&back, op, out);
        }
        Ok(())
    }

    /// Connects one group and notes the step.
    fn one(&mut self, op: &Op, group: Vec<usize>, out: &mut Vec<Op>) -> Result<(), String> {
        if group.len() < 2 {
            return Ok(());
        }
        let before = self.done.len();
        self.connect(&group, op.line, &op.loops, out)?;
        self.steps.push(MapStep {
            line: op.line,
            gate: format!("{}{}", "C".repeat(op.controls.len()), op.gate),
            qubits: group,
            swaps: self.done[before..].to_vec(),
        });
        Ok(())
    }

    fn list(&mut self, ops: &[Op]) -> Result<Vec<Op>, String> {
        let mut out = Vec::new();
        // the unrolled iterations we are in: (tag, loops of its ops, length of done, line)
        let mut open: Vec<((u32, u32), usize)> = Vec::new();
        let mut last: (Vec<(u32, u32)>, usize) = (Vec::new(), 0);
        let loops_before = self.loops.len();
        for op in ops {
            while let Some(&(tag, keep)) = open.last() {
                if op.loops.contains(&tag) {
                    break;
                }
                open.pop();
                self.loops.pop();
                self.undo(keep, true, last.1, &upto(&last.0, tag), &mut out);
            }
            // `loops` is innermost first: open the outer ones first
            for &tag in op.loops.iter().rev() {
                if self.leaves.contains(&tag.0) && !open.iter().any(|o| o.0 == tag) {
                    open.push((tag, self.done.len()));
                    self.loops.push((tag.0, self.done.len()));
                }
            }
            last = (op.loops.clone(), op.line);
            self.within_budget(op.line)?;
            if let Some(c) = &op.cond {
                let mut new = (!self.quiet).then(|| op.clone());
                let rewritten = if self.physical && self.registers {
                    Some(self.on_bits(&c.cond, op.line)?)
                } else {
                    None
                };
                let keep = self.done.len();
                if let Some(id) = c.loop_id {
                    self.loops.push((id, keep));
                }
                let mut body = self.list(&c.body)?;
                self.undo(keep, true, op.line, &[], &mut body);
                if c.loop_id.is_some() {
                    self.loops.pop();
                }
                if let Some(nc) = new.as_mut().and_then(|n| n.cond.as_mut()) {
                    nc.body = body;
                    if let Some(cond) = rewritten {
                        nc.cond = cond;
                    }
                }
                out.extend(new);
            } else if super::is_loop_control_gate(&op.gate) {
                let target = op
                    .loop_id
                    .and_then(|id| self.loops.iter().rev().find(|l| l.0 == id));
                if let Some(&(_, keep)) = target {
                    self.undo(keep, false, op.line, &op.loops, &mut out);
                }
                out.push(op.clone());
            } else if !is_gate(op) {
                out.push(op.clone());
            } else if self.physical {
                self.moved(op, &mut out)?;
            } else {
                self.mark(op, &mut out)?;
            }
        }
        while let Some((tag, keep)) = open.pop() {
            self.loops.pop();
            self.undo(keep, true, last.1, &upto(&last.0, tag), &mut out);
        }
        self.loops.truncate(loops_before);
        self.within_budget(last.1)?;
        Ok(out)
    }
}

/// The loop of `tag` and those around it (`loops` is innermost first): an inner loop's `break`
/// must not skip the outer loop's undo.
fn upto(loops: &[(u32, u32)], tag: (u32, u32)) -> Vec<(u32, u32)> {
    let start = loops.iter().position(|&t| t == tag).unwrap_or(loops.len());
    loops[start..].to_vec()
}

fn list(qs: &[usize]) -> String {
    let parts: Vec<String> = qs.iter().map(ToString::to_string).collect();
    format!("[{}]", parts.join(","))
}

struct Routed {
    ops: Vec<Op>,
    steps: Vec<MapStep>,
    swaps: usize,
    /// Chip qubit of each circuit qubit after the last op.
    #[cfg_attr(not(test), allow(dead_code))]
    end: Vec<usize>,
    /// Layers used, counted as the router went (to choose between routings).
    depth: usize,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    /// The SWAPs as marked steps.
    Marked,
    /// Rewritten on the chip's qubits.
    Physical,
    /// Only the numbers.
    Quiet,
}

/// What a routing run shares with the others of the same circuit.
struct Shared {
    g: Graph,
    names: Vec<String>,
    leaves: BTreeSet<u32>,
    ahead: Upcoming,
    dist: Distances,
    noise: SwapNoise,
}

impl Shared {
    fn new(circuit: &Circuit, chip: &Chip) -> Shared {
        let g = chip.graph();
        let mut leaves = BTreeSet::new();
        leaving_loops(&circuit.ops, &mut leaves);
        Shared {
            names: names(&circuit.design, circuit.qubits),
            ahead: Upcoming::new(&circuit.ops, &leaves),
            dist: Distances::new(&g),
            leaves,
            g,
            noise: circuit.design.noise.clone(),
        }
    }
}

fn run_router(
    circuit: &Circuit,
    chip: &str,
    shared: &Shared,
    start: &[usize],
    plan: &Plan,
    mode: Mode,
) -> Result<Routed, String> {
    let layout = Layout::new(start, shared.g.n);
    let seed = match plan {
        Plan::Look(p) => p.seed,
        _ => 0,
    };
    let mut r = Router {
        g: shared.g.clone(),
        chip,
        names: &shared.names,
        at: layout.at,
        home: start.to_vec(),
        feedback: circuit.ops.iter().any(|o| o.cond.is_some()),
        who: layout.who,
        physical: mode == Mode::Physical,
        done: Vec::new(),
        loops: Vec::new(),
        leaves: shared.leaves.clone(),
        steps: Vec::new(),
        swaps: 0,
        last: HashMap::new(),
        registers: !circuit.registers.is_empty(),
        plan,
        ahead: &shared.ahead,
        dist: &shared.dist,
        noise: &shared.noise,
        random: Random::new(seed),
        met: 0,
        level: vec![0; shared.g.n],
        quiet: mode == Mode::Quiet,
    };
    let ops = r.list(&circuit.ops)?;
    let depth = r.level.iter().copied().max().unwrap_or(0);
    Ok(Routed {
        ops,
        steps: r.steps,
        swaps: r.swaps,
        end: r.at,
        depth,
    })
}

fn route(circuit: &Circuit, on: &Resolved, physical: bool) -> Result<Routed, String> {
    let shared = Shared::new(circuit, &on.chip);
    let mode = if physical {
        Mode::Physical
    } else {
        Mode::Marked
    };
    run_router(circuit, &on.chip.name, &shared, &on.at, &on.plan, mode)
}

// ---- Choosing the start and the SWAPs ---------------------------------------------------------

/// The fewest SWAPs for gates on `qubits` circuit qubits, when the chip is small enough: the
/// start of every qubit (`base` where it does not matter), and the SWAPs.
fn fewest(
    g: &Graph,
    gates: &[Vec<usize>],
    base: &[usize],
    pins: &[(usize, usize)],
) -> Option<(Vec<usize>, exact::Answer)> {
    let mut tracked: Vec<usize> = gates.iter().flatten().copied().collect();
    tracked.sort_unstable();
    tracked.dedup();
    let pinned = |q: usize| pins.iter().find(|p| p.0 == q).map(|p| p.1);
    let local: Vec<Vec<usize>> = gates
        .iter()
        .map(|gate| {
            gate.iter()
                .filter_map(|q| tracked.binary_search(q).ok())
                .collect()
        })
        .collect();
    let fixed: Vec<Option<usize>> = tracked.iter().map(|&q| pinned(q)).collect();
    let taken: Vec<usize> = pins
        .iter()
        .filter(|p| tracked.binary_search(&p.0).is_err())
        .map(|p| p.1)
        .collect();
    let first: Vec<usize> = tracked.iter().map(|&q| base[q]).collect();
    let answer = exact::solve(g, &local, &fixed, &taken, &first)?;
    let mut at = vec![usize::MAX; base.len()];
    for &(q, p) in pins {
        at[q] = p;
    }
    for (k, &q) in tracked.iter().enumerate() {
        at[q] = answer.start[k];
    }
    for q in 0..at.len() {
        if at[q] == usize::MAX {
            let p = if at.contains(&base[q]) {
                (0..g.n).find(|p| !at.contains(p))?
            } else {
                base[q]
            };
            at[q] = p;
        }
    }
    Some((at, answer))
}

/// The best start and settings of the look-ahead router, `base` first.
fn looked_ahead(
    circuit: &Circuit,
    chip: &str,
    shared: &Shared,
    base: &[usize],
    pins: &[(usize, usize)],
    minimize: Minimize,
) -> (Vec<usize>, Plan) {
    let mut starts = vec![base.to_vec()];
    starts.extend(look::starts(
        &shared.g,
        &shared.dist,
        base,
        pins,
        &shared.ahead.pairs,
    ));
    let size = size(&circuit.ops, shared);
    let found = look::best(&starts, minimize, size, |start, params| {
        let plan = Plan::Look(params);
        let run = run_router(circuit, chip, shared, start, &plan, Mode::Quiet).ok()?;
        Some((minimize.cost(run.swaps, run.depth), run.swaps))
    });
    match found {
        Some((i, params)) => (starts.swap_remove(i), Plan::Look(params)),
        // every try failed: the real run says why
        None => (base.to_vec(), Plan::Look(Params::BASE)),
    }
}

/// Whether these chip qubits form one connected piece; linear in the links.
fn connected(g: &Graph, places: impl Iterator<Item = usize>) -> bool {
    let places: Vec<usize> = places.collect();
    if let [a, b] = places[..] {
        return g.linked(a, b);
    }
    let Some(&first) = places.first() else {
        return true;
    };
    let mut waiting = vec![false; g.n];
    for &p in &places {
        waiting[p] = true;
    }
    waiting[first] = false;
    let mut queue = vec![first];
    let mut i = 0;
    while i < queue.len() {
        for &p in &g.adj[queue[i]] {
            if std::mem::take(&mut waiting[p]) {
                queue.push(p);
            }
        }
        i += 1;
    }
    queue.len() == places.len()
}

/// Whether every gate can run where the qubits are.
fn fits(g: &Graph, gates: &[Vec<usize>], at: &[usize]) -> bool {
    gates
        .iter()
        .all(|gate| connected(g, gate.iter().map(|&q| at[q])))
}

/// What one round of trials costs besides its SWAPs: every gate, blocks' included, and the
/// work of gathering the qubits of a wide gate.
fn size(ops: &[Op], shared: &Shared) -> usize {
    fn count(ops: &[Op]) -> usize {
        ops.iter()
            .map(|op| 1 + op.cond.as_ref().map_or(0, |c| count(&c.body)))
            .sum()
    }
    let wide: usize = shared
        .ahead
        .gates
        .iter()
        .filter(|g| g.len() > 2)
        .map(|g| g.len().pow(3) / 32)
        .sum();
    count(ops) + wide
}

/// The plan that routes with the least `minimize` cost; the first wins a tie.
fn cheapest(
    circuit: &Circuit,
    chip: &str,
    shared: &Shared,
    mut plans: Vec<(Vec<usize>, Plan)>,
    minimize: Minimize,
) -> (Vec<usize>, Plan) {
    let costs = plans.iter().map(|(at, plan)| {
        run_router(circuit, chip, shared, at, plan, Mode::Quiet)
            .map_or((usize::MAX, usize::MAX), |r| {
                minimize.cost(r.swaps, r.depth)
            })
    });
    let best = costs.enumerate().min_by_key(|c| c.1).map_or(0, |c| c.0);
    plans.swap_remove(best)
}

struct Choice {
    at: Vec<usize>,
    plan: Plan,
    /// The fewest SWAPs possible, when that is known.
    floor: Option<usize>,
}

/// Whether the exact search covers the circuit: straight code, where a SWAP is never undone.
fn straight(circuit: &Circuit, shared: &Shared) -> bool {
    shared.leaves.is_empty() && circuit.ops.iter().all(|o| o.cond.is_none())
}

fn choose(
    circuit: &Circuit,
    chip: &Chip,
    base: Vec<usize>,
    pins: &[(usize, usize)],
    minimize: Minimize,
) -> Choice {
    let shared = Shared::new(circuit, chip);
    if fits(&shared.g, &shared.ahead.gates, &base) {
        return Choice {
            at: base,
            plan: Plan::Walk,
            floor: Some(0),
        };
    }
    let exact = straight(circuit, &shared)
        .then(|| fewest(&shared.g, &shared.ahead.gates, &base, pins))
        .flatten();
    let floor = exact.as_ref().map(|e| e.1.swaps);
    // The exact script has the fewest SWAPs but any depth; the look-ahead router can be
    // shallower at as many; and with if/while the walk can beat it.
    let mut plans: Vec<(Vec<usize>, Plan)> = exact
        .map(|(at, a)| (at, Plan::Script(Rc::new(a.script))))
        .into_iter()
        .collect();
    plans.push(looked_ahead(
        circuit, &chip.name, &shared, &base, pins, minimize,
    ));
    plans.push((base, Plan::Walk));
    let (at, plan) = cheapest(circuit, &chip.name, &shared, plans, minimize);
    Choice { at, plan, floor }
}

/// A start for each qubit and the SWAPs before each two-qubit gate.
pub(super) type Routing = (Vec<usize>, Vec<Vec<(usize, usize)>>);

/// Routings for a list of two-qubit gates on a device (the hardware path). With `fixed` the
/// start stays `base`. The first is the one for few SWAPs; for `Depth` others follow, and the
/// caller picks by the depth of the program it writes. `None` when two qubits that share a
/// gate have no path.
pub(super) fn route_pairs(
    g: &Graph,
    pairs: &[(usize, usize)],
    base: &[usize],
    fixed: bool,
    minimize: Minimize,
) -> Option<Vec<Routing>> {
    if pairs.iter().all(|&(a, b)| g.linked(base[a], base[b])) {
        return Some(vec![(base.to_vec(), vec![Vec::new(); pairs.len()])]);
    }
    let pins: Vec<(usize, usize)> = if fixed {
        base.iter().copied().enumerate().collect()
    } else {
        Vec::new()
    };
    let gates: Vec<Vec<usize>> = pairs.iter().map(|&(a, b)| vec![a, b]).collect();
    let exact = fewest(g, &gates, base, &pins).map(|(at, a)| (at, a.script));
    let dist = Distances::new(g);
    let mut starts = vec![base.to_vec()];
    starts.extend(look::starts(g, &dist, base, &pins, pairs));
    let looked = |minimize: Minimize| -> Option<Routing> {
        let (i, params) = look::best(&starts, minimize, pairs.len(), |start, params| {
            let run = look::flat(g, &dist, start, pairs, params, usize::MAX)?;
            Some((minimize.cost(run.swaps, run.depth), run.swaps))
        })?;
        let run = look::flat(g, &dist, &starts[i], pairs, params, usize::MAX)?;
        Some((starts[i].clone(), run.script))
    };
    let mut out: Vec<Routing> = match &exact {
        Some(e) => vec![e.clone()],
        None => vec![looked(Minimize::Swaps)?],
    };
    if minimize == Minimize::Depth {
        if exact.is_some() {
            out.extend(looked(Minimize::Swaps));
        }
        out.extend(looked(Minimize::Depth));
    }
    Some(out)
}

// ---- Putting it together ----------------------------------------------------------------------

/// Where the circuit sits.
#[derive(Clone)]
pub(super) struct Resolved {
    pub chip: Rc<Chip>,
    pub at: Vec<usize>,
    /// `yours`, `suggested` or `mixed`.
    pub how: &'static str,
    plan: Plan,
    /// The fewest SWAPs possible, when the search proved it.
    floor: Option<usize>,
    pub minimize: Minimize,
}

/// What is asked for besides the file's lines.
#[derive(Clone, Default)]
pub(super) struct Ask {
    pub chip: Option<String>,
    pub map: Option<Pins>,
    pub minimize: Minimize,
}

#[derive(Clone)]
pub(super) enum Pins {
    /// `--map "0->2"`.
    Text(String),
    /// Every circuit qubit (`map 0 3` at the prompt).
    All(Vec<usize>),
    /// Ignore the file's `MAP` (`map auto`).
    Auto,
}

impl Ask {
    pub(super) fn any(&self) -> bool {
        self.chip.is_some() || self.map.is_some()
    }
}

/// The chip and the mapping of `circuit`; `None` when there is no chip.
pub(super) fn resolve(circuit: &Circuit, ask: &Ask) -> Result<Option<Resolved>, String> {
    let design = &circuit.design;
    let chip = match &ask.chip {
        Some(text) => Rc::new(Chip::option(text).map_err(|e| format!("chip: {e}"))?),
        None => match &design.chip {
            Some(c) => c.clone(),
            None if design.chip_error.is_some() => {
                return Err(design.chip_error.clone().unwrap_or_default());
            }
            None if ask.map.is_some() || design.pins.is_some() => {
                return Err(
                    "a mapping needs a chip: add a CHIP line, for example 'CHIP line 5', or give --chip"
                        .to_string(),
                );
            }
            None => return Ok(None),
        },
    };
    let chip = super::chip_noise::on_chip(circuit, chip)?;
    let n = circuit.qubits;
    check_width(&circuit.ops)?;
    check_fits(&chip, n)?;
    design.noise.check(&chip)?;
    let (pins, from) = match &ask.map {
        Some(Pins::Text(t)) => (
            files::pins(t, &design.defines, n).map_err(|e| format!("map: {e}"))?,
            "map".to_string(),
        ),
        Some(Pins::All(at)) => (at.iter().copied().enumerate().collect(), "map".to_string()),
        Some(Pins::Auto) => (Vec::new(), String::new()),
        None => (
            design.pins.clone().unwrap_or_default(),
            format!("MAP on line {}", design.map_line),
        ),
    };
    check_pins(&chip, n, &pins).map_err(|e| format!("{from}: {e}"))?;
    let mut base = place(circuit, &chip.graph(), &pins)?;
    files::off_gaps(&chip, &mut base, &pins)?;
    super::chip_noise::off_bad(circuit, &mut base, &pins);
    let Choice {
        mut at,
        plan,
        floor,
    } = choose(circuit, &chip, base, &pins, ask.minimize);
    files::off_gaps(&chip, &mut at, &pins)?;
    super::chip_noise::off_bad(circuit, &mut at, &pins);
    let how = if pins.is_empty() {
        "suggested"
    } else if pins.len() == n {
        "yours"
    } else {
        "mixed"
    };
    Ok(Some(Resolved {
        chip,
        at,
        how,
        plan,
        floor,
        minimize: ask.minimize,
    }))
}

/// The circuit with its routing SWAPs as marked steps, for the prompt and `draw`; the
/// simulators skip them.
pub(super) fn marked(circuit: &Circuit, on: &Resolved) -> Result<Circuit, String> {
    let routed = route(circuit, on, false)?;
    let mut out = circuit.with_ops(routed.ops);
    out.design.chip = Some(on.chip.clone());
    super::chip_noise::annotate(&mut out, on)?;
    Ok(out)
}

/// The circuit as the simulators run it: with `NOISE SWAP` or `LINK` lines, or with noise over
/// time (`T1`, `T2`, `IDLE`) on a chip, routed on its chip so that the noise sits on the SWAPs;
/// else as written.
pub(super) fn with_swap_noise(circuit: Circuit, ask: &Ask) -> Result<Circuit, String> {
    let timed = circuit.noise.timed && (ask.any() || circuit.design.chip.is_some());
    if circuit.design.noise.is_empty() && !timed {
        if ask.any() || ask.minimize != Minimize::default() {
            return Err(NO_EFFECT.into());
        }
        return Ok(circuit);
    }
    let on = placed(&circuit, ask)?;
    if circuit.noise.routing {
        marked(&circuit, &on)
    } else {
        Ok(circuit)
    }
}

/// Why `--chip` and friends are refused for a run they would not change.
pub(super) const NO_EFFECT: &str = "--chip, --map and --minimize change no simulation result without NOISE SWAP, LINK, T1, T2 or IDLE lines: use them with cliq map, at the prompt, or with --to-qasm --mapped";

/// The depth of `ops`, one layer per gate, a block's body counted once.
fn depth(ops: &[Op], level: &mut HashMap<usize, usize>) {
    for op in ops {
        if let Some(c) = &op.cond {
            depth(&c.body, level);
        }
        for g in groups(op) {
            let d = g.iter().filter_map(|q| level.get(q)).max().unwrap_or(&0) + 1;
            for q in g {
                level.insert(q, d);
            }
        }
    }
}

fn deepest(ops: &[Op]) -> usize {
    let mut level = HashMap::new();
    depth(ops, &mut level);
    level.into_values().max().unwrap_or(0)
}

pub(super) fn map_text(at: &[usize]) -> String {
    let pairs: Vec<String> = at
        .iter()
        .enumerate()
        .map(|(q, p)| format!("{q}->{p}"))
        .collect();
    format!("MAP {}", pairs.join(", "))
}

/// The chance that none of the written SWAPs goes wrong (a block's body counted once).
fn no_swap_error(ops: &[Op]) -> f64 {
    ops.iter()
        .map(|op| match (&op.cond, op.params.first()) {
            (Some(c), _) => no_swap_error(&c.body),
            (None, Some(&p)) if op.gate == ROUTE => (1.0 - p).powi(op.targets.len() as i32),
            _ => 1.0,
        })
        .product()
}

/// The numbers of `cliq map` for a circuit that is placed.
pub(super) fn measure(circuit: &Circuit, on: &Resolved) -> Result<Mapping, String> {
    let marks = route(circuit, on, false)?;
    let physical = route(circuit, on, true)?;
    let mut two = 0;
    let mut many = false;
    for_each_group(&circuit.ops, &mut |_, g| {
        two += usize::from(g.len() > 1);
        many |= g.len() > 2;
    });
    let mut notes = Vec::new();
    if many {
        notes.push(
            "gates on 3 or more qubits only need their qubits connected here; hardware splits them into two-qubit gates, which can cost more SWAPs"
                .to_string(),
        );
    }
    if marks.steps.iter().any(|s| s.gate == "UNDO") {
        notes.push(
            "SWAPs inside an if/while block (or a loop with break/continue) are undone at its end, and both ways are counted"
                .to_string(),
        );
    }
    if marks.steps.iter().any(|s| s.gate == "MEASURE") {
        notes.push(
            "a circuit with if/while measures each qubit where it started (SWAPs there and back), so that each result keeps its place"
                .to_string(),
        );
    }
    let exact = on.floor == Some(marks.swaps) || marks.swaps == 0;
    if marks.swaps > 0 {
        notes.push(match (exact, on.how) {
            (true, "suggested") => "exact: no mapping and routing needs fewer SWAPs with the gates in this order",
            (true, _) => "exact: no routing from your mapping needs fewer SWAPs with the gates in this order",
            _ => "not proven the fewest: there may be a routing with fewer SWAPs",
        }
        .to_string());
    }
    let mut link_swaps = vec![0; on.chip.links.len()];
    for (x, y) in marks.steps.iter().flat_map(|s| s.swaps.iter()) {
        if let Ok(i) = on.chip.links.binary_search(&(*x.min(y), *x.max(y))) {
            link_swaps[i] += 1;
        }
    }
    let noise = &circuit.design.noise;
    let (link_noise, no_swap_error) = if noise.is_empty() {
        (Vec::new(), None)
    } else {
        let rates = on.chip.links.iter().map(|&(a, b)| noise.rate(a, b));
        (rates.collect(), Some(no_swap_error(&marks.ops)))
    };
    Ok(Mapping {
        link_noise,
        no_swap_error,
        minimize: on.minimize.name().to_string(),
        exact,
        link_swaps,
        compare: Vec::new(),
        chip: on.chip.name.clone(),
        chip_qubits: on.chip.n,
        links: on.chip.links.clone(),
        positions: on.chip.positions(),
        names: names(&circuit.design, circuit.qubits),
        mapping: on.at.clone(),
        how: on.how.to_string(),
        swaps: marks.swaps,
        two_qubit_gates: two,
        depth_before: deepest(&circuit.ops),
        depth_after: deepest(&physical.ops),
        steps: marks.steps,
        map_line: map_text(&on.at),
        notes,
    })
}

/// The old walk, the look-ahead router and the exact search on one circuit, for
/// `cliq map --compare`, and notes on the rows that are missing. `used` is what `measure` gave.
fn compare(
    circuit: &Circuit,
    ask: &Ask,
    on: &Resolved,
    used: &Mapping,
) -> Result<(Vec<CompareRow>, Vec<String>), String> {
    let pins: Vec<(usize, usize)> = match &ask.map {
        Some(Pins::Text(t)) => files::pins(t, &circuit.design.defines, circuit.qubits)?,
        Some(Pins::All(at)) => at.iter().copied().enumerate().collect(),
        Some(Pins::Auto) => Vec::new(),
        None => circuit.design.pins.clone().unwrap_or_default(),
    };
    let mut base = place(circuit, &on.chip.graph(), &pins)?;
    files::off_gaps(&on.chip, &mut base, &pins)?;
    let shared = Shared::new(circuit, &on.chip);
    // nothing to search for when every gate already fits, as in `choose`
    let (at_look_ahead, plan) = if fits(&shared.g, &shared.ahead.gates, &base) {
        (base.clone(), Plan::Walk)
    } else {
        looked_ahead(circuit, &on.chip.name, &shared, &base, &pins, ask.minimize)
    };
    let mut rows = Vec::new();
    let mut notes = Vec::new();
    let mut add = |router: &str, at: Vec<usize>, plan: Plan, floor: Option<usize>| {
        let row = Resolved {
            at,
            plan,
            floor,
            ..on.clone()
        };
        match measure(circuit, &row) {
            Ok(m) => rows.push(CompareRow {
                router: router.to_string(),
                used: m.mapping == used.mapping && m.steps == used.steps,
                swaps: m.swaps,
                depth: m.depth_after,
                exact: m.exact,
                mapping: m.mapping,
                link_swaps: m.link_swaps,
            }),
            Err(e) => notes.push(format!("no {router} row: {e}")),
        }
    };
    let exact = if straight(circuit, &shared) {
        fewest(&shared.g, &shared.ahead.gates, &base, &pins)
    } else {
        None
    };
    let floor = exact.as_ref().map(|e| e.1.swaps);
    // the fewest SWAPs, at the smallest depth of the three routings that have as few
    let exact = exact.map(|(at, a)| {
        let mut plans = vec![(at, Plan::Script(Rc::new(a.script)))];
        for (at, plan) in [
            (at_look_ahead.clone(), plan.clone()),
            (base.clone(), Plan::Walk),
        ] {
            let run = run_router(circuit, &on.chip.name, &shared, &at, &plan, Mode::Quiet);
            if run.is_ok_and(|r| Some(r.swaps) == floor) {
                plans.push((at, plan));
            }
        }
        cheapest(circuit, &on.chip.name, &shared, plans, Minimize::Swaps)
    });
    add("walk", base, Plan::Walk, floor);
    add("look-ahead", at_look_ahead, plan, floor);
    match exact {
        Some((at, plan)) => add("exact", at, plan, floor),
        None if straight(circuit, &shared) => notes.push(
            "no exact row: the chip or the circuit is too large for the exact search".to_string(),
        ),
        None => notes.push(
            "no exact row: the exact search does not cover if/while or break/continue".to_string(),
        ),
    }
    Ok((rows, notes))
}

/// `measure`, with the comparison when asked for.
fn mapped(circuit: &Circuit, ask: &Ask, on: &Resolved, compared: bool) -> Result<Mapping, String> {
    let mut m = measure(circuit, on)?;
    if compared {
        let (rows, notes) = compare(circuit, ask, on, &m)?;
        m.compare = rows;
        m.notes.extend(notes);
    }
    Ok(m)
}

/// Reads a circuit for mapping: any number of qubits, `@` knobs allowed.
fn read(src: Program, ask: &Ask) -> Result<Circuit, String> {
    let source = super::Source::new(src.text.to_string(), src.qasm)?;
    read_source(&source, ask)
}

pub(super) fn read_source(source: &super::Source, ask: &Ask) -> Result<Circuit, String> {
    outside(ask, || {
        let knobs = source.text.contains('@');
        super::WIDE.with(|w| w.set(true));
        super::VQE_MODE.with(|m| m.set(knobs));
        let parsed = source.parse();
        super::VQE_MODE.with(|m| m.set(false));
        super::WIDE.with(|w| w.set(false));
        parsed.ok_or_else(super::api::parse_failure)
    })
}

/// Whether the parse starting now has its chip or mapping from outside; true once.
pub(super) fn take_outside() -> bool {
    OUTSIDE.with(Cell::take)
}

/// Runs a hardware command with the mapping a prompt session shows (chip name, start of each
/// qubit).
pub(super) fn on_screen<T>(
    placement: Option<(String, Vec<usize>)>,
    minimize: Minimize,
    command: impl FnOnce() -> T,
) -> T {
    SCREEN.with(|s| *s.borrow_mut() = placement);
    SCREEN_MINIMIZE.set(minimize);
    let result = command();
    SCREEN.with(|s| s.borrow_mut().take());
    SCREEN_MINIMIZE.take();
    result
}

/// What a hardware command keeps small without `--minimize`.
pub(super) fn screen_minimize() -> Minimize {
    SCREEN_MINIMIZE.get()
}

/// Runs a parse with `ask`'s chip and mapping standing in for the file's own.
pub(super) fn outside<T>(ask: &Ask, parse: impl FnOnce() -> T) -> T {
    OUTSIDE.with(|o| o.set(ask.any()));
    OUTSIDE_CHIP.set(ask.chip.is_some());
    let result = parse();
    OUTSIDE.with(|o| o.set(false));
    OUTSIDE_CHIP.set(false);
    result
}

pub(super) fn ask(chip: Option<&str>, map: Option<&str>, minimize: Minimize) -> Ask {
    Ask {
        chip: chip.map(String::from),
        map: map.map(|m| Pins::Text(m.to_string())),
        minimize,
    }
}

fn placed(circuit: &Circuit, ask: &Ask) -> Result<Resolved, String> {
    resolve(circuit, ask)?.ok_or_else(|| {
        "this circuit has no CHIP line: add one, for example 'CHIP line 5', or give --chip"
            .to_string()
    })
}

pub(super) fn mapping(
    src: Program,
    chip: Option<&str>,
    map: Option<&str>,
    minimize: Minimize,
    compared: bool,
) -> Result<Mapping, String> {
    let ask = ask(chip, map, minimize);
    let circuit = read(src, &ask)?;
    mapped(&circuit, &ask, &placed(&circuit, &ask)?, compared)
}

/// OpenQASM 3.0 (or 2.0) of `circuit` on the chip's qubits.
pub(super) fn qasm_of(
    circuit: &Circuit,
    ask: &Ask,
    v3: bool,
) -> Result<(String, Vec<String>), String> {
    let on = placed(circuit, ask)?;
    let routed = route(circuit, &on, true)?;
    let mut physical = circuit.with_ops(cancel_next_to_swaps(routed.ops));
    physical.qubits = on.chip.n;
    let (text, mut warnings) = super::qasm::export_mapped(&physical, v3, circuit.qubits)?;
    let pairs = map_text(&on.at);
    warnings.push(format!(
        "qubits are the chip's ({}, starting from {pairs}); bits stay numbered by circuit qubit",
        files::short(&on.chip.name)
    ));
    Ok((text, warnings))
}

/// The pair of a CNOT: one control, one target.
fn cx_of(op: &Op) -> Option<(usize, usize)> {
    match (op.controls.as_slice(), op.targets.as_slice()) {
        (&[c], &[t]) if is_gate(op) && !op.measure && op.gate == "X" && op.big.is_none() => {
            Some((c, t))
        }
        _ => None,
    }
}

/// A routing SWAP is three CNOTs: next to a CNOT on the same two qubits, one of them and that
/// CNOT cancel, so both are written as two CNOTs. Only the exported program changes.
fn cancel_next_to_swaps(ops: Vec<Op>) -> Vec<Op> {
    let is_routing = |op: &Op| op.gate == "SWAP" && op.controls_raw == ROUTE && op.cond.is_none();
    let cx = |like: &Op, c: usize, t: usize| {
        let mut op = blank_op("X", like.line, vec![t], like.loops.clone());
        op.controls = vec![c];
        op.controls_raw = list(&op.controls);
        op.targets_raw = list(&op.targets);
        op
    };
    let mut out: Vec<Option<Op>> = Vec::new();
    // the last op in `out` on each qubit; a block or a loop jump ends every one
    let mut last: HashMap<usize, usize> = HashMap::new();
    for mut op in ops {
        if let Some(c) = &mut op.cond {
            c.body = cancel_next_to_swaps(std::mem::take(&mut c.body));
        }
        if op.cond.is_some() || super::is_loop_control_gate(&op.gate) {
            last.clear();
            out.push(Some(op));
            continue;
        }
        let qubits: Vec<usize> = op.controls.iter().chain(&op.targets).copied().collect();
        // the op just before on both of the pair, in the same loop passes
        let before = match qubits[..] {
            [a, b] => last
                .get(&a)
                .filter(|&&i| last.get(&b) == Some(&i))
                .copied()
                .filter(|&i| out[i].as_ref().is_some_and(|o| o.loops == op.loops)),
            _ => None,
        };
        let previous = before.and_then(|i| out[i].as_ref());
        let pair = |o: &Op| {
            let mut p: Vec<usize> = o.controls.iter().chain(&o.targets).copied().collect();
            p.sort_unstable();
            p
        };
        let same = previous.is_some_and(|p| pair(p) == pair(&op));
        // (the CNOT's direction, the SWAP's place)
        let found = match (before, previous) {
            (Some(i), Some(p)) if same && is_routing(&op) => cx_of(p).map(|(c, t)| (i, c, t, true)),
            (Some(i), Some(p)) if same && is_routing(p) => {
                cx_of(&op).map(|(c, t)| (i, c, t, false))
            }
            _ => None,
        };
        let put: Vec<Op> = match found {
            // CNOT then SWAP: the two CNOTs the other way round and then the same way
            Some((i, c, t, true)) => {
                out[i] = None;
                vec![cx(&op, t, c), cx(&op, c, t)]
            }
            // SWAP then CNOT: the same way and then the other way round
            Some((i, c, t, false)) => {
                out[i] = None;
                vec![cx(&op, c, t), cx(&op, t, c)]
            }
            None => vec![op],
        };
        for op in put {
            for &q in op.controls.iter().chain(&op.targets) {
                last.insert(q, out.len());
            }
            out.push(Some(op));
        }
    }
    out.into_iter().flatten().collect()
}

pub(super) fn mapped_qasm(
    src: Program,
    chip: Option<&str>,
    map: Option<&str>,
    v3: bool,
    minimize: Minimize,
) -> Result<(String, Vec<String>), String> {
    let ask = ask(chip, map, minimize);
    let circuit = read(src, &ask)?;
    qasm_of(&circuit, &ask, v3)
}

impl Circuit {
    fn with_ops(&self, ops: Vec<Op>) -> Circuit {
        Circuit {
            noise: self.noise,
            rules: self.rules.clone(),
            ops,
            qubits: self.qubits,
            registers: self
                .registers
                .iter()
                .map(|r| Register {
                    name: r.name.clone(),
                    size: r.size,
                })
                .collect(),
            prelude: self.prelude.clone(),
            warnings: self.warnings.clone(),
            design: self.design.clone(),
        }
    }
}

/// The start of each qubit for a hardware run on `device`, when the file's `CHIP` is that
/// chip and it has a `MAP`.
pub(super) fn layout_for(circuit: &Circuit, device: &str) -> Result<Option<Vec<usize>>, String> {
    if let Some((chip, at)) = SCREEN.with(|s| s.borrow().clone())
        && chip == device
        && at.len() == circuit.qubits
    {
        return Ok(Some(at));
    }
    let design = &circuit.design;
    let same = design.chip.as_ref().is_some_and(|c| c.name == device);
    if !same || design.pins.is_none() {
        return Ok(None);
    }
    Ok(resolve(circuit, &Ask::default())?.map(|r| r.at))
}

// ---- The `cliq>` prompt -------------------------------------------------------------------------

const PROMPT_USAGE: &str = "Usage: map (picture and SWAPs), map 0 3 (move circuit qubit 0 to chip qubit 3), map auto (CLIQ's suggestion), map minimize swaps|depth, map save (write the MAP line into the file)";

/// The chip of a prompt session: where the qubits sit, and the circuit with its SWAPs marked.
pub(super) struct Board {
    ask: Ask,
    on: Option<Resolved>,
    /// The file's `MAP` line, 0 without one (`map save` adds one).
    map_line: usize,
}

/// What `map ...` at the prompt did.
pub(super) enum Reply {
    Text(String),
    Problem(String),
    /// The mapping changed: go on with this board and these steps.
    Moved(Box<Board>, Box<Circuit>, String),
}

impl Board {
    /// The board of a loaded circuit, the circuit the session steps through when there is a
    /// chip, and why it has no SWAPs to show if it should have.
    pub(super) fn new(base: &Circuit, ask: Ask) -> (Board, Option<Circuit>, Option<String>) {
        let found = resolve(base, &ask).and_then(|on| {
            on.map(|on| marked(base, &on).map(|shown| (on, shown)))
                .transpose()
        });
        let map_line = base.design.map_line;
        let (on, shown, problem) = match found {
            Ok(Some((on, shown))) => (Some(on), Some(shown), None),
            other => (None, None, other.err()),
        };
        (Board { ask, on, map_line }, shown, problem)
    }

    pub(super) fn minimize(&self) -> Minimize {
        self.ask.minimize
    }

    /// The chip and start of each qubit shown, when there is a chip.
    pub(super) fn placement(&self) -> Option<(String, Vec<usize>)> {
        self.on
            .as_ref()
            .map(|on| (on.chip.name.clone(), on.at.clone()))
    }

    /// `map`, `map Q P`, `map auto`, `map save`; `args` is what follows `map`. `loaded` is the
    /// file's text as the session read it, and `map save` changes both.
    pub(super) fn command(
        &mut self,
        base: &Circuit,
        args: &str,
        path: &str,
        qasm: bool,
        loaded: &mut String,
    ) -> Reply {
        let words: Vec<&str> = args.split_whitespace().collect();
        let has_chip = self.ask.chip.is_some() || base.design.chip.is_some();
        if !has_chip {
            return Reply::Problem(
                "This circuit has no CHIP line: add one, for example 'CHIP line 5', and type 'recompile' (or start with --chip)."
                    .to_string(),
            );
        }
        match words.as_slice() {
            [] => match self.report(base) {
                Ok(t) => Reply::Text(t),
                Err(e) => Reply::Problem(e),
            },
            [w] if w.eq_ignore_ascii_case("auto") => {
                let mut ask = self.ask.clone();
                ask.map = Some(Pins::Auto);
                self.moved(base, ask)
            }
            [w, what] if w.eq_ignore_ascii_case("minimize") => match Minimize::parse(what) {
                Ok(minimize) => {
                    let mut ask = self.ask.clone();
                    ask.minimize = minimize;
                    self.moved(base, ask)
                }
                Err(e) => Reply::Problem(e),
            },
            [w] if w.eq_ignore_ascii_case("save") => match self.save(base, path, qasm, loaded) {
                Ok(t) => Reply::Text(t),
                Err(e) => Reply::Problem(e),
            },
            [q, p] => {
                let Some(on) = &self.on else {
                    return Reply::Problem(
                        "There is no mapping to change yet: type 'map auto' first.".to_string(),
                    );
                };
                let q = q.parse().ok().or_else(|| {
                    let named = base.design.defines.iter().find(|d| d.0 == *q);
                    named.map(|d| d.1)
                });
                let (Some(q), Ok(p)) = (q, p.parse::<usize>()) else {
                    return Reply::Problem(PROMPT_USAGE.to_string());
                };
                let mut at = on.at.clone();
                if let Err(e) = check_pins(&on.chip, at.len(), &[(q, p)]) {
                    return Reply::Problem(e);
                }
                if let Some(other) = at.iter().position(|&x| x == p) {
                    at[other] = at[q];
                }
                at[q] = p;
                let mut ask = self.ask.clone();
                ask.map = Some(Pins::All(at));
                self.moved(base, ask)
            }
            _ => Reply::Problem(PROMPT_USAGE.to_string()),
        }
    }

    fn report(&self, base: &Circuit) -> Result<String, String> {
        // with no board the reason is worth saying again
        let on = match &self.on {
            Some(on) => on.clone(),
            None => placed(base, &self.ask)?,
        };
        Ok(report(&measure(base, &on)?, &on))
    }

    fn moved(&self, base: &Circuit, ask: Ask) -> Reply {
        let (mut board, shown, problem) = Board::new(base, ask);
        // `map save` may have added the line since the file was read
        board.map_line = self.map_line;
        match (shown, problem) {
            (_, Some(e)) => Reply::Problem(e),
            (Some(shown), None) => match board.report(base) {
                Ok(t) => Reply::Moved(Box::new(board), Box::new(shown), t),
                Err(e) => Reply::Problem(e),
            },
            (None, None) => Reply::Problem("This circuit has no chip.".to_string()),
        }
    }

    fn save(
        &mut self,
        base: &Circuit,
        path: &str,
        qasm: bool,
        loaded: &mut String,
    ) -> Result<String, String> {
        let Some(on) = &self.on else {
            return Err("There is no mapping to save.".to_string());
        };
        let line = map_text(&on.at);
        if qasm {
            return Err(format!(
                "An OpenQASM file has no MAP line: run it with --map \"{}\".",
                line.trim_start_matches("MAP ")
            ));
        }
        match &base.design.chip {
            None if on.chip.source.is_some() => {
                return Err(
                    "The file has no CHIP line, so a MAP line would be an error there: copy the chip file next to it and add 'CHIP file NAME'."
                        .to_string(),
                );
            }
            None => {
                return Err(format!(
                    "The file has no CHIP line, so a MAP line would be an error there: add 'CHIP {}' to it first.",
                    files::short(&on.chip.name)
                ));
            }
            Some(c) if c.name != on.chip.name => {
                return Err(format!(
                    "The file says CHIP {} but this mapping is for {}: change the CHIP line first.",
                    files::short(&c.name),
                    files::short(&on.chip.name)
                ));
            }
            // the chip of `--noise` only: a MAP line would not run without it
            Some(c) if self.map_line == 0 && !states_chip(loaded, &c.name) => {
                return Err(format!(
                    "The file has no CHIP line, so a MAP line would be an error there: add 'CHIP {}' to it first.",
                    files::short(&c.name)
                ));
            }
            Some(_) => {}
        }
        let bytes = std::fs::read(path).map_err(|e| format!("Cannot read {path}: {e}"))?;
        let text = String::from_utf8(bytes)
            .map_err(|_| "The file is not UTF-8 text, so CLIQ will not rewrite it.".to_string())?;
        if text != *loaded {
            return Err(
                "The file changed since it was loaded: type 'recompile' first.".to_string(),
            );
        }
        let (new, no) = with_map_line(&text, self.map_line, base.design.chip_line, &line).ok_or(
            "CLIQ cannot find the line to change (the file has unusual line endings): write the MAP line by hand.",
        )?;
        std::fs::write(path, &new).map_err(|e| format!("Cannot write {path}: {e}"))?;
        *loaded = new;
        let added = self.map_line == 0;
        self.map_line = no;
        self.ask.map = Some(Pins::All(on.at.clone()));
        let hint = if added {
            " (a new line: 'recompile' renumbers the steps' line numbers)"
        } else {
            ""
        };
        Ok(format!("Saved line {no}: {line}{hint}"))
    }
}

/// Whether `line` is `NOISE FROM`, of `name` if one is given: such a line states the chip too.
fn noise_from(line: &str, name: Option<&str>) -> bool {
    let mut words = super::strip_comment(line).split_whitespace();
    let mut next = |want: &str| words.next().is_some_and(|w| w.eq_ignore_ascii_case(want));
    next("NOISE") && next("FROM") && name.is_none_or(next)
}

/// Whether `text` itself says which chip it runs on, so that a `MAP` line in it still runs.
fn states_chip(text: &str, name: &str) -> bool {
    text.lines().any(|line| {
        let chip = keyword(super::strip_comment(line)).is_some_and(|k| k.0 == "CHIP");
        chip || noise_from(line, Some(name))
    })
}

/// `text` with its `MAP` line replaced by `map` (indentation and comment kept), or `map` added
/// under the `CHIP` or `NOISE FROM` line; and the number of that line.
pub(super) fn with_map_line(
    text: &str,
    map_line: usize,
    chip_line: usize,
    map: &str,
) -> Option<(String, usize)> {
    let mut lines: Vec<String> = text.split_inclusive('\n').map(String::from).collect();
    let starts =
        |line: &str, word: &str| keyword(super::strip_comment(line)).is_some_and(|k| k.0 == word);
    let ending = |line: &str| {
        if line.ends_with("\r\n") {
            "\r\n"
        } else if line.ends_with('\n') {
            "\n"
        } else {
            ""
        }
    };
    let no = if map_line > 0 {
        let i = map_line - 1;
        let old = lines.get(i)?.clone();
        if !starts(&old, "MAP") {
            return None;
        }
        let end = ending(&old);
        let body = &old[..old.len() - end.len()];
        let indent = &body[..body.len() - body.trim_start().len()];
        let comment = body.find('#').map_or_else(String::new, |h| {
            let before = &body[..h];
            format!("{}{}", &before[before.trim_end().len()..], &body[h..])
        });
        lines[i] = format!("{indent}{map}{comment}{end}");
        map_line
    } else {
        let i = chip_line.checked_sub(1)?;
        let chip = lines.get(i)?;
        if !starts(chip, "CHIP") && !noise_from(chip, None) {
            return None;
        }
        let end = ending(chip);
        if end.is_empty() {
            lines[i].push('\n');
            lines.insert(i + 1, map.to_string());
        } else {
            lines.insert(i + 1, format!("{map}{end}"));
        }
        i + 2
    };
    Some((lines.concat(), no))
}

// ---- `cliq map` ---------------------------------------------------------------------------------

const USAGE: &str = "\
Usage: cliq map <file.cliq | file.qasm> [--chip SHAPE] [--map \"0->2,1->0\"] [--json]
                [--minimize swaps|depth] [--compare] [--save-layout out.json]
       cliq map <file.qasm | file.cliq> --routed --chip CHIP [--json]
       cliq map --chips

Puts the circuit's qubits on a chip and counts the SWAPs that costs. The file's CHIP and MAP
lines are used; --chip and --map win over them. Without a MAP, CLIQ suggests one.

  --chip SHAPE   line 5, ring 6, grid 2x3, star 5, full 4, \"links 0-1, 1-2\" or ibm_torino,
                 or a chip file (.json, .txt or a path): a Qiskit backend configuration or
                 list of pairs, a pytket Architecture, Braket device properties, or text
                 pairs; in a circuit write CHIP file NAME
  --map PAIRS    circuit qubit -> chip qubit; qubits left out get CLIQ's suggestion.
                 Or a .json file: [3, 4, 5] (Qiskit's layout) or {\"0\": 3}
  --save-layout F  write the start mapping to F as [3, 4, 5], Qiskit's initial_layout
  --routed       the file is already on the chip's qubits (for example transpiled by
                 Qiskit): count its gates and list those on unjoined qubits (exit 1)
  --minimize M   keep the SWAPs (swaps, the default) or the depth (depth) small
  --compare      also show the first router (walk), the look-ahead one and, on a small
                 chip, the fewest possible
  --qasm         read the file as OpenQASM (automatic for .qasm files)
  --json         the same numbers as JSON
  --chips        list the shapes and the bundled IBM chips
";

/// `cliq map ...`
pub(super) fn run(args: &[std::ffi::OsString]) -> std::process::ExitCode {
    use std::io::Write as _;
    use std::process::ExitCode;
    let mut file = None;
    let (mut chip, mut map) = (None, None);
    let (mut json_out, mut qasm, mut list) = (false, false, false);
    let (mut minimize, mut compared) = (Minimize::default(), false);
    let (mut routed_only, mut save, mut minimized) = (false, None, false);
    let mut it = args.iter().map(|a| a.to_string_lossy().into_owned());
    while let Some(a) = it.next() {
        let (key, inline) = match a.split_once('=') {
            Some((k, v)) if k.starts_with("--") => (k.to_string(), Some(v.to_string())),
            _ => (a.clone(), None),
        };
        match key.as_str() {
            "--help" | "-h" => {
                print!("{USAGE}");
                return ExitCode::SUCCESS;
            }
            "--chips" => list = true,
            "--json" => json_out = true,
            "--compare" => compared = true,
            "--routed" => routed_only = true,
            "--qasm" => qasm = true,
            "--chip" | "--map" | "--minimize" | "--save-layout" => {
                // `--save-layout --json` is a forgotten name, not a file called --json
                let next = || {
                    it.next()
                        .filter(|v| key != "--save-layout" || !v.starts_with("--"))
                };
                let Some(v) = inline.or_else(next) else {
                    return super::fail(&format!("Error: {key} needs a value (cliq map --help)"));
                };
                match key.as_str() {
                    "--chip" => chip = Some(v),
                    "--map" => map = Some(v),
                    "--save-layout" => save = Some(v),
                    _ => match Minimize::parse(&v) {
                        Ok(m) => (minimize, minimized) = (m, true),
                        Err(e) => return super::fail(&format!("Error: {e}")),
                    },
                }
            }
            k if k.starts_with('-') && k.len() > 1 => {
                return super::fail(&format!(
                    "Error: Unknown option '{a}' (see cliq map --help)"
                ));
            }
            _ if file.is_some() => {
                return super::fail("Error: cliq map takes one circuit file");
            }
            _ => file = Some(a),
        }
    }
    let mut out = std::io::stdout().lock();
    if list {
        for (name, what) in chips() {
            // a reader that stops early (`| head`) is not an error
            if writeln!(out, "  {name:<16} {what}").is_err() {
                break;
            }
        }
        return ExitCode::SUCCESS;
    }
    let Some(file) = file else {
        let _ = write!(std::io::stderr().lock(), "{USAGE}");
        return ExitCode::from(1);
    };
    if routed_only && (map.is_some() || save.is_some() || compared || minimized) {
        return super::fail(
            "Error: --routed only checks the circuit as it is: it takes --chip, --json and --qasm",
        );
    }
    let _folder = Folder::of(&file);
    let text = match std::fs::read(&file) {
        Ok(b) => String::from_utf8_lossy(&b).into_owned(),
        Err(e) => return super::fail(&format!("Error: cannot read {file}: {e}")),
    };
    let qasm = qasm || file.to_ascii_lowercase().ends_with(".qasm");
    if routed_only {
        return match routed::check(Program { text: &text, qasm }, chip.as_deref()) {
            Ok((r, warnings)) => {
                eprint!("{warnings}");
                let text = if json_out {
                    format!("{}\n", routed::json(&r))
                } else {
                    routed::text(&r)
                };
                let _ = out.write_all(text.as_bytes());
                ExitCode::from(u8::from(!r.ok))
            }
            Err(e) => super::fail(&format!("Error: {e}")),
        };
    }
    let ask = ask(chip.as_deref(), map.as_deref(), minimize);
    let _files = super::noise::Files::beside(&file).enter();
    let result = read(Program { text: &text, qasm }, &ask).and_then(|circuit| {
        if !circuit.warnings.is_empty() {
            eprint!("{}", circuit.warnings);
        }
        let on = placed(&circuit, &ask)?;
        let m = mapped(&circuit, &ask, &on, compared)?;
        if let Some(to) = &save {
            let chip_file = routed::chip_file(&circuit, chip.as_deref());
            let keep: Vec<&std::path::Path> = std::iter::once(std::path::Path::new(&file))
                .chain(chip_file.as_deref())
                .chain(circuit.design.chip_file.as_deref())
                .collect();
            files::save_layout(to, &m.mapping, &keep)?;
            eprintln!("Saved the layout to {to}");
        }
        Ok(if json_out {
            format!("{}\n", json(&m))
        } else {
            report(&m, &on)
        })
    });
    match result {
        Ok(text) => {
            let _ = out.write_all(text.as_bytes());
            ExitCode::SUCCESS
        }
        Err(e) => super::fail(&format!("Error: {e}")),
    }
}

// ---- Text -------------------------------------------------------------------------------------

/// Text grids wider than this are replaced by the list.
const PICTURE_WIDTH: usize = 110;

/// The chip with the circuit qubit on each of its qubits.
fn picture(chip: &Chip, at: &[usize]) -> String {
    let mut who: Vec<Option<usize>> = vec![None; chip.n];
    for (q, &p) in at.iter().enumerate() {
        who[p] = Some(q);
    }
    let label = |p: usize| who[p].map_or_else(|| "\u{b7}".to_string(), |q| format!("q{q}"));
    // small chips show the chip's numbers too
    let numbers = chip.n <= 36;
    let node = |p: usize| {
        if numbers {
            format!("{p}:{}", label(p))
        } else {
            label(p)
        }
    };
    let width = (0..chip.n)
        .map(|p| node(p).chars().count())
        .max()
        .unwrap_or(1);
    if let Some(cells) = chip.cells() {
        let cols = cells.iter().map(|c| c.0 + 1).max().unwrap_or(1);
        let rows = cells.iter().map(|c| c.1 + 1).max().unwrap_or(1);
        let step = width + 2;
        if cols * step <= PICTURE_WIDTH {
            let mut nodes = vec![vec![' '; cols * step]; rows];
            let mut down = vec![vec![' '; cols * step]; rows];
            for (p, &(x, y)) in cells.iter().enumerate() {
                for (k, ch) in node(p).chars().enumerate() {
                    nodes[y][x * step + k] = ch;
                }
            }
            for &(a, b) in &chip.links {
                let (from, to) = (cells[a], cells[b]);
                if from.1 == to.1 {
                    let (l, r) = if from.0 < to.0 { (a, b) } else { (b, a) };
                    let (x, y) = cells[l];
                    let start = x * step + node(l).chars().count();
                    for c in &mut nodes[y][start..cells[r].0 * step] {
                        *c = '\u{2500}';
                    }
                } else {
                    down[from.1.min(to.1)][from.0 * step] = '\u{2502}';
                }
            }
            let mut out = String::new();
            for (y, row) in nodes.iter().enumerate() {
                let line: String = row.iter().collect();
                let _ = writeln!(out, "  {}", line.trim_end());
                if y + 1 < rows {
                    let line: String = down[y].iter().collect();
                    let _ = writeln!(out, "  {}", line.trim_end());
                }
            }
            return out;
        }
    }
    let mut out = String::new();
    if chip.shape == Shape::Ring && chip.n <= 16 {
        let parts: Vec<String> = (0..chip.n).map(node).collect();
        let _ = writeln!(out, "  {} \u{2500} (back to 0)", parts.join(" \u{2500} "));
        return out;
    }
    // no flat drawing: each qubit in use, and what it is joined to
    let g = chip.graph();
    if chip.shape == Shape::Full {
        let parts: Vec<String> = (0..chip.n).map(node).collect();
        let _ = writeln!(out, "  {}   (every pair is joined)", parts.join("  "));
        return out;
    }
    let shown: Vec<usize> = (0..chip.n)
        .filter(|&p| chip.n <= 36 || who[p].is_some())
        .filter(|&p| chip.shape != Shape::File || !g.adj[p].is_empty() || who[p].is_some())
        .collect();
    for p in shown {
        let joined: Vec<String> = g.adj[p].iter().map(|&o| node_name(o, &who)).collect();
        let _ = writeln!(
            out,
            "  {:<8} joined to {}",
            node_name(p, &who),
            joined.join(", ")
        );
    }
    out
}

fn node_name(p: usize, who: &[Option<usize>]) -> String {
    match who[p] {
        Some(q) => format!("{p}:q{q}"),
        None => format!("{p}:\u{b7}"),
    }
}

/// What `cliq map` and the prompt's `map` print.
pub(super) fn report(m: &Mapping, on: &Resolved) -> String {
    const SHOWN: usize = 20;
    let mut s = String::new();
    let plural = |n: usize, w: &str| format!("{n} {w}{}", if n == 1 { "" } else { "s" });
    let _ = writeln!(
        s,
        "Chip: {} ({}, {})",
        files::short(&m.chip),
        plural(m.chip_qubits, "qubit"),
        plural(m.links.len(), "link")
    );
    let pairs: Vec<String> = m
        .mapping
        .iter()
        .enumerate()
        .map(|(q, p)| format!("{} on {p}", m.names[q]))
        .collect();
    let _ = writeln!(s, "Mapping ({}): {}\n", m.how, pairs.join(", "));
    s.push_str(&picture(&on.chip, &m.mapping));
    let _ = writeln!(
        s,
        "\nSWAPs: {}   Gates on 2+ qubits: {}   Depth: {} -> {}",
        m.swaps, m.two_qubit_gates, m.depth_before, m.depth_after
    );
    let costly: Vec<&MapStep> = m.steps.iter().filter(|x| !x.swaps.is_empty()).collect();
    for step in costly.iter().take(SHOWN) {
        let qs: Vec<String> = step.qubits.iter().map(|q| format!("q{q}")).collect();
        let swaps: Vec<String> = step
            .swaps
            .iter()
            .map(|(a, b)| format!("{a}<->{b}"))
            .collect();
        let what = if step.gate == "UNDO" {
            "putting qubits back".to_string()
        } else {
            format!("{} {}", step.gate, qs.join(", "))
        };
        let _ = writeln!(
            s,
            "  line {}: {what} needs SWAP {}",
            step.line,
            swaps.join(", ")
        );
    }
    if costly.len() > SHOWN {
        let _ = writeln!(s, "  ... and {} more", costly.len() - SHOWN);
    }
    if let Some(clean) = m.no_swap_error {
        let used: Vec<String> = m
            .links
            .iter()
            .zip(&m.link_swaps)
            .zip(&m.link_noise)
            .filter(|((_, n), _)| **n > 0)
            .map(|((l, n), p)| {
                format!(
                    "  link {}-{}: {} at {}",
                    l.0,
                    l.1,
                    plural(*n, "SWAP"),
                    super::draw::short_number(*p)
                )
            })
            .collect();
        let _ = writeln!(
            s,
            "\nSWAP noise:{}",
            if used.is_empty() { " no SWAPs" } else { "" }
        );
        for line in used.iter().take(SHOWN) {
            let _ = writeln!(s, "{line}");
        }
        if used.len() > SHOWN {
            let _ = writeln!(s, "  ... and {} more links", used.len() - SHOWN);
        }
        let _ = writeln!(s, "Chance of no SWAP error: {:.1}%", clean * 100.0);
        if m.steps
            .iter()
            .any(|x| x.gate == "UNDO" || x.gate == "MEASURE")
        {
            let _ = writeln!(s, "  (each if/while body counted once)");
        }
    }
    if !m.compare.is_empty() {
        let _ = writeln!(
            s,
            "\nRouter        SWAPs  Depth  Start (circuit qubit -> chip qubit)"
        );
        for r in &m.compare {
            let _ = writeln!(
                s,
                "{:<12} {:>6} {:>6}  {}{}",
                r.router,
                r.swaps,
                r.depth,
                map_text(&r.mapping).trim_start_matches("MAP "),
                if r.used { "  (used)" } else { "" }
            );
        }
    }
    for note in &m.notes {
        let _ = writeln!(s, "Note: {note}");
    }
    let _ = writeln!(s, "\n{}", m.map_line);
    s
}

pub(super) fn routed_report(src: Program, chip: &str) -> Result<super::api::RoutedReport, String> {
    routed::check(src, Some(chip)).map(|r| r.0)
}

pub(super) fn routed_json(r: &super::api::RoutedReport) -> String {
    routed::json(r)
}

pub(super) fn json(m: &Mapping) -> String {
    let num = |n: usize| Json::Num(n as f64);
    let pairs = |v: &[(usize, usize)]| {
        Json::Arr(
            v.iter()
                .map(|&(a, b)| Json::Arr(vec![num(a), num(b)]))
                .collect(),
        )
    };
    let nums = |v: &[usize]| Json::Arr(v.iter().map(|&n| num(n)).collect());
    let strings = |v: &[String]| Json::Arr(v.iter().map(Json::s).collect());
    let steps = m
        .steps
        .iter()
        .map(|s| {
            Json::obj([
                ("line", num(s.line)),
                ("gate", Json::s(&s.gate)),
                ("qubits", nums(&s.qubits)),
                ("swaps", pairs(&s.swaps)),
            ])
        })
        .collect();
    let positions = m
        .positions
        .iter()
        .map(|&(x, y)| Json::Arr(vec![Json::Num(x), Json::Num(y)]))
        .collect();
    let compare = m
        .compare
        .iter()
        .map(|r| {
            Json::obj([
                ("router", Json::s(&r.router)),
                ("swaps", num(r.swaps)),
                ("depth", num(r.depth)),
                ("exact", Json::Bool(r.exact)),
                ("used", Json::Bool(r.used)),
                ("mapping", nums(&r.mapping)),
                ("link_swaps", nums(&r.link_swaps)),
            ])
        })
        .collect();
    let mut fields = vec![
        ("chip", Json::s(&m.chip)),
        ("chip_qubits", num(m.chip_qubits)),
        ("links", pairs(&m.links)),
        ("positions", Json::Arr(positions)),
        ("names", strings(&m.names)),
        ("mapping", nums(&m.mapping)),
        ("how", Json::s(&m.how)),
        ("swaps", num(m.swaps)),
        ("two_qubit_gates", num(m.two_qubit_gates)),
        ("depth_before", num(m.depth_before)),
        ("depth_after", num(m.depth_after)),
        ("steps", Json::Arr(steps)),
        ("map_line", Json::s(&m.map_line)),
        ("notes", strings(&m.notes)),
        ("minimize", Json::s(&m.minimize)),
        ("exact", Json::Bool(m.exact)),
        ("link_swaps", nums(&m.link_swaps)),
        ("compare", Json::Arr(compare)),
    ];
    // only with NOISE SWAP or LINK lines
    if let Some(clean) = m.no_swap_error {
        // the rates are read as f32: print the digits of that, not of its f64 widening
        let written = |p: f64| (p as f32).to_string().parse().unwrap_or(p);
        let rates = m
            .link_noise
            .iter()
            .map(|&p| Json::Num(written(p)))
            .collect();
        fields.push(("link_noise", Json::Arr(rates)));
        fields.push(("no_swap_error", Json::Num(clean)));
    }
    Json::Obj(
        fields
            .into_iter()
            .map(|(k, v)| (k.to_string(), v))
            .collect(),
    )
    .to_string_compact()
}

#[cfg(test)]
mod tests;
