# 11. VQE: finding the lowest energy

[Contents](README.md) · Previous: [10. Noise and error correction](10-noise.md) · Next: [12. Chips and SWAPs](12-chips.md)

The **variational quantum eigensolver** (VQE) is one of the most promising uses of today's
small, noisy quantum computers: finding the lowest energy of a molecule or a material. This
chapter puts everything together: you write a circuit with knobs, and CLIQ turns the knobs to
find the energy.

## 11.1 Energy as a measurement

In physics, the energy of a system is given by its **Hamiltonian**, `H`. For qubits, a
Hamiltonian is a sum of **Pauli strings**: products of `X`, `Y` and `Z` on some qubits, each
with a number in front. For example

```text
H = −Z0 Z1 − X0 X1
```

The energy of a state is the **expectation value** `⟨H⟩`: the average you would get by
measuring each term many times. For one term it is easy to see:

* `⟨Z0⟩` is `(chance qubit 0 reads 0) − (chance it reads 1)`, between −1 and +1.
* `⟨Z0 Z1⟩` is `(chance the two agree) − (chance they disagree)`.
* `⟨X0⟩` is the same as `⟨Z0⟩` after an `H` on qubit 0 (measuring in the X basis, section 4.4).

So `−Z0 Z1` rewards qubits that agree in the Z picture, and `−X0 X1` rewards qubits that agree
in the X picture. The Bell pair `(|00⟩ + |11⟩)/√2` agrees in both, so its energy is
`−1 − 1 = −2`, the lowest possible.

## 11.2 The variational idea

Finding the lowest energy (the **ground energy**) exactly needs a matrix of size `2ⁿ × 2ⁿ`, far
too big for a large molecule. VQE does this instead:

1. Write a circuit with adjustable angles, called the **ansatz**: `Ry(@) [0]`, where `@` is a
   knob.
2. Prepare the state, measure the energy.
3. Let a classical optimiser turn the knobs to lower the energy, and repeat.

The **variational principle** guarantees that no state has an energy below the ground energy,
so the lowest value found is an upper bound, and it equals the ground energy when the ansatz
can make the ground state. Choosing a good ansatz is the art: enough knobs and entangling gates
to reach the ground state, but no more than needed.

## 11.3 VQE in CLIQ

Mark each knob with `@`. `cliq file.cliq --vqe` asks for the Hamiltonian, a maximum number of
iterations, a number of shots (for an extra "real hardware" estimate) and a file for the
results. The [Walkthrough, chapter 14](../docs/WALKTHROUGH.md#14-finding-the-lowest-energy-vqe-mode)
explains every question and the Hamiltonian syntax.

A first try at `−Z0 Z1 − X0 X1`, with one knob per qubit and no entangling gate:

[`examples/11-vqe/no-entanglement.cliq`](examples/11-vqe/no-entanglement.cliq):

```cliq
# Two knobs, no entanglement
Ry(@) [0]
Ry(@) [1]
```

```text
$ printf -- '-Z0 Z1 - X0 X1\n100\n1000\n/tmp/vqe-try.json\n' | cliq no-entanglement.cliq --vqe
=== VQE Mode ===
Circuit Analysis:
  Number of qubits: 2
  Number of parameters (@): 2
  Measurements found: ✓ No

Enter Hamiltonian (e.g., "Z0 Z1 + 0.5*X0 X1"):
> Number of iterations:
> Number of shots:
> Output JSON file:
> 
🚀 Starting VQE optimization...

=== VQE Final Results ===
Optimized Energy: -1.00000000
Analytical Energy: -2.00000000
Absolute Error: 1.00e+00
Relative Error: 50.000000%
Shot Estimate (1000 shots): -0.944000 ± 0.031964
Iterations: 41
Execution Time: 0 ms
Results saved to: /tmp/vqe-try.json
========================
```

The optimiser did its job, but the circuit could not do better than −1: the true lowest energy
(the "Analytical Energy") is −2. The missing piece is entanglement. That is exercise 11.1.

`cliq check` grades VQE exercises by running this same optimiser on your circuit and comparing
its best energy with the exact ground energy.

## 11.4 The hydrogen molecule

Chemists describe a molecule's electrons in **orbitals**, and a mapping such as Jordan-Wigner
or parity turns the electronic Hamiltonian into Pauli strings. For the hydrogen molecule H₂ at
its natural bond length, after removing symmetries, two qubits are enough:

```text
H = −1.0524 + 0.3979 Z0 − 0.3979 Z1 − 0.0113 Z0 Z1 + 0.1809 X0 X1
```

(in Hartree, the chemists' energy unit). Getting within **chemical accuracy**, 1.6 × 10⁻³
Hartree, of the ground energy is enough to predict how the molecule reacts. That is
exercise 11.2, and 11.3 is a small magnet model (the **transverse-field Ising chain**) that
needs a deeper ansatz.

## 11.5 VQE on a noisy machine

Real machines are noisy. Add `NOISE` lines and CLIQ shows both energies:

```cliq-vqe
NOISE DEP = 0.02
NOISE MEAS_ERROR = 0.02
Ry(@) [0]
CNOT [0,1]
Ry(@) [1]
```

With `cliq h.cliq --vqe --mitigate readout,zne`, the Hamiltonian `Z0 Z1 + 0.5*X0 X1 - 0.3*Z0`
and 4000 shots:

```text
Noisy Energy: -1.45330628
Ideal Energy (same angles): -1.58292522
Noise Gap: 0.12961894
Mitigated Energy: -1.556185 ± 0.028825
Clipped to [-1, 1]: Z0 Z1
```

The angles are almost right (their ideal energy is next to the true -1.583), but the noisy
machine reports -1.453. That noisy energy is the state's own: readout errors are not part of
it (the shot estimate, which measures as a machine would, includes them). Mitigation wins most of
the difference back. The last line says that `Z0 Z1` went past 1 and was cut back: that term is
the edge of the range, not a measurement, so trust the mitigated value less. More in the
[Walkthrough, chapter 14](../docs/WALKTHROUGH.md#146-noisy-vqe).

## Exercises

| Exercise | File | Task |
|---|---|---|
| 11.1 | [`11.1-two-magnets.cliq`](exercises/11-vqe/11.1-two-magnets.cliq) | Reach the ground energy −2 of `−X0 X1 − Z0 Z1`. |
| 11.2 | [`11.2-hydrogen.cliq`](exercises/11-vqe/11.2-hydrogen.cliq) | Reach the H₂ ground energy within chemical accuracy. |
| 11.3 | [`11.3-ising-chain.cliq`](exercises/11-vqe/11.3-ising-chain.cliq) | Three magnets in a field: a deeper ansatz. |

The Hamiltonian for each is written in the starter file. Try your circuit with `--vqe` first,
then check it.

## Where next

You have gone from a single `X` to a variational eigensolver. Some directions from here:

* **Ready-made ansatzes.** `cliq ansatz uccsd --electrons 2 --qubits 4` prints the chemistry
  circuit (UCCSD) for H₂, and `cliq ansatz qaoa --maxcut 0-1,1-2,2-0` prints a QAOA circuit for
  a graph problem; run either with `--vqe`. `cliq hamiltonian --openfermion file.txt` converts
  a Hamiltonian from OpenFermion. Other optimisers are `--optimizer lbfgs|cobyla|spsa`
  ([Walkthrough, chapter 14](../docs/WALKTHROUGH.md#14-finding-the-lowest-energy-vqe-mode)).
* **Run on a real quantum computer.** `cliq run file.cliq --device ionq:simulator` (free), or an
  IBM or Amazon Braket device, sends a circuit to the service, asks before it submits anything and
  prints the counts like `run 1000` does. `cliq run file.cliq --device ibm:ibm_fez --dry-run`
  first shows what would be sent, and `cliq estimate file.cliq` what it would cost
  ([Walkthrough, chapter 19](../docs/WALKTHROUGH.md#19-real-quantum-hardware)).
* **Export your circuits** to OpenQASM with `cliq file.cliq --to-qasm` and run them in Qiskit
  ([Walkthrough, chapter 17](../docs/WALKTHROUGH.md#17-working-with-other-tools-openqasm-and-json)).
* **Shor's algorithm** is phase estimation (chapter 9) applied to modular multiplication.
* **Quantum Computation and Quantum Information** by Nielsen and Chuang is the standard textbook
  for everything in this book and much more.

## Summary

* A Hamiltonian is a sum of Pauli strings; the energy of a state is its expectation value.
* VQE: an ansatz with knobs (`@`), an energy measurement, and a classical optimiser in a loop.
* The ansatz must be able to make the ground state: entangling gates and enough layers matter.
