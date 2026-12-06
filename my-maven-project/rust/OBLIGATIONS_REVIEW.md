# Obligations review (for the user to decide)

`rust-anything obligations --check` lists 256 obligations with no case (194 exports, 62 error paths).
Waiving, attesting and binding are your decisions (nothing below has been applied). Whole-app cases do not close error-path obligations by themselves: with 10 new real cases recorded, `--evidence` still shows 0 matched, so only a binding or a waiver closes them.

## What was done

- Ten new cases (`ob-*`) exercise error paths through the real CLI and pass on the jar and on the Rust build: division by zero in an angle (`Rx(1/0)`, `Rx(pi/0)`, `Ry(pi*2/0)`, `Rz(2*pi*3/0)`), unsupported angle (`Rx(2^3)`, `Ph(1/x)`), `@` outside VQE, and VQE Hamiltonians with no qubit index or empty.
- Found and fixed a Rust/jar mismatch while doing it: the empty-Hamiltonian message now reads `cannot be null or empty`.

## Groups and proposed decision

### A. Scratch programs (not part of the product) (4 export)
Proposed: Waive: debug mains, never shipped.

### B. Web server (`CliqWebApplication`) (1 export)
Proposed: Waive: web API is deferred (ADR-002).

### C. Benchmarks, demos, optimizer scaffolding (50 export)
Proposed: Waive: not reachable from `cliq`; the removed compiler passes (ADR-023) own the Advanced* classes.

### D. VQE internals replaced by the rebuilt VQE (ADR-016) (36 export)
Proposed: Waive exports (VQE_AUDIT.md lists the bugs they carry). Error paths: see F.

### E. Engine library internals (Complex, Vect, Matrix*, Mathlib, QuantumState/Gate/Operations/Measurement/Decoherence, LOG, Oracle*, ComplexArray, ExpressionParser) (84 export)
Proposed: Waive exports: reached only through the circuit commands, which the 1521 whole-app cases cover.

### G. ColorUtils, Main.main (17 export)
Proposed: Bind to existing whole-app cases (every case prints through ColorUtils; `Main.main` is every case).

### H. AngleParser exports (4 export)
Proposed: Bind to the angle cases (`ang-*`).

### F. Error paths (62)

| Where | Count | Reachable from the CLI? | Proposal |
|---|---:|---|---|
| AngleParser | 12 | division by zero (4 lines), unsupported expression: yes (`ob-ang-*`). Empty / invalid numeric / invalid fraction / invalid π: no, the regexes only admit digits | bind the 5 reachable to `ob-ang-*`; waive the rest |
| VQE QubitCalculator | 2 | yes (`ob-vqe-noidx`, `ob-vqe-empty`) | bind |
| VQE HamiltonianParser | 2 | empty: no (caught earlier); no valid operators: not found a trigger | waive, or find a trigger |
| VQE ParameterManager, RangeExpansionCalculator | 7 | replaced by the rebuilt VQE | waive |
| ExpressionParser | 2 | unknown gate: yes, but now a Rust load-time error (ADR-022) | waive (behaviour changed on purpose) |
| QuantumGate, QuantumState, Vect, MatrixOperations, Complex, ComplexArray, Mathlib | 38 | no (library parsers never reached with bad input from the CLI) | waive |

## Exact ids

Run `rust-anything obligations --evidence` for each id with its candidate input.

