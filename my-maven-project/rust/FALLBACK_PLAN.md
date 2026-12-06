# Fallback breakdown (265 of 1531 recorded cases still go to the jar)

Made with `rust/stat/fallback_causes.py` (lists the cases the Rust build hands over) plus a jar run of one case per distinct program (65 programs).
"Port" = copy what the jar does; "Fix" = the jar misbehaves, give correct or clear behaviour (changes recorded cases, needs approval); "Error" = a clear Rust error.

| # | Group | Cases | What the jar does | Proposal | Effort |
|---|---|---:|---|---|---|
| A1 | Angle forms and errors (`Rx(1e3)`, `Rx( )`, `Rx(pi/4 pi)`, `Rx(1/0)`, `Rx(@)` without --vqe, ...) | 31 | prints `Invalid angle expression in Rx on line N: <reason>` and exits 1, or accepts a form | Port: the messages are fixed text and all five error branches are known | small |
| B1 | Bad qubit `H [] [abc]`, unterminated `[` plus unknown gate | 8 | `abc` is applied as a literal target on 1 qubit; the unknown gate crashes later | Error (as unknown gate, ADR-022) | small |
| B2 | Directory as file argument | 1 | `Error reading circuit file: Is a directory`, exit 1 | Port | trivial |
| B3 | Non-ASCII gate name (`É [] [1]`) | 3 | treated as a gate, crashes at the step | Error (extend unknown-gate rule to Unicode letters) | trivial |
| B4 | Stray `end` at top level | 3 | silently ignored, run goes on | Port (ignore; check stderr) | trivial |
| B5 | Unclosed `for`/`while`/`if`/`WITH`, bad header `if [0] = 1:`, mixed closers | 37 | `... starting at line N is missing 'end' statement`, exit 1; the `=` header runs with a false condition | Port the messages; Error for the `=` header | small |
| B6 | Bad `NOISE` values (`NOISE DEP = abc`), lowercase `noise` | 8 | value silently becomes 0.0; lowercase accepted | Port (fix value parse; decide whether 0.0 is wanted) | small |
| C1 | Macro argument count / named-argument errors | 18 | `Macro 'BELL' expects 2 args but got 1 at line N`, `Missing required named argument`, `Unknown argument name`, exit 1 | Port the messages | small |
| C2 | `for` loop inside a macro body | 4 | the macro's body stops at the loop's `end` (jar bug), then `Nested for loop ... is missing 'end'` | Fix: count nested `end`s so loops in macros work | medium |
| D | `WITH` edge forms: on a defined name, `range()` value, inside `for`, around a `for`, nested, unclosed, `endwith` | 35 | clash crashes (`Invalid identifier '0'`); `endwith` never accepted (`missing 'end'`); the others run | Fix: allow override and accept `endwith`; Port nested/in-loop forms; Port the unclosed error | medium |
| E1 | `for` index arithmetic `X [] [q*2]`, `range(1+1)` | 10 | label shows `T[0*2]` and the arithmetic is not evaluated (jar bug) | Fix: evaluate; check against the documented loop syntax | medium |
| E2 | Nested `for` reusing a variable name | 5 | inner shadows the outer | Port | small |
| E3 | `if` inside `for` | 5 | runs per iteration | Port | medium |
| E4 | `for` inside an `if` block | 6 | runs | Port (needs a block body that can hold expanded loops) | medium |
| F1 | `MATRIX:` edge forms (15 programs): complex entries, `1/sqrt2` expressions, reserved names (`Z`, `U`, `Rx`), duplicate names, wrong sizes, comma rows, 8x8 on 3 targets, with noise | 71 | complex literals work; expressions give a zero vector (bug); reserved names ignored; bad sizes ignored; some noise combinations differ | Port complex entries and 8x8; Fix expressions (evaluate); Error for bad size, comma rows and reserved names; decide noise | large |
| F2 | `ORACLE` edge forms: bad arity, duplicate output, inside `for`, with `range()` | 20 | bad arity crashes; the others expand | Error for arity; Port the rest | medium |

Suggested order (cheapest first, cumulative cases off the jar): B2 B3 B4 (7), A1 (38), B1 B6 C1 (72), B5 (109), E2 E3 E4 (125), C2 D E1 (174), F2 (194), F1 (265).

## Status after ADR-039 and ADR-040
Ported or turned into clear errors: A1 (angle errors), B1, B2, B3, B4, B5, B6, C1, E3, E4. Fallback rate 11.3% (214 of 1900 recorded cases).
Still on the jar: C2 (loop in a macro), D (WITH edge forms: clash, `endwith`, nested, in loops), E1 (for index arithmetic), E2 (nested `for` reusing a variable), F1 (MATRIX edge forms), F2 (ORACLE edge forms), `@` without `--vqe`, errors raised inside loops/macros, and the VQE and noise combinations of ADR-016/013.

## Status after ADR-041
F1 (MATRIX edge forms) and F2 (ORACLE edge forms) ported or turned into errors where the original misbehaves; fallback rate 9.3% (188 of 2020 recorded cases).
Left on the jar: C2 (loop in a macro), D (WITH clash, `endwith`, nested, in loops), E1 (for index arithmetic), E2 (nested `for` reusing a variable), matrix entries that are expressions, one-letter and the other reserved matrix names, matrices with noise, odd ORACLE forms (ADR-041), `@` without `--vqe`, errors raised inside loops or macros, noisy `run <shots>`, VQE variants.
