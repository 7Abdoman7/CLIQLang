# CLIQ benchmarks

Reproducible runtime, memory and correctness comparison of CLIQ against
[Qiskit Aer](https://github.com/Qiskit/qiskit-aer), [Cirq](https://github.com/quantumlib/Cirq),
[qsim](https://github.com/quantumlib/qsim) (via `qsimcirq`) and
[Qulacs](https://github.com/qulacs/qulacs), on state-vector simulation.

The findings, machine specs and headline numbers are in [RESULTS.md](RESULTS.md). The raw data
is in [results/](results/) (`results.json`, `results.csv`, the QASM files, and the plots).

## Workloads

Each `(workload, qubits)` pair is written **once** as an OpenQASM 2.0 file
(`results/qasm/<workload>_<n>.qasm`, standard `qelib1.inc` gates only), and that same file is
loaded by every tool.

| workload | circuit | result compared |
|---|---|---|
| `ghz` | `h q[0]` then a CX chain | state vector |
| `qft` | `x` on every odd qubit, then the textbook QFT (`h`, `cu1`, final `swap`s) | state vector |
| `random` | 20 layers: a random gate from {h, sx, t, rx, ry, rz} on every qubit, then a brick of CX/CZ (seeded) | state vector |
| `vqe` | energy of a fixed hardware-efficient ansatz (4 × [RY, RZ on every qubit, CX chain] + RY layer, seeded angles) for the transverse-field Ising Hamiltonian `Σ Z_i Z_{i+1} + 0.7 Σ X_i` (open chain) | ⟨H⟩ |

Qubit sweep: 4, 8, 12, 16, 20, 22, 24.

## How each tool is run

Every measured run is a **fresh process** under `/usr/bin/time`, so each tool pays its own
process start and its peak memory (max RSS) is its own, and every process is pinned to one
logical CPU with `taskset` (CPU 4 by default, a P-core on the reference machine).

* **CLIQ** (`cliq`, the headline numbers): the QASM file is opened in CLIQ's prompt and
  `frun` (the prompt's fast run) is piped in: `printf 'frun\nexit\n' | cliq FILE.qasm`, with
  `expect <H>` before `exit` for `vqe`. The process time is end to end. `frun` prints its own
  elapsed time, which is recorded as CLIQ's simulate-only time.
* **CLIQ `--json`** (`cliq-json`): `cliq FILE.qasm --json --bit-order q0-right` (plus
  `--expect '<H>'` for `vqe`), stdout written to a file. The JSON holds the whole state
  vector and the probabilities (2ⁿ numbers each), so its time includes writing that out.
* **CLIQ `--json --no-state`** (`cliq-json-nostate`): the same, with `--no-state`, so the JSON
  holds only the summary (and the `--expect` values). For the correctness check an untimed
  second process adds `--expect` with the check observables (see below).
* `cliq-json-2.1.0`: `--json` rows from CLIQ 2.1.0, before the `--json` fix, kept in
  `results.json` for the before/after comparison in RESULTS.md (not rerun by `run.py`).
* **Python tools**: `python run.py worker --tool T ...`. Inside that process the worker times
  imports, QASM load, and simulation (including getting the state vector or energy back as
  NumPy) separately, so the report has both the end-to-end process time and the
  simulate-only time.
  * Qiskit Aer: `qiskit.qasm2.loads`, `AerSimulator(method="statevector", precision="double")`,
    `save_statevector` / `save_expectation_value`. Aer's default gate fusion is left on.
  * Cirq: `cirq.contrib.qasm_import.circuit_from_qasm`, `cirq.Simulator(dtype=complex128)`.
  * qsim: same Cirq circuit, `qsimcirq.QSimSimulator` (single precision, the only one it has),
    `simulate_expectation_values` for `vqe`.
  * Qulacs: its own `qulacs.converter.convert_QASM_to_qulacs_circuit` where it can load the file
    and gives the right state (checked at 4 qubits before the sweep); otherwise (`qft`, since
    the converter has no `cu1`) the file is loaded by `qiskit.qasm2` and mapped gate by gate
    to Qulacs. The loader used is in the `loader` column.

Process start and import cost are also measured on their own (`python -c pass`,
`cliq --version`, and `import`-only runs of each Python tool), see `overhead` in
`results.json`.

Threads: every process gets `OMP_NUM_THREADS`, `OPENBLAS_NUM_THREADS`, `MKL_NUM_THREADS`,
`NUMEXPR_NUM_THREADS`, `QULACS_NUM_THREADS` and `CLIQ_THREADS` set to `--threads` (default 1),
plus Aer's `max_parallel_threads` and qsim's `cpu_threads`. CLIQ itself uses a thread pool for
large states, so the default of 1 is the like-for-like comparison; `--threads 20 --cpus ''` runs the
all-cores comparison (`results-threads/`).

Correctness: the first repeat of each run saves its result; everything is compared with Qiskit
Aer. For state vectors: fidelity |⟨ref|got⟩|² and the max absolute amplitude difference after
removing a global phase; for `vqe`: |ΔE|. CLIQ's prompt can't print the state in full precision,
so for `cliq` an untimed second process runs `frun` and then `expect` on X, Y, Z of every
qubit and Z Z of every neighbouring pair (`cliq-json-nostate` does the same with
`--expect`, which prints them at full precision). Those values are compared
with the same values computed from Aer's state, `check_max_abs_diff`, tolerance 1e-10. Tolerance 1e-10 (1e-8 for energies), loosened to
1e-5 (1e-4) for qsim because it computes in complex64. Anything over tolerance is printed as
`DISAGREEMENT` and has `agrees = False` in the results.

A tool that times out (`--timeout`, 180 s per run by default) at some size is recorded as
`timeout` and skipped at larger sizes for that workload.

## Reproduce

```bash
# 1. CLIQ, release build
cd my-maven-project/rust/app && cargo build --release && cd -

# 2. Python environment (pinned versions)
python3.10 -m venv benchmarks/.venv
benchmarks/.venv/bin/pip install -r benchmarks/requirements.txt

# 3. Full sweep (about half an hour on the reference machine), then the plots
benchmarks/.venv/bin/python benchmarks/run.py --out benchmarks/results
benchmarks/.venv/bin/python benchmarks/plot.py benchmarks/results
```

Options of `run.py`:

| option | default | |
|---|---|---|
| `--tools` | `cliq,cliq-json,cliq-json-nostate,qiskit-aer,cirq,qsim,qulacs` | which tools |
| `--workloads` | `ghz,qft,random,vqe` | which workloads |
| `--qubits` | `4,8,12,16,20,22,24` | qubit counts |
| `--repeats` | `3` | runs per point; the median is reported |
| `--threads` | `1` | threads for every tool |
| `--cpus` | `4` | `taskset -c` CPU list; `''` turns pinning off |
| `--timeout` | `180` | seconds per run |
| `--out` | `benchmarks/results` | output directory |
| `--cliq` | `my-maven-project/rust/app/target/release/cliq` | CLIQ binary |
| `--merge` | off | keep the rows of tools not run now from `OUT/results.json` (to rerun only some tools; include `qiskit-aer`, the correctness reference) |

A quick smoke test: `run.py --qubits 4,8 --repeats 1 --out /tmp/cliq-bench`.
