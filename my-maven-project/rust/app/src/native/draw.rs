//! `draw`: the whole circuit as a text picture, wrapped to a fixed width, optionally coloured.
//!
//! The picture is a grid: one row per qubit wire plus a gap row between neighbouring wires
//! (where vertical links run), and one column per drawn item. Each top-level op is a step; an
//! `if`/`while` block is one step drawn as an opening marker, its body and a closing marker.
//! Columns are packed into segments that fit the width; later segments continue underneath
//! with `«` / `»` markers and the qubit labels repeated. Steps not applied yet are drawn on a
//! dotted wire (and dimmed when coloured).

use super::{Circuit, Op};

/// What a cell shows, which decides its colour.
#[derive(Clone, Copy, PartialEq, Eq)]
enum St {
    Plain,
    Wire,
    Label,
    Ruler,
    Link,
    Control,
    NotTarget,
    Swap,
    Hadamard,
    Pauli,
    Phase,
    Rotation,
    Custom,
    Measure,
    Block,
    Loop,
    Noise,
    Route,
}

impl St {
    fn ansi(self) -> &'static str {
        match self {
            St::Plain => "",
            St::Wire => "\x1b[37m",
            St::Label => "\x1b[1m",
            St::Ruler => "\x1b[90m",
            St::Link => "\x1b[37m",
            St::Control => "\x1b[1;97m",
            St::NotTarget => "\x1b[1;91m",
            St::Swap => "\x1b[1;97m",
            St::Hadamard => "\x1b[96m",
            St::Pauli => "\x1b[91m",
            St::Phase => "\x1b[94m",
            St::Rotation => "\x1b[95m",
            St::Custom => "\x1b[93m",
            St::Measure => "\x1b[1;92m",
            St::Block => "\x1b[1;33m",
            St::Loop => "\x1b[90m",
            St::Noise => "\x1b[35m",
            St::Route => "\x1b[33m",
        }
    }
}

const DIM: &str = "\x1b[2m";
const RESET: &str = "\x1b[0m";

#[derive(Clone, Copy)]
struct Cell {
    ch: char,
    st: St,
}

/// One drawn column: `2q-1` rows of cells and an optional ruler label above it.
struct Col {
    rows: Vec<Vec<Cell>>,
    ruler: String,
    ruler_st: St,
    /// Where the ruler label starts: the column's centre before any widening.
    anchor: usize,
    applied: bool,
}

impl Col {
    fn width(&self) -> usize {
        self.rows.first().map_or(0, Vec::len)
    }
}

/// Which marks appear, for the legend.
#[derive(Default)]
struct Seen {
    control: bool,
    not: bool,
    swap: bool,
    measure: bool,
    multi: bool,
    block: bool,
    lp: bool,
    pending: bool,
    route: bool,
}

fn gate_style(name: &str) -> St {
    let base = name.split('(').next().unwrap_or(name);
    if name.contains('(') {
        return St::Rotation;
    }
    match base {
        "H" => St::Hadamard,
        "X" | "Y" | "Z" | "I" | "V" => St::Pauli,
        "S" | "T" | "U" | "SDG" | "TDG" | "Sdg" | "Tdg" | "P" => St::Phase,
        _ => St::Custom,
    }
}

struct Builder {
    qubits: usize,
    applied: bool,
    cols: Vec<Col>,
    seen: Seen,
}

impl Builder {
    fn height(&self) -> usize {
        2 * self.qubits - 1
    }

    fn blank(&self, w: usize) -> Col {
        let rows = (0..self.height())
            .map(|r| {
                let cell = if r % 2 == 0 {
                    Cell {
                        ch: '─',
                        st: St::Wire,
                    }
                } else {
                    Cell {
                        ch: ' ',
                        st: St::Plain,
                    }
                };
                vec![cell; w]
            })
            .collect();
        Col {
            rows,
            ruler: String::new(),
            ruler_st: St::Ruler,
            anchor: w / 2,
            applied: self.applied,
        }
    }

    fn put(col: &mut Col, row: usize, x: usize, text: &str, st: St) {
        for (k, ch) in text.chars().enumerate() {
            if let Some(c) = col.rows[row].get_mut(x + k) {
                *c = Cell { ch, st };
            }
        }
    }

    /// A marker column (`if`, `end`, `break`, a `for` iteration): a dashed line on every row.
    fn marker(&mut self, ruler: String, st: St) {
        let mut col = self.blank(3);
        let mark = if st == St::Loop { "┊" } else { "┆" };
        for r in 0..self.height() {
            Self::put(&mut col, r, 1, mark, st);
        }
        col.ruler = ruler;
        col.ruler_st = st;
        self.cols.push(col);
    }

    fn op(&mut self, op: &Op, ruler: String) {
        if let Some(c) = &op.cond {
            self.seen.block = true;
            let word = if c.is_while { "while" } else { "if" };
            self.marker(format!("{ruler}{word} {}", c.text.trim()), St::Block);
            for inner in &c.body {
                self.op(inner, String::new());
            }
            self.marker("end".into(), St::Block);
            return;
        }
        if op.gate == "INFO" {
            self.seen.lp = true;
            let text = op.info.as_deref().unwrap_or("");
            self.marker(format!("{ruler}{}", loop_label(text)), St::Loop);
            return;
        }
        if op.gate == super::route::ROUTE {
            self.route(op, ruler);
            return;
        }
        if op.gate == "BREAK" || op.gate == "CONTINUE" {
            self.seen.block = true;
            self.marker(format!("{ruler}{}", op.gate.to_lowercase()), St::Block);
            return;
        }
        self.gate(op, ruler);
    }

    /// A routing SWAP: `⇄` on the wires of the circuit qubits it moves; which chip qubits it
    /// swaps is written above.
    fn route(&mut self, op: &Op, ruler: String) {
        self.seen.route = true;
        let mut col = self.blank(3);
        for &q in &op.targets {
            Self::put(&mut col, 2 * q, 1, "⇄", St::Route);
        }
        col.ruler = format!("{ruler}swap {}", op.targets_raw);
        col.ruler_st = St::Route;
        self.cols.push(col);
    }

    fn gate(&mut self, op: &Op, ruler: String) {
        let (controls, targets) = (&op.controls, &op.targets);
        let all = controls.iter().chain(targets);
        let (Some(&lo), Some(&hi)) = (all.clone().min(), all.max()) else {
            let mut col = self.blank(3);
            col.ruler = ruler;
            self.cols.push(col);
            return;
        };
        let name = if op.measure { "M" } else { op.gate.as_str() };
        let joint = op.big.is_some() && targets.len() > 1;
        // A `MATRIX:` gate spanning several targets is always drawn as one box, even when its
        // name is `swap` (custom names are matched case-insensitively here but not by the parser).
        let is_swap = !joint && op.gate.eq_ignore_ascii_case("SWAP") && targets.len() == 2;
        let is_not = !joint && !op.measure && op.gate == "X" && !controls.is_empty();
        let style = if op.measure {
            St::Measure
        } else {
            gate_style(name)
        };
        let label_w = name.chars().count();
        // `─┤name├─`: one wire cell each side of the box
        let w = if is_swap || is_not { 5 } else { label_w + 4 };
        let mut col = self.blank(w);
        col.ruler = ruler;
        let x = w / 2;
        // left edge of the `┤name├` box, one wire cell in; only boxed gates use it (a swap or
        // NOT column is 5 wide, narrower than `┤SWAP├`, so there is no box offset to compute)
        let box_x = 1;
        let wire = |q: usize| 2 * q;

        // vertical link through every row between the outermost qubits
        let linked = !controls.is_empty() || is_swap || joint;
        if linked && lo != hi {
            for r in wire(lo)..=wire(hi) {
                let cross = if r % 2 == 0 { '┼' } else { '│' };
                Self::put(&mut col, r, x, &cross.to_string(), St::Link);
            }
        }
        if joint {
            // one box across all its targets: `┤ ├` on its qubits, `│ │` on the ones it spans
            self.seen.multi = true;
            let (tlo, thi) = (
                *targets.iter().min().unwrap_or(&lo),
                *targets.iter().max().unwrap_or(&hi),
            );
            let inner = " ".repeat(label_w);
            for r in wire(tlo)..=wire(thi) {
                let q_row = r % 2 == 0;
                let member = q_row && targets.contains(&(r / 2));
                let text = match (q_row, member) {
                    (true, true) => format!("┤{inner}├"),
                    _ => format!("│{inner}│"),
                };
                Self::put(&mut col, r, box_x, &text, style);
            }
            Self::put(&mut col, wire(targets[0]), box_x + 1, name, style);
        } else {
            for &t in targets {
                let r = wire(t);
                if is_swap {
                    self.seen.swap = true;
                    Self::put(&mut col, r, x, "×", St::Swap);
                } else if is_not {
                    self.seen.not = true;
                    Self::put(&mut col, r, x, "⊕", St::NotTarget);
                } else {
                    if op.measure {
                        self.seen.measure = true;
                    }
                    Self::put(&mut col, r, box_x, &format!("┤{name}├"), style);
                }
            }
        }
        for &c in controls {
            self.seen.control = true;
            Self::put(&mut col, wire(c), x, "●", St::Control);
        }
        self.cols.push(col);
    }
}

impl Builder {
    /// Widen a column (on its right) until its ruler label, which starts at the column's
    /// centre, ends at least one space before the next label: `if [0] == 1` over a short body.
    fn make_room_for_labels(&mut self) {
        let labelled: Vec<usize> = (0..self.cols.len())
            .filter(|&i| !self.cols[i].ruler.is_empty())
            .collect();
        for (k, &i) in labelled.iter().enumerate() {
            let need = self.cols[i].ruler.chars().count() + 1;
            let centre = self.cols[i].anchor;
            let room = match labelled.get(k + 1) {
                Some(&j) => {
                    let between: usize = self.cols[i..j].iter().map(Col::width).sum();
                    between - centre + self.cols[j].anchor
                }
                None => continue,
            };
            if need > room {
                let extra = need - room;
                for (r, row) in self.cols[i].rows.iter_mut().enumerate() {
                    let fill = if r % 2 == 0 {
                        Cell {
                            ch: '─',
                            st: St::Wire,
                        }
                    } else {
                        Cell {
                            ch: ' ',
                            st: St::Plain,
                        }
                    };
                    row.extend(std::iter::repeat_n(fill, extra));
                }
            }
        }
    }
}

/// `[for] iteration 2/4` -> `#2`, `[for] i=1 (iteration 2/4)` -> `i=1`.
fn loop_label(info: &str) -> String {
    let rest = info.trim_start_matches("[for]").trim();
    if let Some(n) = rest.strip_prefix("iteration ") {
        return format!("#{}", n.split('/').next().unwrap_or(n));
    }
    rest.split(" (").next().unwrap_or(rest).to_string()
}

/// How to draw: total width in characters and whether to use ANSI colours.
pub(super) struct Style {
    pub width: usize,
    pub color: bool,
}

/// The circuit as text; the first `applied` top-level ops have been applied.
/// The most gates drawn of a circuit wider than the simulator takes.
const MAX_WIDE_GATES: usize = 2_000;
/// The most gates times wire rows of any picture (a few hundred MB of cells).
const MAX_CELLS: usize = 1_500_000;

/// Why the circuit is not drawn: its picture would not fit in memory.
pub(super) fn too_big(circuit: &Circuit) -> Option<String> {
    fn count(ops: &[Op]) -> usize {
        ops.iter()
            .map(|op| 1 + op.cond.as_ref().map_or(0, |c| count(&c.body)))
            .sum()
    }
    let gates = count(&circuit.ops);
    let qubits = circuit.qubits.max(1);
    let most = MAX_CELLS / (2 * qubits - 1);
    let most = if qubits > super::MAX_QUBITS {
        most.min(MAX_WIDE_GATES)
    } else {
        most
    };
    (gates > most).then(|| {
        format!(
            "the picture is too big: {gates} gates on {qubits} qubits, and at most {most} gates are drawn at that width (loops count every pass): shorten a loop to draw a part of it"
        )
    })
}

pub(super) fn render(circuit: &Circuit, applied: usize, style: &Style) -> String {
    let mut out = String::new();
    let paint = |st: St, s: &str| -> String {
        if style.color && st != St::Plain {
            format!("{}{s}{RESET}", st.ansi())
        } else {
            s.to_string()
        }
    };
    let qubits = circuit.qubits.max(1);
    let steps = circuit.ops.len();
    let applied = applied.min(steps);
    let mut b = Builder {
        qubits,
        applied: true,
        cols: Vec::new(),
        seen: Seen::default(),
    };
    for (i, op) in circuit.ops.iter().enumerate() {
        b.applied = i < applied;
        b.op(op, format!("{} ", i + 1));
    }
    b.seen.pending = applied < steps;
    for col in &mut b.cols {
        // a step number alone, without the space that separates it from a marker's words
        let t = col.ruler.trim_end().len();
        col.ruler.truncate(t);
    }
    b.make_room_for_labels();

    let status = if applied == steps {
        "all applied".to_string()
    } else if applied == 0 {
        "none applied yet, dotted".to_string()
    } else {
        format!("{applied} applied, dotted from step {}", applied + 1)
    };
    let plural = |n: usize, w: &str| format!("{n} {w}{}", if n == 1 { "" } else { "s" });
    let head = [
        format!(
            "Circuit: {}, {}",
            plural(qubits, "qubit"),
            plural(steps, "step")
        ),
        format!("({status})"),
    ];
    let head: Vec<(String, usize)> = head
        .iter()
        .map(|s| (paint(St::Ruler, s), s.chars().count()))
        .collect();
    out.push_str(&wrap_items(&head, " ", style.width, 0));

    // segments: label, lead-in (`──` or `«─`), columns, lead-out (`──` or `─»`)
    let digits = (qubits - 1).to_string().len();
    // with a chip, the DEFINE names stand beside q0, q1
    let names = circuit
        .design
        .chip
        .as_ref()
        .filter(|_| !circuit.design.labels.is_empty())
        .map(|_| super::route::names(&circuit.design, qubits));
    let label_w = names.as_ref().map_or(1 + digits + 1, |n| {
        n.iter().map(|n| n.chars().count()).max().unwrap_or(0) + 1
    });
    let room = style.width.saturating_sub(label_w + 4).max(8);
    let mut segments: Vec<std::ops::Range<usize>> = Vec::new();
    let mut start = 0;
    let mut used = 0;
    for (i, col) in b.cols.iter().enumerate() {
        if i > start && used + col.width() > room {
            segments.push(start..i);
            start = i;
            used = 0;
        }
        used += col.width();
    }
    segments.push(start..b.cols.len());

    let wire_cell = |applied: bool| Cell {
        ch: if applied { '─' } else { '┄' },
        st: St::Wire,
    };
    let emit = |out: &mut String, cells: &[(Cell, bool)]| {
        let mut line = String::new();
        let mut cur: Option<(St, bool)> = None;
        let mut run = String::new();
        let flush = |line: &mut String, cur: Option<(St, bool)>, run: &mut String| {
            if run.is_empty() {
                return;
            }
            match cur {
                Some((st, dim)) if style.color && st != St::Plain => {
                    line.push_str(if dim { DIM } else { "" });
                    line.push_str(st.ansi());
                    line.push_str(run);
                    line.push_str(RESET);
                }
                _ => line.push_str(run),
            }
            run.clear();
        };
        for &(cell, applied) in cells {
            let key = (cell.st, !applied && cell.st != St::Label);
            if cur != Some(key) {
                flush(&mut line, cur, &mut run);
                cur = Some(key);
            }
            run.push(cell.ch);
        }
        flush(&mut line, cur, &mut run);
        out.push_str(line.trim_end());
        out.push('\n');
    };

    let last = segments.len() - 1;
    for (si, seg) in segments.iter().enumerate() {
        let cols = &b.cols[seg.clone()];
        let first_applied = cols.first().is_none_or(|c| c.applied);
        let last_applied = cols.last().is_none_or(|c| c.applied);
        out.push('\n');

        // ruler: each label starts at its column's centre and stops before the next one
        let total: usize = cols.iter().map(Col::width).sum();
        let mut ruler: Vec<(Cell, bool)> = vec![
            (
                Cell {
                    ch: ' ',
                    st: St::Plain
                },
                true
            );
            label_w + 2 + total + 2
        ];
        let mut x = label_w + 2;
        let mut marks: Vec<(usize, &Col)> = Vec::new();
        for c in cols {
            if !c.ruler.is_empty() {
                marks.push((x + c.anchor, c));
            }
            x += c.width();
        }
        for (k, &(pos, c)) in marks.iter().enumerate() {
            let end = marks
                .get(k + 1)
                .map_or(ruler.len(), |m| m.0.saturating_sub(1));
            let room = end.saturating_sub(pos);
            let text: Vec<char> = c.ruler.chars().collect();
            let shown: Vec<char> = if text.len() <= room {
                text
            } else if room >= 2 {
                text[..room - 1].iter().copied().chain(['…']).collect()
            } else {
                continue;
            };
            for (j, ch) in shown.into_iter().enumerate() {
                ruler[pos + j] = (Cell { ch, st: c.ruler_st }, c.applied);
            }
        }
        emit(&mut out, &ruler);

        for r in 0..b.height() {
            let mut line: Vec<(Cell, bool)> = Vec::new();
            let q_row = r % 2 == 0;
            let label = if q_row {
                match &names {
                    Some(n) => format!("{:<w$} ", n[r / 2], w = label_w - 1),
                    None => format!("q{:<w$} ", r / 2, w = digits),
                }
            } else {
                " ".repeat(label_w)
            };
            for ch in label.chars() {
                line.push((Cell { ch, st: St::Label }, true));
            }
            let space = Cell {
                ch: ' ',
                st: St::Plain,
            };
            let lead = if !q_row {
                [space, space]
            } else if si > 0 {
                [
                    Cell {
                        ch: '«',
                        st: St::Ruler,
                    },
                    wire_cell(first_applied),
                ]
            } else {
                [wire_cell(first_applied); 2]
            };
            line.extend(lead.map(|c| (c, first_applied)));
            for c in cols {
                for &cell in &c.rows[r] {
                    let cell = if cell.st == St::Wire {
                        wire_cell(c.applied)
                    } else {
                        cell
                    };
                    line.push((cell, c.applied));
                }
            }
            let tail = if !q_row {
                [space, space]
            } else if si < last {
                [
                    wire_cell(last_applied),
                    Cell {
                        ch: '»',
                        st: St::Ruler,
                    },
                ]
            } else {
                [wire_cell(last_applied); 2]
            };
            line.extend(tail.map(|c| (c, last_applied)));
            emit(&mut out, &line);
        }
    }

    out.push('\n');
    let s = &b.seen;
    let mut legend: Vec<(String, usize)> = vec![(paint(St::Ruler, "Legend:"), 7)];
    let mut item = |on: bool, mark: &str, st: St, what: &str| {
        if on {
            let n = mark.chars().count() + 1 + what.chars().count();
            legend.push((format!("{} {what}", paint(st, mark)), n));
        }
    };
    item(s.control, "●", St::Control, "control");
    item(s.not, "⊕", St::NotTarget, "NOT target");
    item(s.swap, "×", St::Swap, "swap");
    item(s.measure, "┤M├", St::Measure, "measure");
    item(s.multi, "┤ ├", St::Custom, "one gate on several qubits");
    item(s.block, "┆", St::Block, "if/while block");
    item(s.lp, "┊", St::Loop, "for iteration");
    item(
        s.route,
        "⇄",
        St::Route,
        "routing SWAP (numbers: chip qubits)",
    );
    item(s.pending, "┄", St::Wire, "not applied yet");
    if legend.len() > 1 {
        let (first, rest) = legend.split_at(1);
        // `Legend: ` then the items three spaces apart, continued under the first item
        let mut items = vec![(format!("{} {}", first[0].0, rest[0].0), 8 + rest[0].1)];
        items.extend(rest[1..].iter().cloned());
        out.push_str(&wrap_items(&items, "   ", style.width, 8));
    }
    if let Some(line) = circuit.design.noise.describe() {
        let items: Vec<(String, usize)> = line
            .into_iter()
            .map(|p| (paint(St::Noise, &p), p.chars().count()))
            .collect();
        out.push_str(&wrap_items(&items, " ", style.width, 2));
    }
    if let Some(parts) = noise_parts(circuit) {
        let n = parts.len();
        let items: Vec<(String, usize)> = parts
            .into_iter()
            .enumerate()
            .map(|(k, p)| {
                let p = if k > 0 && k + 1 < n {
                    format!("{p},")
                } else {
                    p
                };
                let len = p.chars().count();
                (paint(St::Noise, &p), len)
            })
            .collect();
        out.push_str(&wrap_items(&items, " ", style.width, 2));
    }
    out
}

/// Items (text, visible length) joined by `sep`, a new line (indented) where the next one
/// would pass the width.
fn wrap_items(items: &[(String, usize)], sep: &str, width: usize, indent: usize) -> String {
    let mut out = String::new();
    let mut used = 0;
    for (k, (text, len)) in items.iter().enumerate() {
        if k > 0 {
            if used + sep.len() + len > width {
                out.push('\n');
                out.push_str(&" ".repeat(indent));
                used = indent;
            } else {
                out.push_str(sep);
                used += sep.len();
            }
        }
        out.push_str(text);
        used += len;
    }
    out.push('\n');
    out
}

/// `0.10000000149011612` (a value read as f32) -> `0.1`: at most 6 decimals.
pub(super) fn short_number(v: f64) -> String {
    let s = format!("{v:.6}");
    let s = s.trim_end_matches('0').trim_end_matches('.');
    if s.is_empty() || s == "-" {
        "0".into()
    } else {
        s.to_string()
    }
}

/// The rates of `draw`'s noise line past this many are only counted.
const SHOWN_RATES: usize = 12;

fn noise_parts(circuit: &Circuit) -> Option<Vec<String>> {
    let n = &circuit.noise;
    if !n.any() {
        return None;
    }
    let mut parts: Vec<String> = Vec::new();
    for (v, off, what) in [
        (n.dep, 0.0, "depolarizing"),
        (n.fid, 1.0, "gate fidelity"),
        (n.damp, 0.0, "damping"),
        (n.phase, 0.0, "phase flip"),
        (n.bit, 0.0, "bit flip"),
        (n.meas, 0.0, "readout error"),
    ] {
        if v != off {
            parts.push(format!("{what} {}", short_number(v)));
        }
    }
    if n.meas1 != n.meas {
        if n.meas != 0.0 {
            parts.pop();
        }
        parts.push(format!(
            "readout error {} (0 read as 1), {} (1 read as 0)",
            short_number(n.meas),
            short_number(n.meas1)
        ));
    }
    let mut head = "Noise after every gate:";
    if n.narrow || n.timed || n.joint {
        // a narrower rate replaces the one for every gate, so that one does not hold everywhere
        head = if n.narrow {
            "Noise (the narrowest rate holds):"
        } else {
            "Noise:"
        };
        parts.extend(circuit.rules.described(short_number).take(SHOWN_RATES));
        let more = circuit.rules.len().saturating_sub(SHOWN_RATES);
        if more > 0 {
            parts.push(format!("and {more} more"));
        }
    }
    if parts.is_empty() {
        return None; // only SWAP noise, listed on its own line
    }
    if !circuit.noise.chip && (0..circuit.qubits).any(|q| circuit.relaxation(q, 0).is_some()) {
        parts.push(circuit.times_used());
    }
    parts.insert(0, head.into());
    Some(parts)
}

/// Width: `draw <n>`, else `CLIQ_DRAW_WIDTH`, else `COLUMNS`, else the terminal's, else 100.
pub(super) fn width(arg: Option<usize>) -> usize {
    let env = |k: &str| {
        std::env::var(k)
            .ok()
            .and_then(|v| v.trim().parse::<usize>().ok())
            .filter(|w| *w > 0)
    };
    arg.or_else(|| env("CLIQ_DRAW_WIDTH"))
        .or_else(|| env("COLUMNS"))
        .or_else(terminal_width)
        .unwrap_or(100)
        .max(20)
}

/// Colour: `CLIQ_COLOR=always|never`, else off with `NO_COLOR` or `TERM=dumb`, else on when
/// standard output is a terminal.
pub(super) fn color() -> bool {
    use std::io::IsTerminal;
    color_from(|k| std::env::var(k).ok(), std::io::stdout().is_terminal())
}

fn color_from(env: impl Fn(&str) -> Option<String>, terminal: bool) -> bool {
    match env("CLIQ_COLOR").as_deref() {
        Some("always") => return true,
        Some("never") => return false,
        _ => {}
    }
    if env("NO_COLOR").is_some_and(|v| !v.is_empty()) {
        return false;
    }
    if env("TERM").is_some_and(|t| t == "dumb") {
        return false;
    }
    terminal
}

#[cfg(unix)]
fn terminal_width() -> Option<usize> {
    #[repr(C)]
    struct WinSize {
        row: u16,
        col: u16,
        xpix: u16,
        ypix: u16,
    }
    unsafe extern "C" {
        fn ioctl(fd: i32, req: std::ffi::c_ulong, ...) -> i32;
    }
    #[cfg(any(target_os = "linux", target_os = "android"))]
    const TIOCGWINSZ: std::ffi::c_ulong = 0x5413;
    #[cfg(not(any(target_os = "linux", target_os = "android")))]
    const TIOCGWINSZ: std::ffi::c_ulong = 0x4008_7468;
    let mut ws = WinSize {
        row: 0,
        col: 0,
        xpix: 0,
        ypix: 0,
    };
    // SAFETY: TIOCGWINSZ writes one `winsize` into the struct we pass; fd 1 is stdout.
    let ok = unsafe { ioctl(1, TIOCGWINSZ, &mut ws as *mut WinSize) } == 0;
    (ok && ws.col > 0).then_some(ws.col as usize)
}

#[cfg(not(unix))]
fn terminal_width() -> Option<usize> {
    None
}

#[cfg(test)]
mod tests {
    use super::super::parse_circuit;
    use super::*;

    fn plain(w: usize) -> Style {
        Style {
            width: w,
            color: false,
        }
    }

    fn strip_ansi(s: &str) -> String {
        let mut out = String::new();
        let mut it = s.chars();
        while let Some(c) = it.next() {
            if c == '\x1b' {
                for d in it.by_ref() {
                    if d == 'm' {
                        break;
                    }
                }
            } else {
                out.push(c);
            }
        }
        out
    }

    fn picture(src: &str, applied: usize, style: &Style) -> String {
        let c = parse_circuit(src).expect("parses");
        render(&c, applied, style)
    }

    #[test]
    fn long_circuits_wrap_to_the_width() {
        let src: String = (0..30).map(|i| format!("H [{}]\n", i % 2)).collect();
        let out = picture(&src, 30, &plain(40));
        for line in out.lines() {
            assert!(line.chars().count() <= 40, "too wide: {line:?}");
        }
        let q0: Vec<&str> = out.lines().filter(|l| l.starts_with("q0 ")).collect();
        let q1 = out.lines().filter(|l| l.starts_with("q1 ")).count();
        assert!(q0.len() > 2, "expected several segments:\n{out}");
        assert_eq!(q0.len(), q1, "every segment repeats every qubit label");
        for (k, l) in q0.iter().enumerate() {
            assert_eq!(l.starts_with("q0 «"), k > 0, "{l}");
            assert_eq!(l.ends_with('»'), k + 1 < q0.len(), "{l}");
        }
        // the ruler numbers every step once, across the segments
        let steps: Vec<usize> = out
            .lines()
            .filter(|l| l.starts_with("   ") && !l.contains('│'))
            .flat_map(|l| l.split_whitespace().filter_map(|w| w.parse().ok()))
            .collect();
        assert_eq!(steps, (1..=30).collect::<Vec<_>>());
    }

    #[test]
    fn a_wide_gate_gets_a_segment_of_its_own() {
        let out = picture("Ry(pi/4) [0]\nRy(pi/4) [0]\n", 2, &plain(20));
        assert_eq!(out.lines().filter(|l| l.contains("┤Ry(pi/4)├")).count(), 2);
    }

    #[test]
    fn colour_only_adds_escapes() {
        let src = "H [0]\nX [0] [1]\nMEASURE [0,1]\nif [0] == 1:\n    Z [1]\nendif\n";
        let coloured = picture(
            src,
            2,
            &Style {
                width: 80,
                color: true,
            },
        );
        let flat = picture(src, 2, &plain(80));
        assert!(coloured.contains("\x1b["));
        assert!(!flat.contains('\x1b'));
        assert_eq!(strip_ansi(&coloured), flat);
        // gates, controls, NOT targets and measurements each have their own colour
        for (mark, st) in [
            ("┤H├", St::Hadamard),
            ("●", St::Control),
            ("⊕", St::NotTarget),
            ("┤M├", St::Measure),
        ] {
            assert!(
                coloured.contains(&format!("{}{mark}", st.ansi())),
                "{mark} not coloured"
            );
        }
        // steps not applied yet are dimmed
        assert!(coloured.contains(&format!("{DIM}{}┤M├", St::Measure.ansi())));
    }

    #[test]
    fn steps_not_applied_yet_are_dotted() {
        let out = picture("H [0]\nX [0] [1]\n", 1, &plain(80));
        assert!(out.contains("1 applied, dotted from step 2"), "{out}");
        let q1 = out.lines().find(|l| l.starts_with("q1 ")).expect("q1");
        assert!(q1.contains("───") && q1.contains("┄⊕┄"), "{q1}");
        let none = picture("H [0]\n", 0, &plain(80));
        assert!(none.contains("none applied yet"));
        assert!(
            !none
                .lines()
                .any(|l| l.starts_with("q0 ") && l.contains('─'))
        );
    }

    #[test]
    fn controls_link_through_the_qubits_between() {
        let out = picture("Rz(pi/2) [0] [2]\nSWAP [] [0,2]\n", 2, &plain(80));
        let rows: Vec<&str> = out.lines().filter(|l| l.starts_with('q')).collect();
        assert!(rows[0].contains('●') && rows[0].contains('×'));
        assert!(rows[1].contains('┼'), "{}", rows[1]);
        assert!(rows[2].contains("┤Rz(π/2)├") && rows[2].contains('×'));
        assert!(out.contains("Legend: ● control   × swap"));
    }

    #[test]
    fn a_matrix_on_several_qubits_is_one_box() {
        let src = "MATRIX: CN = [1 0 0 0, 0 1 0 0, 0 0 0 1, 0 0 1 0]\nCN [] [0,2]\n";
        let out = picture(src, 1, &plain(80));
        let rows: Vec<&str> = out.lines().filter(|l| l.starts_with('q')).collect();
        assert!(rows[0].contains("┤CN├"));
        assert!(rows[1].contains("│  │"), "{}", rows[1]);
        assert!(rows[2].contains("┤  ├"));
    }

    #[test]
    fn a_matrix_named_swap_is_still_one_box() {
        let src = "MATRIX: swap = [1 0 0 0, 0 0 1 0, 0 1 0 0, 0 0 0 1]\nswap [] [0,1]\n";
        let out = picture(src, 1, &plain(80));
        let rows: Vec<&str> = out.lines().filter(|l| l.starts_with('q')).collect();
        assert!(rows[0].contains("┤swap├"), "{out}");
        assert!(rows[1].contains("┤    ├"), "{out}");
        assert!(!out.contains('×'), "{out}");
    }

    #[test]
    fn block_and_loop_labels_are_written_out() {
        let src =
            "H [0]\nMEASURE [0]\nif [0] == 1:\n    X [1]\nendif\nfor i [2]:\n    H [i]\nendfor\n";
        let out = picture(src, 0, &plain(100));
        assert!(out.contains("3 if [0] == 1"), "{out}");
        assert!(out.contains(" end"));
        assert!(out.contains("i=0") && out.contains("i=1"), "{out}");
        assert!(out.contains("┊ for iteration"));
    }

    #[test]
    fn noise_is_listed_under_the_picture() {
        let out = picture("NOISE BITFLIP = 0.1\nH [0]\n", 1, &plain(80));
        assert!(
            out.contains("Noise after every gate: bit flip 0.1\n"),
            "{out}"
        );
    }

    #[test]
    fn colour_follows_no_color_and_the_terminal() {
        let env = |pairs: &'static [(&'static str, &'static str)]| {
            move |k: &str| {
                pairs
                    .iter()
                    .find(|(n, _)| *n == k)
                    .map(|(_, v)| (*v).to_string())
            }
        };
        assert!(color_from(env(&[]), true));
        assert!(!color_from(env(&[]), false), "not a terminal: plain");
        assert!(!color_from(env(&[("NO_COLOR", "1")]), true));
        assert!(
            color_from(env(&[("NO_COLOR", "")]), true),
            "empty NO_COLOR is unset"
        );
        assert!(!color_from(env(&[("TERM", "dumb")]), true));
        assert!(color_from(
            env(&[("CLIQ_COLOR", "always"), ("NO_COLOR", "1")]),
            false
        ));
        assert!(!color_from(env(&[("CLIQ_COLOR", "never")]), true));
    }

    #[test]
    fn width_has_a_floor() {
        assert_eq!(width(Some(50)), 50);
        assert_eq!(width(Some(5)), 20);
    }
}
