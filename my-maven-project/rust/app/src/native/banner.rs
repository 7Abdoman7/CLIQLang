//! The start-up banner: a 3D "CLIQ" in block characters, a blue face with a light-blue
//! extrusion. Shown only when the session is interactive (stdin and stdout are terminals), so
//! piped and recorded runs are byte-for-byte unchanged.
//!
//! Colour follows the draw command's rules (`CLIQ_COLOR`, `NO_COLOR`, `TERM=dumb`, not a TTY);
//! when colour is on the depth is picked from `COLORTERM` / `TERM`: truecolor, then 256, then 16.
//! Without colour the face is `█` and the extrusion `░`, so the 3D effect survives.

/// Letter bitmaps, 5 rows by 5 columns; each pixel is drawn two characters wide.
const GLYPHS: [[&str; 5]; 4] = [
    [".####", "#....", "#....", "#....", ".####"], // C
    ["#....", "#....", "#....", "#....", "#####"], // L
    ["#####", "..#..", "..#..", "..#..", "#####"], // I
    [".###.", "#...#", "#.#.#", "#..##", ".####"], // Q
];
const PIXEL: usize = 2;
const GAP: usize = 1;
const TAGLINE: &str = "quantum circuits, right in your terminal";

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Depth {
    Mono,
    Ansi16,
    Ansi256,
    TrueColor,
}

/// Colour depth for the banner, from `COLORTERM` and `TERM`, once colour is known to be on.
pub(super) fn depth_from(env: impl Fn(&str) -> Option<String>, color: bool) -> Depth {
    if !color {
        return Depth::Mono;
    }
    let colorterm = env("COLORTERM").unwrap_or_default().to_ascii_lowercase();
    if colorterm.contains("truecolor") || colorterm.contains("24bit") {
        return Depth::TrueColor;
    }
    if env("TERM").is_some_and(|t| t.contains("256color")) {
        return Depth::Ansi256;
    }
    Depth::Ansi16
}

fn face(depth: Depth) -> &'static str {
    match depth {
        Depth::TrueColor => "\u{1b}[38;2;37;99;235m",
        Depth::Ansi256 => "\u{1b}[38;5;27m",
        _ => "\u{1b}[34;1m",
    }
}

fn shadow(depth: Depth) -> &'static str {
    match depth {
        Depth::TrueColor => "\u{1b}[38;2;125;211;252m",
        Depth::Ansi256 => "\u{1b}[38;5;117m",
        _ => "\u{1b}[96m",
    }
}

fn muted(depth: Depth) -> &'static str {
    match depth {
        Depth::TrueColor => "\u{1b}[38;2;148;163;184m",
        Depth::Ansi256 => "\u{1b}[38;5;110m",
        _ => "\u{1b}[2m",
    }
}

/// The logo as a grid of cells: 0 empty, 1 face, 2 extrusion (one cell down and to the right).
fn grid() -> Vec<Vec<u8>> {
    let letter_w = GLYPHS[0][0].len() * PIXEL;
    let width = GLYPHS.len() * letter_w + (GLYPHS.len() - 1) * GAP * PIXEL;
    let height = GLYPHS[0].len();
    let mut face_cells = vec![vec![false; width]; height];
    for (i, glyph) in GLYPHS.iter().enumerate() {
        let x0 = i * (letter_w + GAP * PIXEL);
        for (y, row) in glyph.iter().enumerate() {
            for (x, ch) in row.bytes().enumerate() {
                if ch == b'#' {
                    for dx in 0..PIXEL {
                        face_cells[y][x0 + x * PIXEL + dx] = true;
                    }
                }
            }
        }
    }
    let mut cells = vec![vec![0u8; width + 1]; height + 1];
    for y in 0..height {
        for x in 0..width {
            if face_cells[y][x] {
                cells[y][x] = 1;
            }
        }
    }
    for y in 0..height {
        for x in 0..width {
            if face_cells[y][x] && cells[y + 1][x + 1] == 0 {
                cells[y + 1][x + 1] = 2;
            }
        }
    }
    cells
}

/// The banner text (ends with a newline). `width` is the terminal width; narrower than the logo
/// gives a one-line fallback.
pub(super) fn banner(depth: Depth, width: usize) -> String {
    let cells = grid();
    let logo_w = cells[0].len();
    if width < logo_w + 2 {
        return match depth {
            Depth::Mono => "CLIQ\n".to_string(),
            d => format!("{}CLIQ\u{1b}[0m\n", face(d)),
        };
    }
    let mut s = String::from("\n");
    for row in &cells {
        s.push_str("  ");
        let mut current = 0u8;
        for &c in row {
            let (piece, kind) = match (c, depth) {
                (0, _) => (' ', 0),
                (1, _) => ('\u{2588}', 1),
                (_, Depth::Mono) => ('\u{2591}', 2),
                _ => ('\u{2588}', 2),
            };
            if depth != Depth::Mono && kind != current && kind != 0 {
                s.push_str(if kind == 1 {
                    face(depth)
                } else {
                    shadow(depth)
                });
            }
            if kind != 0 {
                current = kind;
            }
            s.push(piece);
        }
        if depth != Depth::Mono {
            s.push_str("\u{1b}[0m");
        }
        s.push('\n');
    }
    s.push_str("  ");
    if depth == Depth::Mono {
        s.push_str(TAGLINE);
    } else {
        s.push_str(&format!("{}{TAGLINE}\u{1b}[0m", muted(depth)));
    }
    s.push('\n');
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    fn strip(s: &str) -> String {
        let mut out = String::new();
        let mut esc = false;
        for ch in s.chars() {
            match (esc, ch) {
                (false, '\u{1b}') => esc = true,
                (true, 'm') => esc = false,
                (false, c) => out.push(c),
                _ => {}
            }
        }
        out
    }

    #[test]
    fn fits_in_eighty_columns() {
        for depth in [Depth::Mono, Depth::Ansi16, Depth::Ansi256, Depth::TrueColor] {
            for line in strip(&banner(depth, 80)).lines() {
                assert!(line.chars().count() <= 80, "{line:?}");
            }
        }
    }

    #[test]
    fn mono_has_no_escapes_and_a_shadow() {
        let b = banner(Depth::Mono, 80);
        assert!(!b.contains('\u{1b}'));
        assert!(b.contains('\u{2588}') && b.contains('\u{2591}'));
    }

    #[test]
    fn colour_depths() {
        let t = banner(Depth::TrueColor, 80);
        assert!(t.contains("38;2;37;99;235") && t.contains("38;2;125;211;252"));
        assert!(banner(Depth::Ansi256, 80).contains("38;5;27"));
        assert!(banner(Depth::Ansi16, 80).contains("[96m"));
        assert_eq!(
            strip(&t),
            strip(&banner(Depth::Ansi16, 80)).replace('\u{2591}', "\u{2588}")
        );
    }

    #[test]
    fn depth_follows_environment() {
        let env = |pairs: &'static [(&'static str, &'static str)]| {
            move |k: &str| {
                pairs
                    .iter()
                    .find(|(n, _)| *n == k)
                    .map(|(_, v)| v.to_string())
            }
        };
        assert_eq!(
            depth_from(env(&[("COLORTERM", "truecolor")]), true),
            Depth::TrueColor
        );
        assert_eq!(
            depth_from(env(&[("TERM", "xterm-256color")]), true),
            Depth::Ansi256
        );
        assert_eq!(depth_from(env(&[("TERM", "linux")]), true), Depth::Ansi16);
        assert_eq!(
            depth_from(env(&[("COLORTERM", "truecolor")]), false),
            Depth::Mono
        );
    }

    #[test]
    fn narrow_terminal_falls_back() {
        assert_eq!(strip(&banner(Depth::Mono, 20)), "CLIQ\n");
    }
}
