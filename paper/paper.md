---
title: 'CLIQ: a quantum circuit language, statevector simulator and VQE runner for the command line'
tags:
  - Rust
  - quantum computing
  - quantum circuits
  - statevector simulation
  - variational quantum eigensolver
  - education
authors:
  - given-names: Abdelrahman E.
    surname: Ahmed
    orcid: 0009-0009-1618-2404
    affiliation: "1"
affiliations:
  - name: Alexandria University, Alexandria, Egypt
    index: 1
    ror: 00mzz1w90
date: 12 December 2026
bibliography: paper.bib
---

# Summary

CLIQ is a small domain-specific language for quantum circuits together with a statevector
simulator, an interactive prompt for stepping through a circuit gate by gate, and a variational
quantum eigensolver (VQE) [@Peruzzo2014; @McClean2016] mode, distributed as a single native
binary written in Rust. A circuit is a plain text file with one gate per line
(`X [0] [1]` is a CNOT with control 0 and target 1), plus constants, macros, loops, measurement,
classical control on measured bits, user-defined matrix gates, oracles and noise channels.
Running `cliq bell.cliq` opens a `cliq>` prompt where the user moves forward and backward
through the circuit and sees the state vector in Dirac notation, marginal probabilities, sampled
counts and a drawing of the circuit after each step. Running `cliq ansatz.cliq --vqe` treats
each `@` in the circuit as a parameter, minimises the exact energy of a Pauli-sum Hamiltonian,
and compares the result with the exact ground energy.

# Statement of need

Learning quantum computing with today's main tools means first learning a host language, a
package environment and a library API. That is the right trade-off for large research codes, but
it is a barrier for students and it slows down quick experiments: on the benchmark machine
described below, importing Qiskit and Qiskit Aer takes 0.67 s and importing Cirq 2.7 s before a
single gate is simulated, while the `cliq` binary starts in 2 ms. CLIQ is for people who want to
write a few lines of circuit, see what every gate does to the state, change the file and look
again, with nothing to install beyond one executable.

Its target users are students and instructors in introductory quantum computing courses,
self-learners working through textbook circuits [@Nielsen2010], and researchers who need a
quick, scriptable and exact check of a small or medium circuit or VQE problem. For that last
group CLIQ reads and writes OpenQASM 2.0 and 3.0 [@Cross2022] using Qiskit's gate matrices
(global phase included), writes results as JSON with full-precision expectation values, and has
a Python package with converters from Qiskit and Cirq circuits, so a result from another
toolchain can be cross-checked number by number with an independent simulator.

# State of the field

Qiskit [@Qiskit2024], Cirq [@Cirq] and PennyLane [@PennyLane] are Python libraries with large
ecosystems, hardware access and many simulators; QuEST [@QuEST2019] is a
high-performance simulator driven from C; OpenQASM [@Cross2022] is a circuit
interchange format rather than an interactive tool. CLIQ does not compete with them on scale,
hardware access or breadth. It differs in three ways: the language is self-contained and
readable without a host language, the primary interface is an interactive step-through of the
state, and the whole tool is one dependency-free binary for Linux, macOS and Windows. Quirk
[@Quirk] shares the goal of making state evolution visible, but is a browser drag-and-drop
editor rather than a text language with loops, macros and classical control.

# Software design

The simulator stores the full state of up to 24 qubits as complex f64 amplitudes. A gate
updates only the amplitudes it touches (pairs for single-qubit gates, groups of $2^k$ for a
$k$-qubit matrix gate), skipping those whose control bits are not set, so no $2^n \times 2^n$
matrix is ever formed. Noise channels (depolarising, gate fidelity, amplitude damping, phase
flip, bit flip and readout error) are sampled as stochastic trajectories from a seeded generator,
so runs are repeatable.

For big states, consecutive gates are fused into blocks of up to five qubits and applied in one pass
with AVX2/FMA kernels on a thread pool. Noise can instead be applied exactly on a density matrix
(up to 13 qubits), and two further backends, a stabilizer tableau and a matrix product state,
run Clifford circuits of thousands of qubits and low-entanglement circuits of hundreds. A circuit
can also be sent to IBM Quantum, IonQ or Amazon Braket after a dry run that shows what would be
sent; that path is tested against mock servers and has been run on IonQ's cloud simulator.

In VQE mode the energy $\langle\psi(\theta)|H|\psi(\theta)\rangle$ is computed exactly from the
statevector. The optimiser is BFGS with a backtracking line search [@Nocedal2006], driven by an
exact adjoint gradient [@Jones2020] whose cost does not grow with the number of parameters.
Eight seeded random starts run in parallel, with results independent of the thread count. The
reference ground energy comes from dense diagonalisation for small registers and the Lanczos
method [@Lanczos1950] up to 16 qubits. A shot-sampled estimate with its standard error is also
reported, and the full run is written to JSON.

CLIQ was first written in Java and later ported to Rust. The port was checked against 3,323
end-to-end cases (circuit file, prompt input, exact expected output), 3,279 of them recorded from
the Java build and the rest added since, which are replayed in continuous integration. Each intentional difference from the Java
behaviour is recorded as an architecture decision. Unit tests compare amplitudes with exact
values to $10^{-12}$ (a quantum Fourier transform against the discrete Fourier transform, GHZ
states and rotations), check the adjoint gradient against finite differences and the
parameter-shift rule, and test the statistics of the shot estimate. An independent numpy/scipy
audit of VQE mode is included in the repository.

Performance was measured against Qiskit Aer [@Qiskit2024], Cirq [@Cirq], qsim [@qsim] and
Qulacs [@Qulacs2021] on the same OpenQASM files (GHZ, QFT, random and VQE-ansatz circuits of
4 to 24 qubits, median of three runs on an Intel i7-12700H laptop), with CLIQ run through its
prompt's `frun` command, which executes the circuit without printing. On one thread, counting the
whole process, CLIQ was the fastest of the five tools on every circuit and size (random 24-qubit
circuit: 3.5 s, against 13.9 s for Aer, 13.6 s for Qulacs and 46 s for Cirq; QFT on 24 qubits:
2.5 s, against 7.4 s for Aer) and had the smallest peak memory at 20 to 24 qubits (261 MB at
24 qubits on the random circuit, against 335 MB for Aer). Measuring the simulation alone, qsim,
which works in single precision, is ahead on the random circuits from 20 qubits (2.15 s against
3.4 s at 24 qubits); CLIQ is ahead of Aer, Qulacs and Cirq. On all 20 threads CLIQ runs the
24-qubit random circuit in 1.8 s, against 4.9 s for Aer. Every CLIQ result agreed with Aer to
$5 \times 10^{-13}$ on every checked observable. The harness, raw data and full tables are in
`benchmarks/` and can be rerun with one command.

# Research impact statement

CLIQ is a young project, so this statement is about near-term significance, backed by material
in the repository that others can check and reuse.

* **Teaching material that is ready to use.** The repository includes an eleven-chapter course
  (`book/`) that goes from a single qubit through superposition, phase, measurement,
  entanglement, teleportation, oracles, Grover search, the quantum Fourier transform and noise
  to VQE. It has 33 exercises in which the learner writes the circuit, and `cliq check` grades
  each attempt automatically against the expected state or statistics, so an instructor can use
  it for a course or a lab without writing a grader.
* **Reproducible, verified benchmarks.** `benchmarks/run.py` compares CLIQ with four widely used
  simulators on shared OpenQASM files, checks every result against Qiskit Aer, and records the
  machine, library versions and every repeat. It also documented interoperability problems in
  other tools' OpenQASM importers (for example, Cirq's importer rejects the `cp` gate and
  Qulacs' converter does not support `cu1` and drops gates written on the same line), which is
  useful to anyone exchanging circuits between these libraries.
* **Interoperability and validation.** OpenQASM 2.0/3.0 input and output, JSON results, and a
  Python package with Qiskit and Cirq converters let CLIQ act as an independent second simulator
  in other projects' test suites. The implementation is checked by 3,323 recorded end-to-end
  cases, unit tests against exact values and an independent numpy/scipy audit of VQE mode, all
  run in continuous integration.
* **Community readiness.** CLIQ is MIT-licensed, has tagged releases with prebuilt binaries for
  Linux, macOS and Windows, and builds with `cargo install` from source.

# AI usage disclosure

Generative AI (Anthropic's Claude Opus models, through Claude Code, 2026) was used to port the
original Java implementation to Rust, to write tests, the benchmark harness, the Python bindings,
the course book and documentation, and to draft this paper. The author designed the language and
the original Java implementation, directed the work, and reviewed and approved each change. The
correctness of AI-assisted code was checked by replaying 3,323 recorded cases (3,279 of them
from the original Java program), by unit tests against exact analytic values, by an independent
numpy/scipy audit of VQE mode, and by comparing every benchmark result with Qiskit Aer. The text of this paper was
reviewed and edited by the author, and every number in it was taken from the repository's
recorded results.

# Acknowledgements

This work received no specific funding.

# References
