# Decisions (ADRs)

## ADR-001: Scope
Status: accepted (2026-12-05)
Decision: Port simulator, DSL, REPL and VQE. Drop demos/benchmarks (`OptimizationDemo`, `*Benchmark`), old GPU leftovers and `scratch/`.
Consequences: those units get no Rust port; their obligations are for the user to waive.

## ADR-002: Web API
Status: accepted (2026-12-05)
Decision: Not ported for now (Spring Boot has no Rust equivalent). Revisit as an axum rewrite after the CLI is done.

## ADR-003: Equivalence bar
Status: accepted (2026-12-05)
Decision: Exact output for parsing, errors and REPL text. Numeric output within a float tolerance (`1e-9`).
Context: timing lines ("Time elapsed") and JLine warning dates are normalized in the recorded cases.

## ADR-004: Precision
Status: accepted (2026-12-05); superseded by ADR-055 (2026-12-11), amplitudes are f64 now.
Decision: Match Java first (`Complex` uses f32). Moving to f64 is a separate, approved change after the port.

## ADR-005: Randomness
Status: accepted (2026-12-05)
Context: Recording showed measurement outcomes differ between runs (the RNG is NOT fixed in the CLI path), so exact match is impossible.
Decision: Distribution-only equivalence. Cases whose output depends on measurement or noise (ifelse, forloop, noise_*, whilebrk) are kept out of the exact suite in `inputs/stochastic.jsonl` and get statistical tests in Rust.

## ADR-006: REPL
Status: accepted (2026-12-05)
Decision: rustyline replaces JLine; keep commands forward/backward/run/show/frun/rrun/state/draw/recompile/help/exit.

## ADR-007: Numerics
Status: accepted (2026-12-05)
Decision: nalgebra for matrices; port COBYLA by hand (research first).

## ADR-008: Checkpoints and cutover
Status: accepted (2026-12-05)
Decision: Stop for user go-ahead after each wave. Java stays as reference until the user says otherwise.

## ADR-009: Method for class-based code (supersedes the per-unit bridge for Engine/CLI)
Status: accepted (2026-12-05)
Context: the rust-anything bridge keeps every export that uses a class in Java (`Engine/matrix`: all exports use `MatrixCore`). Engine and CLI are class-based.
Decision: write the Rust app by hand (`rust/app/src/native.rs`), validated by the recorded app cases. A run is handled natively only when the file and every stdin command are inside the ported subset; otherwise the whole run, stdin included, goes to the Java original (`RUST_ANYTHING_UNIT_REPL=original` forces Java). The native subset grows one feature at a time; each step must replay 100%.
Consequences: per-unit `gate` does not apply to native code; the proof is the app cases. Unit tests cover number formatting.

## ADR-010: Java quirks found while porting (behavior kept or deferred)
- `frun` fuses runs of single-target gates and then indexes the fused list with the circuit step counter: after `frun`, `state`/`backward` see the fused step count. Reproduced. Dropped by ADR-065: `frun` counts gates.
- FIXED IN JAVA (2026-12-05): `T` and all parametric gates (`Rx/Ry/Rz/Ph/RPh`) crashed with "illegal expression on r.h.s.". Causes: (1) `Mathlib` had no `T` preset; (2) circuit gate names like `Rx(\u03c0/4)` were registered as variables but `ExpressionParser.parseExpression` tried to tokenize them. Fix: `parseExpression` resolves an exactly-registered name first; `T` preset added. Cases for rotations/T re-recorded.
- The JLine "dumb terminal" warning on stderr is reproduced as a compatibility shim in `legacy_jline_warning()`; drop it when the recorded cases are updated.

## ADR-011: Randomness, refined (supersedes the "distribution only" part of ADR-005)
Status: accepted (2026-12-05)
Context: recording showed two kinds of randomness in the original.
- `run <shots>` on a noiseless circuit without MEASURE, with 11..999 shots, draws from `Mathlib`'s shared `Random(42)`: counts are reproducible, and consecutive `run N` calls continue the same stream. Rust emulates `java.util.Random` and matches these exactly (ties in the table follow `HashMap` order).
- Everything else (MEASURE during stepping, `run` with <=10 shots or with MEASURE, 1000+ shots which Java samples on racing threads) uses an unseeded generator or racy seeds: not reproducible.
Decision: exact replay for the first kind; statistical checks (`rust/stat/stat_check.py`, 5 sigma against the exact probabilities, run on both Java and Rust) for the second.

## ADR-012: Control flow port (for, if)
Status: accepted (2026-12-05)
- `for` expands at parse time into `[for] ...` info ops plus gate ops, exactly as the original; its line numbers follow the original's quirk (`header line + iteration*body size + body index`; dropped by ADR-066). Info ops print `  <message>` when stepped and nothing under `frun`.
- `if` is kept as one op. Stepping prints `Condition met/not met for L<n>: IF <cond> (<k> operations)`, then `[if]` lines; `frun`/`run` execute silently. Outcomes live in a map that `reset`/`rrun` clear and `backward` does not restore (as in the original; dropped by ADR-066: it restores them).
- Shots: the original's `hasMeasurements` looks at top-level ops only, and its optimized executor (no top-level MEASURE, >10 shots, enough cores) ignores `if` blocks entirely. Reproduced; verified by the replay. Dropped by ADR-065: every shot runs every block.
- Left to the original: `while`, `break`/`continue`, `if` inside `for`, nested `if`, parametric gates inside `if` (the original gives them runtime-generated names), macros/`WITH`/`NOISE`/`ORACLE` inside blocks.
- `while` (ADR-012 addendum): same op type as `if`. Stepping runs one iteration per step and stays on the step (one counter per step, cleared by `reset`, not by `backward`; ADR-066: `backward` restores it), with the original's exit messages; max 10000 iterations. `frun`/`run N` loop silently; the optimized shot path ignores it like `if`. (Dropped by ADR-065.) Nested `while` hangs the original (3 recorded cases timed out), `break`/`continue` stay in Java.

## ADR-013: NOISE models
Status: accepted (2026-12-05)
Finding: stepping and `frun` noise is NOT random in the original. The executor draws from its own `Random(42)` (depolarizing, fidelity, phase/bit flip) and damping draws from `Mathlib`'s shared `Random(42)`, so runs are reproducible and replayed exactly. Only `MEASURE` collapse and noisy shots are unseeded.
Reproduced: draw order per gate target (fidelity, depolarizing, phase, bit, damping), SWAP's grouped order, `Random.nextInt(3)`, settings printed as the widened-float `double` (`0.30000001192092896`), gate fusion only when depolarizing=0, fidelity>=0.999999 and damping=0 (one noise pass per fused group), and amplitude damping's null-vs-zero amplitudes (a `present` flag per amplitude mirrors which entries the original holds as objects). Dropped by ADR-067: noise that skips the controls, SWAP's grouped order, the damping rule with its own generator, and the `present` flags.
Quirks kept: `MEAS_ERROR` never fires (measurement is handled before the gate path); phase/bit-flip noise does not disable fusion. (The second one is dropped by ADR-065.)
Left to the original: `run <shots>` on any noisy circuit (its optimized executor throws, its legacy path is unseeded), lowercase `noise`, non-literal values, `NOISE` inside blocks.
Java bug found (kept, not fixed): `run <shots>` on a noisy circuit without a top-level MEASURE, with >10 shots on >2 cores, prints "Failed to initialize interactive terminal: Optimized shot execution failed" and ends the session.

## ADR-014: draw
Status: accepted (2026-12-05)
`draw` is a direct port of `drawCircuit`: columns of 7 cells (wider when the label is), wrapping by the terminal width (`COLUMNS`, default 100), `IF`/`WH` ... `END` blocks around conditional and while bodies, and the original's index clamping in `replaceSpan` (its lengths count ANSI escape codes, so labels are positioned by that quirk). Draws operations up to the current step; after `frun` that is the fused step count (ADR-010). Gate labels are the full gate names (`[Rx(π/4)]`). `ORACLE` blocks are not ported (the parser falls back before drawing).


## ADR-015: ORACLE and MATRIX gates
Status: accepted (2026-12-06)
- `ORACLE [inputs] [output] [marked]` is expanded at parse time, as the original does: the marked states (decimal list or `b[...]`) go through the Reed-Muller transform and become multi-controlled `X` gates (terms in ascending index, the constant term as a final plain `X`), every one carrying the ORACLE line's number. No `range(...)`, one output, inputs and output distinct, at most 16 inputs, top level only; anything else falls back.
- `MATRIX: name = [flat list]` (4, 16 or 64 elements: real, `i`, `a+bi` without spaces). Definitions are collected before any gate line, since the original resolves names when it runs. A gate named like one of the math library's own names (X, Y, Z, H, I, U, V, S, T, SWAP, `pi`, `Rx`, ...) is ignored by the original, and a repeated name keeps its first definition there but its last in the parser; those, one-letter names, and expression elements all fall back.
- A 2x2 matrix on one target is the same path as the parametric gates (fusion and noise included). A `2^k` matrix across `k` targets is laid out by ascending qubit index whatever order the targets are written in (checked with `[1,0]`). Other size/target combinations (the original silently applies nothing or per-target) fall back, as does noise combined with a multi-target matrix and any matrix inside a block.
- Not in the exact suite: cases with a MEASURE (random in the original) go to `stochastic.jsonl`.

## ADR-016: VQE mode, rebuilt rather than mirrored
Status: accepted (2026-12-06). Audit with evidence: VQE_AUDIT.md.
The Java VQE returns wrong numbers (wrong reference energy, an optimizer that stops after one step, ignored iterations/shots, a results file that is never written). Replaying it byte for byte would port the bugs, so the numerics are rebuilt and only the user-visible shell is kept.
- Kept exactly (replayed against the jar): banner, header (`Circuit Analysis`), the four prompts and their colours, every input error (`Invalid iterations...`, range warnings, `No line found`, `No qubit indices found in Hamiltonian: ...`), the missing-`@` errors and exit code.
- Changed on purpose: Hamiltonian syntax accepts the prompt's own example (`Z0 Z1 + 0.5*X0 X1`) as well as `Z0*Z1`; the energy is exact state-vector expectation in f64; the optimizer is BFGS with central differences, 8 seeded random starts, the typed iteration count as the per-start cap; the reference is exact (dense Jacobi to 7 qubits, Lanczos to 16); the typed shot count produces the reported `Shot Estimate (N shots): E ± sigma` (each Pauli term sampled in its own eigenbasis, seeded); `Iterations`, `Shot Estimate` lines added; relative error prints `n/a` when the reference is 0; the JSON file is really written (energies, parameters, history, final circuit with angles filled in).
- One parameter per expanded `@` gate, as the original counts (loops and macros give one per iteration/call; `Ry(@) [] [0,1]` is one parameter on both targets).
- Register size is `max(circuit, Hamiltonian)` qubits (the original crashed and optimised random numbers when the Hamiltonian was smaller).
- Still on the original: `@` inside an expression (`Ry(@+1)`), mid-circuit MEASURE, noise, `if`/`while` blocks, `--multi-pass`.
- Validation is physics, not replay: `rust/stat/vqe_check.py` (reference energy equals numpy's lowest eigenvalue; optimised energy never below it) plus unit tests.

## ADR-017: angle expressions, and what stays on the original on purpose
Status: accepted (2026-12-06)
- `parse_angle` now follows `AngleParser`'s five patterns by token: whitespace between tokens (`Rx(pi / 4)`, `Ry( pi/2 )`), `pi*3/4`, `2*pi*3/4`, `PI` in any case, `Rx(100)`. Plain numbers and `a/b` keep the sign glued to the digits, as the regexes do. `1e3`, `5.`, `.5`, a zero divisor and the `pi*(n)/m` form (unreachable: the gate pattern forbids `)` inside) still go to the original, which reports them.
- Left on the original because the original itself misbehaves, and a faithful port would copy the bug: parametric gates inside `if`/`while` bodies (it prints `Error evaluating condition: null` and skips the body), nested `if` (runs the inner body twice), nested `while` (hangs), noisy `run <shots>` (ADR-013). These get fixed in Rust, not mirrored, once the jar is retired.

## ADR-018: macros, general form
Status: accepted (2026-12-06)
One expander (`expand_macro`) serves a call anywhere: top level, inside a `for` body, inside another macro. Arguments are positional or `NAME=VALUE` (every parameter, no unknown names; a repeated name takes its last value), as `parseMacroArguments`. Parameters are substituted word by word in parameter order, then the body is expanded like a loop body from the call's line, so nested calls, loops in macros, and defines inside macros work and line numbers are `call line + index` at every level. A macro that calls itself is cut at depth 16 and left to the original (which overflows its stack). Argument values other than identifiers and integers, wrong argument counts and macro definitions inside bodies stay on the original.

## ADR-019: error paths, and the ones that stay on the original
Status: accepted (2026-12-06)
Ported with exact output (replayed against the jar): no file argument (usage on stderr, exit 1), file not found (`Error: File not found: <cwd>/<arg>`, exit 1; the path is joined, not normalised, as `File.getAbsolutePath`), a line no pattern accepts (`Warning: Unrecognized syntax on line N: <text>` on stderr, line skipped, run continues), non-ASCII text inside comments, empty and comment-only files.
Left on the original on purpose: an unknown gate name or an unparsable qubit (`FOO [] [1]`, `H [] [abc]`). The jar lets the run start, then fails at the offending step with an internal exception whose trace (JVM frames, source line numbers) differs by case and by command (`f` crashes the session with exit 1, `run` swallows it, `frun` skips the step). Copying that would copy the crash. The Rust replacement is a clear error when the file is loaded, to be written when the jar is retired and the recorded cases can be re-approved.

## ADR-020: recompile, --skip-config, and the compiler flags
Status: accepted (2026-12-06)
- `recompile` is native: the two info lines, `Restarting CLIQ with updated file...`, then a fresh session over the re-read file (state, step, history, measurements and the seeded generators start over; the `Defined: ...` lines and unrecognized-syntax warnings print again; a second JLine warning follows on stderr). A missing file prints `Cannot recompile: original file no longer exists at <path>` on stderr and the session goes on. The file is re-read before anything is written; if the new content is outside the ported subset the whole run goes to the original.
- `--skip-config` is accepted anywhere and ignored, as in `Main`.
- `--multi-pass` and `--advanced-compiler` stay on the original and are broken there: in every probe the compiled circuit is empty (`--multi-pass` on a two-gate file ends at `Current step: 1/0` with 5 qubits; `--advanced-compiler` reports `Final qubit count: 0`, writes a `<file>.cir` and crashes with a NullPointerException on a path with no directory part). A port would reproduce an empty circuit, so these need a product decision (remove, or implement as macro/loop expansion passes that end in the same circuit as the default compile) rather than a port.

## ADR-021: break/continue and WITH, as the original actually behaves
Status: accepted (2026-12-06)
Probing the jar showed neither works as its name suggests, so the port copies what is observable and the rest stays on the original.
- `break` / `continue` (any case) at top level are operations (`L2: BREAK C[] T[]`) that do nothing: a step prints `  [break] Breaking out of loop` and a stderr warning `Break statement outside of loop - ignoring` (`frun` prints only the warning). Inside `if`/`while` bodies they are counted in the block's size and never run. Inside `for` bodies and macros they are not recognised at all: `Warning: Unrecognized syntax on line N: break` once per iteration, with the loop's line-number quirk, and no operation. No construct actually breaks or continues.
- `run <shots>` on a circuit with a top-level break/continue goes to the original (its per-shot path warns on every shot, its optimized path does not).
- `WITH a=1, b=2:` ... `end` expands its body with temporary definitions, body lines numbered from the WITH line (dropped by ADR-066). The original applies existing DEFINEs to the header first, so `WITH a=1:` on a defined `a` dies with `Invalid identifier '0'`, and its `endwith` is never accepted (`missing 'end'`); both stay on the original, as do nested blocks and non-integer values.

## ADR-022: retiring the jar's bug paths (unknown gates, nested blocks, parametric gates in blocks)
Status: accepted (2026-12-06). The user approved re-recording the affected cases.
From here the recorded expectation for these paths is the Rust behaviour, not the jar's; the jar fails these cases on purpose (23 older cases re-recorded, 192 new `rt-*` cases from `inputs/cases_retire.jsonl`).
- Unknown gate (`FOO [] [1]`, lowercase `h`, `CNOT`, `CZ`): a plain identifier that is not a built-in, not a `MATRIX:` name and not one of the names the original's math library owns (`I`, `U`, `V`, ... stay on the original). Rust refuses the file when it loads it: banner on stdout, `Error: Unknown gate 'FOO' on line N` plus a hint on stderr, exit 1, no session, stdin untouched. The jar starts the session and fails at the step (stack trace; `run` swallows it and exits 0; `frun` skips the step). A gate in a block that never runs is an error too (the jar never noticed). Gates inside `for`/macro bodies are reported the same way once expanded. Qubit indices past the register are not an error (the original just widens the register; Rust follows).
- Parametric gates inside `if`/`while` bodies run like any other gate (the jar prints `Error evaluating condition: null`, skips the body and draws the block as `cond`). `draw` shows the gate.
- Nested `if`/`while` (any mix, any depth) run once each. The jar runs an inner block's lines twice (flattened and again as the inner block), and a nested `while` can spin. Labels keep the jar's counts: a block's size is the lines in its body, nested header and `end` included, and body lines are numbered `block line + index + 1` (so the inner block's `end` takes an index; dropped by ADR-066). A step prints the outer body at `[if] ->` depth and inner ops at `->` one level deeper; an `endif`/`endwhile` closes only its own kind (`end` closes any); a mismatched or missing closer, a `for` or `with` inside a block, and `MATRIX:`/`ORACLE`/`DEFINE`/`NOISE` lines in a block stay on the original.
- `rust/stat/diff_cases.py` and `cmp_one.py` classify a case file jar-vs-Rust (same/diff, native/fallback) and show one diff.
- Still on the original: `--multi-pass`, `--advanced-compiler`, noisy `run <shots>`, VQE with `@` expressions/MEASURE/noise/blocks, the jar-owned gate names above, and the forms listed in ADR-017 to 021 that are not bugs but unported.

## ADR-023: `--multi-pass` and `--advanced-compiler` removed
Status: accepted (2026-12-06), on the user's decision (ADR-020 left it open).
Both modes compiled to an empty circuit in the jar, so nothing depends on them. Rust now answers either flag, anywhere on the command line, with `Error: Unknown option '<flag>'` and the usage text on stderr, exit 1, before the file is read. Five `rm-*` cases pin this (written from the Rust build, as the jar still accepts the flags). The Java sources are untouched until the jar is retired as a whole.

## ADR-024: Waive 4 obligations
Status: accepted (2026-12-06)
Context: no recorded case exercises 4 obligations: `export:scratch/EigenvalueCheck.java#main`, `export:scratch/MatrixDebug.java#main`, `export:scratch/MatrixDebug2.java#main`, `export:scratch/VQECircuitDebug.java#main`
Decision: waived, because Scratch debug programs, not part of the product and never shipped. (approved by the user)
Consequences: `app lift` no longer stops on them, and nothing proves the lifted program reproduces them; delete the entry from the decisions file to make them block again

## ADR-025: Waive 50 obligations
Status: accepted (2026-12-06)
Context: no recorded case exercises 50 obligations: `export:src/main/java/CLIQ/CLI/AdvancedExpressionEvaluator.java#createContext`, `export:src/main/java/CLIQ/CLI/AdvancedExpressionEvaluator.java#createStrictContext`, `export:src/main/java/CLIQ/CLI/AdvancedExpressionEvaluator.java#extractArrayName`, `export:src/main/java/CLIQ/CLI/AdvancedExpressionEvaluator.java#extractIndexExpression`, `export:src/main/java/CLIQ/CLI/AdvancedExpressionEvaluator.java#isArrayAccess`, `export:src/main/java/CLIQ/CLI/AdvancedExpressionEvaluator.java#isRangeExpression`, `export:src/main/java/CLIQ/CLI/AdvancedFileOutputSystem.java#createBinaryConfig`, `export:src/main/java/CLIQ/CLI/AdvancedFileOutputSystem.java#createDebugConfig`, `export:src/main/java/CLIQ/CLI/AdvancedFileOutputSystem.java#createDefaultConfig`, `export:src/main/java/CLIQ/CLI/AdvancedFileOutputSystem.java#createJSONConfig` and 40 more, listed in rust/obligations-decisions.toml
Decision: waived, because Benchmarks, demos and optimizer scaffolding not reachable from the cliq command; the removed compiler passes (ADR-023) own the Advanced* classes. (approved by the user)
Consequences: `app lift` no longer stops on them, and nothing proves the lifted program reproduces them; delete the entry from the decisions file to make them block again

## ADR-026: Waive 1 obligation
Status: accepted (2026-12-06)
Context: no recorded case exercises 1 obligation: `export:src/main/java/CLIQ/web/CliqWebApplication.java#main`
Decision: waived, because The web API is deferred (ADR-002); the CLI port does not include the Spring application. (approved by the user)
Consequences: `app lift` no longer stops on them, and nothing proves the lifted program reproduces them; delete the entry from the decisions file to make them block again

## ADR-027: Waive 84 obligations
Status: accepted (2026-12-06)
Context: no recorded case exercises 84 obligations: `export:src/main/java/Engine/Complex.java#addArray`, `export:src/main/java/Engine/Complex.java#conjugateArray`, `export:src/main/java/Engine/Complex.java#dotProduct`, `export:src/main/java/Engine/Complex.java#getDigits`, `export:src/main/java/Engine/Complex.java#getEpsilon`, `export:src/main/java/Engine/Complex.java#getInternalDigits`, `export:src/main/java/Engine/Complex.java#magnitudeArray`, `export:src/main/java/Engine/Complex.java#multiplyArray`, `export:src/main/java/Engine/Complex.java#norm`, `export:src/main/java/Engine/Complex.java#parseComplex` and 74 more, listed in rust/obligations-decisions.toml
Decision: waived, because Engine library internals reached only through circuit commands, which the whole-app cases cover. (approved by the user)
Consequences: `app lift` no longer stops on them, and nothing proves the lifted program reproduces them; delete the entry from the decisions file to make them block again

## ADR-028: Waive 8 obligations
Status: accepted (2026-12-06)
Context: no recorded case exercises 8 obligations: `error:src/main/java/CLIQ/CLI/AngleParser.java#parseAngle:throw new IllegalArgumentException("Division by zero in expr~2`, `error:src/main/java/CLIQ/CLI/AngleParser.java#parseAngle:throw new IllegalArgumentException("Empty angle expression")`, `error:src/main/java/CLIQ/CLI/AngleParser.java#parseAngle:throw new IllegalArgumentException("Invalid fraction: " + ex`, `error:src/main/java/CLIQ/CLI/AngleParser.java#parseAngle:throw new IllegalArgumentException("Invalid numeric value: "`, `error:src/main/java/CLIQ/CLI/AngleParser.java#parseAngle:throw new IllegalArgumentException("Invalid π expression: " `, `error:src/main/java/CLIQ/CLI/AngleParser.java#parseAngle:throw new IllegalArgumentException("Invalid π expression: " ~2`, `error:src/main/java/CLIQ/CLI/AngleParser.java#parseAngle:throw new IllegalArgumentException("Invalid π expression: " ~3`, `error:src/main/java/CLIQ/CLI/AngleParser.java#parseAngle:throw new IllegalArgumentException("VQE parameter expression`
Decision: waived, because AngleParser error paths the regexes make unreachable from a gate line (empty, invalid numeric, invalid fraction, invalid pi, complex form needing parentheses). (approved by the user)
Consequences: `app lift` no longer stops on them, and nothing proves the lifted program reproduces them; delete the entry from the decisions file to make them block again

## ADR-029: Waive 9 obligations
Status: accepted (2026-12-06)
Context: no recorded case exercises 9 obligations: `error:src/main/java/CLIQ/VQE/Core/ParameterManager.java#createVQECompatible:throw new IllegalArgumentException("Circuit is not VQE-compa`, `error:src/main/java/CLIQ/VQE/Core/ParameterManager.java#substituteParameters:throw new IllegalArgumentException("Not enough parameter val`, `error:src/main/java/CLIQ/VQE/Core/ParameterManager.java#substituteParameters:throw new IllegalArgumentException("Not enough parameter val~2`, `error:src/main/java/CLIQ/VQE/Hamiltonian/HamiltonianParser.java#parse:throw new IllegalArgumentException("Hamiltonian string canno`, `error:src/main/java/CLIQ/VQE/Hamiltonian/HamiltonianParser.java#parse:throw new IllegalArgumentException("No valid Pauli operators`, `error:src/main/java/CLIQ/VQE/Utils/RangeExpansionCalculator.java#calculateExpansionSize:throw new IllegalArgumentException("Empty range() expression`, `error:src/main/java/CLIQ/VQE/Utils/RangeExpansionCalculator.java#calculateExpansionSize:throw new IllegalArgumentException("Invalid number in range `, `error:src/main/java/CLIQ/VQE/Utils/RangeExpansionCalculator.java#calculateExpansionSize:throw new IllegalArgumentException("Invalid range() expressi`, `error:src/main/java/CLIQ/VQE/Utils/RangeExpansionCalculator.java#calculateExpansionSize:throw new IllegalArgumentException("range() step cannot be 0`
Decision: waived, because Error paths of VQE internals replaced by the rebuilt VQE (ADR-016) or not reachable from the CLI. (approved by the user)
Consequences: `app lift` no longer stops on them, and nothing proves the lifted program reproduces them; delete the entry from the decisions file to make them block again

## ADR-030: Waive 37 obligations
Status: accepted (2026-12-06)
Context: no recorded case exercises 37 obligations: `error:src/main/java/Engine/Complex.java#addArray:throw new IllegalArgumentException("Arrays must have same le`, `error:src/main/java/Engine/Complex.java#dotProduct:throw new IllegalArgumentException("Arrays must have same le`, `error:src/main/java/Engine/Complex.java#multiplyArray:throw new IllegalArgumentException("Arrays must have same le`, `error:src/main/java/Engine/Complex.java#parseComplex:throw new NumberFormatException("Invalid real part in comple`, `error:src/main/java/Engine/Complex.java#parseComplex:throw new NumberFormatException("Missing 'i' in imaginary pa`, `error:src/main/java/Engine/Complex.java#parseComplex:throw new NumberFormatException("Unexpected characters after`, `error:src/main/java/Engine/Complex.java#parseComplex:throw new NumberFormatException("Unexpected characters after~2`, `error:src/main/java/Engine/Complex.java#parseComplex:throw new NumberFormatException(originalStr + " is not a val`, `error:src/main/java/Engine/Complex.java#subtractArray:throw new IllegalArgumentException("Arrays must have same le`, `error:src/main/java/Engine/ComplexArray.java#fromColumnMajorInterleaved:throw new IllegalArgumentException("Interleaved array must h` and 27 more, listed in rust/obligations-decisions.toml
Decision: waived, because Library parser errors not reachable from the CLI with any circuit file. (approved by the user)
Consequences: `app lift` no longer stops on them, and nothing proves the lifted program reproduces them; delete the entry from the decisions file to make them block again

## ADR-031: Waive 2 obligations
Status: accepted (2026-12-06)
Context: no recorded case exercises 2 obligations: `error:src/main/java/Engine/ExpressionParser.java#parseExpression:throw new IllegalArgumentException("illegal assignment or em`, `error:src/main/java/Engine/ExpressionParser.java#parseExpression:throw new IllegalArgumentException("illegal expression on r.`
Decision: waived, because Unknown gate now a load-time error in Rust (ADR-022); the jar behaviour was retired on purpose. (approved by the user)
Consequences: `app lift` no longer stops on them, and nothing proves the lifted program reproduces them; delete the entry from the decisions file to make them block again

## ADR-032: Waive 34 obligations
Status: accepted (2026-12-06)
Context: no recorded case exercises 34 obligations: `export:src/main/java/CLIQ/VQE/Analysis/AnalyticalSolver.java#getSolutionSummary`, `export:src/main/java/CLIQ/VQE/Analysis/AnalyticalSolver.java#solveHamiltonian`, `export:src/main/java/CLIQ/VQE/Analysis/AnalyticalSolver.java#validateResult`, `export:src/main/java/CLIQ/VQE/Core/ParameterManager.java#createInitialParameters`, `export:src/main/java/CLIQ/VQE/Core/ParameterManager.java#createVQECompatible`, `export:src/main/java/CLIQ/VQE/Core/ParameterManager.java#estimateParameterCount`, `export:src/main/java/CLIQ/VQE/Core/ParameterManager.java#extractInitialParameters`, `export:src/main/java/CLIQ/VQE/Core/ParameterManager.java#extractParameters`, `export:src/main/java/CLIQ/VQE/Core/ParameterManager.java#getParameterBounds`, `export:src/main/java/CLIQ/VQE/Core/ParameterManager.java#getParameterSummary` and 24 more, listed in rust/obligations-decisions.toml
Decision: waived, because VQE internals replaced by the rebuilt VQE (ADR-016, VQE_AUDIT.md); the rebuilt VQE is checked by rust/stat/vqe_check.py and unit tests instead. (approved by the user)
Consequences: `app lift` no longer stops on them, and nothing proves the lifted program reproduces them; delete the entry from the decisions file to make them block again

## ADR-033: Attest 1 family: command
Status: accepted (2026-12-06)
Context: the ledger cannot prove these families complete (`command`: unknown, 0 listed, 0 not listed)
Decision: attested by a person, because The `cliq` binary has no subcommands: it takes a file and flags. The interactive REPL commands (`f`/`forward`, `b`/`backward`, `state`, `r`/`reset`, `run`, `run <shots>`, `frun`, `rrun`, `draw`, `show`, `recompile`, `help`, `exit`/`quit`) are read from `CliqExecutor` and each has a recorded case (`r` and `quit` added as `cmd-r`, `cmd-quit`). (approved by the user)
Consequences: `app lift` accepts the family as it is listed today; the attestation stops holding as soon as the ledger of the family changes, and a new one is then needed

## ADR-034: Attest 1 family: flag
Status: accepted (2026-12-06)
Context: the ledger cannot prove these families complete (`flag`: unknown, 0 listed, 0 not listed)
Decision: attested by a person, because The only flags are `--vqe` and `--skip-config` (read from `Main.main`); `--multi-pass` and `--advanced-compiler` were removed on purpose (ADR-023). All three outcomes have recorded cases. (approved by the user)
Consequences: `app lift` accepts the family as it is listed today; the attestation stops holding as soon as the ledger of the family changes, and a new one is then needed

## ADR-035: Attest 1 family: route
Status: accepted (2026-12-06)
Context: the ledger cannot prove these families complete (`route`: unknown, 0 listed, 0 not listed)
Decision: attested by a person, because HTTP routes exist only in the Spring web application (3 mappings in `CliqController`: `/api/execute`, `/api/health`, and the `/api` base), which is deferred (ADR-002) and waived; the CLI exposes none. (approved by the user)
Consequences: `app lift` accepts the family as it is listed today; the attestation stops holding as soon as the ledger of the family changes, and a new one is then needed

## ADR-036: Attest 1 family: env
Status: accepted (2026-12-06)
Context: the ledger cannot prove these families complete (`env`: unknown, 0 listed, 0 not listed)
Decision: attested by a person, because The CLI reads no environment variables and no user-set system properties; the one `System.getProperty` (`os.arch` in `BLASOptimizer`) is host detection whose obligations are waived. (approved by the user)
Consequences: `app lift` accepts the family as it is listed today; the attestation stops holding as soon as the ledger of the family changes, and a new one is then needed

## ADR-037: Attest 1 family: export
Status: accepted (2026-12-06)
Context: the ledger cannot prove these families complete (`export`: partial, 196 listed, 0 not listed)
Decision: attested by a person, because The Java scan lists public static methods only. Instance methods, constructors, fields and nested types are not listed, but the product is a command-line program: its behaviour is reached through `Main.main` and the REPL, which 1531 recorded cases replay on both builds. Library-style exports are bound or waived one by one. (approved by the user)
Consequences: `app lift` accepts the family as it is listed today; the attestation stops holding as soon as the ledger of the family changes, and a new one is then needed

## ADR-038: Attest 1 family: error-path
Status: accepted (2026-12-06)
Context: the ledger cannot prove these families complete (`error-path`: partial, 62 listed, 0 not listed)
Decision: attested by a person, because The Java scan reads `throw` lines in exported functions only. Errors raised elsewhere or by called code are not followed. Every error a user can reach from the CLI (usage, file not found, unrecognized syntax, angle and VQE errors, unknown gate) has a recorded case; library-internal errors were waived by group. (approved by the user)
Consequences: `app lift` accepts the family as it is listed today; the attestation stops holding as soon as the ledger of the family changes, and a new one is then needed

## ADR-039: cheap fallback groups ported (load-time errors, stray keywords, noise words, macro arguments)
Status: accepted (2026-12-06). The user approved the cheap ports from `FALLBACK_PLAN.md`.
- Load-time errors now go through one path (`ParseFail`): the banner, the stdout lines the original had printed by then (`Defined: ...`, `Defined Macro: ...`, noise settings), the stderr warnings so far, then the error, exit 1, stdin untouched. The original's `java.lang.Exception: ...` line and JVM stack trace are not copied (as in ADR-019), so the 47 recorded stderr traces for these cases were re-recorded from the Rust build.
- Angle errors on a top-level gate line: `An error occurred: Invalid angle expression in <Gate> on line N: <reason>`; reasons `Division by zero in expression: <expr>` (any of the four regex shapes, checked against the jar's line numbers 73/150/192), `Unsupported angle expression: <expr>`, `Empty angle expression` (blank, not empty parentheses: `Rx()` is an unknown gate to the original). `@` without `--vqe` stays with the original (its counter is not ported).
- Bad qubit (`H [] [abc]`) is a clear Rust error; the jar applied the name as a literal target and went on. Unknown gate names now include any token the gate pattern admits, non-ASCII ones too (`É`, `日本`, `a-b`, `1abc`).
- A bare `end`, `endfor`, `endif`, `endwhile`, `endmacro`, `else` or `elif` at top level is an unrecognized-syntax warning, as in the original.
- A directory as the file argument: `Error reading circuit file: Is a directory`, exit 1.
- `NOISE` keyword and kind are case-insensitive; a bare unknown word as the value (`NOISE DEP = abc`) prints the original's `Failed to evaluate expression: abc - abc is not a valid complex number: For input string: "abc"` on stderr and sets 0. Words with `e`, `i` or `p` in them stay on the original: its evaluator reads those as constants (`true` fails as `tru2.7182817`). Dropped by ADR-067: a rate is a number from 0 to 1 or an error.
- Macro calls at top level: `Macro 'X' expects N args but got K at line L`, `Missing required named argument 'P' for macro 'X' at line L` (first missing parameter, checked before unknown names), `Unknown argument name 'Z' ...`, `Invalid assignment '0' at line L. Expected NAME=VALUE` (mixed positional and named). Calls inside loops or other macros stay on the original.
- 154 differential cases (`inputs/cases_cheap.jsonl`, `rust/stat/diff_cases.py`) compare the jar and Rust: the only differences left are the intentional ones (bad qubit, unknown gate names the jar tolerated).

## ADR-040: unclosed blocks, `=` headers, `if`/`while` inside `for`, `for` inside a block
Status: accepted (2026-12-06). Approved by the user as the next fallback batch (`FALLBACK_PLAN.md` B5, E3, E4).
- A block that never closes ends the load with the original's text (no stack trace, ADR-039): `For loop starting at line N is missing 'end' statement`, `While loop ...`, `Conditional starting at line N ...`, `WITH block ...`, `Macro definition 'X' starting at line N ...`. N is the line of the outermost unclosed header: the original reads inner blocks first, so one `end` too few always reports the outer one. Blocks inside a `for` count toward it.
- Closers: `end` closes any block; `endif`, `endwhile`, `endfor` only their own kind. A stray closer of another kind in an `if`/`while` body is an ordinary line to the original: the block then reports a missing `end` at the end of the file (a proper `end` after it stays on the original). A nested block closed by the wrong word is `Invalid syntax within the conditional|while block starting at line N` (the outer block's kind and line). `endfor` inside an `if`/`while` body, and wrong closers around a `for`, stay on the original. (ADR-066: `endfor` closes a `for` there.)
- `if [0] = 1:` / `while [0] = 0:` (one `=`): the original accepts the header, never meets the condition and skips the body (`Condition not met`, `While condition false; exiting loop.`). Ported as a condition that is never true.
- `if`/`while` inside a top-level `for` body: expanded per iteration with the loop's line numbering (`header + iteration * body length`, the block's body numbered from its own line; dropped by ADR-066). Not inside macro or `WITH` bodies, which stay on the original.
- `for [N]:` inside an `if`/`while` body: its header and body ops are body ops of the block, printed as `[if] -> L4: [for] iteration 1/2` followed by the loop's own line, with one line per iteration in the numbering (`header + iteration + index`, unlike top level; dropped by ADR-066). A loop variable (`for i [2]:`), a loop inside that loop and `endfor` stay on the original: it does not substitute the variable there.
- Nested `if` (ADR-022) now announces its body as the original does for an `if` met inside a block: `  [if] Executing N operation(s) inside conditional...` then `    [if] -> label` per op, once. The original runs inner lines twice; Rust once.
- Cases: `inputs/cases_blocks.jsonl` (213, compared with the jar by `rust/stat/diff_cases.py`; the only differences are the nested-`if` bug and its draw); 66 older cases re-recorded.

## ADR-041: MATRIX and ORACLE edge forms
Status: accepted (2026-12-06). Approved by the user as the next fallback group.
Checked with `inputs/cases_matrix.jsonl` (120 cases, jar vs Rust through `rust/stat/diff_cases.py`); the differences left are the errors below.
- `MATRIX:` elements are split as `CliqParser.parseAllElements` does (spaces and commas alike), joining the pieces of a spaced complex number (`0.5 + 0.5i`). A square count of elements is read flat (so `[0 1, 1 0]` and `[0 1 0, 1 0 0, 0 0 1]` are 2x2 and 3x3), any other count is kept as a non-square shape. The first definition of a name wins, as in the original. A definition named like a built-in gate (`X Y Z H S T SWAP`, `pi`, `sqrt2`) never takes effect and the built-in is used. `[]` is `Syntax error in matrix definition on line N: Empty matrix`, exit 1.
- A definition nobody uses never fails, whatever its shape (the original does not look). Used with the wrong number of targets, or when the shape is not 2x2/4x4/8x8, it is now a clear error: `Matrix 'BIG' is 4x4 and acts on 2 qubit(s), but line 3 gives it 1 target(s)` or `... is not a 2x2, 4x4 or 8x8 square (N elements)`, exit 1. The original applied a 4x4 on one target as a no-op, a 2x2 on several targets to the last one only, a 3x3 as its top-left 2x2, and crashed on a 1x2.
- Still on the original: one-letter names, entries that are expressions (`1/sqrt2`, `cos(pi/4)`: it prints `Failed to evaluate expression` and applies a zero vector), a bare `i`/`-i` entry (crashes), non-numeric entries, matrices with noise, the other reserved names (`I U V Rx ...`).
- `ORACLE` lists may hold spaces; the marked states may be one `range(n)` or `range(a,b)` (`range(a,b,c)` marks nothing, as in the original); a bad binary state is `Error parsing ORACLE on line N: Invalid binary string in marked states: 'x'. Only 0s and 1s are allowed.`; an oracle with fewer than three lists is `ORACLE on line N needs three lists` (the original crashed at the step). `ORACLE` now expands inside `for`, macro and `WITH` bodies (each gate on the line number the body line has there) and after `DEFINE` substitution.
- Still on the original: an oracle whose output is also an input, several outputs, no inputs, negative states, lowercase `oracle`, an oracle inside an `if`/`while` body (the original ignores it), a fourth list.

## ADR-042: WITH, loops in macros, index arithmetic, shadowed loop variables (D1-D6)
Status: accepted (2026-12-06). Approved by the user in `DECISIONS_NEEDED.md`.
- D1: `WITH a=1:` on a name that is `DEFINE`d: the header is read as written (the original applied the DEFINEs to it first and died with `Invalid identifier '0'`), and inside the block the `WITH` value wins; outside it the define is back.
- D2: `endwith` closes a `WITH` as well as `end`. A different closer (`endfor`, `endif`) is still not a closer.
- D3: `WITH` nested, inside a `for` (any depth), around a `for`, with several assignments: expanded as the original prints them (same step lines and line numbers; body lines are numbered from the `WITH` line, a nested block restarts from its own; dropped by ADR-066). A nested `WITH` of an already used name is the D1 override. A `range(...)` value is `Error: WITH value 'range(2)' on line N is not a number` (the original pastes it into the gate as text). `if`/`while`/macro definitions inside a `WITH` stay on the original.
- D4: a `for`, `WITH` or `if`/`while` inside a macro body no longer cuts the macro at its first `end`; the loop expands per call, numbered from the call's line like any macro body (ADR-066: every line has its own number).
- D5: index expressions are integer arithmetic in full (`+ - * / %`, parentheses, unary minus), also inside `range(...)` arguments. The original evaluates only a lone `a+b` or `a-b` and leaves `q*2` as text, applying nothing. Decimals, exponents and a zero divisor still go to the original.
- D6: a loop variable reused by a nested `for` shadows the outer one (`for q ... for q ...` runs both loops). The header is read before outer values are substituted, so the inner `for q` is not turned into `for 0`.
- Checked with `inputs/cases_withloops.jsonl` (99 cases against the jar); the working forms (D3) agree, the fixes differ as intended.

## ADR-043: MATRIX expressions, names and noise (D7-D9)
Status: accepted (2026-12-06). Approved by the user in `DECISIONS_NEEDED.md`.
- D7: an entry that is not a plain number or a spaced complex number is evaluated as an expression: numbers (`.5` too), `pi`, `sqrt2`, `i`, `+ - * / ^`, parentheses, and `sqrt`, `cos`, `sin`, `exp` of complex values. Where the original evaluates (`cos(pi/4)`, `1/sqrt(2)`, `2^3`, ...) the values agree (`inputs/cases_mexpr.jsonl`, 87 cases against the jar); where it fails (`sqrt2`, `exp(...)`, `(1+i)/2`, `1/sqrt2`: `Failed to evaluate expression`, zero vector) Rust now gives the value. An entry that cannot be read (`abc`, `1e-3`, a zero divisor) is kept and is an error when the matrix is used (`Matrix 'X' used on line N has an entry that is not a number or a supported expression: 'abc'`); an unused definition still never fails. The earlier belief that a bare `i` crashes was wrong: `[0 -i i 0]` fails because the original's entry splitter joins `0` and `-i` into one entry, which is kept (three entries, so a use-time size error).
- D8: one-letter names work (all 52 letters and `_` agree with the jar). Names the original's library owns (`I U V Rx Ry Rz Ph RPh exp sin cos sqrt norm one DEBUGLEVEL DIGITS SIMPLE measure register`) are `MATRIX name 'U' on line N is taken by a built-in gate or constant` at the definition, used or not. The names whose built-in gate is known (`X Y Z H S T SWAP`) and `pi`/`sqrt2` are still ignored silently, as in the original (ADR-041).
- D9: a multi-target matrix gate applies the matrix once, then each target's noise in the original's order (fidelity, depolarizing, phase, bit, damping per target). Checked with `inputs/cases_mnoise.jsonl` (51 cases): all agree except amplitude damping after such a gate, where the original's event lines differ from the draws reproduced here. Circuits with both stay on the original (they run since ADR-067).

## ADR-044: noisy shots, oracle errors, `@` without `--vqe`, errors inside loops (D10-D13)
Status: accepted (2026-12-06). Approved by the user in `DECISIONS_NEEDED.md`.
- D10: `run <shots>` on a noisy circuit runs the whole circuit once per shot with its noise events, then samples the final state, all from fixed seeds (the noise draws restart from the original's seed 42, measurement and sampling from fixed generators), so the table is identical on every run and every machine. The original fails with `Optimized shot execution failed` on more than 2 cores with more than 10 shots and draws from an unseeded generator otherwise. The interactive state is left as it was. The numbers cannot be compared with the jar; `rust/stat/noisy_shots_check.py` checks the rates instead (bit flip 0.3, depolarizing 0.3, damping 0.5, phase flip 0.2, noise after a 2-qubit matrix, and that two runs agree).
- D11: `ORACLE` errors, each `Error: ORACLE on line N ...`: no input qubit, not exactly one output qubit, the output among the inputs, not exactly three lists, a lowercase `oracle`; marked states that are not numbers or ranges use the original's `Error parsing ORACLE on line N: Invalid state index in marked states: x` / `Invalid range format ...`. `[]` marked states mark nothing. An oracle in an `if`/`while` body runs (the original ignores it).
- D12: without `--vqe`, a plain circuit (no loops, macros, WITH or DEFINE anywhere) whose parametric gates hold `@` prints the original's two stderr lines (`Circuit contains parameterized gates ('@') but --vqe flag is not used.` and the hint) and exits 1 before the banner. Circuits where the original's counter has to simulate loops or macros stay on the original.
- D13: an angle the original rejects (`Rx(1/0)`) or a name used as a qubit (`H [] [abc]`) inside a loop, macro or `WITH` body gives the same message as at top level, on the line number the body line has there (loop header + iteration * body length + index; call line + index for macros), which is the number the original reports for angle errors (dropped by ADR-066: the line's own number). A name as qubit inside a body is a Rust error (the original applies it as a literal target).

## ADR-045: VQE variants (D14)
Status: accepted (2026-12-06). Approved by the user in `DECISIONS_NEEDED.md`.
- A parametric gate may take its angle as an expression over one `@`: `Ry(2*@+0.5)`, `Rz(@/2)`, `Rx(pi*@)`, `Ry(-@)` (numbers, `pi`, `+ - * / ^`, parentheses, `sqrt/cos/sin/exp`, evaluated at the parameter value). One parameter per gate, as before; the saved `final_circuit` shows each gate with its evaluated angle. More than one `@` in a gate is `Error: Ry(@+@) uses more than one '@': a gate takes one parameter` (the original counts them and then fails with `Not enough parameter values`).
- A VQE circuit that holds `MEASURE`, `NOISE` or an `if`/`while` block is an error (`Error: VQE circuits cannot contain MEASURE (line N): the energy is taken on the final state`, and the same for NOISE and blocks): the energy of a circuit that measures, depends on a measurement or is noisy is not a single number. Matrix gates across several qubits in a VQE circuit stay on the original.
- Load-time failures in a VQE run (bad angle, unknown gate, ...) use the same reporting as a plain run: banner, stdout so far, warnings and the error, exit 1.
- Checked: `rust/stat/vqe_check.py` (numpy reference and the variational bound, unchanged) and the `vx-*` cases (recorded from the Rust build; the energies reach the exact ground values, -1 for `Z0` on the expression circuits).

## ADR-046: the last fallbacks closed (fallback rate 0%)
Status: accepted (2026-12-06). Follows the approved list in `DECISIONS_NEEDED.md`; the remaining items are corners the earlier ports left open.
- A line the original's gate pattern (`name [..] [..]`) does not take is an `Unrecognized syntax` warning and is skipped, whatever it looks like (`H [] [0`, a fourth word, `NOISEDEP = 0.5`, a `NOISE` with an unknown kind or no `=`). `NOISE` values that are words follow the original's evaluator: `e` and `pi` are read as their float values (`true` fails as `tru2.7182817`, `1e-3` is 9.718...), a failure prints `Failed to evaluate expression` and sets 0; `Infinity` is accepted; `NaN`, `i`, `sin` and the like are `Error: NOISE value 'x' ... is not a number`. The `NOISE` values are dropped by ADR-067: a rate is a number from 0 to 1 or an error.
- A gate with no targets (`H [] []`) is a no-op step, as in the original. A qubit that is not a non-negative integer or a `range(..)` is `Error: Invalid qubit 'x' on line N`; a control that is also a target (or a repeated qubit) is `Error: Gate on line N uses qubit q more than once` (the original builds a gate that controls itself); `SWAP` needs two targets.
- Angles: a name with parentheses that is not a parametric gate gives the original's `Unsupported parametric gate: Foo on line N` (a bad angle is reported first, as there); `Rx()` is an unknown gate; an angle with parentheses (`Rx((pi/2))`, `Rx(2*(pi))`) goes through the original's general evaluator and keeps its text as the gate's label (`Rx((pi/2))`); an expression there that cannot be evaluated is an error. The angle's closing parenthesis is the first one followed by the control list, so `Rz(-pi/8) [] [range(0,3)]` splits correctly.
- Names the original's library owns as constants or functions (`pi sqrt2 exp sin cos sqrt norm one DEBUGLEVEL DIGITS SIMPLE`), used as gates, are unknown gates.
- `@` without `--vqe`: the circuit is expanded as a VQE circuit would be and refused when an `@` gate is left, which covers loops and macros (the original's counter simulates them the same way); a circuit that does not expand goes on to its normal error.
- Blocks: a macro body may hold `if`/`while`; a loop variable (`for i [2]:`) works inside an `if`/`while` body, as does a nested loop (one line number per iteration at every level); `endfor` inside an `if`/`while` body is an ordinary line (the block then needs its `end`, as in the original) (both dropped by ADR-066); a stray closer of another kind inside such a body is a body line that does nothing.
- Macro calls inside macros report argument errors on the line the nested call has (`call line + index`), as the original does; `BELL[C=,T=1]` and `BELL[=0]` are `Invalid assignment ... Expected NAME=VALUE`.
- `NOISE DAMP` together with a MATRIX gate on several qubits is `Error: NOISE DAMP cannot be combined with a MATRIX gate on several qubits` (its event lines differ from every other gate's in the original, and nothing tells which draws it makes). Allowed since ADR-067.
- Result: 0 of 2414 recorded cases reach the jar. Cases that changed were all of this session's own batteries; no case of the original corpus changed.

## ADR-047: jar fallback removed; Rust is the only CLI
Status: accepted (2026-12-10). The user decided to migrate every remaining CLI path to Rust and drop the Java build.
- `original.rs` (the jar fallback), the generated front door (`cli.rs`, `units/`) and the `clap` dependency are gone; `main` calls `native::run`.
- Interactive use: commands (and the VQE prompts) are read from stdin one line at a time and output is written after each command, so a terminal session works; the JLine "dumb terminal" warning is only printed when stdin is not a terminal. A `\r` before `\n` is dropped and bytes that are not UTF-8 are replaced, on stdin and in circuit files; circuit files end lines at `\r\n`, `\r` or `\n` like `Files.readAllLines`.
- Arguments follow the original: the last word that is not a flag is the file (a repeated `--vqe` is fine).
- Circuits of up to 24 qubits run (was 12); from 20 qubits on no step history is kept, as in the original. Above 24: `Error: The circuit uses N qubits; at most 24 are supported`.
- Non-ASCII text outside a comment (other than a gate name) is `Error: Line N holds non-ASCII text outside a comment ...`.
- `run <shots>` takes any positive count; `BREAK`/`CONTINUE` at top level are no-ops in shot runs.
- `recompile` on a file that no longer loads ends the session with that file's load error (exit 1), as the original's restart does.
- VQE: a MATRIX gate across several qubits, `@` in a gate that is not Rx/Ry/Rz/Ph/RPh, and a gate with no fixed matrix are errors (the original's VQE is broken for these, VQE_AUDIT.md).
- Checked: replay 2414/2414, cargo test, manual runs (terminal session through a pty, CRLF file, 22 and 31 qubits).

## ADR-048: web API dropped (D15)
Status: accepted (2026-12-10). The user decided to drop the Spring web API instead of porting it.
- `CLIQ.web` (`CliqWebApplication`, `CliqController`, its test), `application.properties`, the `spring-boot-starter-web` dependency and the `-web` jar are removed. Nothing else in the Java source used Spring web; the CLI jar still builds.

## ADR-049: Java retired; gaps the recorded cases missed
Status: accepted (2026-12-10). The user approved retiring the Java source and Maven build (the two hand-made `.backup` files and the other `*.backup`/`*.bak` files are kept, untracked).
- Removed from the tree: `src/`, `pom.xml`, `META-INF/`, `scratch/`; deleted the `target/` build output, stray `.class` files and `dependency-reduced-pom.xml`. `release/` now builds (`build.sh`/`build.bat`, needs Rust) or uses a prebuilt `bin/cliq`, and `setup.sh`/`setup.bat` install it; the old Java wrappers `release/cliq` and `release/cliq.bat` are gone.
- Reference for future checks: the jar can be rebuilt from commit `16bdaad` (see `rust/stat/jar_diff.py`, which compares it with the Rust build and can record the cases on which they agree).
- Running the release examples showed that the 2414 recorded cases never used several documented forms, which went to the jar before ADR-047 and failed after it. Compared against the jar on about 1,750 new programs (`sb-*`, `df-*` cases), ported:
  - the one-list gate form `NAME [targets]` (`H [0]`, `Ry(pi/4) [0]`): the gate with no controls; a parametric one keeps its name as written in its label (`Rx(pi/2)`), as in the original; `! [0]` is the original's `Invalid measurement syntax` load error;
  - spaces inside lists (`[0, 2]`, `[ 0 ]`, `range(0, 2)`), kept as written in labels;
  - `MEASURE []` (a step that measures nothing) and repeated qubits in `MEASURE`;
  - the gates `I`, `U` (diag(-1, 1)) and `V` (-I), the 2x2 matrices of the original's math library;
  - `for [n]:` with a count that is not an integer: the original's `Invalid iteration count 'x' in for loop at line N`; zero or a negative count runs the body never; above 99999 is an error;
  - `@` without `--vqe` in a circuit that does not expand (`Rx(@) [a]`): refused as the original's text-based counter does;
  - `DEFINE` with any value (`pi/4`, `range(4)`, quoted strings, names of other DEFINEs), quoted keys (`DEFINE "k" = v`), `NAME+n`/`NAME-n` and `NAME[i]` (`-1`, `end`, negative indexes) on `range(..)` values, with the original's warnings; DEFINEs apply to `NOISE` values (whose own rules, ADR-046, are unchanged); a `DEFINE` line its patterns do not take is an `Unrecognized syntax` warning.
- Where the jar misbehaves on these forms the earlier decisions apply unchanged: a name as a qubit (`H [a]`, `H [2[1]]`) is `Invalid qubit`, a repeated qubit in a gate is an error, unknown gates and bad angles are load errors, `SWAP` needs two targets, `! [..]` inside an `if`/`while` body is the load error (the jar fails at run time). Small display differences left: `Ph(pi) [0]` prints `-1.000` where the jar prints `-1.000-8.742e-08i`; a failing `NAME+n` warning is printed once where the jar sometimes prints it twice.
- A load failure with no message of its own now names the top-level line or block it stopped at.
- 779 of the new programs, where the jar and Rust agree and neither depends on random measurement or noise, are added to `app-cases` (`sb-*`, `df-*`): replay 3193/3193.

## ADR-050: fixes found while writing the walkthrough (the jar is wrong on these)
Status: accepted (2026-12-10). Asked for by the user after `docs/WALKTHROUGH.md` listed them as known gaps. Each was run against the reference jar rebuilt from `16bdaad`; where the jar misbehaves the same way, Rust now intentionally differs from it.
- `break` / `continue` work. Inside a `for` body (also from an `if` in it, or from a macro called in it) `break` leaves the innermost loop and `continue` skips to its next iteration; inside a `while` body they end the loop or start its next round (`While loop left by break.`). The jar warns `Unrecognized syntax` for them in a `for` body and drops them in `if`/`while` bodies, so they never did anything. A `for` is still unrolled: each op is tagged with its loop and iteration, and a `break` step jumps past the rest of them (the step counter shows the jump, and `backward` returns to the `break`). With a loop control in the circuit, `frun` does not fuse a loop's gates with the gates around it. Outside any loop nothing changed: at top level they are still the original's no-op step with `... statement outside of loop - ignoring`, in an `if` they are skipped, and in a macro called outside a loop they are the `Unrecognized syntax` warning. VQE circuits refuse them like any gate without a matrix. Cases `bc-*` (new) and the re-recorded `lc-for-*`, `lc-while-*`, `w-brk-*`.
- `! [0]` (the retired measurement form) names the line as written: `Invalid measurement syntax '! [0]' on line N. Use 'MEASURE [0]' instead.` The jar prints `'![0]]'` (it rebuilds the text with an extra bracket). The 54 cases with this error were re-recorded.
- `for i [n]:` (a variable and one whole number) counts `i = 0 .. n-1`, the same as `for [n]:` and `for i [range(n)]:`; `[0]` runs the body never and the 99999 limit applies. The jar ran the body once with `i = n`. A one-value list is still possible as `[n,]`. Cases `fv-*` (new); `cb-b-for-var-*` and the `df-v*-u11-*` cases (`for i [k]` with a DEFINE) re-recorded.
- A macro argument may be whole-number arithmetic: `BELL [i-1, i]`, `M [2-1]`, `BELL [b=N+1, a=0]`. Numbers only are evaluated first (the label shows `T[2]` where the jar shows the pasted text `T[4/2]`); with a name in it (a DEFINE) it is substituted in parentheses, so `X [a*2]` with `a = N-1` is `(N-1)*2`. The jar pastes the bare text, which gives `N-1*2`, and Rust refused anything but a name or a number. Checked against the jar with `jar_diff.py`: same gates wherever the jar's text pasting gives the same value. Cases `ma-*` (new).
- `ORACLE` input and output lists take what a gate's lists take, `range(..)` included (`ORACLE [range(0,3)] [3] [5]`), as the jar does; Rust refused them before. Where the jar goes wrong Rust gives an error instead: a list mixing numbers and a range (`[0,range(1,3)]`) or an empty/backward range (`[range(3,0)]`) is `Error: ORACLE on line N has an invalid qubit list [..]` (the jar silently builds nothing), and an output inside the input range is the existing `uses qubit q as both an input and the output` (the jar builds a gate that controls itself). Cases `or-*` (new), the agreeing ones checked with `jar_diff.py`.
- `NOISE MEAS_ERROR = p` is a readout error. A `MEASURE` collapses the qubit as before, then with chance p the reported result is the other value: `  [meas-error] Qubit [q] is v but was read as w (p=..)` and `Measured qubit [q] = w`; `if`/`while` see the reported value, the state keeps the true one. In `run <shots>` each qubit of the final readout is also misread with chance p. Draws come from the same seeded generator as the other noise (only when p > 0, so other noise is unchanged), so runs are repeatable. The jar printed the setting and ignored it. `noisy_shots_check.py` checks the rates; cases `me-*` (new) and `z-measerr-*` re-recorded.

## ADR-051: `draw` redrawn: the whole circuit, wrapped to a width, coloured on a terminal
Status: accepted (2026-12-10). Asked for by the user ("it needs a lot of improvement"). The drawing intentionally no longer matches the original's, which was misaligned (colour codes counted as width, multi-target gates drawn as one linked gate, `IF`/`END` tags on every wire) and only showed applied steps.
- New renderer in `app/src/native/draw.rs`. One column per drawn item, a gap row between wires for vertical links. Gates are `┤H├`, `┤Rx(π/4)├` (parameters as written), measurements `┤M├`, controls `●` linked by `│` (crossing other wires as `┼`) to a `⊕` (controlled X), `×` (SWAP) or a gate box; a MATRIX gate on several qubits is one box (`┤ ├` on its qubits, `│ │` on those it spans). `if`/`while` blocks, `break`/`continue` and unrolled `for` iterations are dashed markers (`┆`, `┊`) labelled in a ruler row above the wires, which also numbers every step; a column is widened where its label (`3 if [0] == 1`) would not fit before the next one.
- The whole circuit is drawn: steps not applied yet are on a dotted wire `┄` (and dimmed when coloured); a header says how many qubits and steps there are and how many are applied. This closes the "`draw` only shows applied steps" gap.
- Width: `draw <n>`, else `CLIQ_DRAW_WIDTH`, else `COLUMNS`, else the terminal's width (TIOCGWINSZ on Unix), else 100; at least 20. Columns are packed into segments that fit; later segments continue underneath with `«`/`»` markers and the qubit labels repeated. A column wider than the width gets a segment of its own. The header, legend and noise line wrap too. `draw` with an argument that is not a positive number prints `Usage: draw [width], ...`.
- Colour: one colour per gate family (H, Pauli, phase, rotations, custom), controls, NOT targets, swaps, measurements, blocks, loop markers and the noise line. On only when standard output is a terminal, unless `CLIQ_COLOR=always|never`; `NO_COLOR` (non-empty) and `TERM=dumb` turn it off. Only `draw` follows these; the rest of the CLI's output is coloured as before.
- The legend lists only the marks that appear; with noise set, a `Noise after every gate: ...` line follows it.
- `help` shows `draw [width]  - Draw the whole circuit, wrapped to the width.`
- Re-recorded: the 599 cases that draw a circuit and the 15 that only print `help` (replays run without a terminal, so their drawings are plain). New cases `dr-*` cover colour on/off (`CLIQ_COLOR`, `NO_COLOR`), the width sources and their order, a bad argument, wrapping, blocks, loops, a multi-qubit matrix, noise and a 12-qubit circuit. Replay 3279/3279; unit tests in `draw.rs` check wrapping, colour (stripping escapes gives the plain picture), dotted pending steps, links, boxes, labels and the colour rules.

## ADR-052: VQE runs that end without a result exit with code 1
Status: accepted (2026-12-10). Asked for by the user after `docs/VQE_AUDIT.md` (issue 9).
- `cliq <file> --vqe` now exits 1 whenever it stops without computing and saving a result: input that ends before the last prompt (`VQE command failed: No line found`), an iteration or shot count that is not a number or out of range, a Hamiltonian error (`VQE execution error: ...`, including more than 24 qubits), and a results file that cannot be written (`Could not save results to ...`, after the results are printed). A run that saves its JSON still exits 0. Load-time errors and a missing `@` already exited 1.
- This changes ADR-016, which kept the original's exit code 0 on these paths. Output text is unchanged; only the exit code differs, so a script can tell success from failure.
- Re-recorded: the 24 cases on these paths (`ob-vqe-empty`, `ob-vqe-noidx*`, `vq-bad*`, `vq-eof*`, `vq-hdr*`, `vq-vqe-first`), status only.

## ADR-053: no `BLAS/SIMD Optimization: ENABLED` banner
Status: accepted (2026-12-10). Asked for by the user after `docs/VQE_AUDIT.md` (issue 10).
- Every run used to start with `BLAS Optimization: ENABLED` and `SIMD Optimization: ENABLED` (interactive shell, VQE mode, load-time errors). The Rust build uses neither BLAS nor explicit SIMD, so the lines were false; they were kept only because the Java shell printed them (ADR-016). They are removed, not replaced: anything machine-specific (threads, CPU features) would make the recorded output differ between machines.
- Re-recorded: the 3199 cases whose stdout began with the two lines (only those lines removed); their entries in `rust-anything.cases.json` are dropped, as `rust/stat/rerecord.sh` does. The walkthrough transcripts lose the same two lines.

## ADR-054: delete the `rust/validation-rs` crate
Status: accepted (2026-12-10). Asked for by the user after `docs/VQE_AUDIT.md` (issue 15).
- `rust/validation-rs` was the pilot port of `CLIQ/VQE/Validation` (wave 0): a JNI library for the Java app, exporting `makeVQECompatible` and `isVQECompatibleGate`. The CLI never linked it, no build script or CI used it, and the Java it served is retired (ADR-047 to ADR-049). Its gate check also accepted any name containing `r`, copied from the Java.
- Deleted with its recorded cases and Java shims. VQE checks in the CLI live in `app/src/native/vqe.rs`. `audit.jsonl` keeps its history; `MAP.md` and `PORT_MAP.md` mark the unit as deleted. The crate is in git history (before this ADR) if it is ever needed.


## ADR-055: f64 statevector amplitudes
Status: accepted (2026-12-11). Asked for by the user; the separate change ADR-004 left for after the port.
- `C` (the amplitude type in `app/src/native.rs`) has f64 parts instead of the Java `Complex`'s f32. Gate matrices (`H`, `T`, `Rx/Ry/Rz`, `PH`, `RPH`), `MATRIX:` entries and the normalize scale are built in f64 too. VQE (`native/vqe.rs`) already ran in f64 and only lost the extra conversion. Rounding error per gate drops from ~6e-8 to ~1e-16; a 3-qubit QFT, a GHZ state and Rx/Ry/Rz rotations (and 1000 chained small rotations) now match the exact values to 1e-12 (unit tests `qft_matches_the_dft`, `ghz_state_is_exact`, `rotations_are_exact`).
- `Complex.toString` printed `i` only when the imaginary part was exactly ±1, so the same state showed as `i` or `1.000i` depending on rounding. It now snaps to ±1 within the existing 0.5e-8 epsilon, as it already did to 0.
- Unchanged on purpose: `NOISE` values are still read through f32 (`NOISE DEP = 0.3` still echoes `0.30000001192092896`, `e` still `2.7182817459106445`), and angle `pi` is still the original's 3.14159265 (`JAVA_PI`). Neither is an amplitude, and changing them would change every noise and angle echo; they can be a later decision.
- Re-recorded with `rust/stat/rerecord.sh` (digests kept): 19 of 3279 cases, all because the printed value is now the exact one:
  - `me-1`, `me-3`, `me2-1`, `me2-3`, `me2-19`: unnormalized `MATRIX:` gates with entries `pi`, `2*pi` or `exp(1)`; `P` is now right in its last digit (`9.869605` -> `9.869604`, pi^2 = 9.8696044; `78.956841` -> `78.956835`, 8 pi^2 = 78.9568352).
  - `me2-17`, `me2-22`: entries `2^3` and `2*3` after `H`; `P = 127.999992` -> `128.000000` and `71.999992` -> `72.000000`, the exact values.
  - `x-m-comb-*`: `P = 0.289062` -> `0.289063`; the exact value is 0.2890625 and Java's `%.6f` rounds half up.
  - `me2-8`, `sb-cfor-4-*`, `sb-cforv-4-*`, `sb-cmacro-4-*`, `z-swap-*`: `1.000i` / `-1.000i` -> `i` / `-i` (an imaginary part of 1 off by one f32 ulp). `z-damp-rr`, which f64 alone would have flipped from `i` to `1.000i`, is unchanged thanks to the snap.
- Replay 3279/3279.

## ADR-056: OpenQASM 2/3 import and export, `--json`, and the standard gates
Status: accepted (2026-12-11). Asked for by the user (items 1 and 2 of the plan after ADR-055).
- **Gates** (`app/src/native/gates.rs`): `Sdg`, `Tdg`, `SX`, `SXdg`, `P`/`U1(l)`, `U2(p,l)`, `U3`/`U(t,p,l)`, and the two-qubit `ISWAP`, `RXX`, `RYY`, `RZZ(t)` (exactly two targets, applied as a 4x4 like a `MATRIX:` gate; all four are symmetric in their qubits, so the target order does not matter). Matrices are Qiskit's, global phase included; the unit test `matrices_match_qiskit` compares them, and `H X Y Z S T Rx Ry Rz RPh`, with matrices printed by `experiments/qasm_gate_reference.py` (Qiskit 2.3.0). Controlled forms need no new names: CLIQ's control list does it (`X [0,1] [2]` is `ccx`, `P(l) [0] [1]` is `cp`).
- The new names are case-insensitive and come after `MATRIX:` names, so a user's `MATRIX: SX` still wins. Names the original reports as unknown gates in recorded cases (`CX`, `CZ`, `P` without an angle, `U` without angles) are unchanged: `U` alone is still the original's fixed `diag(-1, 1)`, and `U(..)` with three angles is the new gate.
- The new gates read `pi` as `f64::consts::PI` and take any expression `std_angle` accepts (numbers, `pi`, `+ - * /`, brackets, `sqrt sin cos exp`). The old rotations keep the original's 9-digit `JAVA_PI` (ADR-055), so `Rx(pi)` and `U3(pi,-pi/2,pi/2)` differ by ~4e-9. Import writes every angle as a decimal (the shortest that reads back exactly), so imported circuits never meet `JAVA_PI`.
- **Import** (`app/src/native/qasm.rs`) turns OpenQASM into CLIQ text, which the ordinary parser reads: one path for the session, `draw`, `--json` and export. Registers are flattened in declaration order; a declared but untouched last qubit gets an `I` so the qubit count matches. Supported: `qelib1.inc`/`stdgates.inc` gates (plus `iswap`, `ryy`, `rzx`, `ecr`, `dcx`, `rccx`, `rc3x`), `gate` definitions, `ctrl`/`negctrl`/`inv`/`pow(int)` modifiers, `gphase`, broadcast over registers, `measure`, `if`/`else`/`while` on bits, `barrier` (ignored). Anything else is an error naming the line and the construct.
- Conditions: a CLIQ condition reads a qubit's last outcome, OpenQASM reads a bit. A bit holding the outcome of qubit q maps to `[q]`; a bit never written is the constant 0; a bit whose qubit has since been measured into another bit (or set inside a block in a way that cannot be followed) is an error rather than a wrong answer. `else` becomes a second `if` on the negated condition, refused when the `if` body measures the condition's own bits.
- **Export** writes OpenQASM 3.0 (`--to-qasm`) or 2.0 (`--to-qasm2`) from the parsed circuit, so loops, macros and `DEFINE` arrive unrolled. Each op keeps its angles (new `Op.params`), so `Rx`, `P`, `U3`... are written by name; other one-qubit gates (`MATRIX:` 2x2, the original `U`/`V`) go out as `U(t,p,l)` plus a phase. 3.0 uses `ctrl(k) @` for any control count; 2.0 has the `qelib1.inc` controlled forms only (`cu` for one control of anything, `ccx`/`c3x`/`c4x`/`c3sqrtx`) and gives each measured qubit its own one-bit register when the circuit has an `if`. Gates outside the include files are written with a definition; import recognises exactly those definitions and keeps the CLIQ gate, so QASM -> CLIQ -> QASM is stable (unit test `round_trips_keep_the_state`). Not exportable, with an error: multi-qubit `MATRIX:` gates, `@` parameters, `break`/`continue`; `NOISE` is dropped with a warning. Since ADR-067 a circuit imported from OpenQASM keeps the registers it had.
- **`--json`** (`app/src/native/tools.rs`) runs the circuit once (statevector, probabilities, measured outcomes), and with `--shots N` samples like `run <shots>` (`shot_counts`, split out of `run_shots` without changing it). `--seed` seeds both; `--qiskit-order` reverses bitstrings and permutes the state vector to Qiskit's little-endian order.
- The new options are handled only when one of them (or a `.qasm` file) is on the command line, so every existing invocation, including the usage text and the "any other word is the file" rule, is unchanged. Replay 3279/3279 with no re-recording.
- Cross-check: `experiments/qasm_qiskit_check.py` (needs Qiskit) runs 200 random circuits over Qiskit's standard gates through `qasm2.dumps` and `qasm3.dumps`, compares CLIQ's state with Qiskit's (OpenQASM 2 exactly, 3 up to a global phase because Qiskit's 3.0 export drops the phase of some definitions, such as `sxdg`), and loads CLIQ's `--to-qasm2` back into Qiskit. Largest difference 1.3e-15.

## ADR-057: measurement tools: `--expect`, `expect`, marginals, bit order and one seed
Status: accepted (2026-12-11). Asked for by the user (item 3 of the plan after ADR-056).
- **Observables** (`app/src/native/observe.rs`): a Pauli sum written as a VQE Hamiltonian is (`Z0 Z1 + 0.5*X0`, parsed by `vqe::parse_hamiltonian`, so the two syntaxes cannot drift), plus compact strings with one letter per qubit (`ZZ`, `0.5 XIZ`), which must have exactly as many letters as the circuit has qubits. A lone `I` and identity-only sums are constants. Values are exact `<psi|P|psi>` from the state vector, term by term; unit tests check Bell, GHZ-with-phase (`Y` phases), `Ry`/`Rx` rotations, qubit order and errors to 1e-14.
- **CLI** (`tools.rs`): `--expect OBS` (repeatable) prints `<OBS> = value` and, for several terms, each term; with `--json` the values go into `expectations` (`observable`, `value`, `terms[{pauli, coeff, value}]`) instead. `--json` now always has `marginals` (`[P(0), P(1)]` per qubit) and with `--shots` also `marginal_counts`; `--qubits LIST` adds `subset` (distribution and counts over those qubits, first listed qubit leftmost); `--memory` lists every shot's bitstring (`shot_samples`, split out of `shot_counts` without changing it).
- **Bit order:** `--bit-order q0-left|q0-right` (`--qiskit-order` stays as an alias of `q0-right`; the JSON value stays `"qiskit"`). It orders the state vector, bitstrings, subsets and memory, and also how compact Pauli strings are read: in `q0-right` the rightmost letter is qubit 0, as in Qiskit's `SparsePauliOp`. Indexed factors (`Z0`) are the same in both orders. Per-qubit lists (`marginals`, `marginal_counts`) are indexed by qubit number in both.
- **Seed:** with `--json`/`--expect`, one seed now drives every generator: measurements (`Rng(seed|1)`, as before), the noise generator and the shared `java.util.Random` (both `JavaRandom::new(seed)`; they were always 42, so `--seed` did not change counts of noiseless circuits without measurements below 1000 shots), and the noisy-shot sampler (`splitmix(seed)|1`; it was the fixed `NOISY_SHOTS_SEED`). Without `--seed` the seed is `CLIQ_SEED`, or else a fresh value below 2^48; the JSON `seed` is always that number (it was `null`), so any run can be repeated. The interactive prompt keeps its generators exactly as before (`Session.shot_seed = NOISY_SHOTS_SEED`), so its recorded output does not change.
- **Prompt:** new `expect <observable>` command on the current state; the argument is taken from the line as typed (commands are lower-cased, Pauli letters are not). `help` lists it: the 15 recorded cases that run `help` were re-recorded (one added line each). New cases `obs-expect-prompt`, `obs-expect-cli`, `obs-json-measure`, `obs-expect-errors`. Replay 3283/3283.
- Cross-check: `experiments/expect_qiskit_check.py` compares `--expect` (compact Qiskit-order and indexed forms), `marginals` and two-qubit `subset` with Qiskit's `Statevector.expectation_value` and `probabilities` on 200 random circuits; largest difference 2.4e-15. CLI tests in `app/tests/measurement.rs`.

## ADR-058: faster simulation: kernels, threads, SIMD, gate fusion, and `--density`
Status: accepted (2026-12-12). Roadmap item "faster simulation"; the plan and the survey of qsim, Qulacs, Qiskit Aer and QuEST it follows are in `PERF_PLAN.md`.
- **Kernels** (`app/src/native/kernels.rs`): every gate loop moved out of `State`. A kernel inserts the gate's target and control bits into a counter instead of testing all 2^n indices, so a controlled gate only visits the amplitudes its controls allow; a diagonal gate skips the half it multiplies by 1; `X` swaps; inner loops run over contiguous runs. The arithmetic per amplitude is unchanged (`C::mul` then `C::add`, no FMA), so the gate-by-gate path is bit-for-bit what it was. `present` is still kept exactly (only amplitude damping reads it).
- **Threads** (`par.rs`): the kernels cut their runs into tasks on one `rayon` pool (the crate's first dependency) from 2^17 amplitudes up. `CLIQ_THREADS` sets the pool size (it already set VQE's workers); the default is the number of logical CPUs. Each amplitude is computed the same way on any thread, so results do not depend on the thread count. Without fusion a gate is one pass over memory and the speed-up stops at about two threads (memory bandwidth); fusion is what lets more cores help.
- **Fusion** (`fusion.rs`): neighbouring gates are multiplied into dense blocks of up to 4 qubits (5 when the kernels run on several threads and the state is past 20 qubits; `CLIQ_FUSION` overrides, 0 or 1 turns it off). Open blocks act on disjoint qubits; a gate merges the blocks it touches while the union fits, else they are applied first (qsim's greedy rule, without lookahead). Diagonal blocks are applied as one multiply per amplitude. Used by `frun` from 12 qubits and by the one-shot `--json`/`--expect`/Python run from 14, only for circuits without noise, `if`/`while` or `break`/`continue`; measurements flush the blocks and run as before. The gate-by-gate run and fused run differ by rounding, about 1e-17 on the benchmark circuits (unit test `fusion_matches_gate_by_gate`: random circuits with controls, several targets, SWAPs and a custom two-qubit matrix, block sizes 2 to 5, 1e-12).
- **SIMD**: `std::simd` is still nightly-only, so the dense block kernel has an AVX2+FMA build (`std::arch` intrinsics, four rows per register) chosen at run time with `is_x86_feature_detected!`; other CPUs (and `CLIQ_NO_SIMD=1`) use the plain loop, which LLVM vectorises where it can. ADR-053's point stands: nothing machine-specific is printed.
- **`frun` history**: below 20 qubits `frun` copied the whole state after every step so that `backward` could undo it (700 copies of 1 MB for the 16-qubit random circuit, most of its time). A fused `frun` now records only the state and generators it started from; the first `forward`, `backward` or second `frun` that needs the history replays the steps one by one, exactly as before, so every printed line is unchanged (checked against 2.2.0 on a 14-qubit circuit with a measurement, `frun` then `b`, `state`, `frun`, `f`).
- **`--density`** (`density.rs`, with `--json` or `--expect`): the density matrix of n qubits as a 2n-qubit state (`rho[(row << n) | col]`, as QuEST stores it), so a gate is U on the row qubit and conj(U) on the column qubit, and each noise channel is a 4x4 superoperator on the pair; all of them go through the fusion and kernels above. Channels are the exact averages of the trajectory noise, per target after every gate in the same order: fidelity and depolarizing (random Pauli), phase flip, bit flip; amplitude damping is the standard channel with gamma = p, because the trajectory rule (move all of |1> to |0> with chance p, then renormalize) is not linear (since ADR-067 the trajectories sample that same channel, and both put the noise on the controls too). Mid-circuit measurements dephase; `if`/`while` are refused; the readout error acts on the final probabilities (`readout_probabilities`, and the shots are drawn from it). Up to 13 qubits (1 GiB). JSON: `mode: "density"`, `density_matrix` (rows), `probabilities`, `trace`, `purity`, `marginals`, and `expectations` (`Tr(rho P)`), `subset`, `shots` as for the state vector. Checked against analytic values (unit tests) and against 400,000 noisy trajectory shots (all |z| < 2).
- Replay 3283/3283 with no re-recording.

## ADR-059: VQE extras: L-BFGS, COBYLA and SPSA, UCCSD and QAOA circuits, OpenFermion import
Status: accepted (2026-12-12). Roadmap item "VQE extras". Reference points: Qiskit (COBYLA's `maxiter` counts function evaluations; SPSA's gain sequences `a/(k+1+A)^0.602`, `c/(k+1)^0.101` and its calibration of `a` from sampled gradients; QAOAAnsatz is `H` on every qubit, then `exp(-i gamma H_C)` and `exp(-i beta sum X)`), PennyLane (QAOA cost terms as CNOT-RZ-CNOT, one parameter per spin-conserving single or double excitation) and OpenFermion (spin orbitals numbered `2p` up, `2p+1` down; `str(QubitOperator)` as the exchange format). The default run is untouched: replay 3283/3283 before and after, with no re-recording.
- **Tied knobs** (`@name`, `vqe.rs`): in a VQE circuit `@` may be followed by a name (`Rz(2*@g0)`), and every gate using the same name shares one knob. Plain `@` is still one knob per gate, so every old circuit means what it did. The adjoint gradient already summed over gates (`g[k] +=`), so tied knobs needed no new differentiation code. A named knob's expression is tested for being linear and then differentiated exactly (the central difference of `-2.5*@` is off by ~1e-11; plain `@` keeps it because recorded runs depend on it). This is what lets QAOA layers and UCCSD excitations be ordinary CLIQ files.
- **Optimisers** (`optim.rs`, `--optimizer bfgs|lbfgs|cobyla|spsa`, default `bfgs`): all run from the same 8 seeded starts on the same worker threads, so the thread count never changes a result. L-BFGS is the two-loop recursion with 10 pairs and Armijo backtracking, using the adjoint gradient. COBYLA is Powell's method without constraints: a simplex carries a linear model, each step minimises it on a trust region (radius 1 down to 1e-8, halved when a step gives under a tenth of the predicted drop), with geometry steps that replace a vertex too far from the base or too close to the facet of the others; one iteration is one energy evaluation, as in SciPy and Qiskit. SPSA uses Qiskit's gain sequences and `a` calibration with `c = 0.1`, two probes along a random +-1 direction per iteration, and returns the best iterate; each start has its own seed taken from the run's generator after the starts, so `CLIQ_SEED` changes it. SPSA is not exact (about 1e-5 on H2): use it to see the algorithm, not for last digits. `--init zero` makes the first start all zeros (Hartree-Fock for the UCCSD circuit). The results JSON gets `optimizer` and `initial_point` only when one of the new options is used.
- **COBYLA's limits:** on the Rosenbrock valley it reaches 6e-5 in 20000 evaluations where SciPy's reaches 1e-7. Smooth VQE landscapes and every test problem converge to 1e-9.
- **UCCSD** (`cliq ansatz uccsd --electrons E --qubits N`, `chem.rs`): Hartree-Fock `X` gates, then `exp(t_k (T_k - T_k^+))` for each spin-conserving excitation, singles first, one knob per excitation, a first-order Trotter product in that order. `a_p` is Jordan-Wigner (`Z..Z (X -+ iY)/2`, a small Pauli algebra in `chem.rs`); a single excitation gives 2 commuting Pauli strings and a double 8, each as basis change, CNOT ladder, `Rz` and the reverse. Not singlet-adapted and not generalised, so H2 has 3 knobs and the 12-qubit LiH 92.
- **QAOA** (`cliq ansatz qaoa (--maxcut EDGES | --ising H) [--layers P]`): `H` on every qubit, per layer one `Rz(2 w @g<l>)` per Z term (CNOT ladder for longer terms) and `Rx(2*@b<l>)` on every qubit. `cliq hamiltonian --maxcut EDGES` writes the energy `sum w/2 Z_i Z_j - sum w/2`, whose lowest value is minus the largest cut. Edges: `0-1,1-2:2.5`.
- **OpenFermion import:** `cliq hamiltonian --openfermion FILE` and, at the VQE Hamiltonian prompt, `@FILE` (OpenFermion's `str(op)` text, or a Hamiltonian written the CLIQ way). Complex coefficients are accepted only when the imaginary part is below 1e-9 (OpenFermion prints `(0.17+0j)`); anything else is an error that says so. Pickled `.data` files are not read.
- **Checks against other tools** (`experiments/vqe_extras_reference.py`, fixtures in `app/tests/fixtures`, so CI needs no Python): UCCSD energies at random angles for H2 (STO-3G, 0.74 A), LiH with a 2-electron 3-orbital active space (6 qubits) and the full 12-qubit LiH (1.6 A) are computed with OpenFermion + SciPy (`expm` of the fermionic generator) and with Qiskit (`PauliEvolutionGate` + `Statevector`), which agree to 1e-10, and CLIQ matches them to 1e-10 (`uccsd_energies_match_openfermion_and_qiskit`). QAOA energies for five MaxCut graphs (single edge, triangle, 5-cycle, weighted K4, an 8-edge graph on 6 nodes) at p = 1, 2 match Qiskit's `QAOAAnsatz` to 1e-10, and the best energy per p comes from 60 BFGS restarts. UCCSD reaches FCI of the electron sector with BFGS, L-BFGS and COBYLA to 1e-8 and with SPSA to 1e-5 on H2, and with the first three on the LiH active space; the 12-qubit LiH with L-BFGS stops at 1.07e-5 Ha above FCI, in 80 s on 20 cores; that is most likely the UCCSD ansatz's own error (a first-order Trotter product of singles and doubles is not exact for 4 electrons), but I did not check it further, for example by adding more excitations or a second Trotter step.
- **Tests:** `optim.rs` (each optimiser on a quadratic, Rosenbrock, Himmelblau, a 1-D cosine, budgets, seeds), `vqe_extras_tests.rs` (tied knobs, tied gradients against central differences to 1e-7 or better, thread-count independence and seed determinism for all four optimisers, UCCSD and QAOA against the fixtures, MaxCut ground energy equal to minus the brute-force cut, excitation counts from an independent script, the importer and its errors), `tests/vqe_extras.rs` (the same through the CLI, JSON fields, repeatability, `CLIQ_THREADS`), and 21 replay cases `ve-*` in `app-cases`.

## ADR-060: stabilizer and MPS backends: `--backend stabilizer|mps`
Status: accepted (2026-12-12). Roadmap item "stabilizer and MPS backends". Reference points: Aaronson and Gottesman's CHP (quant-ph/0406196), Stim (Gidney 2021: tableau plus a reference sample for shots), Qiskit Aer's `stabilizer` and `matrix_product_state` methods, TeNPy/ITensor (mixed canonical form, discarded weight as the error measure). The default run is untouched: replay 3304/3304 before, 3323/3323 after (the 19 new cases are `bk-*`), no re-recording.
- **Opt-in only.** `--backend statevector|stabilizer|mps` (default `statevector`) with `--json` or `--expect`; `--bond-dim N` (default 1024) and `--cutoff X` (default 1e-16) for `mps`. Only these runs lift the limits of the circuit reader: up to 100000 qubits and qubit numbers of 6 digits (a `WIDE` flag set by `tools.rs`; every other path still says "at most 24" and reads 3 digits). `NOISE`, `--density` and `--qubits` are refused with a message; `--no-state`, `--shots`, `--memory`, `--seed`, `--bit-order`, `--expect`, OpenQASM import and `if`/`while`/`break` blocks work (`backend.rs` runs ops on a backend as `run_plain` does on the state vector).
- **Stabilizer** (`stabilizer.rs`): bit-packed tableau with `2n+1` rows. Gates are not matched by name: a one- or two-qubit gate (its matrix, with one control as a controlled matrix) is a Clifford when `U P U^dagger` is a signed Pauli for `X_i` and `Z_i` (tolerance 5e-8, so `Rx(pi)` with the original's 9-digit pi still counts), and its steps come from a breadth-first search over the 24 / 11520 Cliffords (up to phase) built once on demand. Everything else (T, `Rz(0.3)`, two controls, a controlled SWAP, a MATRIX gate on 3+ qubits) is an error naming the line and pointing at `--backend mps`. Measurement is CHP's (`O(n^2/64)` per qubit); a Pauli expectation is 0 or +-1 from the commutation with the stabilizers and the destabilizers. Shots of a circuit with no measurement or block: one reference sample (all qubits measured on a copy), then per shot a random XOR of a basis of the stabilizers' X parts, which is exactly uniform on the support, so 1000 shots of a 2000-qubit state cost about what one measurement does; otherwise every shot runs the circuit. JSON: `mode`, `stabilizers` (signed Pauli strings), `marginals`, `measured`, `counts`, `marginal_counts`, `memory`.
- **MPS** (`mps.rs`): tensors `A[l][p][r]` in mixed canonical form around a moving center, so SVD values at a cut are the true Schmidt coefficients. A gate on `m` qubits (controls included, at most 8) moves them next to each other with adjacent swaps, contracts the block, applies the `2^m` matrix, splits with SVDs truncated to `--bond-dim` and `--cutoff`, and swaps back. The SVD is one-sided Jacobi, written here (no new dependency, so `python/Cargo.lock` is unchanged). Truncation keeps the norm: kept values are rescaled to the norm before the cut, and the discarded relative weight of every cut is summed into `truncation_error`; `fidelity_estimate` is the product of `1 - weight` (TeNPy's). Measurements project at the site and renormalise, drawing from the same generator the same way as the state vector (same seed, same outcomes: tested); shots are perfect sampling from the right-canonical chain, `O(n chi^2)` each; Pauli expectations are transfer-matrix contractions, `O(n chi^3)`. JSON: `bond_dimensions`, `max_bond`, `truncation_error`, `fidelity_estimate`, and for 20 qubits or fewer `statevector` and `probabilities`.
- **A bug the tests found:** the Jacobi rotation took the modulus of a complex dot product as `sqrt(re^2 + im^2)`, which underflows for the 1e-17 noise columns a rank-deficient block has, so the rotation's phase had modulus != 1 and the state lost norm (1.00001 after one Toffoli on a near-product state). `f64::hypot` and a skip below 1e-250 fix it; unit test `svd_survives_noise_columns` has the matrix.
- **Limits:** the MPS backend is as good as the entanglement it meets (a random deep circuit hits `--bond-dim` at once; `truncation_error` says so); Jacobi SVD costs `O(chi^3)` per sweep, so bond dimensions past about 100 are slow; no noise for either backend (Pauli noise on the tableau and noisy trajectories on the MPS would be next); the interactive prompt, `draw`, `frun` and the Python API stay on the state vector.
- **Tests:** `backend_tests.rs` (17): stabilizer against the state vector on 150 random Clifford circuits (final state up to global phase from the tableau, 6 random Pauli expectations each), shot distributions (20,000 shots, 6 sigma, impossible outcomes never drawn), measurement collapse, non-Clifford errors, the original's `Rx/Ry/Rz` with 9-digit pi; MPS against the state vector without truncation (80 random circuits with T, rotations, distant controls, Toffoli, SWAP: 1e-10 on every amplitude), expectations and marginals, measurements with the same seed (same outcomes, same state), convergence as bond dimension grows on brickwork circuits (infidelity non-increasing, reported error within 3x/20x of the real one, exact at bond 32), a cutoff sweep, sampling, a 1200-qubit GHZ on both, repeatability, feedback blocks, SVD reconstruction/orthonormality. `tests/backends.rs` (10) through the CLI: 2000-qubit GHZ, generators, errors naming the line, bond limit and reported truncation, seeds, OpenQASM 40 qubits in both, option errors, the unchanged 24-qubit limit, bit order and expectations equal across the three backends. Replay cases `bk-*` (19) print only platform-independent text; MPS lines that carry floats are wildcards.
- **Cross-check** (`experiments/backend_qiskit_check.py`; needs Qiskit, Aer optional, Stim optional and skipped when absent; it was not installed on the machine this was written on): 100 random Clifford circuits, expectation values equal `Statevector.expectation_value` and `StabilizerState.expectation_value` to 9e-16, every printed generator has expectation +1 in Qiskit's state, shot counts follow Qiskit's probabilities; 100 random general circuits, MPS amplitudes equal Qiskit's to 1.6e-14 with global phase; at bond limit 2 on 10-qubit brickwork circuits the mean infidelity is 0.1059 for CLIQ and 0.1062 for Aer's MPS method, CLIQ's reported truncation error 0.116.
- **Benchmarks** (`benchmarks/backends.py`, `benchmarks/BACKENDS.md`): a 2000-qubit GHZ state with 1000 shots takes 0.18 s and 5000 qubits 2.2 s; at 1000 qubits Aer's stabilizer method takes 73 s against CLIQ's 38 ms (it measures every shot separately), and on random Clifford circuits of 500 qubits and 15000 gates CLIQ takes 0.12 s against Aer's 1.0 s. On low-entanglement circuits Aer's compiled MPS is about twice as fast as CLIQ's (100 qubits, bond 16: 131 ms against 277 ms including CLIQ's process start); CLIQ's truncation error there is 0.22. Numbers are whole-process CLIQ time against Aer's `run()` only.

## ADR-061: the docs are tested, and `--help` lists everything
Status: accepted (2026-12-12). A polish pass before the hardware-backend step. No change to any recorded case (replay 3323/3323 before and after).
- **Docs tests** (`app/tests/docs.rs`, 8 tests, run by `cargo test` on Linux, macOS and Windows): every ```` ```cliq ```` block in `README.md`, `docs/WALKTHROUGH.md` and `book/*.md` runs (`--json --no-state`; `@` knobs are replaced by a value; a block can say how it runs with words after the tag: `stabilizer`, `mps`, `density`, `noexec`); every example file in `docs/examples`, `book/examples`, `test` and `release` runs, and each file in `docs/examples/errors` errors or warns; every relative link and heading anchor in the docs resolves (GitHub's slug rules); the options in `--help`, the README's table and the Walkthrough are the same set; the numbers the docs state (recorded cases, exercises, version in `Cargo.toml`, `python/Cargo.toml`, `CITATION.cff` and `CHANGELOG.md`) equal the code's; the Walkthrough's table of contents matches its chapters. `python/tests/test_readme.py` runs the Python examples in the two READMEs.
- **`--help`** now lists `--optimizer` and `--init`, the other commands (`check`, `ansatz`, `hamiltonian`, `lsp`) and the environment variables. The bare `cliq` usage line stays as it was: 12 recorded cases pin it.
- **Findings from writing them:** the cheat sheet in the Walkthrough used a loop variable outside its loop and mixed `NOISE DAMP` with a multi-qubit `MATRIX` (both fixed by splitting the block); the README said 3,279 cases where 3,323 are recorded; the Python README said the package was on PyPI. Known quirk, not changed: an angle such as `2*0.5` is refused while `2*pi` and `2*(0.5)` are fine.
- **Moved to `docs/history/`** with a note at the top: the Java-era deployment guide (the web API is gone), the January 2026 Java code review, and the two migration-plan files.

## ADR-062: one-shot runs report the lines they skip
Status: accepted (2026-12-12). Found by `tests/combos.rs`. A line CLIQ cannot read (`H 0`, `CNOT 0 1`) is skipped with `Warning: Unrecognized syntax on line N: ...` on stderr. The prompt and `--vqe` printed it, but the one-shot paths (`--json`, `--expect`, `--density`, `--backend`, `--to-qasm`) parsed the file without printing it, so a circuit of old-style lines gave an empty state with exit 0 and no hint. They now write the same text to stderr, before any output, and the exit status stays 0 (a skipped line is a warning, as in the prompt). Replay 3323/3323 before and after. The Python API already returned these as `Result.warnings`.
- **Tests** (`app/tests/combos.rs`, 10): the warning in every one-shot mode; a 16-qubit circuit gives the same expectation values and marginals with `CLIQ_THREADS`, `CLIQ_FUSION` and `CLIQ_NO_SIMD` varied; every deterministic example in `docs/examples`, `book/examples` and `test` gives the same marginals after `--to-qasm` / `--to-qasm2` and a re-read; compact Pauli strings flip with `--bit-order` on the state vector, density, MPS and stabilizer runs; the same seed repeats and another differs on all three backends; `--density` equals the average of 4000 sampled noisy shots; empty, comment-only and CRLF files; nonsensical option mixes are refused with a reason; an OpenQASM GHZ circuit on every simulator.

## ADR-063: real hardware: IBM Quantum, IonQ and Amazon Braket over REST, through `curl`

**Context.** The roadmap's last step: run a circuit on a real quantum computer, from the CLI,
without a new dependency and without any way to spend money by accident.

**Decisions.**
- *HTTP through `curl`.* The binary has one dependency (rayon) and no TLS stack. Windows 10+, macOS
  and Linux ship `curl`; it also signs AWS requests (`--aws-sigv4`), so Braket needs no SDK. Each
  request is written to curl's stdin as a config file, so credentials never appear in the process
  list and the body needs no temporary file. GETs retry (3 times, backing off); a submit is sent
  exactly once, because repeating it could bill a job twice.
- *Providers.* IBM: IAM token from the API key, then `POST /api/v1/jobs` with a `sampler` PUB whose
  circuit is OpenQASM 3 on physical qubits (`$n`) in the device's native gates (IBM requires ISA
  circuits). IonQ: `POST /v0.4/jobs`, `ionq.qasm3.v1`; results are probabilities (qubit 0 is the low
  bit), turned into counts by the largest-remainder rule and labelled as derived. Braket: a signed
  `POST /quantum-task` with a `braket.ir.openqasm.program`; the result is `results.json` in the
  user's S3 bucket, read with a signed GET; Braket compiles for the device, so the logical circuit is
  sent.
- *Translation.* `classify` (the OpenQASM exporter's classifier) lowers every gate to one-qubit
  matrices and CNOTs: controlled gates by the A-B-C construction and a square-root recursion,
  Toffoli with six CNOTs, SWAP, RXX/RYY/RZZ and iSWAP by identities. One-qubit runs are merged and
  written as named gates or, for IBM, as `rz`/`sx`/`x`. IBM placement looks for an exact subgraph fit
  of the interaction graph on the coupling map and otherwise places greedily and routes with SWAPs;
  `--layout` overrides. Every step is tested against CLIQ's own simulator on 22 circuits (up to a
  global phase), including routing on a line.
- *Safety.* A real submission shows the estimate and asks `[y/N]`; without a terminal it refuses
  unless `--yes`. `--dry-run` never touches the network. Credentials come from the environment or an
  owner-only `credentials.json` in the settings folder, are shown only as `****1234`, and are removed
  from every error message. IonQ's free simulator is the one device sent without asking.
- *Estimates* are labelled as such everywhere: list prices (December 2026) and rules of thumb for
  time, replaced by IonQ's own estimate endpoint with `--online`. IBM has no price API: pay-as-you-go
  seconds times $1.60. Queue waits are only known online.
- *Not supported yet:* IF/WHILE (classical feedback), measuring a qubit twice, ECR-only devices,
  `NOISE` (a warning says it is not sent), `--expect` on hardware.

**Verification.** 44 unit tests (translation, placement, payloads, bit order) and 38 CLI tests that
run the real binary and real `curl` against mock IBM, IonQ and Braket servers on 127.0.0.1: success
paths, polling, failure, 401/429/5xx, no retry of a submit, no credentials, missing `curl`, refused
submission, credentials never in any output. Nothing was ever sent to a real service while building
this. Braket's SigV4 signing is checked only for its shape (`AWS4-HMAC-SHA256`, region, service);
IonQ's qubit order and Braket's result layout follow the documentation and are the first things to
check on a first real run (use IonQ's free simulator, or Braket's `sv1`).

## ADR-064: hardware and helper commands in the Python package

**Context.** `cliq run`, `devices`, `job`, `login` and the helper commands (`stats`, `tokens`,
`estimate`, `explain`, `doctor`) were command-line only; the Python package pointed at the binary.

**Decisions.**
- *One implementation.* `cliq::api::hardware(args, stdin)` runs the same `hw::cmd::run` as the
  binary, with its output collected (`hw/io.rs`: thread-local capture; `println!` and friends are
  shadowed inside `cmd.rs` and `inspect.rs`). No second copy of the checks, the estimate or the
  providers, so the two cannot drift. `cliq.hardware` (Python) builds the argument lists, passes
  `--json`, and parses the result.
- *Safety is stricter than at a terminal.* A captured command never reads a terminal, never asks,
  and refuses a submission without `--yes` even on IonQ's free simulator; `hardware.run` only
  passes `--yes` for `confirm=True` (exactly `True`), after a dry-run check, so a mistaken call
  cannot spend money. Credentials go in on stdin (`login --stdin`), never in arguments.
- *Waiting* is a Python loop over `job status`, so Ctrl-C works and no native call blocks for an
  hour.
- *Tests.* Rust: capture, refusal and the command allow-list. Python: a mock IonQ server on
  127.0.0.1 (no network, no real job): refusal without `confirm`, submit/poll/result, failure,
  timeout, cancel, login masking.

## ADR-065: wrong results first: shots, `frun`, `backward` and long runs
Status: accepted (2026-12-24). Asked for by the user: correct the wrong answers before any new feature. Round 1 of 3.

**Kept from the Java original until now, dropped here.** Each was reproduced on purpose so that the port could be proved against the jar. The jar is retired (ADR-049), and each gives a wrong answer:
- *`run <shots>` skipped `if` and `while`* (ADR-012) with more than 10 shots and no `MEASURE` outside a block, and with 5 qubits or fewer only on a computer with more than 2 CPUs. "Repeat until 1" gave 0 every time. Now a measurement anywhere, also in a block, makes every shot a run of its own, and nothing depends on the CPU count. The same code serves `--json --shots` and the Python API; the stabilizer and MPS backends were right already.
- *`frun` counted groups of gates* (ADR-010) in a step number that everything else counts in gates. `frun` then `run` applied the last gates twice, `f` then `frun` skipped gates (`H`, `H`: a coin instead of `|0>`), `draw` showed finished gates as open. Now `step` is always an index into the circuit's ops, `frun` starts at it and ends at the last one, and `b` after `frun` undoes one gate.
- *`frun` drew one error per group* with `BITFLIP` or `PHASEFLIP` on (ADR-013). Now every gate draws its own, so `frun` and `run` end in the same state from the same seed.
- *`backward` took one off the step number* whatever the step had done. An undo record now holds the step with the state, so it returns over a pass of a `while` and, after `frun` too, over a `break` or `continue`.

**Not from the original, also corrected.**
- From 20 qubits no states are kept, but `backward` still moved the step number, and the next `f` applied the gate again. It now says `Cannot step back: from 20 qubits up CLIQ keeps no earlier states. Type 'reset' to start again.` and changes nothing.
- The parser's warnings never reached the Python API: they move into `Circuit::warnings`, and `api::parse` read the emptied list (ADR-062 took them for returned). `simulate`, `run_json` and `cliq_to_qasm` return them now; `vqe` already did.
- `run` collected its whole text before showing any. It is now written after every step and every 64 KB, so a dense 20-qubit circuit needs 23 MB instead of running out of memory. When nobody reads the output any more (`cliq FILE | head`) the session ends with exit status 0.

**Consequences.**
- A noiseless `run <shots>` that measures only inside blocks now draws from `CLIQ_SEED`'s generator, as with a `MEASURE` outside them; without the variable its table differs from run to run. Tables of circuits without measurements are unchanged, from 11 to 999 shots with the fixed seed of ADR-011.
- `frun` from 12 to 19 qubits keeps no copies of the state with noise or blocks either: like the fused run (ADR-058) it is run again when `b` asks. Re-running keeps every step's state, up to 8 MB a step at 19 qubits, as `run` does.
- 58 of the 3,323 recorded cases changed and were recorded again: 26 only by the step number after `frun` (`m-m5-fr` also by no longer measuring twice), 14 by shots that now run their blocks, 11 by `b` over a pass of a `while`, 6 by noise per gate, 1 by `b` after `frun`. Seven of the 14 have random results and carry `CLIQ_SEED=42` now; `stat/rerecord.sh` keeps a case's environment.
- Tests: `app/tests/stepping.rs` (14; all fail on the code before this ADR), among them random keys on 120 random circuits against plain stepping.

**Still wrong, for the next rounds** (the first two: ADR-066): `backward` does not restore measured bits or the pass count of a `while`; line numbers in loops, `WITH`, blocks with comments and OpenQASM files; noise on control qubits; sampled `DAMP`; counts of imported circuits by their classical bits (these three: ADR-067).

## ADR-066: wrong results, round 2: `backward` restores everything, every step shows its own line
Status: accepted (2026-12-24). Asked for by the user. Round 2 of 3 (ADR-065 is the first).

**Kept from the Java original until now, dropped here.**
- *`backward` left the measured bits and the pass count of a `while` as they were* (ADR-012). After `X [0]`, `if [0] == 1:` (not met), `MEASURE [0]`, three steps back and two forward took the `if`. An undo record now holds the step, the state, the bits and the pass count, so going forward again takes the same branch and shows the same pass. The random generators are not part of it: measuring again draws again, as before.
- *Line numbers counted what the parser had made of the file* (ADR-012, 021, 022, 040, 042, 044, 046): a loop's body was numbered from the header plus the iterations before it, a `WITH`, block or macro body from its first line plus an index that skipped comments and empty lines. The third pass of a loop on line 2 showed `L4`, in a file of 4 lines, and an error in a macro named a line after the call. Every body line now carries the number it has in the file, and steps, errors, warnings, `explain`, `cliq check`, the hardware checks and the editor's marks all use it.

**The rule.** A step or a message names the line where its text is written.
- Every `[for] iteration` step shows the `for` line, and a body line its own, in every pass.
- *A macro's gates show their lines in the definition*, not the call's: it is the line to read or to correct, it is the same rule as for a loop, and a macro of ten gates stays ten different steps. A mistake in the call itself (number of arguments, a wrong name) names the call's line, now also for a call inside a loop or another macro. A wrong *value* (`BELL [0, a]`) is found where it is used, so it names the line in the definition.
- Several gates from one line (`ORACLE`, `negctrl @`, `rzz` by registers) share its number.
- A load failure without a message of its own (`Unsupported syntax in the block or line starting at line N`) names the line it stopped at, not the first line of the block around it.
- *OpenQASM*: the importer returns, with the CLIQ text, the program's line for every line of it (`Source`), and the parser numbers by that. A statement over several lines has its first one's number. A user's `gate` works like a macro; the gates of the definitions CLIQ brings itself (`rccx`, `rc3x`, `rzx`, `ecr`, `dcx`) belong to the call. The `else` block, which CLIQ writes as a second `if`, shows the `else` line, and the `I` that keeps an untouched last qubit shows that qubit's declaration. A bad declaration or gate definition was reported on the statement after it. `--to-cliq` prints the same text as before.

**Closers.** `endfor` closes a `for` inside an `if` or `while` too (it was an ordinary line there, so the block missed its `end`), so each block takes `end` or its own word wherever it stands. An `endfor` with no loop open stays an ordinary line in an `if` or `while`; one written while another block inside the loop is open is an error, like the other wrong closers.

**Not from the original.** Below 20 qubits every state since the start was kept for `backward`: 4.9 GB for `frun` and `b` on 585 gates at 19 qubits. The states now take at most 1 GB (`HISTORY_BYTES`): 120 states at 19 qubits, 963 at 16, more than 15,000 at 12. The oldest are forgotten, in the same memory, and `backward` past them says `Cannot step back further: at 19 qubits CLIQ keeps the last 120 states. Type 'reset' to start again.` The same `frun` and `b` take 1.1 GB and 2.1 s instead of 2.9 s.

**Consequences.**
- 512 of the 3,323 recorded cases were recorded again. 508 differ only in line numbers: 443 in the steps, 65 in an error or a warning. A script compared both, and that each number is the line the gate stands on. 4 (`cb-b-for-endfor-*`) used `endfor` in an `if`, which was an error and now runs.
- Python's `from_file` and `from_qasm` keep the converted CLIQ text as the circuit's `source`, so messages there count the lines of that text, as before. The playground does too, and shows that text.
- Tests: `app/tests/lines.rs` (7) and three more in `app/tests/stepping.rs`; its random keys now also walk 120 circuits with measurements whose outcome is certain, and compare what every `f` prints. All but the one for wrong closing words, which guards what was right already, fail on the code before this ADR.

**Still wrong, for the next round** (done in ADR-067): noise on control qubits; sampled `DAMP`; counts of imported circuits by their classical bits.

## ADR-067: wrong results, round 3: noise on every qubit of a gate, real amplitude damping, counts over a program's own bits
Status: accepted (2026-12-24). Asked for by the user. Round 3 of 3 (after ADR-065 and ADR-066).

**Kept from the Java original until now, dropped here.**
- *A gate's noise skipped its control qubits* (ADR-013), in the sampled runs and in `--density`. `X [0] [1]` with `NOISE DEP` put errors on qubit 1 only, so a two-qubit gate had half of its noise, and the guide always said "the qubits that a gate touched". Now every gate, SWAP and a matrix over several qubits included, gives each of its qubits its noise once: *the targets as written, then the controls*, and on each qubit fidelity, depolarizing, phase flip, bit flip, damping. SWAP had an order of its own (each kind on both qubits); it follows the rule now.
- *`NOISE DAMP` was not amplitude damping* (ADR-013). With chance p the original moved the whole `|1>` part to `|0>`, whatever the qubit's state, and otherwise did nothing. After `H [0]` and `DAMP = 0.5` that gives P(1) = 0.25, as it should, but too little coherence (0.25 instead of 0.35, which a second `H` shows), and where both halves held the same state of the other qubits it added amplitudes that the channel keeps apart. Now a run samples the channel: the qubit decays with chance gamma P(1); if it does not, that is news as well, and `|1>` is scaled by sqrt(1 - gamma) and the state renormalized. The average over the shots is the density matrix.
- *Damping drew from a second generator with the same seed*, so with another noise on, both used the same numbers. One generator serves all noise now. A circuit with damping alone draws the same numbers as before.
- *`NOISE DAMP` with a matrix over several qubits was refused* (ADR-046), because the original's draws were not known. There is a rule now, so it runs.
- *A `NOISE` rate could be anything* (ADR-046). `1e-3` was read with `e` as 2.718 and gave 9.718, `2` and `Infinity` were always-errors, `-0.5` and `abc` (0, with a line on stderr) none. Now `1e-3` is 0.001, an expression such as `1/4` still works, and anything that is not a number, or not one from 0 to 1, is an error that names the line. That holds for every kind, `FID` and `MEAS_ERROR` too.

A step says what damping did when it changed the state: `Applied amplitude damping on qubit [0]` as before, or `No decay on qubit [0], so |1> is less likely`. The marks that told the original's missing amplitudes from zeros served the old rule only. They are gone, so a state takes 16 bytes an amplitude instead of 17 and `backward` keeps 128 states at 19 qubits, 1,024 at 16 and 16,384 at 12.

**Counts of an OpenQASM program** were over all its qubits as they stood at the end, in qubit order (ADR-056). `measure q[0] -> c[1]` landed in the wrong place, bits nobody measured were counted, and a qubit measured twice showed its last value only. Now, when a program measures into classical bits, `run <shots>`, `--json --shots` (state vector, `--backend stabilizer` and `mps`, `--density`) and Python count those bits:
- A key has the program's registers in the order they are declared, bit 0 first, with a space between registers; a bit nobody wrote is 0. `--bit-order qiskit` turns the whole text around, and that is what Qiskit's `get_counts()` prints, spaces included.
- *JSON.* `counts` and `memory` hold these keys, and a new field, `"registers": [{"name": "c", "size": 2}]`, says so. It is there only then: for a `.cliq` file, and for a program that measures nothing or keeps no result, the document is as before. A second field with the new counts beside the old ones would have left every reader of `counts` with the wrong numbers. Nothing in the repository read them from a measured program (`benchmarks/` and the paper read times and states, `experiments/` counts unmeasured circuits), and a reader that takes a key of two registers for one binary number fails on the space instead of reading it wrong.
- `marginal_counts`, `marginals`, `measured` and `subset` stay per *qubit*, as their names say; so does Python's `get_counts([qubits])`.
- The prompt's table names the columns: `Bits: a[0..1] b[0]`.
- `--density` knows only the end of the circuit. It counts the bits when no measured qubit changes after its measurement, and otherwise says which qubit does. Being a control, or the target of a diagonal gate (`t`, `rz`, `cz`), changes nothing.
- The importer keeps the bits beside the text (`Source::into`), because CLIQ's `MEASURE` has no place for them. `--to-cliq`, and the playground, which converts first, give a CLIQ circuit, which counts its qubits; a comment at the top of the converted text says so.
- *Back to OpenQASM* (`--to-qasm`, `--to-qasm2`, Python's `to_qasm` and `to_qiskit`) the program keeps its registers, so the exported program counts the same bits; before, qubit q was measured into bit q. A register whose name cannot stand there (`q`, a gate, a word of OpenQASM 3) gets another, with a warning. OpenQASM 2 has `if(register == value)` only, so a condition on a register of several bits splits the registers into one per bit, with a warning too. A measurement that keeps no result needs OpenQASM 3.
- A program has at most 100,000 classical bits and as many qubits, the most a circuit can have. Every shot and every state kept for `backward` has a copy of the bits, and the 1 GiB for those states counts them. A condition on a register of more than 64 bits read its value again from bit 64 on, so `if(c==1)` never held; now the bits past the 64th have to be 0.
- Each different bitstring is kept once while shots are counted: 20 million shots of a Bell pair take 160 MB instead of 1.2 GB.
- *Python* keeps the program with the circuit (`from_qasm`, `from_file`, `from_qiskit`, `from_cirq`), as long as `source` is not changed, and gains `registers` on both results. The messages now name the lines of the program, not of its translation (left open by ADR-066). Two circuits are equal when their programs are, not only their translations. Text that starts with `OPENQASM` is read as OpenQASM by `run`, `simulate` and `Circuit`; it used to run as a one-qubit circuit without a word.
- Results from hardware keep the order of the measurements; they name their qubits (`measured_qubits`).

**Also.** A mistake inside a macro says, on a second line, where the macro was called (`BELL was called on line 5`), because the value given there may be what is wrong.

**Checked.**
- `app/tests/noise.rs`: 21 random circuits of 2 to 4 qubits with controls, SWAPs, several targets and a two-qubit matrix, under each noise and all together: 100,000 shots each within 5 standard deviations of `--density`; the exact order and number of the events; the no-decay state. `app/tests/classical.rs`: crossed bits, two registers, some of the qubits, a qubit measured twice, one bit written twice, blocks, 100 bits.
- Against Qiskit Aer with its own noise model (pauli and amplitude damping errors on every qubit of a gate, readout errors): 146 circuits; `--density` agrees to 3e-14, and the shots of both within 5 deviations. The code before this ADR differs on 19 of the first 24.
- Against Aer's `get_counts()`: 360 random programs with one to three registers, measured out of order, in part, repeatedly and in the middle, some with `if`: 601 comparisons of `--json`, as many of the prompt's table and of `mps`, 326 of `--density` and 343 of Python; all within 5 deviations and with the same keys.
- 121 of the 3,323 recorded cases were recorded again. 94 have noise: 53 only with errors on controls, 35 with `DAMP` too, and 6 (`mn-big-damp10-*`, `mn-big-dep46-*`) that were refused before. 27 have a mistake in a macro and gained the line that names the call. The counts of OpenQASM programs changed no recorded case. After the review, 26 more: `NOISE DEP` with a word (`abc`, `true`, `NaN`, `Infinity`) or with `e` (2.718) is an error now (`ch-nc-12`, `ch-nz-*`, `z-badval-*`).
- `--to-qasm` and `--to-qasm2` of 484 random programs give the same counts as the program with the same seed; Qiskit reads the OpenQASM 2 ones.
- `frun` of ghz, qft, random and vqe at 22 qubits takes the time it took before. A noisy one does more work: at 16 qubits `frun` takes 1.3 times as long with `DEP`, which now acts on the controls too, and 1.7 times with `DAMP`, which now changes the state after every gate and not only at a decay.

## ADR-068: `CHIP` and `MAP`: a circuit on a chip, and the SWAPs it costs

**Decision.**
- Two optional lines, `CHIP <shape or IBM name>` and `MAP 0->2, ...`, with `--chip` and `--map` winning over them; `cliq map`, the prompt's `map`, `--to-qasm --mapped`. Without `CHIP` nothing changes.
- A routing SWAP moves a qubit on the chip and changes nothing else. The simulators never see it: state and counts stay numbered by circuit qubit. The prompt and `draw` get it as a marked no-op step (like the `[for]` steps), and a fused run skips it, so results are the same to the last digit. Only `--mapped` output has real `swap` gates, with bits still numbered by circuit qubit (or the program's own registers).
- The router is the one `run --device ibm:...` already had: the control walks a shortest path. Three or more qubits are gathered round the one nearest to the others. SWAPs made inside an `if`/`while` body, or in a pass of a `for` loop that has `break`/`continue`, are undone at its end (and before the `break`), so the mapping after it does not depend on what ran.
- In a circuit with `if`/`while`, a moved qubit goes back to its start place to be measured and then returns: OpenQASM's reader needs a condition's bits measured from the same qubits every time.
- Routing stops with an error after 100000 SWAPs; a loop over a large chip would otherwise exhaust memory (a shared link is enough).
- Without a `MAP`: every qubit on its own number if that fits, else an exact fit (`embed`), else greedy. No search for fewer SWAPs; the guide's puzzles ask the reader to beat it, and a test tries every mapping to prove each puzzle's optimum.
- IBM coupling maps are copied into `ibm_maps.rs` from the fake backends of Qiskit IBM Runtime 0.53.0 (Apache 2.0), so no account is needed; a map saved by `cliq devices` wins. An offline `run --dry-run` on those chips now places and counts SWAPs, where it assumed every pair coupled, and uses the file's `MAP` for that chip unless `--layout` is given.
- `DEFINE` names show beside `q0`, `q1` only with a `CHIP`, so that drawings without one stay as they were.

**Checked.** `native/route/tests.rs`: mapped programs on five shapes, with blocks, read back and simulated, give the circuit's amplitudes at the qubits' final places, every two-qubit gate on a joined pair. The 3,323 recorded cases match (timing lines aside).

## ADR-069: a look-ahead router, an exact search on small chips, and `--minimize`

- The first router (ADR-068: walk one qubit along a shortest path) made about twice the SWAPs of Qiskit's. It is replaced everywhere, the IBM dry run and submission included, and lives on only as the `walk` row of `cliq map --compare`.
- `route/look.rs` (after SABRE/LightSABRE, our own code, no dependency): for the gate that cannot run, the SWAPs next to its two qubits are scored by that gate and the next ones. Several start layouts (forward and backward passes) and settings are tried; only qubits without a `MAP` move. Deterministic: a fixed seeded generator, counts instead of clocks, one thread.
- `route/exact.rs`: breadth first over layouts for the fewest SWAPs, when the gates' qubits can start in at most 400,000 ways (about 9 chip qubits), and at most 2,000 gates. Past its node and check limits it gives up and the look-ahead result is used. It does not cover `if`/`while` or `break`/`continue`, where SWAPs are undone.
- Gates keep the source's order. A Qiskit-style router reorders independent gates and saves more (mostly on QFT), but stepping, `steps` output and measurement draws would change. "Fewest" means fewest with this order; for 3+ qubit gates, fewest to get them connected.
- A lookahead never crosses the end of a block, where the qubits are put back.
- `--minimize swaps|depth` (`map minimize depth`, `MapOptions`). Depth is CLIQ's: one layer per gate or SWAP, the same number `depth_after` shows. Depth mode tries all that swaps mode does and then more, so it is never deeper, and it can cost many more SWAPs.
- In exported OpenQASM and IBM circuits a CNOT next to a routing SWAP on the same pair is cancelled (two CNOTs are written for four). Counts, pictures and simulation are unchanged, and the circuit's own SWAPs stay.
- Work is bounded for shared links: trials and layout search stop at a fixed amount of work, and the 100,000 SWAP limit stays.
- Chip puzzles 12.x keep their circuits and targets: the exact search proves the same optima (1, 0, 2, 1), and each starter still needs more. CLIQ's suggestion is now optimal on them, so two comments that said otherwise changed.
- What is used is the cheapest of the exact script, the look-ahead result and the walk, all scored by what was asked (swaps then depth, or depth then SWAPs). So it is never worse than the walk (with `if`/`while` looking ahead sometimes was), and with as few SWAPs the shallower one wins. On IBM, depth mode writes each candidate and keeps the shallowest program as sent, the swaps one included.

## ADR-070: noise on routing SWAPs (`NOISE SWAP`, `NOISE LINK`)

- `NOISE SWAP = p` is `NOISE DEP` on the two chip qubits after each routing SWAP (independent errors, X, Y or Z), and `NOISE LINK a-b = p` (chip qubits) replaces p on one link. Undo and go-home SWAPs count. The circuit's own `SWAP` gates and the other `NOISE` lines are as before.
- An empty chip qubit holds no state the circuit reads (a SWAP only moves it), so only the circuit qubits a SWAP moves get a channel. Checked against a density matrix over all chip qubits with errors on both: equal to 2e-16.
- The simulators run the marked circuit of ADR-068 (gates on circuit qubits, SWAPs as `ROUTE` steps that now carry their rate), so results keep the circuit's numbering. `with_swap_noise` does this for `--json`, `--expect`, `--density`, `cliq check`, Python and the playground; the prompt already stepped that circuit. Without these lines nothing is routed and output is unchanged.
- The chip now changes results, so `--chip`, `--map` and `--minimize` are accepted for a run exactly when the file has these lines, and a chip that cannot be routed ends the prompt instead of stepping without noise.
- A `NOISE LINK` that is not a link of the chip is an error (the chip after `--chip`), as is either line without a chip.
- `cliq map`'s "chance of no SWAP error" is the product of (1-p) over the circuit qubits moved, a block's body counted once.
- Not done: noise-aware routing, IBM error rates.

## ADR-071: the click-and-drag builder edits the text, and every edit is read back

**Decision.**
- `native/diagram.rs` answers two questions for the playground, the guide book and `cliq lsp`: what `draw` shows, column by column, and what the text is after one small edit. The text stays the only source; there is no second circuit model and no rewrite of the file.
- Only a line that is itself one gate or measurement can be edited. The parser says which (`STATEMENTS`, one entry per top-level statement), so the diagram never guesses. What loops, `if`/`while`, macros, `WITH` and `ORACLE` write is locked; gates can go before and after it.
- An edit keeps the line's form (one list or two, aliases, `DEFINE` names that still hold) and its comment. A deleted line's comment stays.
- Safety does not rest on the text surgery: the new text is parsed, and its operations (names, qubits, angles, matrices, blocks), `NOISE` and warnings must be exactly the old circuit with that one change. Otherwise the edit is refused. This catches what a `DEFINE` further down, or one that renames a gate, would do.
- One range of changed lines is returned (an LSP `TextEdit`), so the editor's undo works.
- Bounded for shared links: 200 KB, 2000 columns, 200 `DEFINE` lines, 24 qubits.
- Parsing and simulation are otherwise unchanged; the recorded cases match.

**Checked.** `native/diagram/tests.rs`: hand-written edits, and 300 random circuits with up to 25 random edits each (comments all kept, the `TextEdit` gives the returned text, the new text parses).

**Not done.** Selecting several gates, turning a selection into a `MACRO`, reordering wires.

## ADR-072: limits on nesting and gate width

**Decision.**
- Brackets, prefix signs and `^` on one line nest at most 200 deep, and `for`/`if`/`while`/`WITH` blocks at most 64 (macro bodies included). Past either, a plain error names the line. The readers are recursive, so without a limit the depth of the stack was set by the file. No example or recorded case comes near (brackets 4, blocks 3).
- The expression check is one scan of each line, before and after `DEFINE` and macro substitution (`native/limits.rs`), not a counter inside every reader. OpenQASM counts in its own parser, where a chain such as `1+1+…` also counts, since it makes the tree that is evaluated that much higher.
- An OpenQASM `else if` chain is read in a loop and does not count as nesting. It converts to nested blocks as before while that stays within 64; a longer one converts to blocks side by side, each arm asking that no earlier one held (dropped where the two cannot hold together). That is refused if an arm measures a bit the conditions read, and past 4096 arms or 200,000 one-bit tests. Raising the block limit instead would have needed a new stack proof for 1 MB and WebAssembly.
- Long `&&`/`||` chains are not refused: past 64 terms they are joined as a balanced tree (also the bits of a wide OpenQASM register compared with a value).
- The chip router refuses a gate that acts on more than 64 qubits at once; its search grows too fast with a gate's width. A one-qubit gate on many targets is many gates and is not affected.
- Control characters from a file are written out (`\x1b`) where a line or a message repeats it.
- A closed output pipe (`| head`) ends the command with status 141 and no panic report.


## ADR-073: design mode above 24 qubits, chip files, imported mappings

**Decision.**
- The prompt and the new `cliq draw FILE [width]` take up to 1024 qubits. Above 24 the session holds no amplitudes, and only commands that never read the state get through (an allow list, so a command added later is refused there until someone lets it in). `--json`, `--expect` and `--shots` refuse as before. The circuit is read narrow first and read again wide only if that fails, so nothing changes at 24 qubits or fewer. `draw` was not a command before (any other word was ignored and the last one was the file).
- pytket nodes of one register with one index keep their number; others are numbered in sorted order, as the Python package does.
- The api's parse-only calls (`qubits`, `diagnose`, the diagram calls, `cliq_to_qasm`) read up to 1024 qubits; the builder takes edits on qubits past 23 only in a circuit already that wide. `in_folder_of` gives a call the circuit's folder, rather than a field on `Program`, which would change how every caller builds one.
- A chip file keeps the device's qubit numbers. Unpinned circuit qubits are moved off numbers with no link onto joined ones; only when those run out do they go to qubits the file names without a link (`n_qubits`, pytket `nodes`), and never to a number that is no qubit. The same chip as text is `device 0-1, 1-2, 3` (a number alone is a qubit without a link), a new shape so that `links` circuits route as before.
- A `CHIP file NAME` line comes with the circuit, which may be someone else's: relative path only, no `..`, no drive or root, regular files up to 16 MB, and no message repeats anything read from a file. `--chip` and `--map` paths are typed by the user and not restricted. A symbolic link is followed and refused when it ends outside the folder.
- A text with no file behind it (the api, WebAssembly) keeps the reason a chip file was not read and says it only when a chip is needed, so such a circuit still simulates and draws.
- `cliq map --routed` moves nothing. An OpenQASM program is counted as it is written, not through its CLIQ translation: a call on one or two qubits is one gate under the program's name, defined or not (as Qiskit counts `ecr` or `rzz`), a wider defined gate is opened up with the call's line, and the translation's `I` for unused qubits does not exist there. A one-qubit gate or measurement is listed when its number is no qubit of the chip.
- A picture holds at most 1.5 million gate-by-wire-row cells, and above 24 qubits at most 2000 gates. Below that size nothing changes at 24 qubits or fewer.

**Not done.** Error rates in chip files are ignored.


## ADR-074: noise rates by gate and qubit, noise files, and the seed of a noisy run

**Decision.**
- `NOISE KIND [GATE] [qubits] = p`. For each kind and each qubit of each gate the most specific rate replaces the others: gate and qubit, then qubit, then gate, then the rate for everything (a local error over an all-qubit one, as in Qiskit Aer). Nothing adds up. For one key the later line wins.
- A gate name means the gate with its controls (`CNOT` is `X` with one control however it is written; `X` is the uncontrolled one); a `MATRIX:` name is its gate with any controls. Rates reach targets and controls. `MEAS_ERROR` takes a qubit only. Routing SWAPs keep `SWAP` and `LINK`.
- `NOISE { ... }`, `NOISE FROM "file"` (beside the circuit) and `--noise FILE` take the same entries, in CLIQ's own syntax. `--noise` is read after the circuit. A file stands alone (no `DEFINE`, no import), is at most 1 MB, and a line of it that is not a noise line is not repeated in the error: the name may point at any file.
- A known kind without `=` is an error, so a circuit never runs without noise it asked for. `NOISE FROM` is confined as a `CHIP file` line is (one check, ADR-073): no absolute path, drive or `..`, and no link that ends outside the circuit's folder (the working directory for text without a file), since a circuit may be a stranger's. That covers `\\host\share` and `//host/share`, which on Windows sign in to that server. `--noise` and `noise=` are the user's own and take any path. A noise file is counted while it is read, not by its reported size, and no message quotes its words.
- A circuit line naming a qubit or gate the circuit lacks warns; a file may, so that one file serves many circuits.
- A noisy run with a seed mixes it (`splitmix`) before seeding the generators. `java.util.Random` starts near 0.73 for every small seed, so nothing rarer than about 27% happened at `--seed 1`, and `xorshift` took seeds 2 and 3 for one (`seed | 1`). `--legacy-seed` keeps the old streams. Without noise the streams are unchanged, and so is the prompt, whose noise generator stays fixed (ADR-011). Noisy shot counts already used a mixed seed.
- Python keeps a circuit as text, unchanged, and remembers its file (`api::in_folder_of`, `Placement::dir`). One folder serves and confines `CHIP file` (ADR-073) and `NOISE FROM`. A program that runs a copy of a circuit elsewhere (the VS Code builder, the Python helpers) names the original folder, with `CLIQ_CIRCUIT_DIR` or `api::in_copy_of`; no line of a circuit can set it. Rewriting the names to absolute paths, as they did, is no longer possible.

**Not changed.** Noiseless seeded runs still share the weakness above (`--seed 2` and `3` measure alike): fixing it changes results of circuits with no new lines. `cliq check` still grades with a fixed noise generator.

## ADR-075: relaxation over time, joint two-qubit errors, one-sided readout errors and Kraus channels

**Decision.**
- `NOISE T1`, `T2` (ns, us or ms; per qubit with `[q]`) relax a qubit by amplitude damping `1 - exp(-t/T1)` followed by a Z flip with chance `(1 - exp(-t/Tphi))/2`, `1/Tphi = 1/T2 - 1/(2 T1)`. Without `T2` there is no pure dephasing (`T2 = 2 T1`), without `T1` no decay. `T2 > 2 T1` is an error. No excited-state population.
- Time runs on a clock: a gate starts when all its qubits are free (as soon as possible, the layers `map` counts), each qubit relaxes for its waits and for the gate, and at the end for the wait until the last qubit finishes. Default times: 32 ns (1Q), 68 ns (2Q), 408 ns (3 or more qubits: a Toffoli's six CNOTs), 2.3 us readout; `NOISE TIME` overrides by size, gate or gate and qubits (a set: their order does not matter); `MEAS [0,1]` is each of the two; a line for qubits that no such gate is on warns. A line with controls and several targets is one gate per target, one after another. On a chip, `T1`, `T2` or `IDLE` route the circuit as `NOISE SWAP` does (so `--json` takes `--chip` and `--map` then), and each routing SWAP takes three times the `CNOT` time of its qubits.
- A measured qubit does not relax during its own readout (the reported value is the one at collapse; `MEAS_ERROR` covers the readout), nor afterwards if nothing touches it again, so the final sample and `--density` show what was measured. An `if`/`while` body starts no earlier than everything before it.
- `NOISE IDLE = p`: depolarizing `p` for each layer a qubit waits (`k` layers compose to `3/4 (1 - (1 - 4p/3)^k)`), also before its first gate. It adds to the idle relaxation.
- `DEP2` is `p/15` for each two-qubit Pauli (Cirq, Stim, QuEST; Qiskit's `lambda` is `16p/15`). It and two-qubit channels take a gate, not a qubit; a three-qubit gate under one is an error, not a guess. One-qubit gates pass a rate for every gate by.
- `KRAUS:` operators are row-major with the lowest qubit the first bit, as `MATRIX:`; `sum K^dag K = I` within 1e-8; at most 16 operators and 64 channels. `NOISE CHANNEL NAME = p` applies the channel with chance `p`, after the built-in errors of the gate and before its relaxation. A noise file may hold its own `KRAUS:` lines.
- Circuits without these lines draw the same random numbers as before.
- Shots whose errors are all Paulis with fixed chances (no measurement, block, damping, `T1` or channel, at most 24 qubits) draw the errors first; shots without one sample a table of the clean state. Same generators, same counts.

## ADR-076: noise copied from IBM chips, and the noise report

**Decision.**
- `NOISE FROM ibm_fez` (no quotes: a chip; quoted: a file) and `--noise ibm_fez` (unless such a file exists). The data is a short text per chip in `native/ibm_noise/`, cut from qiskit-ibm-runtime 0.53.0's property files (T1, T2, both readout chances, readout time, error and time of `sx` and of `cz`/`ecr`), with the Apache 2.0 text compiled in (`cliq noise --license`). `cliq devices ibm:NAME` saves the account's properties in the same form under the settings folder; that copy is used when its date is not older than the built-in one. Nothing from an account is in the repository. `native/calibration.rs` is plain data with no knowledge of circuits, so a chip file can fill it later; it treats every input as hostile (sizes, ranges, order).
- The circuit is routed on the chip without the links whose error is 0.5 or more, or whose qubits lack a value or have a broken `sx`. A pinned qubit on a broken one is an error; an idle one is moved. Layout is by SWAP count, as everywhere, not by error rates, and is printed.
- Every step of the routed circuit gets an entry (`Op::chip_step`) with its errors, duration, and `T1`, `T2` and readout of the chip qubits it sits on at that moment, so the simulators keep circuit qubits. SWAPs that a block undoes only on its `break`/`continue` way out are marked (`split`) so that the walk over the steps does not follow them.
- Errors combine as in Aer's `from_backend`: the reported error includes relaxation, so depolarizing is the rest (`d (e - r) / (d (1 - r) - 1)`), then relaxation for the gate time. The density matrix of `H`, `CZ`, `H` on two qubits of `ibm_fez` equals Aer's within the rounding of the data (1e-8). `T2 > 2 T1` is cut and counted. Readout keeps both chances (Aer's `from_backend` symmetrises them).
- A gate is charged the chip gates it is made of: `sx`/`x` pulses of a one-qubit gate from its matrix (0 for a diagonal one, 1 for a half or quarter turn, else 2), native two-qubit gates by the Shende-Bullock-Markov test (0 to 3), with two pulses per native gate on the second qubit (none for `CZ` on a `cz` chip; three on each for `SWAP`). `CCX`/`CCZ` are 6 two-qubit gates, `CSWAP` 8; other gates on three or more qubits are refused. The pulses around two-qubit gates are a simplification, not a compiler's output.
- The user's own `NOISE` lines add to the chip's; `MEAS_ERROR` replaces the chip's readout of its qubit (an explicit 0 for all qubits does not count). `T1`, `T2` and `TIME` with a chip are refused.
- The report reruns the circuit with one source off at a time and ranks by the Hellinger fidelity gained (ties by state fidelity), since that includes the readout. Exact up to 13 qubits without `if`/`while`, else shots. With a chip, turning relaxation off leaves the depolarizing part as it was.
- Cost: the report takes shots x (sources + 1) runs of the whole circuit (18 qubits at 2000 shots: over 3 minutes). The default is 2000 shots up to 14 qubits, then halves per qubit, not below 100, and the report says so; `--shots` wins. The command and the prompt say on stderr how long is left, from the time of the first noisy run. The playground runs it on the page's thread, so it stops at 14 qubits there.
- The Apache text must reach whoever gets the data. The linker can drop the compiled-in copy from the Python module and the wasm, so the wheel and sdist list it in `license-files` (a copy in `python/`, checked equal by a test) and the website serves it beside the playground.

**Speed.** Circuits without a chip run the same code but for one test per step: `frun` of a 22-qubit and a 10-qubit circuit and noisy shots are unchanged within the noise of the measurement. Chip noise has damping, so every noisy shot runs the whole circuit (14 qubits, 200 gates, 500 shots and the four runs of the report: 27 s).

**Not done.** Noise-aware layout; idle errors other than relaxation; crosstalk; chip noise on stabilizer and `mps`.

## ADR-077: noise on the large backends, noisy VQE and error mitigation

**Decision.**
- `stabilizer` and `mps` run a noisy circuit as one sampled history per run and per shot, with the events of `Session::exec` in its order (`native/noisy.rs`), so the average is what `--density` computes. A small seed is mixed, as in ADR-074. Marginals, `--expect` and stabilizers are those of one history, as the state vector's are.
- `mps` takes every channel: a Kraus operator is drawn with the chance the state gives it (on two qubits from the 16 Pauli expectation values, which works for qubits far apart).
- `stabilizer` takes Pauli errors and relaxation with `T2 <= T1`, which is exactly: reset with chance `gamma = 1 - exp(-t/T1)`, else `Z` with chance `(1 - gamma)(1 - exp(-t(1/T2 - 1/T1)))/2`. With `T2 > T1` it is not a mixture of Cliffords and resets: the run stops, or with `--approximate` uses `px = py = gamma/4`, `pz = (1 - exp(-t/T2))/2 - gamma/4` and says `approximate`. `DAMP` and `CHANNEL` are refused. Chips often have `T2 > T1`, so chip noise there mostly needs the flag.
- VQE with noise: the best angles without noise (the search as before), then one local search from there on `Tr(rho H)` with the chosen optimiser (finite differences of the exact energy). Searching on the noisy energy from eight random starts would cost thousands of density matrix runs. A noisy energy above that of the starting angles is not taken. Up to 13 qubits. A chip charges each gate by its matrix at the ideal angles, and keeps that charge.
- Mitigation draws `shots` outcomes per Pauli term from the density matrix's chances (basis changes noiseless), then: readout, each bit weighted by the solution of the 2x2 confusion matrix (unbiased, errors from the sample variance); ZNE, every gate as `G (G^-1 G)^k` for scales 1, 3, 5 (the inverse keeps the gate's name, so gate rates follow it; routing SWAPs are repeated) and Richardson `(15 v1 - 10 v3 + 3 v5)/8`. A corrected Pauli value outside [-1, 1] is cut back and named. No probabilistic error cancellation.
- Mitigation is only on the density matrix: up to 13 qubits, no `if`/`while`. The playground stops at 9.
- A shot error of 0 is not claimed: when all shots of a term agree, the variance is that of one outcome in `shots + 2` reading one bit the other way. Where `|1 - e0 - e1| < 0.1` the readout inversion still runs but carries a warning.
- With shots that run one by one, MPS reports the largest truncation error and peak bond and the smallest fidelity estimate of all the runs; the bond dimensions, marginals and expectations are still the first run's.
- `--vqe` refuses `--shots`: the session asks for them.

**Speed.** The state vector's code is unchanged; `frun` and `--json` of noiseless circuits run as before.

**Not done.** Averaged expectation values over histories on the large backends; Pauli frames (each stabilizer shot reruns the tableau); mitigation above 13 qubits or on hardware results.

## ADR-078: the noise of the prompt follows CLIQ_SEED

**Decision.** With `CLIQ_SEED` set, a noisy circuit at the prompt is seeded as `--seed` seeds it (`tools::noisy_generators`), and `run <shots>` samples with `splitmix(seed) | 1`. So `run N` counts what `--json --shots N --seed SEED` counts, and a first `frun` ends where `--json --seed SEED` ends.

**Why.** ADR-011 and ADR-074 kept the noise of the prompt fixed for its recorded output. That also ignored a seed the user set on purpose, so a noisy result could not be varied and then repeated.

**Not changed.** Without `CLIQ_SEED` the prompt draws as before (ADR-011), and circuits without noise are untouched. Seeded noisy sessions at the prompt differ from 2.6.0. Noiseless seeds 2k and 2k+1 still measure alike (ADR-074).
