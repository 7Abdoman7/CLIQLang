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
Status: accepted (2026-12-05)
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
