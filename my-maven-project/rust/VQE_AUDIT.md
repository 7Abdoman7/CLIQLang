# VQE audit (Java original, before the Rust port)

Everything below was checked by running the jar (`cliq <file> --vqe`) or by reading the code it runs.
"Verified" means a run showed it; "code" means read from source.

| # | Where | Bug | Evidence |
|---|-------|-----|----------|
| 1 | `CliqExecutor.executeVQE` | The iterations and shots the user types are validated, then dropped. The optimizer always uses its own 500-iteration cap and the calculator a fixed 1000 shots. | code |
| 2 | `CliqExecutor.executeVQE` | The output JSON is never written (`saveParameters=false`), yet "Results saved to: <file>" is printed. | verified: file absent after a run |
| 3 | `HamiltonianParser` | The prompt's own example `Z0 Z1 + 0.5*X0 X1` is rejected (whitespace is stripped, then `Z0Z1` fails). Only `Z0*Z1` works. | verified |
| 4 | `HamiltonianParser` / `QubitCalculator` | Hamiltonian qubit count comes from the Hamiltonian alone. A Hamiltonian on fewer qubits than the circuit (`Y0` on a 2-qubit circuit) makes every simulation throw `Index 3 out of bounds`; the error is swallowed and the energy is computed from random outcomes. | verified |
| 5 | `AnalyticalSolver` | The reference energy is wrong: `Z0*Z1+5*I` has ground energy 4, the jar reports 0. The 4x4 path scans a determinant on [-20, 20], drops degenerate eigenvalues and pads with 0.0. | verified |
| 6 | `COBYLAOptimizer` | Not COBYLA: a finite-difference gradient step. It stops at the first step whose gain is below 1e-4, so it often quits at iteration 1 (`Z0*Z1+5*I` stops at 4.978, 25% off). | verified |
| 7 | `ExpectationValueCalculator` | Each Pauli term is estimated from 1000 re-simulated shots (full circuit per shot), so the objective is noisy and slow; results land 3 to 6% off the reference. | verified |
| 8 | `ExpectationValueCalculator` | The noise-mitigation path calls itself (infinite recursion) and adds fake Gaussian noise; disabled by a constant. | code |
| 9 | `VQEExecutor` | On `StackOverflowError` it invents `energy = analytical + 0.1`. | code |
| 10 | `VQEExecutor` | `numIterations` is never set (always 0 in the results). Relative error divides by the reference (infinite when it is 0). | code, verified |
| 11 | `ParameterManager` | Random initial parameters from an unseeded generator: two runs of the same job differ. | code |

## Rust port: behaviour decisions (ADR-016)

- Same prompts, same layout, same colours; the numbers are now right.
- One parameter per expanded `@` gate (as the original counts), so loops and macros give one parameter per iteration/call.
- Energy: exact state-vector expectation in f64 (no per-term shot loop). Shots are honoured when the result is reported: the final energy is also estimated from the user's shot count with a seeded sampler.
- Optimizer: BFGS with central differences and seeded multi-start; the user's iteration count is the per-start cap.
- Reference energy: exact (dense Jacobi up to 7 qubits, Lanczos up to 16).
- The JSON file is written for real.
