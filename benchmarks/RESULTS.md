# Benchmark results: CLIQ vs Qiskit Aer, Cirq, qsim, Qulacs

Run on 2026-12-11 and 2026-12-12 with `benchmarks/run.py` (defaults: 4 workloads, qubits
4–24, 3 repeats, median reported, 1 thread, every process pinned to logical CPU 4, 180 s
timeout per run, timed-out processes killed).
Raw data: [results/results.json](results/results.json), [results/results.csv](results/results.csv);
circuits: [results/qasm/](results/qasm/); plots: [results/plots/](results/plots/). How the
numbers are taken is described in [README.md](README.md).

CLIQ appears in four rows:

* **`cliq`**: the headline CLIQ result. The QASM file is opened in CLIQ's prompt and `frun`
  is piped in (`printf 'frun\nexit\n' | cliq FILE.qasm`; for `vqe`, plus
  `expect <H>`). `frun` is the prompt's fast run: it runs every gate without printing, after
  fusing consecutive one-qubit gates on the same qubit, and reports its own elapsed time,
  which is the **sim** number.
* **`cliq-json`**: the one-shot `cliq FILE.qasm --json` mode, which writes the whole state
  vector and the probabilities as JSON.
* **`cliq-json-nostate`**: `cliq FILE.qasm --json --no-state`, the same run without the
  2ⁿ-number arrays (only the summary and the `--expect` values).
* **`cliq-json-2.1.0`**: `--json` in CLIQ 2.1.0, before the fix described in
  [the `--json` mode](#fixed-the---json-mode), kept for the before/after comparison.

Two runs make up the data:

1. **2026-12-11, CLIQ 2.1.0** (commit `ece6755`), all tools. Supplies the Cirq, qsim, Qulacs
   and `cliq-json-2.1.0` rows.
2. **2026-12-12, CLIQ at `09f7c26`** (`main` after the merge of the `--json` fix, PR #9),
   rerunning `cliq`, `cliq-json`, `cliq-json-nostate` and Qiskit Aer (Aer is the correctness
   reference, so its rows are from this run).

Both runs used the same machine, settings and QASM files. Aer's process times in the two runs
are within 4% of each other at 22–24 qubits (for example `random`-24 14.5 s vs 14.2 s) and
within 9% everywhere else except `ghz`-16 (0.77 s vs 0.66 s). `cliq` (frun) is within 5% of
its 2.1.0 times at 22–24 qubits, except `vqe` (+5–7%), where computing ⟨H⟩ now takes longer
(see the note under the headline table).

## Latest run: 2026-12-12 on `main` at `c53244a` (the pre-2.3.0 audit)

`cliq`, `cliq-json`, `cliq-json-nostate` and Qiskit Aer were run again on `main` after the
hardware backends, the stabilizer and MPS backends, the LSP and the other 2.3.0 changes were
merged (`cliq 2.2.0` binary built from `c53244a` plus one help-text change; nothing in the
simulator changed since `09fd9b2` except the observable terms running on the thread pool).
Same script and settings as before (`run.py --merge`, 1 thread, CPU 4, 3 repeats), the same
QASM files, the system Python's Qiskit 2.3.0 and Aer 0.17.2. The Cirq, qsim and Qulacs rows are
from the 2026-12-11 run. **Every CLIQ row (28 per mode) agrees with Aer**; no disagreement in
either run. Raw data: `results/results.json`, `results-threads/results.json`; plots:
`results/plots/`. This section supersedes the numbers in the update below where they differ
(they are within a few percent, mostly a little faster).

One thread, process / sim in seconds, median of 3:

| workload, qubits | CLIQ | Aer | Cirq | qsim | Qulacs |
|---|---|---|---|---|---|
| ghz, 24 | **0.45** / 0.37 | 1.64 / 1.41 | 3.19 / 0.46 | 3.05 / **0.32** | 0.54 / 0.40 |
| qft, 22 | **0.52** / 0.50 | 1.74 / 1.51 | 6.08 / 3.33 | 3.30 / **0.53** | 1.66 / 1.06 |
| qft, 24 | **2.45** / 2.37 | 7.40 / 7.07 | 19.02 / 16.22 | 5.33 / **2.56** | 5.79 / 5.17 |
| random, 20 | **0.17** / 0.16 | 0.92 / 0.71 | 4.69 / 1.83 | 2.93 / **0.07** | 0.72 / 0.58 |
| random, 22 | **0.79** / 0.76 | 3.28 / 3.06 | 12.36 / 9.47 | 3.28 / **0.41** | 3.05 / 2.89 |
| random, 24 | **3.46** / 3.37 | 13.87 / 13.60 | 46.18 / 43.31 | 5.02 / **2.15** | 13.55 / 13.40 |
| vqe ⟨H⟩, 22 | **0.96** / 0.49 | 1.91 / 1.69 | 6.64 / 3.82 | 3.29 / **0.47** | 2.89 / 2.76 |
| vqe ⟨H⟩, 24 | **4.31** / **2.28** | 7.80 / 7.59 | 18.63 / 15.81 | 5.19 / 2.36 | 12.39 / 12.24 |

Peak memory at `random`-24: CLIQ 261 MB, Aer 335 MB. qsim (single precision) is still the
fastest at simulation alone on `random`, from 20 qubits. Counting the whole process CLIQ is the
fastest tool on every row shown.

All cores (`--threads 20`, no pinning), process / sim:

| workload, qubits | CLIQ | Aer |
|---|---|---|
| ghz, 24 | **0.20** / **0.11** | 0.49 / 0.23 |
| qft, 22 | **0.27** / 0.24 | 0.50 / 0.23 |
| qft, 24 | **1.32** / 1.22 | 5.43 / **1.17** |
| random, 20 | **0.051** / **0.041** | 0.38 / 0.10 |
| random, 22 | **0.37** / **0.35** | 0.96 / 0.67 |
| random, 24 | **1.76** / **1.67** | 4.87 / 4.58 |
| vqe ⟨H⟩, 22 | **0.32** / 0.23 | 0.51 / 0.24 |
| vqe ⟨H⟩, 24 | **1.39** / **1.05** | 1.47 / 1.21 |

On all cores Aer is slightly ahead at simulation alone on `qft`-24 (1.17 s against 1.22 s) (`vqe`-22 is a tie); its whole-process time is higher because of Python
start-up and imports.

## Update 2026-12-12: faster simulation (ADR-058)

Commit `09fd9b2` on `feat/faster-sim` adds gate fusion, AVX2/FMA block kernels, multithreading
and cheaper `frun` history (see `my-maven-project/rust/PERF_PLAN.md`). `cliq`, `cliq-json`,
`cliq-json-nostate` and Qiskit Aer were run again with the same script, settings and QASM files
(1 thread, pinned to CPU 4); the Cirq, qsim and Qulacs rows below are from the 2026-12-11 run.
This run used the system Python's Qiskit 2.3.0 and Aer 0.17.2 (`benchmarks/.venv` was not
present), which only matters for Aer's own times. Raw data: `results/results.json`.

**Correctness: every CLIQ row (28 per mode) agrees with Aer.** Worst check-observable
difference: 5.0e-13 for `cliq` (the 12-decimal printout), 5.9e-15 for `cliq-json-nostate`.
Fused and gate-by-gate runs differ by about 1e-17.

Process / sim, seconds, median of 3, one thread. **Before** is `cliq` at `09f7c26` from the
headline table below.

| workload, qubits | CLIQ before | CLIQ now | Aer | qsim | Qulacs |
|---|---|---|---|---|---|
| ghz, 24 | 0.52 / 0.43 | **0.54** / 0.45 | 1.80 / 1.52 | 3.05 / **0.32** | **0.54** / 0.40 |
| qft, 16 | 0.063 / 0.054 | **0.008** / **0.004** | 0.28 / 0.018 | 2.80 / 0.063 | 0.59 / 0.007 |
| qft, 20 | 0.20 / 0.19 | **0.13** / **0.11** | 0.61 / 0.35 | 2.92 / 0.16 | 0.79 / 0.20 |
| qft, 22 | 1.11 / 1.08 | **0.67** / 0.64 | 1.94 / 1.67 | 3.30 / **0.53** | 1.66 / 1.06 |
| qft, 24 | 5.14 / 5.05 | **3.06** / 2.96 | 8.03 / 7.74 | 5.33 / **2.56** | 5.79 / 5.17 |
| random, 16 | 0.20 / 0.18 | **0.013** / 0.009 | 0.31 / 0.041 | 2.87 / **0.008** | 0.15 / 0.025 |
| random, 20 | 0.73 / 0.72 | **0.19** / 0.18 | 1.07 / 0.81 | 2.93 / **0.071** | 0.72 / 0.58 |
| random, 22 | 3.51 / 3.48 | **1.00** / 0.97 | 3.70 / 3.44 | 3.28 / **0.41** | 3.05 / 2.89 |
| random, 24 | 15.6 / 15.5 | **4.27** / 4.17 | 15.4 / 15.2 | 5.02 / **2.15** | 13.6 / 13.4 |
| vqe ⟨H⟩, 22 | 2.04 / 1.56 | **1.12** / 0.61 | 2.12 / 1.87 | 3.29 / **0.47** | 2.89 / 2.76 |
| vqe ⟨H⟩, 24 | 8.83 / 6.80 | **5.21** / 2.82 | 8.28 / 8.02 | 5.19 / **2.36** | 12.4 / 12.2 |

* On one core CLIQ is now the fastest **process** on every row except `vqe`-24, where qsim is
  ahead by 0.02 s (`ghz`-24 ties Qulacs). Its **sim** is 3.6× faster than before on `random`-24 and 1.7× on `qft`-24,
  ahead of Aer and Qulacs everywhere, and within 1.2–1.9× of qsim at 24 qubits (qsim computes
  in complex64, half the memory traffic; CLIQ stays in complex128). At 20–22 qubits on
  `random` qsim's **sim** is still 2.4–2.5× ahead.
* Below 20 qubits `frun` no longer copies the state after every step (`random`-16: 0.20 s and
  506 MB before, 0.013 s and 4 MB now); `backward` rebuilds those states only when used.
* For `vqe`-24 on one core, computing ⟨H⟩ (47 terms, one pass each) is 2.4 s of the 5.2 s.

**All cores** (`--threads 20`, no pinning; Aer with `max_parallel_threads=20`; every CLIQ row
agrees with Aer). Process / sim, seconds:

| workload, qubits | CLIQ | Aer |
|---|---|---|
| ghz, 24 | **0.24** / **0.14** | 0.67 / 0.35 |
| qft, 22 | **0.35** / **0.32** | 0.69 / 0.37 |
| qft, 24 | **1.64** / **1.53** | 2.51 / 2.08 |
| random, 20 | **0.061** / **0.049** | 0.47 / 0.18 |
| random, 22 | **0.50** / **0.47** | 1.51 / 1.20 |
| random, 24 | **2.17** / **2.06** | 5.82 / 5.39 |
| vqe ⟨H⟩, 22 | **0.41** / **0.31** | 0.71 / 0.41 |
| vqe ⟨H⟩, 24 | **1.73** / **1.32** | 2.33 / 2.03 |

Without fusion the laptop's memory bandwidth is used up by about two threads; with fusion
each pass does enough arithmetic for more cores to help. The ⟨H⟩ terms also run in parallel
on big states (`vqe`-24: 2.4 s → 0.4 s). Raw data: `results-threads/results.json`.

The rest of this document describes the 2.2.0 baseline (`09f7c26`) as measured before this
change.

## Machine

| | |
|---|---|
| CPU | 12th Gen Intel Core i7-12700H (6 P-cores + 8 E-cores, 20 logical CPUs); runs pinned to CPU 4, a P-core (max 4.7 GHz) |
| RAM | 15.2 GB |
| OS | Pop!_OS 22.04 LTS, Linux 7.2.15, x86_64 |
| Rust | rustc 1.100.1; CLIQ built with `cargo build --release`: commit `c53244a` for the latest run, `09fd9b2` and `09f7c26` for the earlier ones; `ece6755` (2.1.0) for `cliq-json-2.1.0` |
| Python | 3.10.12 |
| Libraries | qiskit 2.6.3, qiskit-aer 0.17.2, cirq-core 1.5.0, qsimcirq 0.22.1, qulacs 0.6.14, numpy 2.2.6 (all pins in [requirements.txt](requirements.txt)) |
| Threads | 1 for every tool: `OMP_NUM_THREADS` / `OPENBLAS_NUM_THREADS` / `MKL_NUM_THREADS` / `NUMEXPR_NUM_THREADS` / `QULACS_NUM_THREADS` / `CLIQ_THREADS` = 1, Aer `max_parallel_threads=1`, qsim `cpu_threads=1`; `taskset -c 4` |
| Precision | complex128 everywhere except qsim (complex64 only) |

This is a laptop that was also in normal desktop use during the runs. Most points' 3 repeats are
within 5% of each other. The exceptions are mostly the *first* repeat at 22–24 qubits, which
was slower, probably from memory being reclaimed after the previous tool's large process. The
worst cases were Aer `ghz`-24 in the first run (17.2 s, then 2.05 s and 2.05 s) and
`cliq-json` `qft`-24 in the second (39.7 s, then 13.7 s and 13.5 s). Medians are reported for
this reason, and every repeat is in `results.json`.

## Headline numbers

Median of 3. **process** = whole fresh process (start, imports, QASM load, simulate, output),
**sim** = the simulation alone (for CLIQ, the time `frun` reports; for the Python tools, their
own in-process timer around simulate + getting the state vector or energy back). Seconds.
The fastest **process** and the fastest **sim** in each row are in bold.

| workload, qubits | CLIQ (frun) process / sim | Aer process / sim | Cirq process / sim | qsim process / sim | Qulacs process / sim |
|---|---|---|---|---|---|
| ghz, 16 | **0.009** / 0.006 | 0.66 / 0.005 | 2.73 / 0.004 | 2.73 / **0.001** | 0.13 / **0.001** |
| ghz, 20 | **0.030** / 0.023 | 0.73 / 0.072 | 2.76 / 0.030 | 2.75 / **0.014** | 0.16 / 0.028 |
| ghz, 24 | **0.52** / 0.43 | 2.04 / 1.37 | 3.19 / 0.46 | 3.05 / **0.32** | 0.54 / 0.40 |
| qft, 16 | **0.063** / 0.054 | 0.68 / 0.016 | 2.78 / 0.050 | 2.80 / 0.063 | 0.59 / **0.007** |
| qft, 20 | **0.20** / 0.19 | 0.98 / 0.32 | 3.36 / 0.62 | 2.92 / **0.16** | 0.79 / 0.20 |
| qft, 22 | **1.11** / 1.08 | 2.17 / 1.50 | 6.08 / 3.33 | 3.30 / **0.53** | 1.66 / 1.06 |
| qft, 24 | **5.14** / 5.05 | 7.59 / 6.89 | 19.0 / 16.2 | 5.33 / **2.56** | 5.79 / 5.17 |
| random, 16 | 0.20 / 0.18 | 0.70 / 0.040 | 2.96 / 0.10 | 2.87 / **0.008** | **0.15** / 0.025 |
| random, 20 | 0.73 / 0.72 | 1.37 / 0.71 | 4.69 / 1.83 | 2.93 / **0.071** | **0.72** / 0.58 |
| random, 22 | 3.51 / 3.48 | 3.73 / 3.06 | 12.4 / 9.47 | 3.28 / **0.41** | **3.05** / 2.89 |
| random, 24 | 15.6 / 15.5 | 14.2 / 13.5 | 46.2 / 43.3 | **5.02** / **2.15** | 13.6 / 13.4 |
| vqe ⟨H⟩, 16 | **0.073** / 0.059 | 0.68 / 0.023 | 2.89 / 0.058 | 2.82 / **0.007** | 0.16 / 0.027 |
| vqe ⟨H⟩, 20 | **0.44** / 0.33 | 1.03 / 0.38 | 3.79 / 0.84 | 2.89 / **0.070** | 0.73 / 0.60 |
| vqe ⟨H⟩, 22 | **2.04** / 1.56 | 2.33 / 1.67 | 6.64 / 3.82 | 3.29 / **0.47** | 2.89 / 2.76 |
| vqe ⟨H⟩, 24 | 8.83 / 6.80 | 7.96 / 7.30 | 18.6 / 15.8 | **5.19** / **2.36** | 12.4 / 12.2 |

For `vqe`, CLIQ's **sim** is `frun` only. Computing ⟨H⟩ afterwards is in the **process**
time (process minus sim is 2.0 s at 24 qubits, up from 1.45 s in 2.1.0, most likely because
`expect` now sums with compensation, see the correctness finding below); for the others, ⟨H⟩
is inside **sim**.

### CLIQ's one-shot modes

Process time in seconds / peak memory in MB, median of 3. `cliq-json-nostate` is the one-shot
mode to use from scripts: it is within 6% of `frun` from 20 qubits up and holds one state
vector.

| workload, qubits | `cliq` (frun) | `--json --no-state` | `--json` | `--json` in 2.1.0 |
|---|---|---|---|---|
| ghz, 16 | 0.009 / 21 | 0.003 / 4 | 0.008 / 5 | 0.018 / 15 |
| ghz, 24 | 0.52 / 275 | 0.53 / 275 | 4.22 / 547 | 4.71 / 2931 |
| qft, 20 | 0.20 / 20 | 0.21 / 20 | 0.53 / 91 | 12.0 / 434 |
| qft, 22 | 1.11 / 71 | 1.17 / 72 | 3.20 / 360 | 53.6 / 1744 |
| qft, 24 | 5.14 / 275 | 5.31 / 275 | 13.7 / 1420 | timeout (>180 s) |
| random, 16 | 0.20 / 506 | 0.038 / 4 | 0.059 / 9 | 19.9 / 30 |
| random, 20 | 0.73 / 21 | 0.74 / 21 | 1.09 / 92 | timeout (>180 s) |
| random, 24 | 15.6 / 276 | 15.7 / 276 | 24.2 / 1414 | — |
| vqe ⟨H⟩, 20 | 0.44 / 20 | 0.43 / 20 | 0.78 / 92 | 161.5 / 434 |
| vqe ⟨H⟩, 22 | 2.04 / 72 | 2.04 / 72 | 4.00 / 357 | timeout (>180 s) |
| vqe ⟨H⟩, 24 | 8.83 / 275 | 8.97 / 275 | 17.6 / 1412 | — |

— : not run, after a timeout at fewer qubits.

### Peak memory (MB, max RSS of the whole process)

| workload, qubits | CLIQ (frun) | Aer | Cirq | qsim | Qulacs | `--json --no-state` | `--json` |
|---|---|---|---|---|---|---|---|
| ghz, 16 | 21 | 98 | 182 | 180 | 37 | **4** | 5 |
| random, 16 | 506 | 99 | 183 | 180 | 37 | **4** | 9 |
| qft, 16 | 165 | 98 | 182 | 180 | 92 | **4** | 9 |
| random, 20 | **21** | 114 | 243 | 197 | 67 | **21** | 92 |
| vqe, 20 | **20** | 114 | 275 | 196 | 51 | **20** | 92 |
| random, 22 | **72** | 162 | 451 | 244 | 163 | **72** | 358 |
| random, 24 | **276** | 354 | 1207 | 438 | 547 | **276** | 1414 |
| vqe, 24 | **275** | 354 | 1731 | 437 | 291 | **275** | 1412 |
| ghz, 24 | **275** | 353 | 1218 | 436 | 547 | **275** | 547 |

A 24-qubit complex128 state vector is 256 MiB (complex64: 128 MiB).

### Fixed costs (no circuit)

| | wall | max RSS |
|---|---|---|
| `cliq --version` | 0.002 s | 3 MB |
| CLIQ prompt on a 4-qubit file, then `exit` | 0.002 s | 3 MB |
| `python -c pass` | 0.010 s | 9 MB |
| `import` Qiskit + Aer | 0.67 s | 93 MB |
| `import` Qulacs (own converter) | 0.13 s ¹ | 35 MB ¹ |
| `import` Qulacs + Qiskit (for the `qft` loader) | 0.58 s | 87 MB |
| `import` Cirq | 2.73 s | 180 MB |
| `import` Cirq + qsimcirq | 2.74 s | 180 MB |

¹ from the `ghz` runs at 4 qubits, where load and simulation are ~0.

## Findings

**Whole-process time: CLIQ with `frun` is the fastest tool on `ghz` and `qft` at every
size, and on `vqe` through 22 qubits.** It starts in 2 ms and needs no
interpreter, so small and medium circuits finish before Python has imported a simulator.
On `qft`-20 it takes 0.20 s, against 0.79 s for the next tool (Qulacs) and 2.9 s for qsim.
`cliq --json --no-state` gives the same times in one shot.

**Simulation alone, on one core: CLIQ is in the same class as Aer and Qulacs, and qsim
is clearly fastest from 20 qubits up.**

* On `random` CLIQ's simulation is as fast as Aer's at 20 qubits (0.72 s vs 0.71 s),
  14% slower at 22 (3.48 s vs 3.06 s), 15% slower at 24 (15.5 s vs 13.5 s), and
  16% slower than Qulacs at 24.
* On `qft` CLIQ simulates faster than Aer at every size from 20 up (5.05 s vs 6.89 s at 24)
  and as fast as Qulacs. On `vqe` it is slightly faster than Aer (6.8 s vs 7.3 s at 24) and
  much faster than Qulacs (12.2 s).
* qsim simulates fastest from 20 qubits up: 2–8× ahead of the next tool on `random` and `vqe`
  (`random`-24: 2.15 s), and 1.3–2× on `qft`. This is gate fusion (it merges gates into larger matrices) plus complex64 arithmetic.
  CLIQ's `frun` only fuses runs of one-qubit gates on the same qubit, and computes in complex128.
* Below ~16 qubits Aer, qsim and Qulacs have smaller **sim** times than CLIQ (for example
  `random`-16: CLIQ 0.18 s, Qulacs 0.025 s, qsim 0.008 s). Part of that is the next point.

**Memory: at 20+ qubits CLIQ uses the least memory of all tools; below 20, `frun` can use
the most.** At 20–24 qubits the process holds about one state vector (complex128) plus a
byte per amplitude, for 276 MB at 24 qubits against 353 MB for Aer, 438 MB for qsim (even
in complex64), 547 MB for Qulacs and 1.2–1.7 GB for Cirq. Below 20 qubits
(`HISTORY_MAX_QUBITS`) `frun` keeps a copy of the state for every step so that the prompt's
`backward` can undo it, which costs memory and time. `random`-16 peaks at 506 MB, against
37 MB for Qulacs. This undo history is useful interactively but not for a batch run; the
one-shot `--json` modes keep none (`random`-16 with `--no-state`: 4 MB, 0.038 s).

**Correctness: every row agrees with Aer.** In 2.1.0 the one flagged row was `cliq` `qft`-24:
its check observables differed from Aer's by 4.0e-10, over the 1e-10 tolerance. The state was
exact (at 22 qubits it matched the analytic QFT state to 2e-18); the error came from summing the 2²⁴
terms of `expect` in order, which on a state whose amplitudes all have the same size lets the
rounding errors add up. `09f7c26` sums them with Neumaier compensation. Now:

| `qft` check observables, max \|Δ\| vs Aer | 22 qubits | 24 qubits |
|---|---|---|
| `cliq` (frun + `expect`), 2.1.0 | 8.3e-11 | 4.0e-10 ✗ |
| `cliq` (frun + `expect`), `09f7c26` | 4.9e-13 | 4.9e-13 ✓ |
| `cliq-json-nostate` (`--expect`, full precision), `09f7c26` | 4.8e-15 | 5.9e-15 ✓ |

The `cliq` values are printed to 12 decimals, so ~5e-13 is the rounding of the printout;
`--expect` in JSON gives every digit and agrees to 6e-15.

### Fixed: the `--json` mode

Fixed in `09f7c26` (merge of PR #9, commits `6d7e2f1` and `c0ee9b6`). In 2.1.0,
`cliq FILE --json` was very slow on dense states and used a lot of memory, for two reasons in
the output path, not the simulator:

1. **It printed every intermediate state.** `--json` ran the circuit through the prompt's
   step-by-step `forward` path, which after every gate formatted the whole non-zero part of
   the state vector as text and then threw it away (O(2ⁿ) formatting per gate), and kept an
   undo copy of the state below 20 qubits. Those runs are now quiet: no text, no history.
2. **It always wrote the whole state, built as one `String` per number.** The numbers are now
   written straight into the document, and `--no-state` leaves the state vector and the
   probabilities out.

Before → after (process time, peak memory):

| | `--json`, 2.1.0 | `--json`, `09f7c26` | `--json --no-state`, `09f7c26` | `cliq` (frun) |
|---|---|---|---|---|
| random, 16 | 19.9 s, 30 MB | 0.059 s, 9 MB | 0.038 s, 4 MB | 0.20 s, 506 MB |
| random, 20 | timeout (>180 s) | 1.09 s, 92 MB | 0.74 s, 21 MB | 0.73 s, 21 MB |
| qft, 22 | 53.6 s, 1744 MB | 3.20 s, 360 MB | 1.17 s, 72 MB | 1.11 s, 71 MB |
| qft, 24 | timeout (>180 s) | 13.7 s, 1420 MB | 5.31 s, 275 MB | 5.14 s, 275 MB |
| vqe, 20 | 161.5 s, 434 MB | 0.78 s, 92 MB | 0.43 s, 20 MB | 0.44 s, 20 MB |
| ghz, 24 | 4.71 s, 2931 MB | 4.22 s, 547 MB | 0.53 s, 275 MB | 0.52 s, 275 MB |

`--json` no longer times out anywhere in the sweep. What it still costs over `--no-state` is
the output itself: at 24 qubits the document is 1.2 GB (`ghz`: 285 MB, since its zeros are
short), and it is built in memory before it is written, so the peak is about one state vector
plus the size of the document. Writing the JSON as it is generated would bring the peak down to
that of `--no-state`.

## Correctness

Everything is compared with Qiskit Aer (the first repeat of each run saves its result).

* State-vector workloads, for Cirq, qsim, Qulacs and `cliq-json`: fidelity and the max amplitude
  difference after removing a global phase.
* `cliq` (frun): the prompt cannot print the state at full precision. Instead, an untimed second
  CLIQ process runs `frun` and then `expect` on 4n−1 Pauli terms (X, Y, Z on every qubit, Z Z
  on neighbours). Each printed value (12 decimals) is compared with the same value computed
  from Aer's state vector. `cliq-json-nostate` does the same with `--expect`, at full precision.
* `vqe`: |ΔE|.

| | worst over all runs | |
|---|---|---|
| state fidelity (Cirq, qsim, Qulacs, `cliq-json`) | 1.0 (to double precision) | ✓ |
| max amplitude diff, Cirq / Qulacs / `cliq-json` | 1.6e-15 | ✓ |
| max amplitude diff, qsim (complex64) | 2.2e-7 | ✓ (tolerance 1e-5) |
| `cliq` check observables, all workloads and sizes (12-decimal printout) | 5.0e-13 | ✓ |
| `cliq-json-nostate` check observables, all workloads and sizes | 5.9e-15 | ✓ |
| energy diff, `cliq` / `cliq-json` / `cliq-json-nostate` / Cirq / Qulacs | 4.8e-13 | ✓ |
| energy diff, qsim (complex64) | 4.5e-7 | ✓ |

## Loading the shared QASM files

| tool | loader | ghz | qft | random | vqe |
|---|---|---|---|---|---|
| CLIQ (all modes) | `cliq FILE.qasm` | ✓ | ✓ | ✓ | ✓ |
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
* Timeouts are per run (180 s); a timed-out process is killed. After a tool times out, it is
  not run at the larger sizes of that workload.
* `run.py` reads the first `--json` output of each point back to check it. At 24 qubits that
  file is 1.2 GB, and the first version of the parser needed ~6 GB to read it, which pushed
  the machine into swap and slowed the repeats that followed (a first 2026-12-12 pass had
  `vqe`-24 time out on its second repeat). The parser now reads it with about two copies of
  the bytes, and the numbers above are from a second pass with that parser.
