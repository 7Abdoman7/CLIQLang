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
  - name: Abdelrahman Elsayed Ahmed
    orcid: 0000-0000-0000-0000 # TODO: replace with the author's ORCID
    affiliation: 1
affiliations:
  - name: TODO, affiliation, City, Country
    index: 1
date: 11 December 2026
bibliography: paper.bib
---

<!-- Draft for the Journal of Open Source Software. Before submitting: fill in the ORCID,
affiliation and research impact statement, check the AI usage disclosure, and build the PDF
with the openjournals/inara Docker image or the JOSS GitHub Action. -->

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
package environment and a library API. That is the right trade-off for research code but a
barrier for students and for quick experiments. CLIQ is for people who want to write a few lines
of circuit, see what every gate does to the state, and change the file and look again, with
nothing to install beyond one executable. Its target users are students and instructors in
introductory quantum computing courses, self-learners working through textbook circuits
[@Nielsen2010], and researchers who want a quick, scriptable check of a small circuit or a small
VQE problem without setting up a Python environment.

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

In VQE mode the energy $\langle\psi(\theta)|H|\psi(\theta)\rangle$ is computed exactly from the
statevector. The optimiser is BFGS with a backtracking line search [@Nocedal2006], driven by an
exact adjoint gradient [@Jones2020] whose cost does not grow with the number of parameters.
Eight seeded random starts run in parallel, with results independent of the thread count. The
reference ground energy comes from dense diagonalisation for small registers and the Lanczos
method [@Lanczos1950] up to 16 qubits. A shot-sampled estimate with its standard error is also
reported, and the full run is written to JSON.

CLIQ was first written in Java and later ported to Rust. The port was checked against 3,279
end-to-end cases recorded from the Java build (circuit file, prompt input, exact expected
output), which are replayed in continuous integration. Each intentional difference from the Java
behaviour is recorded as an architecture decision. Unit tests compare amplitudes with exact
values to $10^{-12}$ (a quantum Fourier transform against the discrete Fourier transform, GHZ
states and rotations), check the adjoint gradient against finite differences and the
parameter-shift rule, and test the statistics of the shot estimate. An independent numpy/scipy
audit of VQE mode is included in the repository.

# Research impact statement

TODO (author): describe realised or near-term use, for example courses or workshops where CLIQ
has been used, students or groups using it, and any work that cites or builds on it. JOSS asks
for concrete evidence here.

# AI usage disclosure

TODO (author): check and complete. Generative AI (Anthropic's Claude, through Claude Code) was
used to port the Java implementation to Rust, to write tests and documentation, and to draft
this paper. The port was validated against 3,279 cases recorded from the original program and
by independent numerical checks (unit tests against exact values and a numpy/scipy audit); the
author reviewed and approved each change.

# Acknowledgements

TODO (author).

# References
