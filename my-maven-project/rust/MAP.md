# Port map
Goal: pure Rust `cliq` binary. See DECISIONS.md. Measured state: `rust-anything map --write` -> PORT_MAP.md.

| Wave | Unit | State |
|---|---|---|
| front door + native REPL | rust/app/src/native.rs: gates H,X,Y,Z,S,T,SWAP,Rx/Ry/Rz/Ph/RPh, MEASURE, DEFINE (integers), MACRO (positional or named args, nested, inside loops), `for` loops (count, `range`, integer lists, nesting, `[a+b]` index arithmetic), `NOISE` DEP/FID/DAMP/PHASEFLIP/BITFLIP/MEAS_ERROR (decimal literals; exact, seeded as the original), `if` and `while` blocks (conditions with ==, !=, &&/and, ||/or, parentheses; gate/MEASURE bodies, parametric gates and nested blocks, ADR-022), `ORACLE` (Reed-Muller expansion) and `MATRIX:` gates (2x2, and 4x4/8x8 across 2/3 targets); `--vqe` session (ADR-016, VQE_AUDIT.md); REPL help,draw,state,f,b,reset,run,frun,rrun,run <shots>,show,exit; rest (`break`/`continue`/`WITH` native, ADR-021; spaced/`pi*n/m` angles now native; if inside for, `run <shots>` on noisy circuits, `--multi-pass`/`--advanced-compiler` removed, ADR-023) falls back to Java. Unknown gates are a load-time error (ADR-022). Replay 1516/1516 on Rust (the jar no longer matches the 215 re-recorded retired-path cases, on purpose), 83% of cases native; VQE numerics checked by rust/stat/vqe_check.py; stat checks pass on both |
| 0 | CLIQ/VQE/Validation | crate `rust/validation-rs` deleted 2026-12-10 (ADR-054): the CLI never linked it, and the Java it bridged to is retired. Was: makeVQECompatible, isVQECompatibleGate (gate pass, diff 424/424). validateForVQE, suggestFixes, main stay in Java (overload, class types, demo) — must be ported at lift, not wired (no CLI command reaches them) |
| 1a | Engine/matrix, Engine | open |
| 1b | CLI parser, AngleParser, evaluators | open |
| 1c | CLI optimizer, resolver, executor, REPL | open |
| 1d | VQE Hamiltonian, Calculation, Optimization, Core, Analysis, Utils, Debugging | open |
| 2 | web | out of scope (ADR-002) |

Out of scope: scratch/ (ADR-001).
Cases: `rust/app-cases` (76, Java replays 100% twice). Stochastic: `rust/inputs/stochastic.jsonl` (35, not in exact suite).
