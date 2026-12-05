//! Native Rust path of the CLIQ REPL for the subset of circuits and commands ported so far.
//!
//! Anything outside the subset returns `None` from `try_run` before a byte is written, so the
//! caller hands the whole run (arguments and stdin) to the original. Decisions: DECISIONS.md.

use std::ffi::OsString;
use std::fmt::Write as _;
use std::io::{IsTerminal, Read, Write};
use std::process::ExitCode;

// ---- ANSI helpers (ColorUtils.java) ----------------------------------------------------------
const RESET: &str = "\u{1b}[0m";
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

/// Largest circuit handled natively; bigger ones use the original's optimized engines.
const MAX_QUBITS: usize = 12;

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

// ---- Complex (Engine.Complex: f32 parts) -----------------------------------------------------

#[derive(Clone, Copy, PartialEq)]
struct C {
    re: f32,
    im: f32,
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
    fn mag2(self) -> f32 {
        self.re * self.re + self.im * self.im
    }
    /// Complex.toString (simple mode, 4 digits, epsilon 0.5e-8).
    fn show(self) -> String {
        const EPS: f32 = 0.5e-8;
        let re = if self.re.abs() < EPS { 0.0 } else { self.re };
        let im = if self.im.abs() < EPS { 0.0 } else { self.im };
        let g = |v: f32| fmt_g(f64::from(v), 4);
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
    let h = (1.0f64 / 2.0f64.sqrt()) as f32;
    let c = |re: f32, im: f32| C { re, im };
    Some(match name {
        "H" => [[c(h, 0.0), c(h, 0.0)], [c(h, 0.0), c(-h, 0.0)]],
        "X" => [[C::ZERO, C::ONE], [C::ONE, C::ZERO]],
        "Y" => [[C::ZERO, c(0.0, -1.0)], [c(0.0, 1.0), C::ZERO]],
        "Z" => [[C::ONE, C::ZERO], [C::ZERO, c(-1.0, 0.0)]],
        "S" => [[C::ONE, C::ZERO], [C::ZERO, c(0.0, 1.0)]],
        "T" => [
            [C::ONE, C::ZERO],
            [
                C::ZERO,
                c(
                    std::f32::consts::FRAC_1_SQRT_2,
                    std::f32::consts::FRAC_1_SQRT_2,
                ),
            ],
        ],
        _ => return None,
    })
}

// ---- Circuit ----------------------------------------------------------------------------------

struct Op {
    gate: String,
    mat: Option<Mat2>,
    measure: bool,
    controls_raw: String,
    targets_raw: String,
    controls: Vec<usize>,
    targets: Vec<usize>,
    line: usize,
}

impl Op {
    fn label(&self) -> String {
        if self.measure {
            return format!("L{}: MEASURE T{}", self.line, self.targets_raw);
        }
        format!(
            "L{}: {} C{} T{}",
            self.line, self.gate, self.controls_raw, self.targets_raw
        )
    }
}

struct Circuit {
    ops: Vec<Op>,
    qubits: usize,
    /// What the original's parser prints while reading the file (`Defined: ...`).
    prelude: String,
}

/// `[]`, `[0,1]` or `[range(a,b)]` / `[range(n)]`: the typed text and the indices.
fn parse_list(tok: &str) -> Option<Vec<usize>> {
    let inner = tok.strip_prefix('[')?.strip_suffix(']')?;
    if inner.is_empty() {
        return Some(vec![]);
    }
    let num = |s: &str| -> Option<usize> {
        if s.is_empty() || s.len() > 3 || !s.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        s.parse().ok()
    };
    if let Some(body) = inner
        .strip_prefix("range(")
        .and_then(|b| b.strip_suffix(')'))
    {
        let parts: Vec<&str> = body.split(',').collect();
        return match parts.as_slice() {
            [e] => Some((0..num(e)?).collect()),
            [s, e] => {
                let (s, e) = (num(s)?, num(e)?);
                if s > e { None } else { Some((s..e).collect()) }
            }
            _ => None,
        };
    }
    inner.split(',').map(num).collect()
}

// ---- Angles and parametric gates (AngleParser.java, CliqParser.createParametricGateMatrix) -----

/// The constant the original uses for pi in angle expressions.
#[expect(
    clippy::approx_constant,
    reason = "the original's pi has 9 digits, not f64::consts::PI"
)]
const JAVA_PI: f64 = 3.141_592_65;

fn is_decimal(s: &str) -> bool {
    let (int, frac) = s.split_once('.').map_or((s, None), |(i, f)| (i, Some(f)));
    !int.is_empty()
        && int.bytes().all(|b| b.is_ascii_digit())
        && frac.is_none_or(|f| !f.is_empty() && f.bytes().all(|b| b.is_ascii_digit()))
}

fn is_signed_decimal(s: &str) -> bool {
    is_decimal(s.strip_prefix(['+', '-']).unwrap_or(s))
}

/// The subset of `AngleParser.parseAngle` without inner spaces; `None` sends the run to Java.
fn parse_angle(expr: &str) -> Option<f64> {
    if is_signed_decimal(expr) {
        return expr.parse().ok();
    }
    if let Some((n, d)) = expr.split_once('/')
        && is_signed_decimal(n)
        && is_decimal(d)
    {
        let d: f64 = d.parse().ok()?;
        return if d == 0.0 {
            None
        } else {
            Some(n.parse::<f64>().ok()? / d)
        };
    }
    // [sign] [coef '*'] pi [('*' | '/') num]
    let (neg, rest) = match expr.strip_prefix('-') {
        Some(r) => (true, r),
        None => (false, expr.strip_prefix('+').unwrap_or(expr)),
    };
    let (coef, rest) = match rest.split_once('*') {
        Some((c, r)) if is_decimal(c) && r.len() >= 2 && r[..2].eq_ignore_ascii_case("pi") => {
            (Some(c.parse::<f64>().ok()?), r)
        }
        _ => (None, rest),
    };
    if rest.len() < 2 || !rest[..2].eq_ignore_ascii_case("pi") {
        return None;
    }
    let tail = &rest[2..];
    let mut result = JAVA_PI;
    if neg {
        result = -result;
    }
    if let Some(c) = coef {
        result *= c;
    }
    if !tail.is_empty() {
        let op = tail.chars().next()?;
        let operand = &tail[1..];
        if !is_decimal(operand) {
            return None;
        }
        let num: f64 = operand.parse().ok()?;
        match op {
            '*' => result *= num,
            '/' if num != 0.0 => result /= num,
            _ => return None,
        }
    }
    Some(result)
}

/// Java `Math.round` (half up) as an integer-valued f64.
fn java_round(x: f64) -> f64 {
    (x + 0.5).floor()
}

/// `AngleParser.formatAngle`.
fn format_angle(angle: f64) -> String {
    let pm = angle / JAVA_PI;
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
        let numerator = angle * f64::from(denom) / JAVA_PI;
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
fn parametric(token: &str) -> Option<(String, Mat2)> {
    let open = token.find('(')?;
    let name = &token[..open];
    let expr = token[open + 1..].strip_suffix(')')?;
    if name.is_empty() || !name.bytes().all(|b| b.is_ascii_alphabetic()) || expr.contains(')') {
        return None;
    }
    let angle = parse_angle(expr)?;
    let c = |re: f32, im: f32| C { re, im };
    let zero = C::ZERO;
    let (cos, sin) = (angle.cos() as f32, angle.sin() as f32);
    let (hc, hs) = ((angle / 2.0).cos() as f32, (angle / 2.0).sin() as f32);
    let m: Mat2 = match name.to_ascii_uppercase().as_str() {
        "PH" => [[c(cos, sin), zero], [zero, c(cos, sin)]],
        "RPH" => [[C::ONE, zero], [zero, c(cos, sin)]],
        "RX" => [[c(hc, 0.0), c(0.0, -hs)], [c(0.0, -hs), c(hc, 0.0)]],
        "RY" => [[c(hc, 0.0), c(-hs, 0.0)], [c(hs, 0.0), c(hc, 0.0)]],
        "RZ" => {
            let h = angle / 2.0;
            [
                [c((-h).cos() as f32, (-h).sin() as f32), zero],
                [zero, c(h.cos() as f32, h.sin() as f32)],
            ]
        }
        _ => return None,
    };
    Some((format!("{name}({})", format_angle(angle)), m))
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
    raw.split('#').next().unwrap_or("").trim()
}

/// One gate line in the ported format (`GATE [controls] [targets]`) with its label and matrix.
fn parse_gate_line(line: &str, line_no: usize) -> Option<Op> {
    let toks: Vec<&str> = line.split_whitespace().collect();
    if let [kw, list] = toks.as_slice()
        && kw.eq_ignore_ascii_case("MEASURE")
    {
        let targets = parse_list(list)?;
        let mut sorted = targets.clone();
        sorted.sort_unstable();
        if targets.is_empty() || sorted.windows(2).any(|w| w[0] == w[1]) {
            return None;
        }
        return Some(Op {
            gate: "MEASUREMENT".into(),
            mat: None,
            measure: true,
            controls_raw: "[]".into(),
            targets_raw: (*list).to_string(),
            controls: vec![],
            targets,
            line: line_no,
        });
    }
    let [gate, ctl, tgt] = toks.as_slice() else {
        return None;
    };
    let (label, mat) = if matches!(*gate, "H" | "X" | "Y" | "Z" | "S" | "T" | "SWAP") {
        ((*gate).to_string(), None)
    } else {
        let (label, m) = parametric(gate)?;
        (label, Some(m))
    };
    let controls = parse_list(ctl)?;
    let targets = parse_list(tgt)?;
    if targets.is_empty() {
        return None;
    }
    if label == "SWAP" && targets.len() != 2 {
        return None;
    }
    let mut all: Vec<usize> = controls.iter().chain(&targets).copied().collect();
    all.sort_unstable();
    if all.windows(2).any(|w| w[0] == w[1]) {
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
        line: line_no,
    })
}

/// `DEFINE KEY = <digits>`: the key and value, or `None` for any other DEFINE form.
fn parse_define(line: &str) -> Option<(String, String)> {
    let rest = line.strip_prefix("DEFINE")?;
    if !rest.starts_with(|c: char| c.is_ascii_whitespace()) {
        return None;
    }
    let (key, value) = rest.split_once('=')?;
    let (key, value) = (key.trim(), value.trim());
    if !is_ident(key)
        || value.is_empty()
        || value.len() > 3
        || !value.bytes().all(|b| b.is_ascii_digit())
    {
        return None;
    }
    Some((key.to_string(), value.to_string()))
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

struct Macro {
    params: Vec<String>,
    body: Vec<String>,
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

fn parse_circuit(src: &str) -> Option<Circuit> {
    if src.contains('\r') || !src.is_ascii() {
        return None;
    }
    let lines: Vec<&str> = src.split('\n').collect();
    let mut ops = Vec::new();
    let mut defines: Vec<(String, String)> = Vec::new();
    let mut macros: std::collections::HashMap<String, Macro> = std::collections::HashMap::new();
    let mut prelude = String::new();
    let apply = |defs: &[(String, String)], text: &str| -> String {
        defs.iter()
            .fold(text.to_string(), |acc, (k, v)| replace_word(&acc, k, v))
    };
    let mut i = 0;
    while i < lines.len() {
        let line = strip_comment(lines[i]);
        let line_no = i + 1;
        i += 1;
        if line.is_empty() {
            continue;
        }
        if line.starts_with("DEFINE") {
            let (k, v) = parse_define(line)?;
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
            loop {
                let raw = lines.get(i)?;
                i += 1;
                let l = strip_comment(raw);
                if l.is_empty() {
                    continue;
                }
                if l.eq_ignore_ascii_case("end") || l.eq_ignore_ascii_case("endmacro") {
                    break;
                }
                body.push(l.to_string());
            }
            prelude.push_str(&format!("Defined Macro: {name}\n"));
            macros.insert(name, Macro { params, body });
            continue;
        }
        if let Some((name, args)) = split_invocation(line)
            && let Some(m) = macros.get(name)
        {
            if args.contains('=') {
                return None;
            }
            let actuals: Vec<&str> = args
                .split(',')
                .map(str::trim)
                .filter(|a| !a.is_empty())
                .collect();
            if actuals.len() != m.params.len()
                || !actuals
                    .iter()
                    .all(|a| is_ident(a) || a.bytes().all(|b| b.is_ascii_digit()))
            {
                return None;
            }
            for (idx, body_line) in m.body.iter().enumerate() {
                let mut text = body_line.clone();
                for (p, a) in m.params.iter().zip(&actuals) {
                    text = replace_word(&text, p, a);
                }
                let text = apply(&defines, &text);
                let text = strip_comment(&text);
                if text.is_empty() {
                    continue;
                }
                ops.push(parse_gate_line(text, line_no + idx)?);
            }
            continue;
        }
        let text = apply(&defines, line);
        ops.push(parse_gate_line(&text, line_no)?);
    }
    let qubits = ops
        .iter()
        .flat_map(|o| o.controls.iter().chain(&o.targets))
        .max()
        .map_or(1, |m| m + 1);
    if qubits > MAX_QUBITS {
        return None;
    }
    Some(Circuit {
        ops,
        qubits,
        prelude,
    })
}

// ---- State vector ------------------------------------------------------------------------------

#[derive(Clone)]
struct State {
    n: usize,
    amps: Vec<C>,
}

impl State {
    /// `QuantumMeasurement.partialMeasurement`: sample, collapse, renormalize; returns the
    /// value `determineMeasuredValue` reports.
    fn measure(&mut self, q: usize, rng: &mut Rng) -> u8 {
        let bit = self.bit(q);
        let zero_prob: f64 = self
            .amps
            .iter()
            .enumerate()
            .filter(|(i, _)| i & bit == 0)
            .map(|(_, a)| f64::from(a.mag2()))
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
                p1 += f64::from(a.mag2());
            } else {
                p0 += f64::from(a.mag2());
            }
        }
        u8::from(p1 > p0)
    }

    /// `QuantumState.normalize` (f32 scale, skipped when already within epsilon of 1).
    fn normalize(&mut self) {
        const EPS: f64 = 0.5e-8;
        let norm_sq: f64 = self.amps.iter().map(|a| f64::from(a.mag2())).sum();
        if norm_sq > EPS * EPS && (norm_sq - 1.0).abs() > EPS {
            let norm = norm_sq.sqrt();
            if norm > 0.0 {
                let inv = 1.0f32 / (norm as f32);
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
        let cmask: usize = op.controls.iter().map(|&q| self.bit(q)).sum();
        if op.gate == "SWAP" {
            let (a, b) = (self.bit(op.targets[0]), self.bit(op.targets[1]));
            for i in 0..self.amps.len() {
                if i & cmask == cmask && i & a != 0 && i & b == 0 {
                    self.amps.swap(i, (i ^ a) | b);
                }
            }
            return;
        }
        let Some(m) = op.mat.or_else(|| gate_matrix(&op.gate)) else {
            return;
        };
        for &t in &op.targets {
            let tb = self.bit(t);
            for i in 0..self.amps.len() {
                if i & tb == 0 && i & cmask == cmask {
                    let (a0, a1) = (self.amps[i], self.amps[i | tb]);
                    self.amps[i] = m[0][0].mul(a0).add(m[0][1].mul(a1));
                    self.amps[i | tb] = m[1][0].mul(a0).add(m[1][1].mul(a1));
                }
            }
        }
    }
}

// ---- Randomness and shots ---------------------------------------------------------------------

/// xorshift64*; seeded from the clock, or from `CLIQ_SEED` when set (tests).
struct Rng(u64);

impl Rng {
    fn new() -> Self {
        let seed = std::env::var("CLIQ_SEED")
            .ok()
            .and_then(|v| v.parse::<u64>().ok())
            .unwrap_or_else(|| {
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
    step: usize,
    history: Vec<State>,
    out: String,
    rng: Rng,
    java_rng: JavaRandom,
}

impl Session<'_> {
    fn println(&mut self, s: &str) {
        self.out.push_str(s);
        self.out.push('\n');
    }

    fn print_state(&mut self) {
        let mut sb = String::new();
        for (i, a) in self.state.amps.iter().enumerate() {
            let p = a.mag2();
            if f64::from(p) > 1e-10 {
                let bits = format!("{:0width$b}", i, width = self.state.n);
                let _ = writeln!(
                    sb,
                    "  {WHITE}|{bits}\u{27E9}{RESET} : {BRIGHT_BLUE}{}{RESET} ({CYAN}P = {}{RESET})",
                    a.show(),
                    fmt_f(f64::from(p), 6)
                );
            }
        }
        if sb.is_empty() {
            let line = paint(DIM, "  (Zero vector)");
            self.println(&line);
        } else {
            self.out.push_str(&sb);
        }
    }

    fn reset(&mut self) {
        self.state = State::zero(self.circuit.qubits);
        self.step = 0;
        self.history.clear();
    }

    fn total(&self) -> usize {
        self.circuit.ops.len()
    }

    fn step_forward(&mut self) {
        if self.step >= self.total() {
            self.println(&warning("End of circuit reached."));
            return;
        }
        let circuit = self.circuit;
        let op = &circuit.ops[self.step];
        self.history.push(self.state.clone());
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
        if op.measure {
            for &t in &op.targets {
                let v = self.state.measure(t, &mut self.rng);
                self.println(&format!("  Measured qubit [{t}] = {v}"));
            }
        } else {
            self.state.apply(op);
        }
        self.step += 1;
        self.println(&info("New State Vector:"));
        self.print_state();
    }

    fn step_backward(&mut self) {
        if self.step == 0 {
            self.println(&warning("Already at the start of the circuit."));
            return;
        }
        self.step -= 1;
        let circuit = self.circuit;
        let op = &circuit.ops[self.step];
        let head = format!(
            "{}{}",
            paint(YELLOW, &format!("<-- Reverting Step {}: ", self.step + 1)),
            info(&op.label())
        );
        self.println(&head);
        match self.history.pop() {
            Some(s) => self.state = s,
            None => {
                eprintln!("Error: History is empty, cannot revert state.");
                return;
            }
        }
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
        while self.step < self.total() {
            self.step_forward();
        }
        self.println(&success("Final State Vector:"));
        self.print_state();
    }

    /// `frun`: the original fuses runs of single-target gates on one qubit with equal controls,
    /// then indexes the fused list with the circuit's own step counter (so `step` ends at the
    /// fused count, even when it started above zero). Reproduced as is.
    fn frun_all(&mut self, elapsed_ms: f64) {
        let circuit = self.circuit;
        let mut groups: Vec<Vec<usize>> = Vec::new();
        let mut i = 0;
        while i < circuit.ops.len() {
            let base = &circuit.ops[i];
            if base.targets.len() != 1 || base.measure {
                groups.push(vec![i]);
                i += 1;
                continue;
            }
            let mut j = i;
            while j < circuit.ops.len() {
                let g = &circuit.ops[j];
                if g.targets.len() != 1
                    || g.measure
                    || g.targets[0] != base.targets[0]
                    || g.controls != base.controls
                {
                    break;
                }
                j += 1;
            }
            groups.push((i..j).collect());
            i = j;
        }
        while self.step < groups.len() {
            if circuit.qubits < 20 {
                self.history.push(self.state.clone());
            }
            for &k in &groups[self.step] {
                let op = &circuit.ops[k];
                if op.measure {
                    for &t in &op.targets {
                        self.state.measure(t, &mut self.rng);
                    }
                } else {
                    self.state.apply(op);
                }
            }
            self.step += 1;
        }
        let l = format!(
            "Time elapsed: {} ms ({} s)",
            fmt_f(elapsed_ms, 3),
            fmt_f(elapsed_ms / 1000.0, 3)
        );
        self.println(&l);
    }

    /// `run <shots>`: fresh runs of the whole circuit, then a full measurement; the table the
    /// original prints. The interactive state is untouched.
    fn run_shots(&mut self, shots: usize) {
        let circuit = self.circuit;
        let n = circuit.qubits;
        let has_measure = circuit.ops.iter().any(|o| o.measure);
        let run_once = |rng: &mut Rng| -> State {
            let mut st = State::zero(n);
            for op in &circuit.ops {
                if op.measure {
                    for &t in &op.targets {
                        st.measure(t, rng);
                    }
                } else {
                    st.apply(op);
                }
            }
            st
        };
        let sample = |st: &State, rng: &mut Rng| -> usize {
            let total: f64 = st.amps.iter().map(|a| f64::from(a.mag2())).sum();
            let r = rng.next_f64() * total;
            let mut acc = 0.0;
            for (i, a) in st.amps.iter().enumerate() {
                acc += f64::from(a.mag2());
                if r < acc {
                    return i;
                }
            }
            st.amps.len() - 1
        };
        let mut keys: Vec<String> = Vec::new();
        let mut counts: Vec<usize> = Vec::new();
        let mut bump = |idx: usize| {
            let key = format!("{idx:0n$b}");
            match keys.iter().position(|k| *k == key) {
                Some(p) => counts[p] += 1,
                None => {
                    keys.push(key);
                    counts.push(1);
                }
            }
        };
        if has_measure {
            for _ in 0..shots {
                let st = run_once(&mut self.rng);
                bump(sample(&st, &mut self.rng));
            }
        } else {
            let st = run_once(&mut self.rng);
            let optimized = shots > 10
                && (n > 5 || std::thread::available_parallelism().map_or(1, |p| p.get()) > 2);
            if optimized && shots < 1000 {
                // OptimizedShotExecutor.sampleSequential on the shared seeded generator.
                let probs: Vec<f64> = st.amps.iter().map(|a| f64::from(a.mag2())).collect();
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
                    bump(out);
                }
            } else {
                for _ in 0..shots {
                    bump(sample(&st, &mut self.rng));
                }
            }
        }
        let l = format!("{}{}", info("Shots: "), highlight(&shots.to_string()));
        self.println(&l);
        let l = format!("{}{}", info("Qubits: "), highlight(&n.to_string()));
        self.println(&l);
        self.println(&info("Results:"));
        let w = n.max(9);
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
        let mut order = hashmap_order(&keys);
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
            let p = f64::from(a.mag2());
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
                "  draw",
                "          - Render the circuit as a colored diagram.",
            ),
        ] {
            let l = format!("{}{}", info(cmd), text);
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

/// Commands the native path cannot run yet (checked before anything is printed).
fn unsupported(command: &str) -> bool {
    if command == "draw" || command == "recompile" {
        return true;
    }
    if command.starts_with("run ") {
        let parts: Vec<&str> = command.split_whitespace().collect();
        if parts.len() == 2 {
            return matches!(parts[1].parse::<i32>(), Ok(n) if n > 5_000_000);
        }
    }
    false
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

/// Runs the session natively, or returns `None` (nothing written, stdin untouched or handed back
/// through `leftover`) when the original must answer.
pub fn try_run(args: &[OsString], leftover: &mut Option<Vec<u8>>) -> Option<ExitCode> {
    if std::env::var_os("RUST_ANYTHING_UNIT_REPL").is_some_and(|v| v == "original") {
        return None;
    }
    let [file] = args else { return None };
    let file = file.to_str()?;
    if file.starts_with('-') {
        return None;
    }
    let src = std::fs::read(file).ok()?;
    let src = String::from_utf8(src).ok()?;
    let circuit = parse_circuit(&src)?;
    if std::io::stdin().is_terminal() {
        return None;
    }
    let mut input = Vec::new();
    std::io::stdin().read_to_end(&mut input).ok()?;
    let text = match std::str::from_utf8(&input) {
        Ok(t) if !t.contains('\r') => t.to_owned(),
        _ => {
            *leftover = Some(input);
            return None;
        }
    };
    let mut commands: Vec<&str> = text.split('\n').collect();
    if commands.last() == Some(&"") {
        commands.pop();
    }
    let normalized: Vec<String> = commands.iter().map(|c| c.trim().to_lowercase()).collect();
    if normalized.iter().any(|c| unsupported(c)) {
        *leftover = Some(input);
        return None;
    }

    let mut s = Session {
        circuit: &circuit,
        state: State::zero(circuit.qubits),
        step: 0,
        history: Vec::new(),
        out: String::new(),
        rng: Rng::new(),
        java_rng: JavaRandom::new(42),
    };
    s.println("BLAS Optimization: ENABLED");
    s.println("SIMD Optimization: ENABLED");
    s.out.push_str(&circuit.prelude);
    let mut exited = false;
    for command in &normalized {
        s.out.push_str("\ncliq> ");
        if command.is_empty() {
            continue;
        }
        if let Some(rest) = command.strip_prefix("run ") {
            let parts: Vec<&str> = command.split_whitespace().collect();
            if parts.len() == 2 {
                match parts[1].parse::<i32>() {
                    Ok(n) if n > 0 => s.run_shots(n as usize),
                    Ok(_) => s.println(&warning("Shots must be a positive integer.")),
                    Err(_) => s.println(&warning("Invalid shots number. Usage: run <shots>")),
                }
                continue;
            }
            let _ = rest;
        }
        if let Some(rest) = command.strip_prefix("show ") {
            s.show(rest.trim());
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
            "frun" => {
                let t = std::time::Instant::now();
                s.frun_all(0.0);
                // Replace the placeholder timing line with the measured one.
                let measured = t.elapsed().as_secs_f64() * 1000.0;
                let line = format!(
                    "Time elapsed: {} ms ({} s)\n",
                    fmt_f(measured, 3),
                    fmt_f(measured / 1000.0, 3)
                );
                let cut = s.out.rfind("Time elapsed:").unwrap_or(s.out.len());
                s.out.truncate(cut);
                s.out.push_str(&line);
            }
            "rrun" => {
                s.reset();
                s.run_all();
            }
            "exit" | "quit" => {
                s.println(&info("Exiting."));
                exited = true;
                break;
            }
            "help" => s.help(),
            _ => s.println(&warning(
                "Unknown command. Type 'help' for a list of commands.",
            )),
        }
    }
    if !exited {
        s.out.push_str("\ncliq> ");
        s.out.push_str(&info("\nExiting."));
        s.out.push('\n');
    }
    let stderr = std::io::stderr();
    let _ = stderr.lock().write_all(legacy_jline_warning().as_bytes());
    let stdout = std::io::stdout();
    let _ = stdout.lock().write_all(s.out.as_bytes());
    let _ = stdout.lock().flush();
    Some(ExitCode::SUCCESS)
}

#[cfg(test)]
mod tests {
    use super::*;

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
        assert!(parse_circuit("H [0\n").is_none());
        assert!(parse_circuit("T [] [0]\n").is_some());
        assert!(parse_circuit("U [] [0]\n").is_none());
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
        assert_eq!(parse_angle("pi*3/4"), None);
        assert_eq!(format_angle(JAVA_PI / 4.0), "\u{3c0}/4");
        assert_eq!(format_angle(-JAVA_PI / 2.0), "-\u{3c0}/2");
        assert_eq!(format_angle(3.0 * JAVA_PI / 4.0), "3\u{3c0}/4");
        assert_eq!(format_angle(2.0 * JAVA_PI), "2\u{3c0}");
        assert_eq!(format_angle(0.5), "0.500000");
        assert_eq!(format_angle(-0.5), "-0.500000");
        assert_eq!(format_angle(0.0), "0");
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
        assert_eq!(c.ops[0].line, 7);
        assert_eq!(c.ops[1].line, 8);
        assert_eq!(c.ops[2].line, 8);
        assert_eq!(
            c.prelude,
            "Defined: a = 0\nDefined: b = 1\nDefined Macro: BELL\n"
        );
        assert!(parse_circuit("DEFINE a = pi\n").is_none());
        assert!(parse_circuit("DEFINE a = 0\nH [] [a+1]\n").is_none());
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
            line: 1,
        });
        let mut rng = Rng(12345);
        let v = st.measure(0, &mut rng);
        assert_eq!(st.amps[usize::from(v)].show(), "1.000");
        assert_eq!(st.amps[usize::from(1 - v)].show(), "0");
    }
}
