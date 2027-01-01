# CLIQ: a small language, statevector simulator and VQE runner for the command line

*Long-form draft. The short submission version for the Journal of Open Source Software is
[`paper/paper.md`](../paper/paper.md). Everything stated here describes the current Rust
implementation (MIT license); claims from earlier drafts about a closed-source JAR, ND4J/BLAS,
GPU acceleration and Richardson extrapolation were wrong for this code and have been removed.*

## Abstract

CLIQ is an open-source (MIT) domain-specific language for quantum circuits together with a
statevector simulator, an interactive stepping prompt and a variational quantum eigensolver
(VQE) mode, shipped as one native binary written in Rust. A circuit is a plain text file with
one gate per line, plus constants, macros, loops, measurement and classical control. The
simulator holds the full state in complex double precision (f64) up to 24 qubits. The prompt
lets a user step forward and backward through a circuit and inspect the state, marginal
probabilities, sampled counts and a drawing at each step. VQE mode treats every `@` in the
circuit as a parameter, minimises the exact energy of a Pauli-sum Hamiltonian with BFGS on an
exact adjoint gradient, and checks the result against exact diagonalisation. The behaviour is
pinned by 3,323 recorded end-to-end cases, unit tests that compare amplitudes with exact values
to 1e-12, and an independent numpy/scipy audit of the VQE numerics.

## 1. Introduction

Most quantum programming today happens in Python libraries such as Qiskit, Cirq and PennyLane,
or in circuit formats such as OpenQASM. They are powerful, but a newcomer has to learn a host
language, a package environment and an API before seeing a single amplitude. CLIQ takes the
other route: a circuit is a short text file, the tool is one executable, and the main way of
using it is to step through the circuit and watch the state change.

CLIQ is aimed at three uses:

* **Teaching and self-study.** Stepping forward and backward, with the state vector printed in
  Dirac notation after each gate, makes superposition, entanglement, phase kickback and
  measurement collapse visible. The repository has 29 graded examples, from a coin flip to
  teleportation, Grover search and noisy GHZ states.
* **Quick experiments.** Loops, macros, classical control on measured bits, user-defined
  matrix gates and noise models are enough to write small algorithms without leaving the shell.
* **Small VQE studies.** A parameterised ansatz is the same file with `@` in place of angles;
  the VQE mode reports the optimised energy, the exact ground energy, a shot-sampled estimate
  and a JSON record of the run.

CLIQ began as a Java program and was ported to Rust. The port was validated case by case
against recordings of the Java build and then replaced it; every place where the Rust version
intentionally differs (bug fixes, a rebuilt VQE, a new circuit drawing, f64 amplitudes) is
recorded as an architecture decision record (ADR) in `my-maven-project/rust/DECISIONS.md`.

## 2. The language

```text
# Gates: GATE [controls] [targets]; a single list means targets only
H [0]
X [0] [1]                 # CNOT
X [0,1] [2]               # Toffoli
Rx(pi/2) [2]              # rotations take an angle in radians
SWAP [] [0,1]
H [range(0,3)]            # qubits 0, 1, 2

DEFINE THETA = pi/4
Ry(THETA) [0]

MACRO BELL [a, b]:
    H [a]
    X [a] [b]
end
BELL [2, 3]

MATRIX: Half = [1/sqrt(2) 1/sqrt(2), 1/sqrt(2) -1/sqrt(2)]
Half [1]

MEASURE [0]
if [0] == 1 and [1] != 1:
    X [1]
endif

for i [range(3)]:
    H [i]
endfor

ORACLE [0,1] [2] b[01,10] # flip qubit 2 when the inputs are 01 or 10
NOISE BITFLIP = 0.1
```

* **Gates.** `H X Y Z S T`, `Rx Ry Rz` (rotations), `Ph` (global phase) and `RPh` (relative
  phase), `SWAP`, any number of control qubits on any gate, gates on several targets at once,
  and `MATRIX:` gates defined by a 2^k x 2^k complex matrix whose entries may be expressions
  (`pi`, `sqrt`, `exp`, `cos`, `sin`, `i`).
* **Structure.** `DEFINE` constants, `MACRO`s with qubit arguments, `WITH` blocks for local
  names, `for` loops over counts, ranges and lists, `while` loops, `break` and `continue`.
* **Measurement and classical control.** `MEASURE` collapses qubits and records the outcome;
  `if` and `while` test measured bits with `==`, `!=`, `and`/`&&`, `or`/`||` and parentheses.
* **Oracles.** `ORACLE [inputs] [output] b[...]` flips the output for the listed bit patterns.
* **Errors.** Load-time errors are reported before anything runs.

## 3. Simulator

The state of an n-qubit register is a vector of 2^n complex amplitudes, each a pair of f64
values. A gate updates only the amplitudes it touches: a single-qubit gate visits 2^(n-1) pairs,
skipping pairs whose control bits are not all set, and a k-qubit `MATRIX` gate visits groups of
2^k. No 2^n x 2^n matrix is ever formed. Registers up to 24 qubits are accepted (256 MiB of
amplitudes); the interactive prompt keeps an undo history, of at most 1 GiB, for registers below
20 qubits.

Earlier versions stored amplitudes in f32, inherited from the Java `Complex` class. Switching to
f64 (ADR-055) cut the rounding error per gate from about 6e-8 to about 1e-16. Unit tests check a
3-qubit QFT against the discrete Fourier transform on every basis state, a GHZ state, `Rx`,
`Ry` and `Rz` at several angles, and a chain of 1,000 small rotations, all to 1e-12.

Measurement draws from a seeded generator (`CLIQ_SEED`), so runs can be repeated exactly.
`run <shots>` prints the counts of many runs: it samples the final state when the circuit has no
measurement and no noise, and otherwise runs the whole circuit, blocks included, once per shot.

## 4. Interactive prompt

`cliq file.cliq` loads the circuit and opens a `cliq>` prompt with `forward`, `backward`,
`run`, `run <shots>`, `frun`, `rrun`, `state`, `show <qubits>` (marginal probabilities),
`draw [width]`, `recompile`, `reset`, `help` and `exit`. `draw` renders the whole circuit with
box-drawing characters, wraps it to the terminal width, marks steps not yet applied, and
colours gate families when the output is a terminal.

## 5. Noise

`NOISE` lines set error channels (for every gate, or by gate and qubit), applied as stochastic trajectories on every qubit of a gate
(targets and controls), after the gate:
depolarising (`DEP`), gate fidelity (`FID`), amplitude damping (`DAMP`), phase flip
(`PHASEFLIP`), bit flip (`BITFLIP`), and readout error (`MEAS_ERROR`, which flips the reported
measurement result but not the state). Each applied error is printed while stepping, so its
effect can be followed. The average over the trajectories is the density matrix that `--density`
computes. With `--json`, noise and measurement both draw from `--seed`; at the prompt noise draws
from a generator with a fixed seed, so a noisy circuit repeats.

## 6. VQE mode

`cliq ansatz.cliq --vqe` reads a circuit in which each `@` is a parameter (`Ry(@)`,
`Rz(2*@+0.5)`; loops and macros give one parameter per expanded gate). It then prompts for:

1. a Hamiltonian as a sum of weighted Pauli strings, e.g. `Z0 Z1 + 0.5*X0 X1` or `-1.05*Z0*Z1`;
2. an iteration cap per optimiser start;
3. a shot count for the sampled estimate;
4. an output JSON file.

The energy ⟨ψ(θ)|H|ψ(θ)⟩ is computed exactly from the f64 statevector; Z-only terms share one
diagonal. The default optimiser is BFGS (L-BFGS, COBYLA and SPSA are options, `--optimizer`) with an Armijo backtracking line search, driven by an exact
adjoint gradient (one forward and one backward sweep per gradient, independent of the parameter
count). Eight seeded random starts run in parallel on worker threads (`CLIQ_THREADS`), and the
result does not depend on the number of threads. The reference ground energy comes from dense
diagonalisation up to 7 qubits and Lanczos up to 16. The shot estimate samples each Pauli term in
its own eigenbasis and reports the standard error. The JSON file holds the energies, the
optimised parameters, the optimisation history and the final circuit with angles filled in.

With `NOISE`, VQE mode refines the angles on the energy of the density matrix (up to 13 qubits;
readout errors are not part of that energy), and `--mitigate` adds a readout-inverted or
zero-noise-extrapolated estimate. It refuses `MEASURE` and `if`/`while` blocks.

## 7. Validation

* **Recorded cases.** 3,323 end-to-end cases, each a circuit file, prompt input and the exact
  expected output and exit code, are replayed on every push. They were first recorded from the
  Java implementation; cases whose output changed on purpose were re-recorded with the reason in
  an ADR (for example, ADR-055 lists the 19 cases whose printed digits changed with f64).
* **Unit and integration tests.** 346 Rust tests, including amplitude precision (Section 3), adjoint gradient against
  central differences (1e-7) and the parameter-shift rule (1e-12), variationality and
  normalisation over 200 random angle sets, thread-count independence, and the statistics of the
  shot estimate (unbiased, correct variance, 95% interval coverage over 2,000 seeds).
* **Independent audit.** `docs/VQE_AUDIT.md` compares VQE mode with numpy/scipy on 17 problems:
  reference energies agree to 1e-12, optimised energies agree with an independent simulation of
  the final circuit to 1e-9, and known results are reproduced (Heisenberg rings, the periodic
  transverse-field Ising model, H2 at -1.857275).

## 8. Performance

Measured numbers are in `docs/VQE_AUDIT.md`, Section 5 (single machine, release build). For
example, one VQE iteration on an 18-qubit transverse-field Ising ansatz with 54 parameters takes
about 1 s, and run time roughly doubles per added qubit from about 18 qubits, where the
statevector no longer fits in cache. We make no comparative performance claims against other
simulators.

## 9. Limitations and future work

* The default simulator is a dense statevector: memory grows as 2^n, and the limit is 24 qubits.
  Two other backends go further for restricted circuits: a stabilizer tableau (Clifford gates
  only, thousands of qubits) and a matrix product state (little entanglement, tens to hundreds
  of qubits). Both take `NOISE` as sampled histories; the tableau only Pauli errors and resets.
* Noise is sampled per trajectory by default. `--density` evolves the density matrix for exact
  noise, up to 13 qubits.
* OpenQASM 2 and 3 import and export exist (`--qasm`, `--to-qasm`, `--to-cliq`); `reset`, `for`,
  classical variables and timing are not read.
* Hardware: `cliq run ... --device` submits to IBM Quantum, IonQ and Amazon Braket. It is tested
  against mock servers and has been run on IonQ's cloud simulator; `if`/`while` and `NOISE` are not sent to devices.
* VQE with noise: at most 13 qubits. Optimisers are BFGS, L-BFGS, COBYLA and SPSA.
* The language has no functions with return values and no classical variables beyond measured
  bits and loop indices.

## 10. Availability

* Source: <https://github.com/7Abdoman7/CLIQLang> (MIT).
* Binaries: GitHub Releases, for Linux x86_64, macOS arm64 and x86_64, and Windows x86_64.
* From source: `cargo install --git https://github.com/7Abdoman7/CLIQLang cliq`.
* Documentation: `README.md`, `docs/WALKTHROUGH.md`, `docs/examples/`.

## References

1. Peruzzo, A. et al. A variational eigenvalue solver on a photonic quantum processor.
   *Nature Communications* 5, 4213 (2014).
2. McClean, J. R. et al. The theory of variational hybrid quantum-classical algorithms.
   *New Journal of Physics* 18, 023023 (2016).
3. Jones, T. and Gacon, J. Efficient calculation of gradients in classical simulations of
   variational quantum algorithms. arXiv:2009.02823 (2020).
4. Nocedal, J. and Wright, S. J. *Numerical Optimization*, 2nd ed. Springer (2006).
5. Cross, A. et al. OpenQASM 3: A broader and deeper quantum assembly language.
   *ACM Transactions on Quantum Computing* 3(3), 12 (2022).
6. Nielsen, M. A. and Chuang, I. L. *Quantum Computation and Quantum Information*.
   Cambridge University Press (2010).
