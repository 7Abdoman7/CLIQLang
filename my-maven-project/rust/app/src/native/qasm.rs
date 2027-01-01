//! OpenQASM 2.0 and 3.0 import and export (ADR-056).
//!
//! Import reads the common subset of both versions (registers, the gates of `qelib1.inc` and
//! `stdgates.inc`, `gate` definitions, the `ctrl`/`negctrl`/`inv`/`pow` modifiers, measurement,
//! `if` on measured bits and `while`) and writes the circuit as CLIQ text, which the normal
//! parser then reads. Anything else is an error naming the line and the construct.
//!
//! Export writes a parsed CLIQ circuit as OpenQASM 3.0 (or 2.0 where it can be expressed).
//!
//! Qubits are flattened in declaration order: `qreg a[2]; qreg b[1];` gives CLIQ qubits 0, 1
//! (`a`) and 2 (`b`). A measurement `measure q[i] -> c[j]` becomes `MEASURE [i]`; a condition on
//! `c[j]` reads qubit `i`'s last outcome, so a condition on a bit whose qubit has since been
//! measured into another bit is refused rather than silently read wrong.
//! The text has no place for `c[j]`: `Source::into` says which bits each `MEASURE` writes, and
//! the shots of the program are counted over them (ADR-067).

use super::limits::{
    MAX_BLOCK_DEPTH, MAX_EXPR_DEPTH, join_all, too_deep_message, too_nested_message,
};
use std::collections::BTreeMap;
use std::collections::HashMap;
use std::fmt::Write as _;

use super::gates;
use super::{C, Circuit, Cond, Mat2, Op, Register, Source, WIDE_MAX_QUBITS, has_measure};

use std::f64::consts::PI;

// ---- Lexer -------------------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq)]
enum T {
    Id(String),
    /// A number and whether it was written as an integer.
    Num(f64, bool),
    Str(String),
    Sym(&'static str),
    /// `$n`, a physical qubit (OpenQASM 3).
    Phys(usize),
}

#[derive(Clone, Debug)]
struct Tok {
    t: T,
    line: usize,
}

const SYMS: [&str; 32] = [
    "->", "==", "!=", "<=", ">=", "&&", "||", "**", "<<", ">>", "++", "+=", "-=", ";", ",", "(",
    ")", "[", "]", "{", "}", "+", "-", "*", "/", "^", "%", "!", "~", "@", "=", ":",
];
const SYMS_MORE: [&str; 3] = ["<", ">", "."];

fn lex(src: &str) -> Result<Vec<Tok>, String> {
    let chars: Vec<char> = src.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    let mut line = 1;
    while i < chars.len() {
        let c = chars[i];
        if c == '\n' {
            line += 1;
            i += 1;
            continue;
        }
        if c.is_whitespace() {
            i += 1;
            continue;
        }
        let rest: String = chars[i..chars.len().min(i + 8)].iter().collect();
        if rest.starts_with("//") {
            while i < chars.len() && chars[i] != '\n' {
                i += 1;
            }
            continue;
        }
        if rest.starts_with("/*") {
            i += 2;
            while i < chars.len() && !(chars[i] == '*' && chars.get(i + 1) == Some(&'/')) {
                if chars[i] == '\n' {
                    line += 1;
                }
                i += 1;
            }
            if i >= chars.len() {
                return Err(format!("line {line}: a /* comment is never closed"));
            }
            i += 2;
            continue;
        }
        if rest.starts_with("#pragma") || rest.starts_with("pragma") && out.is_empty() {
            // pragmas are hints to a compiler: skipped
            while i < chars.len() && chars[i] != '\n' {
                i += 1;
            }
            continue;
        }
        if c.is_ascii_digit() || (c == '.' && chars.get(i + 1).is_some_and(char::is_ascii_digit)) {
            let start = i;
            let mut int = true;
            while i < chars.len() && (chars[i].is_ascii_digit() || chars[i] == '_') {
                i += 1;
            }
            if i < chars.len() && chars[i] == '.' {
                int = false;
                i += 1;
                while i < chars.len() && chars[i].is_ascii_digit() {
                    i += 1;
                }
            }
            if i < chars.len() && (chars[i] == 'e' || chars[i] == 'E') {
                let save = i;
                i += 1;
                if i < chars.len() && (chars[i] == '+' || chars[i] == '-') {
                    i += 1;
                }
                if i < chars.len() && chars[i].is_ascii_digit() {
                    int = false;
                    while i < chars.len() && chars[i].is_ascii_digit() {
                        i += 1;
                    }
                } else {
                    i = save;
                }
            }
            let text: String = chars[start..i].iter().filter(|&&c| c != '_').collect();
            if i < chars.len() && (chars[i].is_alphabetic() || chars[i] == '_') {
                let unit: String = chars[i..]
                    .iter()
                    .take_while(|c| c.is_alphanumeric())
                    .collect();
                return Err(format!(
                    "line {line}: '{text}{unit}' is not supported (durations and imaginary numbers have no meaning in CLIQ)"
                ));
            }
            let v: f64 = text
                .parse()
                .map_err(|_| format!("line {line}: '{text}' is not a number"))?;
            out.push(Tok {
                t: T::Num(v, int),
                line,
            });
            continue;
        }
        if c.is_alphabetic() || c == '_' {
            let start = i;
            while i < chars.len() && (chars[i].is_alphanumeric() || chars[i] == '_') {
                i += 1;
            }
            out.push(Tok {
                t: T::Id(chars[start..i].iter().collect()),
                line,
            });
            continue;
        }
        if c == '$' {
            let start = i + 1;
            i += 1;
            while i < chars.len() && chars[i].is_ascii_digit() {
                i += 1;
            }
            let text: String = chars[start..i].iter().collect();
            let n = text
                .parse()
                .map_err(|_| format!("line {line}: '$' must be followed by a qubit number"))?;
            out.push(Tok {
                t: T::Phys(n),
                line,
            });
            continue;
        }
        if c == '"' || c == '\'' {
            let start = i + 1;
            i += 1;
            while i < chars.len() && chars[i] != c && chars[i] != '\n' {
                i += 1;
            }
            if i >= chars.len() || chars[i] != c {
                return Err(format!("line {line}: a string is never closed"));
            }
            out.push(Tok {
                t: T::Str(chars[start..i].iter().collect()),
                line,
            });
            i += 1;
            continue;
        }
        let Some(sym) = SYMS
            .iter()
            .chain(&SYMS_MORE)
            .find(|s| rest.starts_with(**s))
        else {
            return Err(format!("line {line}: unexpected character '{c}'"));
        };
        i += sym.chars().count();
        out.push(Tok {
            t: T::Sym(sym),
            line,
        });
    }
    Ok(out)
}

// ---- Expressions -------------------------------------------------------------------------------

#[derive(Clone, Debug)]
enum E {
    Num(f64),
    Var(String),
    Neg(Box<E>),
    Bin(&'static str, Box<E>, Box<E>),
    Call(String, Box<E>),
}

fn eval(e: &E, env: &HashMap<String, f64>, line: usize) -> Result<f64, String> {
    Ok(match e {
        E::Num(v) => *v,
        E::Var(name) => match name.as_str() {
            _ if env.contains_key(name) => env[name],
            "pi" | "π" => PI,
            "tau" | "τ" => std::f64::consts::TAU,
            "euler" | "ℇ" => std::f64::consts::E,
            _ => {
                return Err(format!(
                    "line {line}: '{name}' is not a known angle (only gate parameters, pi, tau and euler are)"
                ));
            }
        },
        E::Neg(a) => -eval(a, env, line)?,
        E::Bin(op, a, b) => {
            let (x, y) = (eval(a, env, line)?, eval(b, env, line)?);
            match *op {
                "+" => x + y,
                "-" => x - y,
                "*" => x * y,
                "/" => x / y,
                "%" => x % y,
                _ => x.powf(y),
            }
        }
        E::Call(f, a) => {
            let x = eval(a, env, line)?;
            match f.as_str() {
                "sin" => x.sin(),
                "cos" => x.cos(),
                "tan" => x.tan(),
                "exp" => x.exp(),
                "ln" | "log" => x.ln(),
                "sqrt" => x.sqrt(),
                "asin" | "arcsin" => x.asin(),
                "acos" | "arccos" => x.acos(),
                "atan" | "arctan" => x.atan(),
                _ => return Err(format!("line {line}: '{f}' is not a known function")),
            }
        }
    })
}

// ---- Parsed statements -------------------------------------------------------------------------

#[derive(Clone, Debug)]
enum Arg {
    /// A register or a gate argument, with an optional index.
    Name(String, Option<usize>),
    Phys(usize),
}

#[derive(Clone, Debug)]
enum Mod {
    Ctrl(E, bool),
    Inv,
    Pow(E),
}

#[derive(Clone, Debug)]
struct Call {
    mods: Vec<Mod>,
    name: String,
    params: Vec<E>,
    args: Vec<Arg>,
    line: usize,
}

#[derive(Clone)]
struct GateDef {
    params: Vec<String>,
    qargs: Vec<String>,
    body: Vec<Call>,
}

/// What a bit holds: never written (0), the last outcome of a qubit (as of that qubit's
/// measurement number), or something CLIQ cannot follow.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Bit {
    Never,
    Fresh(usize, u64),
    Unknown,
}

/// A condition on measured bits, before it is written as CLIQ.
#[derive(Clone, Debug)]
enum Cnd {
    Const(bool),
    /// Qubit, equal (or not), value (0 or 1).
    Term(usize, bool, u32),
    And(Box<Cnd>, Box<Cnd>),
    Or(Box<Cnd>, Box<Cnd>),
}

impl Cnd {
    fn and(a: Cnd, b: Cnd) -> Cnd {
        match (a, b) {
            (Cnd::Const(false), _) | (_, Cnd::Const(false)) => Cnd::Const(false),
            (Cnd::Const(true), x) | (x, Cnd::Const(true)) => x,
            (a, b) => Cnd::And(Box::new(a), Box::new(b)),
        }
    }
    fn or(a: Cnd, b: Cnd) -> Cnd {
        match (a, b) {
            (Cnd::Const(true), _) | (_, Cnd::Const(true)) => Cnd::Const(true),
            (Cnd::Const(false), x) | (x, Cnd::Const(false)) => x,
            (a, b) => Cnd::Or(Box::new(a), Box::new(b)),
        }
    }
    fn not(self) -> Cnd {
        match self {
            Cnd::Const(b) => Cnd::Const(!b),
            Cnd::Term(q, eq, v) => Cnd::Term(q, !eq, v),
            Cnd::And(a, b) => Cnd::or(a.not(), b.not()),
            Cnd::Or(a, b) => Cnd::and(a.not(), b.not()),
        }
    }
    fn cliq(&self) -> String {
        let wrap = |c: &Cnd| match c {
            Cnd::And(..) | Cnd::Or(..) => format!("({})", c.cliq()),
            _ => c.cliq(),
        };
        match self {
            Cnd::Const(_) => unreachable!("constant conditions are folded away"),
            Cnd::Term(q, eq, v) => format!("[{q}] {} {v}", if *eq { "==" } else { "!=" }),
            Cnd::And(a, b) => format!("{} and {}", wrap(a), wrap(b)),
            Cnd::Or(a, b) => format!("{} or {}", wrap(a), wrap(b)),
        }
    }
}

/// A condition as written, over bits, before it is resolved to qubits.
#[derive(Clone, Debug)]
enum BitCond {
    Const(bool),
    /// Bits (LSB first) compared to a value.
    Eq(Vec<usize>, bool, u64, String),
    And(Box<BitCond>, Box<BitCond>),
    Or(Box<BitCond>, Box<BitCond>),
    Not(Box<BitCond>),
}

impl BitCond {
    /// The classical bits the condition reads.
    fn bits(&self, out: &mut Vec<usize>) {
        match self {
            BitCond::Const(_) => {}
            BitCond::Eq(bits, ..) => out.extend(bits),
            BitCond::Not(a) => a.bits(out),
            BitCond::And(a, b) | BitCond::Or(a, b) => {
                a.bits(out);
                b.bits(out);
            }
        }
    }
}

/// One `if` or `else if` of a chain, its condition resolved to qubits.
struct Arm {
    line: usize,
    /// The line of the `else` that follows it.
    else_line: usize,
    cond: Cnd,
    then: Vec<Line>,
}

// ---- Importer ----------------------------------------------------------------------------------

/// Gates the importer knows without a definition. `ctrl` leading operands are controls.
#[derive(Clone, Copy)]
enum Native {
    /// A fixed one-qubit gate (CLIQ name).
    Fixed(&'static str),
    /// A parametric one-qubit gate (CLIQ name) and how many angles it takes.
    Rot(&'static str, usize),
    /// `cu(theta, phi, lambda, gamma)`: `e^{i gamma} U(theta, phi, lambda)`.
    Cu,
    Swap,
    /// A two-qubit gate (CLIQ name) and how many angles it takes.
    Two(&'static str, usize),
    GPhase,
}

/// `(gate, built-in controls)` for a standard gate name.
fn native(name: &str) -> Option<(Native, usize)> {
    use Native::*;
    Some(match name {
        "id" | "u0" => (Fixed("I"), 0),
        "x" => (Fixed("X"), 0),
        "y" => (Fixed("Y"), 0),
        "z" => (Fixed("Z"), 0),
        "h" => (Fixed("H"), 0),
        "s" => (Fixed("S"), 0),
        "sdg" => (Fixed("Sdg"), 0),
        "t" => (Fixed("T"), 0),
        "tdg" => (Fixed("Tdg"), 0),
        "sx" => (Fixed("SX"), 0),
        "sxdg" => (Fixed("SXdg"), 0),
        "rx" => (Rot("Rx", 1), 0),
        "ry" => (Rot("Ry", 1), 0),
        "rz" => (Rot("Rz", 1), 0),
        "p" | "phase" | "u1" => (Rot("P", 1), 0),
        "u2" => (Rot("U2", 2), 0),
        "u3" | "u" | "U" => (Rot("U3", 3), 0),
        "cx" | "CX" | "cnot" => (Fixed("X"), 1),
        "cy" => (Fixed("Y"), 1),
        "cz" => (Fixed("Z"), 1),
        "ch" => (Fixed("H"), 1),
        "cs" => (Fixed("S"), 1),
        "csdg" => (Fixed("Sdg"), 1),
        "csx" => (Fixed("SX"), 1),
        "ccx" | "toffoli" => (Fixed("X"), 2),
        "ccz" => (Fixed("Z"), 2),
        "c3x" => (Fixed("X"), 3),
        "c3sqrtx" => (Fixed("SX"), 3),
        "c4x" => (Fixed("X"), 4),
        "cp" | "cphase" | "cu1" => (Rot("P", 1), 1),
        "crx" => (Rot("Rx", 1), 1),
        "cry" => (Rot("Ry", 1), 1),
        "crz" => (Rot("Rz", 1), 1),
        "cu3" => (Rot("U3", 3), 1),
        "cu" => (Cu, 1),
        "swap" => (Swap, 0),
        "cswap" | "fredkin" => (Swap, 1),
        "iswap" => (Two("ISWAP", 0), 0),
        "rxx" => (Two("RXX", 1), 0),
        "ryy" => (Two("RYY", 1), 0),
        "rzz" => (Two("RZZ", 1), 0),
        "gphase" => (GPhase, 0),
        _ => return None,
    })
}

/// Standard gates with no single CLIQ equivalent, as Qiskit defines them.
const PRELUDE: &str = "
gate rccx a,b,c { u2(0,pi) c; u1(pi/4) c; cx b,c; u1(-pi/4) c; cx a,c; u1(pi/4) c; cx b,c; u1(-pi/4) c; u2(0,pi) c; }
gate rc3x a,b,c,d { u2(0,pi) d; u1(pi/4) d; cx c,d; u1(-pi/4) d; u2(0,pi) d; cx a,d; u1(pi/4) d; cx b,d; u1(-pi/4) d; cx a,d; u1(pi/4) d; cx b,d; u1(-pi/4) d; u2(0,pi) d; u1(pi/4) d; cx c,d; u1(-pi/4) d; u2(0,pi) d; }
gate rzx(theta) a,b { h b; cx a,b; rz(theta) b; cx a,b; h b; }
gate ecr a,b { rzx(pi/4) a,b; x a; rzx(-pi/4) a,b; }
gate dcx a,b { cx a,b; cx b,a; }
";

/// The definitions export writes for gates outside the standard includes. Import reads a
/// definition with exactly this text (spacing aside) as the CLIQ gate itself.
const CANONICAL: [(&str, &str); 4] = [
    (
        "iswap",
        "gate iswap a, b { s a; s b; h a; cx a, b; cx b, a; h b; }",
    ),
    (
        "rxx",
        "gate rxx(theta) a, b { h a; h b; cx a, b; rz(theta) b; cx a, b; h a; h b; }",
    ),
    (
        "ryy",
        "gate ryy(theta) a, b { rx(pi/2) a; rx(pi/2) b; cx a, b; rz(theta) b; cx a, b; rx(-pi/2) a; rx(-pi/2) b; }",
    ),
    (
        "rzz",
        "gate rzz(theta) a, b { cx a, b; rz(theta) b; cx a, b; }",
    ),
];

fn squash(s: &str) -> String {
    s.chars().filter(|c| !c.is_whitespace()).collect()
}

struct Frame {
    params: HashMap<String, f64>,
    qargs: HashMap<String, usize>,
    /// The line of the call.
    line: usize,
}

struct Importer {
    toks: Vec<Tok>,
    pos: usize,
    version: u8,
    qregs: Vec<(String, usize, usize)>,
    cregs: Vec<(String, usize, usize)>,
    nqubits: usize,
    /// The line that declared the last qubit.
    last_qubit: usize,
    nbits: usize,
    physical: bool,
    defs: HashMap<String, GateDef>,
    bits: Vec<Bit>,
    serial: Vec<u64>,
    /// How deep inside `if`/`while` bodies the statement being read is.
    depth: usize,
    /// How deep inside gate definitions the expansion is (a guard against recursion).
    expand: usize,
    /// How deep the expression or condition being read is.
    nesting: usize,
    /// For [`gates`]: a call on one or two qubits is recorded, not expanded.
    applied: Option<Vec<Applied>>,
}

/// A gate or measurement of a program, as it writes it.
pub(super) struct Applied {
    pub line: usize,
    pub name: String,
    pub qubits: Vec<usize>,
}

type R<T> = Result<T, String>;

fn err_on<X>(line: usize, msg: impl std::fmt::Display) -> R<X> {
    Err(format!("line {line}: {msg}"))
}

/// Whether `size` more qubits or bits fit beside the `have` there are. Every shot and every step
/// `backward` can undo has its own copy of the bits, so a program gets as many of them as a
/// circuit can have qubits.
fn fits(have: usize, size: usize, what: &str, line: usize) -> R<()> {
    if size > WIDE_MAX_QUBITS - have {
        return err_on(
            line,
            format!("the program declares more than {WIDE_MAX_QUBITS} {what}"),
        );
    }
    Ok(())
}

impl Importer {
    fn new(toks: Vec<Tok>) -> Self {
        Importer {
            toks,
            pos: 0,
            version: 2,
            qregs: Vec::new(),
            cregs: Vec::new(),
            nqubits: 0,
            last_qubit: 1,
            nbits: 0,
            physical: false,
            defs: HashMap::new(),
            bits: Vec::new(),
            serial: Vec::new(),
            depth: 0,
            expand: 0,
            nesting: 0,
            applied: None,
        }
    }

    fn line(&self) -> usize {
        self.toks
            .get(self.pos)
            .or(self.toks.last())
            .map_or(1, |t| t.line)
    }

    fn peek(&self) -> Option<&T> {
        self.toks.get(self.pos).map(|t| &t.t)
    }

    fn peek_at(&self, k: usize) -> Option<&T> {
        self.toks.get(self.pos + k).map(|t| &t.t)
    }

    fn err<X>(&self, msg: impl std::fmt::Display) -> R<X> {
        err_on(self.line(), msg)
    }

    fn is_sym(&self, s: &str) -> bool {
        matches!(self.peek(), Some(T::Sym(x)) if *x == s)
    }

    fn eat(&mut self, s: &str) -> bool {
        if self.is_sym(s) {
            self.pos += 1;
            true
        } else {
            false
        }
    }

    fn expect(&mut self, s: &str) -> R<()> {
        if self.eat(s) {
            Ok(())
        } else {
            let got = self.describe();
            self.err(format!("expected '{s}', found {got}"))
        }
    }

    fn describe(&self) -> String {
        match self.peek() {
            None => "the end of the file".into(),
            Some(T::Id(s)) => format!("'{s}'"),
            Some(T::Num(v, _)) => format!("'{v}'"),
            Some(T::Str(s)) => format!("\"{s}\""),
            Some(T::Sym(s)) => format!("'{s}'"),
            Some(T::Phys(n)) => format!("'${n}'"),
        }
    }

    fn ident(&mut self) -> R<String> {
        match self.peek().cloned() {
            Some(T::Id(s)) => {
                self.pos += 1;
                Ok(s)
            }
            _ => {
                let got = self.describe();
                self.err(format!("expected a name, found {got}"))
            }
        }
    }

    fn int(&mut self) -> R<usize> {
        match self.peek().cloned() {
            Some(T::Num(v, true)) if (0.0..1e9).contains(&v) => {
                self.pos += 1;
                Ok(v as usize)
            }
            _ => {
                let got = self.describe();
                self.err(format!("expected a whole number, found {got}"))
            }
        }
    }

    // -- expressions

    fn expr(&mut self) -> R<E> {
        self.expr_bp(0)
    }

    /// One more level of an expression that has not been finished.
    fn deeper(&mut self) -> R<()> {
        self.nesting += 1;
        if self.nesting > MAX_EXPR_DEPTH {
            return self.err(too_deep_message());
        }
        Ok(())
    }

    fn expr_bp(&mut self, min: u8) -> R<E> {
        // brackets and signs recurse, and each operator of a chain makes the tree one higher
        let outer = self.nesting;
        self.deeper()?;
        let mut lhs = if self.eat("-") {
            E::Neg(Box::new(self.expr_bp(5)?))
        } else if self.eat("+") {
            self.expr_bp(5)?
        } else if self.eat("(") {
            let e = self.expr()?;
            self.expect(")")?;
            e
        } else {
            match self.peek().cloned() {
                Some(T::Num(v, _)) => {
                    self.pos += 1;
                    E::Num(v)
                }
                Some(T::Id(name)) => {
                    self.pos += 1;
                    if self.eat("(") {
                        let a = self.expr()?;
                        self.expect(")")?;
                        E::Call(name, Box::new(a))
                    } else {
                        E::Var(name)
                    }
                }
                _ => {
                    let got = self.describe();
                    return self.err(format!("expected an angle expression, found {got}"));
                }
            }
        };
        loop {
            let (op, bp, right): (&'static str, u8, u8) = match self.peek() {
                Some(T::Sym("+")) => ("+", 1, 2),
                Some(T::Sym("-")) => ("-", 1, 2),
                Some(T::Sym("*")) => ("*", 3, 4),
                Some(T::Sym("/")) => ("/", 3, 4),
                Some(T::Sym("%")) => ("%", 3, 4),
                Some(T::Sym("^" | "**")) => ("^", 7, 6),
                _ => break,
            };
            if bp < min {
                break;
            }
            self.pos += 1;
            self.deeper()?;
            let rhs = self.expr_bp(right)?;
            lhs = E::Bin(op, Box::new(lhs), Box::new(rhs));
        }
        self.nesting = outer;
        Ok(lhs)
    }

    // -- arguments and calls

    fn arg(&mut self) -> R<Arg> {
        if let Some(T::Phys(n)) = self.peek().cloned() {
            self.pos += 1;
            return Ok(Arg::Phys(n));
        }
        let name = self.ident()?;
        if self.eat("[") {
            let i = self.int()?;
            if self.is_sym(":") || self.is_sym(",") {
                return self.err(
                    "register slices and index lists are not supported; name the qubits one by one",
                );
            }
            self.expect("]")?;
            return Ok(Arg::Name(name, Some(i)));
        }
        Ok(Arg::Name(name, None))
    }

    fn modifiers(&mut self) -> R<Vec<Mod>> {
        let mut mods = Vec::new();
        while let Some(T::Id(w)) = self.peek().cloned() {
            if !matches!(w.as_str(), "ctrl" | "negctrl" | "inv" | "pow") {
                break;
            }
            let save = self.pos;
            self.pos += 1;
            let arg = if self.eat("(") {
                let e = self.expr()?;
                self.expect(")")?;
                Some(e)
            } else {
                None
            };
            if !self.eat("@") {
                self.pos = save;
                break;
            }
            mods.push(match w.as_str() {
                "ctrl" => Mod::Ctrl(arg.unwrap_or(E::Num(1.0)), false),
                "negctrl" => Mod::Ctrl(arg.unwrap_or(E::Num(1.0)), true),
                "inv" => Mod::Inv,
                _ => match arg {
                    Some(e) => Mod::Pow(e),
                    None => return self.err("pow @ needs an exponent: pow(2) @"),
                },
            });
        }
        Ok(mods)
    }

    fn call(&mut self) -> R<Call> {
        let line = self.line();
        let mods = self.modifiers()?;
        let name = self.ident()?;
        let mut params = Vec::new();
        if self.eat("(") && !self.eat(")") {
            loop {
                params.push(self.expr()?);
                if self.eat(")") {
                    break;
                }
                self.expect(",")?;
            }
        }
        let mut args = Vec::new();
        if !self.is_sym(";") {
            loop {
                args.push(self.arg()?);
                if !self.eat(",") {
                    break;
                }
            }
        }
        self.expect(";")?;
        Ok(Call {
            mods,
            name,
            params,
            args,
            line,
        })
    }

    // -- declarations

    fn declare_q(&mut self, name: String, size: usize, line: usize) -> R<()> {
        if self.physical {
            return err_on(
                line,
                "physical qubits ($0, $1, ...) cannot be mixed with declared qubits",
            );
        }
        if self.qregs.iter().any(|r| r.0 == name) || self.cregs.iter().any(|r| r.0 == name) {
            return err_on(line, format!("'{name}' is declared twice"));
        }
        fits(self.nqubits, size, "qubits", line)?;
        self.qregs.push((name, self.nqubits, size));
        self.nqubits += size;
        self.last_qubit = line;
        self.serial.resize(self.nqubits, 0);
        Ok(())
    }

    fn declare_c(&mut self, name: String, size: usize, line: usize) -> R<()> {
        if self.qregs.iter().any(|r| r.0 == name) || self.cregs.iter().any(|r| r.0 == name) {
            return err_on(line, format!("'{name}' is declared twice"));
        }
        fits(self.nbits, size, "classical bits", line)?;
        self.cregs.push((name, self.nbits, size));
        self.nbits += size;
        self.bits.resize(self.nbits, Bit::Never);
        Ok(())
    }

    fn qubits_of(&mut self, a: &Arg, frame: Option<&Frame>, line: usize) -> R<Vec<usize>> {
        let at = |m: String| Err(format!("line {line}: {m}"));
        match a {
            Arg::Phys(n) => {
                if !self.qregs.is_empty() {
                    return at(
                        "physical qubits ($0, $1, ...) cannot be mixed with declared qubits".into(),
                    );
                }
                if frame.is_some() {
                    return at("a gate definition cannot use physical qubits".into());
                }
                self.physical = true;
                if *n >= self.nqubits {
                    fits(0, n + 1, "qubits", line)?;
                    self.nqubits = n + 1;
                    self.last_qubit = line;
                    self.serial.resize(self.nqubits, 0);
                }
                Ok(vec![*n])
            }
            Arg::Name(name, idx) => {
                if let Some(f) = frame {
                    if idx.is_some() {
                        return at(format!("'{name}' is a gate argument and cannot be indexed"));
                    }
                    return match f.qargs.get(name) {
                        Some(&q) => Ok(vec![q]),
                        None => at(format!("'{name}' is not an argument of this gate")),
                    };
                }
                let Some(&(_, off, size)) = self.qregs.iter().find(|r| &r.0 == name) else {
                    if self.cregs.iter().any(|r| &r.0 == name) {
                        return at(format!("'{name}' is a classical register, not qubits"));
                    }
                    return at(format!("'{name}' is not a declared qubit register"));
                };
                match idx {
                    Some(i) if *i >= size => at(format!(
                        "{name}[{i}] is out of range: '{name}' has {size} qubit(s)"
                    )),
                    Some(i) => Ok(vec![off + i]),
                    None => Ok((off..off + size).collect()),
                }
            }
        }
    }

    fn bits_of(&self, a: &Arg, line: usize) -> R<Vec<usize>> {
        let Arg::Name(name, idx) = a else {
            return Err(format!(
                "line {line}: a measurement result goes to a bit, not to a qubit"
            ));
        };
        let Some(&(_, off, size)) = self.cregs.iter().find(|r| &r.0 == name) else {
            return Err(format!(
                "line {line}: '{name}' is not a declared bit register"
            ));
        };
        match idx {
            Some(i) if *i >= size => Err(format!(
                "line {line}: {name}[{i}] is out of range: '{name}' has {size} bit(s)"
            )),
            Some(i) => Ok(vec![off + i]),
            None => Ok((off..off + size).collect()),
        }
    }

    // -- statements

    fn program(&mut self, out: &mut Vec<Line>) -> R<()> {
        if let Some(T::Id(w)) = self.peek()
            && w == "OPENQASM"
        {
            self.pos += 1;
            let v = match self.peek().cloned() {
                Some(T::Num(v, _)) => v,
                _ => return self.err("expected a version after OPENQASM"),
            };
            self.pos += 1;
            self.version = match v {
                2.0 => 2,
                3.0 => 3,
                _ if (3.0..4.0).contains(&v) => 3,
                _ => return self.err(format!("OpenQASM {v} is not supported (2.0 and 3.0 are)")),
            };
            self.expect(";")?;
        }
        while self.pos < self.toks.len() {
            self.statement(out)?;
        }
        Ok(())
    }

    fn statement(&mut self, out: &mut Vec<Line>) -> R<()> {
        let line = self.line();
        let word = match self.peek().cloned() {
            Some(T::Id(w)) => w,
            Some(T::Phys(_)) => {
                let c = self.call()?;
                return self.exec(&c, None, out);
            }
            Some(T::Sym("{")) => {
                return self.err("a '{' block is only allowed after if, else or while");
            }
            _ => {
                let got = self.describe();
                return self.err(format!("expected a statement, found {got}"));
            }
        };
        let unsupported = |what: &str| -> R<()> {
            Err(format!(
                "line {line}: {what} not supported by CLIQ's OpenQASM import"
            ))
        };
        match word.as_str() {
            "OPENQASM" => self.err("OPENQASM must be the first statement"),
            "include" => {
                self.pos += 1;
                let Some(T::Str(file)) = self.peek().cloned() else {
                    return self.err("expected a file name after include");
                };
                self.pos += 1;
                self.expect(";")?;
                if matches!(file.as_str(), "qelib1.inc" | "stdgates.inc") {
                    Ok(())
                } else {
                    Err(format!(
                        "line {line}: include \"{file}\": only qelib1.inc and stdgates.inc are built in; paste the file's gate definitions in instead"
                    ))
                }
            }
            "qreg" | "creg" => {
                self.pos += 1;
                let name = self.ident()?;
                self.expect("[")?;
                let n = self.int()?;
                self.expect("]")?;
                self.expect(";")?;
                if word == "qreg" {
                    self.declare_q(name, n, line)
                } else {
                    self.declare_c(name, n, line)
                }
            }
            "qubit" | "bit" => {
                self.pos += 1;
                let n = if self.eat("[") {
                    let n = self.int()?;
                    self.expect("]")?;
                    n
                } else {
                    1
                };
                let name = self.ident()?;
                if self.is_sym("=") {
                    return unsupported("initialising a declaration ('bit c = measure q;') is");
                }
                self.expect(";")?;
                if word == "qubit" {
                    self.declare_q(name, n, line)
                } else {
                    self.declare_c(name, n, line)
                }
            }
            "gate" => self.gate_def(),
            "measure" => {
                self.pos += 1;
                let q = self.arg()?;
                let c = if self.eat("->") {
                    Some(self.arg()?)
                } else {
                    None
                };
                self.expect(";")?;
                self.measure(&q, c.as_ref(), line, out)
            }
            "barrier" => {
                while self.pos < self.toks.len() && !self.eat(";") {
                    self.pos += 1;
                }
                Ok(())
            }
            "if" => self.if_stmt(out),
            "while" => self.while_stmt(out),
            "reset" => unsupported("'reset' is"),
            "opaque" => unsupported("'opaque' gates are"),
            "for" => unsupported("'for' loops are"),
            "def" | "defcal" | "cal" | "defcalgrammar" | "extern" => {
                unsupported(&format!("'{word}' (subroutines and calibrations) is"))
            }
            "box" | "delay" | "stretch" | "duration" => {
                unsupported(&format!("'{word}' (timing) is"))
            }
            "switch" | "case" | "default" => unsupported("'switch' is"),
            "break" | "continue" | "return" | "end" => unsupported(&format!("'{word}' is")),
            "let" | "const" | "input" | "output" | "int" | "uint" | "float" | "angle" | "bool"
            | "complex" | "array" => unsupported(&format!("classical variables ('{word}') are")),
            "else" => self.err("'else' without a matching 'if'"),
            _ => {
                // `c[0] = measure q[0];` or `c = measure q;`
                let assign = matches!(self.peek_at(1), Some(T::Sym("=")))
                    || (matches!(self.peek_at(1), Some(T::Sym("[")))
                        && matches!(self.peek_at(3), Some(T::Sym("]")))
                        && matches!(self.peek_at(4), Some(T::Sym("="))));
                if assign {
                    let c = self.arg()?;
                    self.expect("=")?;
                    if !matches!(self.peek(), Some(T::Id(w)) if w == "measure") {
                        return unsupported("classical assignment other than '= measure' is");
                    }
                    self.pos += 1;
                    let q = self.arg()?;
                    self.expect(";")?;
                    return self.measure(&q, Some(&c), line, out);
                }
                let c = self.call()?;
                self.exec(&c, None, out)
            }
        }
    }

    fn gate_def(&mut self) -> R<()> {
        let start = self.pos;
        let line = self.line();
        self.pos += 1;
        let name = self.ident()?;
        let mut params = Vec::new();
        if self.eat("(") && !self.eat(")") {
            loop {
                params.push(self.ident()?);
                if self.eat(")") {
                    break;
                }
                self.expect(",")?;
            }
        }
        let mut qargs = Vec::new();
        loop {
            qargs.push(self.ident()?);
            if !self.eat(",") {
                break;
            }
        }
        self.expect("{")?;
        let mut body = Vec::new();
        while !self.eat("}") {
            if self.pos >= self.toks.len() {
                return self.err(format!("the definition of gate '{name}' is never closed"));
            }
            if matches!(self.peek(), Some(T::Id(w)) if w == "barrier") {
                while self.pos < self.toks.len() && !self.eat(";") {
                    self.pos += 1;
                }
                continue;
            }
            if let Some(T::Id(w)) = self.peek()
                && matches!(w.as_str(), "measure" | "reset" | "if" | "for" | "while")
            {
                let w = w.clone();
                return self.err(format!("'{w}' cannot appear inside a gate definition"));
            }
            body.push(self.call()?);
        }
        // a definition export wrote for a gate CLIQ has: keep CLIQ's own gate
        let text = self.toks[start..self.pos]
            .iter()
            .map(|t| match &t.t {
                T::Id(s) => s.clone(),
                T::Num(v, _) => v.to_string(),
                T::Str(s) => s.clone(),
                T::Sym(s) => (*s).to_string(),
                T::Phys(n) => format!("${n}"),
            })
            .collect::<String>();
        if CANONICAL
            .iter()
            .any(|(n, def)| *n == name && squash(def) == text)
        {
            return Ok(());
        }
        let mut seen = std::collections::HashSet::new();
        for q in &qargs {
            if !seen.insert(q) {
                return err_on(
                    line,
                    format!("gate '{name}' names its argument '{q}' twice"),
                );
            }
        }
        self.defs.insert(
            name,
            GateDef {
                params,
                qargs,
                body,
            },
        );
        Ok(())
    }

    fn measure(&mut self, q: &Arg, c: Option<&Arg>, line: usize, out: &mut Vec<Line>) -> R<()> {
        let qs = self.qubits_of(q, None, line)?;
        let cs = match c {
            Some(c) => self.bits_of(c, line)?,
            None => Vec::new(),
        };
        if c.is_some() && qs.len() != cs.len() {
            return Err(format!(
                "line {line}: measuring {} qubit(s) into {} bit(s)",
                qs.len(),
                cs.len()
            ));
        }
        for (k, &qb) in qs.iter().enumerate() {
            let prev = self.serial[qb];
            self.serial[qb] += 1;
            if let Some(&cb) = cs.get(k) {
                let in_sync = match self.bits[cb] {
                    Bit::Fresh(q2, s) => q2 == qb && s == prev,
                    Bit::Never => prev == 0,
                    Bit::Unknown => false,
                };
                self.bits[cb] = if self.depth == 0 || in_sync {
                    Bit::Fresh(qb, self.serial[qb])
                } else {
                    Bit::Unknown
                };
            }
        }
        if let Some(applied) = &mut self.applied {
            applied.extend(qs.iter().map(|&q| Applied {
                line,
                name: "measure".into(),
                qubits: vec![q],
            }));
        }
        out.push(Line {
            no: line,
            text: format!("MEASURE [{}]", list(&qs)),
            into: Some(cs),
        });
        Ok(())
    }

    // -- conditions

    fn bit_cond(&mut self) -> R<BitCond> {
        let mut terms = vec![self.bit_and()?];
        while self.eat("||") {
            terms.push(self.bit_and()?);
        }
        let or = |a, b| BitCond::Or(Box::new(a), Box::new(b));
        Ok(join_all(terms, &or).expect("one term at least"))
    }

    fn bit_and(&mut self) -> R<BitCond> {
        let mut terms = vec![self.bit_unary()?];
        while self.eat("&&") {
            terms.push(self.bit_unary()?);
        }
        let and = |a, b| BitCond::And(Box::new(a), Box::new(b));
        Ok(join_all(terms, &and).expect("one term at least"))
    }

    fn bit_unary(&mut self) -> R<BitCond> {
        if self.eat("!") {
            self.deeper()?;
            let c = self.bit_unary()?;
            self.nesting -= 1;
            return Ok(BitCond::Not(Box::new(c)));
        }
        if self.eat("(") {
            self.deeper()?;
            let c = self.bit_cond()?;
            self.expect(")")?;
            self.nesting -= 1;
            return Ok(c);
        }
        let line = self.line();
        if let Some(T::Id(w)) = self.peek()
            && (w == "true" || w == "false")
        {
            let v = w == "true";
            self.pos += 1;
            return Ok(BitCond::Const(v));
        }
        let a = self.arg()?;
        let bits = self.bits_of(&a, line)?;
        let text = match &a {
            Arg::Name(n, Some(i)) => format!("{n}[{i}]"),
            Arg::Name(n, None) => n.clone(),
            Arg::Phys(n) => format!("${n}"),
        };
        let (eq, v) = if self.eat("==") {
            (true, self.cond_value()?)
        } else if self.eat("!=") {
            (false, self.cond_value()?)
        } else if bits.len() == 1 {
            (true, 1)
        } else {
            return err_on(
                line,
                format!("compare the register '{text}' with a value: if ({text} == 3)"),
            );
        };
        Ok(BitCond::Eq(bits, eq, v, text))
    }

    fn cond_value(&mut self) -> R<u64> {
        match self.peek().cloned() {
            Some(T::Id(w)) if w == "true" || w == "false" => {
                self.pos += 1;
                Ok(u64::from(w == "true"))
            }
            _ => Ok(self.int()? as u64),
        }
    }

    /// The condition over the qubits CLIQ reads, as things stand now.
    fn resolve(&self, c: &BitCond, line: usize) -> R<Cnd> {
        Ok(match c {
            BitCond::Const(b) => Cnd::Const(*b),
            BitCond::Not(a) => self.resolve(a, line)?.not(),
            BitCond::And(a, b) => Cnd::and(self.resolve(a, line)?, self.resolve(b, line)?),
            BitCond::Or(a, b) => Cnd::or(self.resolve(a, line)?, self.resolve(b, line)?),
            BitCond::Eq(bits, eq, v, text) => {
                if bits.len() < 64 && *v >> bits.len() != 0 {
                    // a register can never hold this value
                    return Ok(Cnd::Const(!*eq));
                }
                let mut all = Vec::with_capacity(bits.len());
                for (k, &b) in bits.iter().enumerate() {
                    // a value has 64 bits, and a register can have more
                    let want = u32::from(v.checked_shr(k as u32).unwrap_or(0) & 1 == 1);
                    let term = match self.bits[b] {
                        Bit::Never => Cnd::Const(want == 0),
                        Bit::Fresh(q, s) if s == self.serial[q] => Cnd::Term(q, true, want),
                        Bit::Fresh(q, _) => {
                            return Err(format!(
                                "line {line}: the condition on {text} reads a bit whose qubit ({q}) has been measured again since; CLIQ keeps only each qubit's last outcome"
                            ));
                        }
                        Bit::Unknown => {
                            return Err(format!(
                                "line {line}: the condition on {text} reads a bit set inside an if/while block that CLIQ cannot follow"
                            ));
                        }
                    };
                    all.push(term);
                }
                let all = join_all(all, &Cnd::and).unwrap_or(Cnd::Const(true));
                if *eq { all } else { all.not() }
            }
        })
    }

    /// A body: one statement, or a `{ }` block.
    fn body(&mut self) -> R<Vec<Line>> {
        if self.depth >= MAX_BLOCK_DEPTH {
            return self.err(too_nested_message());
        }
        let mut lines = Vec::new();
        self.depth += 1;
        let r = if self.eat("{") {
            loop {
                if self.eat("}") {
                    break Ok(());
                }
                if self.pos >= self.toks.len() {
                    break self.err("a '{' block is never closed");
                }
                if let Err(e) = self.statement(&mut lines) {
                    break Err(e);
                }
            }
        } else {
            self.statement(&mut lines)
        };
        self.depth -= 1;
        r.map(|()| lines)
    }

    /// `if (..) .. [else if (..) ..]* [else ..]`. The `else if` arms are read in this loop, so
    /// a long chain nests no deeper than a short one.
    fn if_stmt(&mut self, out: &mut Vec<Line>) -> R<()> {
        let start = (self.bits.clone(), self.serial.clone());
        // the state when the last arm that has something after it was done
        let mut settled = start.clone();
        // the state to go back to once an arm that always runs has ended the chain
        let mut kept = None;
        let mut read = Vec::new();
        let mut arms: Vec<Arm> = Vec::new();
        let mut rest = Vec::new();
        loop {
            let line = self.line();
            let cond = self.if_header(&mut read)?;
            let before = self.resolve(&cond, line)?;
            let saved = (self.bits.clone(), self.serial.clone());
            let then = self.body()?;
            if !matches!(self.peek(), Some(T::Id(w)) if w == "else") {
                if matches!(before, Cnd::Const(false)) {
                    (self.bits, self.serial) = saved;
                }
                arms.push(Arm {
                    line,
                    else_line: line,
                    cond: before,
                    then,
                });
                break;
            }
            let else_line = self.line();
            self.pos += 1;
            let after_then = self.resolve(&cond, line).ok().map(|c| c.cliq_or_const());
            if after_then.as_deref() != Some(before.cliq_or_const().as_str()) {
                return Err(format!(
                    "line {line}: an 'else' after an 'if' body that measures the bits of its own condition is not supported"
                ));
            }
            match before {
                // the rest of the chain never runs: read it for errors, then forget it
                Cnd::Const(true) if kept.is_none() => {
                    kept = Some((self.bits.clone(), self.serial.clone()));
                }
                Cnd::Const(false) => (self.bits, self.serial) = saved,
                _ => {}
            }
            settled = (self.bits.clone(), self.serial.clone());
            arms.push(Arm {
                line,
                else_line,
                cond: before,
                then,
            });
            if !matches!(self.peek(), Some(T::Id(w)) if w == "if") {
                rest = self.body()?;
                break;
            }
        }
        if let Some(state) = kept {
            (self.bits, self.serial) = state;
        }
        // nested, each arm is one level further in than the one before it
        let inside = arms
            .iter()
            .map(|a| block_nesting(&a.then))
            .max()
            .unwrap_or(0)
            .max(block_nesting(&rest));
        if self.depth + arms.len() + inside <= MAX_BLOCK_DEPTH {
            nested_chain(out, arms, rest);
            return Ok(());
        }
        // Side by side, each arm asks again that the earlier ones did not hold, which is the
        // same only if no arm changes what a condition reads.
        let line = arms[0].line;
        let changed = read.iter().any(|&b| {
            start.0[b] != settled.0[b]
                || matches!(start.0[b], Bit::Fresh(q, _) if start.1[q] != settled.1[q])
        });
        if changed {
            return err_on(
                line,
                "this 'else if' chain is too long to nest, and its arms measure bits its conditions read; split it up",
            );
        }
        flat_chain(out, line, arms, rest)
    }

    /// `if (..)`, up to the body; the bits it reads are added to `read`.
    fn if_header(&mut self, read: &mut Vec<usize>) -> R<BitCond> {
        let line = self.line();
        self.pos += 1;
        self.expect("(")?;
        let cond = if self.version == 2 {
            // `if(creg==n)`
            let a = self.arg()?;
            let bits = self.bits_of(&a, line)?;
            self.expect("==")?;
            let v = self.int()? as u64;
            let text = match &a {
                Arg::Name(n, Some(i)) => format!("{n}[{i}]"),
                Arg::Name(n, None) => n.clone(),
                Arg::Phys(n) => format!("${n}"),
            };
            BitCond::Eq(bits, true, v, text)
        } else {
            self.bit_cond()?
        };
        self.expect(")")?;
        cond.bits(read);
        read.sort_unstable();
        read.dedup();
        Ok(cond)
    }

    fn while_stmt(&mut self, out: &mut Vec<Line>) -> R<()> {
        let line = self.line();
        if self.version == 2 {
            return self.err("'while' is OpenQASM 3; start the file with OPENQASM 3.0;");
        }
        self.pos += 1;
        self.expect("(")?;
        let cond = self.bit_cond()?;
        self.expect(")")?;
        let before = self.resolve(&cond, line)?;
        let body = self.body()?;
        let after = self.resolve(&cond, line).map_err(|_| {
            format!("line {line}: the while loop's body measures the bits of its condition from other qubits; CLIQ cannot follow that")
        })?;
        if before.cliq_or_const() != after.cliq_or_const() {
            return Err(format!(
                "line {line}: the while loop's body measures the bits of its condition from other qubits; CLIQ cannot follow that"
            ));
        }
        match before {
            Cnd::Const(false) => Ok(()),
            Cnd::Const(true) => Err(format!(
                "line {line}: this while loop's condition is always true"
            )),
            c => {
                push_block(out, line, format!("while {}:", c.cliq()), body, "endwhile");
                Ok(())
            }
        }
    }

    // -- gates

    fn exec(&mut self, c: &Call, frame: Option<&Frame>, out: &mut Vec<Line>) -> R<()> {
        self.exec_with(c, frame, &[], false, out)
    }

    /// Runs a call with extra controls and inversion from an enclosing definition.
    fn exec_with(
        &mut self,
        c: &Call,
        frame: Option<&Frame>,
        outer: &[(usize, bool)],
        outer_inv: bool,
        out: &mut Vec<Line>,
    ) -> R<()> {
        // the text of a built-in definition is not the user's: its gates are the call's
        let line = match frame {
            Some(f) if c.line == BUILT_IN || self.applied.is_some() => f.line,
            _ => c.line,
        };
        let empty = HashMap::new();
        let env = frame.map_or(&empty, |f| &f.params);
        let params: Vec<f64> = c
            .params
            .iter()
            .map(|e| eval(e, env, line))
            .collect::<R<_>>()?;
        if let Some(p) = params.iter().find(|p| !p.is_finite()) {
            return Err(format!("line {line}: the angle {p} is not a finite number"));
        }
        let mut ctrl_sizes = Vec::new();
        let mut inv = outer_inv;
        let mut pow: i64 = 1;
        // modifiers apply from the gate outwards: the rightmost one is applied first
        for m in &c.mods {
            match m {
                Mod::Ctrl(e, neg) => {
                    let n = eval(e, env, line)?;
                    if n < 1.0 || n.fract() != 0.0 {
                        return Err(format!(
                            "line {line}: ctrl({n}) needs a whole number of controls"
                        ));
                    }
                    ctrl_sizes.push((n as usize, *neg));
                }
                Mod::Inv => inv = !inv,
                Mod::Pow(e) => {
                    let k = eval(e, env, line)?;
                    if k.fract() != 0.0 || k.abs() > 64.0 {
                        return Err(format!(
                            "line {line}: pow({k}) @ is not supported; only whole powers are"
                        ));
                    }
                    pow *= k as i64;
                }
            }
        }
        if pow < 0 {
            inv = !inv;
            pow = -pow;
        }
        let lists: Vec<Vec<usize>> = c
            .args
            .iter()
            .map(|a| self.qubits_of(a, frame, line))
            .collect::<R<_>>()?;
        let width = lists
            .iter()
            .map(Vec::len)
            .filter(|&l| l > 1)
            .max()
            .unwrap_or(1);
        if lists.iter().any(|l| l.len() != 1 && l.len() != width) {
            return Err(format!(
                "line {line}: registers of different sizes cannot be used together in one gate"
            ));
        }
        let nctrl: usize = ctrl_sizes.iter().map(|s| s.0).sum();
        for k in 0..width {
            let qs: Vec<usize> = lists
                .iter()
                .map(|l| if l.len() == 1 { l[0] } else { l[k] })
                .collect();
            if qs.len() < nctrl {
                return Err(format!(
                    "line {line}: {} control(s) need at least that many qubits",
                    nctrl
                ));
            }
            let mut ctrls: Vec<(usize, bool)> = outer.to_vec();
            let mut at = 0;
            for &(n, neg) in &ctrl_sizes {
                for &q in &qs[at..at + n] {
                    ctrls.push((q, neg));
                }
                at += n;
            }
            let operands = &qs[nctrl..];
            let mut all: Vec<usize> = ctrls
                .iter()
                .map(|c| c.0)
                .chain(operands.iter().copied())
                .collect();
            all.sort_unstable();
            if let Some(w) = all.windows(2).find(|w| w[0] == w[1]) {
                return Err(format!(
                    "line {line}: gate '{}' uses qubit {} more than once",
                    c.name, w[0]
                ));
            }
            // counted as written: one call is one gate, its controls with it
            let size = ctrls.len() + operands.len();
            let whole = size <= 2 || !self.defs.contains_key(&c.name);
            if whole && let Some(applied) = &mut self.applied {
                if size > 0 {
                    applied.push(Applied {
                        line,
                        name: format!("{}{}", "c".repeat(ctrls.len()), c.name),
                        qubits: ctrls
                            .iter()
                            .map(|c| c.0)
                            .chain(operands.iter().copied())
                            .collect(),
                    });
                }
                continue;
            }
            for _ in 0..pow {
                self.gate(&c.name, &params, &ctrls, operands, inv, line, out)?;
            }
        }
        Ok(())
    }

    #[expect(clippy::too_many_arguments, reason = "one gate application")]
    fn gate(
        &mut self,
        name: &str,
        params: &[f64],
        ctrls: &[(usize, bool)],
        operands: &[usize],
        inv: bool,
        line: usize,
        out: &mut Vec<Line>,
    ) -> R<()> {
        if let Some(def) = self.defs.get(name).cloned() {
            if def.params.len() != params.len() || def.qargs.len() != operands.len() {
                return Err(format!(
                    "line {line}: gate '{name}' takes {} angle(s) and {} qubit(s), not {} and {}",
                    def.params.len(),
                    def.qargs.len(),
                    params.len(),
                    operands.len()
                ));
            }
            if self.expand > 200 {
                return Err(format!(
                    "line {line}: gate '{name}' is defined in terms of itself"
                ));
            }
            let frame = Frame {
                params: def
                    .params
                    .iter()
                    .cloned()
                    .zip(params.iter().copied())
                    .collect(),
                qargs: def
                    .qargs
                    .iter()
                    .cloned()
                    .zip(operands.iter().copied())
                    .collect(),
                line,
            };
            self.expand += 1;
            let order: Box<dyn Iterator<Item = &Call>> = if inv {
                Box::new(def.body.iter().rev())
            } else {
                Box::new(def.body.iter())
            };
            let mut r = Ok(());
            for call in order {
                r = self.exec_with(call, Some(&frame), ctrls, inv, out);
                if r.is_err() {
                    break;
                }
            }
            self.expand -= 1;
            return r;
        }
        let Some((kind, builtin)) = native(name) else {
            return Err(format!(
                "line {line}: unknown gate '{name}': it is not in qelib1.inc or stdgates.inc and has no 'gate' definition"
            ));
        };
        let nparams = match kind {
            Native::Fixed(_) | Native::Swap => 0,
            Native::Rot(_, n) | Native::Two(_, n) => n,
            Native::Cu => 4,
            Native::GPhase => 1,
        };
        let nops = match kind {
            Native::Swap | Native::Two(..) => 2,
            Native::GPhase => 0,
            _ => 1,
        } + builtin;
        if params.len() != nparams || operands.len() != nops {
            return Err(format!(
                "line {line}: '{name}' takes {nparams} angle(s) and {nops} qubit(s), not {} and {}",
                params.len(),
                operands.len()
            ));
        }
        let mut ctrls = ctrls.to_vec();
        ctrls.extend(operands[..builtin].iter().map(|&q| (q, false)));
        let targets = &operands[builtin..];
        // negated controls: X before and after
        let neg: Vec<usize> = ctrls.iter().filter(|c| c.1).map(|c| c.0).collect();
        for &q in &neg {
            push(out, line, format!("X [] [{q}]"));
        }
        let cl: Vec<usize> = ctrls.iter().map(|c| c.0).collect();
        let emit = |out: &mut Vec<Line>, gate: &str, ps: &[f64], cs: &[usize], ts: &[usize]| {
            push(out, line, cliq_line(gate, ps, cs, ts));
        };
        match kind {
            Native::Fixed(g) => {
                let g = if inv { inverse_fixed(g) } else { g };
                emit(out, g, &[], &cl, targets);
            }
            Native::Rot(g, _) => {
                let (g, ps) = if inv {
                    inverse_rot(g, params)
                } else {
                    (g, params.to_vec())
                };
                emit(out, g, &ps, &cl, targets);
            }
            Native::Cu => {
                let (t, p, l, g) = (params[0], params[1], params[2], params[3]);
                if inv {
                    emit(out, "Ph", &[-g], &cl, targets);
                    emit(out, "U3", &[-t, -l, -p], &cl, targets);
                } else {
                    emit(out, "U3", &[t, p, l], &cl, targets);
                    emit(out, "Ph", &[g], &cl, targets);
                }
            }
            Native::Swap => emit(out, "SWAP", &[], &cl, targets),
            Native::Two(g, _) => {
                if inv && g == "ISWAP" {
                    emit(out, "RXX", &[PI / 2.0], &cl, targets);
                    emit(out, "RYY", &[PI / 2.0], &cl, targets);
                } else if inv {
                    emit(out, g, &[-params[0]], &cl, targets);
                } else {
                    emit(out, g, params, &cl, targets);
                }
            }
            Native::GPhase => {
                let p = if inv { -params[0] } else { params[0] };
                match cl.split_last() {
                    // a controlled global phase is a phase gate on a control
                    Some((last, rest)) => emit(out, "P", &[p], rest, &[*last]),
                    None => {
                        if self.nqubits == 0 {
                            return Err(format!(
                                "line {line}: gphase needs at least one declared qubit"
                            ));
                        }
                        emit(out, "Ph", &[p], &[], &[0]);
                    }
                }
            }
        }
        for &q in &neg {
            push(out, line, format!("X [] [{q}]"));
        }
        Ok(())
    }
}

impl Cnd {
    fn cliq_or_const(&self) -> String {
        match self {
            Cnd::Const(b) => b.to_string(),
            c => c.cliq(),
        }
    }
}

/// The line number of the calls inside the definitions of `PRELUDE`.
const BUILT_IN: usize = 0;

/// A line of the CLIQ text being written.
struct Line {
    /// The line of the program it stands for.
    no: usize,
    text: String,
    /// For a MEASURE: the program's bit for each qubit (empty when the results are not kept).
    into: Option<Vec<usize>>,
}

/// Adds a CLIQ line that stands for line `no` of the program.
fn push(out: &mut Vec<Line>, no: usize, text: String) {
    out.push(Line {
        no,
        text,
        into: None,
    });
}

/// How many blocks deep the converted lines go.
fn block_nesting(lines: &[Line]) -> usize {
    let (mut depth, mut deepest) = (0usize, 0);
    for l in lines {
        let text = l.text.trim_start();
        if text.starts_with("if ") || text.starts_with("while ") {
            depth += 1;
            deepest = deepest.max(depth);
        } else if text == "endif" || text == "endwhile" {
            depth = depth.saturating_sub(1);
        }
    }
    deepest
}

/// A chain as blocks within blocks: `if a`, then `if not a` around the rest.
fn nested_chain(out: &mut Vec<Line>, arms: Vec<Arm>, mut inner: Vec<Line>) {
    for arm in arms.into_iter().rev() {
        match arm.cond {
            Cnd::Const(true) => inner = arm.then,
            Cnd::Const(false) => {}
            c => {
                let mut here = Vec::new();
                push_block(
                    &mut here,
                    arm.line,
                    format!("if {}:", c.cliq()),
                    arm.then,
                    "endif",
                );
                let otherwise = format!("if {}:", c.not().cliq());
                push_block(&mut here, arm.else_line, otherwise, inner, "endif");
                inner = here;
            }
        }
    }
    out.extend(inner);
}

/// Most arms, and most one-bit tests in all their conditions, of a chain written side by side.
const MAX_CHAIN_ARMS: usize = 4096;
const MAX_CHAIN_TESTS: usize = 200_000;

/// The qubit values a condition asks for, when it is a plain `a and b and ...`.
fn asked(c: &Cnd, out: &mut BTreeMap<usize, u32>) -> bool {
    match c {
        Cnd::Term(q, eq, v) => {
            let want = if *eq { *v } else { 1 - *v };
            *out.entry(*q).or_insert(want) == want
        }
        Cnd::And(a, b) => asked(a, out) && asked(b, out),
        _ => false,
    }
}

fn tests_in(c: &Cnd) -> usize {
    match c {
        Cnd::And(a, b) | Cnd::Or(a, b) => tests_in(a) + tests_in(b),
        _ => 1,
    }
}

/// A chain as blocks one after the other: each arm runs when its condition holds and none of
/// the earlier ones did. An earlier condition that cannot hold together with this one (other
/// values of the same register) needs no test.
fn flat_chain(out: &mut Vec<Line>, line: usize, arms: Vec<Arm>, rest: Vec<Line>) -> R<()> {
    let too_long = || {
        err_on(
            line,
            "this 'else if' chain is too long for CLIQ; split it up",
        )
    };
    if arms.len() > MAX_CHAIN_ARMS {
        return too_long();
    }
    let mut earlier: Vec<(Option<BTreeMap<usize, u32>>, Cnd)> = Vec::new();
    let mut seen = std::collections::HashSet::new();
    let mut tests = 0;
    let mut else_line = line;
    for arm in arms {
        else_line = arm.else_line;
        if matches!(arm.cond, Cnd::Const(false)) {
            continue;
        }
        let mut mine = BTreeMap::new();
        let mine = asked(&arm.cond, &mut mine).then_some(mine);
        let mut unless = Vec::new();
        let mut dead = false;
        for (theirs, c) in &earlier {
            if let (Some(m), Some(t)) = (&mine, theirs) {
                if t.iter().any(|(q, v)| m.get(q).is_some_and(|w| w != v)) {
                    continue;
                }
                // whenever this arm's condition holds, that earlier one does too
                if t.iter().all(|(q, v)| m.get(q) == Some(v)) {
                    dead = true;
                    break;
                }
            }
            unless.push(c.clone().not());
        }
        let always = matches!(arm.cond, Cnd::Const(true));
        if !dead {
            unless.insert(0, arm.cond.clone());
            let guard = join_all(unless, &Cnd::and).unwrap_or(Cnd::Const(true));
            tests += tests_in(&guard);
            if tests > MAX_CHAIN_TESTS {
                return too_long();
            }
            guarded(out, arm.line, &guard, arm.then);
        }
        if always {
            return Ok(());
        }
        if seen.insert(arm.cond.cliq()) {
            earlier.push((mine, arm.cond));
        }
    }
    let none = earlier.into_iter().map(|(_, c)| c.not()).collect();
    let guard = join_all(none, &Cnd::and).unwrap_or(Cnd::Const(true));
    if tests + tests_in(&guard) > MAX_CHAIN_TESTS {
        return too_long();
    }
    guarded(out, else_line, &guard, rest);
    Ok(())
}

/// `body` under `guard`, or as it is or not at all when the guard is constant.
fn guarded(out: &mut Vec<Line>, no: usize, guard: &Cnd, body: Vec<Line>) {
    match guard {
        Cnd::Const(true) => out.extend(body),
        Cnd::Const(false) => {}
        c => push_block(out, no, format!("if {}:", c.cliq()), body, "endif"),
    }
}

fn push_block(out: &mut Vec<Line>, no: usize, head: String, body: Vec<Line>, end: &str) {
    if body.is_empty() {
        return;
    }
    push(out, no, head);
    out.extend(body.into_iter().map(|l| Line {
        text: format!("    {}", l.text),
        ..l
    }));
    push(out, no, end.to_string());
}

fn inverse_fixed(g: &'static str) -> &'static str {
    match g {
        "S" => "Sdg",
        "Sdg" => "S",
        "T" => "Tdg",
        "Tdg" => "T",
        "SX" => "SXdg",
        "SXdg" => "SX",
        other => other,
    }
}

fn inverse_rot(g: &'static str, p: &[f64]) -> (&'static str, Vec<f64>) {
    match g {
        "U3" => ("U3", vec![-p[0], -p[2], -p[1]]),
        "U2" => ("U3", vec![-PI / 2.0, -p[1], -p[0]]),
        _ => (g, p.iter().map(|x| -x).collect()),
    }
}

/// An angle as CLIQ reads it back exactly: the shortest decimal that round-trips.
fn num(x: f64) -> String {
    let x = if x == 0.0 { 0.0 } else { x };
    format!("{x}")
}

fn list(qs: &[usize]) -> String {
    qs.iter()
        .map(usize::to_string)
        .collect::<Vec<_>>()
        .join(",")
}

fn cliq_line(gate: &str, ps: &[f64], cs: &[usize], ts: &[usize]) -> String {
    let p = if ps.is_empty() {
        String::new()
    } else {
        format!(
            "({})",
            ps.iter().map(|&x| num(x)).collect::<Vec<_>>().join(", ")
        )
    };
    format!("{gate}{p} [{}] [{}]", list(cs), list(ts))
}

/// OpenQASM 2.0 or 3.0 source as CLIQ text.
pub(super) fn to_cliq(src: &str) -> Result<String, String> {
    import(src).map(|s| s.text)
}

/// An importer that has read the built-in definitions and is at the start of `src`.
fn importer(src: &str) -> Result<Importer, String> {
    let wrap = |e: String| format!("OpenQASM {}", super::limits::visible(&e));
    let mut imp = Importer::new(lex(PRELUDE).map_err(wrap)?);
    while imp.pos < imp.toks.len() {
        imp.gate_def().map_err(wrap)?;
    }
    for call in imp.defs.values_mut().flat_map(|d| &mut d.body) {
        call.line = BUILT_IN;
    }
    imp.toks = lex(src).map_err(wrap)?;
    imp.pos = 0;
    Ok(imp)
}

/// Every gate and measurement of the program as it writes them: nothing expanded that a
/// device would run as one gate, and no qubit added.
pub(super) fn gates(src: &str) -> Result<Vec<Applied>, String> {
    // what is wrong with a program is wrong here too, inside its definitions included
    import(src)?;
    let mut imp = importer(src)?;
    imp.applied = Some(Vec::new());
    let mut body = Vec::new();
    imp.program(&mut body)
        .map_err(|e| format!("OpenQASM {}", super::limits::visible(&e)))?;
    Ok(imp.applied.unwrap_or_default())
}

/// OpenQASM 2.0 or 3.0 source as CLIQ source that knows the program's own line numbers and the
/// bits it measures into.
pub(super) fn import(src: &str) -> Result<Source, String> {
    let wrap = |e: String| format!("OpenQASM {}", super::limits::visible(&e));
    let mut imp = importer(src)?;
    let mut body = Vec::new();
    imp.program(&mut body).map_err(wrap)?;
    if imp.nqubits == 0 {
        return Err("OpenQASM: the program declares no qubits".into());
    }
    let mut text = format!(
        "# Imported from OpenQASM {}.0 by cliq: {} qubit(s)\n",
        imp.version, imp.nqubits
    );
    let names: Vec<String> = imp
        .qregs
        .iter()
        .map(|(n, off, size)| match size {
            0 => format!("{n} = none"),
            1 => format!("{n} = {off}"),
            _ => format!("{n} = {off}..{}", off + size - 1),
        })
        .collect();
    if !names.is_empty() {
        let _ = writeln!(text, "# qubits: {}", names.join(", "));
    }
    let keeps_results = |l: &Line| l.into.as_ref().is_some_and(|b| !b.is_empty());
    let measures = body.iter().any(keeps_results);
    if measures {
        text.push_str("# counts are over the qubits here: CLIQ's MEASURE has no classical bits\n");
    }
    // CLIQ sizes the circuit by the highest qubit it touches: keep every declared qubit
    let last = imp.nqubits - 1;
    if !body.iter().any(|l| mentions(&l.text, last)) {
        body.insert(
            0,
            Line {
                no: imp.last_qubit,
                text: format!("I [] [{last}]"),
                into: None,
            },
        );
    }
    // the comment lines above stand for no line of the program; no message names them
    let mut origin = vec![1; text.lines().count()];
    let mut into = Vec::new();
    for l in body {
        origin.push(l.no);
        text.push_str(&l.text);
        text.push('\n');
        into.extend(l.into);
    }
    let registers = if measures {
        let register = |(name, _, size)| Register { name, size };
        imp.cregs.into_iter().map(register).collect()
    } else {
        Vec::new()
    };
    Ok(Source {
        text,
        origin,
        registers,
        into,
    })
}

/// Whether a CLIQ line names qubit `q` in one of its lists.
fn mentions(line: &str, q: usize) -> bool {
    let q = q.to_string();
    line.split(['[', ']'])
        .skip(1)
        .step_by(2)
        .any(|l| l.split(',').any(|x| x.trim() == q))
        || line.trim_start().starts_with(&format!("if [{q}]"))
}

// ---- Export ------------------------------------------------------------------------------------

/// `pi/2`-style text for a multiple of pi with a small denominator, else the shortest decimal.
fn angle(x: f64) -> String {
    if x == 0.0 {
        return "0".into();
    }
    for d in 1..=16i64 {
        let k = x * d as f64 / PI;
        let r = k.round();
        if r != 0.0
            && r.abs() < 1000.0
            && (k - r).abs() < 1e-12
            && (r * PI / d as f64 - x).abs() < 1e-15 * x.abs().max(1.0) * 4.0
        {
            let r = r as i64;
            let n = match r {
                1 => "pi".to_string(),
                -1 => "-pi".to_string(),
                _ => format!("{r}*pi"),
            };
            return if d == 1 { n } else { format!("{n}/{d}") };
        }
    }
    num(x)
}

struct Exporter {
    v3: bool,
    out: String,
    /// Gate definitions the body needs (QASM names).
    needs: Vec<&'static str>,
    /// The classical registers: name, first bit and size, in the order of their bits.
    cregs: Vec<(String, usize, usize)>,
    /// For a program with registers of its own: the bit each qubit was last measured into. Any
    /// other circuit measures qubit `q` into bit `q`.
    last: Option<HashMap<usize, usize>>,
    warnings: Vec<String>,
    /// See [`export_mapped`].
    mapped: bool,
}

/// What an op is, for export.
pub(super) enum Kind {
    One {
        name: &'static str,
        params: Vec<f64>,
    },
    /// A unitary 2x2 matrix with no standard name: `e^{i gamma} U(theta, phi, lambda)`.
    Generic([f64; 4]),
    Phase(f64),
    Swap,
    Two(&'static str, Vec<f64>),
}

pub(super) fn classify(op: &Op) -> Result<Kind, String> {
    let label = op.gate.as_str();
    let line = op.line;
    if label.contains('@') {
        return Err(format!(
            "line {line}: '@' parameters are VQE knobs and have no value to export; run the VQE first and write in the angles"
        ));
    }
    let base = label
        .split('(')
        .next()
        .unwrap_or(label)
        .to_ascii_uppercase();
    let p = op.params.clone();
    if op.big.is_some() {
        let two = match base.as_str() {
            "ISWAP" if p.is_empty() => Some("iswap"),
            "RXX" if p.len() == 1 => Some("rxx"),
            "RYY" if p.len() == 1 => Some("ryy"),
            "RZZ" if p.len() == 1 => Some("rzz"),
            _ => None,
        };
        return two.map(|n| Kind::Two(n, p)).ok_or_else(|| {
            format!(
                "line {line}: the MATRIX gate '{label}' acts on {} qubits; OpenQASM has no way to write an arbitrary multi-qubit matrix",
                op.targets.len()
            )
        });
    }
    if label == "SWAP" {
        return Ok(Kind::Swap);
    }
    let fixed = |n: &'static str| {
        Ok(Kind::One {
            name: n,
            params: Vec::new(),
        })
    };
    let rot = |n: &'static str| {
        Ok(Kind::One {
            name: n,
            params: p.clone(),
        })
    };
    if p.is_empty() {
        match label {
            "H" => return fixed("h"),
            "X" => return fixed("x"),
            "Y" => return fixed("y"),
            "Z" => return fixed("z"),
            "S" => return fixed("s"),
            "T" => return fixed("t"),
            "I" => return fixed("id"),
            "Sdg" => return fixed("sdg"),
            "Tdg" => return fixed("tdg"),
            "SX" => return fixed("sx"),
            "SXdg" => return fixed("sxdg"),
            _ => {}
        }
    } else {
        match base.as_str() {
            "RX" => return rot("rx"),
            "RY" => return rot("ry"),
            "RZ" => return rot("rz"),
            "RPH" | "P" | "U1" => return rot("p"),
            "U2" => return rot("u2"),
            "U3" | "U" => return rot("u3"),
            "PH" => return Ok(Kind::Phase(p[0])),
            _ => {}
        }
    }
    let m: Mat2 = op
        .mat
        .or_else(|| super::gate_matrix(label))
        .ok_or_else(|| format!("line {line}: the gate '{label}' cannot be exported"))?;
    let (t, ph, l, g) = gates::zyz(&m).ok_or_else(|| {
        format!("line {line}: the MATRIX gate '{label}' is not unitary, so it is not a quantum gate OpenQASM can write")
    })?;
    Ok(Kind::Generic([t, ph, l, g]))
}

fn qubits(qs: &[usize]) -> String {
    qs.iter()
        .map(|q| format!("q[{q}]"))
        .collect::<Vec<_>>()
        .join(", ")
}

fn args(ps: &[f64]) -> String {
    if ps.is_empty() {
        String::new()
    } else {
        format!(
            "({})",
            ps.iter().map(|&x| angle(x)).collect::<Vec<_>>().join(", ")
        )
    }
}

impl Exporter {
    fn line(&mut self, indent: usize, text: &str) {
        let _ = writeln!(self.out, "{}{text}", "  ".repeat(indent));
    }

    /// The register of bit `b`.
    fn creg(&self, b: usize) -> &(String, usize, usize) {
        &self.cregs[self.cregs.partition_point(|r| r.1 <= b) - 1]
    }

    fn bit(&self, b: usize) -> String {
        let (name, first, _) = self.creg(b);
        format!("{name}[{}]", b - first)
    }

    /// The bit that holds the last outcome of qubit `q`, which is what a condition reads.
    fn bit_of(&self, q: usize) -> Option<usize> {
        self.last
            .as_ref()
            .map_or(Some(q), |last| last.get(&q).copied())
    }

    fn ops(&mut self, ops: &[Op], indent: usize, cond2: Option<&str>) -> Result<(), String> {
        for op in ops {
            self.op(op, indent, cond2)?;
        }
        Ok(())
    }

    fn op(&mut self, op: &Op, indent: usize, cond2: Option<&str>) -> Result<(), String> {
        let line = op.line;
        if op.info.is_some() {
            return Ok(());
        }
        if super::is_loop_control_gate(&op.gate) {
            return Err(format!("line {line}: break/continue cannot be exported"));
        }
        let prefix = cond2.map(|c| format!("{c} ")).unwrap_or_default();
        if let Some(c) = &op.cond {
            return self.block(c, indent, cond2.is_some(), line);
        }
        if op.measure {
            for (k, &t) in op.targets.iter().enumerate() {
                if let Some(last) = &mut self.last {
                    match op.into.get(k) {
                        Some(&b) => last.insert(t, b),
                        None => last.remove(&t),
                    };
                }
                let kept = if self.mapped {
                    op.into.get(k).copied()
                } else {
                    self.bit_of(t)
                };
                let text = match kept.map(|b| self.bit(b)) {
                    Some(bit) if self.v3 => format!("{prefix}{bit} = measure q[{t}];"),
                    Some(bit) => format!("{prefix}measure q[{t}] -> {bit};"),
                    None if self.v3 => format!("{prefix}measure q[{t}];"),
                    None => {
                        return Err(format!(
                            "line {line}: a measurement whose result is not kept needs OpenQASM 3; export with --to-qasm"
                        ));
                    }
                };
                self.line(indent, &text);
            }
            return Ok(());
        }
        let kind = classify(op)?;
        let cs = &op.controls;
        match kind {
            Kind::Swap => {
                let all: Vec<usize> = cs.iter().chain(&op.targets).copied().collect();
                let g = self.controlled("swap", &[], cs.len(), line)?;
                self.line(indent, &format!("{prefix}{g} {};", qubits(&all)));
            }
            Kind::Two(name, ps) => {
                if (!(name == "rxx" || name == "rzz") || self.v3) && !self.needs.contains(&name) {
                    self.needs.push(name);
                }
                let all: Vec<usize> = cs.iter().chain(&op.targets).copied().collect();
                let g = self.controlled(name, &ps, cs.len(), line)?;
                self.line(indent, &format!("{prefix}{g} {};", qubits(&all)));
            }
            Kind::Phase(g) => {
                if let Some((last, rest)) = cs.split_last() {
                    let all: Vec<usize> = rest.iter().chain([last]).copied().collect();
                    let name = self.controlled("p", &[g], rest.len(), line)?;
                    for _ in &op.targets {
                        self.line(indent, &format!("{prefix}{name} {};", qubits(&all)));
                    }
                } else if self.v3 {
                    for _ in &op.targets {
                        self.line(indent, &format!("{prefix}gphase({});", angle(g)));
                    }
                } else {
                    self.line(
                        indent,
                        &format!(
                            "// global phase {} dropped: OpenQASM 2 cannot write it",
                            angle(g)
                        ),
                    );
                }
            }
            Kind::One { name, params } => {
                for &t in &op.targets {
                    let all: Vec<usize> = cs.iter().copied().chain([t]).collect();
                    let g = self.controlled(name, &params, cs.len(), line)?;
                    self.line(indent, &format!("{prefix}{g} {};", qubits(&all)));
                }
            }
            Kind::Generic([t, p, l, gamma]) => {
                for &tq in &op.targets {
                    let all: Vec<usize> = cs.iter().copied().chain([tq]).collect();
                    if !self.v3 && cs.len() == 1 {
                        self.line(
                            indent,
                            &format!("{prefix}cu{} {};", args(&[t, p, l, gamma]), qubits(&all)),
                        );
                        continue;
                    }
                    let g = self.controlled("u3", &[t, p, l], cs.len(), line)?;
                    self.line(indent, &format!("{prefix}{g} {};", qubits(&all)));
                    if gamma.abs() > 1e-15 {
                        if let Some((last, rest)) = cs.split_last() {
                            let all: Vec<usize> = rest.iter().chain([last]).copied().collect();
                            let name = self.controlled("p", &[gamma], rest.len(), line)?;
                            self.line(indent, &format!("{prefix}{name} {};", qubits(&all)));
                        } else if self.v3 {
                            self.line(indent, &format!("{prefix}gphase({});", angle(gamma)));
                        }
                    }
                }
            }
        }
        Ok(())
    }

    /// The gate call text (`cx`, `ctrl(2) @ h`, `crx(pi/2)`) for `name` with `k` controls.
    fn controlled(
        &mut self,
        name: &'static str,
        ps: &[f64],
        k: usize,
        line: usize,
    ) -> Result<String, String> {
        let a = args(ps);
        if self.v3 {
            // OpenQASM 3: stdgates.inc lacks sxdg and the u2/u3 phase conventions of Qiskit
            let (base, base_args) = match name {
                "sxdg" => ("inv @ sx".to_string(), String::new()),
                "u3" => ("U".to_string(), a.clone()),
                "u2" => ("U".to_string(), args(&[PI / 2.0, ps[0], ps[1]])),
                _ => (name.to_string(), a.clone()),
            };
            let short = match (k, name) {
                (0, _) => Some(format!("{base}{base_args}")),
                (1, "x") => Some("cx".into()),
                (1, "y") => Some("cy".into()),
                (1, "z") => Some("cz".into()),
                (1, "h") => Some("ch".into()),
                (1, "p") => Some(format!("cp{a}")),
                (1, "rx") => Some(format!("crx{a}")),
                (1, "ry") => Some(format!("cry{a}")),
                (1, "rz") => Some(format!("crz{a}")),
                (1, "swap") => Some("cswap".into()),
                (2, "x") => Some("ccx".into()),
                _ => None,
            };
            return Ok(short.unwrap_or_else(|| {
                let m = if k == 1 {
                    "ctrl @".to_string()
                } else {
                    format!("ctrl({k}) @")
                };
                format!("{m} {base}{base_args}")
            }));
        }
        let text = match (k, name) {
            (0, _) => Some(format!("{name}{a}")),
            (1, "x" | "y" | "z" | "h" | "rx" | "ry" | "rz" | "sx" | "u3" | "swap") => {
                let c = match name {
                    "sx" => "csx",
                    "swap" => "cswap",
                    _ => "",
                };
                Some(if c.is_empty() {
                    format!("c{name}{a}")
                } else {
                    c.to_string()
                })
            }
            (1, "p") => Some(format!("cu1{a}")),
            (1, "u2") => Some(format!("cu3{}", args(&[PI / 2.0, ps[0], ps[1]]))),
            (1, "s" | "sdg" | "t" | "tdg" | "sxdg" | "id") => {
                let m = match name {
                    "s" => super::gates::u3(0.0, 0.0, PI / 2.0),
                    "sdg" => super::gates::u3(0.0, 0.0, -PI / 2.0),
                    "t" => super::gates::u3(0.0, 0.0, PI / 4.0),
                    "tdg" => super::gates::u3(0.0, 0.0, -PI / 4.0),
                    "id" => super::gates::u3(0.0, 0.0, 0.0),
                    _ => {
                        let (o, h) = (0.5, 0.5);
                        [
                            [C { re: o, im: -h }, C { re: o, im: h }],
                            [C { re: o, im: h }, C { re: o, im: -h }],
                        ]
                    }
                };
                let (t, p, l, g) = gates::zyz(&m).expect("a standard gate is unitary");
                Some(format!("cu{}", args(&[t, p, l, g])))
            }
            (2, "x") => Some("ccx".into()),
            (3, "x") => Some("c3x".into()),
            (3, "sx") => Some("c3sqrtx".into()),
            (4, "x") => Some("c4x".into()),
            _ => None,
        };
        text.ok_or_else(|| {
            format!(
                "line {line}: '{name}' with {k} control(s) has no OpenQASM 2 gate; export as OpenQASM 3 (--to-qasm), which has 'ctrl @'"
            )
        })
    }

    fn cond3(&self, c: &Cond) -> Option<String> {
        Some(match c {
            Cond::Never => "false".into(),
            Cond::Term(q, eq, v) => {
                if *v > 1 {
                    return Some(if *eq { "false" } else { "true" }.into());
                }
                let bit = self.bit(self.bit_of(*q)?);
                format!("{bit} {} {v}", if *eq { "==" } else { "!=" })
            }
            Cond::And(a, b) => format!("({}) && ({})", self.cond3(a)?, self.cond3(b)?),
            Cond::Or(a, b) => format!("({}) || ({})", self.cond3(a)?, self.cond3(b)?),
        })
    }

    fn block(
        &mut self,
        c: &super::CondOp,
        indent: usize,
        nested: bool,
        line: usize,
    ) -> Result<(), String> {
        if matches!(c.cond, Cond::Never) {
            self.line(
                indent,
                &format!("// the block on line {line} can never run: dropped"),
            );
            return Ok(());
        }
        let unread = || format!("line {line}: the condition reads a qubit that was not measured");
        if self.v3 {
            let mut text = self.cond3(&c.cond).ok_or_else(unread)?;
            // `(a == 1)` at the top reads better without its brackets
            if let Cond::Term(..) = c.cond {
                text = text.trim().to_string();
            }
            let kw = if c.is_while { "while" } else { "if" };
            self.line(indent, &format!("{kw} ({text}) {{"));
            self.ops(&c.body, indent + 1, None)?;
            self.line(indent, "}");
            return Ok(());
        }
        // OpenQASM 2: `if (creg == n) gate;` one gate at a time, on one bit
        let simple = match &c.cond {
            Cond::Term(q, eq, v) if *v <= 1 => Some((*q, if *eq { *v } else { 1 - *v })),
            _ => None,
        };
        let Some((q, v)) = simple.filter(|_| !c.is_while && !nested) else {
            return Err(format!(
                "line {line}: this {} block needs OpenQASM 3; export with --to-qasm",
                if c.is_while { "while" } else { "if" }
            ));
        };
        if has_measure(&c.body) || c.body.iter().any(|o| o.cond.is_some()) {
            return Err(format!(
                "line {line}: an if block that measures or holds another block needs OpenQASM 3; export with --to-qasm"
            ));
        }
        // every register has one bit here (see `export`)
        let (name, ..) = self.creg(self.bit_of(q).ok_or_else(unread)?);
        let head = format!("if({name}=={v})");
        self.ops(&c.body, indent, Some(&head))
    }
}

/// Words of OpenQASM 2 and 3, and gates of their includes that `native` does not know: no name
/// for a register.
const WORDS: &str = " OPENQASM include defcalgrammar def cal defcal gate extern box let break \
    continue if else end return for while in switch case default nop pragma input output const \
    readonly mutable qreg qubit creg bool bit int uint float angle complex array void duration \
    stretch inv pow ctrl negctrl dim durationof delay reset measure barrier opaque true false im \
    pi tau euler sin cos tan exp ln sqrt q rccx rc3x c3sx ";

/// Names for the registers of a program: its own, but for one that means something else in the
/// export (`q`, a gate, a word of the language) or that OpenQASM 2 cannot write.
fn register_names(registers: &[Register], v3: bool, warnings: &mut Vec<String>) -> Vec<String> {
    let mut names: Vec<String> = registers.iter().map(|r| r.name.clone()).collect();
    let plain = |c: char| c.is_ascii_alphanumeric() || c == '_';
    for i in 0..names.len() {
        let old = &names[i];
        let written =
            v3 || old.starts_with(|c: char| c.is_ascii_lowercase()) && old.chars().all(plain);
        if written && native(old).is_none() && !WORDS.contains(&format!(" {old} ")) {
            continue;
        }
        let mut new = format!("c_{}", old.replace(|c| !plain(c), "_"));
        while names.contains(&new) {
            new.push('_');
        }
        warnings.push(format!(
            "the register '{old}' is called '{new}' here: its own name cannot stand in the exported program"
        ));
        names[i] = new;
    }
    names
}

/// Whether any condition reads a measured bit (OpenQASM 2 then gets one register per bit).
fn has_cond(ops: &[Op]) -> bool {
    ops.iter().any(|o| o.cond.is_some())
}

/// A parsed CLIQ circuit as OpenQASM 3.0 (`v3`) or 2.0, and warnings for what was left out.
pub(super) fn export(circuit: &Circuit, v3: bool) -> Result<(String, Vec<String>), String> {
    export_as(circuit, v3, false, circuit.qubits)
}

/// `export` of a circuit rewritten for a chip (`route.rs`): its qubits are the chip's, every
/// kept measurement names its bit in `Op::into`, and conditions name bits. A circuit without
/// registers of its own has `bits` bits, one per circuit qubit.
pub(super) fn export_mapped(
    circuit: &Circuit,
    v3: bool,
    bits: usize,
) -> Result<(String, Vec<String>), String> {
    export_as(circuit, v3, true, bits)
}

fn export_as(
    circuit: &Circuit,
    v3: bool,
    mapped: bool,
    bits: usize,
) -> Result<(String, Vec<String>), String> {
    let n = circuit.qubits;
    let own = &circuit.registers;
    let mut warnings = Vec::new();
    // OpenQASM 2 has `if(register == value)` only
    let split = !v3 && has_cond(&circuit.ops);
    let one_each = |bits: usize| (0..bits).map(|b| (format!("c{b}"), b, 1)).collect();
    let cregs = if own.is_empty() {
        if split {
            one_each(bits)
        } else if has_measure(&circuit.ops) || has_cond(&circuit.ops) {
            vec![("c".to_string(), 0, bits)]
        } else {
            Vec::new()
        }
    } else if split && own.iter().any(|r| r.size > 1) {
        warnings.push("OpenQASM 2 compares whole registers, so every bit of the program has a register of its own here: c0, c1, ...".into());
        one_each(circuit.bits())
    } else {
        let mut first = 0;
        let names = register_names(own, v3, &mut warnings);
        let place = |(name, r): (String, &Register)| {
            first += r.size;
            (name, first - r.size, r.size)
        };
        names.into_iter().zip(own).map(place).collect()
    };
    let mut e = Exporter {
        v3,
        out: String::new(),
        needs: Vec::new(),
        cregs,
        last: (!own.is_empty() && !mapped).then(HashMap::new),
        mapped,
        warnings,
    };
    if circuit.noise.any() {
        e.warnings
            .push("the circuit's NOISE settings are not part of OpenQASM and were left out".into());
    }
    e.ops(&circuit.ops, 0, None)?;
    let mut head = String::new();
    if v3 {
        head.push_str("OPENQASM 3.0;\ninclude \"stdgates.inc\";\n");
    } else {
        head.push_str("OPENQASM 2.0;\ninclude \"qelib1.inc\";\n");
    }
    for name in &e.needs {
        if let Some((_, def)) = CANONICAL.iter().find(|(n, _)| n == name) {
            head.push_str(def);
            head.push('\n');
        }
    }
    let _ = if v3 {
        writeln!(head, "qubit[{n}] q;")
    } else {
        writeln!(head, "qreg q[{n}];")
    };
    for (name, _, size) in &e.cregs {
        let _ = if v3 {
            writeln!(head, "bit[{size}] {name};")
        } else {
            writeln!(head, "creg {name}[{size}];")
        };
    }
    head.push_str(&e.out);
    Ok((head, e.warnings))
}

#[cfg(test)]
mod tests;
