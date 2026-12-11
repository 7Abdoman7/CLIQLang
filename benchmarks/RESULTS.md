# Benchmark results: CLIQ 2.1.0 vs Qiskit Aer, Cirq, qsim, Qulacs

Run on 2026-12-11 with `benchmarks/run.py` (defaults: 4 workloads, qubits 4–24, 3 repeats,
median reported, 1 thread, every process pinned to logical CPU 4, 180 s timeout per run).
Raw data: [results/results.json](results/results.json), [results/results.csv](results/results.csv);
circuits: [results/qasm/](results/qasm/); plots: [results/plots/](results/plots/). How the
numbers are taken is described in [README.md](README.md).

## Machine

| | |
|---|---|
| CPU | 12th Gen Intel Core i7-12700H (6 P-cores + 8 E-cores, 20 logical CPUs); runs pinned to CPU 4, a P-core (max 4.7 GHz) |
| RAM | 15.2 GB |
| OS | Pop!_OS 22.04 LTS, Linux 7.2.15, x86_64 |
| Rust | rustc 1.100.1; CLIQ 2.1.0 (`cargo build --release`, commit `ece6755`) |
| Python | 3.10.12 |
| Libraries | qiskit 2.6.3, qiskit-aer 0.17.2, cirq-core 1.5.0, qsimcirq 0.22.1, qulacs 0.6.14, numpy 2.2.6 (all pins in [requirements.txt](requirements.txt)) |
| Threads | 1 for every tool: `OMP_NUM_THREADS` / `OPENBLAS_NUM_THREADS` / `MKL_NUM_THREADS` / `NUMEXPR_NUM_THREADS` / `QULACS_NUM_THREADS` / `CLIQ_THREADS` = 1, Aer `max_parallel_threads=1`, qsim `cpu_threads=1`; `taskset -c 4` |
| Precision | complex128 everywhere except qsim (complex64 only) |

This is a laptop that was also in normal desktop use during the run. The 3 repeats were within 5%
of each other at 113 of the 134 points. The exceptions are mostly the *first* repeat at 22–24
qubits, which was slower (worst: Aer `ghz`-24, 17.2 s then 2.05 s and 2.05 s), probably from
memory being reclaimed after the previous tool's large process. Medians are reported for this
reason; every repeat is in `results.json`.

## Headline numbers

Median of 3, seconds. **process** = whole fresh process (start, imports, QASM load, simulate,
output); **sim** = simulation only, timed inside the Python process (CLIQ has no in-process
timer, so it only has a process number). Peak memory is the process's max RSS.

### 20 qubits

| workload | CLIQ process | Aer process / sim | Cirq process / sim | qsim process / sim | Qulacs process / sim |
|---|---|---|---|---|---|
| ghz | **0.27** | 0.73 / 0.073 | 2.76 / 0.030 | 2.75 / 0.014 | 0.16 / 0.028 |
| qft | 12.0 | 0.98 / 0.32 | 3.36 / 0.62 | 2.92 / 0.16 | **0.79** / 0.20 |
| random (depth 20) | timeout (>180) | 1.41 / 0.73 | 4.69 / 1.83 | 2.93 / **0.071** | **0.72** / 0.58 |
| vqe ⟨H⟩ | 161.5 | 1.06 / 0.39 | 3.79 / 0.84 | 2.89 / **0.070** | **0.73** / 0.60 |

### 24 qubits

| workload | CLIQ process | Aer process / sim | Cirq process / sim | qsim process / sim | Qulacs process / sim |
|---|---|---|---|---|---|
| ghz | 4.71 | 2.05 / 1.38 | 3.19 / 0.46 | 3.05 / **0.32** | **0.54** / 0.40 |
| qft | timeout (>180) | 7.58 / 6.88 | 19.0 / 16.2 | **5.33** / **2.56** | 5.79 / 5.18 |
| random | not run (timed out at 20) | 14.6 / 13.9 | 46.2 / 43.3 | **5.02** / **2.15** | 13.6 / 13.4 |
| vqe ⟨H⟩ | not run (timed out at 22) | 8.17 / 7.49 | 18.6 / 15.8 | **5.19** / **2.36** | 12.4 / 12.2 |

### Peak memory (MB, max RSS of the process)

| workload, qubits | CLIQ | Aer | Cirq | qsim | Qulacs |
|---|---|---|---|---|---|
| ghz, 16 | **15** | 98 | 182 | 180 | 37 |
| ghz, 20 | 186 | 113 | 242 | 197 | **67** |
| ghz, 24 | 2931 | **353** | 1218 | 436 | 547 |
| qft, 20 | 434 | **113** | 259 | 196 | 122 |
| qft, 22 | 1744 | **161** | 515 | 245 | 218 |
| vqe, 24 | — | 353 | 1731 | 437 | **291** |

A 24-qubit complex128 state vector is 256 MiB (complex64: 128 MiB).

### Fixed costs (no circuit)

| | wall | max RSS |
|---|---|---|
| `cliq --version` | 0.002 s | 3 MB |
| `python -c pass` | 0.009 s | 9 MB |
| `import` Qiskit + Aer | 0.66 s | 93 MB |
| `import` Qulacs (own converter) | 0.13 s ¹ | 35 MB ¹ |
| `import` Qulacs + Qiskit (for the `qft` loader) | 0.58 s | 87 MB |
| `import` Cirq | 2.73 s | 180 MB |
| `import` Cirq + qsimcirq | 2.74 s | 180 MB |

¹ from the `ghz` runs at 4 qubits, where load and simulation are ~0.

## Findings

**Small circuits: CLIQ wins on start-up.** Up to ~12–16 qubits CLIQ's whole run
(process start, parse, simulate, JSON) finishes in 2–40 ms on `ghz`, `qft` and `vqe`, while
every Python tool pays 0.13 s (Qulacs) to 2.7 s (Cirq/qsim) for imports alone. CLIQ also has the
smallest footprint there (3–30 MB vs 35–185 MB). For running many small circuits from a shell
or a script, this is a real advantage. This compares a native binary with Python processes:
in a long-running Python session the imports are paid once, and the **sim** columns are
the fair comparison.

**From ~12 qubits on, CLIQ 2.1.0 is far slower than every other tool, and the cause is
not the simulator kernel.** CLIQ's `--json` mode runs the circuit through the same stepper
as the interactive `cliq>` prompt, which after *every* gate formats the whole non-zero part
of the state vector as text (`Session::step_forward` → `print_state()` in
`my-maven-project/rust/app/src/native.rs`) and then throws the text away (`final_run` in
`native/tools.rs` clears it). That costs O(2ⁿ) string formatting per gate, so:

* `random` at 16 qubits takes 19.9 s (Qulacs: 0.15 s for the whole process); at 20 qubits it
  times out at 180 s.
* `vqe` takes 161 s at 20 qubits and times out at 22; `qft` takes 12 s at 20, 54 s at 22,
  and times out at 24 (a single unpinned probe run took 231 s and peaked at 6.9 GB).
* `ghz` is the exception (and CLIQ is competitive there up to 22 qubits) because the GHZ state
  stays sparse: only two amplitudes are non-zero after every gate, so there is almost
  nothing to print. The same applies to diagonal gates on sparse states.

As a diagnostic only (not part of the committed results, and not the released binary), I
rebuilt CLIQ with that one per-step `print_state()` call removed and ran the same QASM files,
pinned to the same CPU, once each:

| | CLIQ 2.1.0 | CLIQ without per-step print | Aer process | Qulacs process |
|---|---|---|---|---|
| random, 16 | 19.9 s | 0.09 s | 0.72 s | 0.15 s |
| random, 20 | >180 s | 1.33 s | 1.41 s | 0.72 s |
| random, 24 | — | 27.1 s, 5.5 GB | 14.6 s, 354 MB | 13.6 s, 547 MB |
| qft, 24 | >180 s | 28.5 s, 5.5 GB | 7.6 s, 353 MB | 5.8 s, 602 MB |
| vqe, 24 | — | 29.6 s, 5.5 GB | 8.2 s, 353 MB | 12.4 s, 291 MB |

So removing the per-step print makes CLIQ 100–200× faster on dense states and roughly
on par with Aer and Qulacs at 20 qubits. At 24 qubits it is still about 2× slower than Aer and Qulacs and 5×
slower than qsim. Its memory is also 10–15× theirs, because of the next point.

**CLIQ's memory at 20+ qubits is dominated by JSON output.** `--json` always writes the full
state vector *and* the full probability vector, also when only `--expect` is wanted, and
builds the whole document in memory first, as one `String` per amplitude and then a joined
copy. At 24 qubits the JSON is 285 MB, and the process peaks at 2.9 GB on `ghz` (5.5 GB with
the print removed on dense circuits), against 0.35–0.6 GB for Aer, qsim and Qulacs. Part of
the `ghz` 24-qubit time (4.7 s vs Qulacs' 0.54 s) is formatting and writing that file.
Measuring the run without the output is impossible from the CLI, so the CLIQ numbers here
always include it.

**The other tools, briefly.** At 24 qubits on one thread qsim is the fastest simulator on
everything except `ghz`. Its gate fusion and complex64 arithmetic give it 2.1–2.6 s simulate
time on `random`, `qft` and `vqe`. Qulacs has the cheapest process (fast import, low memory)
and is the fastest end to end through 20–22 qubits. Aer is consistent and the leanest in memory
at 20–24 qubits. Cirq's pure-NumPy simulator is the slowest at scale (43 s on `random`-24)
and has the slowest import.

## Correctness

Every tool agrees with Qiskit Aer on every run that finished: 0 disagreements.

| | worst over all runs |
|---|---|
| state fidelity (all tools) | 1.0 (to double precision) |
| max amplitude diff, CLIQ / Cirq / Qulacs | 1.6e-15 |
| max amplitude diff, qsim (complex64) | 2.2e-7 |
| energy diff, CLIQ / Cirq / Qulacs | 4.3e-14 |
| energy diff, qsim (complex64) | 4.5e-7 |

CLIQ's `--bit-order q0-right` state vectors and its `--expect` energies match Aer's
little-endian results directly. Cirq and qsim states are reordered from big-endian.

## Loading the shared QASM files

| tool | loader | ghz | qft | random | vqe |
|---|---|---|---|---|---|
| CLIQ | `cliq FILE.qasm` | ✓ | ✓ | ✓ | ✓ |
| Qiskit Aer | `qiskit.qasm2.loads` (legacy custom instructions) | ✓ | ✓ | ✓ | ✓ |
| Cirq, qsim | `cirq.contrib.qasm_import.circuit_from_qasm` | ✓ | ✓ ² | ✓ | ✓ |
| Qulacs | `qulacs.converter.convert_QASM_to_qulacs_circuit` | ✓ | ✗ ³ | ✓ | ✓ |

² Cirq's parser rejects `cp` (`Unknown gate "cp"`), so the QFT is written with the
equivalent `qelib1.inc` gate `cu1`, which every tool accepts. That is why `cu1` is used
instead of `cp`.

³ Qulacs' converter does not know `cu1` (`RuntimeError: unknown line: cu1(...)`) or `cp`, so for
`qft` the file is parsed by `qiskit.qasm2` and mapped gate by gate to Qulacs (`loader`
column). That run imports Qiskit too (+0.45 s per process). The converter also needs one
statement per line: with several statements on one line it silently drops gates. All
generated files use one statement per line.

## Caveats

* CLIQ is measured as a subprocess (the only way it runs), the Python tools both as a
  subprocess (**process**) and in-process (**sim**). Only the **process** columns compare the
  same thing across all five tools.
* Single thread only. Aer, qsim and Qulacs all scale with OpenMP threads, and CLIQ's circuit
  simulation is single-threaded, so with all cores the gap at 22–24 qubits would be wider.
  `run.py --threads N --cpus 0-11` runs that comparison.
* Each tool runs with its defaults (Aer and qsim gate fusion on). qsim works in single
  precision, all the others in double.
* Timeouts are per run (180 s). After a tool times out, it is not run at the larger sizes of
  that workload.
