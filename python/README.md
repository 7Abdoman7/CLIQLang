# CLIQ for Python

Run [CLIQ](https://github.com/7Abdoman7/CLIQLang) circuits, OpenQASM programs, and Qiskit or
Cirq circuits on CLIQ's statevector simulator from Python and Jupyter. The simulator is the
same Rust code as the `cliq` command, so a run with the same seed gives the same state, counts
and expectation values as `cliq FILE --json --seed N`.

The package is named `cliq-lang` (the name `cliq` on PyPI belongs to an unrelated project) and
is imported as `cliq`.

```bash
pip install cliq-lang
```

To build it from a checkout instead (needs Rust):

```bash
cd python
pip install maturin
maturin develop --release        # or: pip install .
```

## Quick start

```python
import cliq

bell = cliq.Circuit("""
H [0]
X [0] [1]
""")

r = bell.run(shots=1000, seed=7)
r.counts                 # {'00': 498, '11': 502}
r.statevector            # array([0.707+0j, 0, 0, 0.707+0j])
r.probabilities          # array([0.5, 0. , 0. , 0.5])
r.expectation("Z0 Z1")   # 1.0
r.seed                   # 7 (without seed=, the one it picked, to repeat the run)
```

Every function takes a `cliq.Circuit`, CLIQ source text, a path to a `.cliq` or `.qasm`
file, or a Qiskit / Cirq circuit:

```python
cliq.run("bell.cliq", shots=100)             # -> cliq.Result
cliq.statevector("grover.qasm")              # -> numpy array
cliq.probabilities(src)                      # -> numpy array
cliq.expectation(src, "Z0 Z1 + 0.5*X0")      # -> float
cliq.expectation(src, ["ZZ", "XX"])          # -> [float, float]
```

### Results

`cliq.run(circuit, shots=None, seed=None, expect=None, bit_order="q0-left")` runs the
circuit once from |0...0> (with its measurements and noise) and, with `shots`, samples that
many fresh runs. The `Result` has:

| attribute | what it is |
|---|---|
| `statevector`, `probabilities` | numpy arrays of the final state |
| `marginals` | `(qubits, 2)` array, row `q` is `[P(q=0), P(q=1)]` |
| `measured` | `{qubit: value}` for the `MEASURE`s the run made |
| `counts`, `memory` | shot counts and every shot's bitstring |
| `marginal_counts` | `(qubits, 2)` array of per-qubit counts over the shots |
| `expectations` | `{observable: value}` for `expect=` |
| `seed`, `qubits`, `shots`, `bit_order`, `warnings` | as named |

and methods `expectation(obs, terms=False)`, `distribution(qubits=None)` (probabilities as
`{bitstring: p}`, optionally on a subset of qubits) and `get_counts(qubits=None)`.

Observables are Pauli sums, as with `cliq --expect`: `"Z0 Z1 + 0.5*X0"`, or compact strings
with one letter per qubit such as `"ZZ - 0.5*XI"`.

### Bit order

CLIQ writes qubit 0 first: in `"10"`, qubit 0 is 1. Qiskit writes qubit 0 last. Pass
`bit_order="qiskit"` to get bitstrings, state vectors and compact Pauli strings in Qiskit's
order. Qubit numbers (`Z0`, `measured`, `marginals`, `distribution([0, 2])`) never change.

### OpenQASM

```python
c = cliq.load("circuit.qasm")        # OpenQASM 2.0 or 3.0
c = cliq.from_qasm(text)
c.to_qasm(3)                         # or 2
print(c.source)                      # the CLIQ source
```

### Qiskit and Cirq

```python
from qiskit import QuantumCircuit
qc = QuantumCircuit(2, 2)
qc.h(0); qc.cx(0, 1); qc.measure([0, 1], [0, 1])

cliq.run(qc, shots=1000, bit_order="qiskit").counts   # Qiskit's bit order
c = cliq.from_qiskit(qc)                              # a cliq.Circuit
qc2 = cliq.to_qiskit(c)

import cirq
q = cirq.LineQubit.range(2)
cliq.run(cirq.Circuit([cirq.H(q[0]), cirq.CNOT(*q)]), shots=100)
c = cliq.from_cirq(circuit)
```

Both go through OpenQASM. A Qiskit gate CLIQ does not read (a `UnitaryGate`, `QFTGate`, ...)
is first transpiled to `u` and `cx`. Cirq qubits are taken in sorted order, so
`LineQubit(i)` is CLIQ qubit `i`. `reset` and classical control from other frameworks are not
supported yet.

## Other simulators

`cliq.run` uses the state vector. `cliq.simulate` runs the same circuit on any of CLIQ's
simulators and returns a `SimResult` with the numbers as attributes (the same as
`cliq FILE --json` prints, seed for seed):

```python
noisy = "H [0]\nX [0] [1]\nNOISE DEP = 0.1\nH [1]\n"
r = cliq.simulate(noisy, backend="density", expect="Z0 Z1")   # NOISE as exact channels, up to 13 qubits
r.density_matrix, r.purity, r.trace, r.expectations

ghz = "H [0]\n" + "".join(f"X [{i}] [{i+1}]\n" for i in range(999))
r = cliq.simulate(ghz, backend="stabilizer", shots=100, state=False)   # Clifford circuits, thousands of qubits
r.counts

r = cliq.simulate(src, backend="mps", bond_dim=32, state=False)        # low entanglement, many qubits
r.max_bond, r.truncation_error, r.fidelity_estimate
```

`backend` is `"statevector"` (default), `"density"`, `"stabilizer"` or `"mps"`. Other arguments:
`shots`, `seed`, `expect`, `bit_order`, `qubits` (a subset's distribution), `memory=True` (every
shot's bitstring), `state=False` (leave out the `2**n` state vector and probabilities), and for
`"mps"` `bond_dim` and `cutoff`. The stabilizer and MPS backends take circuits of more than 24
qubits and no `NOISE`.

## VQE

```python
r = cliq.vqe("Ry(@) [0]\n", "Z0 + 0.5*X0", iterations=100)
r.energy, r.exact_energy, r.error     # -1.118..., -1.118..., ~1e-9
r.theta                                # the optimised angle of every @
r.circuit                              # the ansatz with the angles written in
```

`vqe(ansatz, hamiltonian, iterations=300, optimizer="bfgs", init="random", seed=None)` is
`cliq FILE --vqe`: `@` marks a knob (`@name` ties several gates together), `optimizer` is `bfgs`,
`lbfgs`, `cobyla` or `spsa`, `init="zero"` starts the first of the seeded starts at all zeros, and
the Hamiltonian may be OpenFermion's text. The ready-made circuits and Hamiltonians are
functions too:

```python
ansatz = cliq.uccsd(electrons=2, qubits=4)            # cliq ansatz uccsd
h2 = cliq.hamiltonian(open("h2.of").read())           # cliq hamiltonian --openfermion
r = cliq.vqe(ansatz, h2, optimizer="lbfgs", init="zero")

ham, qaoa = cliq.maxcut("0-1,1-2,2-3,3-0", layers=2)   # cliq hamiltonian --maxcut, cliq ansatz qaoa
cliq.vqe(qaoa, ham).energy                             # -(the biggest cut)
```

## Still in the `cliq` command

Hardware runs and the cost estimates are not in the package. Call the command and read its
`--json` output:

| Want | Command |
|---|---|
| a run on IBM Quantum, IonQ or Amazon Braket | `cliq run c.cliq --device ionq:simulator` (dry run: `--dry-run`; it asks before it submits) |
| memory, time and cost estimates, circuit statistics | `cliq estimate c.cliq`, `cliq stats c.cliq` (both take `--json`) |

The simulator uses all cores for large states (`CLIQ_THREADS=N` limits it), as `cliq` does.

## Example notebook

[`examples/quickstart.ipynb`](examples/quickstart.ipynb).

## Tests

```bash
pip install pytest qiskit cirq-core
pytest python/tests
CLIQ_BIN=path/to/cliq pytest python/tests   # also checks results against the cliq command
```
