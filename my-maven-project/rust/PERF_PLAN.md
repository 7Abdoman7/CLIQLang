# Faster simulation: plan

Roadmap item: multithreading and SIMD kernels, gate fusion, and a density-matrix mode for
exact noise. Rules that hold for every step: speed is measured with `frun`
(`printf 'frun\nexit\n' | cliq FILE.qasm`), amplitudes stay within 1e-12 of exact values, and
`cargo test` plus the replay cases (`rust-anything app replay`) keep passing.

## What the fast simulators do

| Simulator | What makes it fast |
|---|---|
| qsim | Fuses neighbouring gates into dense blocks of up to *f* qubits (f = 2–3 for few threads, 4 for many), then applies each block with AVX/FMA kernels over a float32 state, OpenMP across the state. Fusion cuts the number of passes over memory, which is the real cost at 20+ qubits. |
| Qulacs | Hand-written AVX2 kernels per gate kind; gates that need no matrix-vector product (diagonal, permutation such as CNOT/CZ/X) get their own loops; OpenMP over the loop. |
| Qiskit Aer | Cost-based fusion, on from 14 qubits, blocks of up to 5 qubits; OpenMP above a qubit threshold (14); a separate `density_matrix` method that holds half as many qubits. |
| QuEST | OpenMP/MPI over the state; a density matrix is stored as a 2N-qubit state vector, so a gate U on qubit q is U on q and conj(U) on q+N, and channels (Kraus maps) become superoperators applied the same way. |
| Rust | `std::simd` is still nightly-only, so it cannot be used on stable CI. `std::arch` intrinsics with `#[target_feature(enable = "avx2,fma")]` and runtime detection are stable; loops over contiguous runs auto-vectorise. `rayon` gives a work-stealing pool whose per-task cost is small enough to use per gate. |

Where CLIQ stands (single thread): every gate is one full pass over 2^n amplitudes, the loop
visits all 2^n indices and tests the control and target bits on each, and it also writes a
`present` flag per amplitude (needed only for amplitude damping). At 24 qubits one pass is
about 20 ms, which is close to memory bandwidth, so the remaining wins are fewer passes
(fusion), skipping indices a gate does not touch, and more cores.

## Status

All six steps are done (ADR-058). Two changes from the order below: fusion came before SIMD,
because without fusion every gate is a pass over memory and wider arithmetic cannot help; and
SIMD went into the fused block kernel, the only one that is limited by arithmetic. One step
was added: `frun` below 20 qubits no longer copies the state after every step (see the
optional item at the end). Measured results are in `benchmarks/RESULTS.md`.

## Steps, in order

1. **Kernels.** New `kernels.rs`: loops that enumerate only the indices a gate touches (insert
   the target and control bits into a counter instead of testing every index), separate
   diagonal, X-like (permutation) and dense 2×2 paths, contiguous inner loops so LLVM
   vectorises them. `present` is updated only when the circuit has amplitude damping (the
   only reader). Same arithmetic per amplitude, so results stay bit-for-bit the same.
2. **Multithreading.** `rayon` (the first dependency), used from 14 qubits up, splitting the
   index range into chunks. `CLIQ_THREADS` (already read by VQE) sets the count; 1 runs the
   plain loop. Results do not depend on the thread count.
3. **SIMD.** An AVX2+FMA build of the dense kernels picked at run time on x86_64; the plain
   loop elsewhere (Apple Silicon gets NEON by auto-vectorisation). FMA changes the last bit
   of rounding, so this step is checked against the 1e-12 rule and the replay cases.
4. **Gate fusion.** (a) `frun` already groups runs of one-qubit gates on one qubit; multiply
   each group into one 2×2 matrix and apply it once. (b) Where no per-step history is kept
   (`frun`, the one-shot `--json` run), fuse neighbouring unitary
   gates into dense blocks of up to 4–5 qubits (qsim's greedy rule), never across a
   measurement, condition, loop jump or noise. The step counter `frun` reports is kept.
5. **Density-matrix mode.** `--density` (with `--json`, `--expect`): ρ held as a 2N-qubit
   vector and evolved with the same kernels; noise as exact channels instead of sampled
   trajectories (depolarizing, fidelity, phase flip, bit flip as Pauli channels, amplitude
   damping as the standard Kraus channel, readout error applied to the probabilities).
   Up to 13 qubits (1 GB). Circuits whose `if`/`while` depend on measurements are refused
   (a density matrix has no single outcome to branch on); plain measurements dephase.
6. **Check and document.** Accuracy against Aer (1e-12), replay, `frun` benchmarks at 1
   thread and all threads, an ADR in DECISIONS.md, README and RESULTS.md updates.

Optional later (done): `frun` below 20 qubits clones the whole state after every step for `back`;
storing checkpoints and replaying would remove most of that cost and memory.
