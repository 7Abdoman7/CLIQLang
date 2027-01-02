//! CLIQ in Rust: the interactive session (`cliq <file.cliq>`) and the VQE session
//! (`cliq <file.cliq> --vqe`). Decisions and where it differs from the Java original:
//! DECISIONS.md.

use std::ffi::OsString;
use std::fmt::Write as _;
use std::io::{IsTerminal, Write};
use std::process::ExitCode;

use noise::Noise;

pub mod api;
mod backend;
mod banner;
mod calibration;
mod channels;
mod check;
mod chem;
mod chip_noise;
mod density;
mod diagram;
mod draw;
mod fusion;
mod gates;
mod hw;
mod ibm_maps;
mod json;
mod kernels;
mod limits;
mod lsp;
mod mitigate;
mod mps;
mod noise;
mod noise_report;
mod observe;
mod optim;
mod par;
mod qasm;
mod route;
mod stabilizer;
mod tools;
mod vqe;

thread_local! {
    /// The line being read, for a load failure that has no message of its own.
    static READING: std::cell::RefCell<(usize, String)> =
        const { std::cell::RefCell::new((0, String::new())) };
    /// VQE mode: `@` is accepted as an angle and kept as a parameter slot.
    static VQE_MODE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// Wide circuits (`--backend stabilizer|mps`): qubit numbers of up to 6 digits and no
    /// 24-qubit limit. Off for every other run, so recorded behaviour is unchanged.
    static WIDE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Most digits of a qubit number in a list, and most qubits of a circuit.
fn max_digits() -> usize {
    if WIDE.with(std::cell::Cell::get) {
        6
    } else {
        3
    }
}
fn max_qubits_allowed() -> usize {
    if WIDE.with(std::cell::Cell::get) {
        WIDE_MAX_QUBITS
    } else {
        MAX_QUBITS
    }
}
/// Largest circuit the wide backends take.
const WIDE_MAX_QUBITS: usize = 100_000;

// ---- ANSI helpers (ColorUtils.java) ----------------------------------------------------------
const RESET: &str = "\u{1b}[0m";
const RED: &str = "\u{1b}[31m";
const GREEN: &str = "\u{1b}[32m";
const YELLOW: &str = "\u{1b}[33m";
const CYAN: &str = "\u{1b}[36m";
const WHITE: &str = "\u{1b}[37m";
const BRIGHT_BLUE: &str = "\u{1b}[94m";
const DIM: &str = "\u{1b}[2m";
const BOLD: &str = "\u{1b}[1m";

fn paint(color: &str, text: &str) -> String {
    format!("{color}{text}{RESET}")
}
fn info(t: &str) -> String {
    paint(CYAN, t)
}
fn warning(t: &str) -> String {
    paint(YELLOW, t)
}
fn success(t: &str) -> String {
    paint(GREEN, t)
}
fn highlight(t: &str) -> String {
    paint(BRIGHT_BLUE, t)
}

const WHILE_MAX_ITER: usize = 10_000;
/// Largest circuit the simulator takes (a state of 2^24 amplitudes is about 150 MB).
const MAX_QUBITS: usize = 24;
/// From this size on no per-step history is kept (as in the original), so `backward` cannot
/// restore the state.
const HISTORY_MAX_QUBITS: usize = 20;
/// The most memory the states kept for `backward` take: past it the oldest are forgotten.
const HISTORY_BYTES: usize = 1 << 30;

/// How many states of `n` qubits `backward` can return to, each with the `bits` classical bits
/// of an OpenQASM program.
fn history_room(n: usize, bits: usize) -> usize {
    (HISTORY_BYTES / ((State::BYTES << n) + bits)).max(1)
}

// ---- Java number formatting -----------------------------------------------------------------

/// Shortest decimal digits of a finite positive `f64` and the base-10 exponent of the first
/// digit. Java's `Formatter` rounds these digits (half up), not the exact binary value.
fn exact_digits(x: f64) -> (Vec<u8>, i32) {
    let s = format!("{x:e}");
    let (mant, exp) = s.split_once('e').unwrap_or((&s, "0"));
    let digits: Vec<u8> = mant
        .bytes()
        .filter(u8::is_ascii_digit)
        .map(|b| b - b'0')
        .collect();
    (digits, exp.parse().unwrap_or(0))
}

/// Round `digits` (first digit has weight 10^exp) to `keep` digits, half up.
/// Returns the kept digits and the possibly bumped exponent.
fn round_half_up(digits: &[u8], exp: i32, keep: usize) -> (Vec<u8>, i32) {
    let mut kept: Vec<u8> = digits.iter().take(keep).copied().collect();
    while kept.len() < keep {
        kept.push(0);
    }
    let up = digits.get(keep).is_some_and(|d| *d >= 5);
    if up {
        let mut i = keep;
        loop {
            if i == 0 {
                kept.insert(0, 1);
                kept.truncate(keep);
                return (kept, exp + 1);
            }
            i -= 1;
            if kept[i] == 9 {
                kept[i] = 0;
            } else {
                kept[i] += 1;
                break;
            }
        }
    }
    (kept, exp)
}

/// Java `String.format("%.{prec}g", x)` for a finite `x`.
fn fmt_g(x: f64, prec: usize) -> String {
    if x == 0.0 {
        return format!("{:.*}", prec - 1, 0.0);
    }
    let neg = x < 0.0;
    let (d, e) = exact_digits(x.abs());
    let (kept, exp) = round_half_up(&d, e, prec);
    let mut out = String::new();
    if neg {
        out.push('-');
    }
    let value_ge_1e_minus_4 = exp >= -4;
    if value_ge_1e_minus_4 && exp < prec as i32 {
        // fixed notation with prec - (exp + 1) decimals
        if exp >= 0 {
            let int_len = (exp + 1) as usize;
            for &x in &kept[..int_len] {
                out.push(char::from(b'0' + x));
            }
            if int_len < prec {
                out.push('.');
                for &x in &kept[int_len..] {
                    out.push(char::from(b'0' + x));
                }
            }
        } else {
            out.push_str("0.");
            for _ in 0..(-exp - 1) {
                out.push('0');
            }
            for &x in &kept {
                out.push(char::from(b'0' + x));
            }
        }
    } else {
        out.push(char::from(b'0' + kept[0]));
        if prec > 1 {
            out.push('.');
            for &x in &kept[1..] {
                out.push(char::from(b'0' + x));
            }
        }
        let _ = write!(out, "e{}{:02}", if exp < 0 { '-' } else { '+' }, exp.abs());
    }
    out
}

/// Java `String.format("%.{dec}f", x)` for finite `x >= 0`, rounding half up.
fn fmt_f(x: f64, dec: usize) -> String {
    if x == 0.0 {
        return format!("{:.*}", dec, 0.0);
    }
    let (d, e) = exact_digits(x);
    // digits before the cut: exp + 1 integer digits (if exp >= 0)
    let int_digits = e + 1;
    let keep = int_digits + dec as i32;
    if keep < 0 {
        return format!("{:.*}", dec, 0.0);
    }
    let (kept, e2) = if keep == 0 {
        // everything is fractional; round at the first digit
        if d.first().is_some_and(|v| *v >= 5) {
            (vec![1], e + 1)
        } else {
            (vec![], e)
        }
    } else {
        round_half_up(&d, e, keep as usize)
    };
    let int_digits = e2 + 1;
    let mut digits = kept;
    // after bump, one more integer digit may exist; pad so the string is right
    let total = (int_digits.max(0) as usize) + dec;
    while digits.len() < total {
        digits.push(0);
    }
    let mut s = String::new();
    if int_digits <= 0 {
        s.push('0');
        s.push('.');
        for _ in 0..(-int_digits) {
            s.push('0');
        }
        for &v in &digits {
            s.push(char::from(b'0' + v));
        }
        // trim/pad to dec decimals
        let dot = s.find('.').unwrap_or(0);
        let want = dot + 1 + dec;
        s.truncate(want);
        while s.len() < want {
            s.push('0');
        }
        s
    } else {
        for &v in &digits[..int_digits as usize] {
            s.push(char::from(b'0' + v));
        }
        if dec > 0 {
            s.push('.');
            for &v in &digits[int_digits as usize..int_digits as usize + dec] {
                s.push(char::from(b'0' + v));
            }
        }
        s
    }
}

// ---- Complex (Engine.Complex had f32 parts; f64 here, ADR-055) ------------------------------

#[derive(Clone, Copy, PartialEq)]
struct C {
    re: f64,
    im: f64,
}

impl C {
    const ZERO: C = C { re: 0.0, im: 0.0 };
    const ONE: C = C { re: 1.0, im: 0.0 };
    fn mul(self, o: C) -> C {
        C {
            re: self.re * o.re - self.im * o.im,
            im: self.re * o.im + self.im * o.re,
        }
    }
    fn add(self, o: C) -> C {
        C {
            re: self.re + o.re,
            im: self.im + o.im,
        }
    }
    fn scale(self, k: f64) -> C {
        C {
            re: self.re * k,
            im: self.im * k,
        }
    }
    fn mag2(self) -> f64 {
        self.re * self.re + self.im * self.im
    }
    /// Complex.toString (simple mode, 4 digits, epsilon 0.5e-8; ADR-055 adds the snap to +-i).
    fn show(self) -> String {
        const EPS: f64 = 0.5e-8;
        let re = if self.re.abs() < EPS { 0.0 } else { self.re };
        // snap to 0 and to +-1 within EPS, so `i` prints the same whatever the rounding
        let im = if self.im.abs() < EPS {
            0.0
        } else if (self.im.abs() - 1.0).abs() < EPS {
            self.im.signum()
        } else {
            self.im
        };
        let g = |v: f64| fmt_g(v, 4);
        if re == 0.0 && im == 0.0 {
            "0".into()
        } else if im == 0.0 {
            g(re)
        } else if re == 0.0 {
            if im == 1.0 {
                "i".into()
            } else if im == -1.0 {
                "-i".into()
            } else {
                format!("{}i", g(im))
            }
        } else {
            let mut s = g(re);
            if im > 0.0 {
                s.push('+');
            }
            if im == 1.0 {
                s.push('i');
            } else if im == -1.0 {
                s.push_str("-i");
            } else {
                s.push_str(&g(im));
                s.push('i');
            }
            s
        }
    }
}

type Mat2 = [[C; 2]; 2];

fn gate_matrix(name: &str) -> Option<Mat2> {
    let h = std::f64::consts::FRAC_1_SQRT_2;
    let c = |re: f64, im: f64| C { re, im };
    Some(match name {
        "H" => [[c(h, 0.0), c(h, 0.0)], [c(h, 0.0), c(-h, 0.0)]],
        "X" => [[C::ZERO, C::ONE], [C::ONE, C::ZERO]],
        "Y" => [[C::ZERO, c(0.0, -1.0)], [c(0.0, 1.0), C::ZERO]],
        "Z" => [[C::ONE, C::ZERO], [C::ZERO, c(-1.0, 0.0)]],
        "S" => [[C::ONE, C::ZERO], [C::ZERO, c(0.0, 1.0)]],
        // the original's math library also names these 2x2 matrices, and they work as gates
        "I" => [[C::ONE, C::ZERO], [C::ZERO, C::ONE]],
        "U" => [[c(-1.0, 0.0), C::ZERO], [C::ZERO, C::ONE]],
        "V" => [[c(-1.0, 0.0), C::ZERO], [C::ZERO, c(-1.0, 0.0)]],
        "T" => [
            [C::ONE, C::ZERO],
            [
                C::ZERO,
                c(
                    std::f64::consts::FRAC_1_SQRT_2,
                    std::f64::consts::FRAC_1_SQRT_2,
                ),
            ],
        ],
        _ => return None,
    })
}

// ---- Circuit ----------------------------------------------------------------------------------

#[derive(Clone)]
struct Op {
    gate: String,
    mat: Option<Mat2>,
    measure: bool,
    controls_raw: String,
    targets_raw: String,
    controls: Vec<usize>,
    targets: Vec<usize>,
    /// For a measurement of an OpenQASM program: the bit each target is measured into (see
    /// `Circuit::registers`); empty when the program keeps no result.
    into: Vec<usize>,
    line: usize,
    /// Informational no-op the loop expansion inserts (`[for] ...`); never changes the state.
    info: Option<String>,
    /// `if <cond>:` block (simple bodies only).
    cond: Option<Box<CondOp>>,
    /// Row-major `2^k x 2^k` custom matrix applied across all `k` targets at once.
    big: Option<std::rc::Rc<Vec<C>>>,
    /// A part of a gate line on several targets, cut where a routing SWAP comes between the
    /// parts (`route.rs`), with more parts to follow: the controls' noise waits for the last.
    split: bool,
    /// `BREAK`/`CONTINUE`: the loop it leaves or continues (`None` outside any loop: a no-op).
    loop_id: Option<u32>,
    /// The unrolled `for` iterations this op belongs to, as `(loop id, iteration)`.
    loops: Vec<(u32, u32)>,
    /// The angles of a parametric gate, in radians. For a routing SWAP (`route::ROUTE`): the
    /// chance of an error on each qubit it moves, when `NOISE SWAP` or `LINK` gives one.
    params: Vec<f64>,
    /// With chip noise (`chip_noise.rs`), 1 + this step's place in its table; else 0.
    chip_step: u32,
}

/// Measurement outcomes seen so far.
#[derive(Clone, Default)]
struct Outcomes {
    /// The last outcome of each measured qubit (what `if` and `while` read).
    qubits: std::collections::HashMap<usize, u8>,
    /// The bits of an OpenQASM program, as far as they were written; the rest are 0.
    bits: Vec<u8>,
}

impl Outcomes {
    /// Notes that target `k` of the measurement `op` came out `v`.
    fn note(&mut self, op: &Op, k: usize, v: u8) {
        self.qubits.insert(op.targets[k], v);
        if let Some(&b) = op.into.get(k) {
            if self.bits.len() <= b {
                self.bits.resize(b + 1, 0);
            }
            self.bits[b] = v;
        }
    }

    /// The measured qubits, in order, with their last outcomes.
    fn measured(&self) -> Vec<(usize, u8)> {
        let mut m: Vec<(usize, u8)> = self.qubits.iter().map(|(&q, &v)| (q, v)).collect();
        m.sort_unstable();
        m
    }
}

/// A classical register of an OpenQASM program.
#[derive(Clone)]
struct Register {
    name: String,
    size: usize,
}

/// The values of a program's bits as text: bit 0 of the first register first, with a space
/// between registers. Backwards, it is the text Qiskit's `get_counts` writes.
fn registers_text(registers: &[Register], bits: &[u8]) -> String {
    let mut text = String::new();
    let mut at = 0;
    for (i, r) in registers.iter().enumerate() {
        if i > 0 {
            text.push(' ');
        }
        for b in at..at + r.size {
            text.push(if bits.get(b) == Some(&1) { '1' } else { '0' });
        }
        at += r.size;
    }
    text
}

#[derive(Clone)]
enum Cond {
    /// A header the original accepts but can never satisfy (`[0] = 1`, one `=`).
    Never,
    Term(usize, bool, u32),
    And(Box<Cond>, Box<Cond>),
    Or(Box<Cond>, Box<Cond>),
}

impl Cond {
    fn eval(&self, m: &Outcomes) -> bool {
        match self {
            Cond::Never => false,
            Cond::Term(q, eq, v) => (u32::from(m.qubits.get(q).copied().unwrap_or(0)) == *v) == *eq,
            Cond::And(a, b) => a.eval(m) && b.eval(m),
            Cond::Or(a, b) => a.eval(m) || b.eval(m),
        }
    }
}

#[derive(Clone)]
struct CondOp {
    /// `while` instead of `if`.
    is_while: bool,
    text: String,
    cond: Cond,
    body: Vec<Op>,
    /// Lines in the block, as the original counts them for the label.
    raw_lines: usize,
    /// A `while` loop's id, which `break`/`continue` in its body name.
    loop_id: Option<u32>,
}

struct CondParser<'a> {
    s: &'a [u8],
    pos: usize,
}

impl CondParser<'_> {
    fn ws(&mut self) {
        while self.pos < self.s.len() && self.s[self.pos].is_ascii_whitespace() {
            self.pos += 1;
        }
    }
    fn lit(&mut self, l: &str) -> bool {
        self.ws();
        if self.s[self.pos..].starts_with(l.as_bytes()) {
            self.pos += l.len();
            return true;
        }
        false
    }
    fn word(&mut self, w: &str) -> bool {
        self.ws();
        let end = self.pos + w.len();
        if end <= self.s.len() && self.s[self.pos..end].eq_ignore_ascii_case(w.as_bytes()) {
            let before = self.pos == 0 || !self.s[self.pos - 1].is_ascii_alphanumeric();
            let after = end == self.s.len() || !self.s[end].is_ascii_alphanumeric();
            if before && after {
                self.pos = end;
                return true;
            }
        }
        false
    }
    fn int(&mut self) -> Option<u32> {
        self.ws();
        let start = self.pos;
        while self.pos < self.s.len() && self.s[self.pos].is_ascii_digit() {
            self.pos += 1;
        }
        std::str::from_utf8(&self.s[start..self.pos])
            .ok()?
            .parse()
            .ok()
    }
    fn or(&mut self) -> Option<Cond> {
        let mut terms = vec![self.and()?];
        while self.lit("||") || self.word("or") {
            terms.push(self.and()?);
        }
        limits::join_all(terms, &|a, b| Cond::Or(Box::new(a), Box::new(b)))
    }
    fn and(&mut self) -> Option<Cond> {
        let mut terms = vec![self.primary()?];
        while self.lit("&&") || self.word("and") {
            terms.push(self.primary()?);
        }
        limits::join_all(terms, &|a, b| Cond::And(Box::new(a), Box::new(b)))
    }
    fn primary(&mut self) -> Option<Cond> {
        self.ws();
        if self.s.get(self.pos) == Some(&b'(') {
            self.pos += 1;
            let inner = self.or()?;
            self.ws();
            if self.s.get(self.pos) != Some(&b')') {
                return None;
            }
            self.pos += 1;
            return Some(inner);
        }
        if !self.lit("[") {
            return None;
        }
        let q = self.int()?;
        if !self.lit("]") {
            return None;
        }
        let eq = if self.lit("==") {
            true
        } else if self.lit("!=") {
            false
        } else {
            return None;
        };
        let v = self.int()?;
        Some(Cond::Term(usize::try_from(q).ok()?, eq, v))
    }
}

fn parse_cond(text: &str) -> Option<Cond> {
    let mut p = CondParser {
        s: text.as_bytes(),
        pos: 0,
    };
    let c = p.or()?;
    p.ws();
    (p.pos == text.len()).then_some(c)
}

/// `[q] = v` with a single `=`: no pattern of the original reads it, so the block runs never.
fn never_cond(text: &str) -> Option<Cond> {
    let t = text.trim();
    let inner = t.strip_prefix('[')?;
    let (q, rest) = inner.split_once(']')?;
    let v = rest.trim().strip_prefix('=')?.trim();
    let digits = |x: &str| !x.is_empty() && x.trim().bytes().all(|b| b.is_ascii_digit());
    (digits(q) && digits(v)).then_some(Cond::Never)
}

fn cond_or_never(text: &str) -> Option<Cond> {
    parse_cond(text).or_else(|| never_cond(text))
}

/// `if <cond>:` or `while <cond>:` header: the condition text and whether it is a `while`.
fn parse_block_header(line: &str) -> Option<(&str, bool)> {
    if line.len() > 5 && line.is_char_boundary(5) && line[..5].eq_ignore_ascii_case("while") {
        return parse_cond_header(&line[5..]).map(|c| (c, true));
    }
    parse_cond_header(line.strip_prefix("if")?).map(|c| (c, false))
}

fn parse_cond_header(rest: &str) -> Option<&str> {
    if !rest.starts_with(|c: char| c.is_ascii_whitespace()) {
        return None;
    }
    let cond = rest.trim().strip_suffix(':')?.trim();
    (!cond.is_empty()).then_some(cond)
}

impl Op {
    fn label(&self) -> String {
        if let Some(msg) = &self.info {
            return format!("L{}: {msg}", self.line);
        }
        if let Some(c) = &self.cond {
            return if c.is_while {
                format!("L{}: WHILE {} ({} lines)", self.line, c.text, c.raw_lines)
            } else {
                format!("L{}: IF {} ({} operations)", self.line, c.text, c.raw_lines)
            };
        }
        if self.measure {
            return format!("L{}: MEASURE T{}", self.line, self.targets_raw);
        }
        format!(
            "L{}: {} C{} T{}",
            self.line, self.gate, self.controls_raw, self.targets_raw
        )
    }
}

/// `Double.toString` for the values noise settings take (shortest round-trip digits).
fn java_double(x: f64) -> String {
    if x.is_infinite() {
        return if x > 0.0 { "Infinity" } else { "-Infinity" }.into();
    }
    if x == 0.0 {
        return "0.0".into();
    }
    if (1e-3..1e7).contains(&x.abs()) {
        let t = format!("{x}");
        return if t.contains('.') { t } else { format!("{t}.0") };
    }
    let t = format!("{x:e}");
    let (mant, exp) = t.split_once('e').unwrap_or((&t, "0"));
    let mant = if mant.contains('.') {
        mant.to_string()
    } else {
        format!("{mant}.0")
    };
    format!("{mant}E{exp}")
}

#[derive(Clone)]
struct Circuit {
    noise: Noise,
    /// The rates for one gate or qubit (`noise.rs`).
    rules: noise::Rules,
    ops: Vec<Op>,
    qubits: usize,
    /// The classical registers of an OpenQASM program that measures into them; empty for every
    /// other circuit. Its shots are counted over these bits, not over the qubits.
    registers: Vec<Register>,
    /// What the original's parser prints while reading the file (`Defined: ...`).
    prelude: String,
    /// What it prints on stderr while reading (`Warning: Unrecognized syntax ...`).
    warnings: String,
    /// The `CHIP` and `MAP` lines (`route.rs`); empty without them.
    design: route::Design,
}

impl Circuit {
    /// How many classical bits the `registers` have.
    fn bits(&self) -> usize {
        self.registers.iter().map(|r| r.size).sum()
    }
}

/// `[]`, `[0,1]` or `[range(a,b)]` / `[range(n)]`: the typed text and the indices.
fn parse_list(tok: &str) -> Option<Vec<usize>> {
    let inner = tok.strip_prefix('[')?.strip_suffix(']')?.trim();
    if inner.is_empty() {
        return Some(vec![]);
    }
    let num = |s: &str| -> Option<usize> {
        if s.is_empty() || s.len() > max_digits() || !s.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        s.parse().ok()
    };
    if let Some(body) = inner
        .strip_prefix("range(")
        .and_then(|b| b.strip_suffix(')'))
    {
        let parts: Vec<&str> = body.split(',').map(str::trim).collect();
        return match parts.as_slice() {
            [e] => Some((0..num(e)?).collect()),
            [s, e] => {
                let (s, e) = (num(s)?, num(e)?);
                if s > e { None } else { Some((s..e).collect()) }
            }
            _ => None,
        };
    }
    inner.split(',').map(|e| num(e.trim())).collect()
}

// ---- Angles and parametric gates (AngleParser.java, CliqParser.createParametricGateMatrix) -----

/// The constant the original uses for pi in angle expressions.
#[expect(
    clippy::approx_constant,
    reason = "the original's pi has 9 digits, not f64::consts::PI"
)]
const JAVA_PI: f64 = 3.141_592_65;

/// A noise value that is an expression, such as `1/4` or `e/10`: digits, `e` and `+-*/.` only.
/// The original's evaluator replaces `e` by its (float) value before reading it, so `1e-3/2`
/// came out as 12.7182817-3/2; a digit before the `e` is refused.
fn noise_word(s: &str) -> Option<String> {
    let ok = s
        .bytes()
        .all(|b| b.is_ascii_digit() || b"e+-*/.".contains(&b));
    let glued = s
        .as_bytes()
        .windows(2)
        .any(|w| w[0].is_ascii_digit() && w[1] == b'e');
    (ok && !glued).then(|| s.replace('e', "2.7182817"))
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Tok {
    Num(f64),
    Sym(char),
    Pi,
}

/// Tokens of an angle expression; whitespace only separates, as in the original's regexes
/// (numbers are `digits[.digits]`, so `1e3`, `.5` and `5.` do not tokenize).
fn angle_tokens(expr: &str) -> Option<Vec<Tok>> {
    let b = expr.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < b.len() {
        let c = b[i];
        if c.is_ascii_whitespace() {
            i += 1;
        } else if c.is_ascii_digit() {
            let start = i;
            while i < b.len() && b[i].is_ascii_digit() {
                i += 1;
            }
            if i + 1 < b.len() && b[i] == b'.' && b[i + 1].is_ascii_digit() {
                i += 1;
                while i < b.len() && b[i].is_ascii_digit() {
                    i += 1;
                }
            }
            if i < b.len() && (b[i] == b'.' || b[i].is_ascii_alphabetic()) {
                return None;
            }
            out.push(Tok::Num(expr[start..i].parse().ok()?));
        } else if matches!(c, b'+' | b'-' | b'*' | b'/') {
            out.push(Tok::Sym(c as char));
            i += 1;
        } else if (c == b'p' || c == b'P') && i + 1 < b.len() && matches!(b[i + 1], b'i' | b'I') {
            if i + 2 < b.len() && b[i + 2].is_ascii_alphanumeric() {
                return None;
            }
            out.push(Tok::Pi);
            i += 2;
        } else {
            return None;
        }
    }
    Some(out)
}

/// `AngleParser.parseAngle` for the forms a gate line can carry (number, `a/b`, and the
/// `[sign] [n*] pi [*|/ n]` and `pi*n/m` shapes); anything else, and every error, is `None`
/// so the original reports it.
fn parse_angle(expr: &str) -> Option<f64> {
    angle_result(expr).ok()
}

/// `Err(true)`: a zero divisor; `Err(false)`: a form the original's patterns do not accept.
fn angle_result(expr: &str) -> Result<f64, bool> {
    let t = angle_tokens(expr).ok_or(false)?;
    let (neg, rest): (bool, &[Tok]) = match t.first() {
        Some(Tok::Sym('-')) => (true, &t[1..]),
        Some(Tok::Sym('+')) => (false, &t[1..]),
        _ => (false, &t[..]),
    };
    let sgn = |v: f64| if neg { -v } else { v };
    // The plain-number patterns glue the sign to the digits; only the pi ones allow a gap.
    let signed = rest.len() != t.len();
    let glued = !signed || !expr.trim_start()[1..].starts_with(|c: char| c.is_ascii_whitespace());
    match rest {
        [Tok::Num(n)] if glued => return Ok(sgn(*n)),
        [Tok::Num(n), Tok::Sym('/'), Tok::Num(d)] if glued && *d != 0.0 => {
            return Ok(sgn(*n) / d);
        }
        [Tok::Num(_), Tok::Sym('/'), Tok::Num(_)] if glued => return Err(true),
        _ => {}
    }
    // [n '*'] pi [ ('*' | '/') n [ '/' m ] ]
    let (coef, rest) = match rest {
        [Tok::Num(c), Tok::Sym('*'), r @ ..] => (Some(*c), r),
        _ => (None, rest),
    };
    let [Tok::Pi, tail @ ..] = rest else {
        return Err(false);
    };
    let mut result = sgn(JAVA_PI);
    if let Some(c) = coef {
        result *= c;
    }
    match tail {
        [] => {}
        [Tok::Sym('*'), Tok::Num(n)] => result *= n,
        [Tok::Sym('/'), Tok::Num(n)] if *n != 0.0 => result /= n,
        [Tok::Sym('*'), Tok::Num(n), Tok::Sym('/'), Tok::Num(m)] if *m != 0.0 => {
            result *= n;
            result /= m;
        }
        [Tok::Sym('/'), Tok::Num(_)] | [Tok::Sym('*'), Tok::Num(_), Tok::Sym('/'), Tok::Num(_)] => {
            return Err(true);
        }
        _ => return Err(false),
    }
    Ok(result)
}

/// Java `Math.round` (half up) as an integer-valued f64.
fn java_round(x: f64) -> f64 {
    (x + 0.5).floor()
}

/// `AngleParser.formatAngle`.
fn format_angle(angle: f64) -> String {
    format_angle_with(angle, JAVA_PI)
}

/// `format_angle` with a given value for pi (the standard gates use `f64::consts::PI`).
fn format_angle_with(angle: f64, pi: f64) -> String {
    let pm = angle / pi;
    if (pm - java_round(pm)).abs() < 1e-10 {
        let m = java_round(pm) as i64;
        return match m {
            0 => "0".into(),
            1 => "\u{3c0}".into(),
            -1 => "-\u{3c0}".into(),
            _ => format!("{m}\u{3c0}"),
        };
    }
    for denom in 2..=12 {
        let numerator = angle * f64::from(denom) / pi;
        if (numerator - java_round(numerator)).abs() < 1e-10 {
            let num = java_round(numerator) as i64;
            return match num {
                0 => "0".into(),
                1 => format!("\u{3c0}/{denom}"),
                -1 => format!("-\u{3c0}/{denom}"),
                _ => format!("{num}\u{3c0}/{denom}"),
            };
        }
    }
    let sign = if angle < 0.0 { "-" } else { "" };
    format!("{sign}{}", fmt_f(angle.abs(), 6))
}

/// `Rx(pi/4)`-style token: the label the original shows and the 2x2 matrix.
fn parametric(token: &str) -> Option<(String, Mat2, Vec<f64>)> {
    let open = token.find('(')?;
    let name = &token[..open];
    let expr = token[open + 1..].strip_suffix(')')?;
    if name.is_empty() || !name.bytes().all(|b| b.is_ascii_alphabetic()) {
        return None;
    }
    // An expression with parentheses goes through the original's general evaluator, and the
    // gate keeps the text as written for its label.
    let raw_label = expr.contains(['(', ')']);
    if raw_label
        && (expr.contains('@')
            || !expr
                .bytes()
                .all(|b| b.is_ascii_digit() || b" .+-*/()".contains(&b) || b.is_ascii_alphabetic()))
    {
        return None;
    }
    if expr.contains(')') && !raw_label {
        return None;
    }
    if expr.contains('@') && VQE_MODE.with(std::cell::Cell::get) {
        let ok = matches!(
            name.to_ascii_uppercase().as_str(),
            "PH" | "RPH" | "RX" | "RY" | "RZ"
        );
        // one parameter per gate: `@` alone or in an expression such as `2*@+0.5`
        if expr.matches('@').count() > 1 {
            set_fail(format!(
                "{}\n",
                paint(
                    RED,
                    &format!(
                        "Error: {name}({expr}) uses more than one '@': a gate takes one parameter"
                    )
                )
            ));
            return None;
        }
        let (bare, _) = vqe::split_knob_name(expr);
        let valid = bare == "@" || angle_with(&bare, 0.5).is_some();
        return (ok && valid).then(|| {
            let identity = [[C::ONE, C::ZERO], [C::ZERO, C::ONE]];
            (format!("{name}({expr})"), identity, Vec::new())
        });
    }
    let angle = if raw_label {
        let text: String = expr.chars().filter(|c| !c.is_whitespace()).collect();
        let chars: Vec<char> = text.chars().collect();
        let mut pos = 0;
        let v = ex_sum(&chars, &mut pos)?;
        // only what the original's evaluator reads: numbers, `pi`, `+ - * /`, cos, sin, sqrt
        let known = text
            .split(|c: char| !c.is_ascii_alphabetic())
            .all(|w| matches!(w, "" | "pi" | "cos" | "sin" | "sqrt"));
        if pos != chars.len() || !known || v.1.abs() > 1e-12 || !v.0.is_finite() {
            return None;
        }
        v.0
    } else {
        parse_angle(expr)?
    };
    let c = |re: f64, im: f64| C { re, im };
    let zero = C::ZERO;
    let (cos, sin) = (angle.cos(), angle.sin());
    let (hc, hs) = ((angle / 2.0).cos(), (angle / 2.0).sin());
    let m: Mat2 = match name.to_ascii_uppercase().as_str() {
        "PH" => [[c(cos, sin), zero], [zero, c(cos, sin)]],
        "RPH" => [[C::ONE, zero], [zero, c(cos, sin)]],
        "RX" => [[c(hc, 0.0), c(0.0, -hs)], [c(0.0, -hs), c(hc, 0.0)]],
        "RY" => [[c(hc, 0.0), c(-hs, 0.0)], [c(hs, 0.0), c(hc, 0.0)]],
        "RZ" => {
            let h = angle / 2.0;
            [
                [c((-h).cos(), (-h).sin()), zero],
                [zero, c(h.cos(), h.sin())],
            ]
        }
        _ => return None,
    };
    let label = if raw_label {
        format!("{name}({expr})")
    } else {
        format!("{name}({})", format_angle(angle))
    };
    Some((label, m, vec![angle]))
}

/// A standard gate from `gates` (`Sdg`, `ISWAP`, `U3(a,b,c)`, ...): its label, angles and
/// matrix. `Some(None)` is a line that names one but is wrong, with the error already set.
fn standard_gate(
    token: &str,
    targets: usize,
    line_no: usize,
) -> Option<Option<(String, Vec<f64>, gates::Std)>> {
    let error = |msg: String| {
        set_fail(format!("{}\n", paint(RED, &format!("Error: {msg}"))));
        Some(None)
    };
    let two_targets = |name: &str| {
        error(format!(
            "{name} on line {line_no} acts on two qubits: it needs exactly two targets"
        ))
    };
    if let Some((name, s)) = gates::fixed(token) {
        if matches!(s, gates::Std::Two(_)) && targets != 2 {
            return two_targets(name);
        }
        return Some(Some((name.to_string(), Vec::new(), s)));
    }
    let open = token.find('(')?;
    let (name, n) = gates::arity(&token[..open])?;
    let inner = token[open + 1..].strip_suffix(')')?;
    if inner.contains('@') {
        return error(format!(
            "{name}(..) on line {line_no} cannot take an '@' parameter: '@' needs Rx, Ry, Rz, Ph or RPh"
        ));
    }
    let args: Vec<&str> = inner.split(',').map(str::trim).collect();
    if args.len() != n {
        let s = if n == 1 { "" } else { "s" };
        return error(format!(
            "{name} on line {line_no} takes {n} angle{s}, not {}",
            args.len()
        ));
    }
    let mut angles = Vec::with_capacity(n);
    for a in &args {
        let Some(v) = std_angle(a) else {
            return error(format!(
                "Angle '{a}' of {name} on line {line_no} is not a number or an expression over pi"
            ));
        };
        angles.push(v);
    }
    let s = gates::parametric(name, &angles)?;
    if matches!(s, gates::Std::Two(_)) && targets != 2 {
        return two_targets(name);
    }
    let shown: Vec<String> = angles
        .iter()
        .map(|&a| format_angle_with(a, std::f64::consts::PI))
        .collect();
    Some(Some((format!("{name}({})", shown.join(",")), angles, s)))
}

/// An angle of a standard gate: numbers, `pi`, `+ - * /`, brackets, `sqrt`, `sin`, `cos`,
/// `exp`, evaluated in f64 with `pi` = `f64::consts::PI`.
fn std_angle(expr: &str) -> Option<f64> {
    let text: String = expr.chars().filter(|c| !c.is_whitespace()).collect();
    let known = text
        .split(|c: char| !c.is_ascii_alphabetic())
        .all(|w| matches!(w, "" | "pi" | "cos" | "sin" | "sqrt" | "exp"));
    if text.is_empty() || !known || text.contains("..") {
        return None;
    }
    let chars: Vec<char> = text.chars().collect();
    let mut pos = 0;
    let v = ex_sum(&chars, &mut pos)?;
    (pos == chars.len() && v.1.abs() <= 1e-12 && v.0.is_finite()).then_some(v.0)
}

fn is_ident(s: &str) -> bool {
    let mut chars = s.chars();
    chars
        .next()
        .is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
}

fn is_word(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

/// Java `replaceAll("\\bKEY\\b", value)` for an identifier `key` in ASCII text.
fn replace_word(text: &str, key: &str, value: &str) -> String {
    let (t, k) = (text.as_bytes(), key.as_bytes());
    let mut out = String::with_capacity(text.len());
    let mut i = 0;
    while i < t.len() {
        let starts = t[i..].starts_with(k)
            && (i == 0 || !is_word(t[i - 1]))
            && t.get(i + k.len()).is_none_or(|&c| !is_word(c));
        if starts {
            out.push_str(value);
            i += k.len();
        } else {
            out.push(char::from(t[i]));
            i += 1;
        }
    }
    out
}

fn strip_comment(raw: &str) -> &str {
    // a `#` inside the quoted name of `NOISE FROM "..."` is part of the name
    let from = if noise::is_import(raw.split('#').next().unwrap_or("")) {
        raw.match_indices('"').nth(1).map_or(0, |(i, _)| i + 1)
    } else {
        0
    };
    let end = raw[from..].find('#').map_or(raw.len(), |i| from + i);
    raw[..end].trim()
}

/// One gate line in the ported format (`GATE [controls] [targets]`) with its label and matrix.
/// The `)` that ends a gate's angle in `Name(expr) [c] [t]`: the first one followed by the
/// control list (the expression may hold parentheses, the lists may hold `range(..)`).
fn angle_close(line: &str, open: usize) -> Option<usize> {
    line.char_indices()
        .filter(|&(i, c)| i > open && c == ')')
        .map(|(i, _)| i)
        .find(|&i| line[i + 1..].trim_start().starts_with('['))
}

/// Words separated by whitespace, where a `[...]` list is one word even with spaces inside
/// (`[0, 2]`), as the original's `\\[.*?\\]` groups read it.
fn split_words(text: &str) -> Vec<&str> {
    let mut words = Vec::new();
    let mut start = None;
    let mut in_list = false;
    for (i, c) in text.char_indices() {
        if in_list {
            if c == ']' {
                in_list = false;
            }
            continue;
        }
        if c.is_whitespace() {
            if let Some(s) = start.take() {
                words.push(&text[s..i]);
            }
            continue;
        }
        if start.is_none() {
            start = Some(i);
        }
        if c == '[' {
            in_list = true;
        }
    }
    if let Some(s) = start {
        words.push(&text[s..]);
    }
    words
}

fn parse_gate_line(line: &str, line_no: usize) -> Option<Op> {
    let toks: Vec<&str> = split_words(line);
    if let [kw, list] = toks.as_slice()
        && kw.eq_ignore_ascii_case("MEASURE")
    {
        // As in the original, `MEASURE []` is a step that measures nothing and a repeated
        // qubit is measured again.
        let Some(targets) = parse_list(list) else {
            explain_bad_lists(&[list], line_no);
            return None;
        };
        return Some(Op {
            gate: "MEASUREMENT".into(),
            mat: None,
            measure: true,
            controls_raw: "[]".into(),
            targets_raw: (*list).to_string(),
            controls: vec![],
            targets,
            into: Vec::new(),
            line: line_no,
            info: None,
            big: None,
            cond: None,
            split: false,
            loop_id: None,
            loops: Vec::new(),
            params: Vec::new(),
            chip_step: 0,
        });
    }
    // `Name(expr) [c] [t]`: the expression may hold spaces, as the original's pattern allows.
    let split;
    let toks = if let Some(open) = line.find('(')
        && (line[..open].bytes().all(|b| b.is_ascii_alphabetic())
            || gates::arity(&line[..open]).is_some())
        && open > 0
        && let Some(close) = angle_close(line, open)
    {
        let mut v = vec![&line[..=close]];
        v.extend(split_words(&line[close + 1..]));
        split = v;
        &split
    } else {
        &toks
    };
    let [gate, ctl, tgt] = toks.as_slice() else {
        return None;
    };
    let controls = parse_list(ctl)?;
    let targets = parse_list(tgt)?;
    let mut big = None;
    let mut params = Vec::new();
    let (label, mat) = if matches!(
        *gate,
        "H" | "X" | "Y" | "Z" | "S" | "T" | "I" | "U" | "V" | "SWAP"
    ) {
        ((*gate).to_string(), None)
    } else if let Some(custom) = CUSTOM.with(|c| c.borrow().get(*gate).cloned()) {
        // `MATRIX:` gates: a 2x2 on one target, or a 2^k square across exactly k targets.
        let k = targets.len();
        if let Some(entry) = &custom.bad {
            set_fail(format!(
                "{}\n",
                paint(
                    RED,
                    &format!(
                        "Error: Matrix '{gate}' used on line {line_no} has an entry that is not a number or a supported expression: '{entry}'"
                    )
                )
            ));
            return None;
        }
        if custom.dim != 1 << k {
            // The original applies such a gate to some of its targets, or crashes; here it is
            // an error naming the mismatch.
            if custom.dim > 8 {
                return None;
            }
            let why = if matches!(custom.dim, 2 | 4 | 8) {
                let qubits = custom.dim.trailing_zeros();
                format!(
                    "Matrix '{gate}' is {d}x{d} and acts on {qubits} qubit(s), but line {line_no} gives it {k} target(s)",
                    d = custom.dim
                )
            } else {
                format!(
                    "Matrix '{gate}' on line {line_no} is not a 2x2, 4x4 or 8x8 square ({} elements)",
                    custom.elems.len()
                )
            };
            set_fail(format!("{}\n", paint(RED, &format!("Error: {why}"))));
            return None;
        }
        if k == 1 {
            let e = &custom.elems;
            ((*gate).to_string(), Some([[e[0], e[1]], [e[2], e[3]]]))
        } else {
            big = Some(std::rc::Rc::new(custom.elems.clone()));
            ((*gate).to_string(), None)
        }
    } else if let Some(std) = standard_gate(gate, targets.len(), line_no) {
        let (label, std_params, s) = std?;
        params = std_params;
        match s {
            gates::Std::One(m) => (label, Some(m)),
            gates::Std::Two(m) => {
                big = Some(std::rc::Rc::new(m));
                (label, None)
            }
        }
    } else if let Some((label, m, angle)) = parametric(gate) {
        params = angle;
        (label, Some(m))
    } else if is_unknown_gate_name(gate) {
        set_fail(format!(
            "{}\n{}\n",
            paint(
                RED,
                &format!("Error: Unknown gate '{gate}' on line {line_no}")
            ),
            info(one_list_hint(gate, "", ctl, tgt).as_deref().unwrap_or(
                "  Gates: H X Y Z S T SWAP, Rx/Ry/Rz/Ph/Rph(angle), P U U2 U3 SX SDG TDG ISWAP RXX RYY RZZ, CX CZ CH CCX CCZ CSWAP CRx/CRy/CRz(angle), or a MATRIX: definition"
            ))
        ));
        return None;
    } else {
        return None;
    };
    if label == "SWAP" && targets.len() != 2 {
        set_fail(format!(
            "{}\n",
            paint(
                RED,
                &format!("Error: SWAP on line {line_no} needs exactly two targets")
            )
        ));
        return None;
    }
    let mut all: Vec<usize> = controls.iter().chain(&targets).copied().collect();
    all.sort_unstable();
    if let Some(w) = all.windows(2).find(|w| w[0] == w[1]) {
        // the original builds a gate whose control is also its target
        set_fail(format!(
            "{}\n",
            paint(
                RED,
                &format!(
                    "Error: Gate on line {line_no} uses qubit {} more than once",
                    w[0]
                )
            )
        ));
        return None;
    }
    Some(Op {
        gate: label,
        mat,
        measure: false,
        controls_raw: (*ctl).to_string(),
        targets_raw: (*tgt).to_string(),
        controls,
        targets,
        into: Vec::new(),
        line: line_no,
        info: None,
        big,
        cond: None,
        split: false,
        loop_id: None,
        loops: Vec::new(),
        params,
        chip_step: 0,
    })
}

// ---- MATRIX definitions and ORACLE expansion ---------------------------------------------------

#[derive(Clone)]
struct Custom {
    dim: usize,
    elems: Vec<C>,
    /// The first entry that is not a number or an expression this port can evaluate; an error
    /// when the matrix is used.
    bad: Option<String>,
}

thread_local! {
    /// `MATRIX:` definitions of the circuit being parsed (collected before any gate line).
    static CUSTOM: std::cell::RefCell<std::collections::HashMap<String, Custom>> =
        std::cell::RefCell::new(std::collections::HashMap::new());
}

/// Names the original's math library already owns; a `MATRIX:` of one of these never takes
/// effect there, so such circuits stay on the original.
const RESERVED: [&str; 28] = [
    "pi",
    "sqrt2",
    "X",
    "Y",
    "Z",
    "H",
    "I",
    "U",
    "V",
    "S",
    "T",
    "SWAP",
    "DEBUGLEVEL",
    "DIGITS",
    "SIMPLE",
    "one",
    "exp",
    "sin",
    "cos",
    "sqrt",
    "norm",
    "Rx",
    "Ry",
    "Rz",
    "Ph",
    "RPh",
    "measure",
    "register",
];

fn plain_number(s: &str) -> Option<f64> {
    let (int, frac) = s.split_once('.').unwrap_or((s, ""));
    let digits = |p: &str| p.bytes().all(|b| b.is_ascii_digit());
    if int.is_empty() || !digits(int) || !digits(frac) || (s.contains('.') && frac.is_empty()) {
        return None;
    }
    s.parse::<f64>().ok()
}

/// One matrix element: `1`, `-0.5`, `i`, `-i`, `0.5i`, `0.5+0.5i`, `1-2i` (no spaces).
fn matrix_element(tok: &str) -> Option<C> {
    let (sign, body) = match tok.strip_prefix('-') {
        Some(rest) => (-1.0f64, rest),
        None => (1.0, tok.strip_prefix('+').unwrap_or(tok)),
    };
    let Some(body) = body.strip_suffix('i') else {
        return plain_number(body).map(|v| C {
            re: sign * v,
            im: 0.0,
        });
    };
    if body.is_empty() {
        return Some(C { re: 0.0, im: sign });
    }
    match body.find(['+', '-']) {
        None => plain_number(body).map(|v| C {
            re: 0.0,
            im: sign * v,
        }),
        Some(p) => {
            let im_sign = if body.as_bytes()[p] == b'-' {
                -1.0
            } else {
                1.0
            };
            let re = plain_number(&body[..p])?;
            let im = plain_number(&body[p + 1..])?;
            Some(C {
                re: sign * re,
                im: im_sign * im,
            })
        }
    }
}

/// Names whose `MATRIX:` definition the original never uses (the built-in gate wins).
const SHADOWED: [&str; 9] = ["X", "Y", "Z", "H", "S", "T", "SWAP", "pi", "sqrt2"];

thread_local! {
    /// The value `@` takes while an angle expression is evaluated (NaN outside of that, so a
    /// stray `theta` in a matrix entry never evaluates).
    static THETA: std::cell::Cell<f64> = const { std::cell::Cell::new(f64::NAN) };
}

/// A VQE gate's angle expression (`@`, `2*@+0.5`, `-@/2`, `pi*@`) at parameter value `theta`.
fn angle_with(expr: &str, theta: f64) -> Option<f64> {
    let text: String = expr
        .chars()
        .filter(|c| !c.is_whitespace())
        .map(|c| {
            if c == '@' {
                "theta".to_string()
            } else {
                c.to_string()
            }
        })
        .collect();
    THETA.with(|t| t.set(theta));
    let chars: Vec<char> = text.chars().collect();
    let mut pos = 0;
    let v = ex_sum(&chars, &mut pos);
    THETA.with(|t| t.set(f64::NAN));
    let v = v?;
    (pos == chars.len() && v.0.is_finite() && v.1.abs() < 1e-12).then_some(v.0)
}

/// A matrix entry written as an expression: numbers, `pi`, `sqrt2`, `i`, `+ - * / ^`,
/// parentheses and `sqrt`, `cos`, `sin`, `exp` of complex values. (The original's evaluator
/// fails on `sqrt2`, `exp` and any `i` inside an expression; here they evaluate.)
fn eval_entry(tok: &str) -> Option<C> {
    let t: Vec<char> = tok.chars().collect();
    let mut pos = 0;
    let v = ex_sum(&t, &mut pos)?;
    (pos == t.len() && v.0.is_finite() && v.1.is_finite()).then_some(C { re: v.0, im: v.1 })
}

type Cx = (f64, f64);

fn cx_mul(a: Cx, b: Cx) -> Cx {
    (a.0 * b.0 - a.1 * b.1, a.0 * b.1 + a.1 * b.0)
}

fn cx_div(a: Cx, b: Cx) -> Option<Cx> {
    let d = b.0 * b.0 + b.1 * b.1;
    (d != 0.0).then_some(((a.0 * b.0 + a.1 * b.1) / d, (a.1 * b.0 - a.0 * b.1) / d))
}

fn cx_exp(a: Cx) -> Cx {
    let m = a.0.exp();
    (m * a.1.cos(), m * a.1.sin())
}

fn cx_ln(a: Cx) -> Option<Cx> {
    let m = a.0.hypot(a.1);
    (m != 0.0).then(|| (m.ln(), a.1.atan2(a.0)))
}

fn ex_sum(t: &[char], pos: &mut usize) -> Option<Cx> {
    let mut v = ex_product(t, pos)?;
    while let Some(&op) = t.get(*pos) {
        if op != '+' && op != '-' {
            break;
        }
        *pos += 1;
        let r = ex_product(t, pos)?;
        v = if op == '+' {
            (v.0 + r.0, v.1 + r.1)
        } else {
            (v.0 - r.0, v.1 - r.1)
        };
    }
    Some(v)
}

fn ex_product(t: &[char], pos: &mut usize) -> Option<Cx> {
    let mut v = ex_unary(t, pos)?;
    while let Some(&op) = t.get(*pos) {
        if op != '*' && op != '/' {
            break;
        }
        *pos += 1;
        let r = ex_unary(t, pos)?;
        v = if op == '*' {
            cx_mul(v, r)
        } else {
            cx_div(v, r)?
        };
    }
    Some(v)
}

fn ex_unary(t: &[char], pos: &mut usize) -> Option<Cx> {
    match t.get(*pos)? {
        '-' => {
            *pos += 1;
            let v = ex_unary(t, pos)?;
            Some((-v.0, -v.1))
        }
        '+' => {
            *pos += 1;
            ex_unary(t, pos)
        }
        _ => ex_power(t, pos),
    }
}

fn ex_power(t: &[char], pos: &mut usize) -> Option<Cx> {
    let base = ex_atom(t, pos)?;
    if t.get(*pos) == Some(&'^') {
        *pos += 1;
        let exp = ex_unary(t, pos)?;
        if base == (0.0, 0.0) {
            return (exp.0 > 0.0).then_some((0.0, 0.0));
        }
        let l = cx_ln(base)?;
        return Some(cx_exp(cx_mul(exp, l)));
    }
    Some(base)
}

fn ex_atom(t: &[char], pos: &mut usize) -> Option<Cx> {
    let c = *t.get(*pos)?;
    if c == '(' {
        *pos += 1;
        let v = ex_sum(t, pos)?;
        (t.get(*pos) == Some(&')')).then(|| *pos += 1)?;
        return Some(v);
    }
    if c.is_ascii_digit() || c == '.' {
        let start = *pos;
        while t.get(*pos).is_some_and(|c| c.is_ascii_digit() || *c == '.') {
            *pos += 1;
        }
        let text: String = t[start..*pos].iter().collect();
        let v: f64 = text.parse().ok()?;
        // `0.5i`: an imaginary literal
        if t.get(*pos) == Some(&'i') && !t.get(*pos + 1).is_some_and(|c| c.is_alphanumeric()) {
            *pos += 1;
            return Some((0.0, v));
        }
        return Some((v, 0.0));
    }
    if c.is_ascii_alphabetic() {
        let start = *pos;
        while t.get(*pos).is_some_and(|c| c.is_ascii_alphanumeric()) {
            *pos += 1;
        }
        let word: String = t[start..*pos].iter().collect();
        match word.as_str() {
            "pi" => return Some((std::f64::consts::PI, 0.0)),
            "sqrt2" => return Some((std::f64::consts::SQRT_2, 0.0)),
            "i" => return Some((0.0, 1.0)),
            "theta" => return Some((THETA.with(std::cell::Cell::get), 0.0)),
            _ => {}
        }
        if t.get(*pos) != Some(&'(') {
            return None;
        }
        *pos += 1;
        let a = ex_sum(t, pos)?;
        (t.get(*pos) == Some(&')')).then(|| *pos += 1)?;
        return match word.as_str() {
            "sqrt" => {
                if a == (0.0, 0.0) {
                    return Some(a);
                }
                let l = cx_ln(a)?;
                Some(cx_exp((l.0 / 2.0, l.1 / 2.0)))
            }
            "exp" => Some(cx_exp(a)),
            // cos(z) = (e^{iz} + e^{-iz}) / 2, sin(z) = (e^{iz} - e^{-iz}) / 2i
            "cos" => {
                let p = cx_exp((-a.1, a.0));
                let m = cx_exp((a.1, -a.0));
                Some(((p.0 + m.0) / 2.0, (p.1 + m.1) / 2.0))
            }
            "sin" => {
                let p = cx_exp((-a.1, a.0));
                let m = cx_exp((a.1, -a.0));
                cx_div((p.0 - m.0, p.1 - m.1), (0.0, 2.0))
            }
            _ => None,
        };
    }
    None
}

/// `CliqParser.parseAllElements`: split the list on spaces and commas, joining the pieces of a
/// complex number written with spaces (`0.5 + 0.5i`).
fn matrix_tokens(body: &str) -> Vec<String> {
    let cleaned = body.replace(',', " ");
    let parts: Vec<&str> = cleaned.split_whitespace().collect();
    let mut out: Vec<String> = Vec::new();
    let mut cur = String::new();
    for (i, part) in parts.iter().enumerate() {
        if part.contains('i') {
            if cur.is_empty() {
                out.push((*part).to_string());
            } else {
                cur.push_str(part);
                out.push(std::mem::take(&mut cur));
            }
        } else if part.starts_with(['+', '-']) {
            if cur.is_empty() {
                out.push((*part).to_string());
            } else if parts.get(i + 1).is_some_and(|n| n.contains('i')) {
                cur.push_str(part);
            } else {
                out.push(std::mem::take(&mut cur));
                out.push((*part).to_string());
            }
        } else {
            if !cur.is_empty() {
                out.push(std::mem::take(&mut cur));
            }
            let next_is_imag = parts.get(i + 1).is_some_and(|n| {
                n.starts_with(['+', '-'])
                    && (n.contains('i') || parts.get(i + 2).is_some_and(|m| m.contains('i')))
            });
            if next_is_imag {
                cur.push_str(part);
            } else {
                out.push((*part).to_string());
            }
        }
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

/// What a `MATRIX:` line defines. `dim` is the side of the square the elements form (0 when
/// they form none); only 2, 4 and 8 can act on qubits, the rest is an error when used.
enum MatrixDef {
    /// Never takes effect (a built-in gate's name).
    Ignored,
    Matrix(String, Custom),
}

fn parse_matrix_def(line: &str, line_no: usize) -> Option<MatrixDef> {
    let rest = line.strip_prefix("MATRIX:")?;
    let (name, body) = rest.split_once('=')?;
    let name = name.trim();
    let body = body.trim().strip_prefix('[')?.strip_suffix(']')?;
    if body.contains(['[', ']']) || !is_ident(name) {
        return None;
    }
    if SHADOWED.contains(&name) {
        return Some(MatrixDef::Ignored);
    }
    if RESERVED.contains(&name) {
        set_fail(format!(
            "{}\n",
            paint(
                RED,
                &format!(
                    "Error: MATRIX name '{name}' on line {line_no} is taken by a built-in gate or constant"
                )
            )
        ));
        return None;
    }
    let tokens = matrix_tokens(body);
    if tokens.is_empty() {
        jar_error(&format!(
            "Syntax error in matrix definition on line {line_no}: Empty matrix"
        ));
        return None;
    }
    let mut bad = None;
    let elems: Vec<C> = tokens
        .iter()
        .map(|t| {
            matrix_element(t)
                .or_else(|| eval_entry(t))
                .unwrap_or_else(|| {
                    bad.get_or_insert_with(|| t.clone());
                    C { re: 0.0, im: 0.0 }
                })
        })
        .collect();
    let side = (0..=elems.len())
        .find(|d| d * d >= elems.len())
        .unwrap_or(0);
    let dim = if side > 1 && side * side == elems.len() {
        side
    } else {
        0
    };
    Some(MatrixDef::Matrix(
        name.to_string(),
        Custom { dim, elems, bad },
    ))
}

/// `int_list` that also accepts `[]` (as an empty list).
fn int_list(s: &str) -> Option<Vec<usize>> {
    let inner = s.strip_prefix('[')?.strip_suffix(']')?;
    if inner.contains(['[', ']']) || inner.trim().is_empty() {
        return None;
    }
    inner
        .split(',')
        .map(|p| {
            let p = p.trim();
            (!p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()) && p.len() <= 3)
                .then(|| p.parse().ok())
                .flatten()
        })
        .collect()
}

/// `ORACLE [inputs] [output] [marked]` (decimal or `b[...]` states) as the original's
/// parse-time Reed-Muller decomposition: multi-controlled `X` gates, all on this line.
/// The bracketed groups of an `ORACLE` line (`[..] [..] b[..]`), spaces inside them allowed.
fn oracle_groups(rest: &str) -> Option<Vec<&str>> {
    let mut groups = Vec::new();
    let mut s = rest.trim();
    while !s.is_empty() {
        let start = usize::from(s.starts_with('b'));
        if !s[start..].starts_with('[') {
            return None;
        }
        let close = s.find(']')?;
        groups.push(&s[..=close]);
        s = s[close + 1..].trim_start();
    }
    Some(groups)
}

/// The marked states of an `ORACLE` as `parseMarkedStates` reads them: `[1,2]`, `b[01,10]`
/// or one `range(n)` / `range(a,b)` (three arguments mark nothing there).
fn oracle_states(marked: &str, line_no: usize) -> Option<Vec<usize>> {
    if let Some(b) = marked.strip_prefix('b') {
        let inner = b.strip_prefix('[')?.strip_suffix(']')?;
        let mut states = Vec::new();
        for p in inner.split(',').map(str::trim).filter(|p| !p.is_empty()) {
            if !p.bytes().all(|b| b == b'0' || b == b'1') {
                jar_error(&format!(
                    "Error parsing ORACLE on line {line_no}: Invalid binary string in marked states: '{p}'. Only 0s and 1s are allowed."
                ));
                return None;
            }
            if p.len() > 16 {
                return None;
            }
            states.push(usize::from_str_radix(p, 2).ok()?);
        }
        return Some(states);
    }
    let inner = marked.strip_prefix('[')?.strip_suffix(']')?.trim();
    if inner.is_empty() {
        return Some(Vec::new());
    }
    if let Some(args) = inner
        .strip_prefix("range(")
        .and_then(|r| r.strip_suffix(')'))
    {
        let mut nums: Vec<usize> = Vec::new();
        for a in args.split(',').map(str::trim) {
            if a.is_empty() || !a.bytes().all(|b| b.is_ascii_digit()) || a.len() > max_digits() {
                jar_error(&format!(
                    "Error parsing ORACLE on line {line_no}: Invalid range format in marked states: {inner}"
                ));
                return None;
            }
            nums.push(a.parse().ok()?);
        }
        return match nums.as_slice() {
            [n] => Some((0..*n).collect()),
            [a, b] => Some((*a..*b).collect()),
            [_, _, _] => Some(Vec::new()),
            _ => None,
        };
    }
    for item in inner.split(',').map(str::trim) {
        if item.is_empty() || !item.bytes().all(|b| b.is_ascii_digit()) {
            jar_error(&format!(
                "Error parsing ORACLE on line {line_no}: Invalid state index in marked states: {item}"
            ));
            return None;
        }
    }
    int_list(marked)
}

/// `oracle [..]` in any case but the original's: the original ignores the line.
fn lowercase_oracle(line: &str) -> bool {
    line.len() > 6
        && line.is_char_boundary(6)
        && line[..6].eq_ignore_ascii_case("oracle")
        && !line.starts_with("ORACLE")
        && line[6..].starts_with(|c: char| c.is_ascii_whitespace())
}

fn expand_oracle(line: &str, line_no: usize) -> Option<Vec<Op>> {
    let rest = line.strip_prefix("ORACLE")?;
    if !rest.starts_with(|c: char| c.is_ascii_whitespace()) {
        return None;
    }
    let groups = oracle_groups(rest)?;
    let oracle_error = |why: &str| {
        set_fail(format!(
            "{}\n",
            paint(RED, &format!("Error: ORACLE on line {line_no} {why}"))
        ));
    };
    let [inputs, output, marked] = groups.as_slice() else {
        if groups.len() < 3 {
            oracle_error("needs three lists: [inputs] [output] [marked states]");
        } else {
            oracle_error("takes exactly three lists: [inputs] [output] [marked states]");
        }
        return None;
    };
    // qubit lists as a gate takes them: numbers or one `range(..)`
    let qubits = |list: &str| {
        let q = parse_list(list);
        if q.is_none() {
            oracle_error(&format!("has an invalid qubit list {list}"));
        }
        q
    };
    let inputs = qubits(inputs)?;
    let output = qubits(output)?;
    let n = inputs.len();
    if n == 0 {
        oracle_error("needs at least one input qubit");
        return None;
    }
    let [out] = output.as_slice() else {
        oracle_error("needs exactly one output qubit");
        return None;
    };
    if inputs.contains(out) {
        oracle_error(&format!("uses qubit {out} as both an input and the output"));
        return None;
    }
    if n > 16 {
        return None;
    }
    let states: Vec<usize> = oracle_states(marked, line_no)?;
    let size = 1usize << n;
    let mut coef = vec![0u8; size];
    for s in states {
        if s < size {
            coef[s] = 1;
        }
    }
    for step in 0..n {
        let block = 1usize << step;
        for base in (0..size).step_by(block << 1) {
            for i in 0..block {
                coef[base + i + block] ^= coef[base + i];
            }
        }
    }
    let mut ops = Vec::new();
    let mut negate = false;
    for (term, &c) in coef.iter().enumerate() {
        if c & 1 == 0 {
            continue;
        }
        if term == 0 {
            negate = true;
            continue;
        }
        let controls: Vec<usize> = (0..n)
            .filter(|j| term >> (n - 1 - j) & 1 == 1)
            .map(|j| inputs[j])
            .collect();
        ops.push(oracle_x(&controls, *out, line_no)?);
    }
    if negate {
        ops.push(oracle_x(&[], *out, line_no)?);
    }
    Some(ops)
}

fn oracle_x(controls: &[usize], target: usize, line: usize) -> Option<Op> {
    let mut all: Vec<usize> = controls.to_vec();
    all.push(target);
    all.sort_unstable();
    if all.windows(2).any(|w| w[0] == w[1]) {
        return None;
    }
    let list = |v: &[usize]| {
        format!(
            "[{}]",
            v.iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join(",")
        )
    };
    Some(Op {
        gate: "X".into(),
        mat: None,
        measure: false,
        controls_raw: list(controls),
        targets_raw: list(&[target]),
        controls: controls.to_vec(),
        targets: vec![target],
        into: Vec::new(),
        line,
        info: None,
        big: None,
        cond: None,
        split: false,
        loop_id: None,
        loops: Vec::new(),
        params: Vec::new(),
        chip_step: 0,
    })
}

/// `DEFINE KEY = <digits>`: the key and value, or `None` for any other DEFINE form.
/// `DEFINE name = value` or `DEFINE "key" = value`: any value text, as in the original (which
/// substitutes it into later lines word by word).
fn parse_define(line: &str) -> Option<(String, String)> {
    let rest = line.strip_prefix("DEFINE")?;
    if !rest.starts_with(|c: char| c.is_ascii_whitespace()) {
        return None;
    }
    let rest = rest.trim_start();
    let (key, value) = if let Some(quoted) = rest.strip_prefix('"') {
        let close = quoted.find('"')?;
        let key = &quoted[..close];
        let value = quoted[close + 1..].trim_start().strip_prefix('=')?;
        if key.is_empty() {
            return None;
        }
        (key, value)
    } else {
        let (key, value) = rest.split_once('=')?;
        let key = key.trim_end();
        if !is_ident(key) {
            return None;
        }
        (key, value)
    };
    let value = value.trim();
    if value.is_empty() {
        return None;
    }
    Some((key.to_string(), value.to_string()))
}

/// Java `Double.parseDouble` on the forms the original's DEFINE arithmetic meets, with the
/// message of the `NumberFormatException` it throws.
fn java_parse_double(s: &str) -> Result<f64, String> {
    let t = s.trim();
    if t.is_empty() {
        return Err("empty String".into());
    }
    let ok = t
        .bytes()
        .all(|b| b.is_ascii_digit() || b"+-.eE".contains(&b));
    match t.parse::<f64>() {
        Ok(v) if ok => Ok(v),
        _ => Err(format!("For input string: \"{t}\"")),
    }
}

/// `evaluateSimpleArithmetic`: `a+b` (split at the first `+`) or `a-b` (at the last `-`).
fn java_simple_arithmetic(expr: &str) -> Result<f64, String> {
    let e = expr.trim();
    if let Some((l, r)) = e.split_once('+') {
        return Ok(java_parse_double(l)? + java_parse_double(r)?);
    }
    if e.contains('-')
        && !e.starts_with('-')
        && let Some(minus) = e.rfind('-')
        && minus > 0
    {
        return Ok(java_parse_double(&e[..minus])? - java_parse_double(&e[minus + 1..])?);
    }
    java_parse_double(e)
}

/// `evaluateArithmeticWithRange`: `range(n)±m` stays a range; anything else is simple
/// arithmetic truncated to an int.
fn java_arithmetic_with_range(expr: &str) -> Result<String, String> {
    let e = expr.trim();
    if let Some(body) = e.strip_prefix("range(")
        && let Some(close) = body.find(')')
        && let Ok(n) = body[..close].parse::<i64>()
        && body[..close].bytes().all(|b| b.is_ascii_digit())
    {
        let tail = body[close + 1..].trim_start();
        if let Some(op) = tail.chars().next().filter(|c| *c == '+' || *c == '-') {
            let num = tail[1..].trim();
            if !num.is_empty() && num.bytes().all(|b| b.is_ascii_digit()) {
                let m: i64 = num.parse().map_err(|_| "overflow".to_string())?;
                let r = if op == '+' { n + m } else { n - m };
                if r < 0 {
                    return Err(format!("Range result cannot be negative: {r}"));
                }
                return Ok(format!("range({r})"));
            }
        }
    }
    let v = java_simple_arithmetic(e)?;
    Ok(format!("{}", v as i32))
}

/// `NAME [ args ]` (the macro invocation shape): name and the text between the brackets.
fn split_invocation(line: &str) -> Option<(&str, &str)> {
    let open = line.find('[')?;
    let name = line[..open].trim_end();
    let inner_and_rest = &line[open + 1..];
    let close = inner_and_rest.find(']')?;
    if !inner_and_rest[close + 1..].trim().is_empty() || !is_ident(name) {
        return None;
    }
    Some((name, inner_and_rest[..close].trim()))
}

/// A line of code without its comment, and the line of the user's file it stands on. Loops,
/// blocks and macros keep their bodies as such lines, so every step and message names the line
/// it was written on (ADR-066).
#[derive(Clone)]
struct Line {
    no: usize,
    text: String,
}

/// The lines of code of a circuit's text, empty lines and comments left out.
struct Lines<'a> {
    rest: std::iter::Enumerate<std::str::Split<'a, char>>,
    /// The line of the user's file each line of the text came from, when the text was converted
    /// from OpenQASM; empty when the text is the file itself.
    origin: &'a [usize],
}

impl<'a> Lines<'a> {
    fn new(src: &'a str, origin: &'a [usize]) -> Self {
        Lines {
            rest: src.split('\n').enumerate(),
            origin,
        }
    }
}

impl Iterator for Lines<'_> {
    type Item = Line;

    fn next(&mut self) -> Option<Line> {
        self.rest.find_map(|(k, raw)| {
            let text = strip_comment(raw);
            (!text.is_empty()).then(|| Line {
                no: own_line(self.origin, k + 1),
                text: limits::visible(text).into_owned(),
            })
        })
    }
}

/// Notes the line being read, for a load failure that has no message of its own.
fn reading(line: &Line) {
    READING.with(|r| {
        let mut r = r.borrow_mut();
        r.0 = line.no;
        r.1.clone_from(&line.text);
    });
}

/// The line of the user's file that line `n` of the text came from.
fn own_line(origin: &[usize], n: usize) -> usize {
    origin.get(n - 1).copied().unwrap_or(n)
}

struct Macro {
    name: String,
    params: Vec<String>,
    body: Vec<Line>,
}

/// `MACRO NAME[P, Q]:` header: name and parameters.
fn parse_macro_header(line: &str) -> Option<(String, Vec<String>)> {
    let rest = line.strip_prefix("MACRO")?;
    if !rest.starts_with(|c: char| c.is_ascii_whitespace()) {
        return None;
    }
    let rest = rest.trim_start();
    let open = rest.find('[')?;
    let name = rest[..open].trim_end();
    let after = &rest[open + 1..];
    let close = after.find(']')?;
    let tail = after[close + 1..].trim();
    if !is_ident(name) || tail != ":" {
        return None;
    }
    let args = after[..close].trim();
    let mut params = Vec::new();
    if !args.is_empty() {
        for p in args.split(',') {
            let p = p.trim();
            if !is_ident(p) {
                return None;
            }
            params.push(p.to_string());
        }
    }
    Some((name.to_string(), params))
}

/// Java's `evaluateArithmeticInBrackets`: `[a+b]` / `[a-b]` collapse to one integer. Other
/// operators are left alone (the line then fails to parse and the original handles it).
/// `None` when the operands are numbers Java would evaluate in ways not reproduced here.
fn eval_brackets(line: &str) -> Option<String> {
    let mut out = String::new();
    let mut rest = line;
    while let Some(open) = rest.find('[') {
        let Some(close_rel) = rest[open + 1..].find(']') else {
            break;
        };
        let inner = &rest[open + 1..open + 1 + close_rel];
        out.push_str(&rest[..open]);
        if inner.contains(['+', '-', '*', '/', '%', '(']) {
            match simple_arith(inner.trim())? {
                Some(v) => out.push_str(&format!("[{v}]")),
                None => out.push_str(&format!("[{inner}]")),
            }
        } else {
            out.push_str(&format!("[{inner}]"));
        }
        rest = &rest[open + 1 + close_rel + 1..];
    }
    out.push_str(rest);
    Some(out)
}

/// Integer arithmetic in an index expression: `+ - * / %`, parentheses, unary minus.
/// `Some(Some(v))`: evaluated; `Some(None)`: not arithmetic, the text stays; `None`: unsure
/// (decimals, exponents, a zero divisor), fall back.
fn simple_arith(expr: &str) -> Option<Option<i64>> {
    let t = expr.trim();
    if t.is_empty() {
        return Some(None);
    }
    let arithmetic_chars = |c: char| c.is_ascii_digit() || " +-*/%().".contains(c);
    if !t.chars().all(arithmetic_chars) {
        // names or words: the text stays (decimals with exponents are unsure)
        let numeric_like = t
            .bytes()
            .all(|b| b.is_ascii_digit() || b"+-.eE ".contains(&b));
        return if numeric_like { None } else { Some(None) };
    }
    if t.contains('.') {
        return None;
    }
    let toks: Vec<char> = t.chars().filter(|c| !c.is_whitespace()).collect();
    let mut pos = 0;
    let v = arith_sum(&toks, &mut pos)?;
    (pos == toks.len()).then_some(Some(v))
}

fn arith_sum(t: &[char], pos: &mut usize) -> Option<i64> {
    let mut v = arith_product(t, pos)?;
    while let Some(&op) = t.get(*pos) {
        if op != '+' && op != '-' {
            break;
        }
        *pos += 1;
        let r = arith_product(t, pos)?;
        v = if op == '+' {
            v.checked_add(r)?
        } else {
            v.checked_sub(r)?
        };
    }
    Some(v)
}

fn arith_product(t: &[char], pos: &mut usize) -> Option<i64> {
    let mut v = arith_atom(t, pos)?;
    while let Some(&op) = t.get(*pos) {
        if !matches!(op, '*' | '/' | '%') {
            break;
        }
        *pos += 1;
        let r = arith_atom(t, pos)?;
        v = match op {
            '*' => v.checked_mul(r)?,
            '/' => v.checked_div(r)?,
            _ => v.checked_rem(r)?,
        };
    }
    Some(v)
}

fn arith_atom(t: &[char], pos: &mut usize) -> Option<i64> {
    match t.get(*pos)? {
        '-' => {
            *pos += 1;
            arith_atom(t, pos)?.checked_neg()
        }
        '(' => {
            *pos += 1;
            let v = arith_sum(t, pos)?;
            (t.get(*pos) == Some(&')')).then(|| *pos += 1)?;
            Some(v)
        }
        c if c.is_ascii_digit() => {
            let start = *pos;
            while t.get(*pos).is_some_and(char::is_ascii_digit) {
                *pos += 1;
            }
            let digits: String = t[start..*pos].iter().collect();
            (digits.len() < 10).then(|| digits.parse().ok()).flatten()
        }
        _ => None,
    }
}

/// `for [n]:` (variable `None`) or `for v [spec]:`: variable and the text between the brackets.
fn parse_for_header(line: &str) -> Option<(Option<String>, String)> {
    let rest = line.strip_prefix("for")?;
    let t = rest.trim_start();
    let (var, bracketed) = if t.starts_with('[') {
        (None, t)
    } else {
        if !rest.starts_with(|c: char| c.is_ascii_whitespace()) {
            return None;
        }
        let end = t
            .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
            .unwrap_or(t.len());
        let name = &t[..end];
        if !is_ident(name) {
            return None;
        }
        (Some(name.to_string()), t[end..].trim_start())
    };
    let inner_and_rest = bracketed.strip_prefix('[')?;
    let close = inner_and_rest.find(']')?;
    let spec = inner_and_rest[..close].trim();
    if spec.is_empty() || inner_and_rest[close + 1..].trim() != ":" {
        return None;
    }
    Some((var, spec.to_string()))
}

/// Java's `parseIterableValues` for plain integers: `range(..)`, a comma list, or one value.
fn parse_iterable(spec: &str) -> Option<Vec<String>> {
    let int = |t: &str| -> Option<i32> {
        match simple_arith(t.trim())? {
            Some(v) => i32::try_from(v).ok(),
            None => None,
        }
    };
    let mut values = Vec::new();
    if let Some(inner) = spec
        .strip_prefix("range(")
        .and_then(|s| s.strip_suffix(')'))
    {
        let parts: Vec<&str> = inner.split(',').collect();
        let (start, end, step) = match parts.as_slice() {
            [e] => (0, int(e)?, 1),
            [a, b] => (int(a)?, int(b)?, 1),
            [a, b, c] => (int(a)?, int(b)?, int(c)?),
            _ => return None,
        };
        if step == 0 {
            return None;
        }
        let mut v = i64::from(start);
        while (step > 0 && v < i64::from(end)) || (step < 0 && v > i64::from(end)) {
            values.push(v.to_string());
            v += i64::from(step);
            if values.len() > 10_000 {
                return None;
            }
        }
        return Some(values);
    }
    let items: Vec<&str> = if spec.contains(',') {
        spec.split(',')
            .map(str::trim)
            .filter(|p| !p.is_empty())
            .collect()
    } else {
        vec![spec]
    };
    for it in items {
        if it.is_empty() || !it.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        values.push(it.to_string());
    }
    Some(values)
}

fn is_end(line: &str) -> bool {
    line.eq_ignore_ascii_case("end") || line.eq_ignore_ascii_case("endfor")
}

/// Blocks the loop port leaves to the original.
fn unsupported_in_loop(line: &str) -> bool {
    let first = line
        .split(|c: char| !c.is_ascii_alphanumeric() && c != '_')
        .next();
    matches!(
        first.map(str::to_ascii_lowercase).as_deref(),
        Some("if" | "while" | "with" | "macro" | "define" | "noise" | "matrix")
    )
}

struct Scope<'a> {
    defines: &'a [(String, String)],
    macros: &'a std::collections::HashMap<String, Macro>,
}

impl Scope<'_> {
    /// `applyDefinitions`: up to ten passes of DEFINE arithmetic (`NAME+1`, `NAME[-1]`),
    /// substitution and bracket arithmetic, until the line stops changing.
    fn apply(&self, text: &str) -> Option<String> {
        let line = READING.with(|r| r.borrow().0);
        check_depth(text, line)?;
        if self.defines.is_empty() {
            return eval_brackets(text);
        }
        let mut current = text.to_string();
        let mut passes = 0;
        loop {
            let before = current.clone();
            current = self.arithmetic_on_names(&current);
            for (k, v) in self.defines {
                current = if is_ident(k) {
                    replace_word(&current, k, v)
                } else {
                    current.replace(k.as_str(), v)
                };
            }
            check_depth(&current, line)?;
            current = eval_brackets(&current)?;
            passes += 1;
            if current == before {
                break;
            }
            if passes == 10 {
                PARSE_WARNINGS.with(|w| {
                    let _ = writeln!(
                        w.borrow_mut(),
                        "Warning: Definition expansion reached maximum iterations (10) for line: {text}"
                    );
                });
                break;
            }
        }
        Some(current)
    }

    fn value(&self, name: &str) -> Option<&str> {
        self.defines
            .iter()
            .find(|(k, _)| k == name)
            .map(|(_, v)| v.as_str())
    }

    /// `applyArithmeticOnIdentifiers`: `NAME[i]` picks from a `range(..)` value, and
    /// `NAME+n` / `NAME-n` is evaluated with the name's value; a failure keeps the text and
    /// warns once.
    fn arithmetic_on_names(&self, line: &str) -> String {
        let mut warned: Vec<String> = Vec::new();
        let mut warn = |key: String, msg: String| {
            if !warned.contains(&key) {
                PARSE_WARNINGS.with(|w| {
                    let _ = writeln!(w.borrow_mut(), "{msg}");
                });
                warned.push(key);
            }
        };
        // NAME[index]
        let b = line.as_bytes();
        let mut out = String::new();
        let mut i = 0;
        while i < b.len() {
            let at_word_start = is_word(b[i]) && (i == 0 || !is_word(b[i - 1]));
            if at_word_start && (b[i].is_ascii_alphabetic() || b[i] == b'_') {
                let mut j = i;
                while j < b.len() && is_word(b[j]) {
                    j += 1;
                }
                let name = &line[i..j];
                if b.get(j) == Some(&b'[')
                    && let Some(close) = line[j + 1..].find(']')
                    && close > 0
                    && let Some(value) = self.value(name)
                {
                    let index = line[j + 1..j + 1 + close].trim();
                    match self.index_from_range(value, index) {
                        Ok(v) => out.push_str(&v),
                        Err(e) => {
                            warn(
                                format!("{name}[{index}]"),
                                format!(
                                    "Warning: Could not extract index '{index}' from '{name}' with value '{value}': {e}"
                                ),
                            );
                            out.push_str(&line[i..j + 2 + close]);
                        }
                    }
                    i = j + 2 + close;
                    continue;
                }
                out.push_str(name);
                i = j;
                continue;
            }
            let c = line[i..].chars().next().unwrap_or(' ');
            out.push(c);
            i += c.len_utf8();
        }
        // NAME + n, NAME - n (`\b` around both ends)
        let line = out;
        let b = line.as_bytes();
        let mut out = String::new();
        let mut i = 0;
        while i < b.len() {
            let at_word_start = is_word(b[i]) && (i == 0 || !is_word(b[i - 1]));
            if at_word_start && (b[i].is_ascii_alphabetic() || b[i] == b'_') {
                let mut j = i;
                while j < b.len() && is_word(b[j]) {
                    j += 1;
                }
                let name = &line[i..j];
                let mut k = j;
                while k < b.len() && b[k].is_ascii_whitespace() {
                    k += 1;
                }
                let op = b.get(k).copied().filter(|c| *c == b'+' || *c == b'-');
                if let Some(op) = op {
                    let mut m = k + 1;
                    while m < b.len() && b[m].is_ascii_whitespace() {
                        m += 1;
                    }
                    let mut e = m;
                    while e < b.len() && b[e].is_ascii_digit() {
                        e += 1;
                    }
                    let bounded = e > m && b.get(e).is_none_or(|c| !is_word(*c));
                    if bounded && let Some(value) = self.value(name) {
                        let number = &line[m..e];
                        let op = char::from(op);
                        match java_arithmetic_with_range(&format!("{value}{op}{number}")) {
                            Ok(v) => out.push_str(&v),
                            Err(err) => {
                                warn(
                                    format!("{name}{op}{number}"),
                                    format!(
                                        "Warning: Could not evaluate arithmetic expression '{name}{op}{number}' with value '{value}': {err}"
                                    ),
                                );
                                out.push_str(&line[i..e]);
                            }
                        }
                        i = e;
                        continue;
                    }
                }
                out.push_str(name);
                i = j;
                continue;
            }
            let c = line[i..].chars().next().unwrap_or(' ');
            out.push(c);
            i += c.len_utf8();
        }
        out
    }

    /// `extractIndexFromRange`: element `index` (`-1`/`end` = last, negative from the end) of
    /// a `range(n)` or `range(a, b)` value, after the value's own names are substituted.
    fn index_from_range(&self, value: &str, index: &str) -> Result<String, String> {
        let mut resolved = value.to_string();
        for _ in 0..10 {
            let before = resolved.clone();
            for (k, v) in self.defines {
                resolved = if is_ident(k) {
                    replace_word(&resolved, k, v)
                } else {
                    resolved.replace(k.as_str(), v)
                };
            }
            if resolved == before {
                break;
            }
        }
        let resolved = simplify_range_args(&resolved);
        let size_and_start = resolved
            .strip_prefix("range(")
            .and_then(|r| r.strip_suffix(')'))
            .and_then(|inner| {
                let parts: Vec<&str> = inner.split(',').map(str::trim).collect();
                let num = |s: &str| {
                    (!s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()))
                        .then(|| s.parse::<i64>().ok())
                        .flatten()
                };
                match parts.as_slice() {
                    [n] if !inner.contains(char::is_whitespace) => Some((num(n)?, 0, None)),
                    [a, e] => {
                        let (a, e) = (num(a)?, num(e)?);
                        Some((e - a, a, Some(e)))
                    }
                    _ => None,
                }
            });
        let Some((size, start, end)) = size_and_start else {
            return Err(format!("Not a range expression: {value}"));
        };
        let idx = index.trim().to_lowercase();
        let picked = if idx == "-1" || idx == "end" {
            size - 1
        } else {
            match idx.parse::<i64>() {
                Ok(v) if v < 0 => size + v,
                Ok(v) => v,
                Err(_) => return Err(format!("Invalid index format: {idx}")),
            }
        };
        if picked < 0 || picked >= size {
            return Err(match end {
                Some(e) => format!("Index {picked} out of bounds for range({start}, {e})"),
                None => format!("Index {picked} out of bounds for range({size})"),
            });
        }
        Ok((start + picked).to_string())
    }
}

/// `simplifyRangeArgsToInts`: the arguments of each `range(..)` evaluated to integers where
/// they are simple arithmetic.
fn simplify_range_args(text: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(at) = rest.find("range(") {
        let after = &rest[at + 6..];
        let Some(close) = after.find(')') else {
            break;
        };
        out.push_str(&rest[..at]);
        let inside = after[..close].trim();
        let eval = |p: &str| -> String {
            let p = p.trim();
            if let Ok(v) = p.parse::<i32>() {
                return v.to_string();
            }
            match java_simple_arithmetic(p) {
                Ok(v) if (v - v.round()).abs() < 1e-9 => (v.round() as i32).to_string(),
                _ => p.to_string(),
            }
        };
        let args: Vec<String> = if inside.is_empty() {
            vec![String::new()]
        } else {
            inside.split(',').take(3).map(eval).collect()
        };
        out.push_str(&format!("range({})", args.join(",")));
        rest = &after[close + 1..];
    }
    out.push_str(rest);
    out
}

/// Collect a block body up to its matching `end`/`endfor` (nested `for`s counted).
fn collect_for_body(
    scope: &Scope,
    lines: &mut dyn Iterator<Item = Line>,
    locals: &[(String, String)],
) -> Option<Vec<Line>> {
    let mut body = Vec::new();
    let mut depth = 0;
    loop {
        let Some(line) = lines.next() else {
            EOF_HIT.with(|e| e.set(true));
            return None;
        };
        reading(&line);
        let raw = line.text.trim();
        let mut text = raw.to_string();
        for (k, v) in locals {
            text = replace_word(&text, k, v);
        }
        let processed = scope.apply(&text)?;
        if unsupported_in_loop(&processed)
            && parse_block_header(processed.trim()).is_none()
            && parse_with_header(raw).is_none()
        {
            return None;
        }
        if parse_for_header(raw).is_some()
            || parse_block_header(processed.trim()).is_some()
            || parse_with_header(raw).is_some()
        {
            depth += 1;
        } else if close_kind(processed.trim()).is_some() {
            if depth == 0 {
                // only the loop's own `end`/`endfor` closes it
                if is_end(processed.trim()) {
                    return Some(body);
                }
            } else {
                depth -= 1;
            }
        }
        body.push(line);
    }
}

/// Expand one `for` into info lines and gate ops, as the original's `expandLoopBodyWithLocals`.
fn expand_for(
    scope: &Scope,
    header: &Line,
    var: Option<&str>,
    spec: &str,
    body: &[Line],
    locals: &[(String, String)],
    ops: &mut Vec<Op>,
) -> Option<()> {
    reading(header);
    let header_line = header.no;
    let _nest = Nest::enter(header_line)?;
    // `for i [n]:` counts like `for [n]:` (0 to n-1); the original ran it once with i = n
    let counted = var.is_none() || (!spec.is_empty() && spec.bytes().all(|b| b.is_ascii_digit()));
    let values: Vec<String> = match var.filter(|_| !counted) {
        None => {
            // `Integer.parseInt`: a count of zero or below runs the body never
            let Ok(n) = spec.parse::<i32>() else {
                jar_error(&format!(
                    "Invalid iteration count '{spec}' in for loop at line {header_line}"
                ));
                return None;
            };
            if n > 99_999 {
                set_fail(format!(
                    "{}\n",
                    paint(
                        RED,
                        &format!(
                            "Error: for loop at line {header_line} repeats {n} times; at most 99999 are supported"
                        )
                    )
                ));
                return None;
            }
            (0..n.max(0)).map(|k| k.to_string()).collect()
        }
        Some(_) => parse_iterable(spec)?,
    };
    let id = next_loop_id();
    LOOP_STACK.with(|s| s.borrow_mut().push(id));
    let done = expand_iterations(scope, header, var, &values, body, locals, id, ops);
    LOOP_STACK.with(|s| s.borrow_mut().pop());
    done
}

/// The iterations of one `for` (loop `id`), each op tagged with its iteration so that
/// `break`/`continue` can find where the iteration and the loop end.
#[allow(clippy::too_many_arguments)]
fn expand_iterations(
    scope: &Scope,
    header: &Line,
    var: Option<&str>,
    values: &[String],
    body: &[Line],
    locals: &[(String, String)],
    id: u32,
    ops: &mut Vec<Op>,
) -> Option<()> {
    let total = values.len();
    for (idx, value) in values.iter().enumerate() {
        let first = ops.len();
        let message = match var {
            None => format!("[for] iteration {}/{total}", idx + 1),
            Some(v) => format!("[for] {v}={value} (iteration {}/{total})", idx + 1),
        };
        ops.push(Op {
            gate: "INFO".into(),
            mat: None,
            measure: false,
            controls_raw: "[]".into(),
            targets_raw: "[]".into(),
            controls: vec![],
            targets: vec![],
            into: Vec::new(),
            line: header.no,
            info: Some(message),
            big: None,
            cond: None,
            split: false,
            loop_id: None,
            loops: Vec::new(),
            params: Vec::new(),
            chip_step: 0,
        });
        let mut scoped = locals.to_vec();
        if let Some(v) = var {
            match scoped.iter_mut().find(|(k, _)| k == v) {
                Some(slot) => slot.1.clone_from(value),
                None => scoped.push((v.to_string(), value.clone())),
            }
        }
        let outer = ALLOW_BLOCKS.with(|a| a.replace(true));
        let done = expand_body(scope, body, &scoped, ops);
        ALLOW_BLOCKS.with(|a| a.set(outer));
        done?;
        let iteration = u32::try_from(idx).ok()?;
        for op in &mut ops[first..] {
            op.loops.push((id, iteration));
        }
        if ops.len() > 200_000 {
            reading(header);
            return None;
        }
    }
    Some(())
}

thread_local! {
    /// Set when a block collector ran out of lines (a missing `end`).
    static EOF_HIT: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// `if`/`while` blocks may appear in the body being expanded (a `for` or macro body).
    static ALLOW_BLOCKS: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

thread_local! {
    /// Ids of the loops (`for`, `while`) whose bodies are being read, innermost last: the loop a
    /// `break`/`continue` refers to.
    static LOOP_STACK: std::cell::RefCell<Vec<u32>> = const { std::cell::RefCell::new(Vec::new()) };
    static NEXT_LOOP_ID: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
}

fn next_loop_id() -> u32 {
    NEXT_LOOP_ID.with(|n| {
        let id = n.get();
        n.set(id.wrapping_add(1));
        id
    })
}

fn innermost_loop() -> Option<u32> {
    LOOP_STACK.with(|s| s.borrow().last().copied())
}

thread_local! {
    /// Depth of macro calls being expanded (a macro that calls itself would never end).
    static MACRO_DEPTH: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

fn macro_value_ok(v: &str) -> bool {
    is_ident(v) || (!v.is_empty() && v.bytes().all(|b| b.is_ascii_digit()))
}

/// A macro argument as it is substituted: a name or whole number as written, or whole-number
/// arithmetic (`i-1`, `N+1`) as one value: evaluated when it holds only numbers, otherwise
/// put in parentheses so that names filled in later (DEFINEs) keep it whole. So `X [a*2]`
/// with `a = i-1` is `(i-1)*2`; the original pasted the bare text in (`i-1*2`).
fn macro_value(v: &str) -> Option<String> {
    if macro_value_ok(v) {
        return Some(v.to_string());
    }
    if let Some(Some(n)) = simple_arith(v) {
        return Some(n.to_string());
    }
    let arithmetic = v
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '_' || " +-*/%()".contains(c));
    (arithmetic && v.contains(['+', '-', '*', '/', '%'])).then(|| format!("({v})"))
}

/// `parseMacroArguments`: parameter -> value, positional or `NAME=VALUE` (all parameters,
/// no unknown names). Values are identifiers or integers; anything else is left to the original.
/// A mistake here is one in the call, so the message names the call's line.
fn macro_bindings(m: &Macro, args: &str, line: usize) -> Option<Vec<(String, String)>> {
    let fail = |msg: String| jar_error(&format!("{msg} at line {line}"));
    if args.contains('=') {
        let mut given: Vec<(String, String)> = Vec::new();
        for part in args.split(',').map(str::trim).filter(|p| !p.is_empty()) {
            let bad = || {
                jar_error(&format!(
                    "Invalid assignment '{part}' at line {line}. Expected NAME=VALUE"
                ));
            };
            let Some((k, v)) = part.split_once('=') else {
                bad();
                return None;
            };
            let (k, v) = (k.trim(), v.trim());
            if k.is_empty() || v.is_empty() {
                bad();
                return None;
            }
            if !is_ident(k) {
                return None;
            }
            let v = macro_value(v)?;
            let v = v.as_str();
            match given.iter_mut().find(|(gk, _)| gk == k) {
                Some(slot) => slot.1 = v.to_string(),
                None => given.push((k.to_string(), v.to_string())),
            }
        }
        if let Some(missing) = m
            .params
            .iter()
            .find(|p| !given.iter().any(|(k, _)| k == *p))
        {
            fail(format!(
                "Missing required named argument '{missing}' for macro '{}'",
                m.name
            ));
            return None;
        }
        if let Some((unknown, _)) = given.iter().find(|(k, _)| !m.params.contains(k)) {
            fail(format!(
                "Unknown argument name '{unknown}' for macro '{}'",
                m.name
            ));
            return None;
        }
        return m
            .params
            .iter()
            .map(|p| given.iter().find(|(k, _)| k == p).cloned())
            .collect();
    }
    let actuals: Vec<&str> = args
        .split(',')
        .map(str::trim)
        .filter(|a| !a.is_empty())
        .collect();
    let actuals: Vec<String> = actuals
        .iter()
        .map(|a| macro_value(a))
        .collect::<Option<_>>()?;
    if actuals.len() != m.params.len() {
        fail(format!(
            "Macro '{}' expects {} args but got {}",
            m.name,
            m.params.len(),
            actuals.len()
        ));
        return None;
    }
    Some(
        m.params
            .iter()
            .cloned()
            .zip(actuals.iter().map(|a| (*a).to_string()))
            .collect(),
    )
}

/// One macro call: parameters substituted into the body, which is then expanded like a loop
/// body (so nested calls, loops and defines all work inside it). Its steps show their lines in
/// the macro's definition; `line` is the call's.
fn expand_macro(
    scope: &Scope,
    m: &Macro,
    args: &str,
    line: usize,
    locals: &[(String, String)],
    ops: &mut Vec<Op>,
) -> Option<()> {
    let depth = MACRO_DEPTH.with(std::cell::Cell::get);
    if depth >= 16 {
        return None;
    }
    let bindings = macro_bindings(m, args, line)?;
    let body: Vec<Line> = m
        .body
        .iter()
        .map(|l| Line {
            no: l.no,
            text: bindings
                .iter()
                .fold(l.text.clone(), |text, (p, a)| replace_word(&text, p, a)),
        })
        .collect();
    MACRO_DEPTH.with(|d| d.set(depth + 1));
    let outer = ALLOW_BLOCKS.with(|a| a.replace(true));
    let done = expand_body(scope, &body, locals, ops);
    ALLOW_BLOCKS.with(|a| a.set(outer));
    MACRO_DEPTH.with(|d| d.set(depth));
    if done.is_none() {
        // the line in the definition may be right and what the call gave it wrong
        PARSE_ERROR.with(|e| {
            if let Some(f) = e.borrow_mut().as_mut() {
                let call = format!("  {} was called on line {line}", m.name);
                let _ = writeln!(f.stderr, "{}", paint(CYAN, &call));
            }
        });
    }
    done
}

/// The ops of a loop, macro or `WITH` body, each with its own line's number.
fn expand_body(
    scope: &Scope,
    body: &[Line],
    locals: &[(String, String)],
    ops: &mut Vec<Op>,
) -> Option<()> {
    let mut i = 0;
    while i < body.len() {
        reading(&body[i]);
        let line_no = body[i].no;
        let raw = body[i].text.trim();
        let mut text = raw.to_string();
        for (k, v) in locals {
            text = replace_word(&text, k, v);
        }
        // A loop header names its own variable, which an outer value of the same name must not
        // replace: read the header before substituting, and substitute only in its range.
        let header = parse_for_header(raw).map(|(var, spec)| {
            let mut spec = spec;
            for (k, v) in locals {
                spec = replace_word(&spec, k, v);
            }
            (var, spec)
        });
        let processed = scope.apply(&text)?;
        let processed = processed.trim();
        if let Some((var, spec)) = header.or_else(|| parse_for_header(processed)) {
            let line = &body[i];
            i += 1;
            let mut iter = body[i..].iter().cloned();
            let nested = collect_for_body(scope, &mut iter, locals)?;
            i += nested.len() + 1;
            expand_for(scope, line, var.as_deref(), &spec, &nested, locals, ops)?;
            continue;
        }
        if let Some(assigns) = parse_with_header(raw) {
            let new = parse_with_assigns(assigns, line_no)?;
            let end = block_end(body, i + 1)?;
            let mut inner_locals = locals.to_vec();
            for (k, v) in new {
                match inner_locals.iter_mut().find(|(lk, _)| *lk == k) {
                    Some(slot) => slot.1 = v,
                    None => inner_locals.push((k, v)),
                }
            }
            let nest = Nest::enter(line_no)?;
            expand_body(scope, &body[i + 1..end], &inner_locals, ops)?;
            drop(nest);
            i = end + 1;
            continue;
        }
        if ALLOW_BLOCKS.with(std::cell::Cell::get)
            && let Some((cond_text, is_while)) = parse_block_header(processed)
        {
            let mut depth = 1usize;
            let mut j = i + 1;
            let mut inner: Vec<Line> = Vec::new();
            while j < body.len() {
                let mut t = body[j].text.clone();
                for (k, v) in locals {
                    t = replace_word(&t, k, v);
                }
                let p = scope.apply(&t)?.trim().to_string();
                if parse_block_header(&p).is_some() || parse_for_header(&p).is_some() {
                    depth += 1;
                } else if close_kind(&p).is_some() {
                    depth -= 1;
                    if depth == 0 {
                        break;
                    }
                }
                inner.push(Line {
                    no: body[j].no,
                    text: p,
                });
                j += 1;
            }
            if depth != 0 {
                return None;
            }
            let cond = cond_or_never(cond_text)?;
            ops.push(block_op(is_while, cond_text, cond, &inner, line_no)?);
            i = j + 1;
            continue;
        }
        if processed.starts_with("ORACLE") {
            // an oracle inside a loop, macro or WITH expands like any gate line
            ops.extend(expand_oracle(processed, line_no)?);
            i += 1;
            continue;
        }
        if let Some(name) = loop_control(processed)
            && let Some(id) = innermost_loop()
        {
            // leaves (or continues) the innermost loop around this line
            let mut op = loop_control_op(name, line_no);
            op.loop_id = Some(id);
            ops.push(op);
            i += 1;
            continue;
        }
        if loop_control(processed).is_some() {
            // In a macro called outside any loop: the original's warning, no op.
            PARSE_WARNINGS.with(|w| {
                let _ = writeln!(
                    w.borrow_mut(),
                    "Warning: Unrecognized syntax on line {line_no}: {processed}"
                );
            });
            i += 1;
            continue;
        }
        if unsupported_in_loop(processed) {
            return None;
        }
        if let Some((name, args)) = split_invocation(processed)
            && let Some(m) = scope.macros.get(name)
        {
            expand_macro(scope, m, args, line_no, locals, ops)?;
            i += 1;
            continue;
        }
        let aliased = expand_alias(processed, line_no)?;
        let processed: &str = &aliased;
        let written = processed;
        let processed = &*with_two_lists(processed, line_no)?;
        let Some(mut op) = parse_gate_line(processed, line_no) else {
            // an angle or qubit the original rejects: the same message as at top level
            if PARSE_ERROR.with(|e| e.borrow().is_none()) {
                explain_bad_gate_line(processed, line_no);
            }
            return None;
        };
        relabel_one_list(&mut op, written, processed);
        ops.push(op);
        i += 1;
    }
    Some(())
}

/// `break` / `continue` (the original's `^break\s*$`, any case).
/// `WITH a=1, b=2:` (the original's `^WITH\s+(.+?)\s*:\s*$`): the assignment text.
fn parse_with_header(text: &str) -> Option<&str> {
    let t = text.trim();
    let head = t.get(..4)?;
    if !head.eq_ignore_ascii_case("with") {
        return None;
    }
    let rest = t[4..].strip_suffix(':')?;
    if !rest.starts_with(|c: char| c.is_ascii_whitespace()) {
        return None;
    }
    let inner = rest.trim();
    (!inner.is_empty()).then_some(inner)
}

fn loop_control(line: &str) -> Option<&'static str> {
    let t = line.trim();
    if t.eq_ignore_ascii_case("break") {
        Some("BREAK")
    } else if t.eq_ignore_ascii_case("continue") {
        Some("CONTINUE")
    } else {
        None
    }
}

fn loop_control_op(name: &str, line: usize) -> Op {
    Op {
        gate: name.into(),
        mat: None,
        measure: false,
        controls_raw: "[]".into(),
        targets_raw: "[]".into(),
        controls: vec![],
        targets: vec![],
        into: Vec::new(),
        line,
        info: None,
        big: None,
        cond: None,
        split: false,
        loop_id: None,
        loops: Vec::new(),
        params: Vec::new(),
        chip_step: 0,
    }
}

/// One top-level statement of the file: the ops it gave start at `first_op`, and `plain` says
/// they are the one gate or measurement written on its line (the diagram may edit those).
#[derive(Clone, Copy)]
struct Statement {
    first_op: usize,
    line: usize,
    plain: bool,
}

thread_local! {
    /// The statements of the last parse, in order (`diagram.rs`).
    static STATEMENTS: std::cell::RefCell<Vec<Statement>> = const { std::cell::RefCell::new(Vec::new()) };
}

thread_local! {
    /// Warnings the loop/macro expanders raise while the file is being read.
    static PARSE_WARNINGS: std::cell::RefCell<String> = const { std::cell::RefCell::new(String::new()) };
}

thread_local! {
    /// A circuit error the original only hits mid-session (as a stack trace); reported up front.
    static PARSE_ERROR: std::cell::RefCell<Option<ParseFail>> = const { std::cell::RefCell::new(None) };
}

/// A load-time failure: what to write to stderr (the original's text without its stack trace)
/// and the stdout lines printed before it (`Defined: ...`, noise settings).
struct ParseFail {
    stderr: String,
    stdout: String,
}

fn set_fail(stderr: String) {
    PARSE_ERROR.with(|e| {
        *e.borrow_mut() = Some(ParseFail {
            stderr,
            stdout: String::new(),
        });
    });
}

/// Refuses a line whose expressions nest too deeply to be read.
fn check_depth(text: &str, line_no: usize) -> Option<()> {
    if limits::too_deep(text) {
        refuse_line(line_no, &limits::too_deep_message());
        return None;
    }
    Some(())
}

fn refuse_line(line_no: usize, why: &str) {
    set_fail(format!(
        "{}\n",
        paint(RED, &format!("Error: Line {line_no}: {why}"))
    ));
}

thread_local! {
    /// How many `for`, `if`, `while` and `WITH` blocks are being read around the current line.
    static BLOCK_DEPTH: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// One level of block nesting, held while the block's body is read.
struct Nest;

impl Nest {
    fn enter(line_no: usize) -> Option<Nest> {
        let depth = BLOCK_DEPTH.with(std::cell::Cell::get);
        if depth >= limits::MAX_BLOCK_DEPTH {
            refuse_line(line_no, &limits::too_nested_message());
            return None;
        }
        BLOCK_DEPTH.with(|d| d.set(depth + 1));
        Some(Nest)
    }
}

impl Drop for Nest {
    fn drop(&mut self) {
        BLOCK_DEPTH.with(|d| d.set(d.get() - 1));
    }
}

/// The original's `An error occurred: <message>` (red).
fn jar_error(msg: &str) {
    set_fail(format!(
        "{}\n",
        paint(RED, &format!("An error occurred: {msg}"))
    ));
}

/// A plain identifier the original's gate lookup rejects: not a built-in, not one of the names
/// its math library owns (`I`, `U`, `V`, ... stay on the original), not a `MATRIX:` gate.
fn is_unknown_gate_name(name: &str) -> bool {
    // The original's gate pattern takes any run of characters before the two lists.
    // constants and functions of the original's library are not gates
    const NOT_GATES: [&str; 11] = [
        "pi",
        "sqrt2",
        "DEBUGLEVEL",
        "DIGITS",
        "SIMPLE",
        "one",
        "exp",
        "sin",
        "cos",
        "sqrt",
        "norm",
    ];
    !name.is_empty()
        && !name.contains(['[', ']', '(', ')', '#', ',', '='])
        && (!RESERVED.contains(&name) || NOT_GATES.contains(&name))
}

/// Standard controlled gates written with one flat list: (name, base gate, number of controls, number of targets)
const ALIASES: [(&str, &str, usize, usize); 17] = [
    ("CX", "X", 1, 1),
    ("CNOT", "X", 1, 1),
    ("CY", "Y", 1, 1),
    ("CZ", "Z", 1, 1),
    ("CH", "H", 1, 1),
    ("CS", "S", 1, 1),
    ("CT", "T", 1, 1),
    ("CCX", "X", 2, 1),
    ("TOFFOLI", "X", 2, 1),
    ("CCZ", "Z", 2, 1),
    ("CSWAP", "SWAP", 1, 2),
    ("FREDKIN", "SWAP", 1, 2),
    ("CRX", "Rx", 1, 1),
    ("CRY", "Ry", 1, 1),
    ("CRZ", "Rz", 1, 1),
    ("CP", "P", 1, 1),
    ("CPHASE", "P", 1, 1),
];

/// How to write `CX [0] [1]`: a standard controlled gate that was given two lists. `angle` is `(..)` or empty.
fn one_list_hint(gate: &str, angle: &str, controls: &str, targets: &str) -> Option<String> {
    let &(_, base, c, t) = ALIASES
        .iter()
        .find(|(n, ..)| n.eq_ignore_ascii_case(gate))?;
    let (cs, ts) = (parse_list(controls)?, parse_list(targets)?);
    if (cs.len(), ts.len()) != (c, t) {
        return None;
    }
    let flat = |l: &[usize]| l.iter().map(usize::to_string).collect::<Vec<_>>().join(",");
    let (cs, ts) = (flat(&cs), flat(&ts));
    Some(format!(
        "  {gate} takes one list, controls first: {gate}{angle} [{cs},{ts}]. With two lists it is {base}{angle} [{cs}] [{ts}]"
    ))
}

/// Standard controlled gates by their usual names (`CCZ`, `CH`, `CSWAP`, `CRz(angle)`, ...), written
/// with one flat qubit list, controls first, as in Qiskit and OpenQASM: `CCZ [0,1,2]` is
/// `Z [0,1] [2]`. Only the one-list form is an alias, so `X [0] [1]` style lines and every name a
/// `MATRIX:` defines are left alone. Returns the line unchanged when it is not an alias.
fn expand_alias(line: &str, line_no: usize) -> Option<std::borrow::Cow<'_, str>> {
    use std::borrow::Cow;
    let trimmed = line.trim();
    let end = trimmed
        .find(|c: char| c == '(' || c == '[' || c.is_whitespace())
        .unwrap_or(trimmed.len());
    let name = &trimmed[..end];
    let Some(&(alias, base, controls, targets)) =
        ALIASES.iter().find(|(n, ..)| n.eq_ignore_ascii_case(name))
    else {
        return Some(Cow::Borrowed(line));
    };
    if CUSTOM.with(|c| c.borrow().contains_key(name)) {
        return Some(Cow::Borrowed(line));
    }
    let mut rest = &trimmed[end..];
    let mut angle = "";
    if rest.starts_with('(') {
        let close = angle_close(rest, 0)?;
        angle = &rest[..=close];
        rest = &rest[close + 1..];
    }
    let rest = rest.trim();
    // exactly one bracketed list: two lists are the controls-and-targets form, not an alias
    let Some(inner) = rest
        .strip_prefix('[')
        .and_then(|r| r.strip_suffix(']'))
        .filter(|r| !r.contains(']') && !r.contains('['))
    else {
        return Some(Cow::Borrowed(line));
    };
    let mut items: Vec<&str> = Vec::new();
    let (mut depth, mut from) = (0usize, 0usize);
    for (i, ch) in inner.char_indices() {
        match ch {
            '(' => depth += 1,
            ')' => depth = depth.saturating_sub(1),
            ',' if depth == 0 => {
                items.push(inner[from..i].trim());
                from = i + 1;
            }
            _ => {}
        }
    }
    items.push(inner[from..].trim());
    let is_angle_gate = matches!(base, "Rx" | "Ry" | "Rz" | "P");
    if is_angle_gate != !angle.is_empty() {
        let why = if is_angle_gate {
            format!("{alias} needs an angle, for example {alias}(pi/2) [0,1]")
        } else {
            format!("{alias} takes no angle")
        };
        set_fail(format!(
            "{}\n",
            paint(RED, &format!("Error: {why} (line {line_no})"))
        ));
        return None;
    }
    if items.len() != controls + targets || items.iter().any(|i| i.is_empty()) {
        set_fail(format!(
            "{}\n",
            paint(
                RED,
                &format!(
                    "Error: {alias} on line {line_no} needs {} qubits in one list, {controls} control(s) first, then the target(s) (got {})",
                    controls + targets,
                    items.len()
                )
            )
        ));
        return None;
    }
    Some(Cow::Owned(format!(
        "{base}{angle} [{}] [{}]",
        items[..controls].join(","),
        items[controls..].join(",")
    )))
}

/// The original's last gate form, `NAME [targets]` with one list: the gate with no controls,
/// so the line is read as `NAME [] [targets]`. `! [..]` is the original's load error.
fn with_two_lists(line: &str, line_no: usize) -> Option<std::borrow::Cow<'_, str>> {
    use std::borrow::Cow;
    let measure = line
        .split_whitespace()
        .next()
        .is_some_and(|w| w.eq_ignore_ascii_case("MEASURE"));
    if measure || gate_shaped(line) {
        return Some(Cow::Borrowed(line));
    }
    let Some(open) = line.find('[') else {
        return Some(Cow::Borrowed(line));
    };
    let name = line[..open].trim();
    let list = line[open..].trim_end();
    if name.is_empty() || !list.ends_with(']') {
        return Some(Cow::Borrowed(line));
    }
    if name == "!" {
        // the line as written (the original prints `'![0]]'`, an extra bracket)
        jar_error(&format!(
            "Invalid measurement syntax '{}' on line {line_no}. Use 'MEASURE {list}' instead.",
            line.trim()
        ));
        return None;
    }
    Some(Cow::Owned(format!("{name} [] {list}")))
}

/// Why a top-level gate line the port could not read is an error in the original, if it is:
/// an angle it rejects, or a qubit that is a name instead of a number.
/// A one-list parametric gate keeps its name as written (`Rx(pi/2)`) in its label, as in the
/// original, which never reads its angle as an angle expression for the label.
fn relabel_one_list(op: &mut Op, written: &str, read: &str) {
    if written != read
        && let Some(open) = written.find('[')
    {
        let name = written[..open].trim();
        if name.contains('(') {
            op.gate = name.to_string();
        }
    }
}

fn explain_bad_gate_line(text: &str, line_no: usize) {
    if let Some(open) = text.find('(')
        && let Some(close) = angle_close(text, open)
        && open > 0
        && text[..open].bytes().all(|b| b.is_ascii_alphabetic())
    {
        let name = &text[..open];
        let rest: Vec<&str> = split_words(&text[close + 1..]);
        let bracketed = |l: &&str| l.starts_with('[') && l.ends_with(']');
        let lists_ok = matches!(rest.as_slice(), [c, t] if bracketed(c) && bracketed(t));
        if lists_ok {
            let expr = text[open + 1..close].trim();
            let why = if text[open + 1..close].is_empty() {
                // `Rx()` is not an angle gate to the original's pattern: an unknown gate
                set_fail(format!(
                    "{}\n{}\n",
                    paint(
                        RED,
                        &format!("Error: Unknown gate '{name}()' on line {line_no}")
                    ),
                    info(
                        "  Gates: H X Y Z S T SWAP, Rx/Ry/Rz/Ph/Rph(angle), P U U2 U3 SX SDG TDG ISWAP RXX RYY RZZ, CX CZ CH CCX CCZ CSWAP CRx/CRy/CRz(angle), or a MATRIX: definition"
                    )
                ));
                return;
            } else if expr.is_empty() {
                "Empty angle expression".to_string()
            } else if expr.starts_with('@') || expr.starts_with('(') {
                return; // `@` is the VQE counter's; a parenthesised angle the original reads
            } else {
                match angle_result(expr) {
                    Err(true) => format!("Division by zero in expression: {expr}"),
                    Err(false) => format!("Unsupported angle expression: {expr}"),
                    Ok(_) => {
                        // a good angle on a name that is no parametric gate
                        if !matches!(
                            name.to_ascii_uppercase().as_str(),
                            "PH" | "RPH" | "RX" | "RY" | "RZ"
                        ) {
                            let hint = one_list_hint(name, &text[open..=close], rest[0], rest[1])
                                .map(|h| format!("\n{h}"))
                                .unwrap_or_default();
                            jar_error(&format!(
                                "Unsupported parametric gate: {name} on line {line_no}{hint}"
                            ));
                        } else {
                            explain_bad_lists(&rest, line_no);
                        }
                        return;
                    }
                }
            };
            jar_error(&format!(
                "Invalid angle expression in {name} on line {line_no}: {why}"
            ));
            return;
        }
        if lists_ok {
            explain_bad_lists(&rest, line_no);
        }
        return;
    }
    // `H [] [abc]`: a name where a qubit number belongs
    let toks: Vec<&str> = split_words(text);
    if let [_, ctl, tgt] = toks.as_slice() {
        explain_bad_lists(&[ctl, tgt], line_no);
    }
}

/// `Error: Invalid qubit 'x' on line N` for the first list item that is not a qubit number.
fn explain_bad_lists(lists: &[&str], line_no: usize) {
    {
        for list in lists {
            let Some(inner) = list.strip_prefix('[').and_then(|l| l.strip_suffix(']')) else {
                return;
            };
            if inner.trim().is_empty() {
                continue;
            }
            for item in inner.split(',').map(str::trim) {
                let number = !item.is_empty() && item.bytes().all(|b| b.is_ascii_digit());
                if !number && !item.starts_with("range") {
                    set_fail(format!(
                        "{}\n",
                        paint(
                            RED,
                            &format!("Error: Invalid qubit '{item}' on line {line_no}")
                        )
                    ));
                    return;
                }
            }
        }
    }
}

fn max_qubit(ops: &[Op]) -> Option<usize> {
    ops.iter()
        .flat_map(|o| {
            let inner = o.cond.as_ref().and_then(|c| max_qubit(&c.body));
            o.controls.iter().chain(&o.targets).copied().chain(inner)
        })
        .max()
}

fn has_measure(ops: &[Op]) -> bool {
    ops.iter()
        .any(|o| o.measure || o.cond.as_ref().is_some_and(|c| has_measure(&c.body)))
}

#[derive(Clone, Copy, PartialEq)]
enum Blk {
    If,
    While,
    For,
    With,
}

/// A line that closes a block: `end` closes any, the others only their own kind.
fn close_kind(line: &str) -> Option<Option<Blk>> {
    if line.eq_ignore_ascii_case("end") {
        Some(None)
    } else if line.eq_ignore_ascii_case("endwhile") {
        Some(Some(Blk::While))
    } else if line.eq_ignore_ascii_case("endif") {
        Some(Some(Blk::If))
    } else if line.eq_ignore_ascii_case("endfor") {
        Some(Some(Blk::For))
    } else if line.eq_ignore_ascii_case("endwith") {
        Some(Some(Blk::With))
    } else {
        None
    }
}

/// `WITH a=1, b=2` assignments: numbers only. A `range(...)` value is reported, the original
/// pastes it as text.
fn parse_with_assigns(assigns: &str, line_no: usize) -> Option<Vec<(String, String)>> {
    let mut locals: Vec<(String, String)> = Vec::new();
    for part in assigns.split(',').map(str::trim).filter(|p| !p.is_empty()) {
        let (k, v) = part.split_once('=')?;
        let (k, v) = (k.trim(), v.trim());
        if !is_ident(k) || v.is_empty() {
            return None;
        }
        if !v.bytes().all(|b| b.is_ascii_digit()) {
            if v.starts_with("range(") {
                set_fail(format!(
                    "{}\n",
                    paint(
                        RED,
                        &format!("Error: WITH value '{v}' on line {line_no} is not a number")
                    )
                ));
            }
            return None;
        }
        match locals.iter_mut().find(|(lk, _)| lk == k) {
            Some(slot) => slot.1 = v.to_string(),
            None => locals.push((k.to_string(), v.to_string())),
        }
    }
    (!locals.is_empty()).then_some(locals)
}

/// Index of the line that closes the block opened just before `from` (`end`, or the opener's
/// own closer), nested `for`/`if`/`while`/`WITH` blocks counted. Headers are read as written.
fn block_end(body: &[Line], from: usize) -> Option<usize> {
    let mut depth = 1usize;
    for (j, l) in body.iter().enumerate().skip(from) {
        let l = l.text.trim();
        if parse_for_header(l).is_some()
            || parse_block_header(l).is_some()
            || parse_with_header(l).is_some()
        {
            depth += 1;
        } else if close_kind(l).is_some() {
            depth -= 1;
            if depth == 0 {
                return Some(j);
            }
        }
    }
    None
}

/// An `if`/`while` op on `line` whose body is `lines`; a `while` is a loop that
/// `break`/`continue` in its body refer to.
fn block_op(is_while: bool, text: &str, cond: Cond, lines: &[Line], line: usize) -> Option<Op> {
    let _nest = Nest::enter(line)?;
    let id = is_while.then(next_loop_id);
    if let Some(id) = id {
        LOOP_STACK.with(|s| s.borrow_mut().push(id));
    }
    let body = parse_block_ops(lines);
    if id.is_some() {
        LOOP_STACK.with(|s| s.borrow_mut().pop());
    }
    Some(cond_op(is_while, text, cond, body?, lines.len(), line, id))
}

fn cond_op(
    is_while: bool,
    text: &str,
    cond: Cond,
    body: Vec<Op>,
    raw_lines: usize,
    line: usize,
    loop_id: Option<u32>,
) -> Op {
    Op {
        gate: "CONDITIONAL".into(),
        mat: None,
        measure: false,
        controls_raw: "[]".into(),
        targets_raw: "[]".into(),
        controls: vec![],
        targets: vec![],
        into: Vec::new(),
        line,
        info: None,
        big: None,
        cond: Some(Box::new(CondOp {
            is_while,
            text: text.to_string(),
            cond,
            body,
            raw_lines,
            loop_id,
        })),
        split: false,
        loop_id: None,
        loops: Vec::new(),
        params: Vec::new(),
        chip_step: 0,
    }
}

/// Lines a block body cannot hold in the native port (`if`, `while` and `for` nest).
fn unsupported_in_block(line: &str) -> bool {
    unsupported_in_loop(line)
        && parse_block_header(line).is_none()
        && parse_for_header(line).is_none()
}

/// The ops of a block body, each with its own line's number.
fn parse_block_ops(lines: &[Line]) -> Option<Vec<Op>> {
    let mut ops = Vec::new();
    let mut idx = 0;
    while idx < lines.len() {
        reading(&lines[idx]);
        let l = lines[idx].text.as_str();
        let line_no = lines[idx].no;
        if let Some(name) = loop_control(l)
            && let Some(id) = innermost_loop()
        {
            let mut op = loop_control_op(name, line_no);
            op.loop_id = Some(id);
            ops.push(op);
            idx += 1;
            continue;
        }
        if loop_control(l).is_some() || close_kind(l).is_some() {
            idx += 1;
            continue; // counted in the block's size, never executed (no loop to leave)
        }
        let for_header = parse_for_header(l);
        let block_header = parse_block_header(l);
        if for_header.is_some() || block_header.is_some() {
            let mut depth = 1usize;
            let mut j = idx + 1;
            while j < lines.len() {
                let t = lines[j].text.as_str();
                if parse_block_header(t).is_some() || parse_for_header(t).is_some() {
                    depth += 1;
                } else if close_kind(t).is_some() {
                    depth -= 1;
                    if depth == 0 {
                        break;
                    }
                }
                j += 1;
            }
            if depth != 0 {
                return None;
            }
            let inner = &lines[idx + 1..j];
            if let Some((var, spec)) = for_header {
                let macros = std::collections::HashMap::new();
                let scope = Scope {
                    defines: &[],
                    macros: &macros,
                };
                expand_for(
                    &scope,
                    &lines[idx],
                    var.as_deref(),
                    &spec,
                    inner,
                    &[],
                    &mut ops,
                )?;
            } else if let Some((cond_text, is_while)) = block_header {
                let cond = cond_or_never(cond_text)?;
                ops.push(block_op(is_while, cond_text, cond, inner, line_no)?);
            }
            idx = j + 1;
            continue;
        }
        if l.starts_with("ORACLE") {
            // the original ignores an oracle in an `if`/`while` body; here it runs
            ops.extend(expand_oracle(l, line_no)?);
            idx += 1;
            continue;
        }
        let aliased = expand_alias(l, line_no)?;
        let l: &str = &aliased;
        let read = with_two_lists(l, line_no)?;
        let Some(mut op) = parse_gate_line(&read, line_no) else {
            if PARSE_ERROR.with(|e| e.borrow().is_none()) {
                explain_bad_gate_line(&read, line_no);
            }
            return None;
        };
        relabel_one_list(&mut op, l, &read);
        ops.push(op);
        idx += 1;
    }
    Some(ops)
}

fn is_loop_control_gate(gate: &str) -> bool {
    gate == "BREAK" || gate == "CONTINUE"
}

/// A line the original's parser cannot place anywhere: words only, no brackets or colons, and not
/// the start of any construct. It prints a warning and goes on without it.
fn is_unrecognized(text: &str) -> bool {
    // `end`, `endfor`, `else`, ... left over at top level are warned about like any other line;
    // the opening keywords carry block syntax of their own and stay with their parsers.
    const KEYWORDS: [&str; 13] = [
        "for", "if", "while", "with", "break", "continue", "define", "macro", "noise", "matrix",
        "oracle", "measure", "kraus",
    ];
    let word_chars = |c: char| c.is_ascii_alphanumeric() || c == '_' || c == ' ';
    let first = text.split_whitespace().next().unwrap_or("");
    !text.is_empty()
        && text.chars().all(word_chars)
        && !KEYWORDS.contains(&first.to_ascii_lowercase().as_str())
}

/// `name [..] [..]`: what the original's gate pattern takes (anything else is a line it does
/// not recognize).
fn gate_shaped(line: &str) -> bool {
    // the name may hold spaces inside parentheses (`Rx(pi / 2)`)
    let first_space = line.find(char::is_whitespace);
    let close = line.find('(').and_then(|o| angle_close(line, o));
    let (name, rest) = match (line.find('('), close, first_space) {
        (Some(o), Some(c), Some(sp)) if o < sp && c > o => (&line[..=c], &line[c + 1..]),
        (_, _, Some(sp)) => (&line[..sp], &line[sp..]),
        _ => return false,
    };
    let rest = rest.trim();
    if name.is_empty() || !rest.starts_with('[') || !rest.ends_with(']') {
        return false;
    }
    // two bracket groups with whitespace between them
    let bytes = rest.as_bytes();
    (1..bytes.len().saturating_sub(1)).any(|i| {
        bytes[i] == b']'
            && rest[i + 1..].starts_with(char::is_whitespace)
            && rest[i + 1..].trim_start().starts_with('[')
    })
}

/// Non-ASCII text is fine inside comments (they are dropped before anything reads the line).
#[cfg(test)]
fn ascii_outside_comments(src: &str) -> bool {
    first_non_ascii_line(src).is_none()
}

/// The number of the first line holding non-ASCII text outside a comment, where it is not a
/// gate name (a non-ASCII gate name is an unknown gate).
fn first_non_ascii_line(src: &str) -> Option<usize> {
    src.lines()
        .position(|l| {
            let code = l.split('#').next().unwrap_or("");
            !(code.is_ascii()
                // a noise file's name may be in any language
                || noise::is_import(code.trim())
                || code
                    .split_once(char::is_whitespace)
                    .is_some_and(|(_, rest)| rest.is_ascii())
                || gate_shaped(code.trim()))
        })
        .map(|i| i + 1)
}

/// The circuit text with every line ending as `\n`: the original reads the file with
/// `Files.readAllLines`, which ends a line at `\r\n`, `\r` or `\n`.
fn unix_lines(src: &str) -> String {
    src.replace("\r\n", "\n").replace('\r', "\n")
}

/// A circuit's text in CLIQ. One converted from OpenQASM also says which line of the user's
/// file each of its lines came from, and which bits it measures into; for a CLIQ file all of
/// that is empty.
#[derive(Default)]
struct Source {
    text: String,
    origin: Vec<usize>,
    registers: Vec<Register>,
    /// The bits written by each MEASURE of the text, in order.
    into: Vec<Vec<usize>>,
}

impl Source {
    /// The text of a circuit file, converted when it is OpenQASM.
    fn new(text: String, qasm: bool) -> Result<Source, String> {
        if qasm {
            return qasm::import(&text);
        }
        Ok(Source {
            text,
            ..Source::default()
        })
    }

    fn parse(&self) -> Option<Circuit> {
        let mut circuit = parse_from(&self.text, &self.origin)?;
        // the converted text has no loops or macros: its measurements are the circuit's
        fill_into(&mut circuit.ops, &mut self.into.iter());
        circuit.registers.clone_from(&self.registers);
        Some(circuit)
    }
}

fn fill_into(ops: &mut [Op], into: &mut std::slice::Iter<Vec<usize>>) {
    for op in ops {
        if let Some(c) = &mut op.cond {
            fill_into(&mut c.body, into);
        } else if op.measure
            && let Some(bits) = into.next()
        {
            op.into.clone_from(bits);
        }
    }
}

fn parse_circuit(src: &str) -> Option<Circuit> {
    parse_from(src, &[])
}

/// `parse_circuit` for a text whose lines came from the lines `origin` of the user's file.
fn parse_from(src: &str, origin: &[usize]) -> Option<Circuit> {
    let mut prelude = String::new();
    LOOP_STACK.with(|s| s.borrow_mut().clear());
    let circuit = parse_inner(src, origin, &mut prelude);
    if circuit.is_none() {
        PARSE_ERROR.with(|e| {
            if let Some(f) = e.borrow_mut().as_mut() {
                f.stdout = prelude;
            }
        });
    }
    circuit
}

fn parse_inner(src: &str, origin: &[usize], prelude: &mut String) -> Option<Circuit> {
    let src = unix_lines(src);
    let mut ops = Vec::new();
    let mut defines: Vec<(String, String)> = Vec::new();
    let mut macros: std::collections::HashMap<String, Macro> = std::collections::HashMap::new();
    PARSE_WARNINGS.with(|w| w.borrow_mut().clear());
    PARSE_ERROR.with(|e| *e.borrow_mut() = None);
    READING.with(|r| *r.borrow_mut() = (0, String::new()));
    STATEMENTS.with(|s| s.borrow_mut().clear());
    if let Some(line_no) = first_non_ascii_line(&src).map(|n| own_line(origin, n)) {
        set_fail(format!(
            "{}\n",
            paint(
                RED,
                &format!(
                    "Error: Line {line_no} holds non-ASCII text outside a comment; only gate names and comments may use it"
                )
            )
        ));
        return None;
    }
    for l in Lines::new(&src, origin) {
        check_depth(&l.text, l.no)?;
    }
    let mut noise = noise::Reader::new();
    let mut design = route::Raw::default();
    // Matrices first: the original resolves gate names only when it runs, so a definition
    // may follow its use. A repeated name keeps the first one there but not in its parser.
    let mut customs = std::collections::HashMap::new();
    for l in Lines::new(&src, origin).filter(|l| l.text.starts_with("MATRIX:")) {
        // the first definition of a name is the one the original keeps
        if let MatrixDef::Matrix(name, m) = parse_matrix_def(&l.text, l.no)? {
            customs.entry(name).or_insert(m);
        }
    }
    CUSTOM.with(|c| *c.borrow_mut() = customs);
    // channels too, as a `NOISE CHANNEL` line may come before its `KRAUS:` line
    for l in Lines::new(&src, origin) {
        if let Some(def) = l.text.strip_prefix("KRAUS:") {
            noise.channel_line(def, l.no)?;
        }
    }
    let mut lines = Lines::new(&src, origin);
    // taken at once, so that a parse that dies (a WebAssembly trap) leaves nothing set behind
    let outside = route::take_outside();
    while let Some(top) = lines.next() {
        reading(&top);
        let (line, line_no) = (top.text.as_str(), top.no);
        STATEMENTS.with(|s| {
            s.borrow_mut().push(Statement {
                first_op: ops.len(),
                line: line_no,
                plain: false,
            });
        });
        if line.starts_with("MATRIX:") || line.starts_with("KRAUS:") {
            continue;
        }
        if lowercase_oracle(line) {
            set_fail(format!(
                "{}\n",
                paint(
                    RED,
                    &format!("Error: ORACLE on line {line_no} must be written in capitals")
                )
            ));
            return None;
        }
        if line.starts_with("ORACLE") {
            let text = if defines.is_empty() {
                line.to_string()
            } else {
                Scope {
                    defines: &defines,
                    macros: &macros,
                }
                .apply(line)?
            };
            ops.extend(expand_oracle(&text, line_no)?);
            continue;
        }
        if line.len() >= 5 && line.is_char_boundary(5) && line[..5].eq_ignore_ascii_case("noise") {
            let mut sink = noise::Sink {
                scope: Scope {
                    defines: &defines,
                    macros: &macros,
                },
                design: &mut design,
                prelude,
            };
            noise.statement(&top, &mut lines, &mut sink)?;
            continue;
        }
        if line.starts_with("DEFINE") {
            let Some((k, v)) = parse_define(line) else {
                // the original's DEFINE patterns do not take it: an unrecognized line
                PARSE_WARNINGS.with(|w| {
                    let _ = writeln!(
                        w.borrow_mut(),
                        "Warning: Unrecognized syntax on line {line_no}: {line}"
                    );
                });
                continue;
            };
            prelude.push_str(&format!("Defined: {k} = {v}\n"));
            match defines.iter_mut().find(|(dk, _)| *dk == k) {
                Some(slot) => slot.1 = v,
                None => defines.push((k, v)),
            }
            continue;
        }
        if line.starts_with("MACRO") {
            let (name, params) = parse_macro_header(line)?;
            let mut body = Vec::new();
            let mut depth = 0usize;
            loop {
                let Some(inner) = lines.next() else {
                    jar_error(&format!(
                        "Macro definition '{name}' starting at line {line_no} is missing 'end' statement"
                    ));
                    return None;
                };
                let l = inner.text.as_str();
                // Loops and blocks inside the body keep their own `end` (the original cut the
                // macro at the first one).
                if parse_for_header(l).is_some()
                    || parse_with_header(l).is_some()
                    || parse_block_header(l).is_some()
                {
                    depth += 1;
                } else if l.eq_ignore_ascii_case("endmacro") || close_kind(l).is_some() {
                    if depth == 0 {
                        break;
                    }
                    depth -= 1;
                }
                body.push(inner);
            }
            prelude.push_str(&format!("Defined Macro: {name}\n"));
            macros.insert(name.clone(), Macro { name, params, body });
            continue;
        }
        if let Some((name, args)) = split_invocation(line)
            && let Some(m) = macros.get(name)
        {
            let scope = Scope {
                defines: &defines,
                macros: &macros,
            };
            expand_macro(&scope, m, args, line_no, &[], &mut ops)?;
            continue;
        }
        if let Some((word, rest)) = route::keyword(line) {
            if let Err(e) = design.line(word, rest, line_no) {
                set_fail(format!("{}\n", paint(RED, &format!("Error: {e}"))));
                return None;
            }
            continue;
        }
        let scope = Scope {
            defines: &defines,
            macros: &macros,
        };
        if let Some(name) = loop_control(line) {
            ops.push(loop_control_op(name, line_no));
            continue;
        }
        let text = scope.apply(line)?;
        if let Some(assigns) = parse_with_header(line) {
            let locals = parse_with_assigns(assigns, line_no)?;
            let mut body: Vec<Line> = Vec::new();
            let mut depth = 0usize;
            loop {
                let Some(inner) = lines.next() else {
                    jar_error(&format!(
                        "WITH block starting at line {line_no} is missing 'end' statement"
                    ));
                    return None;
                };
                reading(&inner);
                let l = inner.text.as_str();
                if parse_for_header(l).is_some() || parse_with_header(l).is_some() {
                    depth += 1;
                } else if let Some(closes) = close_kind(l) {
                    if depth == 0 {
                        // `end` or `endwith` closes the block; the other closers do not
                        if closes.is_none_or(|w| w == Blk::With) {
                            break;
                        }
                        return None;
                    }
                    depth -= 1;
                } else if parse_block_header(l).is_some()
                    || matches!(
                        l.split(|c: char| !c.is_ascii_alphanumeric() && c != '_')
                            .next()
                            .map(str::to_ascii_lowercase)
                            .as_deref(),
                        Some("if" | "while" | "with" | "macro")
                    )
                {
                    // blocks of other kinds inside a WITH stay on the original
                    return None;
                }
                body.push(inner);
            }
            let _nest = Nest::enter(line_no)?;
            expand_body(&scope, &body, &locals, &mut ops)?;
            continue;
        }
        if let Some((var, spec)) = parse_for_header(&text) {
            EOF_HIT.with(|e| e.set(false));
            let Some(body) = collect_for_body(&scope, &mut lines, &[]) else {
                if EOF_HIT.with(std::cell::Cell::get) {
                    jar_error(&format!(
                        "For loop starting at line {line_no} is missing 'end' statement"
                    ));
                }
                return None;
            };
            expand_for(&scope, &top, var.as_deref(), &spec, &body, &[], &mut ops)?;
            continue;
        }
        if let Some((cond_text, is_while)) = parse_block_header(&text) {
            let cond = cond_or_never(cond_text)?;
            let mut body_lines: Vec<Line> = Vec::new();
            let mut open_blocks = vec![if is_while { Blk::While } else { Blk::If }];
            loop {
                let Some(inner) = lines.next() else {
                    let kind = if is_while {
                        "While loop"
                    } else {
                        "Conditional"
                    };
                    jar_error(&format!(
                        "{kind} starting at line {line_no} is missing 'end' statement"
                    ));
                    return None;
                };
                reading(&inner);
                let processed = Line {
                    no: inner.no,
                    text: scope.apply(&inner.text)?,
                };
                if let Some(closes) = close_kind(&processed.text) {
                    let top = *open_blocks.last()?;
                    // an `endfor` with no loop open is an ordinary line
                    let no_loop = closes == Some(Blk::For) && !open_blocks.contains(&Blk::For);
                    if closes.is_none_or(|w| w == top) {
                        open_blocks.pop();
                        if open_blocks.is_empty() {
                            break;
                        }
                    } else if open_blocks.len() > 1 && !no_loop {
                        // an inner block closed by the wrong word
                        if open_blocks.contains(&Blk::For) {
                            return None;
                        }
                        let kind = if is_while { "while" } else { "conditional" };
                        jar_error(&format!(
                            "Invalid syntax within the {kind} block starting at line {line_no}"
                        ));
                        return None;
                    } else {
                        // a stray closer of another kind is an ordinary line to the original
                        body_lines.push(processed);
                        continue;
                    }
                } else if let Some((_, w)) = parse_block_header(&processed.text) {
                    open_blocks.push(if w { Blk::While } else { Blk::If });
                } else if parse_for_header(&processed.text).is_some() {
                    open_blocks.push(Blk::For);
                }
                if unsupported_in_block(&processed.text) {
                    return None;
                }
                body_lines.push(processed);
            }
            ops.push(block_op(is_while, cond_text, cond, &body_lines, line_no)?);
            continue;
        }
        if unsupported_in_loop(&text) {
            return None;
        }
        let written = expand_alias(&text, line_no)?.into_owned();
        let text = with_two_lists(&written, line_no)?.into_owned();
        match parse_gate_line(&text, line_no) {
            Some(mut op) => {
                relabel_one_list(&mut op, &written, &text);
                ops.push(op);
                STATEMENTS.with(|s| {
                    if let Some(s) = s.borrow_mut().last_mut() {
                        s.plain = true;
                    }
                });
            }
            None if PARSE_ERROR.with(|e| e.borrow().is_some()) => return None,
            None if is_unrecognized(&text) || !gate_shaped(&text) => {
                PARSE_WARNINGS.with(|w| {
                    let _ = writeln!(
                        w.borrow_mut(),
                        "Warning: Unrecognized syntax on line {line_no}: {text}"
                    );
                });
            }
            None => {
                if PARSE_ERROR.with(|e| e.borrow().is_none()) {
                    explain_bad_gate_line(&text, line_no);
                }
                return None;
            }
        }
    }
    let qubits = max_qubit(&ops).map_or(1, |m| m + 1);
    if qubits > max_qubits_allowed() {
        set_fail(format!(
            "{}\n",
            paint(
                RED,
                &format!(
                    "Error: The circuit uses {qubits} qubits; at most {} are supported",
                    max_qubits_allowed()
                )
            )
        ));
        return None;
    }
    noise.extra(&mut noise::Sink {
        scope: Scope {
            defines: &defines,
            macros: &macros,
        },
        design: &mut design,
        prelude,
    })?;
    // routing SWAPs of a chip are steps the times of `CNOT` lines are also for
    noise.check(&ops, qubits, design.has_chip() || outside)?;
    if let Some((chip, line)) = noise.chip_used()
        && !design.has_chip()
    {
        design.set_chip(chip.chip(), line.unwrap_or(0));
    }
    let written: Vec<Line> = Lines::new(&src, origin).collect();
    let design = match design.finish(
        outside,
        &defines,
        qubits,
        written.iter().map(|l| l.text.as_str()),
    ) {
        Ok(d) => d,
        Err(e) => {
            set_fail(format!("{}\n", paint(RED, &format!("Error: {e}"))));
            return None;
        }
    };
    // routing SWAPs matter to the noise when they can go wrong or take time
    noise.noise.routing = design.noise.positive() || noise.noise.timed;
    let warnings = PARSE_WARNINGS.with(|w| std::mem::take(&mut *w.borrow_mut()));
    let mut circuit = Circuit {
        noise: noise.noise,
        rules: noise.rules,
        ops,
        qubits,
        registers: Vec::new(),
        prelude: std::mem::take(prelude),
        warnings,
        design,
    };
    if (0..circuit.qubits).any(|q| circuit.relaxation(q, 0).is_some()) {
        let times = circuit.times_used();
        let _ = writeln!(circuit.prelude, "{times}");
    }
    Some(circuit)
}

// ---- State vector ------------------------------------------------------------------------------

#[derive(Clone)]
struct State {
    n: usize,
    amps: Vec<C>,
}

impl State {
    /// Memory of one amplitude.
    const BYTES: usize = std::mem::size_of::<C>();

    /// Takes over `other`'s amplitudes (of as many qubits) in the memory it has.
    fn copy_from(&mut self, other: &State) {
        self.amps.copy_from_slice(&other.amps);
    }

    /// `QuantumMeasurement.partialMeasurement`: sample, collapse, renormalize; returns the
    /// value `determineMeasuredValue` reports.
    fn measure(&mut self, q: usize, rng: &mut Rng) -> u8 {
        let bit = self.bit(q);
        let zero_prob: f64 = self
            .amps
            .iter()
            .enumerate()
            .filter(|(i, _)| i & bit == 0)
            .map(|(_, a)| a.mag2())
            .sum();
        let to_zero = rng.next_f64() < zero_prob;
        for (i, a) in self.amps.iter_mut().enumerate() {
            if (i & bit != 0) == to_zero {
                *a = C::ZERO;
            }
        }
        self.normalize();
        let (mut p0, mut p1) = (0.0f64, 0.0f64);
        for (i, a) in self.amps.iter().enumerate() {
            if i & bit != 0 {
                p1 += a.mag2();
            } else {
                p0 += a.mag2();
            }
        }
        u8::from(p1 > p0)
    }

    /// `QuantumState.normalize` (f64 scale; the original used f32), skipped when already within epsilon of 1.
    fn normalize(&mut self) {
        const EPS: f64 = 0.5e-8;
        let norm_sq: f64 = self.amps.iter().map(|a| a.mag2()).sum();
        if norm_sq > EPS * EPS && (norm_sq - 1.0).abs() > EPS {
            let norm = norm_sq.sqrt();
            if norm > 0.0 {
                let inv = 1.0f64 / norm;
                for a in &mut self.amps {
                    a.re *= inv;
                    a.im *= inv;
                }
            }
        }
    }

    fn zero(n: usize) -> Self {
        let mut amps = vec![C::ZERO; 1 << n];
        amps[0] = C::ONE;
        State { n, amps }
    }

    fn bit(&self, q: usize) -> usize {
        1 << (self.n - 1 - q)
    }

    fn apply(&mut self, op: &Op) {
        if op.measure {
            return;
        }
        if op.gate == "SWAP" {
            let cmask: usize = op.controls.iter().map(|&q| self.bit(q)).sum();
            let (a, b) = (self.bit(op.targets[0]), self.bit(op.targets[1]));
            kernels::swap(&mut self.amps, a, b, cmask);
            return;
        }
        if let Some(big) = &op.big {
            self.apply_big(op, big);
            return;
        }
        for &t in &op.targets {
            self.apply_target(op, t);
        }
    }

    /// A `2^k x 2^k` matrix across `k` targets (lowest qubit = most significant bit).
    fn apply_big(&mut self, op: &Op, m: &[C]) {
        let k = op.targets.len();
        let dim = 1usize << k;
        let cmask: usize = op.controls.iter().map(|&q| self.bit(q)).sum();
        // The original lays the matrix out by ascending qubit index, whatever order was written.
        let mut sorted = op.targets.clone();
        sorted.sort_unstable();
        let tbits: Vec<usize> = sorted.iter().map(|&q| self.bit(q)).collect();
        let all: usize = tbits.iter().sum();
        let mut idx = vec![0usize; dim];
        for (j, slot) in idx.iter_mut().enumerate() {
            *slot = tbits
                .iter()
                .enumerate()
                .filter(|(p, _)| j >> (k - 1 - p) & 1 == 1)
                .map(|(_, b)| b)
                .sum();
        }
        kernels::dense(&mut self.amps, m, &idx, all, cmask);
    }

    /// The op's single-qubit matrix on one target (with its controls).
    fn apply_target(&mut self, op: &Op, t: usize) {
        let cmask: usize = op.controls.iter().map(|&q| self.bit(q)).sum();
        let Some(m) = op.mat.or_else(|| gate_matrix(&op.gate)) else {
            return;
        };
        self.matrix(&m, t, cmask);
    }

    fn matrix(&mut self, m: &Mat2, t: usize, cmask: usize) {
        let tb = self.bit(t);
        kernels::single(&mut self.amps, m, tb, cmask);
    }

    /// Amplitude damping of strength `gamma` on `t`, for a draw `r` in [0, 1): with chance
    /// `gamma P(1)` the qubit decays (|1> becomes |0>); otherwise the state is what "no decay
    /// seen" leaves, |1> scaled by `sqrt(1 - gamma)`. Renormalized either way, so the average
    /// over the draws is the amplitude damping channel of `density.rs`.
    fn damp(&mut self, r: f64, gamma: f64, t: usize) -> Damped {
        // in every block, the first half has the qubit at |0> and the second at |1>
        let half = self.bit(t);
        let (mut w0, mut w1) = (0.0f64, 0.0f64);
        for block in self.amps.chunks_exact(2 * half) {
            let (zero, one) = block.split_at(half);
            w0 += zero.iter().map(|a| a.mag2()).sum::<f64>();
            w1 += one.iter().map(|a| a.mag2()).sum::<f64>();
        }
        if w1 == 0.0 {
            return Damped::Nothing;
        }
        let p1 = w1 / (w0 + w1);
        let decays = 1.0 - r <= gamma * p1;
        let left = if decays { w1 } else { w0 + (1.0 - gamma) * w1 };
        let to0 = 1.0 / left.sqrt();
        let to1 = to0 * (1.0 - gamma).sqrt();
        for block in self.amps.chunks_exact_mut(2 * half) {
            let (zero, one) = block.split_at_mut(half);
            for (a0, a1) in zero.iter_mut().zip(one) {
                (*a0, *a1) = if decays {
                    (a1.scale(to0), C::ZERO)
                } else {
                    (a0.scale(to0), a1.scale(to1))
                };
            }
        }
        if decays {
            Damped::Decayed
        } else if p1 > 1e-12 && 1.0 - p1 > 1e-12 {
            Damped::Leaned
        } else {
            Damped::Nothing
        }
    }
}

/// What amplitude damping did to a qubit.
enum Damped {
    /// |1> became |0>.
    Decayed,
    /// No decay, which makes |0> more likely than before.
    Leaned,
    /// The qubit was |0>, or |1> and did not decay: the state is the same.
    Nothing,
}

// ---- draw --------------------------------------------------------------------------------------

impl Session<'_> {
    /// `noise`: the report of `cliq noise` for the circuit shown. The session is untouched.
    fn noise_report(&mut self) {
        let options = noise_report::Options {
            seed: tools::default_seed(),
            progress: true,
            ..noise_report::Options::default()
        };
        match noise_report::report(self.circuit, options) {
            Ok(r) => {
                for l in r.text().lines() {
                    self.println(l);
                }
            }
            Err(e) => {
                let _ = writeln!(self.err, "{}", paint(RED, &format!("Error: {e}")));
            }
        }
    }

    /// `draw [width]`: the whole circuit (applied steps solid, the rest dotted), wrapped to the
    /// width and coloured when the output is a terminal (see `draw.rs`).
    fn draw(&mut self, width: Option<usize>) {
        let circuit = self.circuit;
        if circuit.ops.is_empty() {
            self.println("No operations in circuit.");
            return;
        }
        if let Some(why) = draw::too_big(circuit) {
            self.println(&warning(&why));
            return;
        }
        let style = draw::Style {
            width: draw::width(width),
            color: draw::color(),
        };
        let text = draw::render(circuit, self.step, &style);
        self.out.push_str(&text);
    }
}

// ---- Randomness and shots ---------------------------------------------------------------------

/// Seed of the noisy `run <shots>` sampler at the prompt without `CLIQ_SEED`.
const NOISY_SHOTS_SEED: u64 = 0x00c0_ffee_5eed_0042;

/// xorshift64*; seeded from the clock, or from `CLIQ_SEED` when set.
#[derive(Clone)]
struct Rng(u64);

impl Rng {
    fn new() -> Self {
        let seed = tools::env_seed().unwrap_or_else(|| {
            let t = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(1, |d| d.as_nanos() as u64);
            t ^ (u64::from(std::process::id()) << 32)
        });
        Rng(seed | 1)
    }

    fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    fn next_f64(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 / (1u64 << 53) as f64
    }
}

/// `java.util.Random` (48-bit LCG): the original seeds its shared generator with 42, and the
/// noiseless `run <shots>` path draws from it, so counts are reproducible below 1000 shots.
#[derive(Clone)]
struct JavaRandom(u64);

impl JavaRandom {
    const MASK: u64 = (1 << 48) - 1;

    fn new(seed: u64) -> Self {
        JavaRandom((seed ^ 0x5_DEEC_E66D) & Self::MASK)
    }

    fn next(&mut self, bits: u32) -> i64 {
        self.0 = (self.0.wrapping_mul(0x5_DEEC_E66D).wrapping_add(0xB)) & Self::MASK;
        (self.0 >> (48 - bits)) as i64
    }

    /// `Random.nextInt(bound)` for a bound that is not a power of two.
    fn next_int(&mut self, bound: i32) -> i32 {
        loop {
            let bits = self.next(31) as i32;
            let val = bits % bound;
            if bits.wrapping_sub(val).wrapping_add(bound - 1) >= 0 {
                return val;
            }
        }
    }

    fn next_double(&mut self) -> f64 {
        (((self.next(26)) << 27) + self.next(27)) as f64 / (1u64 << 53) as f64
    }
}

/// Java `String.hashCode`.
fn java_hash(s: &str) -> i32 {
    s.chars()
        .fold(0i32, |h, c| h.wrapping_mul(31).wrapping_add(c as i32))
}

/// Keys in `HashMap<String, _>` iteration order for the given first-seen order.
fn hashmap_order(keys: &[String]) -> Vec<usize> {
    let mut cap = 16usize;
    while keys.len() as f64 > cap as f64 * 0.75 {
        cap *= 2;
    }
    let mut idx: Vec<usize> = (0..keys.len()).collect();
    idx.sort_by_key(|&i| {
        let h = java_hash(&keys[i]) as u32;
        (((h ^ (h >> 16)) as usize) & (cap - 1), i)
    });
    idx
}

fn pad_right(s: &str, w: usize) -> String {
    let n = s.chars().count();
    format!("{s}{}", " ".repeat(w.saturating_sub(n)))
}

fn pad_left(s: &str, w: usize) -> String {
    let n = s.chars().count();
    format!("{}{s}", " ".repeat(w.saturating_sub(n)))
}

// ---- REPL --------------------------------------------------------------------------------------

struct Session<'a> {
    circuit: &'a Circuit,
    state: State,
    /// The next op to run, as an index into the circuit's ops (every command counts ops).
    step: usize,
    /// What `backward` returns to, the newest last (kept below `HISTORY_MAX_QUBITS` qubits, and
    /// at most `history_room` of them).
    history: std::collections::VecDeque<Undo>,
    /// Printed text not written out yet; a long command writes it in pieces (`flush`).
    out: String,
    rng: Rng,
    /// Draws the shots of `run <shots>` without noise, for some numbers of shots.
    java_rng: JavaRandom,
    /// The executor's own `Random(42)` that drives noise events, damping included: with a
    /// second generator of the same seed, damping would follow the other noise.
    noise_rng: JavaRandom,
    /// Measurement outcomes so far (what `if` conditions read); cleared by `reset`.
    meas: Outcomes,
    /// Passes done so far of the `while` at `step` (zero anywhere else).
    passes: usize,
    /// What the session writes to stderr (loop-control warnings).
    err: String,
    /// Nobody reads the output any more (`cliq FILE | head`): the session prints nothing more
    /// and ends.
    closed: bool,
    /// Seed of the noisy-shot sampler (from `--seed` or `CLIQ_SEED`; else `NOISY_SHOTS_SEED`
    /// at the prompt).
    shot_seed: u64,
    /// A run nobody watches (`--json`, `--expect`, `cliq check`, the Python API): stepping
    /// keeps no undo history and writes no text, so a gate costs only its own work instead of
    /// also formatting the whole state vector. The gates, noise and measurements are the same.
    quiet: bool,
    /// How a `frun` of 12 to 19 qubits started, to rebuild its history on demand.
    replay: Option<Box<Replay>>,
    /// When each qubit is free again (`NOISE T1`, `T2`, `IDLE`).
    clock: Option<Box<channels::Clock>>,
    /// A dry pass of a noisy shot: the errors are drawn and the state is left alone.
    dry: bool,
    /// The dry pass drew an error.
    hit: bool,
}

/// The session before a forward step, for `backward`: everything the next step reads, except the
/// random generators, so measuring again draws again. The step number is kept because a step does
/// not always move it by one (`break`, `continue`, a pass of a `while`).
struct Undo {
    step: usize,
    state: State,
    meas: Outcomes,
    passes: usize,
    clock: Option<Box<channels::Clock>>,
}

/// Where a `frun` started (see `Session::materialize`).
struct Replay {
    start: Undo,
    rng: Rng,
    noise_rng: JavaRandom,
}

/// What sampled runs of a circuit gave, shot by shot.
struct Shots {
    /// The basis state of the qubits at the end.
    samples: Vec<usize>,
    /// The bits of an OpenQASM program that measures into some; empty for every other circuit.
    records: Records,
}

/// The bits of a program after every shot, as text (see `registers_text`). There can be millions
/// of shots and only a few different texts, so each is kept once.
#[derive(Default)]
struct Records {
    /// Every text seen, with its number.
    texts: std::collections::HashMap<String, usize>,
    /// The number of each shot's text.
    shots: Vec<usize>,
}

impl Records {
    fn push(&mut self, text: String) {
        let next = self.texts.len();
        self.shots.push(*self.texts.entry(text).or_insert(next));
    }

    /// The texts by number.
    fn texts(&self) -> Vec<&str> {
        let mut texts = vec![""; self.texts.len()];
        for (text, &i) in &self.texts {
            texts[i] = text;
        }
        texts
    }
}

/// How often each value comes up, in the order they first do.
fn tally<T: Copy + Eq + std::hash::Hash>(values: impl Iterator<Item = T>) -> Vec<(T, usize)> {
    let mut seen: Vec<(T, usize)> = Vec::new();
    let mut at = std::collections::HashMap::new();
    for v in values {
        let slot = *at.entry(v).or_insert_with(|| {
            seen.push((v, 0));
            seen.len() - 1
        });
        seen[slot].1 += 1;
    }
    seen
}

/// Whether every error a noisy run of the circuit can draw is a Pauli whose chance does not
/// depend on the state, and nothing in it measures or branches. Up to 24 qubits, as the shots
/// without an error then keep a table of 2^n numbers.
fn pauli_only(circuit: &Circuit) -> bool {
    circuit.qubits <= 24
        && !circuit.noise.chip
        && !has_measure(&circuit.ops)
        && circuit.ops.iter().all(|o| {
            o.cond.is_none()
                && (o.info.is_some()
                    || channels::qubits_of(o).iter().all(|&q| {
                        circuit.noise_on(o, q).damp <= 0.0
                            && circuit.channels(o, 1, q).next().is_none()
                    }) && circuit.channels(o, 2, usize::MAX).next().is_none())
        })
        && (0..circuit.qubits).all(|q| {
            circuit
                .relaxation(q, 0)
                .is_none_or(|(t1, _)| t1.is_infinite())
        })
}

/// Smallest circuit `frun` fuses (smaller ones take microseconds either way).
const FRUN_FUSE_FROM: usize = 12;

/// How much printed text piles up before it is written out: the state of 20 qubits is 90 MB of
/// text, and `run` prints it after every gate.
const OUT_CHUNK: usize = 1 << 16;

/// What a `break`/`continue` hands to the code running its loop.
#[derive(Clone, Copy, PartialEq)]
enum Flow {
    Break,
    Continue,
}

#[derive(Clone, Copy)]
struct Signal {
    flow: Flow,
    loop_id: u32,
}

/// The signal a `break`/`continue` op raises (none outside a loop).
fn op_signal(op: &Op) -> Option<Signal> {
    let flow = match op.gate.as_str() {
        "BREAK" => Flow::Break,
        "CONTINUE" => Flow::Continue,
        _ => return None,
    };
    Some(Signal {
        flow,
        loop_id: op.loop_id?,
    })
}

/// Where a list of ops goes on after op `i` raised `sig`: past the rest of the iteration
/// (`continue`) or of the whole loop (`break`), when that `for` is unrolled in this list.
/// `None`: the loop is not in this list (a `while`, or a loop around the list), pass it up.
fn resume_at(ops: &[Op], i: usize, sig: Signal) -> Option<usize> {
    let &tag = ops[i].loops.iter().find(|(l, _)| *l == sig.loop_id)?;
    let inside = |o: &Op| match sig.flow {
        Flow::Break => o.loops.iter().any(|t| t.0 == tag.0),
        Flow::Continue => o.loops.contains(&tag),
    };
    Some(
        ops[i + 1..]
            .iter()
            .position(|o| !inside(o))
            .map_or(ops.len(), |p| i + 1 + p),
    )
}

/// A `while` body's signal: `Some(true)` leaves the loop, `Some(false)` goes on with it,
/// `None` belongs to another loop.
fn while_signal(c: &CondOp, sig: Signal) -> Option<bool> {
    (c.loop_id == Some(sig.loop_id)).then_some(sig.flow == Flow::Break)
}

/// A list of ops on a bare state (a whole circuit or a block body); a signal for a loop outside
/// the list comes back.
fn run_plain(st: &mut State, meas: &mut Outcomes, ops: &[Op], rng: &mut Rng) -> Option<Signal> {
    let mut i = 0;
    while i < ops.len() {
        if let Some(sig) = exec_plain(st, meas, &ops[i], rng) {
            match resume_at(ops, i, sig) {
                Some(j) => {
                    i = j;
                    continue;
                }
                None => return Some(sig),
            }
        }
        i += 1;
    }
    None
}

/// Gate or measurement on a bare state, recording outcomes.
fn exec_plain(st: &mut State, meas: &mut Outcomes, op: &Op, rng: &mut Rng) -> Option<Signal> {
    if op.info.is_some() {
        return None;
    }
    if let Some(c) = &op.cond {
        let mut iter = 0;
        while c.cond.eval(meas) && iter < WHILE_MAX_ITER {
            if let Some(sig) = run_plain(st, meas, &c.body, rng) {
                match while_signal(c, sig) {
                    Some(true) => break,
                    Some(false) => {}
                    None => return Some(sig),
                }
            }
            iter += 1;
            if !c.is_while {
                break;
            }
        }
        return None;
    }
    if is_loop_control_gate(&op.gate) {
        return op_signal(op);
    }
    if op.measure {
        for (k, &t) in op.targets.iter().enumerate() {
            let v = st.measure(t, rng);
            meas.note(op, k, v);
        }
    } else {
        st.apply(op);
    }
    None
}

impl Session<'_> {
    /// The ops of a body in order, each announced with `arrow` when `verbose`; a `break` or
    /// `continue` skips to where its loop goes on, or comes back when the loop is not here.
    fn exec_body(&mut self, body: &[Op], verbose: bool, arrow: &str) -> Option<Signal> {
        let mut i = 0;
        while i < body.len() {
            let b = &body[i];
            if verbose {
                self.println(&format!("{arrow} {}", b.label()));
            }
            if let Some(sig) = self.exec(b, verbose) {
                match resume_at(body, i, sig) {
                    Some(j) => {
                        i = j;
                        continue;
                    }
                    None => return Some(sig),
                }
            }
            i += 1;
        }
        None
    }

    /// Runs one op with the noise the circuit sets (a gate, a measurement, or a whole block),
    /// recording outcomes; prints measurements and noise events only when `verbose`.
    fn exec(&mut self, op: &Op, verbose: bool) -> Option<Signal> {
        if let Some(msg) = &op.info {
            if verbose {
                self.println(&format!("  {msg}"));
            }
            // a routing SWAP under `NOISE SWAP`/`LINK`: the qubits it moved may be hit, and
            // it takes time
            let timed = self.circuit.noise.routing && channels::is_routing_step(op);
            let start = timed
                .then(|| self.begin(&op.targets, op.chip_step, verbose))
                .flatten();
            if let Some(&p) = op.params.first() {
                for &t in &op.targets {
                    self.swap_error(p, t, verbose);
                }
            }
            self.chip_errors(op, verbose);
            self.end_step(op, start, verbose);
            return None;
        }
        if let Some(c) = &op.cond {
            // a block inside a block: runs its body while (or if) the condition holds; an `if`
            // announces its body the way the original does
            let mut iter = 0;
            while c.cond.eval(&self.meas) && iter < WHILE_MAX_ITER {
                self.wait_for_outcomes();
                if verbose && !c.is_while {
                    self.println(&format!(
                        "  [if] Executing {} operation(s) inside conditional...",
                        c.body.len()
                    ));
                }
                let arrow = if c.is_while {
                    "      ->"
                } else {
                    "    [if] ->"
                };
                if let Some(sig) = self.exec_body(&c.body, verbose, arrow) {
                    match while_signal(c, sig) {
                        Some(true) => break,
                        Some(false) => {}
                        None => return Some(sig),
                    }
                }
                iter += 1;
                if !c.is_while {
                    break;
                }
            }
            return None;
        }
        if is_loop_control_gate(&op.gate) {
            let (word, msg) = if op.gate == "BREAK" {
                ("break", "Breaking out of loop")
            } else {
                ("continue", "Continuing to next iteration")
            };
            if verbose {
                self.println(&format!("  [{word}] {msg}"));
            }
            if op.loop_id.is_some() {
                return op_signal(op);
            }
            let name = if op.gate == "BREAK" {
                "Break"
            } else {
                "Continue"
            };
            let _ = writeln!(
                self.err,
                "\u{26a0}\u{fe0f}  {name} statement outside of loop - ignoring"
            );
            return None;
        }
        if op.measure {
            let start = self.begin(&op.targets, op.chip_step, verbose);
            for (k, &t) in op.targets.iter().enumerate() {
                let v = self.state.measure(t, &mut self.rng);
                let v = self.misread(t, op.chip_step, v, verbose);
                if verbose {
                    self.println(&format!("  Measured qubit [{t}] = {v}"));
                }
                self.meas.note(op, k, v);
            }
            self.end_step(op, start, verbose);
            return None;
        }
        // A gate's noise hits each of its qubits once: the targets as written, then the
        // controls (`density.rs` keeps the same order).
        let start = if self.circuit.noise.timed {
            self.begin(&channels::qubits_of(op), op.chip_step, verbose)
        } else {
            None
        };
        let across = op.gate == "SWAP" || op.big.is_some();
        if across && !self.dry {
            self.state.apply(op);
        }
        for &t in &op.targets {
            if !across {
                // the gate on the next target commutes with this one's noise
                if !self.dry {
                    self.state.apply_target(op, t);
                }
            }
            self.noise_after(op, t, verbose);
            if !across {
                self.joint_noise(op, t, verbose);
            }
        }
        if !op.split {
            for &c in &op.controls {
                self.noise_after(op, c, verbose);
            }
        }
        if across && let Some(&t) = op.targets.first() {
            self.joint_noise(op, t, verbose);
        }
        self.chip_errors(op, verbose);
        self.end_step(op, start, verbose);
        None
    }

    /// A block reads outcomes: nothing in it starts before they are there.
    fn wait_for_outcomes(&mut self) {
        if let Some(c) = &mut self.clock {
            c.barrier();
        }
    }

    /// Before a step on `qubits`: the noise of the time they waited for it. Returns when the
    /// step starts, when the circuit is on a clock.
    fn begin(&mut self, qubits: &[usize], step: u32, verbose: bool) -> Option<(f64, u64)> {
        if !self.circuit.noise.timed || qubits.is_empty() {
            return None;
        }
        let n = self.circuit.qubits;
        let clock = self
            .clock
            .get_or_insert_with(|| Box::new(channels::Clock::new(n)));
        let start = clock.start(qubits);
        for &q in qubits {
            self.idle_until(q, start, step, verbose);
        }
        Some(start)
    }

    /// The step is done: its qubits relax for as long as it took.
    fn end_step(&mut self, op: &Op, start: Option<(f64, u64)>, verbose: bool) {
        let Some(start) = start else {
            return;
        };
        let dt = self.circuit.duration(op);
        let qubits = channels::qubits_of(op);
        // a readout reports the qubit as it was when it collapsed
        if !op.measure {
            for &q in &qubits {
                self.relax(q, dt, op.chip_step, verbose);
            }
        }
        if let Some(c) = &mut self.clock {
            c.done(&qubits, start, dt, op.measure);
        }
    }

    /// Qubit `q` waits until `to`: it relaxes for that time, and each idle layer may hit it.
    fn idle_until(&mut self, q: usize, to: (f64, u64), step: u32, verbose: bool) {
        let Some(clock) = &mut self.clock else {
            return;
        };
        let (dt, layers) = clock.wait(q, to);
        self.relax(q, dt, step, verbose);
        let p = self.circuit.idle(q);
        if p <= 0.0 || layers == 0 {
            return;
        }
        if self.noise_rng.next_double() >= channels::idle_chance(p, layers) {
            return;
        }
        let c = ["X", "Y", "Z"][self.noise_rng.next_int(3) as usize];
        self.pauli(c, q);
        self.println_if(verbose, &format!("  [idle] Applied {c} on qubit [{q}]"));
    }

    /// `NOISE T1`/`T2` over `dt` nanoseconds.
    fn relax(&mut self, q: usize, dt: f64, step: u32, verbose: bool) {
        let Some((t1, t2)) = self.circuit.relaxation(q, step) else {
            return;
        };
        let (gamma, pz) = channels::relaxation(dt, t1, t2);
        if gamma > 0.0 {
            // never in a dry pass: a circuit that damps has none
            let r = self.noise_rng.next_double();
            if let Damped::Decayed = self.state.damp(r, gamma, q) {
                self.println_if(verbose, &format!("  [relax] Qubit [{q}] decayed (T1)"));
            }
        }
        if pz > 0.0 && self.noise_rng.next_double() < pz {
            self.pauli("Z", q);
            self.println_if(verbose, &format!("  [relax] Applied Z on qubit [{q}] (T2)"));
        }
    }

    /// The errors of the chip's own gates that this step is made of.
    fn chip_errors(&mut self, op: &Op, verbose: bool) {
        let circuit = self.circuit;
        let chip = circuit.rules.chip.as_ref();
        let Some(step) = chip.and_then(|c| c.errors(op.chip_step)) else {
            return;
        };
        for &(q, p) in &step.dep1 {
            if self.noise_rng.next_double() >= p {
                continue;
            }
            let c = ["X", "Y", "Z"][self.noise_rng.next_int(3) as usize];
            self.pauli(c, q);
            self.println_if(verbose, &format!("  [chip] Applied {c} on qubit [{q}]"));
        }
        for &(a, b, p) in &step.dep2 {
            self.pauli_pair(p, [a, b], "chip", verbose);
        }
    }

    /// With chance `p`, one of the 15 two-qubit Paulis on `pair`.
    fn pauli_pair(&mut self, p: f64, pair: [usize; 2], tag: &str, verbose: bool) {
        if self.noise_rng.next_double() >= p {
            return;
        }
        let k = self.noise_rng.next_int(15) as usize + 1;
        let names = ["I", "X", "Y", "Z"];
        let (a, b) = (names[k >> 2], names[k & 3]);
        for (name, q) in [(a, pair[0]), (b, pair[1])] {
            if name != "I" {
                self.pauli(name, q);
            }
        }
        self.println_if(
            verbose,
            &format!(
                "  [{tag}] Applied {a}{b} on qubits [{},{}]",
                pair[0], pair[1]
            ),
        );
    }

    /// `NOISE DEP2` and two-qubit channels, after the gate on target `t`.
    fn joint_noise(&mut self, op: &Op, t: usize, verbose: bool) {
        let circuit = self.circuit;
        if !circuit.noise.joint {
            return;
        }
        let mut pair: Vec<usize> = match op.gate == "SWAP" || op.big.is_some() {
            true => channels::qubits_of(op),
            false => op.controls.iter().copied().chain([t]).collect(),
        };
        if pair.len() != 2 {
            return;
        }
        pair.sort_unstable();
        let p = circuit.dep2(op);
        // no number is drawn without a rate, as before
        if p > 0.0 {
            self.pauli_pair(p, [pair[0], pair[1]], "noise", verbose);
        }
        for (ch, p) in circuit.channels(op, 2, usize::MAX) {
            self.kraus(ch, p, &pair, verbose);
        }
    }

    /// One trajectory step of a `KRAUS:` channel that happens with chance `p`.
    fn kraus(&mut self, ch: &channels::Channel, p: f64, qubits: &[usize], verbose: bool) {
        if p < 1.0 && self.noise_rng.next_double() >= p {
            return;
        }
        let r = self.noise_rng.next_double();
        let bits: Vec<usize> = qubits.iter().map(|&q| self.state.bit(q)).collect();
        let k = ch.sample(&mut self.state.amps, &bits, r);
        let list: Vec<String> = qubits.iter().map(usize::to_string).collect();
        self.println_if(
            verbose,
            &format!(
                "  [channel] {}: operator {} on qubit [{}]",
                ch.name,
                k + 1,
                list.join(",")
            ),
        );
    }

    /// An error X, Y or Z on qubit `q`; a dry pass only notes it.
    fn pauli(&mut self, name: &str, q: usize) {
        if self.dry {
            self.hit = true;
        } else if let Some(m) = gate_matrix(name) {
            self.state.matrix(&m, q, 0);
        }
    }

    /// After the last step: the qubits that finished early wait for the others.
    fn finish(&mut self, verbose: bool) {
        let Some(clock) = &self.clock else {
            return;
        };
        let (end, waiting) = clock.end();
        for q in waiting {
            self.idle_until(q, end, 0, verbose);
        }
    }

    /// `NOISE MEAS_ERROR = p`: a readout error. The qubit has collapsed to `v`, but with
    /// chance p the result reported (and seen by `if`/`while`) is the other value.
    fn misread(&mut self, t: usize, step: u32, v: u8, verbose: bool) -> u8 {
        let p = self.circuit.readout(t, step)[usize::from(v)];
        if p <= 0.0 || self.noise_rng.next_double() >= p {
            return v;
        }
        let read = 1 - v;
        self.println_if(
            verbose,
            &format!(
                "  [meas-error] Qubit [{t}] is {v} but was read as {read} (p={})",
                java_double(p)
            ),
        );
        read
    }

    /// Depolarizing noise with chance `p` on a qubit a routing SWAP moved.
    fn swap_error(&mut self, p: f64, t: usize, verbose: bool) {
        if self.noise_rng.next_double() >= p {
            return;
        }
        let c = ["X", "Y", "Z"][self.noise_rng.next_int(3) as usize];
        self.pauli(c, t);
        self.println_if(
            verbose,
            &format!("  [swap-noise] Applied depolarizing {c} on qubit [{t}]"),
        );
    }

    fn noise_after(&mut self, op: &Op, t: usize, verbose: bool) {
        let nz = self.circuit.noise_on(op, t);
        for kind in 0..5 {
            self.noise_event(&nz, kind, t, verbose);
        }
        let circuit = self.circuit;
        if circuit.noise.joint {
            for (ch, p) in circuit.channels(op, 1, t) {
                self.kraus(ch, p, &[t], verbose);
            }
        }
    }

    /// 0 fidelity, 1 depolarizing, 2 phase flip, 3 bit flip, 4 amplitude damping.
    fn noise_event(&mut self, nz: &Noise, kind: usize, t: usize, verbose: bool) {
        let pauli = ["X", "Y", "Z"];
        let (msg, name): (String, Option<&str>) = match kind {
            0 => {
                if nz.fid >= 0.999_999 {
                    return;
                }
                let p = (2.0 * (1.0 - nz.fid)).min(1.0);
                if p <= 0.0 || self.noise_rng.next_double() >= p {
                    return;
                }
                let c = pauli[self.noise_rng.next_int(3) as usize];
                (
                    format!(
                        "  [fidelity] Applied Pauli {c} on qubit [{t}] (F={})",
                        java_double(nz.fid)
                    ),
                    Some(c),
                )
            }
            1 => {
                if nz.dep <= 0.0 || self.noise_rng.next_double() >= nz.dep {
                    return;
                }
                let c = pauli[self.noise_rng.next_int(3) as usize];
                (
                    format!("  [noise] Applied depolarizing {c} on qubit [{t}]"),
                    Some(c),
                )
            }
            2 => {
                if nz.phase <= 0.0 || self.noise_rng.next_double() >= nz.phase {
                    return;
                }
                (
                    format!(
                        "  [phase-flip] Applied Z on qubit [{t}] (p={})",
                        java_double(nz.phase)
                    ),
                    Some("Z"),
                )
            }
            3 => {
                if nz.bit <= 0.0 || self.noise_rng.next_double() >= nz.bit {
                    return;
                }
                (
                    format!(
                        "  [bit-flip] Applied X on qubit [{t}] (p={})",
                        java_double(nz.bit)
                    ),
                    Some("X"),
                )
            }
            _ => {
                if nz.damp <= 0.0 {
                    return;
                }
                let r = self.noise_rng.next_double();
                let what = match self.state.damp(r, nz.damp.min(1.0), t) {
                    // happens after almost every gate: no text for the shots
                    _ if !verbose => return,
                    Damped::Decayed => format!("Applied amplitude damping on qubit [{t}]"),
                    Damped::Leaned => format!("No decay on qubit [{t}], so |1> is less likely"),
                    Damped::Nothing => return,
                };
                (
                    format!("  [decoherence] {what} (p={})", java_double(nz.damp)),
                    None,
                )
            }
        };
        if let Some(c) = name {
            self.pauli(c, t);
        }
        self.println_if(verbose, &msg);
    }

    fn println_if(&mut self, verbose: bool, s: &str) {
        if verbose {
            self.println(s);
        }
    }

    fn println(&mut self, s: &str) {
        if self.quiet || self.closed {
            return;
        }
        self.out.push_str(s);
        self.out.push('\n');
        if self.out.len() >= OUT_CHUNK {
            self.flush();
        }
    }

    /// Writes out what is printed so far, so a long command shows its text as it goes and holds
    /// none of it.
    fn flush(&mut self) {
        self.closed |= !flush_output(&mut self.out, &mut self.err);
    }

    fn print_state(&mut self) {
        if self.quiet {
            return;
        }
        let mut empty = true;
        for i in 0..self.state.amps.len() {
            let a = self.state.amps[i];
            let p = a.mag2();
            if p > 1e-10 {
                empty = false;
                let bits = format!("{:0width$b}", i, width = self.state.n);
                self.println(&format!(
                    "  {WHITE}|{bits}\u{27E9}{RESET} : {BRIGHT_BLUE}{}{RESET} ({CYAN}P = {}{RESET})",
                    a.show(),
                    fmt_f(p, 6)
                ));
                if self.closed {
                    return;
                }
            }
        }
        if empty {
            let line = paint(DIM, "  (Zero vector)");
            self.println(&line);
        }
    }

    fn reset(&mut self) {
        self.replay = None;
        self.state = State::zero(self.circuit.qubits);
        self.step = 0;
        self.history.clear();
        self.meas = Outcomes::default();
        self.passes = 0;
        self.clock = None;
    }

    fn total(&self) -> usize {
        self.circuit.ops.len()
    }

    /// Keeps what `backward` needs to undo the step about to run.
    fn remember(&mut self) {
        if self.quiet || self.state.n >= HISTORY_MAX_QUBITS {
            return;
        }
        let full = self.history.len() >= history_room(self.state.n, self.circuit.bits());
        let oldest = if full { self.history.pop_front() } else { None };
        let now = match oldest {
            Some(mut undo) => {
                undo.step = self.step;
                undo.state.copy_from(&self.state);
                undo.meas.clone_from(&self.meas);
                undo.passes = self.passes;
                undo.clock.clone_from(&self.clock);
                undo
            }
            None => self.here(),
        };
        self.history.push_back(now);
    }

    /// Where the session stands, as `backward` restores it.
    fn here(&self) -> Undo {
        Undo {
            step: self.step,
            state: self.state.clone(),
            meas: self.meas.clone(),
            passes: self.passes,
            clock: self.clock.clone(),
        }
    }

    fn return_to(&mut self, undo: Undo) {
        self.step = undo.step;
        self.state = undo.state;
        self.meas = undo.meas;
        self.passes = undo.passes;
        self.clock = undo.clock;
    }

    fn step_forward(&mut self) {
        if self.step >= self.total() {
            self.println(&warning("End of circuit reached."));
            return;
        }
        self.materialize();
        let circuit = self.circuit;
        let op = &circuit.ops[self.step];
        self.remember();
        let head = format!(
            "{}{}",
            success(&format!(
                "--> Applying Step {}/{}: ",
                self.step + 1,
                self.total()
            )),
            info(&op.label())
        );
        self.println(&head);
        let mut advance = true;
        let mut signal = None;
        if let Some(c) = op.cond.as_ref().filter(|c| c.is_while) {
            // the count starts again unless this pass leads to another one
            let iter = std::mem::take(&mut self.passes);
            if !c.cond.eval(&self.meas) {
                self.println("While condition false; exiting loop.");
            } else if iter >= WHILE_MAX_ITER {
                self.println(&format!(
                    "While reached max iterations ({WHILE_MAX_ITER}); exiting loop to avoid infinite run."
                ));
            } else {
                self.println(&format!("  [while] Iteration {} starting...", iter + 1));
                self.wait_for_outcomes();
                let sig = self.exec_body(&c.body, true, "    [while] ->");
                match sig.map(|sig| (sig, while_signal(c, sig))) {
                    Some((_, Some(true))) => self.println("While loop left by break."),
                    Some((sig, None)) => signal = Some(sig),
                    Some((_, Some(false))) | None => {
                        self.passes = iter + 1;
                        advance = false;
                    }
                }
            }
        } else if let Some(c) = &op.cond {
            if c.cond.eval(&self.meas) {
                self.println(&format!("Condition met for {}", op.label()));
                self.println(&format!(
                    "  [if] Executing {} operation(s) inside conditional...",
                    c.body.len()
                ));
                self.wait_for_outcomes();
                signal = self.exec_body(&c.body, true, "    [if] ->");
            } else {
                self.println(&format!("Condition not met for {}", op.label()));
            }
        } else {
            signal = self.exec(op, true);
        }
        if let Some(to) = signal.and_then(|sig| resume_at(&circuit.ops, self.step, sig)) {
            self.step = to;
        } else if advance {
            self.step += 1;
        }
        if self.step >= self.total() {
            self.finish(true);
        }
        self.println(&info("New State Vector:"));
        self.print_state();
    }

    fn step_backward(&mut self) {
        self.materialize();
        let Some(undo) = self.history.pop_back() else {
            let n = self.state.n;
            // a pass of a `while` is a step that leaves the step number where it was
            let msg = if self.step == 0 && self.passes == 0 {
                "Already at the start of the circuit.".to_string()
            } else if n >= HISTORY_MAX_QUBITS {
                "Cannot step back: from 20 qubits up CLIQ keeps no earlier states. Type 'reset' to start again.".to_string()
            } else {
                format!(
                    "Cannot step back further: at {n} qubits CLIQ keeps the last {} states. Type 'reset' to start again.",
                    history_room(n, self.circuit.bits())
                )
            };
            self.println(&warning(&msg));
            return;
        };
        self.return_to(undo);
        let circuit = self.circuit;
        let head = format!(
            "{}{}",
            paint(YELLOW, &format!("<-- Reverting Step {}: ", self.step + 1)),
            info(&circuit.ops[self.step].label())
        );
        self.println(&head);
        self.println(&info("Restored State Vector:"));
        self.print_state();
    }

    fn print_current(&mut self) {
        let total = self.total();
        let l = format!(
            "{}{}",
            info("Current step: "),
            highlight(&format!("{}/{}", self.step + 1, total))
        );
        self.println(&l);
        if self.step < total {
            let circuit = self.circuit;
            let l = format!(
                "{}{}",
                info("Next operation: "),
                info(&circuit.ops[self.step].label())
            );
            self.println(&l);
        } else {
            self.println(&warning("At end of circuit."));
        }
        self.println(&info("State Vector:"));
        self.print_state();
    }

    fn run_all(&mut self) {
        let l = format!(
            "{}{}",
            info("Running from step "),
            highlight(&format!("{} to end...", self.step + 1))
        );
        self.println(&l);
        while self.step < self.total() && !self.closed {
            self.step_forward();
            self.flush();
        }
        self.println(&success("Final State Vector:"));
        self.print_state();
    }

    /// `frun`: from the current step to the end without printing the steps, then the time it
    /// took. The result is that of `run`: the same gates, measurements and noise.
    fn frun_all(&mut self) {
        let t = std::time::Instant::now();
        if self.step < self.total() {
            self.materialize();
            // `backward` needs each step's state: rather than copy a big state before every
            // step, keep how the run started and replay it if asked
            let replay = (FRUN_FUSE_FROM..HISTORY_MAX_QUBITS).contains(&self.state.n);
            if replay {
                self.replay = Some(Box::new(Replay {
                    start: self.here(),
                    rng: self.rng.clone(),
                    noise_rng: self.noise_rng.clone(),
                }));
            }
            if !self.fused_run(FRUN_FUSE_FROM) {
                self.frun_steps(!replay);
            }
        }
        let ms = t.elapsed().as_secs_f64() * 1000.0;
        let l = format!(
            "Time elapsed: {} ms ({} s)",
            fmt_f(ms, 3),
            fmt_f(ms / 1000.0, 3)
        );
        self.println(&l);
    }

    /// The ops from the current step to the end, one by one and in silence.
    fn frun_steps(&mut self, keep_history: bool) {
        let ops = &self.circuit.ops;
        while self.step < ops.len() {
            if keep_history {
                self.remember();
            }
            self.step = self
                .exec(&ops[self.step], false)
                .and_then(|sig| resume_at(ops, self.step, sig))
                .unwrap_or(self.step + 1);
            self.passes = 0;
            if self.step >= ops.len() {
                self.finish(false);
            }
        }
    }

    /// Builds the history a `frun` skipped, by running its steps again one by one from where it
    /// started (same generators, so the same measurements and noise), before anything reads or
    /// extends the history.
    fn materialize(&mut self) {
        let Some(r) = self.replay.take() else {
            return;
        };
        let end = Undo {
            step: self.step,
            state: std::mem::replace(&mut self.state, State::zero(0)),
            meas: std::mem::take(&mut self.meas),
            passes: self.passes,
            clock: self.clock.take(),
        };
        let rng = std::mem::replace(&mut self.rng, r.rng);
        let noise_rng = std::mem::replace(&mut self.noise_rng, r.noise_rng);
        let warned = self.err.len();
        self.return_to(r.start);
        self.frun_steps(true);
        self.err.truncate(warned);
        self.return_to(end);
        self.rng = rng;
        self.noise_rng = noise_rng;
    }

    /// The rest of the circuit, from the current step, with its gates fused (`fusion.rs`), when
    /// nothing can tell the difference from the step-by-step run: at least `min_qubits` qubits,
    /// no noise, no `if`/`while` and no `break`/`continue`. Returns whether it ran; the step is
    /// then at the end.
    pub(super) fn fused_run(&mut self, min_qubits: usize) -> bool {
        let circuit = self.circuit;
        let rest = &circuit.ops[self.step..];
        let max = fusion::max_qubits(circuit.qubits);
        if max < 2
            || circuit.qubits < min_qubits
            || circuit.noise.any()
            || rest
                .iter()
                .any(|o| o.cond.is_some() || is_loop_control_gate(&o.gate))
        {
            return false;
        }
        let mut f = fusion::Fuser::new(max);
        for op in rest {
            // a routing SWAP changes nothing: it must not cut a fused run in two either
            if op.gate == route::ROUTE {
                continue;
            }
            match fusion::gates(op) {
                Some(gates) => {
                    for g in gates {
                        f.push(&mut self.state, g);
                    }
                }
                None => {
                    f.flush(&mut self.state);
                    self.exec(op, false);
                }
            }
        }
        f.flush(&mut self.state);
        self.step = circuit.ops.len();
        true
    }

    /// `run <shots>`: fresh runs of the whole circuit, then a full measurement; the table the
    /// original prints. The interactive state is untouched.
    fn run_shots(&mut self, shots: usize) {
        let (keys, counts) = self.shot_counts(shots);
        self.print_counts(shots, &keys, &counts);
    }

    /// `run <shots>` without the table: each bitstring seen and how often, in the order the
    /// original's table starts from.
    fn shot_counts(&mut self, shots: usize) -> (Vec<String>, Vec<usize>) {
        let n = self.circuit.qubits;
        let s = self.shot_samples(shots);
        if self.circuit.registers.is_empty() {
            let seen = tally(s.samples.into_iter());
            seen.iter().map(|(i, c)| (format!("{i:0n$b}"), c)).unzip()
        } else {
            let texts = s.records.texts();
            let seen = tally(s.records.shots.iter().copied());
            seen.iter().map(|&(i, c)| (texts[i].to_string(), c)).unzip()
        }
    }

    /// Runs the whole circuit `shots` times and measures every qubit at the end.
    fn shot_samples(&mut self, shots: usize) -> Shots {
        let circuit = self.circuit;
        let n = circuit.qubits;
        let mut samples: Vec<usize> = Vec::with_capacity(shots);
        let mut records = Records::default();
        let run_once = |rng: &mut Rng| -> (State, Outcomes) {
            let mut st = State::zero(n);
            let mut meas = Outcomes::default();
            run_plain(&mut st, &mut meas, &circuit.ops, rng);
            (st, meas)
        };
        let sample = |st: &State, rng: &mut Rng| -> usize {
            let total: f64 = st.amps.iter().map(|a| a.mag2()).sum();
            let r = rng.next_f64() * total;
            let mut acc = 0.0;
            for (i, a) in st.amps.iter().enumerate() {
                acc += a.mag2();
                if r < acc {
                    return i;
                }
            }
            st.amps.len() - 1
        };
        if circuit.noise.any() {
            // Noisy shots: every shot runs the whole circuit with its noise events. The
            // original's optimized path fails here and its legacy path draws from an unseeded
            // generator; this one is seeded, so the table is the same on every run.
            let seed = self.shot_seed;
            let java_seed = if seed == NOISY_SHOTS_SEED { 42 } else { seed };
            let mut sampler = Rng(seed);
            let saved_rng = std::mem::replace(&mut self.rng, Rng(seed ^ 0x9e37_79b9));
            let saved_noise = std::mem::replace(&mut self.noise_rng, JavaRandom::new(java_seed));
            let saved_state = std::mem::replace(&mut self.state, State::zero(n));
            let saved_meas = std::mem::take(&mut self.meas);
            let saved_clock = self.clock.take();
            // With Pauli errors only, which of them happen does not depend on the state: they
            // are drawn first, and every shot without one samples the same state.
            let reuse = pauli_only(circuit);
            let mut clean: Option<Vec<f64>> = None;
            for _ in 0..shots {
                let before = self.noise_rng.clone();
                let hit = !reuse || {
                    self.dry = true;
                    self.hit = false;
                    self.run_shot();
                    self.dry = false;
                    self.hit
                };
                let mut idx = match &clean {
                    Some(sums) if !hit => {
                        let r = sampler.next_f64() * sums[sums.len() - 1];
                        sums.partition_point(|&acc| acc <= r).min(sums.len() - 1)
                    }
                    _ => {
                        if reuse {
                            self.noise_rng = before;
                        }
                        self.run_shot();
                        if !hit {
                            let mut acc = 0.0;
                            let sums = self.state.amps.iter().map(|a| {
                                acc += a.mag2();
                                acc
                            });
                            clean = Some(sums.collect());
                        }
                        sample(&self.state, &mut sampler)
                    }
                };
                // readout errors on the final measurement of every qubit
                for q in 0..n {
                    let bit = 1 << (n - 1 - q);
                    let p = circuit.readout(q, 0)[usize::from(idx & bit != 0)];
                    if p > 0.0 && self.noise_rng.next_double() < p {
                        idx ^= bit;
                    }
                }
                samples.push(idx);
            }
            self.rng = saved_rng;
            self.noise_rng = saved_noise;
            self.state = saved_state;
            self.meas = saved_meas;
            self.clock = saved_clock;
        } else if has_measure(&circuit.ops) {
            // a measurement anywhere, also inside a block, can end differently in every shot
            for _ in 0..shots {
                let (st, meas) = run_once(&mut self.rng);
                samples.push(sample(&st, &mut self.rng));
                if !circuit.registers.is_empty() {
                    records.push(registers_text(&circuit.registers, &meas.bits));
                }
            }
        } else {
            let (st, _) = run_once(&mut self.rng);
            if (11..1000).contains(&shots) {
                // the original's sampler for these numbers of shots, on its generator with the
                // fixed seed 42, so that the prompt gives the same table every time (ADR-011)
                let probs: Vec<f64> = st.amps.iter().map(|a| a.mag2()).collect();
                for _ in 0..shots {
                    let r = self.java_rng.next_double();
                    let mut acc = 0.0;
                    let mut out = probs.len() - 1;
                    for (i, p) in probs.iter().enumerate() {
                        acc += p;
                        if r < acc {
                            out = i;
                            break;
                        }
                    }
                    samples.push(out);
                }
            } else {
                for _ in 0..shots {
                    samples.push(sample(&st, &mut self.rng));
                }
            }
        }
        Shots { samples, records }
    }

    /// One noisy run from |0...0>, in silence.
    fn run_shot(&mut self) {
        let circuit = self.circuit;
        if !self.dry {
            self.state = State::zero(circuit.qubits);
        }
        self.meas = Outcomes::default();
        self.clock = None;
        let mut i = 0;
        while i < circuit.ops.len() {
            let sig = self.exec(&circuit.ops[i], false);
            i = sig
                .and_then(|sig| resume_at(&circuit.ops, i, sig))
                .unwrap_or(i + 1);
        }
        self.finish(false);
    }

    fn print_counts(&mut self, shots: usize, keys: &[String], counts: &[usize]) {
        let n = self.circuit.qubits;
        let l = format!("{}{}", info("Shots: "), highlight(&shots.to_string()));
        self.println(&l);
        let l = format!("{}{}", info("Qubits: "), highlight(&n.to_string()));
        self.println(&l);
        if !self.circuit.registers.is_empty() {
            // the columns of the bitstrings, in their order
            let names = |r: &Register| match r.size {
                0 => format!("{}[]", r.name),
                1 => format!("{}[0]", r.name),
                k => format!("{}[0..{}]", r.name, k - 1),
            };
            let bits: Vec<String> = self.circuit.registers.iter().map(names).collect();
            let l = format!("{}{}", info("Bits: "), highlight(&bits.join(" ")));
            self.println(&l);
        }
        self.println(&info("Results:"));
        let w = keys.first().map_or(n, String::len).max(9);
        let bold = |t: &str| format!("{BOLD}{t}{RESET}");
        let l = format!(
            "  {}  {}  {}",
            pad_right(&bold("bitstring"), w),
            pad_left(&bold("count"), 10),
            pad_left(&bold("probability"), 12)
        );
        self.println(&l);
        let l = format!(
            "  {}  {}  {}",
            pad_right(&"-".repeat(w), w),
            pad_left(&"-".repeat(10), 10),
            pad_left(&"-".repeat(12), 12)
        );
        self.println(&l);
        let mut order = hashmap_order(keys);
        order.sort_by(|&a, &b| counts[b].cmp(&counts[a]));
        for i in order {
            let p = counts[i] as f64 / shots as f64;
            let l = format!(
                "  {}  {}  {}",
                pad_right(&paint(WHITE, &keys[i]), w),
                pad_left(&counts[i].to_string(), 10),
                pad_left(&fmt_f(p, 6), 12)
            );
            self.println(&l);
        }
    }

    fn show(&mut self, args: &str) {
        let n = self.state.n;
        let Some(qubits) = self.parse_qubits(args, n) else {
            self.println(&info("Usage: show <qubitIndices>. Examples: 'show 0' or 'show 0,2'. Qubit indices are 0-based (leftmost qubit is 0)."));
            return;
        };
        if qubits.is_empty() {
            self.println(&info("Usage: show <qubitIndices>. Examples: 'show 0' or 'show 0,2'. Qubit indices are 0-based (leftmost qubit is 0)."));
            return;
        }
        let k = qubits.len();
        let mut probs = vec![0.0f64; 1 << k];
        for (i, a) in self.state.amps.iter().enumerate() {
            let p = a.mag2();
            if p == 0.0 {
                continue;
            }
            let mut sub = 0usize;
            for &q in &qubits {
                sub = (sub << 1) | ((i >> (n - q - 1)) & 1);
            }
            probs[sub] += p;
        }
        let sum: f64 = probs.iter().sum();
        if sum > 0.0 {
            for p in &mut probs {
                *p /= sum;
            }
        }
        for (idx, p) in probs.iter().enumerate() {
            if *p > 1e-12 {
                let bits = format!("{:0width$b}", idx, width = k);
                let l = format!(
                    "{WHITE}|{bits}>{RESET} {BRIGHT_BLUE}{}{RESET}",
                    fmt_f(*p, 6)
                );
                self.println(&l);
            }
        }
    }

    /// `expect <observable>`: the expectation value in the current state (ADR-057).
    fn expect(&mut self, obs: &str) {
        if obs.is_empty() {
            self.println(&info("Usage: expect <Pauli sum>. Examples: 'expect Z0', 'expect Z0 Z1 + 0.5*X0', 'expect ZZ' (one letter per qubit, qubit 0 first)."));
            return;
        }
        match observe::expectation(obs, &self.state.amps, self.state.n, false) {
            Ok(e) => {
                let text = observe::describe(obs, &e);
                self.println(text.trim_end());
            }
            Err(e) => self.println(&warning(&e)),
        }
    }

    /// `mitigate <readout|zne|readout,zne> <observable>`: the whole circuit's observable as a
    /// noisy machine measures it, and with noise taken back out (`mitigate.rs`). The seed is
    /// fixed, so that the prompt answers the same way every time.
    fn mitigate(&mut self, args: &str) {
        let Some((how, obs)) = args.split_once(char::is_whitespace) else {
            self.println(&info(
                "Usage: mitigate <readout|zne|readout,zne> <Pauli sum>. Example: 'mitigate readout,zne Z0 Z1'.",
            ));
            return;
        };
        let circuit = self.circuit;
        let shots = mitigate::DEFAULT_SHOTS;
        let found = mitigate::Method::parse(how).and_then(|method| {
            let terms = [mitigate::terms(obs, circuit.qubits, false)?];
            let e = mitigate::estimate(circuit, &terms, method, shots, 1, true)?;
            Ok(mitigate::describe(obs, &e[0], method, shots, 1))
        });
        match found {
            Ok(text) => self.println(text.trim_end()),
            Err(e) => self.println(&warning(&e)),
        }
    }

    /// `Some(empty)` for an error already reported, like the original's empty array.
    fn parse_qubits(&mut self, arg: &str, n: usize) -> Option<Vec<usize>> {
        let mut cleaned = arg.trim();
        if cleaned.is_empty() {
            return Some(vec![]);
        }
        if (cleaned.starts_with('[') && cleaned.ends_with(']'))
            || (cleaned.starts_with('(') && cleaned.ends_with(')'))
        {
            cleaned = cleaned[1..cleaned.len() - 1].trim();
        }
        if cleaned.is_empty() {
            return Some(vec![]);
        }
        let mut result = Vec::new();
        for t in cleaned
            .split(|c: char| c == ',' || c.is_ascii_whitespace())
            .filter(|t| !t.is_empty())
        {
            match t.parse::<i32>() {
                Ok(q) if q < 0 || q as usize >= n => {
                    self.println(&format!(
                        "Invalid qubit index: {q}. Valid range: 0..{}",
                        n - 1
                    ));
                    return Some(vec![]);
                }
                Ok(q) => result.push(q as usize),
                Err(_) => {
                    self.println("Invalid qubit list. Use indices like '0' or '0,2'.");
                    return Some(vec![]);
                }
            }
        }
        Some(result)
    }

    fn help(&mut self) {
        let b = format!("{BOLD}{}{RESET}", info("Available commands:"));
        self.println(&b);
        // with no amplitudes, only what never reads the state is offered
        let design = self.state.amps.is_empty();
        for (cmd, text) in [
            (
                "  forward (f)",
                "   - Apply the next gate and show the new state.",
            ),
            (
                "  backward (b)",
                "  - Revert the last gate and show the previous state.",
            ),
            (
                "  reset (r)",
                "     - Reset the circuit to its initial |0...0> state.",
            ),
            (
                "  state",
                "         - Show the current step index and state vector.",
            ),
            (
                "  run",
                "           - Run all gates from the current step to the end.",
            ),
            (
                "  run <shots>",
                "   - Run full circuit from start, measure all qubits, show counts.",
            ),
            (
                "  show <qubits>",
                " - Show marginal probabilities over selected qubits (e.g., 'show 0' or 'show 0,2').",
            ),
            (
                "  expect <obs>",
                "  - Expectation value of a Pauli sum in the current state (e.g., 'expect Z0 Z1 + 0.5*X0').",
            ),
            (
                "  frun",
                "          - Run all gates to final state (no intermediate steps).",
            ),
            (
                "  rrun",
                "          - Reset, then run all gates from the start.",
            ),
            (
                "  recompile",
                "     - Reload and restart CLIQ with the same file.",
            ),
            (
                "  draw [width]",
                "  - Draw the whole circuit, wrapped to the width.",
            ),
        ] {
            let text = match cmd.trim() {
                "forward (f)" if design => "   - Go to the next gate.",
                "backward (b)" if design => "  - Go back over the last gate.",
                "reset (r)" if design => "     - Go back to the start of the circuit.",
                "state" | "run" | "run <shots>" | "show <qubits>" | "expect <obs>" | "frun"
                | "rrun"
                    if design =>
                {
                    continue;
                }
                _ => text,
            };
            let l = format!("{}{}", info(cmd), text);
            self.println(&l);
        }
        if self.circuit.noise.any() {
            let l = format!(
                "{}{}",
                info("  noise"),
                "         - What the noise does: ideal against noisy, and what hurts most."
            );
            self.println(&l);
            let l = format!(
                "{}{}",
                info("  mitigate <how> <obs>"),
                " - Noise taken out of a value: how is readout, zne or readout,zne."
            );
            self.println(&l);
        }
        if self.circuit.design.chip.is_some() {
            for (cmd, text) in [
                (
                    "  map",
                    "           - The qubits on the chip and the SWAPs it costs.",
                ),
                (
                    "  map 0 3",
                    "       - Move circuit qubit 0 to chip qubit 3 (exchanging if taken).",
                ),
                ("  map auto", "      - CLIQ's suggested mapping."),
                (
                    "  map minimize depth",
                    " - Route for a small depth ('swaps': for few SWAPs).",
                ),
                (
                    "  map save",
                    "      - Write the MAP line into the circuit file.",
                ),
            ] {
                let l = format!("{}{}", info(cmd), text);
                self.println(&l);
            }
        }
        self.println("");
        self.println(&format!(
            "{BOLD}{}{RESET}",
            info("Quantum hardware (type 'hardware' for a first run):")
        ));
        for (cmd, text) in hw::prompt::HELP {
            let l = format!("{}{}", info(&format!("  {cmd:<41}")), format!("- {text}"));
            self.println(&l);
        }
        self.println("");
        for (cmd, text) in [
            ("  exit / quit", "   - Exit the application."),
            ("  help", "          - Show this help message."),
        ] {
            let l = format!("{}{}", info(cmd), text);
            self.println(&l);
        }
    }
}

fn legacy_jline_warning() -> String {
    // The original's JLine prints this on stderr when no terminal is attached; kept until the
    // recorded cases are updated with the user's approval (see DECISIONS.md, ADR-006).
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    let days = (secs / 86_400) as i64;
    let rem = secs % 86_400;
    let (h24, mi, se) = (rem / 3600, (rem % 3600) / 60, rem % 60);
    // civil from days (Howard Hinnant)
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    let months = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    let h12 = if h24 % 12 == 0 { 12 } else { h24 % 12 };
    format!(
        "{} {:02}, {} {}:{:02}:{:02} {} org.jline.utils.Log logr\nWARNING: Unable to create a system terminal, creating a dumb terminal (enable debug logging for more information)\n",
        months[(m - 1) as usize],
        d,
        y,
        h12,
        mi,
        se,
        if h24 < 12 { "AM" } else { "PM" }
    )
}

/// Stdin, one line at a time, so an interactive session answers each command as it is typed.
/// A line ends at `\n` (a `\r` before it is dropped); bytes that are not UTF-8 are replaced.
pub(crate) struct StdinLines;

impl StdinLines {
    /// Reads lines from standard input, taking the lock only while it reads one, so a command
    /// run from the prompt (`login`, a confirmation question) can read from it in between.
    pub(crate) fn new() -> Self {
        Self
    }
}

impl Iterator for StdinLines {
    type Item = String;

    fn next(&mut self) -> Option<String> {
        use std::io::BufRead;
        let mut buf = Vec::new();
        match std::io::stdin().lock().read_until(b'\n', &mut buf) {
            Ok(0) | Err(_) => return None,
            Ok(_) => {}
        }
        if buf.last() == Some(&b'\n') {
            buf.pop();
        }
        if buf.last() == Some(&b'\r') {
            buf.pop();
        }
        Some(String::from_utf8_lossy(&buf).into_owned())
    }
}

/// Prints an error in red on stderr and gives exit code 1.
fn fail(msg: &str) -> ExitCode {
    let msg = limits::visible(msg);
    let _ = writeln!(std::io::stderr().lock(), "{}", paint(RED, &msg));
    ExitCode::from(1)
}

/// Writes the load-time failure `parse_circuit` recorded: what was printed
/// before it on stdout, the warnings and the error on stderr, exit code 1. A failure with no
/// message of its own is reported as a circuit that could not be read.
fn report_parse_failure() -> ExitCode {
    let fail = PARSE_ERROR
        .with(|e| e.borrow_mut().take())
        .unwrap_or_else(|| ParseFail {
            stderr: format!("{}\n", paint(RED, &unreadable_line())),
            stdout: String::new(),
        });
    print!("{}", fail.stdout);
    let warnings = PARSE_WARNINGS.with(|w| std::mem::take(&mut *w.borrow_mut()));
    let mut e = std::io::stderr().lock();
    let _ = write!(e, "{warnings}{}", fail.stderr);
    ExitCode::from(1)
}

/// A circuit with `@` parameters run without `--vqe`: the original counts the `@` gates left
/// after loops, macros and defines are expanded, and refuses when there is one. The circuit is
/// expanded here the same way (as a VQE circuit would be) and its `@` gates counted.
/// A circuit that does not expand has no `@` gate left: it goes on to its normal error.
fn unflagged_parameters(src: &str) -> bool {
    if !src.contains('@') {
        return false;
    }
    VQE_MODE.with(|m| m.set(true));
    let parsed = parse_circuit(src);
    VQE_MODE.with(|m| m.set(false));
    let _ = PARSE_ERROR.with(|e| e.borrow_mut().take());
    let Some(circuit) = parsed else {
        // the original's counter reads the text: a parametric gate with `@` in its angle
        return src.lines().any(|l| {
            let code = strip_comment(l);
            code.find('(').is_some_and(|open| {
                open > 0
                    && code[..open].bytes().all(|b| b.is_ascii_alphabetic())
                    && code[open..]
                        .split(')')
                        .next()
                        .is_some_and(|a| a.contains('@'))
            })
        });
    };
    fn has_at(ops: &[Op]) -> bool {
        ops.iter()
            .any(|o| o.gate.contains('@') || o.cond.as_ref().is_some_and(|c| has_at(&c.body)))
    }
    has_at(&circuit.ops)
}

/// Takes `--optimizer NAME` and `--init zero|random` (ADR-059) out of the arguments. They only
/// mean something with `--vqe`; without it they are an error rather than a file name.
fn vqe_options(args: &[OsString]) -> Result<(Vec<OsString>, vqe::Options), ExitCode> {
    let mut rest = Vec::new();
    let mut opts = vqe::Options::default();
    let mut seen = false;
    let mut it = args.iter();
    let fail = |msg: &str| {
        let _ = writeln!(std::io::stderr().lock(), "{}", paint(RED, msg));
        ExitCode::from(1)
    };
    while let Some(a) = it.next() {
        let text = a.to_string_lossy();
        let (flag, inline) = match text.split_once('=') {
            Some((f, v)) if f.starts_with("--") => (f.to_string(), Some(v.to_string())),
            _ => (text.to_string(), None),
        };
        if flag != "--optimizer" && flag != "--init" {
            rest.push(a.clone());
            continue;
        }
        seen = true;
        let Some(value) = inline.or_else(|| it.next().map(|v| v.to_string_lossy().into_owned()))
        else {
            return Err(fail(&format!("Error: {flag} needs a value")));
        };
        if flag == "--optimizer" {
            let Some(o) = vqe::Optimizer::parse(&value) else {
                return Err(fail(&format!(
                    "Error: unknown optimizer '{value}': use bfgs, lbfgs, cobyla or spsa"
                )));
            };
            opts.optimizer = o;
        } else {
            match value.as_str() {
                "zero" => opts.zero_start = true,
                "random" => opts.zero_start = false,
                _ => {
                    return Err(fail(&format!(
                        "Error: unknown --init '{value}': use zero or random"
                    )));
                }
            }
        }
    }
    if seen && !rest.iter().any(|a| a == "--vqe") {
        return Err(fail("Error: --optimizer and --init need --vqe"));
    }
    Ok((rest, opts))
}

/// Runs `cliq <file.cliq> [--vqe]`: the interactive session (commands read from stdin, one
/// line at a time) or the VQE session.
pub fn run(args: &[OsString]) -> ExitCode {
    if args.first().is_some_and(|a| a == "check") {
        return check::run(&args[1..]);
    }
    // `cliq map FILE`; a circuit file that happens to be called `map` still opens on its own
    if args.first().is_some_and(|a| a == "map") && args.len() > 1 {
        return route::run(&args[1..]);
    }
    // `cliq noise FILE`, as `map`
    if args.first().is_some_and(|a| a == "noise") && args.len() > 1 {
        return noise_report::command(&args[1..]);
    }
    // `cliq draw FILE`, by the same rule as `map`
    if args.first().is_some_and(|a| a == "draw") && args.len() > 1 {
        return draw_file(&args[1..]);
    }
    if hw::cmd::wanted(args) {
        return hw::cmd::run(args);
    }
    if args.first().is_some_and(|a| a == "lsp") && args[1..].iter().all(|a| a == "--stdio") {
        return lsp::run();
    }
    if let Some(sub) = args.first().and_then(|a| a.to_str())
        && matches!(sub, "ansatz" | "hamiltonian")
    {
        let rest: Vec<String> = args[1..]
            .iter()
            .map(|a| a.to_string_lossy().into_owned())
            .collect();
        return if sub == "ansatz" {
            chem::run_ansatz(&rest)
        } else {
            chem::run_hamiltonian(&rest)
        };
    }
    let (args, vqe_options) = match vqe_options(args) {
        Ok(v) => v,
        Err(code) => return code,
    };
    let args = &args[..];
    if tools::wanted(args) {
        return tools::run(args, vqe_options);
    }
    // The two compiler passes were removed (ADR-023): the original built an empty circuit.
    if let Some(flag) = args
        .iter()
        .find(|a| *a == "--multi-pass" || *a == "--advanced-compiler")
    {
        let mut e = std::io::stderr().lock();
        let _ = writeln!(
            e,
            "{}",
            paint(
                RED,
                &format!("Error: Unknown option '{}'", flag.to_string_lossy())
            )
        );
        let _ = writeln!(e, "{}", paint(RED, "Usage: cliq <file.cliq> [--vqe]"));
        let _ = writeln!(
            e,
            "{}",
            info("  --vqe : Run in Variational Quantum Eigensolver mode")
        );
        return ExitCode::from(1);
    }
    // As in the original, any other word is the file, and the last one wins.
    let vqe_mode = args.iter().any(|a| a == "--vqe");
    let Some(file) = args
        .iter()
        .rfind(|a| *a != "--vqe" && *a != "--skip-config")
    else {
        let mut e = std::io::stderr().lock();
        let _ = writeln!(e, "{}", paint(RED, "Usage: cliq <file.cliq> [--vqe]"));
        let _ = writeln!(
            e,
            "{}",
            info("  --vqe : Run in Variational Quantum Eigensolver mode")
        );
        return ExitCode::from(1);
    };
    let path = std::path::Path::new(file);
    let abs_path = absolute_path(&file.to_string_lossy());
    if !path.exists() {
        return fail(&format!("Error: File not found: {abs_path}"));
    }
    if path.is_dir() {
        return fail("Error reading circuit file: Is a directory");
    }
    let src = match std::fs::read(path) {
        Ok(bytes) => String::from_utf8_lossy(&bytes).into_owned(),
        Err(err) => return fail(&format!("Error reading circuit file: {err}")),
    };
    let _folder = route::Folder::of(path);
    let _files = noise::Files::beside(path).enter();
    if vqe_mode {
        return vqe::run(&src, &mut StdinLines::new(), vqe_options);
    }
    if unflagged_parameters(&src) {
        let mut e = std::io::stderr().lock();
        let _ = writeln!(
            e,
            "{}",
            paint(
                RED,
                "Error: Circuit contains parameterized gates ('@') but --vqe flag is not used."
            )
        );
        let _ = writeln!(
            e,
            "{}",
            info("Please run with '--vqe' to enable Variational Quantum Eigensolver mode.")
        );
        return ExitCode::from(1);
    }
    let src = Source {
        text: src,
        ..Source::default()
    };
    session(src, &abs_path, false, route::Ask::default())
}

/// `File.getAbsolutePath`: the working directory joined to the path as written. A path that
/// starts at a root (`/a`, and on Windows `C:\a`, `\a` or `\\server\a`) is left as it is.
fn absolute_path(shown: &str) -> String {
    if std::path::Path::new(shown).has_root() {
        shown.to_string()
    } else {
        let cwd = std::env::current_dir().unwrap_or_default();
        format!("{}/{shown}", cwd.display())
    }
}

/// The interactive session on a circuit's source; `qasm` when the file is OpenQASM (and
/// `recompile` must convert it again); `ask` is the `--chip` and `--map` of the command line.
fn session(src: Source, abs_path: &str, qasm: bool, ask: route::Ask) -> ExitCode {
    let Some(circuit) = parse_for_design(&src, &ask) else {
        return report_parse_failure();
    };
    let interactive = std::io::stdin().is_terminal();
    if interactive && std::io::stdout().is_terminal() {
        let depth = banner::depth_from(|k| std::env::var(k).ok(), draw::color());
        let width = std::env::var("COLUMNS")
            .ok()
            .and_then(|c| c.parse().ok())
            .unwrap_or(80);
        print!("{}", banner::banner(depth, width));
        let _ = std::io::stdout().flush();
    }
    let mut input = StdinLines::new();
    let mut base = circuit;
    let (mut board, mut shown, mut problem) = route::Board::new(&base, ask.clone());
    // the generators go on over a change of mapping
    let mut generators: Option<(Rng, JavaRandom, JavaRandom)> = None;
    let mut out = String::new();
    let mut err = String::new();
    // hardware commands typed at the prompt (`login ionq`, `run 1000 hardware`): the chosen
    // device, and the text of the file as loaded, so a submit always matches what is shown
    let mut hardware = hw::prompt::State::default();
    let mut loaded = src.text;
    let mut loading = true;
    let mut first = true;
    loop {
        // at the start a wrong --chip or --map ends the run, as a wrong CHIP or MAP line does;
        // at any time so does a failure to route when the routing carries noise: the steps
        // would run without it
        if ((first && ask.any()) || base.noise.routing)
            && let Some(e) = &problem
        {
            return fail(&format!("Error: {e}"));
        }
        if loading {
            out.push_str(&base.prelude);
            err.push_str(&base.warnings);
            for note in shown.as_ref().map_or(&[][..], chip_noise::notes) {
                let _ = writeln!(err, "{note}");
            }
            if let Some(e) = problem.take() {
                let _ = writeln!(err, "{}", paint(RED, &format!("Error: {e}")));
            }
        }
        let mut restart: Option<Circuit> = None;
        let mut moved: Option<(route::Board, Circuit)> = None;
        {
            let circuit = shown.as_ref().unwrap_or(&base);
            // with CLIQ_SEED, noise and noisy shots draw as on the command line with
            // `--seed` (ADR-078); without it the noise of the prompt stays fixed (ADR-011)
            let seed = tools::env_seed();
            let (rng, java_rng, noise_rng) = generators.take().unwrap_or_else(|| {
                let (rng, noise_rng) = match seed {
                    Some(seed) if circuit.noise.any() => tools::noisy_generators(seed),
                    _ => (Rng::new(), JavaRandom::new(42)),
                };
                (rng, JavaRandom::new(42), noise_rng)
            });
            // above the simulator's size no state is ever made
            let design = circuit.qubits > MAX_QUBITS;
            let mut s = Session {
                circuit,
                state: if design {
                    State {
                        n: circuit.qubits,
                        amps: Vec::new(),
                    }
                } else {
                    State::zero(circuit.qubits)
                },
                step: 0,
                history: std::collections::VecDeque::new(),
                out: std::mem::take(&mut out),
                rng,
                java_rng,
                noise_rng,
                meas: Outcomes::default(),
                passes: 0,
                err: std::mem::take(&mut err),
                closed: false,
                shot_seed: seed.map_or(NOISY_SHOTS_SEED, |s| tools::splitmix(s) | 1),
                quiet: false,
                replay: None,
                clock: None,
                dry: false,
                hit: false,
            };
            if !interactive && loading {
                s.err.push_str(&legacy_jline_warning());
            }
            if design && loading {
                s.println(&warning(&format!(
                    "This circuit uses {} qubits: above {MAX_QUBITS} the state is not simulated. draw, f, b, map and the hardware commands work; for results run cliq FILE --backend stabilizer --json (Clifford gates) or --backend mps --json.",
                    circuit.qubits
                )));
            }
            loop {
                s.out.push_str("\ncliq> ");
                s.flush();
                if s.closed {
                    // `cliq FILE | head`: nobody reads what a command would print
                    return ExitCode::SUCCESS;
                }
                let Some(line) = input.next() else {
                    // end of input: the original's session ends as on `exit`
                    s.out.push_str(&info("\nExiting."));
                    s.out.push('\n');
                    break;
                };
                let command = line.trim().to_lowercase();
                if command.is_empty() {
                    continue;
                }
                {
                    // `login`, `devices`, `device`, `run 1000 hardware`, `job status last`, ...
                    // (what they print goes straight out, so the session's text comes first)
                    let current =
                        || read_circuit(abs_path, qasm).is_ok_and(|now| now.text == loaded);
                    s.flush();
                    // `preflight`, `estimate`, `run .. hardware` start the qubits where the
                    // prompt shows them
                    let done = route::on_screen(board.placement(), board.minimize(), || {
                        hw::prompt::command(&mut hardware, line.trim(), abs_path, &current)
                    });
                    if done {
                        continue;
                    }
                }
                // everything below that reads the state stays out of reach
                if design && s.design_command(&command) {
                    continue;
                }
                if let Some(rest) = command.strip_prefix("run ") {
                    let parts: Vec<&str> = command.split_whitespace().collect();
                    if parts.len() == 2 {
                        match parts[1].parse::<i32>() {
                            Ok(n) if n > 0 => s.run_shots(n as usize),
                            Ok(_) => s.println(&warning("Shots must be a positive integer.")),
                            Err(_) => {
                                s.println(&warning("Invalid shots number. Usage: run <shots>"));
                            }
                        }
                        continue;
                    }
                    let _ = rest;
                }
                if command == "map" || command.starts_with("map ") {
                    // DEFINE names keep their capitals
                    let args = line.trim().get(3..).unwrap_or("");
                    match board.command(&base, args, abs_path, qasm, &mut loaded) {
                        route::Reply::Text(t) => s.println(t.trim_end()),
                        route::Reply::Problem(e) => s.println(&warning(&e)),
                        route::Reply::Moved(new, steps, t) => {
                            s.println(t.trim_end());
                            if s.step > 0 {
                                s.println(&warning(
                                    "The steps changed with the mapping: the circuit is back at its start.",
                                ));
                            }
                            moved = Some((*new, *steps));
                            generators =
                                Some((s.rng.clone(), s.java_rng.clone(), s.noise_rng.clone()));
                            break;
                        }
                    }
                    continue;
                }
                if let Some(rest) = command.strip_prefix("show ") {
                    s.show(rest.trim());
                    continue;
                }
                if command == "expect" || command.starts_with("expect ") {
                    // the observable keeps its capitals: `X0`, not `x0`
                    s.expect(line.trim()[6..].trim());
                    continue;
                }
                if command == "mitigate" || command.starts_with("mitigate ") {
                    s.mitigate(line.trim()[8..].trim());
                    continue;
                }
                match command.as_str() {
                    "f" | "forward" => s.step_forward(),
                    "b" | "backward" => s.step_backward(),
                    "state" => s.print_current(),
                    "r" | "reset" => {
                        s.reset();
                        s.println(&success("Circuit reset to initial state."));
                        s.print_state();
                    }
                    "run" => s.run_all(),
                    "frun" => s.frun_all(),
                    "noise" => s.noise_report(),
                    "rrun" => {
                        s.reset();
                        s.run_all();
                    }
                    "recompile" => {
                        if !std::path::Path::new(&abs_path).exists() {
                            let _ = writeln!(
                                s.err,
                                "\u{274c} Cannot recompile: original file no longer exists at {abs_path}"
                            );
                            continue;
                        }
                        let fresh = match read_circuit(abs_path, qasm) {
                            Ok(now) => {
                                parse_for_design(&now, &ask).map(|circuit| (circuit, now.text))
                            }
                            Err(e) => {
                                set_fail(format!("{}\n", paint(RED, &e)));
                                None
                            }
                        };
                        let Some((fresh, text)) = fresh else {
                            // As the original: the session ends with the new file's error.
                            s.flush();
                            return report_reload_failure();
                        };
                        loaded = text;
                        s.println(&info("\u{1f504} Recompiling and restarting CLIQ..."));
                        s.println(&format!(
                            "{}{}",
                            info("\u{1f4c1} File: "),
                            highlight(abs_path)
                        ));
                        s.println(&info("\n\u{1f504} Restarting CLIQ with updated file...\n"));
                        restart = Some(fresh);
                        break;
                    }
                    "exit" | "quit" => {
                        s.println(&info("Exiting."));
                        break;
                    }
                    "help" => s.help(),
                    "draw" => s.draw(None),
                    c if c.starts_with("draw ") => match c[5..].trim().parse::<usize>() {
                        Ok(w) if w > 0 => s.draw(Some(w)),
                        _ => s.println(&warning("Usage: draw [width], for example 'draw 80'.")),
                    },
                    _ => s.println(&warning(
                        "Unknown command. Type 'help' for a list of commands.",
                    )),
                }
            }
            out = s.out;
            err = s.err;
        }
        first = false;
        loading = restart.is_some();
        match (restart, moved) {
            (Some(fresh), _) => {
                base = fresh;
                (board, shown, problem) = route::Board::new(&base, ask.clone());
            }
            (None, Some((new, steps))) => {
                board = new;
                shown = Some(steps);
            }
            (None, None) => break,
        }
    }
    flush_output(&mut out, &mut err);
    ExitCode::SUCCESS
}

/// The most qubits of a circuit that is read without being simulated: the prompt, `cliq draw`
/// and the api calls that only parse.
const DESIGN_MAX_QUBITS: usize = 1024;

/// A circuit nothing will simulate (the prompt, `cliq draw`, the api's parse-only calls): read as for a run, and when only its size is
/// the trouble, read again as a wide one, which is drawn and mapped but never simulated.
fn parse_for_design(src: &Source, ask: &route::Ask) -> Option<Circuit> {
    let narrow = route::outside(ask, || src.parse());
    if narrow.is_some() {
        return narrow;
    }
    let failure = PARSE_ERROR.with(|e| e.borrow_mut().take());
    let warnings = PARSE_WARNINGS.with(|w| std::mem::take(&mut *w.borrow_mut()));
    WIDE.with(|w| w.set(true));
    let wide = route::outside(ask, || src.parse());
    WIDE.with(|w| w.set(false));
    match wide {
        Some(c) if (MAX_QUBITS + 1..=DESIGN_MAX_QUBITS).contains(&c.qubits) => Some(c),
        wide => {
            // the first reading says what is wrong, unless the size is past this limit too
            let failure = match wide {
                Some(c) if c.qubits > DESIGN_MAX_QUBITS => Some(ParseFail {
                    stderr: format!(
                        "{}\n",
                        paint(
                            RED,
                            &format!(
                                "Error: The circuit uses {} qubits; at most {DESIGN_MAX_QUBITS} can be drawn or mapped without simulating",
                                c.qubits
                            )
                        )
                    ),
                    stdout: String::new(),
                }),
                // past the count check, a wide reading says what `cliq map` would say
                None => {
                    let wide = PARSE_ERROR.with(|e| e.borrow_mut().take());
                    let said = |f: &Option<ParseFail>, words: &[&str]| {
                        f.as_ref()
                            .is_some_and(|f| words.iter().any(|w| f.stderr.contains(w)))
                    };
                    let size = format!("qubits; at most {MAX_QUBITS} are supported");
                    if said(&failure, &[&size])
                        || said(&wide, &["CHIP on line", "MAP on line", "NOISE "])
                    {
                        wide
                    } else {
                        failure
                    }
                }
                _ => failure,
            };
            PARSE_ERROR.with(|e| *e.borrow_mut() = failure);
            PARSE_WARNINGS.with(|w| *w.borrow_mut() = warnings);
            None
        }
    }
}

const DRAW_USAGE: &str =
    "Usage: cliq draw <file.cliq | file.qasm> [width] [--chip CHIP] [--map PAIRS]";

/// `cliq draw FILE`: the picture `draw` at the prompt prints, with every step solid.
fn draw_file(args: &[OsString]) -> ExitCode {
    let mut file = None;
    let mut width = None;
    let (mut chip, mut map) = (None, None);
    let mut it = args.iter().map(|a| a.to_string_lossy().into_owned());
    while let Some(a) = it.next() {
        match a.as_str() {
            "--help" | "-h" => {
                println!("{DRAW_USAGE}");
                return ExitCode::SUCCESS;
            }
            "--chip" | "--map" => {
                let Some(v) = it.next() else {
                    return fail(&format!("Error: {a} needs a value. {DRAW_USAGE}"));
                };
                if a == "--chip" {
                    chip = Some(v);
                } else {
                    map = Some(v);
                }
            }
            _ if a.starts_with('-') => {
                return fail(&format!("Error: Unknown option '{a}'. {DRAW_USAGE}"));
            }
            _ if file.is_none() => file = Some(a),
            _ => match a.parse::<usize>() {
                Ok(w) if w > 0 && width.is_none() => width = Some(w),
                _ => return fail(&format!("Error: '{a}' is not a width. {DRAW_USAGE}")),
            },
        }
    }
    let Some(file) = file else {
        return fail(&format!("Error: {DRAW_USAGE}"));
    };
    let _folder = route::Folder::of(&file);
    let qasm = file.to_ascii_lowercase().ends_with(".qasm");
    let src = match read_circuit(&file, qasm) {
        Ok(s) => s,
        Err(e) => return fail(&e),
    };
    let ask = route::Ask {
        chip,
        map: map.map(route::Pins::Text),
        ..route::Ask::default()
    };
    // `@` knobs have no value yet, but they have a place in the picture
    VQE_MODE.with(|m| m.set(src.text.contains('@')));
    let parsed = parse_for_design(&src, &ask);
    VQE_MODE.with(|m| m.set(false));
    let Some(base) = parsed else {
        return report_parse_failure();
    };
    let _ = std::io::stderr().lock().write_all(base.warnings.as_bytes());
    let (_, shown, problem) = route::Board::new(&base, ask);
    if let Some(e) = problem {
        return fail(&format!("Error: {e}"));
    }
    let circuit = shown.as_ref().unwrap_or(&base);
    if circuit.ops.is_empty() {
        println!("No operations in circuit.");
        return ExitCode::SUCCESS;
    }
    if let Some(why) = draw::too_big(circuit) {
        return fail(&format!("Error: {why}"));
    }
    let style = draw::Style {
        width: draw::width(width),
        color: draw::color(),
    };
    let _ = std::io::stdout()
        .lock()
        .write_all(draw::render(circuit, circuit.ops.len(), &style).as_bytes());
    ExitCode::SUCCESS
}

impl Session<'_> {
    /// A command at the prompt of a circuit too wide to simulate (the session holds no
    /// amplitudes). True when it is dealt with; only the commands that never look at the
    /// state are let through.
    fn design_command(&mut self, command: &str) -> bool {
        let word = command.split_whitespace().next().unwrap_or("");
        match command {
            "f" | "forward" => {
                if self.step >= self.total() {
                    self.println(&warning("End of circuit reached."));
                } else {
                    let op = &self.circuit.ops[self.step];
                    let line = format!(
                        "{}{}",
                        success(&format!("--> Step {}/{}: ", self.step + 1, self.total())),
                        info(&op.label())
                    );
                    self.println(&line);
                    self.step += 1;
                }
            }
            "b" | "backward" => {
                if self.step == 0 {
                    self.println(&warning("Already at the start of the circuit."));
                } else {
                    self.step -= 1;
                    let op = &self.circuit.ops[self.step];
                    let line = format!(
                        "{}{}",
                        paint(YELLOW, &format!("<-- Back over Step {}: ", self.step + 1)),
                        info(&op.label())
                    );
                    self.println(&line);
                }
            }
            "r" | "reset" => {
                self.step = 0;
                self.println(&success("Back to the start of the circuit."));
            }
            _ if matches!(
                word,
                "state" | "run" | "frun" | "rrun" | "show" | "expect" | "mitigate"
            ) =>
            {
                self.println(&warning(&format!(
                    "'{word}' needs the state, which is not simulated above {MAX_QUBITS} qubits: use cliq FILE --backend stabilizer --json or --backend mps --json."
                )));
            }
            _ if matches!(
                word,
                "map" | "draw" | "help" | "exit" | "quit" | "recompile"
            ) =>
            {
                return false;
            }
            _ => self.println(&warning(
                "Unknown command. Type 'help' for a list of commands.",
            )),
        }
        true
    }
}

/// The circuit file as the prompt loads it (OpenQASM converted).
fn read_circuit(path: &str, qasm: bool) -> Result<Source, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("Error reading circuit file: {e}"))?;
    Source::new(String::from_utf8_lossy(&bytes).into_owned(), qasm)
        .map_err(|e| format!("Error: {e}"))
}

/// Writes what the session has to say so far (stderr first) and empties both buffers. False
/// when standard output takes no more text: its reader has gone.
fn flush_output(out: &mut String, err: &mut String) -> bool {
    let _ = std::io::stderr().lock().write_all(err.as_bytes());
    err.clear();
    let mut stdout = std::io::stdout().lock();
    let written = stdout
        .write_all(out.as_bytes())
        .and_then(|()| stdout.flush());
    out.clear();
    written.is_ok()
}

/// The message for a load failure with none of its own: the line it stopped at.
fn unreadable_line() -> String {
    READING.with(|r| {
        let (line_no, text) = &*r.borrow();
        if *line_no == 0 {
            "Error: The circuit file could not be parsed".to_string()
        } else {
            format!(
                "Error: Unsupported syntax in the block or line starting at line {line_no}: {text}"
            )
        }
    })
}

/// `recompile` on a file that no longer loads: the original restarts, fails to compile it and
/// exits with its error (no second banner).
fn report_reload_failure() -> ExitCode {
    let fail = PARSE_ERROR
        .with(|e| e.borrow_mut().take())
        .unwrap_or_else(|| ParseFail {
            stderr: format!("{}\n", paint(RED, &unreadable_line())),
            stdout: String::new(),
        });
    print!("{}", fail.stdout);
    let warnings = PARSE_WARNINGS.with(|w| std::mem::take(&mut *w.borrow_mut()));
    let _ = write!(std::io::stderr().lock(), "{warnings}{}", fail.stderr);
    let _ = std::io::stdout().lock().flush();
    ExitCode::from(1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_kept_states_stay_below_their_memory() {
        // without classical bits, and with a program's bits beside every state
        assert_eq!(history_room(19, 0), 128);
        for (n, bits) in [(1, 100_000), (10, 3), (16, 100_000), (19, 1)] {
            let room = history_room(n, bits);
            assert!(room * ((State::BYTES << n) + bits) <= HISTORY_BYTES);
            assert!((room + 1) * ((State::BYTES << n) + bits) > HISTORY_BYTES);
        }
    }

    #[test]
    fn java_g_format() {
        assert_eq!(fmt_g(1.0, 4), "1.000");
        assert_eq!(fmt_g(f64::from(0.707_106_77_f32), 4), "0.7071");
        assert_eq!(fmt_g(-0.5, 4), "-0.5000");
        assert_eq!(fmt_g(0.34375, 4), "0.3438");
        assert_eq!(fmt_g(0.65625, 4), "0.6563");
        assert_eq!(fmt_g(0.000_01, 4), "1.000e-05");
        assert_eq!(fmt_g(12345.0, 4), "1.235e+04");
        assert_eq!(fmt_g(9.9996, 4), "10.00");
        assert_eq!(fmt_g(0.0001, 4), "0.0001000");
    }

    #[test]
    fn java_f_format() {
        assert_eq!(fmt_f(0.5, 6), "0.500000");
        assert_eq!(fmt_f(1.0, 6), "1.000000");
        assert_eq!(fmt_f(0.000_000_5, 6), "0.000001");
        assert_eq!(fmt_f(0.999_999_6, 6), "1.000000");
        assert_eq!(fmt_f(12.3456785, 3), "12.346");
        assert_eq!(fmt_f(0.0, 3), "0.000");
    }

    #[test]
    fn complex_display() {
        assert_eq!(C { re: 1.0, im: 0.0 }.show(), "1.000");
        assert_eq!(C { re: 0.0, im: -1.0 }.show(), "-i");
        assert_eq!(C { re: 0.0, im: 2.0 }.show(), "2.000i");
        assert_eq!(C { re: 0.5, im: 0.5 }.show(), "0.5000+0.5000i");
        assert_eq!(C { re: 0.5, im: -0.5 }.show(), "0.5000-0.5000i");
        assert_eq!(C { re: 1e-9, im: 0.0 }.show(), "0");
    }

    #[test]
    fn parses_subset_only() {
        assert!(parse_circuit("H [] [0]\nX [0] [1]  # c\n").is_some());
        // a line the gate pattern does not take is a warning, not a failure
        let c = parse_circuit("H [] [0\nX [] [1]\n").unwrap();
        assert_eq!(
            c.warnings,
            "Warning: Unrecognized syntax on line 1: H [] [0\n"
        );
        assert!(parse_circuit("T [] [0]\n").is_some());
        assert!(parse_circuit("U [] [0]\n").is_some());
        assert!(parse_circuit("h [] [0]\n").is_none());
        assert!(parse_circuit("X [0] [0]\n").is_none());
        assert_eq!(parse_circuit("").map(|c| c.qubits), Some(1));
    }

    #[test]
    fn angles() {
        assert_eq!(parse_angle("pi/4"), Some(JAVA_PI / 4.0));
        assert_eq!(parse_angle("-pi"), Some(-JAVA_PI));
        assert_eq!(parse_angle("2*pi"), Some(2.0 * JAVA_PI));
        assert_eq!(parse_angle("0.5"), Some(0.5));
        assert_eq!(parse_angle("1/4"), Some(0.25));
        assert_eq!(parse_angle("pi/0"), None);
        assert_eq!(parse_angle("pi / 4"), Some(JAVA_PI / 4.0));
        assert_eq!(parse_angle(" - pi "), Some(-JAVA_PI));
        assert_eq!(parse_angle("pi*3/4"), Some(JAVA_PI * 3.0 / 4.0));
        assert_eq!(
            parse_angle("2 * pi * 3 / 4"),
            Some(JAVA_PI * 2.0 * 3.0 / 4.0)
        );
        assert_eq!(parse_angle("pi * 2 * 3"), None);
        assert_eq!(parse_angle("PI*2"), Some(JAVA_PI * 2.0));
        assert_eq!(parse_angle("- 5"), None);
        assert_eq!(parse_angle("1e3"), None);
        assert_eq!(parse_angle("5."), None);
        assert_eq!(parse_angle("1 2"), None);
        assert_eq!(format_angle(JAVA_PI / 4.0), "\u{3c0}/4");
        assert_eq!(format_angle(-JAVA_PI / 2.0), "-\u{3c0}/2");
        assert_eq!(format_angle(3.0 * JAVA_PI / 4.0), "3\u{3c0}/4");
        assert_eq!(format_angle(2.0 * JAVA_PI), "2\u{3c0}");
        assert_eq!(format_angle(0.5), "0.500000");
        assert_eq!(format_angle(-0.5), "-0.500000");
        assert_eq!(format_angle(0.0), "0");
    }

    #[test]
    fn oracle_expands_to_controlled_x() {
        let ops = expand_oracle("ORACLE [0,1] [2] [3]", 1).expect("parses");
        assert_eq!(ops.len(), 1);
        assert_eq!(ops[0].controls, vec![0, 1]);
        assert_eq!(ops[0].targets, vec![2]);
        assert_eq!(ops[0].controls_raw, "[0,1]");
        // marked state 0 of one input: NOT-then-CNOT form, constant term last
        let ops = expand_oracle("ORACLE [0] [1] [0]", 4).expect("parses");
        assert_eq!(ops.len(), 2);
        assert_eq!(ops[0].controls, vec![0]);
        assert!(ops[1].controls.is_empty());
        assert_eq!(ops[1].line, 4);
        assert!(expand_oracle("ORACLE [0,1] [1] [1]", 1).is_none());
        assert!(expand_oracle("ORACLE [0,1] [2] [range(2)]", 1).is_some());
    }

    #[test]
    fn matrix_definitions() {
        let Some(MatrixDef::Matrix(name, m)) =
            parse_matrix_def("MATRIX: WW = [0.5+0.5i 0.5-0.5i, 0.5-0.5i 0.5+0.5i]", 1)
        else {
            panic!("parses");
        };
        assert_eq!(name, "WW");
        assert_eq!(m.dim, 2);
        assert_eq!(m.elems[1].im, -0.5);
        // spaced complex numbers join into one element
        let Some(MatrixDef::Matrix(_, m)) =
            parse_matrix_def("MATRIX: SP = [0.5 + 0.5i 0.5 0.5 0.5]", 1)
        else {
            panic!("parses");
        };
        assert_eq!((m.dim, m.elems[0].im), (2, 0.5));
        // a built-in gate's name is never redefined; odd sizes are kept until used
        assert!(matches!(
            parse_matrix_def("MATRIX: Z = [0 1 1 0]", 1),
            Some(MatrixDef::Ignored)
        ));
        let Some(MatrixDef::Matrix(_, m)) = parse_matrix_def("MATRIX: AB = [0 1 1]", 1) else {
            panic!("kept");
        };
        assert_eq!(m.dim, 0);
        // expressions evaluate; what does not is kept and reported when the matrix is used
        let Some(MatrixDef::Matrix(_, m)) = parse_matrix_def("MATRIX: AB = [1/sqrt2 0 0 1]", 1)
        else {
            panic!("kept");
        };
        assert!((m.elems[0].re - std::f64::consts::FRAC_1_SQRT_2).abs() < 1e-12 && m.bad.is_none());
        let Some(MatrixDef::Matrix(_, m)) = parse_matrix_def("MATRIX: AB = [abc 0 0 1]", 1) else {
            panic!("kept");
        };
        assert_eq!(m.bad.as_deref(), Some("abc"));
        // `0 -i` reads as one entry, as in the original: three entries, no square
        let Some(MatrixDef::Matrix(_, m)) = parse_matrix_def("MATRIX: AB = [0 -i i 0]", 1) else {
            panic!("kept");
        };
        assert_eq!(m.dim, 0);
        let c = parse_circuit("MATRIX: BIG = [0 1 0 0 1 0 0 0 0 0 1 0 0 0 0 1]\nBIG [] [0,1]\n")
            .expect("parses");
        assert!(c.ops[0].big.is_some());
        // a size that does not fit the targets is an error, not a guess
        assert!(
            parse_circuit("MATRIX: BIG = [0 1 0 0 1 0 0 0 0 0 1 0 0 0 0 1]\nBIG [] [0]\n")
                .is_none()
        );
        assert!(PARSE_ERROR.with(|e| e.borrow().is_some()));
        // the first definition of a name wins
        let c = parse_circuit("MATRIX: AA = [0 1 1 0]\nMATRIX: AA = [1 0 0 -1]\nAA [] [0]\n")
            .expect("parses");
        assert_eq!(c.ops[0].mat.unwrap()[0][1].re, 1.0);
    }

    #[test]
    fn oracle_forms() {
        let c = parse_circuit("H [] [0,1]\nORACLE [0,1] [2] [range(2)]\n").expect("parses");
        assert_eq!(c.ops.len(), 3);
        // oracles expand inside loops, one line number per call
        let c = parse_circuit("for i [0,1]:\nORACLE [0,1] [2] [1]\nend\n").expect("parses");
        assert!(c.ops.iter().any(|o| o.gate == "X"));
        // two lists: an error; a bad binary state: the original's message
        assert!(parse_circuit("ORACLE [0,1] [2]\n").is_none());
        assert!(PARSE_ERROR.with(|e| e.borrow().is_some()));
        assert!(parse_circuit("ORACLE [0,1] [2] b[012]\n").is_none());
        let msg = PARSE_ERROR.with(|e| e.borrow().as_ref().map(|f| f.stderr.clone()));
        assert!(
            msg.unwrap()
                .contains("Invalid binary string in marked states: '012'")
        );
    }

    #[test]
    fn unplaceable_lines_warn() {
        assert!(is_unrecognized("foo bar"));
        assert!(is_unrecognized("H"));
        assert!(is_unrecognized("end"));
        assert!(!is_unrecognized("FOR"));
        assert!(!is_unrecognized("H [] [0"));
        let c = parse_circuit("H [] [0]\nfoo bar\nX [] [1]\n").expect("parses");
        assert_eq!(c.ops.len(), 2);
        assert_eq!(
            c.warnings,
            "Warning: Unrecognized syntax on line 2: foo bar\n"
        );
    }

    #[test]
    fn non_ascii_only_in_comments() {
        assert!(ascii_outside_comments(
            "H [] [0] # h\u{e9}llo\n# \u{65e5}\u{672c}\n"
        ));
        // a non-ASCII gate name is an unknown gate; non-ASCII anywhere else is left to the original
        assert!(ascii_outside_comments("\u{c9} [] [0]\n"));
        // a gate line with a non-ASCII qubit is reported as such; other lines stay on the original
        assert!(ascii_outside_comments("H [] [\u{c9}]\n"));
        assert!(!ascii_outside_comments("DEFINE x = \u{c9}\n"));
        assert!(parse_circuit("# \u{1f600}\nH [] [0]\n").is_some());
    }

    #[test]
    fn parametric_tokens() {
        assert_eq!(
            parametric("Rx(pi/4)").map(|p| p.0).as_deref(),
            Some("Rx(\u{3c0}/4)")
        );
        assert!(parametric("Foo(1)").is_none());
        assert!(parametric("Rx(@)").is_none());
        assert!(parametric("Rx(pi/4").is_none());
    }

    #[test]
    fn defines_and_macros() {
        let src = "DEFINE a = 0\nDEFINE b = 1\nMACRO BELL[C, T]:\n  H [] [C]\n  X [C] [T]\nend\nBELL[a, b]\nZ [] [a]\n";
        let c = parse_circuit(src).expect("parses");
        assert_eq!(c.qubits, 2);
        assert_eq!(c.ops.len(), 3);
        // a macro's gates show their lines in its definition
        assert_eq!(c.ops[0].line, 4);
        assert_eq!(c.ops[1].line, 5);
        assert_eq!(c.ops[2].line, 8);
        assert_eq!(
            c.prelude,
            "Defined: a = 0\nDefined: b = 1\nDefined Macro: BELL\n"
        );
        // any value text, substituted word by word
        let c = parse_circuit("DEFINE a = pi/2\nRx(a) [] [0]\n").unwrap();
        assert_eq!(c.ops[0].gate, "Rx(\u{3c0}/2)");
        let c = parse_circuit("DEFINE L = range(4)\nH [] [L[-1]]\nH [] [L-1]\n").unwrap();
        assert_eq!(c.ops[0].targets, vec![3]);
        assert_eq!(c.ops[1].targets, vec![0, 1, 2]);
        assert_eq!(
            parse_circuit("DEFINE a = 0\nH [] [a+1]\n").map(|c| c.qubits),
            Some(2)
        );
        assert!(parse_circuit("MACRO M[A]:\n H [] [A]\nend\nM[]\n").is_none());
        assert_eq!(replace_word("ab a a1 _a a", "a", "9"), "ab 9 a1 _a 9");
    }

    #[test]
    fn java_random_matches_jdk() {
        let mut r = JavaRandom::new(42);
        assert_eq!(r.next_double(), 0.727_563_680_032_868_1);
        assert_eq!(java_hash("00"), 1536);
        assert_eq!(java_hash("11"), 1568);
    }

    #[test]
    fn hashmap_order_by_bucket() {
        let keys: Vec<String> = ["11", "00"].iter().map(|s| (*s).to_string()).collect();
        // "00" -> 1536 -> bucket 0; "11" -> 1568 -> bucket 0xe0 & 15 = 0; same bucket keeps insertion order
        assert_eq!(hashmap_order(&keys), vec![0, 1]);
    }

    #[test]
    fn measure_collapses() {
        let mut st = State::zero(1);
        let h = gate_matrix("H").unwrap();
        st.apply(&Op {
            gate: "H".into(),
            mat: Some(h),
            measure: false,
            controls_raw: "[]".into(),
            targets_raw: "[0]".into(),
            controls: vec![],
            targets: vec![0],
            into: Vec::new(),
            line: 1,
            info: None,
            big: None,
            cond: None,
            split: false,
            loop_id: None,
            loops: Vec::new(),
            params: Vec::new(),
            chip_step: 0,
        });
        let mut rng = Rng(12345);
        let v = st.measure(0, &mut rng);
        assert_eq!(st.amps[usize::from(v)].show(), "1.000");
        assert_eq!(st.amps[usize::from(1 - v)].show(), "0");
    }

    #[test]
    fn for_loops_expand_like_the_original() {
        let c = parse_circuit("for q [range(2)]:\nH [] [q]\nend\n").unwrap();
        let labels: Vec<String> = c.ops.iter().map(Op::label).collect();
        assert_eq!(
            labels,
            [
                "L1: [for] q=0 (iteration 1/2)",
                "L2: H C[] T[0]",
                "L1: [for] q=1 (iteration 2/2)",
                "L2: H C[] T[1]"
            ]
        );
        let c = parse_circuit("for [2]:\nX [] [0]\nend\n").unwrap();
        assert_eq!(c.ops[0].label(), "L1: [for] iteration 1/2");
        assert!(parse_circuit("for [2]:\nX [] [0]\n").is_none());
        // index arithmetic is evaluated in full
        let c = parse_circuit("for q [range(2)]:\nX [] [q*2+1]\nend\n").unwrap();
        assert_eq!(c.ops[1].targets, vec![1]);
        assert_eq!(c.ops[3].targets, vec![3]);
    }

    #[test]
    fn conditions_parse_and_evaluate() {
        let mut m = Outcomes::default();
        let c = parse_cond("([0] == 1 || [1] == 1) && [2] != 1").unwrap();
        assert!(!c.eval(&m));
        m.qubits.insert(1, 1);
        assert!(c.eval(&m));
        m.qubits.insert(2, 1);
        assert!(!c.eval(&m));
        assert!(parse_cond("[0] = 1").is_none());
        assert!(parse_cond("[0] == 1 and").is_none());
        let c = parse_circuit("MEASURE [0]\nif [0] == 0:\nX [] [2]\nend\n").unwrap();
        assert_eq!(c.qubits, 3);
        assert_eq!(c.ops[1].label(), "L2: IF [0] == 0 (1 operations)");
    }

    #[test]
    fn while_blocks_parse() {
        let c = parse_circuit("WHILE [0] == 0:\nX [] [0]\nMEASURE [0]\nendwhile\n").unwrap();
        assert_eq!(c.ops[0].label(), "L1: WHILE [0] == 0 (2 lines)");
        assert!(parse_circuit("while [0] == 0:\nX [] [0]\nendif\n").is_none());
        // `break` in a `while` body is an op that leaves that loop
        let c = parse_circuit("while [0] == 0:\nbreak\nX [] [0]\nend\n").unwrap();
        assert_eq!(c.ops[0].label(), "L1: WHILE [0] == 0 (2 lines)");
        let w = c.ops[0].cond.as_ref().unwrap();
        assert_eq!(w.body.len(), 2);
        assert_eq!(w.body[0].label(), "L2: BREAK C[] T[]");
        assert_eq!(w.body[0].loop_id, w.loop_id);
        assert_eq!(w.body[1].line, 3);
        // in an `if` outside any loop it is counted in the block's size and never run
        let c = parse_circuit("if [0] == 0:\nbreak\nX [] [0]\nend\n").unwrap();
        assert_eq!(c.ops[0].cond.as_ref().unwrap().body.len(), 1);
    }

    #[test]
    fn unknown_gate_is_a_parse_error() {
        assert!(parse_circuit("H [] [0]\nFOO [] [1]\n").is_none());
        let msg = PARSE_ERROR.with(|e| e.borrow().as_ref().map(|f| f.stderr.clone()));
        assert!(msg.unwrap().contains("Unknown gate 'FOO' on line 2"));
        // the 2x2 matrices the original's math library names are gates
        assert!(parse_circuit("I [] [0]\n").is_some());
        // lowercase is not a gate either
        assert!(parse_circuit("h [] [0]\n").is_none());
        assert!(PARSE_ERROR.with(|e| e.borrow().is_some()));
    }

    #[test]
    fn nested_blocks_and_parametric_bodies() {
        let src = "X [] [0]\nMEASURE [0]\nif [0] == 1:\nX [] [1]\nif [0] == 1:\nRz(pi/2) [] [2]\nH [] [1]\nend\nend\n";
        let c = parse_circuit(src).unwrap();
        assert_eq!(c.qubits, 3);
        let outer = c.ops[2].cond.as_ref().unwrap();
        assert_eq!(outer.raw_lines, 5);
        assert_eq!(outer.body.len(), 2);
        let inner = outer.body[1].cond.as_ref().unwrap();
        assert_eq!(outer.body[1].line, 5);
        assert_eq!(inner.raw_lines, 2);
        assert_eq!(inner.body[0].line, 6);
        assert_eq!(inner.body[0].label(), "L6: Rz(π/2) C[] T[2]");
        // `endif` closes only an `if`; a mismatch stays on the original
        assert!(
            parse_circuit("while [0] == 0:\nif [0] == 1:\nX [] [0]\nendwhile\nend\n").is_none()
        );
        assert!(parse_circuit("if [0] == 1:\nif [0] == 1:\nX [] [0]\nend\n").is_none());
    }

    fn final_probs(src: &str) -> Vec<f64> {
        let c = parse_circuit(src).unwrap();
        let mut st = State::zero(c.qubits);
        let mut meas = Outcomes::default();
        let mut rng = Rng(7);
        run_plain(&mut st, &mut meas, &c.ops, &mut rng);
        st.amps.iter().map(|a| a.mag2()).collect()
    }

    fn final_amps(src: &str) -> Vec<C> {
        let c = parse_circuit(src).unwrap();
        let mut st = State::zero(c.qubits);
        let mut meas = Outcomes::default();
        let mut rng = Rng(7);
        run_plain(&mut st, &mut meas, &c.ops, &mut rng);
        st.amps
    }

    /// Every amplitude within 1e-12 of the exact value (ADR-055: f64 amplitudes).
    fn assert_amps(got: &[C], want: &[(f64, f64)]) {
        assert_eq!(got.len(), want.len());
        for (k, (g, w)) in got.iter().zip(want).enumerate() {
            let err = ((g.re - w.0).powi(2) + (g.im - w.1).powi(2)).sqrt();
            assert!(
                err < 1e-12,
                "amp {k}: got {}{:+}i, want {}{:+}i (err {err:e})",
                g.re,
                g.im,
                w.0,
                w.1
            );
        }
    }

    #[test]
    fn ghz_state_is_exact() {
        let h = std::f64::consts::FRAC_1_SQRT_2;
        let got = final_amps("H [] [0]\nX [0] [1]\nX [1] [2]\n");
        let mut want = vec![(0.0, 0.0); 8];
        want[0] = (h, 0.0);
        want[7] = (h, 0.0);
        assert_amps(&got, &want);
    }

    #[test]
    fn rotations_are_exact() {
        for theta in [0.1_f64, 0.7, 1.234_567_890_123, 2.5, -3.0] {
            let (c, s) = ((theta / 2.0).cos(), (theta / 2.0).sin());
            assert_amps(
                &final_amps(&format!("Ry({theta}) [] [0]\n")),
                &[(c, 0.0), (s, 0.0)],
            );
            assert_amps(
                &final_amps(&format!("Rx({theta}) [] [0]\n")),
                &[(c, 0.0), (0.0, -s)],
            );
            assert_amps(
                &final_amps(&format!("H [] [0]\nRz({theta}) [] [0]\n")),
                &[
                    (c / 2f64.sqrt(), -s / 2f64.sqrt()),
                    (c / 2f64.sqrt(), s / 2f64.sqrt()),
                ],
            );
        }
        // 1000 small rotations add up to one big one with no drift
        let mut src = String::new();
        for _ in 0..1000 {
            src.push_str("Ry(0.001) [] [0]\n");
        }
        assert_amps(
            &final_amps(&src),
            &[(0.5f64.cos(), 0.0), (0.5f64.sin(), 0.0)],
        );
    }

    #[test]
    fn qft_matches_the_dft() {
        // 3-qubit QFT (qubit 0 is the high bit) on every basis state |x>:
        // amplitude k = exp(2 pi i x k / 8) / sqrt(8)
        let qft = "H [] [0]\nS [1] [0]\nT [2] [0]\nH [] [1]\nS [2] [1]\nH [] [2]\nSWAP [] [0,2]\n";
        for x in 0..8usize {
            let mut src = String::new();
            for q in 0..3 {
                if x >> q & 1 == 1 {
                    src.push_str(&format!("X [] [{}]\n", 2 - q));
                }
            }
            src.push_str(qft);
            let want: Vec<(f64, f64)> = (0..8)
                .map(|k| {
                    let a = 2.0 * std::f64::consts::PI * (x * k) as f64 / 8.0;
                    (a.cos() / 8f64.sqrt(), a.sin() / 8f64.sqrt())
                })
                .collect();
            assert_amps(&final_amps(&src), &want);
        }
    }

    #[test]
    fn break_and_continue_run() {
        // break leaves the loop: X runs once, not three times
        let p = final_probs("for [3]:\nX [] [0]\nbreak\nendfor\n");
        assert!((p[1] - 1.0).abs() < 1e-6);
        // continue skips the rest of each iteration: the X on qubit 1 never runs
        let p = final_probs("for [2]:\nX [] [0]\ncontinue\nX [] [1]\nendfor\n");
        assert!((p[0] - 1.0).abs() < 1e-6);
        // break from an `if` inside the loop, after a measurement
        let p = final_probs(
            "for i [range(3)]:\nX [] [i]\nMEASURE [i]\nif [i] == 1:\nbreak\nend\nendfor\n",
        );
        assert!((p[0b100] - 1.0).abs() < 1e-6);
        // break inside a while ends it (the condition alone never would)
        let p = final_probs("while [0] == 0:\nX [] [1]\nbreak\nend\n");
        assert!((p[1] - 1.0).abs() < 1e-6);
        // continue in a while runs the next iteration: two X on qubit 1 cancel, then stop
        let src = "while [0] == 0:\nX [] [1]\nMEASURE [1]\nif [1] == 1:\ncontinue\nend\nX [] [0]\nMEASURE [0]\nend\n";
        let p = final_probs(src);
        assert!((p[0b10] - 1.0).abs() < 1e-6);
        // break in the inner loop leaves only the inner loop
        let p = final_probs("for [2]:\nfor [3]:\nX [] [0]\nbreak\nendfor\nX [] [1]\nendfor\n");
        assert!((p[0] - 1.0).abs() < 1e-6);
    }

    #[test]
    fn macro_arguments_with_arithmetic() {
        let bell = "MACRO B [a, b]:\nX [a] [b*2]\nend\n";
        let c = parse_circuit(&format!(
            "{bell}for i [range(1,2)]:\nB [i-1, i+1]\nendfor\n"
        ))
        .unwrap();
        assert_eq!(
            (c.ops[1].controls.clone(), c.ops[1].targets.clone()),
            (vec![0], vec![4])
        );
        // a DEFINE in the argument keeps the argument whole: (N-1)*2, not N-1*2
        let c = parse_circuit(&format!("DEFINE N = 3\n{bell}B [b=N-1, a=0]\n")).unwrap();
        assert_eq!(c.ops[0].targets, vec![4]);
        assert!(parse_circuit(&format!("{bell}B [0-1, 1]\n")).is_none());
    }

    #[test]
    fn for_variable_with_a_count() {
        // `for i [3]:` counts 0, 1, 2 like `for [3]:`; a list with a comma is a list
        let c = parse_circuit("for i [3]:\nX [] [i]\nendfor\n").unwrap();
        let targets: Vec<_> = c
            .ops
            .iter()
            .filter(|o| o.info.is_none())
            .map(|o| o.targets[0])
            .collect();
        assert_eq!(targets, vec![0, 1, 2]);
        let c = parse_circuit("for i [3,]:\nX [] [i]\nendfor\n").unwrap();
        assert_eq!(c.ops[1].targets, vec![3]);
        let c = parse_circuit("H [] [0]\nfor i [0]:\nX [] [i]\nendfor\n").unwrap();
        assert_eq!(c.ops.len(), 1);
    }

    #[test]
    fn loop_control_and_with() {
        let c = parse_circuit("H [] [0]\nbreak\nContinue\n").unwrap();
        assert_eq!(c.ops[1].label(), "L2: BREAK C[] T[]");
        assert_eq!(c.ops[2].label(), "L3: CONTINUE C[] T[]");
        // in a `for` body: an op tied to the loop, each op tagged with its iteration
        let c = parse_circuit("for [2]:\nH [] [0]\nbreak\nend\n").unwrap();
        assert_eq!(c.warnings, "");
        assert_eq!(c.ops.len(), 6);
        assert_eq!(c.ops[2].gate, "BREAK");
        assert!(c.ops[2].loop_id.is_some());
        assert_eq!(resume_at(&c.ops, 2, op_signal(&c.ops[2]).unwrap()), Some(6));
        // a macro with `break` called outside any loop keeps the original's warning
        let c = parse_circuit("MACRO M [a]:\nH [] [a]\nbreak\nend\nM [0]\n").unwrap();
        assert_eq!(
            c.warnings,
            "Warning: Unrecognized syntax on line 3: break\n"
        );
        let c = parse_circuit("WITH q=3:\nH [] [q]\nend\n").unwrap();
        assert_eq!(c.ops[0].label(), "L2: H C[] T[3]");
        // `endwith` closes a block; a WITH on a defined name overrides it inside the block
        assert!(parse_circuit("WITH q=3:\nH [] [q]\nendwith\n").is_some());
        let c = parse_circuit("DEFINE a = 0\nWITH a=1:\nH [] [a]\nend\nH [] [a]\n").unwrap();
        assert_eq!(c.ops[0].targets, vec![1]);
        assert_eq!(c.ops[1].targets, vec![0]);
        // nested WITH, and a loop inside a macro body
        let c = parse_circuit("WITH q=1:\nWITH r=2:\nH [] [r]\nend\nend\n").unwrap();
        assert_eq!(c.ops[0].targets, vec![2]);
        let c =
            parse_circuit("MACRO L[N]:\nfor i [range(2)]:\nH [] [i]\nend\nend\nL[2]\n").unwrap();
        assert_eq!(c.ops.iter().filter(|o| o.gate == "H").count(), 2);
    }

    #[test]
    fn java_double_text() {
        assert_eq!(java_double(f64::from(0.3f32)), "0.30000001192092896");
        assert_eq!(java_double(0.5), "0.5");
        assert_eq!(java_double(1.0), "1.0");
        assert_eq!(java_double(0.0), "0.0");
        assert_eq!(java_double(0.0001), "1.0E-4");
        assert_eq!(java_double(f64::from(0.00001f32)), "9.999999747378752E-6");
    }

    #[test]
    fn java_random_next_int_in_bounds() {
        let mut r = JavaRandom::new(42);
        let seq: Vec<i32> = (0..4).map(|_| r.next_int(3)).collect();
        assert!(seq.iter().all(|v| (0..3).contains(v)));
    }

    #[test]
    fn noise_lines_parse() {
        let c = parse_circuit("NOISE DEP = 0.5\nNOISE FID = 0.9\nH [] [0]\n").unwrap();
        assert!(c.noise.any());
        assert!(c.prelude.starts_with("Noise depolarization set to: 0.5\n"));
        assert!(parse_circuit("NOISE DEP = abc\nH [] [0]\n").is_none());
        assert!(parse_circuit("noise dep = 0.5\nH [] [0]\n").is_some());
    }

    /// Fusion (any block size) gives the gate-by-gate state on random circuits with controls,
    /// several targets, SWAPs and custom two-qubit matrices.
    #[test]
    fn fusion_matches_gate_by_gate() {
        let mut seed = 0x1234_5678_9abc_def0u64;
        let mut rnd = |m: usize| {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            (seed % m as u64) as usize
        };
        for case in 0..44 {
            // the last few are big enough for the kernels to split work across threads
            let n = if case < 40 {
                3 + case % 4
            } else {
                15 + case % 2
            };
            let mut src = String::from(
                "MATRIX: QQ = [0.5 0.5 0.5 0.5 0.5 0.5i 0-0.5 0-0.5i 0.5 0-0.5 0.5 0-0.5 0.5 0-0.5i 0-0.5 0.5i]\n",
            );
            for _ in 0..30 {
                let mut qs: Vec<usize> = (0..n).collect();
                for i in (1..n).rev() {
                    qs.swap(i, rnd(i + 1));
                }
                let list = |v: &[usize]| {
                    v.iter()
                        .map(ToString::to_string)
                        .collect::<Vec<_>>()
                        .join(",")
                };
                let nc = rnd(3).min(n - 2);
                let (ctl, rest) = qs.split_at(nc);
                let line = match rnd(7) {
                    0 => format!("SWAP [{}] [{}]", list(ctl), list(&rest[..2])),
                    1 => format!("QQ [{}] [{}]", list(ctl), list(&rest[..2])),
                    2 => format!("H [{}] [{}]", list(ctl), list(&rest[..1 + rnd(2)])),
                    3 => format!(
                        "Rx({}) [{}] [{}]",
                        rnd(100) as f64 / 17.0,
                        list(ctl),
                        list(&rest[..1])
                    ),
                    4 => format!(
                        "Ry({}) [{}] [{}]",
                        rnd(100) as f64 / 13.0,
                        list(ctl),
                        list(&rest[..1])
                    ),
                    5 => format!("T [{}] [{}]", list(ctl), list(&rest[..1])),
                    _ => format!("X [{}] [{}]", list(ctl), list(&rest[..1])),
                };
                src.push_str(&line);
                src.push('\n');
            }
            let c = parse_circuit(&src).expect("parses");
            let mut want = State::zero(c.qubits);
            for op in &c.ops {
                want.apply(op);
            }
            for max in 2..=5 {
                let mut got = State::zero(c.qubits);
                let mut f = fusion::Fuser::new(max);
                for op in &c.ops {
                    for g in fusion::gates(op).expect("plain gate") {
                        f.push(&mut got, g);
                    }
                }
                f.flush(&mut got);
                for (a, b) in want.amps.iter().zip(&got.amps) {
                    let d = (a.re - b.re).abs().max((a.im - b.im).abs());
                    assert!(d < 1e-12, "case {case}, max {max}: {d}\n{src}");
                }
            }
        }
    }
}
