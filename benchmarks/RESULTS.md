# Benchmark results: CLIQ 2.1.0 vs Qiskit Aer, Cirq, qsim, Qulacs

Run on 2026-12-11 with `benchmarks/run.py` (defaults: 4 workloads, qubits 4–24, 3 repeats,
median reported, 1 thread, every process pinned to logical CPU 4, 180 s timeout per run).
Raw data: [results/results.json](results/results.json), [results/results.csv](results/results.csv);
circuits: [results/qasm/](results/qasm/); plots: [results/plots/](results/plots/). How the
numbers are taken is described in [README.md](README.md).

CLIQ appears twice:

* **`cliq`**: the headline CLIQ result. The QASM file is opened in CLIQ's prompt and `frun`
  is piped in (`printf 'frun\nexit\n' | cliq FILE.qasm`; for `vqe`, plus
  `expect <H>`). `frun` is the prompt's fast run: it runs every gate without printing, after
  fusing consecutive one-qubit gates on the same qubit, and reports its own elapsed time,
  which is the **sim** number.
* **`cliq-json`**: the one-shot `cliq FILE.qasm --json` mode. It also prints every
  intermediate state (see the [`--json` overhead](#a-separate-finding-the---json-mode)
  section).

Two runs make up the data. The first full sweep (all tools) supplied the Cirq, qsim, Qulacs and
`cliq-json` rows. After that I added the `frun` mode and reran only `cliq` and Qiskit Aer (Aer
is the correctness reference, so its rows are from the second run). Both runs used the same
machine, build, settings and QASM files. Aer's process times in the two runs are within 7%
of each other at every point except `ghz`-16 (0.66 s vs 0.77 s, +16%), and within 2% at
22–24 qubits (for example `random`-24 14.6 s vs 14.5 s).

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

This is a laptop that was also in normal desktop use during the runs. Most points' 3 repeats are
within 5% of each other. The exceptions are mostly the *first* repeat at 22–24 qubits, which
was slower, probably from memory being reclaimed after the previous tool's large process. The
worst case was Aer `ghz`-24 in the first run: 17.2 s, then 2.05 s and 2.05 s. Medians are
reported for this reason, and every repeat is in `results.json`.

## Headline numbers

Median of 3. **process** = whole fresh process (start, imports, QASM load, simulate, output),
**sim** = the simulation alone (for CLIQ, the time `frun` reports; for the Python tools, their
own in-process timer around simulate + getting the state vector or energy back). Seconds.
The fastest **process** and the fastest **sim** in each row are in bold.

| workload, qubits | CLIQ (frun) process / sim | Aer process / sim | Cirq process / sim | qsim process / sim | Qulacs process / sim |
|---|---|---|---|---|---|
| ghz, 16 | **0.009** / 0.006 | 0.77 / 0.006 | 2.73 / 0.004 | 2.73 / **0.001** | 0.13 / **0.001** |
| ghz, 20 | **0.029** / 0.022 | 0.78 / 0.075 | 2.76 / 0.030 | 2.75 / **0.014** | 0.16 / 0.028 |
| ghz, 24 | **0.52** / 0.43 | 2.10 / 1.41 | 3.19 / 0.46 | 3.05 / **0.32** | 0.54 / 0.40 |
| qft, 16 | **0.065** / 0.055 | 0.69 / 0.017 | 2.78 / 0.050 | 2.80 / 0.063 | 0.59 / **0.007** |
| qft, 20 | **0.22** / 0.21 | 1.00 / 0.33 | 3.36 / 0.62 | 2.92 / **0.16** | 0.79 / 0.20 |
| qft, 22 | **1.13** / 1.10 | 2.22 / 1.54 | 6.08 / 3.33 | 3.30 / **0.53** | 1.66 / 1.06 |
| qft, 24 | **5.28** / 5.20 | 7.73 / 7.05 | 19.0 / 16.2 | 5.33 / **2.56** | 5.79 / 5.17 |
| random, 16 | 0.21 / 0.18 | 0.71 / 0.040 | 2.96 / 0.10 | 2.87 / **0.008** | **0.15** / 0.025 |
| random, 20 | 0.74 / 0.73 | 1.39 / 0.72 | 4.69 / 1.83 | 2.93 / **0.071** | **0.72** / 0.58 |
| random, 22 | 3.60 / 3.57 | 3.79 / 3.11 | 12.4 / 9.47 | 3.28 / **0.41** | **3.05** / 2.89 |
| random, 24 | 16.0 / 15.9 | 14.5 / 13.8 | 46.2 / 43.3 | **5.02** / **2.15** | 13.6 / 13.4 |
| vqe ⟨H⟩, 16 | **0.073** / 0.059 | 0.69 / 0.023 | 2.89 / 0.058 | 2.82 / **0.007** | 0.16 / 0.027 |
| vqe ⟨H⟩, 20 | **0.39** / 0.32 | 1.05 / 0.38 | 3.79 / 0.84 | 2.89 / **0.070** | 0.73 / 0.60 |
| vqe ⟨H⟩, 22 | **1.91** / 1.57 | 2.36 / 1.69 | 6.64 / 3.82 | 3.29 / **0.47** | 2.89 / 2.76 |
| vqe ⟨H⟩, 24 | 8.42 / 6.97 | 8.10 / 7.43 | 18.6 / 15.8 | **5.19** / **2.36** | 12.4 / 12.2 |

For `vqe`, CLIQ's **sim** is `frun` only. Computing ⟨H⟩ afterwards is in the **process**
time (process minus sim is 1.45 s at 24 qubits); for the others, ⟨H⟩ is inside **sim**.

### Peak memory (MB, max RSS of the whole process)

| workload, qubits | CLIQ (frun) | Aer | Cirq | qsim | Qulacs | `cliq-json` |
|---|---|---|---|---|---|---|
| ghz, 16 | 21 | 98 | 182 | 180 | 37 | **15** |
| random, 16 | 506 | 98 | 183 | 180 | **37** | 30 |
| qft, 16 | 166 | 98 | 182 | 180 | 92 | **30** |
| random, 20 | **21** | 113 | 243 | 197 | 67 | timeout |
| vqe, 20 | **21** | 114 | 275 | 196 | 52 | 434 |
| random, 22 | **72** | 162 | 451 | 244 | 163 | — |
| random, 24 | **276** | 353 | 1207 | 438 | 547 | — |
| vqe, 24 | **276** | 354 | 1731 | 437 | 291 | — |
| ghz, 24 | **275** | 353 | 1218 | 436 | 547 | 2931 |

A 24-qubit complex128 state vector is 256 MiB (complex64: 128 MiB).

### Fixed costs (no circuit)

| | wall | max RSS |
|---|---|---|
| `cliq --version` | 0.002 s | 3 MB |
| CLIQ prompt on a 4-qubit file, then `exit` | 0.002 s | 3 MB |
| `python -c pass` | 0.009 s | 9 MB |
| `import` Qiskit + Aer | 0.66 s | 93 MB |
| `import` Qulacs (own converter) | 0.13 s ¹ | 35 MB ¹ |
| `import` Qulacs + Qiskit (for the `qft` loader) | 0.58 s | 87 MB |
| `import` Cirq | 2.73 s | 180 MB |
| `import` Cirq + qsimcirq | 2.74 s | 180 MB |

¹ from the `ghz` runs at 4 qubits, where load and simulation are ~0.

## Findings

**Whole-process time: CLIQ with `frun` is the fastest tool on `ghz` and `qft` at every
size, and on `vqe` through 22 qubits.** It starts in 2 ms and needs no
interpreter, so small and medium circuits finish before Python has imported a simulator.
On `qft`-20 it takes 0.22 s, against 0.79 s for the next tool (Qulacs) and 2.9 s for qsim.

**Simulation alone, on one core: CLIQ is in the same class as Aer and Qulacs, and qsim
is clearly fastest from 20 qubits up.**

* On `random` CLIQ's simulation is as fast as Aer's at 20 qubits (0.73 s vs 0.72 s),
  15% slower at 22 (3.57 s vs 3.11 s), 15% slower at 24 (15.9 s vs 13.8 s), and
  19% slower than Qulacs at 24.
* On `qft` CLIQ simulates faster than Aer at every size from 20 up (5.2 s vs 7.0 s at 24) and
  as fast as Qulacs. On `vqe` it is slightly faster than Aer (7.0 s vs 7.4 s at 24) and
  much faster than Qulacs (12.2 s).
* qsim simulates fastest from 20 qubits up: 2–8× ahead of the next tool on `random` and `vqe`
  (`random`-24: 2.15 s), and 1.3–2× on `qft`. This is gate fusion (it merges gates into larger matrices) plus complex64 arithmetic.
  CLIQ's `frun` only fuses runs of one-qubit gates on the same qubit, and computes in complex128.
* Below ~16 qubits Aer, qsim and Qulacs have smaller **sim** times than CLIQ (for example
  `random`-16: CLIQ 0.18 s, Qulacs 0.025 s, qsim 0.008 s). Part of that is the next point.

**Memory: at 20+ qubits CLIQ (frun) uses the least memory of all tools; below 20 it
can use the most.** At 20–24 qubits the process holds about one state vector (complex128) plus a
byte per amplitude, for 276 MB at 24 qubits against 353 MB for Aer, 438 MB for qsim (even
in complex64), 547 MB for Qulacs and 1.2–1.7 GB for Cirq. Below 20 qubits
(`HISTORY_MAX_QUBITS`) `frun` keeps a copy of the state for every step so that the prompt's
`backward` can undo it, which costs memory and time. `random`-16 peaks at 506 MB, against
37 MB for Qulacs. This undo history is useful interactively but not for a batch run.

**Correctness: CLIQ's states are right, but `expect` loses up to ~4e-10 at 24 qubits.**
Every tool's state vector and energy agree with Aer. The only flagged row is `cliq` `qft`-24:
its check observables differ from Aer's by 4.0e-10, over the 1e-10 tolerance. I traced
this further:

* Aer's QFT state matches the exact analytic QFT of the input basis state to 8e-19.
* CLIQ's state (from `--json` at 22 qubits) also matches the exact state, to 2e-18.
* CLIQ's `expect` values, from both `frun` + `expect` and `--json --expect`, differ from the
  exact values by 8.2e-11 at 22 qubits and 4.0e-10 at 24, growing with the state size.

So the state is exact and the error is in summing 2²⁴ terms in `expect`: the QFT state
has equal-size amplitudes, so the rounding errors add up instead of cancelling. That is
negligible for physics (relative 4e-10) but measurable. Compensated (Kahan) or pairwise
summation in `native/observe.rs` would remove it. The `vqe` energies, which use the same
code on a less uniform state, agree with Aer to 5e-13 at every size.

### A separate finding: the `--json` mode

`cliq FILE --json` is very slow on dense states and uses a lot of memory. The causes are in
the output path, not the simulator:

1. **It prints every intermediate state.** `--json` runs the circuit through the prompt's
   step-by-step `forward` path (`final_run` in `native/tools.rs` → `Session::step_forward`
   in `native.rs`). After every gate that path formats the whole non-zero part of the
   state vector as text (`print_state()`), and `final_run` then throws the text away. That is
   O(2ⁿ) string formatting per gate:

   | | `cliq-json` | `cliq` (frun) |
   |---|---|---|
   | random, 16 | 19.9 s | 0.21 s |
   | random, 20 | timeout (>180 s) | 0.74 s |
   | qft, 22 | 53.6 s | 1.13 s |
   | qft, 24 | timeout (>180 s) | 5.28 s |
   | vqe, 20 | 161.5 s | 0.39 s |
   | ghz, 24 | 4.71 s | 0.52 s |

   `ghz` suffers least because its state has only two non-zero amplitudes after every gate.
   Running `final_run` without the per-step print (or with `frun`'s loop) would make
   `--json` as fast as `frun` plus the output.

2. **It always writes the whole state, in memory first.** The JSON always contains the full
   state vector *and* the full probability vector, also when only `--expect` is wanted. It
   is built in memory as one `String` per amplitude and then joined. At 24 qubits that is a
   285 MB document and a 2.9 GB peak (`ghz`-24), against 275 MB for `frun`. An option to
   leave the state out, or to write the JSON as it is generated, would fix both.

## Correctness

Everything is compared with Qiskit Aer (the first repeat of each run saves its result).

* State-vector workloads, for Cirq, qsim, Qulacs and `cliq-json`: fidelity and the max amplitude
  difference after removing a global phase.
* `cliq` (frun): the prompt cannot print the state at full precision. Instead, an untimed second
  CLIQ process runs `frun` and then `expect` on 4n−1 Pauli terms (X, Y, Z on every qubit, Z Z
  on neighbours). Each printed value (12 decimals) is compared with the same value computed
  from Aer's state vector.
* `vqe`: |ΔE|.

| | worst over all runs | |
|---|---|---|
| state fidelity (Cirq, qsim, Qulacs, `cliq-json`) | 1.0 (to double precision) | ✓ |
| max amplitude diff, Cirq / Qulacs / `cliq-json` | 1.6e-15 | ✓ |
| max amplitude diff, qsim (complex64) | 2.2e-7 | ✓ (tolerance 1e-5) |
| `cliq` check observables, `ghz` / `random` all sizes, `qft` ≤ 22 | 8.3e-11 | ✓ |
| `cliq` check observables, `qft`-24 | 4.0e-10 | ✗ flagged (summation in `expect`, see above) |
| energy diff, `cliq` / `cliq-json` / Cirq / Qulacs | 4.8e-13 | ✓ |
| energy diff, qsim (complex64) | 4.5e-7 | ✓ |

## Loading the shared QASM files

| tool | loader | ghz | qft | random | vqe |
|---|---|---|---|---|---|
| CLIQ (both modes) | `cliq FILE.qasm` | ✓ | ✓ | ✓ | ✓ |
| Qiskit Aer | `qiskit.qasm2.loads` (legacy custom instructions) | ✓ | ✓ | ✓ | ✓ |
| Cirq, qsim | `cirq.contrib.qasm_import.circuit_from_qasm` | ✓ | ✓ ² | ✓ | ✓ |
| Qulacs | `qulacs.converter.convert_QASM_to_qulacs_circuit` | ✓ | ✗ ³ | ✓ | ✓ |

² Cirq's parser rejects `cp` (`Unknown gate "cp"`), so the QFT is written with the
equivalent `qelib1.inc` gate `cu1`, which every tool accepts.

³ Qulacs' converter does not know `cu1` (`RuntimeError: unknown line: cu1(...)`) or `cp`, so for
`qft` the file is parsed by `qiskit.qasm2` and mapped gate by gate to Qulacs (`loader`
column). That run imports Qiskit too (+0.45 s per process). The converter also needs one
statement per line: with several statements on one line it silently drops gates. All
generated files use one statement per line.

## Caveats

* CLIQ runs as a native process; the Python tools as a Python process (**process**) and,
  for **sim**, timed from inside it. Only the **process** columns measure the same thing
  for all tools. CLIQ's **sim** is the time `frun` reports, which leaves out parsing and the
  `expect` step; the Python tools' **sim** includes returning the state as NumPy.
* With `frun` CLIQ does not output the state, while the Python tools hand it back as an
  array. For `vqe` everyone returns the same thing (one energy).
* Single thread only. Aer, qsim and Qulacs all scale with OpenMP threads, and CLIQ's circuit
  simulation is single-threaded, so with all cores the gap at 22–24 qubits would widen in
  their favour. `run.py --threads N --cpus 0-11` runs that comparison.
* Each tool runs with its defaults (Aer and qsim gate fusion on). qsim works in single
  precision, all the others in double.
* Timeouts are per run (180 s). After a tool times out, it is not run at the larger sizes of
  that workload.
