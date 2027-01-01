//! The click-and-drag circuit builder (ADR-071). The CLIQ text is the only source: `describe`
//! says what `draw` shows, column by column, and `edit` returns the text with one small change.
//! Every edit is read back by the parser and compared with the circuit it should give; an edit
//! that does not give it is refused.

use std::collections::{HashMap, HashSet};

use super::json::Json;
use super::{
    ALIASES, C, Circuit, Op, PARSE_ERROR, PARSE_WARNINGS, RESERVED, SHADOWED, STATEMENTS, Scope,
    Statement, VQE_MODE, angle_close, api, eval_entry, gates, is_ident, matrix_element,
    parse_define, parse_list, parse_macro_header, strip_comment,
};

/// Longer texts are not drawn (a shared link must stay cheap).
const MAX_TEXT: usize = 200_000;
/// More gates and markers than this are not drawn.
const MAX_COLUMNS: usize = 2_000;
/// `DEFINE` lines the diagram follows (each gate line is read against them).
const MAX_DEFINES: usize = 200;
/// The longest angle or matrix entry an edit takes.
const MAX_EXPR: usize = 200;

/// One line of the text and the characters that end it.
#[derive(Clone)]
struct Seg {
    text: String,
    end: &'static str,
}

/// The lines as the parser counts them: `\r\n`, `\r` or `\n` ends one.
fn split(src: &str) -> Vec<Seg> {
    let mut out = Vec::new();
    let mut rest = src;
    while !rest.is_empty() {
        let at = rest.find(['\r', '\n']).unwrap_or(rest.len());
        let (text, tail) = rest.split_at(at);
        let end = if tail.starts_with("\r\n") {
            "\r\n"
        } else if tail.starts_with('\r') {
            "\r"
        } else if tail.starts_with('\n') {
            "\n"
        } else {
            ""
        };
        out.push(Seg {
            text: text.to_string(),
            end,
        });
        rest = &tail[end.len()..];
    }
    out
}

fn join(segs: &[Seg]) -> String {
    segs.iter().flat_map(|s| [s.text.as_str(), s.end]).collect()
}

/// Puts `text` in as line `at` (0-based), ending lines as the file does.
fn insert_line(segs: &mut Vec<Seg>, at: usize, text: String) {
    let end = segs
        .iter()
        .map(|s| s.end)
        .find(|e| !e.is_empty())
        .unwrap_or("\n");
    let at = at.min(segs.len());
    if at == segs.len()
        && let Some(last) = segs.last_mut()
        && last.end.is_empty()
    {
        last.end = end;
    }
    segs.insert(at, Seg { text, end });
}

// ---- The circuit -------------------------------------------------------------------------------

struct Parsed {
    circuit: Circuit,
    warnings: Vec<String>,
    statements: Vec<Statement>,
}

fn parse(text: &str) -> Result<Parsed, String> {
    if text.len() > MAX_TEXT {
        return Err(format!(
            "the circuit is too long for the diagram ({} KB; at most {} KB)",
            text.len() / 1000,
            MAX_TEXT / 1000
        ));
    }
    api::narrow();
    PARSE_WARNINGS.with(|w| w.borrow_mut().clear());
    let _ = PARSE_ERROR.with(|e| e.borrow_mut().take());
    VQE_MODE.with(|m| m.set(text.contains('@')));
    // only drawn and edited here, so a wide circuit reads too
    let source = super::Source {
        text: text.to_string(),
        ..Default::default()
    };
    let circuit = super::parse_for_design(&source, &super::route::Ask::default());
    VQE_MODE.with(|m| m.set(false));
    let Some(circuit) = circuit else {
        return Err(api::parse_failure());
    };
    if count(&circuit.ops) > MAX_COLUMNS {
        return Err(format!(
            "the circuit is too long for the diagram (more than {MAX_COLUMNS} gates and markers)"
        ));
    }
    let warnings = api::lines(&circuit.warnings);
    let statements = STATEMENTS.with(|s| s.borrow().clone());
    Ok(Parsed {
        circuit,
        warnings,
        statements,
    })
}

fn count(ops: &[Op]) -> usize {
    ops.iter()
        .map(|o| o.cond.as_ref().map_or(1, |c| 2 + count(&c.body)))
        .sum()
}

fn base(label: &str) -> &str {
    label.split('(').next().unwrap_or(label)
}

/// What an op does, without where it is written: two circuits with equal signatures run alike.
fn sig(op: &Op) -> String {
    use std::fmt::Write as _;
    // the angle's text may differ (`pi/2`, `π/2`); its value may not
    let name = if op.params.is_empty() {
        &op.gate
    } else {
        base(&op.gate)
    };
    let mut s = format!(
        "{name}|{}|{:?}|{:?}|{}",
        op.measure,
        op.controls,
        op.targets,
        op.info.as_deref().unwrap_or("")
    );
    for p in &op.params {
        let _ = write!(s, "|{:x}", p.to_bits());
    }
    let mut entry = |c: &C| {
        let _ = write!(s, ",{:x},{:x}", c.re.to_bits(), c.im.to_bits());
    };
    op.mat.iter().flatten().flatten().for_each(&mut entry);
    op.big.iter().flat_map(|m| m.iter()).for_each(&mut entry);
    if let Some(c) = &op.cond {
        let _ = write!(s, "|{}|{}{{", c.is_while, c.text);
        for o in &c.body {
            let _ = write!(s, "{};", sig(o));
        }
        s.push('}');
    }
    s
}

fn sigs(c: &Circuit) -> Vec<String> {
    c.ops.iter().map(sig).collect()
}

/// A gate on several targets that is one gate (`SWAP`, a 4x4 matrix): it cannot be taken apart.
fn joint(op: &Op) -> bool {
    op.targets.len() > 1 && (op.big.is_some() || op.gate == "SWAP")
}

// ---- The file around the circuit ---------------------------------------------------------------

struct Model {
    segs: Vec<Seg>,
    parsed: Parsed,
    /// The statement each top-level op comes from.
    owner: Vec<usize>,
    /// Every `DEFINE` line: its index, key and value.
    defs: Vec<(usize, String, String)>,
}

impl Model {
    fn new(text: &str) -> Result<Model, String> {
        let parsed = parse(text)?;
        let n = parsed.circuit.ops.len();
        let mut owner = vec![0; n];
        for (k, s) in parsed.statements.iter().enumerate() {
            let next = parsed.statements.get(k + 1).map_or(n, |t| t.first_op);
            for o in &mut owner[s.first_op.min(n)..next.min(n)] {
                *o = k;
            }
        }
        let segs = split(text);
        let defs: Vec<_> = segs
            .iter()
            .enumerate()
            .filter_map(|(l, s)| parse_define(strip_comment(&s.text)).map(|(k, v)| (l, k, v)))
            .collect();
        if defs.len() > MAX_DEFINES {
            return Err(format!(
                "the circuit has too many DEFINE lines for the diagram (more than {MAX_DEFINES})"
            ));
        }
        Ok(Model {
            segs,
            parsed,
            owner,
            defs,
        })
    }

    /// The qubits an edit may name.
    fn most_qubits(&self) -> usize {
        if self.parsed.circuit.qubits > super::MAX_QUBITS {
            super::DESIGN_MAX_QUBITS
        } else {
            super::MAX_QUBITS
        }
    }

    fn ops(&self) -> &[Op] {
        &self.parsed.circuit.ops
    }

    fn code(&self, line: usize) -> &str {
        self.segs.get(line).map_or("", |s| strip_comment(&s.text))
    }

    /// The last line of code of statement `k` (0-based).
    fn last_line(&self, k: usize) -> usize {
        let first = self.parsed.statements[k].line - 1;
        let next = self
            .parsed
            .statements
            .get(k + 1)
            .map_or(self.segs.len(), |s| s.line - 1);
        (first..next)
            .rev()
            .find(|&l| !self.code(l).is_empty())
            .unwrap_or(first)
    }

    /// Whether a line can go between steps `at - 1` and `at`.
    fn boundary(&self, at: usize) -> bool {
        let n = self.ops().len();
        at == 0 || at == n || (at < n && self.owner[at - 1] != self.owner[at])
    }

    /// Where a new line before step `at` goes: after what stands before it, so that the
    /// comments above the next gate stay with that gate.
    fn line_for(&self, at: usize) -> usize {
        if at > 0 {
            self.last_line(self.owner[at - 1]) + 1
        } else if let Some(&k) = self.owner.first() {
            self.parsed.statements[k].line - 1
        } else {
            self.segs.len()
        }
    }

    /// The `DEFINE`s that hold for line `line` (0-based), and their values as text.
    fn defines(&self, line: usize) -> Vec<(String, String)> {
        let mut out: Vec<(String, String)> = Vec::new();
        for (_, k, v) in self.defs.iter().take_while(|d| d.0 < line) {
            match out.iter_mut().find(|d| &d.0 == k) {
                Some(d) => d.1.clone_from(v),
                None => out.push((k.clone(), v.clone())),
            }
        }
        out
    }

    /// Why step `step` cannot be edited from the diagram, or how its line is written.
    fn written(&self, step: usize) -> Result<Written, String> {
        let k = self.owner[step];
        let statement = self.parsed.statements[k];
        let line = statement.line - 1;
        let code = self.code(line);
        if !statement.plain {
            let word = code
                .split(|c: char| c.is_whitespace() || c == '[' || c == '(')
                .next()
                .unwrap_or("");
            let n = statement.line;
            return Err(match word.to_ascii_lowercase().as_str() {
                "for" => format!("comes from the for loop on line {n}"),
                "if" => format!("is in the if block on line {n}"),
                "while" => format!("is in the while loop on line {n}"),
                "with" => format!("is in the WITH block on line {n}"),
                "oracle" => format!("is written by the ORACLE on line {n}"),
                "break" | "continue" => format!("controls a loop (line {n})"),
                _ => format!("comes from the macro called on line {n}"),
            });
        }
        Written::read(code, &self.ops()[step], &self.defines(line)).ok_or_else(|| {
            format!(
                "line {} is written through a DEFINE: change the text",
                statement.line
            )
        })
    }
}

// ---- One gate line -----------------------------------------------------------------------------

/// A `[...]` of a gate line: where its inside is in the line, its items as written and the
/// qubits each stands for (one item for a whole `range(..)`).
#[derive(Clone)]
struct List {
    from: usize,
    to: usize,
    items: Vec<(String, Vec<usize>)>,
    spaced: bool,
}

#[derive(Clone)]
struct Written {
    /// The line without its comment.
    code: String,
    /// The inside of the angle's parentheses.
    angle: Option<(usize, usize)>,
    /// One list (targets, or controls then targets) or two (controls, targets).
    lists: Vec<List>,
}

impl Written {
    fn read(code: &str, op: &Op, defines: &[(String, String)]) -> Option<Written> {
        let macros = HashMap::new();
        let scope = Scope {
            defines,
            macros: &macros,
        };
        let open = code
            .find('(')
            .filter(|&o| code.find('[').is_none_or(|b| o < b));
        let (head_end, angle) = match open {
            Some(o) => {
                let close = angle_close(code, o)?;
                (close + 1, Some((o + 1, close)))
            }
            None => (code.find('[')?, None),
        };
        let mut lists = Vec::new();
        let mut at = head_end;
        while let Some(o) = code[at..].find('[').map(|i| at + i) {
            if !code[at..o].trim().is_empty() {
                return None;
            }
            let close = o + code[o..].find(']')?;
            let inner = &code[o + 1..close];
            let parts: Vec<&str> = if inner.contains("range") {
                vec![inner]
            } else if inner.trim().is_empty() {
                Vec::new()
            } else {
                inner.split(',').collect()
            };
            let mut items = Vec::new();
            for p in parts {
                let p = p.trim();
                let value = scope.apply(&format!("[{p}]"))?;
                items.push((p.to_string(), parse_list(&value)?));
            }
            lists.push(List {
                from: o + 1,
                to: close,
                items,
                spaced: inner.contains(", "),
            });
            at = close + 1;
        }
        if !code[at..].trim().is_empty() {
            return None;
        }
        let w = Written {
            code: code.to_string(),
            angle,
            lists,
        };
        let values = |l: &List| l.items.iter().flat_map(|i| i.1.clone()).collect::<Vec<_>>();
        let all: Vec<usize> = w.lists.iter().flat_map(values).collect();
        let want: Vec<usize> = op.controls.iter().chain(&op.targets).copied().collect();
        let fits = match w.lists.as_slice() {
            [_] => all == want,
            [c, t] => values(c) == op.controls && values(t) == op.targets,
            _ => false,
        };
        fits.then_some(w)
    }

    /// The line with these qubits (and angle), keeping each item as written when its qubit
    /// stays. `name` is what to write for a qubit that changes.
    fn rewrite(
        &self,
        controls: &[usize],
        targets: &[usize],
        angle: Option<&str>,
        name: &dyn Fn(usize) -> String,
    ) -> String {
        let new: Vec<Vec<usize>> = match self.lists.len() {
            1 => vec![controls.iter().chain(targets).copied().collect()],
            _ => vec![controls.to_vec(), targets.to_vec()],
        };
        let mut changes: Vec<(usize, usize, String)> = Vec::new();
        for (list, want) in self.lists.iter().zip(&new) {
            let old: Vec<usize> = list.items.iter().flat_map(|i| i.1.clone()).collect();
            if &old == want {
                continue;
            }
            let same_shape = old.len() == want.len() && old.len() == list.items.len();
            let items: Vec<String> = want
                .iter()
                .enumerate()
                .map(|(k, &q)| {
                    if same_shape && old[k] == q {
                        return list.items[k].0.clone();
                    }
                    match list.items.iter().find(|i| i.1 == [q]) {
                        Some(i) => i.0.clone(),
                        None => name(q),
                    }
                })
                .collect();
            let comma = if list.spaced { ", " } else { "," };
            changes.push((list.from, list.to, items.join(comma)));
        }
        if let (Some(text), Some((from, to))) = (angle, self.angle) {
            changes.push((from, to, text.to_string()));
        }
        changes.sort_by_key(|c| std::cmp::Reverse(c.0));
        let mut line = self.code.clone();
        for (from, to, text) in changes {
            line.replace_range(from..to, &text);
        }
        line
    }
}

/// `raw` with its code replaced, the indent and the comment kept.
fn with_code(raw: &str, code: &str) -> String {
    let hash = raw.find('#').unwrap_or(raw.len());
    let before = &raw[..hash];
    let indent = &before[..before.len() - before.trim_start().len()];
    let gap = &before[before.trim_end().len()..];
    format!("{indent}{code}{gap}{}", &raw[hash..])
}

const OPENQASM: &str = "this is OpenQASM: convert it to CLIQ to edit the diagram";

// ---- Describe ----------------------------------------------------------------------------------

/// The `DEFINE` name of each qubit that the file writes by name.
fn qubit_names(m: &Model) -> HashMap<usize, String> {
    let defines = m.defines(m.segs.len());
    let values: HashMap<&str, usize> = defines
        .iter()
        .filter_map(|(k, v)| v.trim().parse().ok().map(|v| (k.as_str(), v)))
        .collect();
    let mut out = HashMap::new();
    if values.is_empty() {
        return out;
    }
    for l in 0..m.segs.len() {
        let code = m.code(l);
        if code.starts_with("for") || code.contains("range") {
            continue;
        }
        for list in code.split('[').skip(1) {
            let Some((inner, _)) = list.split_once(']') else {
                continue;
            };
            for item in inner.split(',').map(str::trim) {
                if let Some(&q) = values.get(item) {
                    out.entry(q).or_insert_with(|| item.to_string());
                }
            }
        }
    }
    out
}

fn nums(v: &[usize]) -> Json {
    Json::Arr(v.iter().map(|&q| Json::n(q)).collect())
}

fn column(m: &Model, out: &mut Vec<Json>, step: usize, op: &Op, locked: Option<&str>) {
    let written = match locked {
        None => m.written(step),
        Some(why) => Err(why.to_string()),
    };
    let comment = m
        .segs
        .get(op.line.saturating_sub(1))
        .and_then(|s| s.text.split_once('#'))
        .map(|(_, c)| c.trim().to_string());
    let mut col: Vec<(String, Json)> = Vec::new();
    let mut put = |k: &str, v: Json| col.push((k.to_string(), v));
    let marker = if let Some(c) = &op.cond {
        Some((if c.is_while { "while" } else { "if" }, c.text.clone()))
    } else if let Some(info) = &op.info {
        Some(("loop", info.clone()))
    } else if op.gate == "BREAK" || op.gate == "CONTINUE" {
        Some(("break", op.gate.to_lowercase()))
    } else {
        None
    };
    put("step", Json::n(step));
    let kind = marker
        .as_ref()
        .map_or(if op.measure { "measure" } else { "gate" }, |(kind, _)| {
            *kind
        });
    put("kind", Json::s(kind));
    put("line", Json::n(op.line));
    put("locked", written.as_ref().err().map_or(Json::Null, Json::s));
    put("comment", comment.map_or(Json::Null, Json::s));
    if let Some((_, text)) = &marker {
        put("label", Json::s(text.clone()));
        out.push(Json::Obj(col));
    } else {
        let gate = if op.measure {
            "MEASURE"
        } else {
            base(&op.gate)
        };
        let label = if op.measure { "M" } else { op.gate.as_str() };
        put("gate", Json::s(gate));
        put("label", Json::s(label));
        put("controls", nums(&op.controls));
        put("targets", nums(&op.targets));
        put("joint", Json::Bool(joint(op)));
        put(
            "params",
            Json::Arr(op.params.iter().map(|&p| Json::Num(p)).collect()),
        );
        let angle = written
            .as_ref()
            .ok()
            .and_then(|w| w.angle.map(|(a, b)| w.code[a..b].to_string()));
        put("angle", angle.map_or(Json::Null, Json::s));
        put(
            "splittable",
            Json::Bool(written.is_ok() && !joint(op) && op.targets.len() > 1),
        );
        out.push(Json::Obj(col));
    }
    if let Some(c) = &op.cond {
        let why = written.err().unwrap_or_default();
        for inner in &c.body {
            column(m, out, step, inner, Some(&why));
        }
        out.push(Json::obj([
            ("step", Json::n(step)),
            ("kind", Json::s("end")),
            ("line", Json::n(op.line)),
            ("locked", Json::s(why)),
            ("comment", Json::Null),
            ("label", Json::s("end")),
        ]));
    }
}

fn matrices(m: &Model) -> Json {
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for l in 0..m.segs.len() {
        let code = m.code(l);
        let Some(Some(super::MatrixDef::Matrix(name, c))) = code
            .starts_with("MATRIX:")
            .then(|| super::parse_matrix_def(code, l + 1))
        else {
            continue;
        };
        if matches!(c.dim, 2 | 4 | 8) && c.bad.is_none() && seen.insert(name.clone()) {
            out.push(Json::obj([
                ("name", Json::s(name)),
                ("qubits", Json::n(c.dim.trailing_zeros() as usize)),
                ("line", Json::n(l + 1)),
            ]));
        }
    }
    Json::Arr(out)
}

/// The circuit as the diagram shows it.
pub(super) fn describe(text: &str) -> Json {
    if text.trim_start().starts_with("OPENQASM") {
        return failure(OPENQASM);
    }
    let m = match Model::new(text) {
        Ok(m) => m,
        Err(e) => return failure(&e),
    };
    let mut columns = Vec::new();
    for (step, op) in m.ops().iter().enumerate() {
        column(&m, &mut columns, step, op, None);
    }
    let names = qubit_names(&m);
    let qubits = m.parsed.circuit.qubits;
    Json::obj([
        ("ok", Json::Bool(true)),
        ("qubits", Json::n(qubits)),
        (
            "names",
            Json::Arr(
                (0..qubits)
                    .map(|q| names.get(&q).map_or(Json::Null, Json::s))
                    .collect(),
            ),
        ),
        ("steps", Json::n(m.ops().len())),
        ("columns", Json::Arr(columns)),
        (
            "insert_at",
            Json::Arr(
                (0..=m.ops().len())
                    .filter(|&at| m.boundary(at))
                    .map(Json::n)
                    .collect(),
            ),
        ),
        ("matrices", matrices(&m)),
        (
            "warnings",
            Json::Arr(m.parsed.warnings.iter().map(Json::s).collect()),
        ),
    ])
}

/// `{"ok": false, "error": .., "line": n or null}`.
fn failure(message: &str) -> Json {
    let line = message
        .split("line ")
        .skip(1)
        .find_map(|s| {
            let digits: String = s.chars().take_while(char::is_ascii_digit).collect();
            digits.parse::<usize>().ok()
        })
        .map_or(Json::Null, Json::n);
    Json::obj([
        ("ok", Json::Bool(false)),
        ("error", Json::s(message)),
        ("line", line),
    ])
}

// ---- Edits -------------------------------------------------------------------------------------

struct Change {
    segs: Vec<Seg>,
    /// What the new text must parse to.
    want: Vec<String>,
    /// The line of the gate the edit is about, 1-based.
    line: Option<usize>,
    said: String,
}

fn number(v: &Json) -> Option<usize> {
    v.num()
        .filter(|n| n.fract() == 0.0 && (0.0..1e6).contains(n))
        .map(|n| n as usize)
}

fn field(edit: &Json, key: &str) -> Result<usize, String> {
    edit.get(key)
        .and_then(number)
        .ok_or_else(|| format!("the edit needs a whole number '{key}'"))
}

fn opt(edit: &Json, key: &str) -> Result<Option<usize>, String> {
    match edit.get(key) {
        None | Some(Json::Null) => Ok(None),
        Some(_) => field(edit, key).map(Some),
    }
}

/// `most`: 24, or 1024 for a circuit that is already wider than the simulator takes.
fn qubit_list(edit: &Json, key: &str, most: usize) -> Result<Option<Vec<usize>>, String> {
    let Some(v) = edit.get(key).filter(|v| **v != Json::Null) else {
        return Ok(None);
    };
    let list = v
        .arr()
        .filter(|a| a.len() <= most)
        .and_then(|a| a.iter().map(number).collect::<Option<Vec<_>>>())
        .ok_or_else(|| format!("'{key}' is a list of qubit numbers"))?;
    if let Some(q) = list.iter().find(|&&q| q >= most) {
        return Err(format!(
            "there is no qubit {q}: CLIQ takes qubits 0 to {}",
            most - 1
        ));
    }
    Ok(Some(list))
}

fn distinct(controls: &[usize], targets: &[usize]) -> Result<(), String> {
    let mut seen = HashSet::new();
    match controls.iter().chain(targets).find(|&&q| !seen.insert(q)) {
        Some(q) => Err(format!("a gate cannot use qubit {q} twice")),
        None => Ok(()),
    }
}

/// An angle as typed: nothing that could leave its parentheses or its line.
fn checked_angle(text: &str) -> Result<&str, String> {
    let t = text.trim();
    let ok = !t.is_empty()
        && t.len() <= MAX_EXPR
        && t.chars()
            .all(|c| c.is_ascii_alphanumeric() || " .+-*/^(),@_".contains(c))
        && t.chars().try_fold(0i32, |d, c| {
            let d = d + i32::from(c == '(') - i32::from(c == ')');
            (d >= 0).then_some(d)
        }) == Some(0);
    ok.then_some(t)
        .ok_or_else(|| format!("'{t}' is not an angle: write for example pi/4 or 0.5"))
}

/// A `@` knob is a VQE parameter: put into a circuit without one, it would stop Run.
fn knob_allowed(m: &Model, angle: &str) -> Result<(), String> {
    if angle.contains('@') && !(0..m.segs.len()).any(|l| m.code(l).contains('@')) {
        return Err(format!(
            "'{angle}' is a VQE parameter: a circuit with one only runs with --vqe. Write an angle such as pi/4, or type the '@' in the text"
        ));
    }
    Ok(())
}

/// The step an edit names, checked against the line the caller saw.
fn step_of(m: &Model, edit: &Json) -> Result<(usize, Written), String> {
    let step = field(edit, "step")?;
    let Some(op) = m.ops().get(step) else {
        return Err("the file changed: that gate is not there any more".into());
    };
    if opt(edit, "line")?.is_some_and(|l| l != op.line) {
        return Err("the file changed: try again".into());
    }
    let written = m
        .written(step)
        .map_err(|why| format!("this gate {why}, so it is locked"))?;
    Ok((step, written))
}

/// The one gate (by its target qubit) of a line on several targets that the edit is about.
fn part_of(op: &Op, edit: &Json) -> Result<Option<usize>, String> {
    let Some(t) = opt(edit, "target")? else {
        return Ok(None);
    };
    if op.targets.len() < 2 {
        return Ok(None);
    }
    if joint(op) {
        return Err(format!(
            "{} is one gate on all its qubits: move or delete it whole",
            base(&op.gate)
        ));
    }
    op.targets
        .iter()
        .position(|&q| q == t)
        .map(Some)
        .ok_or_else(|| "the file changed: that gate is not there any more".into())
}

fn delete(m: &Model, edit: &Json) -> Result<Change, String> {
    let (step, written) = step_of(m, edit)?;
    let op = &m.ops()[step];
    let line = op.line - 1;
    let mut segs = m.segs.clone();
    let mut want = sigs(&m.parsed.circuit);
    if let Some(i) = part_of(op, edit)? {
        let mut rest = op.clone();
        rest.targets.remove(i);
        let code = written.rewrite(&rest.controls, &rest.targets, None, &|q| q.to_string());
        segs[line].text = with_code(&segs[line].text, &code);
        want[step] = sig(&rest);
        return Ok(Change {
            segs,
            want,
            line: Some(op.line),
            said: format!("removed one gate from line {}", op.line),
        });
    }
    // a comment beside the gate stays, on its own line
    let raw = &segs[line].text;
    match raw.find('#') {
        Some(h) => {
            let indent = raw.len() - raw.trim_start().len();
            segs[line].text = format!("{}{}", &raw[..indent], &raw[h..]);
        }
        None => {
            segs.remove(line);
        }
    }
    want.remove(step);
    Ok(Change {
        segs,
        want,
        line: None,
        said: format!("deleted `{}` from line {}", written.code, op.line),
    })
}

/// Moves a gate to other qubits, another place in the program, or both; with `copy`, leaves the
/// original where it is.
fn place(m: &Model, edit: &Json, copy: bool) -> Result<Change, String> {
    let (step, written) = step_of(m, edit)?;
    let op = &m.ops()[step];
    let line = op.line - 1;
    let part = part_of(op, edit)?;
    let old_targets = part.map_or_else(|| op.targets.clone(), |i| vec![op.targets[i]]);
    let (controls, targets) = if copy {
        (op.controls.clone(), old_targets.clone())
    } else {
        (
            qubit_list(edit, "controls", m.most_qubits())?.unwrap_or_else(|| op.controls.clone()),
            qubit_list(edit, "targets", m.most_qubits())?.unwrap_or_else(|| old_targets.clone()),
        )
    };
    if controls.len() != op.controls.len() || targets.len() != old_targets.len() {
        return Err("a move keeps the number of controls and targets".into());
    }
    distinct(&controls, &targets)?;
    let asked = opt(edit, "at")?;
    let at = asked.unwrap_or(if copy { step + 1 } else { step });
    // one gate of a line stays in it only when no place is named
    let stays = !copy
        && match part {
            None => at == step || at == step + 1,
            Some(_) => asked.is_none() && controls == op.controls,
        };
    // of one gate of a line, "no place" with new controls means just after its line
    let at = if asked.is_none() && part.is_some() {
        step + 1
    } else {
        at
    };
    if !stays && (at > m.ops().len() || !m.boundary(at)) {
        return Err("a gate cannot go there: that is inside a loop, block or macro".into());
    }
    let mut segs = m.segs.clone();
    let mut want = sigs(&m.parsed.circuit);
    let names = qubit_names(m);
    let name_at = |line: usize| {
        let defines = m.defines(line);
        let names = &names;
        move |q: usize| {
            names
                .get(&q)
                .filter(|n| {
                    defines
                        .iter()
                        .any(|d| &d.0 == *n && d.1.trim().parse() == Ok(q))
                })
                .map_or_else(|| q.to_string(), Clone::clone)
        }
    };
    let mut moved = op.clone();
    moved.controls.clone_from(&controls);
    moved.targets.clone_from(&targets);
    let verb = if copy { "copied" } else { "moved" };

    // one gate of a line on several targets, changed where it stands: its list is enough
    if let Some(i) = part
        && stays
    {
        let mut all = op.clone();
        all.targets[i] = targets[0];
        distinct(&all.controls, &all.targets)?;
        let code = written.rewrite(&all.controls, &all.targets, None, &name_at(line));
        segs[line].text = with_code(&segs[line].text, &code);
        want[step] = sig(&all);
        return Ok(Change {
            segs,
            want,
            line: Some(op.line),
            said: format!("changed line {} to `{code}`", op.line),
        });
    }
    if stays {
        let code = written.rewrite(&controls, &targets, None, &name_at(line));
        segs[line].text = with_code(&segs[line].text, &code);
        want[step] = sig(&moved);
        return Ok(Change {
            segs,
            want,
            line: Some(op.line),
            said: format!("changed line {} to `{code}`", op.line),
        });
    }
    // otherwise the gate gets a line of its own at `at`
    let to = m.line_for(at);
    let raw = m.segs[line].text.clone();
    let mut code = written.rewrite(&controls, &targets, None, &name_at(to));
    if part.is_some() {
        // the other targets of the line are not part of the new one
        let mut one = written.clone();
        for list in &mut one.lists {
            let numbers: Vec<usize> = list.items.iter().flat_map(|i| i.1.clone()).collect();
            if numbers.len() != list.items.len() {
                list.items = numbers.iter().map(|&q| (q.to_string(), vec![q])).collect();
            }
        }
        code = one.rewrite(&controls, &targets, None, &name_at(to));
    }
    let indent = &raw[..raw.len() - raw.trim_start().len()];
    let new_line = if copy || part.is_some() {
        format!("{indent}{code}")
    } else {
        with_code(&raw, &code)
    };
    let mut to = to;
    if let Some(i) = part {
        if !copy {
            let mut rest = op.clone();
            rest.targets.remove(i);
            let code = written.rewrite(&rest.controls, &rest.targets, None, &|q| q.to_string());
            segs[line].text = with_code(&segs[line].text, &code);
            want[step] = sig(&rest);
        }
        want.insert(at, sig(&moved));
    } else if copy {
        want.insert(at, sig(&moved));
    } else {
        segs.remove(line);
        if to > line {
            to -= 1;
        }
        want.remove(step);
        want.insert(if at > step { at - 1 } else { at }, sig(&moved));
    }
    insert_line(&mut segs, to, new_line);
    Ok(Change {
        segs,
        want,
        line: Some(to + 1),
        said: format!("{verb} `{code}` to line {}", to + 1),
    })
}

fn set_angle(m: &Model, edit: &Json) -> Result<Change, String> {
    let (step, written) = step_of(m, edit)?;
    let op = &m.ops()[step];
    let angle = checked_angle(edit.get("angle").and_then(Json::str).unwrap_or(""))?;
    knob_allowed(m, angle)?;
    if written.angle.is_none() {
        return Err(format!("{} takes no angle", base(&op.gate)));
    }
    let line = op.line - 1;
    let code = written.rewrite(&op.controls, &op.targets, Some(angle), &|q| q.to_string());
    let mut segs = m.segs.clone();
    segs[line].text = with_code(&segs[line].text, &code);
    // what the angle is worth here is what the parser says about the new line
    let new = parse(&join(&segs))?;
    let mut want = sigs(&m.parsed.circuit);
    let got = new
        .circuit
        .ops
        .get(step)
        .filter(|g| {
            g.controls == op.controls && g.targets == op.targets && base(&g.gate) == base(&op.gate)
        })
        .ok_or_else(|| format!("'{angle}' cannot be written there"))?;
    want[step] = sig(got);
    Ok(Change {
        segs,
        want,
        line: Some(op.line),
        said: format!("changed line {} to `{code}`", op.line),
    })
}

fn insert(m: &Model, edit: &Json) -> Result<Change, String> {
    let gate = edit.get("gate").and_then(Json::str).unwrap_or("");
    if !is_ident(gate) || gate.len() > 64 {
        return Err("choose a gate".into());
    }
    let controls = qubit_list(edit, "controls", m.most_qubits())?.unwrap_or_default();
    let targets = qubit_list(edit, "targets", m.most_qubits())?.unwrap_or_default();
    if targets.is_empty() {
        return Err(format!("{gate} needs at least one target qubit"));
    }
    distinct(&controls, &targets)?;
    let measure = gate.eq_ignore_ascii_case("MEASURE");
    if measure && !controls.is_empty() {
        return Err("a measurement takes no control".into());
    }
    let angle = match edit.get("angle").and_then(Json::str) {
        Some(a) if !a.trim().is_empty() => Some(checked_angle(a)?),
        _ => None,
    };
    if let Some(a) = angle {
        knob_allowed(m, a)?;
    }
    let at = opt(edit, "at")?.unwrap_or(m.ops().len());
    if at > m.ops().len() || !m.boundary(at) {
        return Err("a gate cannot go there: that is inside a loop, block or macro".into());
    }
    let to = m.line_for(at);
    let defines = m.defines(to);
    let names = qubit_names(m);
    let list = |v: &[usize], named: bool| {
        v.iter()
            .map(|q| {
                names
                    .get(q)
                    .filter(|n| {
                        named
                            && defines
                                .iter()
                                .any(|d| &d.0 == *n && d.1.trim().parse() == Ok(*q))
                    })
                    .map_or_else(|| q.to_string(), Clone::clone)
            })
            .collect::<Vec<_>>()
            .join(",")
    };
    let head = angle.map_or_else(|| gate.to_string(), |a| format!("{gate}({a})"));
    let build = |named: bool| {
        if controls.is_empty() {
            format!("{head} [{}]", list(&targets, named))
        } else {
            format!(
                "{head} [{}] [{}]",
                list(&controls, named),
                list(&targets, named)
            )
        }
    };
    let code = build(true);
    let near = at.checked_sub(1).or((!m.ops().is_empty()).then_some(0));
    let indent = near
        .map(|s| m.parsed.statements[m.owner[s]].line - 1)
        .map_or("", |l| {
            let raw = &m.segs[l].text;
            &raw[..raw.len() - raw.trim_start().len()]
        });
    let mut segs = m.segs.clone();
    insert_line(&mut segs, to, format!("{indent}{code}"));

    // the new line must mean here what it means on its own (a DEFINE could change that)
    let new = parse(&join(&segs))?;
    let got = new
        .circuit
        .ops
        .get(at)
        .filter(|g| {
            g.line == to + 1
                && g.measure == measure
                && g.controls == controls
                && g.targets == targets
                && (measure || base(&g.gate).eq_ignore_ascii_case(gate))
        })
        .ok_or_else(|| format!("`{code}` cannot be written there: does {gate} exist?"))?;
    let got = sig(got);
    let alone: String = (0..m.segs.len())
        .map(|l| m.code(l))
        .filter(|c| c.starts_with("MATRIX:"))
        .map(|c| format!("{c}\n"))
        .chain([build(false)])
        .collect();
    if let Ok(alone) = parse(&alone)
        && alone.circuit.ops.first().map(sig).as_ref() != Some(&got)
    {
        return Err(format!(
            "a DEFINE in this file changes what `{code}` means: type it in the text"
        ));
    }
    let mut want = sigs(&m.parsed.circuit);
    want.insert(at, got);
    Ok(Change {
        segs,
        want,
        line: Some(to + 1),
        said: format!("added `{code}` on line {}", to + 1),
    })
}

/// Whether the rows of the square matrix `e` are orthonormal.
fn unitary(e: &[C], d: usize) -> bool {
    (0..d).all(|i| {
        (0..d).all(|j| {
            let (mut re, mut im) = (0.0, 0.0);
            for k in 0..d {
                let (a, b) = (e[i * d + k], e[j * d + k]);
                re += a.re * b.re + a.im * b.im;
                im += a.im * b.re - a.re * b.im;
            }
            let want = if i == j { 1.0 } else { 0.0 };
            (re - want).abs() < 1e-6 && im.abs() < 1e-6
        })
    })
}

fn add_matrix(m: &Model, edit: &Json) -> Result<Change, String> {
    let name = edit.get("name").and_then(Json::str).unwrap_or("").trim();
    if !is_ident(name) || name.len() > 32 {
        return Err("a gate name is letters, digits and '_', starting with a letter".into());
    }
    let is = |other: &str| other.eq_ignore_ascii_case(name);
    let built_in = RESERVED.iter().chain(&SHADOWED).any(|r| is(r))
        || ALIASES.iter().any(|a| is(a.0))
        || gates::fixed(name).is_some()
        || gates::arity(name).is_some()
        || [
            "MEASURE", "ORACLE", "MATRIX", "DEFINE", "MACRO", "NOISE", "CHIP", "MAP", "for", "if",
            "while", "WITH", "end", "break", "continue",
        ]
        .iter()
        .any(|k| is(k));
    if built_in {
        return Err(format!(
            "'{name}' is taken by a built-in gate or word: choose another name"
        ));
    }
    let taken = (0..m.segs.len()).any(|l| {
        let code = m.code(l);
        parse_define(code).is_some_and(|d| d.0 == name)
            || parse_macro_header(code).is_some_and(|h| h.0 == name)
            || code
                .strip_prefix("MATRIX:")
                .and_then(|r| r.split_once('='))
                .is_some_and(|(n, _)| n.trim() == name)
    });
    if taken {
        return Err(format!("this file already uses the name '{name}'"));
    }
    let rows = edit.get("rows").and_then(Json::arr).unwrap_or(&[]);
    let d = rows.len();
    if !matches!(d, 2 | 4 | 8) || rows.iter().any(|r| r.arr().is_none_or(|r| r.len() != d)) {
        return Err("a matrix is 2x2, 4x4 or 8x8".into());
    }
    let mut entries = Vec::new();
    let mut texts = Vec::new();
    for (i, row) in rows.iter().enumerate() {
        let mut line = Vec::new();
        for (j, v) in row.arr().unwrap_or(&[]).iter().enumerate() {
            let t: String = v
                .str()
                .unwrap_or("")
                .chars()
                .filter(|c| !c.is_whitespace())
                .collect();
            let ok = !t.is_empty()
                && t.len() <= MAX_EXPR
                && t.chars()
                    .all(|c| c.is_ascii_alphanumeric() || ".+-*/^()".contains(c));
            let value = ok
                .then(|| matrix_element(&t).or_else(|| eval_entry(&t)))
                .flatten()
                .ok_or_else(|| {
                    format!(
                        "row {}, column {}: '{t}' is not a number (try 1, -i, 0.5+0.5i or 1/sqrt2)",
                        i + 1,
                        j + 1
                    )
                })?;
            entries.push(value);
            line.push(t);
        }
        texts.push(line.join(" "));
    }
    if !unitary(&entries, d) {
        return Err(
            "the matrix is not unitary (its rows are not orthonormal), so it is no quantum gate"
                .into(),
        );
    }
    let code = format!("MATRIX: {name} = [{}]", texts.join(", "));
    // after the last MATRIX line, or else before the first line of code
    let to = (0..m.segs.len())
        .rev()
        .find(|&l| m.code(l).starts_with("MATRIX:"))
        .map(|l| l + 1)
        .or_else(|| (0..m.segs.len()).find(|&l| !m.code(l).is_empty()))
        .unwrap_or(m.segs.len());
    let mut segs = m.segs.clone();
    insert_line(&mut segs, to, code);
    Ok(Change {
        segs,
        want: sigs(&m.parsed.circuit),
        line: Some(to + 1),
        said: format!("defined the gate {name} on line {}", to + 1),
    })
}

/// The new text, if the parser reads it as the circuit the edit means.
fn verified(m: &Model, c: &Change) -> Result<String, String> {
    let text = join(&c.segs);
    let new = parse(&text).map_err(|e| format!("that would break the file: {e}"))?;
    // a rate for a gate or qubit the edit removed is warned of, and no reason to refuse it
    let others = |w: &[String]| {
        w.iter()
            .filter(|w| !w.ends_with("that rate changes nothing"))
            .count()
    };
    let noise = |c: &Circuit| {
        let n = c.noise;
        let switches = (n.timed, n.joint);
        let rates = [n.dep, n.fid, n.damp, n.phase, n.bit, n.meas, n.meas1];
        (rates.map(f64::to_bits), switches)
    };
    if sigs(&new.circuit) != c.want
        || noise(&new.circuit) != noise(&m.parsed.circuit)
        || new.circuit.rules != m.parsed.circuit.rules
        || others(&new.warnings) != others(&m.parsed.warnings)
    {
        return Err(
            "CLIQ cannot make that change here without changing something else (a DEFINE is set further down, perhaps): edit the text"
                .into(),
        );
    }
    Ok(text)
}

/// The one range of lines that differs, as a language server's `TextEdit`.
fn text_edit(old: &[Seg], new: &[Seg]) -> Json {
    let same = |a: &Seg, b: &Seg| a.text == b.text && a.end == b.end;
    let head = old.iter().zip(new).take_while(|(a, b)| same(a, b)).count();
    let tail = old[head..]
        .iter()
        .rev()
        .zip(new[head..].iter().rev())
        .take_while(|(a, b)| same(a, b))
        .count();
    let to = old.len() - tail;
    let position = |line: usize| {
        let (line, character) = match old.last() {
            Some(last) if line == old.len() && last.end.is_empty() => (
                line - 1,
                last.text.chars().map(char::len_utf16).sum::<usize>(),
            ),
            _ => (line, 0),
        };
        Json::obj([("line", Json::n(line)), ("character", Json::n(character))])
    };
    Json::obj([
        (
            "range",
            Json::obj([("start", position(head)), ("end", position(to))]),
        ),
        ("newText", Json::s(join(&new[head..new.len() - tail]))),
    ])
}

fn apply(text: &str, edit: &Json) -> Result<Json, String> {
    if text.trim_start().starts_with("OPENQASM") {
        return Err(OPENQASM.into());
    }
    let m = Model::new(text).map_err(|e| format!("fix the text first: {e}"))?;
    let mut change = match edit.get("op").and_then(Json::str).unwrap_or("") {
        "insert" => insert(&m, edit),
        "move" => place(&m, edit, false),
        "duplicate" => place(&m, edit, true),
        "delete" => delete(&m, edit),
        "angle" => set_angle(&m, edit),
        "matrix" => add_matrix(&m, edit),
        other => Err(format!("'{other}' is not an edit")),
    }?;
    trim_map(&m, &mut change);
    let new = verified(&m, &change)?;
    Ok(Json::obj([
        ("ok", Json::Bool(true)),
        ("edit", text_edit(&m.segs, &change.segs)),
        ("text", Json::s(new)),
        ("line", change.line.map_or(Json::Null, Json::n)),
        ("message", Json::s(change.said)),
    ]))
}

/// One edit of the text: the new text, or why not.
pub(super) fn edit(text: &str, edit: &Json) -> Json {
    apply(text, edit).unwrap_or_else(|e| failure(&e))
}

// ---- The first steps alone ---------------------------------------------------------------------

/// `MAP` without the pairs of circuit qubits the cut circuit does not have; `None` when none
/// is left.
fn trimmed_map(code: &str, defines: &[(String, String)], qubits: usize) -> Option<String> {
    let (_, pairs) = super::route::keyword(code)?;
    let kept: Vec<&str> = pairs
        .split(',')
        .map(str::trim)
        .filter(|p| {
            let from = p.split("->").next().unwrap_or("").trim();
            let value = defines.iter().find(|d| d.0 == from);
            let q = value.map_or(from, |d| d.1.trim()).parse::<usize>();
            !p.is_empty() && q.is_ok_and(|q| q < qubits)
        })
        .collect();
    (!kept.is_empty()).then(|| format!("MAP {}", kept.join(", ")))
}

/// Takes out of `MAP` the circuit qubits a change has done away with: CLIQ refuses a pair for a
/// qubit the circuit does not have, so the highest mapped qubit could never be emptied.
fn trim_map(m: &Model, c: &mut Change) {
    let is_map =
        |s: &Seg| super::route::keyword(strip_comment(&s.text)).is_some_and(|k| k.0 == "MAP");
    if !c.segs.iter().any(is_map) {
        return;
    }
    // how many qubits the gates need now, asked without the MAP
    let mut bare = c.segs.clone();
    for s in bare.iter_mut().filter(|s| is_map(s)) {
        s.text.clear();
    }
    let Ok(parsed) = parse(&join(&bare)) else {
        return;
    };
    let qubits = parsed.circuit.qubits;
    if qubits >= m.parsed.circuit.qubits {
        return;
    }
    let defines = m.defines(m.segs.len());
    let pairs = |code: &str| code.split(',').filter(|p| p.contains("->")).count();
    for l in (0..c.segs.len()).rev() {
        if !is_map(&c.segs[l]) {
            continue;
        }
        let raw = c.segs[l].text.clone();
        let code = strip_comment(&raw);
        let kept = trimmed_map(code, &defines, qubits);
        if kept.as_deref().map_or(0, pairs) == pairs(code) {
            continue;
        }
        c.said.push_str(", and dropped unused qubits from MAP");
        match (kept, raw.find('#')) {
            (Some(kept), _) => c.segs[l].text = with_code(&raw, &kept),
            (None, Some(h)) => c.segs[l].text = raw[h..].to_string(),
            (None, None) => {
                c.segs.remove(l);
                if let Some(line) = &mut c.line
                    && *line > l + 1
                {
                    *line -= 1;
                }
            }
        }
    }
}

fn cut(text: &str, at: usize) -> Result<String, String> {
    if text.trim_start().starts_with("OPENQASM") {
        return Err(OPENQASM.into());
    }
    let m = Model::new(text)?;
    let n = m.ops().len();
    if at >= n {
        return Ok(text.to_string());
    }
    if !m.boundary(at) {
        return Err("a run cannot stop there: that is inside a loop, block or macro".into());
    }
    let to = m.line_for(at);
    let ops = &m.ops()[..at];
    let qubits = super::max_qubit(ops).map_or(1, |q| q + 1);
    let defines = m.defines(m.segs.len());
    let mut segs = m.segs[..to].to_vec();
    // lines that hold for the whole circuit stay, wherever they are written
    let in_block = super::noise::block_lines((0..m.segs.len()).map(|l| m.code(l)));
    for (l, s) in m.segs.iter().enumerate() {
        let code = m.code(l);
        let map = super::route::keyword(code).is_some_and(|k| k.0 == "MAP");
        let global = in_block[l]
            || code.starts_with("MATRIX:")
            || code.starts_with("DEFINE")
            || code
                .get(..5)
                .is_some_and(|w| w.eq_ignore_ascii_case("noise"))
            || super::route::keyword(code).is_some();
        if map {
            let kept = trimmed_map(code, &defines, qubits);
            if l < to {
                segs[l].text = kept.unwrap_or_default();
            } else if let Some(text) = kept {
                segs.push(Seg { text, end: "\n" });
            }
        } else if l >= to && global {
            segs.push(s.clone());
        }
    }
    let out = join(&segs);
    let new = parse(&out).map_err(|e| format!("these steps cannot run on their own: {e}"))?;
    if sigs(&new.circuit) != sigs(&m.parsed.circuit)[..at] {
        return Err("these steps cannot run on their own".into());
    }
    Ok(out)
}

/// The text that runs only the first `at` steps: `{"ok":true,"text":..}`.
pub(super) fn prefix(text: &str, at: usize) -> Json {
    match cut(text, at) {
        Ok(t) => Json::obj([("ok", Json::Bool(true)), ("text", Json::s(t))]),
        Err(e) => failure(&e),
    }
}

// ---- The gates to choose from ------------------------------------------------------------------

/// `(name, controls, targets, angles)`.
const PALETTE: &[(&str, usize, usize, usize)] = &[
    ("H", 0, 1, 0),
    ("X", 0, 1, 0),
    ("Y", 0, 1, 0),
    ("Z", 0, 1, 0),
    ("S", 0, 1, 0),
    ("T", 0, 1, 0),
    ("Sdg", 0, 1, 0),
    ("Tdg", 0, 1, 0),
    ("SX", 0, 1, 0),
    ("SXdg", 0, 1, 0),
    ("I", 0, 1, 0),
    ("Rx", 0, 1, 1),
    ("Ry", 0, 1, 1),
    ("Rz", 0, 1, 1),
    ("Ph", 0, 1, 1),
    ("RPh", 0, 1, 1),
    ("P", 0, 1, 1),
    ("U1", 0, 1, 1),
    ("U2", 0, 1, 2),
    ("U3", 0, 1, 3),
    ("U", 0, 1, 3),
    ("X", 1, 1, 0),
    ("X", 2, 1, 0),
    ("Y", 1, 1, 0),
    ("Z", 1, 1, 0),
    ("Z", 2, 1, 0),
    ("H", 1, 1, 0),
    ("S", 1, 1, 0),
    ("T", 1, 1, 0),
    ("Rx", 1, 1, 1),
    ("Ry", 1, 1, 1),
    ("Rz", 1, 1, 1),
    ("P", 1, 1, 1),
    ("SWAP", 0, 2, 0),
    ("SWAP", 1, 2, 0),
    ("ISWAP", 0, 2, 0),
    ("RXX", 0, 2, 1),
    ("RYY", 0, 2, 1),
    ("RZZ", 0, 2, 1),
    ("MEASURE", 0, 1, 0),
];

pub(super) fn palette() -> Json {
    Json::Arr(
        PALETTE
            .iter()
            .map(|&(gate, controls, targets, angles)| {
                Json::obj([
                    ("gate", Json::s(gate)),
                    ("controls", Json::n(controls)),
                    ("targets", Json::n(targets)),
                    ("angles", Json::n(angles)),
                ])
            })
            .collect(),
    )
}

#[cfg(test)]
mod tests;
