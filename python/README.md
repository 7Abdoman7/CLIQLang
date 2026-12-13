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

## Not in the package yet

The package runs the state vector simulator. These are in the `cliq` command only; call it with
`subprocess` and read its `--json` output (the numbers are the same, seed for seed):

| Want | Command |
|---|---|
| exact noise (density matrix) | `cliq c.cliq --density --json` |
| Clifford circuits with thousands of qubits | `cliq c.cliq --backend stabilizer --json --no-state` |
| low-entanglement circuits with many qubits | `cliq c.cliq --backend mps --bond-dim 32 --json --no-state` |
| VQE, UCCSD and QAOA circuits, OpenFermion import | `cliq c.cliq --vqe`, `cliq ansatz ...`, `cliq hamiltonian ...` |
| a run on IBM Quantum, IonQ or Amazon Braket | `cliq run c.cliq --device ionq:simulator` (dry run: `--dry-run`; it asks before it submits) |
| memory, time and cost estimates, circuit statistics | `cliq estimate c.cliq`, `cliq stats c.cliq` (both take `--json`) |

```python
import json, subprocess
out = subprocess.run(["cliq", "c.cliq", "--density", "--json", "--expect", "Z0"],
                     capture_output=True, text=True, check=True).stdout
result = json.loads(out)
```

The simulator uses all cores for large states (`CLIQ_THREADS=N` limits it), as `cliq` does.

## Example notebook

[`examples/quickstart.ipynb`](examples/quickstart.ipynb).

## Tests

```bash
pip install pytest qiskit cirq-core
pytest python/tests
CLIQ_BIN=path/to/cliq pytest python/tests   # also checks results against the cliq command
```
