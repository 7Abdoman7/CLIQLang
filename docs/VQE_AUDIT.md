# VQE mode audit (Rust build)

Date: 2026-12-10. Scope: `cliq <file> --vqe` as built from `my-maven-project/rust/app`
(`src/native/vqe.rs`), and the `my-maven-project/rust/validation-rs` crate. The audit of the old
Java VQE (before the port) is `my-maven-project/rust/VQE_AUDIT.md`; this file is about the Rust
code that replaced it.

Machine for all timings: 20 cores, 15 GiB RAM, Linux, release build. Wall time and peak RSS come
from `/usr/bin/time` around the whole CLI run (parse, reference, optimisation, shots, JSON).

The fixes below are in two local commits on `main` (not pushed):
`80554f6` (Hamiltonian parsing) and `3e6cc18` (gradients, threads, cap, output).

## 1. Summary

* **The numbers are right.** On 17 test problems the reference energy matches numpy/scipy to
  1e-12 or better, the reported optimised energy matches an independent numpy simulation of the
  final circuit to 1e-9 or better, it never goes below the true ground energy (beyond about 1e-15
  relative rounding), the state stays normalised, and analytic results (Heisenberg -3 and -8,
  periodic transverse-field Ising from free fermions, H2 -1.857275) are reproduced.
* **It was slow; it is now 66 to 125 times faster.** The gradient was 2 x params full energy
  evaluations by finite differences. It is now an exact adjoint gradient, Z-only terms share one
  diagonal, and the 8 starts run in parallel. One iteration at 18 qubits went from 64 s to 1 s.
  The register cap went from 20 to 24 qubits (the simulator's own limit); 24 qubits takes about
  2 minutes and 1.7 GB per iteration.
* **One real bug:** a coefficient that overflows (`1e400*Z0`) produced NaN energies, printed
  `Absolute Error: NaNe+00` and exited 0. Fixed. Smaller parsing and usability issues fixed too
  (section 4).
* **`validation-rs` is dead code** (a JNI bridge for the retired Java app; nothing in the CLI uses
  it). Its gate check also says yes to any name containing `r`. Recommend deleting the crate.

## 2. How it was checked

Everything ran against the release binary through its real prompts. The reference code is
independent: dense Hamiltonians built from Kronecker products in numpy (`eigvalsh`), sparse ones
in scipy (`eigsh`), and a separate numpy state-vector simulator that reads the CLIQ gate lines,
fills in the `optimized_parameters` from the JSON file and computes `<psi|H|psi>`. No CLIQ code
is reused. Scripts: `ref.py`, `correctness.py`, `refcost.py`, `scale_q.py`, `scale_misc.py`,
`cmp.py` (kept out of the repo; they are throw-away harnesses).

New unit tests in `vqe.rs` (11 VQE tests in all, all pass):

| Test | What it proves |
|------|----------------|
| `adjoint_gradient_matches_finite_differences_and_parameter_shift` | On a circuit with controls, SWAP, two-target gates, Rx/Ry/Rz/Ph/RPh and `2*@+0.5`, `-@/2`, `pi*@`: adjoint gradient = central differences to 1e-7 and = parameter shift to 1e-12 (where the shift rule applies). The compiled energy equals the term-by-term energy to 1e-12. |
| `energy_is_variational_and_normalised` | 200 random angle sets: norm 1 to 1e-12, energy never below the ground energy. |
| `result_does_not_depend_on_thread_count` | 1 thread and 8 threads give bit-identical angles, energy and iteration count. |
| `shot_estimate_is_unbiased_with_the_reported_error` | 2000 seeds: mean z-score 0 (within 0.1), variance 1 (within 0.12), 95% interval covers 95% (within 2%). |
| `hamiltonian_edge_cases`, `idle_qubits_are_found` | The parsing fixes and the idle-qubit warning. |

Also re-run: the whole replay set (3279/3279 pass after re-recording the 4 `vx-expr*` cases whose
iteration count moved from 35 to 34 and whose JSON gained two fields) and
`rust/stat/vqe_check.py` (12 random Hamiltonians, 0 bad).

## 3. Correctness results

Iterations 200, shots 2000, hardware-efficient ansatz (HEA: Ry+Rz per qubit, CNOT ladder,
final Ry layer) unless noted. "Gap" = optimised - exact; a positive gap is the ansatz or the
optimiser falling short, not a wrong number.

| Problem | n | Exact (numpy / analytic) | CLIQ reference | CLIQ optimised = numpy `<H>` of final circuit | Gap |
|---|---|---|---|---|---|
| H2 STO-3G, 2-qubit parity form | 2 | -1.8572750302 | equal to 1e-15 | -1.8572750302 | -1e-15 |
| Heisenberg XXX, 2 sites | 2 | -3 (analytic) | equal | -3.0000000000 | -9e-16 |
| Heisenberg XXX, 4 sites periodic | 4 | -8 (analytic) | equal | -8.0000000000 | -4e-15 |
| Heisenberg XXX, 6 sites open | 6 | -9.9743085356 | equal | -9.9681639061 | 6.1e-3 |
| TFIM periodic, h=J=1 | 3 / 4 / 6 / 8 | free-fermion formula | equal to 3e-13 | -4 / -5.2262518595 / -7.7066 / -10.1404 | 0 / 0 / 2.1e-2 / 1.1e-1 |
| TFIM open, h=0.5 | 5 | -4.4694903440 | equal | -4.4689025205 | 5.9e-4 |
| Classical Ising (2-fold degenerate ground) | 4 | -3 | equal | -3 | 0 |
| `3*I + 0*Z0` (fully degenerate) | 1 | 3 | equal | 3 | 0 |
| `X0 + Z0` | 1 | -sqrt 2 | equal | -1.4142135624 | -2e-16 |
| `Y0` with Rx ansatz | 1 | -1 | equal | -1 | 0 |
| `Y0` with Ry ansatz (unreachable: Ry keeps amplitudes real) | 1 | -1 | equal | 0 | 1 (correct) |
| Mixed signs, `1e3`, `-2.5e-1`, 3-body ZZZ | 3 | -1007.25 | equal | -1007.25 | -7e-13 |
| Hamiltonian on qubit 2, circuit only on qubit 0 | 3 | -1.5 | equal | 0.5 (qubit 2 stays in 0) | 2 (correct, now warned) |
| Controls, SWAP, Ph, RPh, `2*@+0.5`, `-@/2`, `pi*@` | 2 | -1.7262676502 | equal | -1.7262676502 | 1e-12 |

Reference solver (dense Jacobi to 7 qubits, Lanczos with full reorthogonalisation to 16) against
scipy `eigsh`:

| n | TFIM critical | Heisenberg periodic | 40 random 1-4 body terms | Time / RSS of the worst case |
|---|---|---|---|---|
| 8 | 1.5e-13 | 4.8e-14 | 1.2e-13 | 0.03 s / 3 MB |
| 12 | 1.2e-13 | 4.6e-14 | 3.1e-13 | 0.14 s / 6 MB |
| 14 | 2.5e-13 | 3.6e-14 | 2.1e-12 | 1.25 s / 33 MB |
| 16 | 1.8e-14 | 3.9e-14 | 3.7e-12 | 19.6 s / 243 MB |

Edge cases and invalid input (each run through the CLI):

| Input | Behaviour |
|---|---|
| `Z0 Z1 + 0.5*X0 X1`, `Z0*Z1`, `-X0 - 2*Y1*Z0`, `1e-3 Z2`, `- -Z0` | Parsed correctly. |
| Repeated terms (`Z0 + Z0 - X0`) | Summed correctly (-sqrt 5). |
| Identity only (`5*I`), lowercase (`z0`), `W0` | `No qubit indices found in Hamiltonian` (the original's message, kept). |
| `Z0Z1`, `Z0*0.5`, trailing `+`, `X0*Y0` (same qubit twice) | Clear error, no result file. |
| `1e400*Z0` | **Was:** NaN energies, `Absolute Error: NaNe+00`, nulls in JSON, exit 0. **Now:** `Coefficient out of range`. |
| `1.e-3*Z0` | **Was:** `Invalid Pauli term: e`. **Now:** 0.001. |
| `(0.5+1i)*Z0`, `1i*Z0` | **Was:** `Invalid Pauli term: (0.5`. **Now:** says complex coefficients are not supported because a Pauli sum needs real coefficients to be Hermitian. |
| `Z1000`, `Z25` | Refused (index has more than 3 digits / beyond 24 qubits). |
| Iterations 0 or `abc`, shots 0, input ends early | The original's warnings, no run. |
| Output path in a missing directory | Results printed, then `Could not save results to ...` on stderr, exit 0 (see 4.2). |
| MEASURE, NOISE, if/while, multi-qubit MATRIX, `H(@)`, `sqrt(@)` | Refused when the file loads, exit 1. |
| `Ry(1/@)` | Works; the angle at exactly `@ = 0` would silently be 0 (measure-zero, not reachable in practice). |
| Circuit with 31 qubits | `The circuit uses 31 qubits; at most 24 are supported`, exit 1. |

Reproducibility: the same input gives bit-identical JSON on every run and for any thread count.
The seed defaults to 42; `CLIQ_SEED=<n>` now changes the 8 starting points and the shot sample.

## 4. Issues found

### 4.1 Fixed (with tests, commits `80554f6`, `3e6cc18`)

| # | Severity | Issue | Reproduction | Fix |
|---|---|---|---|---|
| 1 | High | Overflowing coefficient gives NaN energies, garbage output, exit 0. | Hamiltonian `1e400*Z0` | Non-finite coefficients and an overflowing coefficient sum are refused. |
| 2 | Medium | Gradient by central differences: 2 x params energy evaluations per gradient, each a full circuit + Hamiltonian pass. 18 qubits, 54 params: 64 s per iteration; 20 qubits about 5 min. | `scale_q.py 1 18` | Adjoint differentiation (exact, about 3 state passes), Z-only terms folded into one diagonal, starts on threads. Table in section 5. |
| 3 | Medium | A Hamiltonian on qubits the circuit never touches silently caps the reachable energy. | Circuit `Ry(@) [0]`, Hamiltonian `Z18` gives +1 with no explanation | Warning on stderr naming the idle qubits. |
| 4 | Low | Above 16 qubits the `Analytical Energy` lines just vanish. | Any run with 17+ qubits | Prints `Analytical Energy: not computed above 16 qubits`. |
| 5 | Low | VQE cap was 20 qubits, while the rest of CLIQ allows 24. | `Z21` | Cap is now the shared 24 (feasible after fix 2; times in section 5). |
| 6 | Low | `1.e-3` misparsed; complex coefficients get a confusing message. | see section 3 | Fixed. |
| 7 | Low | Seed fixed at 42 with no way to vary it, so start-point sensitivity and shot noise could not be studied. | | `CLIQ_SEED` honoured; `seed` and `starts` written to the JSON. |

### 4.2 Open (not changed; decisions or minor)

| # | Severity | Issue | Note |
|---|---|---|---|
| 8 | Low | `iterations_used` is the sum over the 8 starts, so it can exceed `max_iterations` (cap 50, used 110). `energy_history` is the best start only. | The JSON now records `starts: 8`; renaming the field would break readers. |
| 9 | Low | A Hamiltonian error, a failed save, and input ending early all exit 0. | Kept because the recorded cases pin the original's exit codes; a script cannot tell success from failure by the exit code. Recommend exit 1 with a re-record. |
| 10 | Low | The banner prints `BLAS Optimization: ENABLED` and `SIMD Optimization: ENABLED`; neither is true. | Kept from the original shell (ADR-016). Recommend removing. |
| 11 | Info | Shot model: each non-identity term is sampled on its own with the full shot count, so the real budget is shots x terms; commuting terms are not grouped; the error bar uses the exact per-term variance. | Statistically sound (coverage test above) but optimistic about hardware cost. |
| 12 | Info | Optimiser: BFGS from 8 uniform random starts in [0, 2pi). Deep circuits with a small iteration cap land far from the ground state (10 qubits, 16 layers, 20 iterations: gap 7.7). Some problems stall in local minima (TFIM n=8, 3 layers: gap 0.097 even with 10,000 iterations). | Expected VQE behaviour (barren plateaus, local minima). Raise iterations, or use a problem-inspired ansatz. |
| 13 | Info | Lanczos reference: up to 250 steps with full reorthogonalisation; 16 qubits with a dense random Hamiltonian takes 20 s and 243 MB. Converged to 4e-12 in every test. | Fine at the 16-qubit limit. Going higher needs restarted Lanczos without stored basis. |
| 14 | Info | The slope of a non-linear angle expression (`1/@`) is a central difference (about 1e-10 accurate); linear forms are exact up to rounding. | Negligible. |
| 15 | Info | `validation-rs` is not linked by the CLI; it exports JNI symbols for the retired Java app. `is_vqe_compatible_gate` returns true for any name containing `r` (`"barrier"`, `"error"`), copied from Java. Its 4 tests pass. | Recommend deleting the crate (product decision, not done here). |

## 5. Scalability (measured)

### 5.1 Qubits

Periodic TFIM (2n terms), HEA with 1 layer (3n parameters), **1 iteration** per start, 8 starts,
100 shots. "Before" is the code at `80554f6`.

| Qubits | Params | Before: wall | After: wall | After: peak RSS | Reference |
|---|---|---|---|---|---|
| 4 | 12 | 0.00 s | 0.01 s | 3 MB | exact |
| 8 | 24 | 0.04 s | 0.01 s | 3 MB | exact |
| 12 | 36 | 0.46 s | 0.04 s | 7 MB | exact |
| 14 | 42 | 2.44 s | 0.19 s | 23 MB | exact |
| 16 | 48 | 12.9 s | 1.07 s | 91 MB | exact (Lanczos) |
| 17 | 51 | 28.3 s | 0.26 s | 37 MB | not computed |
| 18 | 54 | 64.1 s | 0.98 s | 72 MB | not computed |
| 19 | 57 | (est. 140 s) | 3.2 s | 142 MB | not computed |
| 20 | 60 | (est. 5 min) | 7.1 s | 282 MB | not computed |
| 21 | 63 | refused | 15.4 s | 530 MB | not computed |
| 22 | 66 | refused | 32.7 s | 1.06 GB | not computed |
| 23 | 69 | refused | 64.0 s | 1.60 GB | not computed |
| 24 | 72 | refused | 136 s | 1.67 GB | not computed |
| 25+ | | refused | refused: `26 qubits is beyond the supported 24` | | |

Time doubles per qubit from about 18 qubits on (memory bound). 16 qubits costs more than 17
because of the exact reference. At 23-24 qubits the 4 GiB state budget limits the run to 2-3
worker threads, so RSS flattens.

### 5.2 Full runs, before and after

| Case | Params | Iterations | Before | After | Speed-up | Energy before / after |
|---|---|---|---|---|---|---|
| TFIM n=8, 3 layers | 56 | 200 | 6.68 s | 0.07 s | 90x | -10.14037 / -10.14038 |
| TFIM n=12, 2 layers | 60 | 50 | 33.96 s | 0.27 s | 125x | -15.10410 / -15.10410 |
| TFIM n=16, 1 layer | 48 | 20 | 142.9 s | 2.16 s | 66x | -20.14528 / -20.14528 |
| TFIM n=10, 16 layers | 330 | 500 | stopped after more than 20 min | 2.70 s, 10 MB | over 400x | - / -12.68552 (exact -12.78491) |

The energies agree to the optimiser's tolerance (the paths differ slightly because the gradient
is now exact).

### 5.3 Depth, terms, iterations, threads (after)

| Sweep | Setting | Wall | Peak RSS | Note |
|---|---|---|---|---|
| Depth (n=10, TFIM, 20 iterations) | 1 / 4 / 16 / 64 layers = 30 / 90 / 330 / 1290 params | 0.05 / 0.05 / 0.13 / 0.67 s | 4 / 4 / 10 / 107 MB | BFGS keeps a params^2 inverse Hessian: 1290 params = 13 MB per start. |
| Terms (n=12, 40 random 1-4 body terms ... 20,000) | 10 / 100 / 1,000 / 5,000 / 20,000 | 0.12 / 0.19 / 1.13 / 4.98 / 23.4 s | 6-17 MB | Linear in terms; 20,000 terms parse and run fine. |
| Iterations (n=8, TFIM, 3 layers) | 10 / 50 / 200 / 1,000 / 10,000 | 0.02 / 0.02 / 0.05 / 0.17 / 0.22 s | 3 MB | Converged by about 1,000 (6,231 used in all); the cap of 10,000 is never limiting here. |
| Threads (n=18, 5 iterations, `CLIQ_THREADS`) | 1 / 2 / 4 / 8 | 6.46 / 3.48 / 2.25 / 2.97 s | 21 / 33 / 56 / 103 MB | Same energy to 12 digits. Memory bandwidth caps the gain at about 4 threads. |

Hot spots after the change: applying each gate to the state (`Sv::single`), the off-diagonal
Pauli terms (one pass over the state per term), and at 16 qubits the Lanczos reorthogonalisation.
Further safe options, not done: group off-diagonal terms by X mask; split a single large state across threads instead of only across
starts (helps at 22-24 qubits where only 2-3 starts fit in memory); cap threads at 4 by default.

## 6. Files

* `my-maven-project/rust/app/src/native/vqe.rs`: the changes and the tests.
* `my-maven-project/rust/app-cases/vx-expr*`: re-recorded.
* `docs/WALKTHROUGH.md`: VQE transcript (one iteration count, new JSON fields) and the 24-qubit rule.
