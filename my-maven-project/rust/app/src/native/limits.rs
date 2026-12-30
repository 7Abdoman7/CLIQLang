//! Limits on what a file may ask of the parser and the router, and the escaping of what a
//! message repeats from a file (ADR-072).

use std::borrow::Cow;
use std::fmt::Write as _;

/// How deep brackets, signs and powers may nest on one line.
pub(super) const MAX_EXPR_DEPTH: usize = 200;
/// How deep `for`, `if`, `while` and `WITH` blocks may nest.
pub(super) const MAX_BLOCK_DEPTH: usize = 64;
/// The widest gate the chip router takes.
pub(super) const MAX_ROUTED_QUBITS: usize = 64;

/// Whether the expressions on `line` would take a recursive reader deeper than
/// [`MAX_EXPR_DEPTH`]: open brackets, prefix signs and `^` count, since each is a call that has
/// not returned yet. A binary operator ends the signs and powers before it.
pub(super) fn too_deep(line: &str) -> bool {
    if line.len() <= MAX_EXPR_DEPTH {
        return false;
    }
    // the signs and powers pending in each open bracket
    let mut pending = vec![0usize];
    let mut depth = 0usize;
    let mut after_value = false;
    for c in line.chars() {
        match c {
            '(' => {
                pending.push(0);
                depth += 1;
                after_value = false;
            }
            ')' => {
                if pending.len() > 1 {
                    depth -= pending.pop().unwrap_or(0) + 1;
                }
                after_value = true;
            }
            '^' => {
                if let Some(p) = pending.last_mut() {
                    *p += 1;
                    depth += 1;
                }
                after_value = false;
            }
            '-' | '+' if !after_value => {
                if let Some(p) = pending.last_mut() {
                    *p += 1;
                    depth += 1;
                }
            }
            c if c.is_alphanumeric() || matches!(c, '_' | '.' | ']') => after_value = true,
            c if c.is_whitespace() => {}
            _ => {
                if let Some(p) = pending.last_mut() {
                    depth -= std::mem::take(p);
                }
                after_value = false;
            }
        }
        if depth > MAX_EXPR_DEPTH {
            return true;
        }
    }
    false
}

/// What to say about a line [`too_deep`] refuses.
pub(super) fn too_deep_message() -> String {
    format!(
        "brackets, signs or powers are nested more than {MAX_EXPR_DEPTH} deep; split the expression into smaller parts, for example with DEFINE"
    )
}

/// What to say about blocks nested past [`MAX_BLOCK_DEPTH`].
pub(super) fn too_nested_message() -> String {
    format!("blocks are nested more than {MAX_BLOCK_DEPTH} deep; use fewer levels")
}

/// `text` with its control characters written out (`\x1b`), so that a message cannot drive the
/// terminal. Spaces, tabs and line ends stay.
pub(super) fn visible(text: &str) -> Cow<'_, str> {
    let hidden = |c: char| c.is_control() && !c.is_whitespace();
    if !text.contains(hidden) {
        return Cow::Borrowed(text);
    }
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        if hidden(c) {
            let _ = write!(out, "\\x{:02x}", u32::from(c));
        } else {
            out.push(c);
        }
    }
    Cow::Owned(out)
}

/// `items` joined left to right by an associative `join`. Up to [`MAX_BLOCK_DEPTH`] items this
/// is the usual left-leaning tree; a longer chain is split in halves, so that walking or
/// dropping the tree stays shallow. `None` for no items.
pub(super) fn join_all<T>(mut items: Vec<T>, join: &impl Fn(T, T) -> T) -> Option<T> {
    if items.len() <= MAX_BLOCK_DEPTH {
        return items.into_iter().reduce(join);
    }
    let rest = items.split_off(items.len() / 2);
    Some(join(join_all(items, join)?, join_all(rest, join)?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn depth_counts_what_recurses_and_nothing_else() {
        let n = MAX_EXPR_DEPTH;
        let wrap = |k: usize| format!("{}1{}", "(".repeat(k), ")".repeat(k));
        assert!(!too_deep(&wrap(n)));
        assert!(too_deep(&wrap(n + 1)));
        assert!(!too_deep(&format!("{}1", "-".repeat(n))));
        assert!(too_deep(&format!("{}1", "-".repeat(n + 1))));
        assert!(too_deep(&format!("{}1", "2^".repeat(n + 1))));
        assert!(too_deep(&format!("{}1{}", "-(".repeat(n), ")".repeat(n))));
        // chains read in a loop, and brackets that close again
        assert!(!too_deep(&format!("1{}", "-1".repeat(1000))));
        assert!(!too_deep(&format!("1{}", " * -1".repeat(1000))));
        assert!(!too_deep(&"(-1)+".repeat(1000)));
    }

    #[test]
    fn control_characters_are_written_out() {
        assert_eq!(visible("a\tb\nπ"), "a\tb\nπ");
        assert_eq!(visible("\u{1b}[2J\u{7}\u{9b}"), "\\x1b[2J\\x07\\x9b");
    }

    #[test]
    fn a_long_chain_joins_into_a_shallow_tree_in_order() {
        let join = |a: (String, usize), b: (String, usize)| (a.0 + &b.0, a.1.max(b.1) + 1);
        let items = |n: usize| (0..n).map(|_| ("x".to_string(), 0)).collect::<Vec<_>>();
        assert_eq!(join_all(items(3), &join).unwrap().1, 2);
        let (text, height) = join_all(items(100_000), &join).unwrap();
        assert_eq!(text.len(), 100_000);
        assert!(height < 100);
    }
}
