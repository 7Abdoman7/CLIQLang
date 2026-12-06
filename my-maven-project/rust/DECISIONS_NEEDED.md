# Decisions needed to reach 0% fallback

Each item is a place where the jar misbehaves (or is unclear) and Rust must either copy it, fix it, or refuse it. Recommendation first. Every "fix" or "error" changes recorded behaviour (cases re-recorded, as in ADR-022/039/040/041). Case counts are from the 188 cases still on the jar.

| # | Group | Cases | What the jar does (checked) | Recommendation | Alternative |
|---|---|---:|---|---|---|
| D1 | `WITH` on a name already `DEFINE`d | ~5 | crashes: `Invalid identifier '0' in assignment` (it applies DEFINEs to the header first) | Fix: the `WITH` value wins inside its block | Error with a clear message |
| D2 | `endwith` closer | ~5 | never accepted: `WITH block ... is missing 'end'` | Fix: accept `endwith` (the keyword exists in the syntax) | Keep as an error |
| D3 | `WITH` nested, inside `for`, around `for`, with `range()` value | ~24 | nested, in-loop and around-loop forms work and print sensible output; a `range()` value is applied as literal text (`T[range(2)]`) | Port the working forms as the jar prints them; Error for the `range()` value | Port that too |
| D4 | `for` loop inside a macro body | 8 | macro body is cut at the loop's `end`, then `Nested for loop ... is missing 'end'` | Fix: nested `end`s counted so loops in macros work | Error |
| D5 | `for` index arithmetic | ~19 | only `q+1`, `q-1`, `q+q` evaluate; `q*2`, `q/1`, `(q+1)`, `q+1*2` stay literal (`T[2*2]`) and the gate does nothing | Fix: evaluate full integer arithmetic (`+ - * / %`, parentheses) | Error on anything beyond `+`/`-` |
| D6 | nested `for` reusing the same variable | 5 | inner loop is not run as a loop (4 steps instead of 4 gate applications over 2x2) | Fix: inner variable shadows the outer, the loop runs properly | Error |
| D7 | `MATRIX:` entries that are expressions (`1/sqrt2`, `cos(pi/4)`), bare `i`/`-i` | ~25 | `1/sqrt2` fails (`Failed to evaluate expression`, zero vector); `cos(pi/4)` works; bare `i` crashes | Fix: evaluate numbers, `pi`, `sqrt2`, `i`, `+ - * /`, parentheses and `sqrt/cos/sin/exp`; Error for anything else | Error for all expressions |
| D8 | one-letter matrix names, reserved names (`I U V Rx Ry Rz Ph RPh`, `exp sin cos sqrt`...) | ~20 | one-letter works; reserved gate names behave unpredictably (`U` applies an unknown built-in, `Rx` does nothing) | Port one-letter names; Error for reserved names ("name is taken") | Keep on the jar until the rest is done |
| D9 | `MATRIX:` gates with `NOISE` | 6 | noise events fire after the matrix gate, some targets only | Port after reading the jar's noise path for matrix gates; if it is irregular, Error | Error |
| D10 | `run <shots>` on a noisy circuit | ~15 | with more than 10 shots and more than 2 CPU cores it fails with `Optimized shot execution failed` and ends the session; otherwise unseeded random noise | Fix: seeded, deterministic noisy shots, same on every machine | Error `run <shots>` is not available with noise |
| D11 | odd `ORACLE` forms (output also an input, several outputs, no inputs, negative states, lowercase `oracle`, oracle inside `if`/`while`, a fourth list) | 5 | silently ignored, applies nonsense gates (`X C[1] T[1]`), or crashes | Error with a clear message for each (an oracle in an `if` body: allow it) | Keep on the jar |
| D12 | `@` without `--vqe` | 2 | `Circuit contains parameterized gates ('@') but --vqe flag is not used` (counter not ported) | Port: any `@` in a parametric gate's angle | — |
| D13 | errors raised inside a loop or macro body (bad macro call, bad angle, bad qubit) | ~15 | same messages as at top level, with the loop's line numbering | Port with the same messages and the jar's numbering | Error with a plain line number |
| D14 | VQE variants (not in the case corpus, fall back at run time): `@` inside an expression (`Ry(@+1)`), MEASURE, noise, blocks | n/a | the original VQE is broken for these (VQE_AUDIT.md) | Support `@` expressions (`a*@+b`); Error for MEASURE, noise and `if`/`while` blocks in a VQE circuit (the energy is not defined) | Error for all four |
| D15 | web API (`CliqController`, Spring app) | n/a | 3 routes, deferred (ADR-002) | Port to Rust (small server) after the CLI cutover | Drop it from the Rust build and keep the jar for the web only |

Approving this list as written means: D1-D2, D4-D7, D10, D14 are fixes (behaviour changes), D3, D8, D9, D12, D13 are ports, D11 errors, D15 a later step.
