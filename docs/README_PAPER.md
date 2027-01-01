# CLIQ: a quantum circuit language and simulator for the command line

CLIQ is a small domain-specific language for quantum circuits, a statevector simulator that runs
them, an interactive prompt for stepping through a circuit gate by gate, and a VQE mode that
optimises a parameterised circuit against a Hamiltonian. It is a single native binary written in
Rust, released under the MIT license. Source: <https://github.com/7Abdoman7/CLIQLang>.

This page is the overview for readers coming from the paper (`docs/PAPER_DRAFT.md`,
`paper/paper.md`). The user guide is [`docs/WALKTHROUGH.md`](WALKTHROUGH.md).

## What it does

* **Language.** Gates (`H X Y Z S T`, `Rx Ry Rz Ph RPh`, `SWAP`, user `MATRIX` gates on any
  number of qubits, `ORACLE`), any number of controls, qubit ranges, `DEFINE` constants,
  `MACRO`s, `WITH` blocks, `for` / `while` loops with `break` / `continue`, `MEASURE` and
  classical `if` / `while` on measured bits (`and`, `or`, `&&`, `||`, `!=`).
* **Simulator.** Dense statevector in f64 (complex double precision) up to 24 qubits, plus a
  density-matrix mode for exact noise (`--density`, up to 13 qubits), a stabilizer backend and a
  matrix product state backend (`--backend stabilizer|mps`) for bigger circuits. Each gate
  updates only the amplitudes it touches (pairs, or groups of 2^k for a k-qubit `MATRIX` gate);
  no full-size matrices are built.
* **Interactive prompt.** `forward` / `backward` (up to 19 qubits) through the circuit, `run`, `run <shots>` for
  measurement counts, `state`, marginal probabilities (`show 0,2`), `draw` (a wrapped, coloured
  circuit diagram), `recompile` after editing the file.
* **Noise.** On every qubit of a gate, after it (for every gate, or by gate and qubit): depolarising (`DEP`), gate fidelity (`FID`), amplitude damping (`DAMP`),
  phase flip (`PHASEFLIP`), bit flip (`BITFLIP`), and readout error (`MEAS_ERROR`), sampled as
  stochastic trajectories. `CLIQ_SEED` makes runs repeatable.
* **VQE.** `cliq ansatz.cliq --vqe`, where each `@` in the circuit is a parameter. CLIQ asks for
  a Hamiltonian as a sum of Pauli strings (`Z0 Z1 + 0.5*X0 X1`), an iteration cap, a shot count
  and an output file. It minimises the exact f64 energy with BFGS on an exact adjoint gradient from
  8 seeded random starts run in parallel, compares the result with the exact ground energy (dense
  diagonalisation up to 7 qubits, Lanczos up to 16), reports a shot-sampled estimate with its
  standard error, and writes energies, parameters, history and the final circuit to JSON.
  L-BFGS, COBYLA and SPSA are available (`--optimizer`), `cliq ansatz uccsd|qaoa` prints
  chemistry and MaxCut circuits, and `cliq hamiltonian --openfermion` reads OpenFermion text.
* **Interoperability.** OpenQASM 2.0 and 3.0 import and export with Qiskit's gate matrices,
  `--json` and `--expect` for one-shot runs and exact Pauli expectation values, and a Python
  package (`python/`) with Qiskit and Cirq converters.
* **Real hardware.** `cliq run FILE --device ibm:...|ionq:...|braket:...` sends a circuit to IBM
  Quantum, IonQ or Amazon Braket through their REST APIs. It checks the circuit, shows what would
  be sent (`--dry-run`), and asks before it submits. `cliq estimate` gives simulator and
  hardware cost estimates. This path is tested against mock servers and has been run on IonQ's
  cloud simulator, not yet on IBM Quantum or Amazon Braket.
* **Tools.** A language server (`cliq lsp`), a VS Code extension, a WebAssembly
  [playground](https://cliqlang.org/playground/), a [guide book](https://cliqlang.org/#/learn) with 37 exercises graded by `cliq check`, and `cliq tokens|stats|explain|doctor`.

## What it does not do

To correct claims made by earlier drafts of this page:

* CLIQ is open source (MIT). It is not distributed as a closed-source JAR, and it does not need
  Java. The original Java implementation was retired after the Rust port
  (`my-maven-project/rust/DECISIONS.md`, ADR-047 to ADR-049).
* It does not use ND4J or BLAS, and it has no GPU support. Large states use hand-written AVX2/FMA kernels, gate fusion and all CPU cores (see "Speed" in the README).
* VQE mode has no error mitigation (no Richardson extrapolation), and it refuses circuits with
  `NOISE` (the energy of a noisy trajectory is not defined), `MEASURE` or `if`/`while` blocks.
* Benchmarks against other simulators are in [`benchmarks/RESULTS.md`](../benchmarks/RESULTS.md),
  with the machine, library versions and every repeat. The VQE timings in
  [`docs/VQE_AUDIT.md`](VQE_AUDIT.md) are measured separately.

## Install

Prebuilt binaries for Linux x86_64, macOS (Apple Silicon and Intel) and Windows x86_64 are on the
[Releases page](https://github.com/7Abdoman7/CLIQLang/releases). With Rust installed:

```bash
cargo install --git https://github.com/7Abdoman7/CLIQLang cliq
```

## A first circuit

```text
# bell.cliq
H [0]
X [0] [1]          # GATE [controls] [targets]; a single list is targets only
```

```text
$ cliq bell.cliq
cliq> run
...
  |00⟩ : 0.7071 (P = 0.500000)
  |11⟩ : 0.7071 (P = 0.500000)
```

## A VQE run

```text
# ansatz.cliq
Ry(@) [0]
Ry(@) [1]
X [0] [1]
Ry(@) [0]
Ry(@) [1]
```

```text
$ cliq ansatz.cliq --vqe
Enter Hamiltonian (e.g., "Z0 Z1 + 0.5*X0 X1"):
> Z0 Z1 + 0.5*X0 X1
Number of iterations:
> 100
Number of shots:
> 1000
Output JSON file:
> out.json

=== VQE Final Results ===
Optimized Energy: -1.50000000
Analytical Energy: -1.50000000
...
```

## How correctness is checked

* 3,323 recorded end-to-end cases (circuit file, prompt input, exact expected output) replayed on
  every push; they were first recorded from the Java implementation, and every intentional
  difference since is recorded in `my-maven-project/rust/DECISIONS.md`.
* Unit tests, including statevector precision against exact values to 1e-12 (QFT against the
  DFT, GHZ, rotations), adjoint gradients against finite differences and parameter shift, and
  statistical tests for shot estimates.
* An independent numpy/scipy audit of VQE mode: [`docs/VQE_AUDIT.md`](VQE_AUDIT.md).

## License

MIT, see [`LICENSE`](../LICENSE).
