# Port map
Goal: pure Rust `cliq` binary. See DECISIONS.md. Measured state: `rust-anything map --write` -> PORT_MAP.md.

| Wave | Unit | State |
|---|---|---|
| front door + native REPL | rust/app/src/native.rs: H,X,Y,Z,S,T,SWAP, Rx/Ry/Rz/Ph/RPh (pi/number angles), controls, ranges, comments, DEFINE (integer values), MACRO (positional args, gate-line bodies); REPL help,state,f,b,reset,run,frun,rrun,show,exit; rest falls back to Java. replay 171/171 (Java and Rust), 75% of cases native |
| 0 | CLIQ/VQE/Validation | done: makeVQECompatible, isVQECompatibleGate (gate pass, diff 424/424). validateForVQE, suggestFixes, main stay in Java (overload, class types, demo) — must be ported at lift, not wired (no CLI command reaches them) |
| 1a | Engine/matrix, Engine | open |
| 1b | CLI parser, AngleParser, evaluators | open |
| 1c | CLI optimizer, resolver, executor, REPL | open |
| 1d | VQE Hamiltonian, Calculation, Optimization, Core, Analysis, Utils, Debugging | open |
| 2 | web | out of scope (ADR-002) |

Out of scope: scratch/ (ADR-001).
Cases: `rust/app-cases` (76, Java replays 100% twice). Stochastic: `rust/inputs/stochastic.jsonl` (35, not in exact suite).
