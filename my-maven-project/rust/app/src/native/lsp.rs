//! `cliq lsp`: a Language Server Protocol server over stdio for `.cliq` files.
//!
//! Diagnostics come from CLIQ's own parser (the same errors and warnings `cliq file.cliq`
//! prints), so the editor never disagrees with the simulator. Hover, completion, document
//! symbols and go-to-definition work from a light scan of the text.

use std::collections::HashMap;
use std::io::{BufRead, Write};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::process::ExitCode;

use super::api;
use super::json::Json;
use super::noise;

// ---- Language tables -----------------------------------------------------------------------------

/// (name, signature, description)
const GATES: &[(&str, &str, &str)] = &[
    (
        "H",
        "H [targets]",
        "Hadamard: |0> -> (|0>+|1>)/sqrt2. Puts a qubit in an equal mix.",
    ),
    (
        "X",
        "X [controls] [targets]",
        "NOT. With a control list it is CNOT/Toffoli: flips only if all controls are 1.",
    ),
    ("Y", "Y [targets]", "Pauli Y: a bit flip and a phase flip."),
    ("Z", "Z [targets]", "Pauli Z: flips the sign of |1>."),
    (
        "S",
        "S [targets]",
        "Phase gate: |1> -> i|1> (quarter turn).",
    ),
    (
        "T",
        "T [targets]",
        "T gate: |1> -> e^(i pi/4)|1> (eighth turn).",
    ),
    ("SWAP", "SWAP [] [a, b]", "Trades the values of two qubits."),
    ("Sdg", "Sdg [targets]", "Inverse of S."),
    ("Tdg", "Tdg [targets]", "Inverse of T."),
    ("SX", "SX [targets]", "Square root of NOT."),
    ("SXdg", "SXdg [targets]", "Inverse of SX."),
    (
        "ISWAP",
        "ISWAP [] [a, b]",
        "Swap with a phase of i on the swapped states.",
    ),
    (
        "Rx",
        "Rx(angle) [targets]",
        "Rotation about the X axis by an angle in radians. `Rx(@)` makes the angle a VQE knob.",
    ),
    (
        "Ry",
        "Ry(angle) [targets]",
        "Rotation about the Y axis by an angle in radians. `Ry(@)` makes the angle a VQE knob.",
    ),
    (
        "Rz",
        "Rz(angle) [targets]",
        "Rotation about the Z axis by an angle in radians. `Rz(@)` makes the angle a VQE knob.",
    ),
    (
        "Ph",
        "Ph(angle) [targets]",
        "Phase rotation by an angle in radians.",
    ),
    (
        "RPh",
        "RPh(angle) [targets]",
        "Relative phase: |1> -> e^(i angle)|1>.",
    ),
    (
        "P",
        "P(angle) [targets]",
        "OpenQASM phase gate: |1> -> e^(i angle)|1>.",
    ),
    ("U1", "U1(lambda) [targets]", "OpenQASM U1."),
    ("U2", "U2(phi, lambda) [targets]", "OpenQASM U2."),
    ("U3", "U3(theta, phi, lambda) [targets]", "OpenQASM U3."),
    ("U", "U(theta, phi, lambda) [targets]", "OpenQASM U."),
    ("RXX", "RXX(angle) [] [a, b]", "Two-qubit XX rotation."),
    ("RYY", "RYY(angle) [] [a, b]", "Two-qubit YY rotation."),
    ("RZZ", "RZZ(angle) [] [a, b]", "Two-qubit ZZ rotation."),
    (
        "CX",
        "CX [control, target]",
        "Controlled X (CNOT), written with one flat list. Same as `X [control] [target]`.",
    ),
    ("CNOT", "CNOT [control, target]", "Same as CX."),
    ("CY", "CY [control, target]", "Controlled Y."),
    ("CZ", "CZ [control, target]", "Controlled Z."),
    ("CH", "CH [control, target]", "Controlled Hadamard."),
    ("CS", "CS [control, target]", "Controlled S."),
    ("CT", "CT [control, target]", "Controlled T."),
    (
        "CCX",
        "CCX [c1, c2, target]",
        "Toffoli: flips the target when both controls are 1. Same as `X [c1, c2] [target]`.",
    ),
    ("TOFFOLI", "TOFFOLI [c1, c2, target]", "Same as CCX."),
    ("CCZ", "CCZ [c1, c2, target]", "Controlled-controlled Z."),
    (
        "CSWAP",
        "CSWAP [control, a, b]",
        "Fredkin: swaps a and b when the control is 1.",
    ),
    ("FREDKIN", "FREDKIN [control, a, b]", "Same as CSWAP."),
    ("CRx", "CRx(angle) [control, target]", "Controlled Rx."),
    ("CRy", "CRy(angle) [control, target]", "Controlled Ry."),
    ("CRz", "CRz(angle) [control, target]", "Controlled Rz."),
    (
        "CP",
        "CP(angle) [control, target]",
        "Controlled phase gate.",
    ),
    ("CPHASE", "CPHASE(angle) [control, target]", "Same as CP."),
];

const KEYWORDS: &[(&str, &str)] = &[
    (
        "if",
        "`if [q] == v:` ... `endif`. Runs the block when measured qubits have the given values (`and`, `or`, `&&`, `||`).",
    ),
    (
        "while",
        "`while [q] == v:` ... `endwhile`. Repeats while the condition holds (stops after 10,000 rounds).",
    ),
    (
        "for",
        "`for [n]:` or `for v [list or range(..)]:` ... `endfor`. Repeats a block.",
    ),
    (
        "with",
        "`WITH a=0, b=1:` ... `end`. Short-lived names inside the block.",
    ),
    (
        "macro",
        "`MACRO NAME [a, b]:` ... `end`. A reusable recipe; call it as `NAME [0, 1]` or `NAME [b=1, a=0]`.",
    ),
    (
        "define",
        "`DEFINE NAME = value`. A named constant, substituted before the circuit is read.",
    ),
    (
        "noise",
        "`NOISE KIND = p`. Sets a noise probability for every gate. Kinds: DEP, FID, DAMP, PHASEFLIP, BITFLIP, MEAS_ERROR. Narrow it with a gate and a qubit (`NOISE DEP CNOT [0] = p`), group rates in `NOISE {` ... `}`, or take them from a file with `NOISE FROM \"name\"`, or from a real chip with `NOISE FROM ibm_fez` (a dated snapshot). Over time: `NOISE T1 = 100us`, `T2`, `TIME` and `IDLE`; on two qubits at once: `DEP2`; your own: `CHANNEL` with a `KRAUS:` line. `NOISE MEAS_ERROR = a b` reads 0 as 1 with chance a and 1 as 0 with chance b. With a CHIP, `NOISE SWAP = p` and `NOISE LINK a-b = p` put noise on the routing SWAPs.",
    ),
    (
        "kraus",
        "`KRAUS: NAME = [a b c d] [e f g h]`. A noise channel of your own (one or two qubits); use it with `NOISE CHANNEL NAME = p`.",
    ),
    (
        "matrix",
        "`MATRIX: Name = [a b, c d]`. A custom gate from a table of numbers (rows separated by commas).",
    ),
    (
        "oracle",
        "`ORACLE [inputs] [answer] b[01,10]`. Flips the answer qubit for the listed input states.",
    ),
    (
        "measure",
        "`MEASURE [qubits]`. Measures qubits in the 0/1 basis.",
    ),
    (
        "chip",
        "`CHIP line 5` (or `ring 6`, `grid 2x3`, `star 5`, `full 4`, `links 0-1, 1-2`, `ibm_torino`). The chip the qubits sit on; `cliq map` counts the SWAPs.",
    ),
    (
        "map",
        "`MAP 0->2, 1->0`. Circuit qubit 0 sits on chip qubit 2. Needs `CHIP`; qubits left out get CLIQ's suggestion.",
    ),
    ("break", "Leaves the innermost loop."),
    ("continue", "Skips to the next loop round."),
    ("end", "Closes a block (`for`, `with`, `macro`)."),
    ("endfor", "Closes a `for` block."),
    ("endif", "Closes an `if` block."),
    ("endwhile", "Closes a `while` block."),
    ("endwith", "Closes a `WITH` block."),
];

const CONSTANTS: &[(&str, &str)] = &[
    ("pi", "pi = 3.14159... (half a turn)"),
    ("sqrt2", "sqrt(2)"),
    ("i", "the imaginary unit (in `MATRIX:` entries)"),
    ("e", "Euler's number"),
];

const FUNCTIONS: &[(&str, &str)] = &[
    (
        "range",
        "`range(n)`, `range(a, b)`, `range(a, b, step)`: a list of numbers (the end is not included).",
    ),
    ("sqrt", "square root"),
    ("sin", "sine (radians)"),
    ("cos", "cosine (radians)"),
    ("exp", "e to the power"),
];

const NOISE_KINDS: &[(&str, &str)] = &[
    ("DEP", "depolarizing noise after gates"),
    ("FID", "gate fidelity"),
    ("DAMP", "amplitude damping probability"),
    ("PHASEFLIP", "phase flip probability"),
    ("BITFLIP", "bit flip probability (an extra accidental NOT)"),
    (
        "MEAS_ERROR",
        "readout error: a measurement reports the wrong bit",
    ),
    ("T1", "NOISE T1 = 100us: how fast |1> decays to |0>"),
    (
        "T2",
        "NOISE T2 = 80us: how fast superpositions lose their phase (at most 2 x T1)",
    ),
    (
        "TIME",
        "NOISE TIME 2Q = 68ns: how long gates (1Q, 2Q, 3Q, a gate name) and the readout (MEAS) take",
    ),
    (
        "IDLE",
        "NOISE IDLE = p: X, Y or Z on a qubit for each layer it waits",
    ),
    (
        "DEP2",
        "NOISE DEP2 CNOT = p: one of the 15 two-qubit Paulis after a two-qubit gate",
    ),
    (
        "CHANNEL",
        "NOISE CHANNEL NAME = p: the KRAUS: channel NAME after gates",
    ),
    (
        "SWAP",
        "depolarizing noise on both qubits after each routing SWAP (needs CHIP)",
    ),
    (
        "LINK",
        "NOISE LINK a-b = p: the SWAP noise of one link of the chip",
    ),
];

/// Completion snippets for statements (label, snippet, doc).
const SNIPPETS: &[(&str, &str, &str)] = &[
    ("for", "for [${1:3}]:\n\t$0\nendfor", "repeat a block"),
    (
        "while",
        "while [${1:0}] == ${2:1}:\n\t$0\nendwhile",
        "repeat while a condition holds",
    ),
    (
        "if",
        "if [${1:0}] == ${2:1}:\n\t$0\nendif",
        "conditional block",
    ),
    (
        "with",
        "WITH ${1:a}=${2:0}:\n\t$0\nend",
        "short-lived names",
    ),
    (
        "macro",
        "MACRO ${1:NAME} [${2:a}, ${3:b}]:\n\t$0\nend",
        "reusable recipe",
    ),
    ("define", "DEFINE ${1:NAME} = ${2:pi/2}", "named constant"),
    (
        "noise",
        "NOISE ${1|BITFLIP,PHASEFLIP,DEP,DAMP,FID,MEAS_ERROR,DEP2,IDLE,SWAP|} = ${2:0.01}",
        "noise probability",
    ),
    (
        "noise t1",
        "NOISE T1 = ${1:100us}\nNOISE T2 = ${2:80us}",
        "relaxation over time",
    ),
    (
        "kraus",
        "KRAUS: ${1:DECAY} = [${2:1 0 0 0.9}] [${3:0 0.4358898943540674 0 0}]\nNOISE CHANNEL ${1:DECAY} = ${4:1}",
        "a noise channel of your own",
    ),
    (
        "noise block",
        "NOISE {\n\t${1:DEP} ${2:CNOT} = ${3:0.01}\n}",
        "several noise rates",
    ),
    (
        "noise from",
        "NOISE FROM \"${1:device.noise}\"",
        "the noise rates of a file",
    ),
    (
        "matrix",
        "MATRIX: ${1:MyGate} = [${2:0 1, 1 0}]",
        "custom gate",
    ),
    (
        "oracle",
        "ORACLE [${1:0,1}] [${2:2}] b[${3:01,10}]",
        "oracle from marked inputs",
    ),
    ("measure", "MEASURE [${1:0}]", "measure qubits"),
    (
        "chip",
        "CHIP ${1|line 5,ring 5,grid 2x3,star 5,full 5,ibm_torino|}",
        "chip shape",
    ),
    ("map", "MAP ${1:0}->${2:1}", "qubit placement on the chip"),
];

// ---- Text helpers --------------------------------------------------------------------------------

fn is_word(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

/// UTF-16 length of `s`.
fn u16len(s: &str) -> usize {
    s.chars().map(char::len_utf16).sum()
}

/// Byte offset in `line` of the UTF-16 column `col` (clamped to the line).
fn byte_of(line: &str, col: usize) -> usize {
    let mut units = 0;
    for (i, c) in line.char_indices() {
        if units >= col {
            return i;
        }
        units += c.len_utf16();
    }
    line.len()
}

fn code_of(line: &str) -> &str {
    line.split('#').next().unwrap_or("")
}

/// The identifier around byte offset `at` (also when the cursor sits just after it), with its
/// byte range.
fn word_at(line: &str, at: usize) -> Option<(&str, usize, usize)> {
    let at = at.min(line.len());
    let mut start = at;
    for (i, c) in line[..at].char_indices().rev() {
        if is_word(c) {
            start = i;
        } else {
            break;
        }
    }
    let mut end = at;
    for (i, c) in line[at..].char_indices() {
        if is_word(c) {
            end = at + i + c.len_utf8();
        } else {
            break;
        }
    }
    (start < end).then(|| (&line[start..end], start, end))
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Kind {
    Define,
    Macro,
    Kraus,
    Matrix,
}

struct Symbol {
    name: String,
    kind: Kind,
    line: usize,
    col: usize,
    detail: String,
}

/// `DEFINE`, `MACRO` and `MATRIX:` declarations of a document.
fn symbols(text: &str) -> Vec<Symbol> {
    let mut out = Vec::new();
    for (n, raw) in text.lines().enumerate() {
        let code = code_of(raw);
        let trimmed = code.trim_start();
        let indent = code.len() - trimmed.len();
        let mut parts = trimmed.splitn(2, |c: char| c.is_whitespace() || c == ':');
        let head = parts.next().unwrap_or("").to_ascii_lowercase();
        let rest_start = head.len();
        let rest =
            trimmed[rest_start..].trim_start_matches(|c: char| c == ':' || c.is_whitespace());
        let kind = match head.as_str() {
            "define" => Kind::Define,
            "macro" => Kind::Macro,
            "matrix" => Kind::Matrix,
            "kraus" => Kind::Kraus,
            _ => continue,
        };
        let name: String = rest.chars().take_while(|&c| is_word(c)).collect();
        if name.is_empty() || name.starts_with(|c: char| c.is_ascii_digit()) {
            continue;
        }
        let name_at = code.len() - rest.len();
        let detail = match kind {
            Kind::Define => rest[name.len()..]
                .trim()
                .trim_start_matches('=')
                .trim()
                .to_string(),
            Kind::Macro => rest[name.len()..]
                .trim()
                .trim_end_matches(':')
                .trim()
                .to_string(),
            Kind::Matrix | Kind::Kraus => rest[name.len()..]
                .trim()
                .trim_start_matches('=')
                .trim()
                .to_string(),
        };
        let _ = indent;
        out.push(Symbol {
            name,
            kind,
            line: n,
            col: u16len(&code[..name_at]),
            detail,
        });
    }
    out
}

// ---- Diagnostics ---------------------------------------------------------------------------------

#[derive(Debug, PartialEq)]
pub struct Diag {
    pub line: usize,  // 0-based
    pub severity: u8, // 1 error, 2 warning
    pub message: String,
}

/// The first `line N` in a message (1-based in the text).
fn line_in(msg: &str) -> Option<usize> {
    let mut rest = msg;
    while let Some(i) = rest.find("line ") {
        let after = &rest[i + 5..];
        let digits: String = after.chars().take_while(char::is_ascii_digit).collect();
        if !digits.is_empty() {
            return digits.parse::<usize>().ok().filter(|&n| n > 0);
        }
        rest = after;
    }
    None
}

pub fn diagnose(text: &str) -> Vec<Diag> {
    let (error, warnings) = api::diagnose(text);
    let mut out = Vec::new();
    // a warning's follow-up lines (indented) belong to the warning before them
    let mut grouped: Vec<String> = Vec::new();
    for l in warnings {
        if l.starts_with(char::is_whitespace) && !grouped.is_empty() {
            let last = grouped.last_mut().unwrap();
            last.push('\n');
            last.push_str(l.trim());
        } else {
            grouped.push(l);
        }
    }
    for w in grouped {
        let msg = w.strip_prefix("Warning: ").unwrap_or(&w).to_string();
        out.push(Diag {
            line: line_in(&msg).map_or(0, |n| n - 1),
            severity: 2,
            message: msg,
        });
    }
    if let Some(e) = error {
        out.push(Diag {
            line: line_in(&e).map_or(0, |n| n - 1),
            severity: 1,
            message: e,
        });
    }
    let lines = text.lines().count().max(1);
    for d in &mut out {
        d.line = d.line.min(lines - 1);
    }
    out
}

// ---- Server --------------------------------------------------------------------------------------

/// Where `NOISE FROM` paths start for the document at `uri`.
fn files_of(uri: &str) -> noise::Files {
    file_path(uri).map_or_else(noise::Files::default, noise::Files::beside)
}

/// The path of a `file:` URI (`file:///c%3A/x.cliq` on Windows).
fn file_path(uri: &str) -> Option<String> {
    let rest = uri.strip_prefix("file://")?;
    let mut bytes = Vec::with_capacity(rest.len());
    let mut i = 0;
    while let Some(&b) = rest.as_bytes().get(i) {
        let hex = (b == b'%')
            .then(|| rest.get(i + 1..i + 3))
            .flatten()
            .and_then(|h| u8::from_str_radix(h, 16).ok());
        bytes.push(hex.unwrap_or(b));
        i += if hex.is_some() { 3 } else { 1 };
    }
    let path = String::from_utf8(bytes).ok()?;
    let drive = path.as_bytes().get(2) == Some(&b':') && path.starts_with('/');
    Some(if drive {
        path[1..].to_string()
    } else if path.starts_with('/') {
        path
    } else {
        // `file://server/share/x`
        format!("//{path}")
    })
}

#[derive(Default)]
pub struct Server {
    docs: HashMap<String, String>,
    shutdown: bool,
    pub exited: bool,
}

fn range(l0: usize, c0: usize, l1: usize, c1: usize) -> Json {
    let pos = |l, c| Json::obj([("line", Json::n(l)), ("character", Json::n(c))]);
    Json::obj([("start", pos(l0, c0)), ("end", pos(l1, c1))])
}

fn response(id: &Json, result: Json) -> Json {
    Json::obj([
        ("jsonrpc", Json::s("2.0")),
        ("id", id.clone()),
        ("result", result),
    ])
}

fn error_response(id: &Json, code: i64, message: &str) -> Json {
    Json::obj([
        ("jsonrpc", Json::s("2.0")),
        ("id", id.clone()),
        (
            "error",
            Json::obj([
                ("code", Json::Num(code as f64)),
                ("message", Json::s(message)),
            ]),
        ),
    ])
}

fn notification(method: &str, params: Json) -> Json {
    Json::obj([
        ("jsonrpc", Json::s("2.0")),
        ("method", Json::s(method)),
        ("params", params),
    ])
}

impl Server {
    pub fn new() -> Self {
        Self::default()
    }

    fn publish(&self, uri: &str) -> Json {
        let _files = files_of(uri).enter();
        let text = self.docs.get(uri).map(String::as_str).unwrap_or("");
        let lines: Vec<&str> = text.lines().collect();
        let items = diagnose(text)
            .into_iter()
            .map(|d| {
                let line = lines.get(d.line).copied().unwrap_or("");
                let start = u16len(&line[..line.len() - line.trim_start().len()]);
                let end = u16len(line.trim_end());
                Json::obj([
                    ("range", range(d.line, start, d.line, end.max(start))),
                    ("severity", Json::n(d.severity as usize)),
                    ("source", Json::s("cliq")),
                    ("message", Json::s(d.message)),
                ])
            })
            .collect();
        notification(
            "textDocument/publishDiagnostics",
            Json::obj([("uri", Json::s(uri)), ("diagnostics", Json::Arr(items))]),
        )
    }

    /// Handles one message; returns what to send back.
    pub fn handle(&mut self, msg: &Json) -> Vec<Json> {
        let method = msg.get("method").and_then(Json::str);
        let id = msg.get("id");
        let params = msg.get("params").cloned().unwrap_or(Json::Null);
        let Some(method) = method else {
            return Vec::new(); // a response to us: nothing to do
        };
        if self.shutdown && method != "exit" {
            return id
                .map(|id| vec![error_response(id, -32600, "server is shut down")])
                .unwrap_or_default();
        }
        let uri = params
            .path(&["textDocument", "uri"])
            .and_then(Json::str)
            .map(String::from);
        match method {
            "initialize" => {
                let caps = Json::obj([
                    ("textDocumentSync", Json::n(1)),
                    ("hoverProvider", Json::Bool(true)),
                    (
                        "completionProvider",
                        Json::obj([("triggerCharacters", Json::Arr(vec![Json::s(" ")]))]),
                    ),
                    ("documentSymbolProvider", Json::Bool(true)),
                    ("definitionProvider", Json::Bool(true)),
                ]);
                let info = Json::obj([
                    ("name", Json::s("cliq-lsp")),
                    ("version", Json::s(api::version())),
                ]);
                id.map(|id| {
                    vec![response(
                        id,
                        Json::obj([("capabilities", caps), ("serverInfo", info)]),
                    )]
                })
                .unwrap_or_default()
            }
            "shutdown" => {
                self.shutdown = true;
                id.map(|id| vec![response(id, Json::Null)])
                    .unwrap_or_default()
            }
            "exit" => {
                self.exited = true;
                Vec::new()
            }
            "textDocument/didOpen" => {
                let text = params
                    .path(&["textDocument", "text"])
                    .and_then(Json::str)
                    .unwrap_or("");
                match uri {
                    Some(u) => {
                        self.docs.insert(u.clone(), text.to_string());
                        vec![self.publish(&u)]
                    }
                    None => Vec::new(),
                }
            }
            "textDocument/didChange" => {
                let text = params
                    .get("contentChanges")
                    .and_then(Json::arr)
                    .and_then(|c| c.last())
                    .and_then(|c| c.get("text"))
                    .and_then(Json::str);
                match (uri, text) {
                    (Some(u), Some(t)) => {
                        self.docs.insert(u.clone(), t.to_string());
                        vec![self.publish(&u)]
                    }
                    _ => Vec::new(),
                }
            }
            "textDocument/didClose" => match uri {
                Some(u) => {
                    self.docs.remove(&u);
                    vec![notification(
                        "textDocument/publishDiagnostics",
                        Json::obj([("uri", Json::s(u)), ("diagnostics", Json::Arr(vec![]))]),
                    )]
                }
                None => Vec::new(),
            },
            "textDocument/hover"
            | "textDocument/completion"
            | "textDocument/definition"
            | "textDocument/documentSymbol" => {
                let Some(id) = id else { return Vec::new() };
                let text = uri
                    .as_deref()
                    .and_then(|u| self.docs.get(u))
                    .map(String::as_str)
                    .unwrap_or("");
                let pos = params.get("position");
                let line = pos
                    .and_then(|p| p.get("line"))
                    .and_then(Json::num)
                    .unwrap_or(0.0) as usize;
                let col = pos
                    .and_then(|p| p.get("character"))
                    .and_then(Json::num)
                    .unwrap_or(0.0) as usize;
                let result = match method {
                    "textDocument/hover" => hover(text, line, col),
                    "textDocument/completion" => completion(text, line, col),
                    "textDocument/definition" => {
                        definition(text, uri.as_deref().unwrap_or(""), line, col)
                    }
                    _ => document_symbols(text),
                };
                vec![response(id, result)]
            }
            // the circuit builder (ADR-071): the same answers `api::diagram` gives
            "cliq/diagram" | "cliq/diagramEdit" | "cliq/diagramPrefix" => {
                let Some(id) = id else { return Vec::new() };
                let Some(text) = uri.as_deref().and_then(|u| self.docs.get(u)) else {
                    return vec![error_response(id, -32602, "the document is not open")];
                };
                let _files = files_of(uri.as_deref().unwrap_or("")).enter();
                let result = match method {
                    "cliq/diagram" => super::diagram::describe(text),
                    "cliq/diagramEdit" => {
                        super::diagram::edit(text, params.get("edit").unwrap_or(&Json::Null))
                    }
                    _ => {
                        let Some(at) = params.get("at").and_then(Json::num).filter(|a| *a >= 0.0)
                        else {
                            return vec![error_response(id, -32602, "'at' is a number of steps")];
                        };
                        super::diagram::prefix(text, at as usize)
                    }
                };
                vec![response(id, result)]
            }
            "cliq/palette" => id
                .map(|id| vec![response(id, super::diagram::palette())])
                .unwrap_or_default(),
            _ => match id {
                Some(id) => vec![error_response(
                    id,
                    -32601,
                    &format!("method not found: {method}"),
                )],
                None => Vec::new(), // unknown notifications are ignored
            },
        }
    }
}

fn hover(text: &str, line: usize, col: usize) -> Json {
    let Some(raw) = text.lines().nth(line) else {
        return Json::Null;
    };
    let at = byte_of(raw, col);
    // no hover inside a comment
    if raw.find('#').is_some_and(|h| at > h) {
        return Json::Null;
    }
    let Some((word, s, e)) = word_at(raw, at) else {
        return Json::Null;
    };
    let lower = word.to_ascii_lowercase();
    let md = if let Some((_, sig, desc)) = GATES.iter().find(|(n, _, _)| *n == word) {
        Some(format!("```cliq\n{sig}\n```\n{desc}"))
    } else if let Some(sym) = symbols(text).into_iter().find(|s| s.name == word) {
        Some(match sym.kind {
            Kind::Define => format!(
                "```cliq\nDEFINE {} = {}\n```\nconstant",
                sym.name, sym.detail
            ),
            Kind::Macro => format!(
                "```cliq\nMACRO {} {}\n```\nmacro (call it as `{} [..]`)",
                sym.name, sym.detail, sym.name
            ),
            Kind::Matrix => format!(
                "```cliq\nMATRIX: {} = {}\n```\ncustom gate",
                sym.name, sym.detail
            ),
            Kind::Kraus => format!(
                "```cliq\nKRAUS: {} = {}\n```\nnoise channel",
                sym.name, sym.detail
            ),
        })
    } else if let Some((_, d)) = NOISE_KINDS
        .iter()
        .find(|(n, _)| n.eq_ignore_ascii_case(word))
    {
        Some(format!("**{}**: {d}", word.to_ascii_uppercase()))
    } else if let Some((_, d)) = KEYWORDS.iter().find(|(n, _)| *n == lower) {
        Some((*d).to_string())
    } else if let Some((_, d)) = CONSTANTS.iter().find(|(n, _)| *n == word) {
        Some(format!("`{word}`: {d}"))
    } else if let Some((_, d)) = FUNCTIONS.iter().find(|(n, _)| *n == word) {
        Some(format!("`{word}`: {d}"))
    } else {
        None
    };
    match md {
        Some(m) => Json::obj([
            (
                "contents",
                Json::obj([("kind", Json::s("markdown")), ("value", Json::s(m))]),
            ),
            (
                "range",
                range(line, u16len(&raw[..s]), line, u16len(&raw[..e])),
            ),
        ]),
        None => Json::Null,
    }
}

fn item(label: &str, kind: usize, detail: &str, doc: &str) -> Json {
    Json::obj([
        ("label", Json::s(label)),
        ("kind", Json::n(kind)),
        ("detail", Json::s(detail)),
        ("documentation", Json::s(doc)),
    ])
}

fn completion(text: &str, line: usize, col: usize) -> Json {
    let raw = text.lines().nth(line).unwrap_or("");
    let at = byte_of(raw, col);
    let before = &raw[..at];
    if before.contains('#') {
        return Json::Arr(Vec::new());
    }
    let first = before
        .split_whitespace()
        .next()
        .unwrap_or("")
        .to_ascii_lowercase();
    let mut items = Vec::new();
    let user = symbols(text);
    let in_brackets = before.matches('[').count() > before.matches(']').count()
        || before.matches('(').count() > before.matches(')').count();
    if first == "noise" && !before.contains('=') {
        let mut words = before.split_whitespace().skip(1);
        let kind = words
            .next()
            .filter(|_| words.next().is_some() || before.ends_with(char::is_whitespace));
        match kind {
            // after `CHANNEL`: the channel's name
            Some(k)
                if k.eq_ignore_ascii_case("channel") && before.split_whitespace().count() < 3 =>
            {
                for s in user.iter().filter(|s| s.kind == Kind::Kraus) {
                    items.push(item(&s.name, 3, "KRAUS channel", &s.detail));
                }
            }
            // after a kind: the gate it is for
            Some(_) => {
                for (n, _, d) in GATES {
                    items.push(item(n, 3, "gate", d));
                }
            }
            None => {
                for (n, d) in NOISE_KINDS {
                    items.push(item(n, 20, "noise kind", d));
                }
                items.push(item(
                    "FROM",
                    14,
                    "noise file",
                    "NOISE FROM \"device.noise\"",
                ));
            }
        }
    } else if in_brackets || (before.contains('=') && !first.is_empty()) {
        for (n, d) in CONSTANTS {
            items.push(item(n, 21, "constant", d));
        }
        for (n, d) in FUNCTIONS {
            items.push(item(n, 3, "function", d));
        }
        for s in user.iter().filter(|s| s.kind == Kind::Define) {
            items.push(item(&s.name, 21, "DEFINE", &s.detail));
        }
    } else if before.trim().is_empty()
        || word_at(before, before.len()).is_some_and(|(_, s, _)| before[..s].trim().is_empty())
    {
        for (n, sig, d) in GATES {
            items.push(item(n, 3, sig, d));
        }
        let gates = |s: &&Symbol| !matches!(s.kind, Kind::Define | Kind::Kraus);
        for s in user.iter().filter(gates) {
            items.push(item(
                &s.name,
                3,
                if s.kind == Kind::Macro {
                    "macro"
                } else {
                    "MATRIX gate"
                },
                &s.detail,
            ));
        }
        for (n, snip, d) in SNIPPETS {
            let mut it = item(n, 15, "statement", d);
            if let Json::Obj(kv) = &mut it {
                kv.push(("insertText".into(), Json::s(*snip)));
                kv.push(("insertTextFormat".into(), Json::n(2)));
            }
            items.push(it);
        }
        for (n, d) in KEYWORDS.iter().filter(|(n, _)| {
            matches!(
                *n,
                "break" | "continue" | "end" | "endfor" | "endif" | "endwhile" | "endwith"
            )
        }) {
            items.push(item(n, 14, "keyword", d));
        }
    }
    Json::Arr(items)
}

fn definition(text: &str, uri: &str, line: usize, col: usize) -> Json {
    let Some(raw) = text.lines().nth(line) else {
        return Json::Null;
    };
    let Some((word, _, _)) = word_at(raw, byte_of(raw, col)) else {
        return Json::Null;
    };
    match symbols(text).into_iter().find(|s| s.name == word) {
        Some(s) => Json::obj([
            ("uri", Json::s(uri)),
            (
                "range",
                range(s.line, s.col, s.line, s.col + u16len(&s.name)),
            ),
        ]),
        None => Json::Null,
    }
}

fn document_symbols(text: &str) -> Json {
    let lines: Vec<&str> = text.lines().collect();
    Json::Arr(
        symbols(text)
            .into_iter()
            .map(|s| {
                let kind = match s.kind {
                    Kind::Define => 14, // Constant
                    Kind::Macro => 12,  // Function
                    Kind::Matrix | Kind::Kraus => 12,
                };
                let full = u16len(lines.get(s.line).copied().unwrap_or(""));
                Json::obj([
                    ("name", Json::s(s.name.clone())),
                    ("detail", Json::s(s.detail.clone())),
                    ("kind", Json::n(kind)),
                    ("range", range(s.line, 0, s.line, full)),
                    (
                        "selectionRange",
                        range(s.line, s.col, s.line, s.col + u16len(&s.name)),
                    ),
                ])
            })
            .collect(),
    )
}

// ---- Transport -----------------------------------------------------------------------------------

fn read_message(input: &mut impl BufRead) -> Option<Result<Json, String>> {
    let mut len: Option<usize> = None;
    loop {
        let mut header = String::new();
        if input.read_line(&mut header).ok()? == 0 {
            return None;
        }
        let header = header.trim_end();
        if header.is_empty() {
            break;
        }
        if let Some((k, v)) = header.split_once(':')
            && k.eq_ignore_ascii_case("content-length")
        {
            len = v.trim().parse().ok();
        }
    }
    let len = len?;
    if len > 64 << 20 {
        return Some(Err("message too large".into()));
    }
    let mut body = vec![0; len];
    input.read_exact(&mut body).ok()?;
    Some(
        String::from_utf8(body)
            .map_err(|e| e.to_string())
            .and_then(|s| Json::parse(&s)),
    )
}

fn send(out: &mut impl Write, msg: &Json) {
    let body = msg.to_string_compact();
    let _ = write!(out, "Content-Length: {}\r\n\r\n{body}", body.len());
    let _ = out.flush();
}

/// Serves requests until `exit` or end of input. Exit code 0 after a `shutdown`, else 1.
pub fn serve(input: &mut impl BufRead, out: &mut impl Write) -> u8 {
    let mut server = Server::new();
    while let Some(msg) = read_message(input) {
        let msg = match msg {
            Ok(m) => m,
            Err(e) => {
                send(
                    out,
                    &error_response(&Json::Null, -32700, &format!("parse error: {e}")),
                );
                continue;
            }
        };
        let replies = catch_unwind(AssertUnwindSafe(|| server.handle(&msg)));
        match replies {
            Ok(rs) => rs.iter().for_each(|r| send(out, r)),
            Err(_) => {
                if let Some(id) = msg.get("id") {
                    send(out, &error_response(id, -32603, "internal error"));
                }
            }
        }
        if server.exited {
            return u8::from(!server.shutdown);
        }
    }
    1
}

pub fn run() -> ExitCode {
    let stdin = std::io::stdin();
    let stdout = std::io::stdout();
    ExitCode::from(serve(&mut stdin.lock(), &mut stdout.lock()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn req(id: usize, method: &str, params: Json) -> Json {
        Json::obj([
            ("jsonrpc", Json::s("2.0")),
            ("id", Json::n(id)),
            ("method", Json::s(method)),
            ("params", params),
        ])
    }

    fn open(s: &mut Server, uri: &str, text: &str) -> Vec<Json> {
        s.handle(&notification(
            "textDocument/didOpen",
            Json::obj([(
                "textDocument",
                Json::obj([("uri", Json::s(uri)), ("text", Json::s(text))]),
            )]),
        ))
    }

    fn at(uri: &str, line: usize, ch: usize) -> Json {
        Json::obj([
            ("textDocument", Json::obj([("uri", Json::s(uri))])),
            (
                "position",
                Json::obj([("line", Json::n(line)), ("character", Json::n(ch))]),
            ),
        ])
    }

    #[test]
    fn clean_file_has_no_diagnostics() {
        assert_eq!(diagnose("H [0]\nX [0] [1]\nMEASURE [0,1]\n"), vec![]);
    }

    #[test]
    fn unknown_gate_is_an_error_on_its_line() {
        let d = diagnose("H [0]\nFOO [1]\n");
        assert_eq!(d.len(), 1);
        assert_eq!((d[0].line, d[0].severity), (1, 1));
        assert!(
            d[0].message.contains("Unknown gate 'FOO'"),
            "{}",
            d[0].message
        );
    }

    #[test]
    fn missing_end_and_same_qubit() {
        let d = diagnose("for [2]:\n    H [0]\n");
        assert_eq!((d.len(), d[0].line, d[0].severity), (1, 0, 1));
        let d = diagnose("H [0]\nX [0] [0]\n");
        assert_eq!((d[0].line, d[0].severity), (1, 1));
    }

    #[test]
    fn knobs_are_fine() {
        assert_eq!(diagnose("Ry(@) [0]\nX [0] [1]\nRy(@) [1]\n"), vec![]);
    }

    #[test]
    fn unrecognized_line_is_a_warning() {
        let d = diagnose("H [0]\nH 0\n");
        assert!(d.iter().any(|d| d.severity == 2 && d.line == 1), "{d:?}");
    }

    #[test]
    fn publishes_on_open_and_change_and_clears_on_close() {
        let mut s = Server::new();
        let r = open(&mut s, "file:///a.cliq", "FOO [0]\n");
        let diags = r[0]
            .path(&["params", "diagnostics"])
            .unwrap()
            .arr()
            .unwrap();
        assert_eq!(diags.len(), 1);
        assert_eq!(
            diags[0].path(&["range", "start", "line"]).unwrap().num(),
            Some(0.0)
        );
        let r = s.handle(&notification(
            "textDocument/didChange",
            Json::obj([
                (
                    "textDocument",
                    Json::obj([("uri", Json::s("file:///a.cliq"))]),
                ),
                (
                    "contentChanges",
                    Json::Arr(vec![Json::obj([("text", Json::s("H [0]\n"))])]),
                ),
            ]),
        ));
        assert!(
            r[0].path(&["params", "diagnostics"])
                .unwrap()
                .arr()
                .unwrap()
                .is_empty()
        );
        let r = s.handle(&notification(
            "textDocument/didClose",
            Json::obj([(
                "textDocument",
                Json::obj([("uri", Json::s("file:///a.cliq"))]),
            )]),
        ));
        assert!(
            r[0].path(&["params", "diagnostics"])
                .unwrap()
                .arr()
                .unwrap()
                .is_empty()
        );
    }

    #[test]
    fn hover_on_gate_define_and_keyword() {
        let mut s = Server::new();
        open(
            &mut s,
            "u",
            "DEFINE N = 3\nH [0]\nfor [N]:\n    X [0]\nendfor\n",
        );
        let mut h = |l, c| {
            let r = s.handle(&req(1, "textDocument/hover", at("u", l, c)));
            r[0].path(&["result", "contents", "value"])
                .and_then(Json::str)
                .map(String::from)
        };
        assert!(h(1, 0).unwrap().contains("Hadamard"));
        assert!(h(2, 6).unwrap().contains("DEFINE N = 3"));
        assert!(h(2, 1).unwrap().contains("Repeats a block"));
        assert!(h(1, 3).is_none()); // on a bracket
    }

    #[test]
    fn hover_ignores_comments() {
        let mut s = Server::new();
        open(&mut s, "u", "H [0] # H is a gate\n");
        let r = s.handle(&req(1, "textDocument/hover", at("u", 0, 8)));
        assert_eq!(r[0].get("result"), Some(&Json::Null));
    }

    #[test]
    fn completion_at_line_start_offers_gates_and_user_names() {
        let mut s = Server::new();
        open(&mut s, "u", "MACRO BELL [a, b]:\n    H [a]\nend\n\nH [0]\n");
        let r = s.handle(&req(1, "textDocument/completion", at("u", 3, 0)));
        let labels: Vec<&str> = r[0]
            .get("result")
            .unwrap()
            .arr()
            .unwrap()
            .iter()
            .filter_map(|i| i.get("label")?.str())
            .collect();
        for want in ["H", "Rx", "SWAP", "BELL", "for", "endfor"] {
            assert!(labels.contains(&want), "{want} missing from {labels:?}");
        }
    }

    #[test]
    fn file_uris_become_paths() {
        assert_eq!(
            file_path("file:///a%20b/c.cliq").as_deref(),
            Some("/a b/c.cliq")
        );
        assert_eq!(
            file_path("file:///c%3A/x.cliq").as_deref(),
            Some("c:/x.cliq")
        );
        assert_eq!(
            file_path("file://srv/s/x.cliq").as_deref(),
            Some("//srv/s/x.cliq")
        );
        assert_eq!(file_path("untitled:x"), None);
    }

    #[test]
    fn completion_in_brackets_and_after_noise() {
        let mut s = Server::new();
        open(&mut s, "u", "DEFINE N = 3\nH [\nNOISE \n# note\n");
        let mut labels = |l, c| -> Vec<String> {
            let r = s.handle(&req(1, "textDocument/completion", at("u", l, c)));
            r[0].get("result")
                .unwrap()
                .arr()
                .unwrap()
                .iter()
                .filter_map(|i| i.get("label")?.str().map(String::from))
                .collect()
        };
        let b = labels(1, 3);
        assert!(
            b.contains(&"range".to_string())
                && b.contains(&"N".to_string())
                && !b.contains(&"H".to_string())
        );
        assert!(labels(2, 6).contains(&"BITFLIP".to_string()));
        assert!(labels(3, 3).is_empty());
    }

    #[test]
    fn symbols_and_definition() {
        let src = "DEFINE N = 3\nMACRO BELL [a, b]:\n    H [a]\nend\nMATRIX: Half = [1 0, 0 1]\nBELL [0, 1]\n";
        let mut s = Server::new();
        open(&mut s, "u", src);
        let r = s.handle(&req(1, "textDocument/documentSymbol", at("u", 0, 0)));
        let names: Vec<&str> = r[0]
            .get("result")
            .unwrap()
            .arr()
            .unwrap()
            .iter()
            .filter_map(|i| i.get("name")?.str())
            .collect();
        assert_eq!(names, ["N", "BELL", "Half"]);
        let r = s.handle(&req(2, "textDocument/definition", at("u", 5, 1)));
        assert_eq!(
            r[0].path(&["result", "range", "start", "line"])
                .unwrap()
                .num(),
            Some(1.0)
        );
        assert_eq!(
            r[0].path(&["result", "range", "start", "character"])
                .unwrap()
                .num(),
            Some(6.0)
        );
    }

    #[test]
    fn utf16_columns() {
        assert_eq!(u16len("a\u{1f600}b"), 4);
        assert_eq!(byte_of("a\u{1f600}b", 3), 5);
    }

    #[test]
    fn lifecycle_and_unknown_methods() {
        let mut s = Server::new();
        let r = s.handle(&req(1, "initialize", Json::obj([])));
        assert_eq!(
            r[0].path(&["result", "capabilities", "textDocumentSync"])
                .unwrap()
                .num(),
            Some(1.0)
        );
        let r = s.handle(&req(2, "foo/bar", Json::Null));
        assert_eq!(r[0].path(&["error", "code"]).unwrap().num(), Some(-32601.0));
        assert!(s.handle(&notification("$/whatever", Json::Null)).is_empty());
        s.handle(&req(3, "shutdown", Json::Null));
        let r = s.handle(&req(4, "textDocument/hover", at("u", 0, 0)));
        assert!(r[0].get("error").is_some());
        s.handle(&notification("exit", Json::Null));
        assert!(s.exited);
    }

    #[test]
    fn framing_round_trip() {
        let init = req(1, "initialize", Json::obj([])).to_string_compact();
        let exit = notification("exit", Json::Null).to_string_compact();
        let shutdown = req(2, "shutdown", Json::Null).to_string_compact();
        let mut input = String::new();
        for m in [&init, &shutdown, &exit] {
            input += &format!("Content-Length: {}\r\n\r\n{m}", m.len());
        }
        let mut out = Vec::new();
        let code = serve(&mut input.as_bytes(), &mut out);
        assert_eq!(code, 0);
        let out = String::from_utf8(out).unwrap();
        assert!(out.contains("cliq-lsp") && out.matches("Content-Length").count() == 2);
    }
}
