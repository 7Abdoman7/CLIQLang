//! Where the hardware and helper commands write. At a terminal they print as usual; when the
//! Python package (or a test) runs one with [`capture`], their output is collected as text, they
//! never ask a question at a terminal, never use colour, and read `--stdin` input from the string
//! they were given. The commands are the same code either way.

use std::cell::RefCell;
use std::io::Write as _;

#[derive(Default)]
struct Cap {
    out: String,
    err: String,
    stdin: String,
}

thread_local! {
    static CAP: RefCell<Option<Cap>> = const { RefCell::new(None) };
}

/// Whether the current command is being captured instead of printed.
pub(crate) fn capturing() -> bool {
    CAP.with(|c| c.borrow().is_some())
}

/// Runs `f` with its output collected; returns what it returned, its stdout and its stderr.
pub(crate) fn capture<R>(stdin: &str, f: impl FnOnce() -> R) -> (R, String, String) {
    CAP.with(|c| {
        *c.borrow_mut() = Some(Cap {
            stdin: stdin.to_string(),
            ..Cap::default()
        });
    });
    let r = f();
    let cap = CAP.with(|c| c.borrow_mut().take()).unwrap_or_default();
    (r, cap.out, cap.err)
}

pub(crate) fn write_out(s: &str) {
    let done = CAP.with(|c| match c.borrow_mut().as_mut() {
        Some(cap) => {
            cap.out.push_str(s);
            true
        }
        None => false,
    });
    if !done {
        let mut o = std::io::stdout().lock();
        let _ = o.write_all(s.as_bytes());
    }
}

pub(crate) fn write_err(s: &str) {
    let done = CAP.with(|c| match c.borrow_mut().as_mut() {
        Some(cap) => {
            cap.err.push_str(s);
            true
        }
        None => false,
    });
    if !done {
        let mut e = std::io::stderr().lock();
        let _ = e.write_all(s.as_bytes());
    }
}

/// Standard input as the command sees it: all of it, from the captured string when capturing.
pub(crate) fn read_stdin_all() -> String {
    if let Some(s) = CAP.with(|c| c.borrow().as_ref().map(|cap| cap.stdin.clone())) {
        return s;
    }
    let mut text = String::new();
    let _ = std::io::Read::read_to_string(&mut std::io::stdin(), &mut text);
    text
}

/// Whether standard input is a terminal a person can answer at. Never when capturing.
pub(crate) fn stdin_is_terminal() -> bool {
    use std::io::IsTerminal;
    !capturing() && std::io::stdin().is_terminal()
}

/// Whether progress may tick on standard error. Never when capturing.
pub(crate) fn stderr_is_terminal() -> bool {
    use std::io::IsTerminal;
    !capturing() && std::io::stderr().is_terminal()
}

macro_rules! println {
    () => { $crate::native::hw::io::write_out("\n") };
    ($($a:tt)*) => {{
        let mut s = format!($($a)*);
        s.push('\n');
        $crate::native::hw::io::write_out(&s)
    }};
}
macro_rules! print {
    ($($a:tt)*) => { $crate::native::hw::io::write_out(&format!($($a)*)) };
}
macro_rules! eprintln {
    () => { $crate::native::hw::io::write_err("\n") };
    ($($a:tt)*) => {{
        let mut s = format!($($a)*);
        s.push('\n');
        $crate::native::hw::io::write_err(&s)
    }};
}
macro_rules! eprint {
    ($($a:tt)*) => { $crate::native::hw::io::write_err(&format!($($a)*)) };
}
pub(crate) use {eprint, eprintln, print, println};
