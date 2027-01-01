# CLIQ for Python

Run [CLIQ](https://cliqlang.org/) circuits, OpenQASM programs, and Qiskit or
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

Every function takes a `cliq.Circuit`, CLIQ source text, OpenQASM text that starts with
`OPENQASM`, a path to a `.cliq` or `.qasm` file, or a Qiskit / Cirq circuit:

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
| `counts`, `memory` | shot counts and every shot's bitstring; for an OpenQASM, Qiskit or Cirq circuit that measures into classical bits, over those bits: registers in declared order, bit 0 first, a space between registers |
| `registers` | `{name: bits}` when `counts` is over classical registers, else empty |
| `marginal_counts` | `(qubits, 2)` array of per-qubit counts over the shots |
| `expectations` | `{observable: value}` for `expect=` |
| `seed`, `qubits`, `shots`, `bit_order` | as named |
| `warnings` | the lines CLIQ did not understand and skipped: look here when a result surprises you |

and methods `expectation(obs, terms=False)`, `distribution(qubits=None)` (probabilities as
`{bitstring: p}`, optionally on a subset of qubits) and `get_counts(qubits=None)` (`counts`, or
counts of the qubits you list).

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
c.to_qasm(3)                         # or 2; cliq.to_qasm(circuit, 2) takes source or a path too
print(c.source)                      # the CLIQ source
```

### Qiskit and Cirq

```python
from qiskit import QuantumCircuit
qc = QuantumCircuit(2, 2)
qc.h(0); qc.cx(0, 1); qc.measure([0, 1], [0, 1])

cliq.run(qc, shots=1000, bit_order="qiskit").counts   # the same keys as Qiskit's get_counts()
c = cliq.from_qiskit(qc)                              # a cliq.Circuit
qc2 = cliq.to_qiskit(c)

import cirq
q = cirq.LineQubit.range(2)
cliq.run(cirq.Circuit([cirq.H(q[0]), cirq.CNOT(*q)]), shots=100)
c = cliq.from_cirq(circuit)
```

Both go through OpenQASM. A Qiskit gate CLIQ does not read (a `UnitaryGate`, `QFTGate`, ...)
is first transpiled to `u` and `cx`. Cirq qubits are taken in sorted order, so
`LineQubit(i)` is CLIQ qubit `i`. `cliq.to_qasm` and `cliq.to_qiskit` keep the classical registers
of the program a circuit came from. `reset` and classical control from other frameworks are not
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
qubits, with `NOISE` too (one sampled noisy history per shot). The stabilizer backend takes
Pauli errors and relaxation with `T2 <= T1`; `approximate=True` also takes a longer `T2`, as
Pauli errors.

## Noise

A circuit can give `NOISE` rates for every gate, or for one gate or qubit
(`NOISE DEP CNOT = 0.02`). `noise=` adds the rates of a noise file, on `cliq.run` and
`cliq.simulate`:

```python
from pathlib import Path

Path("device.noise").write_text("DEP CNOT = 0.02\nMEAS_ERROR [1] = 0.03\n")
bell = "H [0]\nX [0] [1]\n"
cliq.run(bell, shots=1000, seed=7, noise="device.noise").counts
# {'00': 468, '01': 34, '10': 28, '11': 470}
cliq.simulate(bell, backend="density", noise="device.noise", expect="Z0 Z1").expectations
# {'Z0 Z1': 0.947377778938082}
```

The circuit can also let qubits age while they wait (`NOISE T1`, `T2`, `IDLE`), give a joint
error to two-qubit gates (`NOISE DEP2`) or use a channel of its own (`KRAUS:`). The
[Walkthrough, chapter 13](https://github.com/7Abdoman7/cliqlang/blob/main/docs/WALKTHROUGH.md#13-a-shaky-computer-noise)
explains them. Here a 1 waits for as long as T1, so only about 37% are left:

```python
fade = "NOISE T1 = 100us\nNOISE TIME I = 100us\nX [0]\nI [0]\n"
cliq.simulate(fade, backend="density", expect="Z0").expectations
# {'Z0': 0.26447652283262824}
```

With noise and a `seed`, the state, probabilities and measurements differ from CLIQ 2.6.0 and
earlier, whose small seeds all gave nearly the same noise; `legacy_seed=True` gives the old
results. Shot counts are unchanged.

`NOISE FROM ibm_fez` (or `noise="ibm_fez"`) takes the errors of a real IBM chip from a dated
snapshot built into the package; no account is needed. `cliq.noise_report` compares the ideal and
the noisy results and ranks what causes the difference:

```python
r = cliq.noise_report("H [0]\nX [0] [1]\nNOISE FROM ibm_fez\n")
r.chip, r.chip_date, round(r.hellinger_fidelity, 4)
# ('ibm_fez', '2025-02-26', 0.9697)
{bits: round(p, 3) for bits, p in r.noisy.items()}
# {'00': 0.492, '11': 0.478, '01': 0.016, '10': 0.015}
[s["source"] for s in r.sources]
# ['readout errors of ibm_fez', 'gate errors of ibm_fez', 'relaxation of ibm_fez (T1, T2)']
```

`r.ideal` and `r.noisy` list at most the 4096 likeliest outcomes; `r.outcomes_total` says how many
there are, and a warning says when they are cut. The chip data is from qiskit-ibm-runtime, under the
Apache 2.0 licence that comes with the package (`LICENSE-qiskit-ibm-runtime.txt`).

## Error mitigation

`cliq.mitigate` measures a value as a noisy machine would (`raw`) and takes noise back out
(`mitigated`), by inverting readout errors (`"readout"`), by zero-noise extrapolation with gate
folding (`"zne"`), or both (the default). It needs `NOISE` and at most 13 qubits:

```python
noisy = "NOISE DEP = 0.05\nNOISE MEAS_ERROR = 0.04\nH [0]\nCNOT [0,1]\n"
r = cliq.mitigate(noisy, "Z0 Z1", seed=1)["Z0 Z1"]
round(r.ideal, 3), round(r.raw, 3), round(r.mitigated, 3), round(r.mitigated_error, 3)
# (1.0, 0.74, 0.971, 0.03)
```

## VQE

With `NOISE` (or `noise=`), `cliq.vqe` refines the angles on the noisy energy (`r.energy`) and
also gives `r.ideal_energy` at the same angles; `mitigate=` adds `r.mitigated_energy`. The noisy
energy leaves readout errors out; `shots=` (or `mitigate=`) adds `r.measured_energy` and
`r.measured_error`, the energy as the machine would measure it.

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

## Mapping onto a chip

```python
star = "CHIP line 4\nH [0]\nX [0] [1]\nX [0] [2]\nX [0] [3]\n"
m = cliq.mapping(star, map={0: 0, 1: 1, 2: 2, 3: 3})   # circuit qubit -> chip qubit
m.swaps, m.map_line
cliq.mapping(star).swaps                               # CLIQ's suggestion
cliq.to_qasm(star, mapped=True)                        # on chip qubits, SWAPs included
cliq.chips()                                           # the chip shapes and bundled IBM chips
cliq.mapping(star, minimize="depth").depth_after       # fewer time steps, maybe more SWAPs
[(r.router, r.swaps, r.depth) for r in cliq.mapping(star, compare=True).compare]
```

`cliq.mapping` returns what `cliq map --json` prints. `chip=` and `map=` override the circuit's
`CHIP` and `MAP` lines, and are how an OpenQASM circuit gets a chip. Simulation results are the
same with or without them, unless the circuit has `NOISE SWAP`, `LINK`, `T1`, `T2` or `IDLE` lines: then the
routing SWAPs are noisy, `cliq.run` and `cliq.simulate` take `chip=`, `map=` and `minimize=`, and
`cliq.mapping` also gives `link_noise` and `no_swap_error`.

The router looks ahead and, on small chips, finds the fewest SWAPs for your gate order
(`m.exact`). `minimize="depth"` keeps the circuit short instead, at up to nearly twice the SWAPs;
`m.link_swaps` counts the SWAPs on each of `m.links`. `to_qasm(..., mapped=True)` and
`hardware.run` / `hardware.preflight` take `minimize=` too.

### Chips and layouts from other tools

```python
m = cliq.mapping(star, chip=[(0, 1), (1, 2), (2, 3)])    # a list of coupled pairs
m.mapping                                               # ready to be Qiskit's initial_layout
cliq.mapping(star, chip="line 5", map=[4, 3, 2, 1])     # Qiskit's initial_index_layout()
cliq.check_routed("H [0]\nX [0] [2]\n", "line 3").off_link  # gates on uncoupled qubits
```

`chip=` takes pairs (a list, set or numpy array), a Qiskit `CouplingMap` or backend, a pytket
`Architecture` (no extra dependency: CLIQ reads only its pairs and qubits) or the path of a chip
file, and `map=` also a dict or the path of a `.json` layout. Device qubit numbers are kept. A
circuit given as a path, or read with `cliq.load`, finds the file its `CHIP file` line names. `cliq.check_routed(circuit, chip)` checks a circuit that is already on chip
qubits, such as a transpiled Qiskit `QuantumCircuit`: nothing is moved, `swaps` counts its SWAP
gates and `off_link` lists each gate on qubits the chip does not join (for OpenQASM and Qiskit
circuits under the program's gate names, such as `cx` or `ecr`).

Above 24 qubits a circuit can be made, drawn as OpenQASM and mapped, but `run` refuses it: use
`cliq.simulate(..., backend="stabilizer")` or `"mps"`.

## Quantum hardware and the helper commands

`cliq.hardware` runs the same code as `cliq run`, `cliq devices`, `cliq job`, `cliq login` and
the helper commands, so the checks, the estimate, the refusals and the results are the ones the
command line gives. It needs the `curl` program (as the command does) and an account with a
provider: IBM Quantum, IonQ (its `simulator` is free) or Amazon Braket.

```python
from cliq import hardware

hardware.login("ionq", api_key="...")              # saved where `cliq login ionq` saves it
hardware.devices("ionq")                           # [{'device': 'simulator', 'qubits': 29, ...}]

p = hardware.preflight(src, "ionq:simulator", shots=1000)   # sends nothing, needs no account
p.valid, p.errors, p.warnings, p.cost_usd, p.qasm, p.request

job = hardware.run(src, "ionq:simulator", shots=1000, confirm=True)   # submits, then waits
job.result.counts                                  # {'00': 507, '11': 493}
```

**Nothing is sent unless you say so.** `run` raises `ConfirmationRequired` (carrying the
`Preflight` report and its estimate) unless it is given `confirm=True`, whatever the device and
also with `wait=False`; the circuit is checked first, and one the device cannot run is never
sent. Only `run` submits a job; `preflight` and the helpers never do. A real device can cost
money: read `p.summary()` first (the figures are estimates, not quotes).

| Function | Same as | Returns |
|---|---|---|
| `preflight(circuit, device, shots, layout, online)` | `cliq preflight` / `run --dry-run` | `Preflight` |
| `run(circuit, device, shots, confirm, wait, timeout, layout)` | `cliq run` | `Job` (`.result` when waited) |
| `devices(provider)`, `device("ibm:ibm_fez")` | `cliq devices` | list of dicts, dict |
| `job(id or "last")`, `jobs()` | `cliq job`, `cliq jobs` | `Job`, list of dicts |
| `Job.status()`, `.wait(timeout)`, `.results()`, `.cancel()` | `cliq job status\|wait\|results\|cancel` | `JobStatus`, `HardwareResult`, text |
| `login(provider, **settings)`, `logout(provider)`, `credentials()` | `cliq login`, `logout` | text (secrets never shown) |
| `stats(c)`, `tokens(c)`, `estimate(c, device, shots)` | `cliq stats`, `tokens`, `estimate` (`--json`) | dict / list |
| `explain(c)`, `doctor()` | `cliq explain`, `cliq doctor` | text |

A circuit is a `cliq.Circuit`, CLIQ source or a `.cliq` / `.qasm` path. Waiting polls from Python,
so Ctrl-C stops the wait and the job keeps running (`hardware.job("last").results()` fetches it
later). Credentials can also come from the environment (`IONQ_API_KEY`, `IQP_API_TOKEN` with
`CLIQ_IBM_CRN`, `AWS_ACCESS_KEY_ID` / `AWS_SECRET_ACCESS_KEY` with `CLIQ_BRAKET_S3_BUCKET`); they
are passed on standard input, never on a command line, and never appear in a result or an error.
Errors are `cliq.hardware.HardwareError`.

The simulator uses all cores for large states (`CLIQ_THREADS=N` limits it), as `cliq` does.

## Example notebook

[`examples/quickstart.ipynb`](examples/quickstart.ipynb).

## Tests

```bash
pip install pytest qiskit cirq-core
pytest python/tests   # the hardware tests use a mock server on 127.0.0.1: nothing is sent
CLIQ_BIN=path/to/cliq pytest python/tests   # also checks results against the cliq command
```
