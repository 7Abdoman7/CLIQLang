> **Historical: the plan that started the Rust port (status line below is from the start). The port is finished; see `my-maven-project/rust/DECISIONS.md` for what was done and why.**

# CLIQ → Rust migration plan

Source: `my-maven-project/` (Java 17, ~22.5k lines in 115 files, 43 test files). Raw tool output: `rust-migration-analysis.md` (same folder).
Tool: `rust-anything` v5.1.1 (whole-app mode). Status: **plan only, nothing ported yet.**

## Goal
Standalone Rust binary `cliq` (CLI/REPL + simulator + VQE) that behaves like the Java app, with the Java kept only as reference. Optional later: Rust web API replacing Spring Boot.

## Shape of the Java app
| Part | Path | Lines | Notes |
|---|---|---:|---|
| Engine | `src/main/java/Engine/` (+ `matrix/`) | ~8.7k | gates, state vector, Complex, parser, BLAS/ND4J use |
| CLI / compiler / REPL | `src/main/java/CLIQ/CLI/` | ~9.3k | parser, optimizer passes, executor (1.4k-line `CliqExecutor`), JLine REPL |
| VQE | `src/main/java/CLIQ/VQE/*` | ~4k | Hamiltonian, COBYLA, Core, Utils, Analysis, Validation, Debugging |
| Web API | `src/main/java/CLIQ/web/` | 108 | Spring Boot — analyzer marks **blocked** (no Rust equivalent; needs axum rewrite) |
| Scratch | `scratch/` | 323 | debug mains; **out of scope, do not port** |

Import cycle: Engine ↔ CLI ↔ VQE units → must be ported **together** or via the front door, not strictly bottom-up.

## Dependencies → crates
| Java | Rust | Fit |
|---|---|---|
| Gson | serde_json | good |
| JLine (REPL) | rustyline | decide (ADR) |
| ND4J / Commons Math (matrices, COBYLA) | ndarray / nalgebra / own code; `cobyla` crate or port | decide; research |
| Spring Boot | axum | rewrite, not port |
| JMH, JUnit | criterion, cargo test | n/a |

## Main risks (from analysis)
1. **Regex** — 176 patterns in CLI the `regex` crate can't express (lookaround/backrefs) → `fancy-regex` or hand-written parsers. Highest risk; the DSL parser lives here.
2. **Float precision** — `Complex` is `float` (32-bit). Rust port must keep f32 semantics to match recorded output, or we choose f64 and set a `--float-tolerance`. User decision.
3. **Hash iteration order** (87 in CLI, 16 in Engine) — outputs that depend on HashMap order must be sorted or order-preserved (`indexmap`).
4. **Global/static state, fixed RNG seed** (`CliqExecutor:143`) — port deterministic RNG exactly or accept distribution-level equivalence for measurement shots.
5. **Exceptions (~560 sites)** → `Result`; error messages are user-visible in the REPL.
6. **Integer overflow / String UTF-16 indexing** — use `wrapping_*`, `encode_utf16`.

## Phases
0. **Prep (this repo)** — decisions (ADRs), `rust/MAP.md`, `DECISIONS.md`, `GLOSSARY.md`. Background research files for: ND4J replacement, COBYLA, JLine→rustyline, regex strategy.
1. **Record the whole app** — `rust-anything app record` on the CLI over: `release/*.cliq`, test `.cliq` files, noise configs, VQE examples, error paths. Run twice, classify noise (shot sampling, timestamps). Replay must be 100% on Java.
2. **Front door** — `rust/app` (clap) owns the entry point; everything unported falls back to the Java jar. Replay 100%.
3. **Port by wave** (each: bridge → record → port → diff → gate → wire):
   - W0 `VQE/Validation` (174 lines, readiness 87) — pilot unit to prove the pipeline
   - W1a `Engine/matrix`, `Engine` core (Complex, gates, QuantumState, measurement, noise)
   - W1b `CLI` parser + `AngleParser` + expression evaluators (regex-heavy)
   - W1c `CLI` optimizer/dependency resolver/executor/REPL
   - W1d `VQE/Hamiltonian`, `Calculation`, `Optimization`(COBYLA), `Core`, `Analysis`, `Utils`, `Debugging`
   - W2 `web` → axum (only if user wants the API; else drop)
4. **Lift** — `app lift`: remove fallbacks; pure Rust binary; `obligations --check` empty.
5. **Prove & cut over** — replay on the binary, benchmarks vs Java, `rust/cutover.sh`; keep Java as reference. Offer reshape pass.

Checkpoint (stop for go-ahead): after each wave.

## Effort (rough)
Large: ~22k lines, cyclic units, regex DSL parser, numerics. Realistic as many sessions; Engine + CLI are ~80% of the work.

## Open decisions (grilling round 1)
See chat: Q1–Q8.
