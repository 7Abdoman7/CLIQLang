<div align="center">

<h1>
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/logo/cliq-lockup-dark.svg">
    <img src="assets/logo/cliq-lockup-light.svg" alt="CLIQ" width="420">
  </picture>
</h1>

<p><strong>Quantum circuits in your terminal</strong></p>

<p>
  CLIQ works like a debugger for quantum circuits: step through gate by gate and watch the state
  change, or run it all at once at full speed.
</p>

<p>
  <a href="https://github.com/7Abdoman7/CLIQLang/actions/workflows/ci.yml"><img alt="CI" src="https://img.shields.io/github/actions/workflow/status/7Abdoman7/CLIQLang/ci.yml?branch=main&label=CI"></a>
  <a href="https://github.com/7Abdoman7/CLIQLang/releases"><img alt="Release" src="https://img.shields.io/github/v/release/7Abdoman7/CLIQLang?label=release&color=blue"></a>
  <a href="https://pypi.org/project/cliq-lang/"><img alt="PyPI" src="https://img.shields.io/pypi/v/cliq-lang?label=PyPI&color=blue"></a>
  <a href="LICENSE"><img alt="License: MIT" src="https://img.shields.io/badge/license-MIT-green"></a>
  <a href="https://doi.org/10.5281/zenodo.25117347"><img alt="DOI 10.5281/zenodo.25117347" src="https://img.shields.io/badge/DOI-10.5281%2Fzenodo.25117347-1682D4?logo=zenodo&logoColor=white"></a>
  <a href="https://www.rust-lang.org"><img alt="Rust 1.88+" src="https://img.shields.io/badge/rust-1.88%2B-orange?logo=rust"></a>
</p>

<p>
  <a href="https://cliqlang.org/"><strong>cliqlang.org</strong></a> ·
  <a href="https://cliqlang.org/playground/">Playground</a> ·
  <a href="#install">Install</a> ·
  <a href="#quick-start">Quick start</a> ·
  <a href="#usage">Usage</a> ·
  <a href="https://cliqlang.org/#/walkthrough">Walkthrough</a> ·
  <a href="https://cliqlang.org/#/learn">Guide book</a> ·
  <a href="docs/examples/">Examples</a> ·
  <a href="CHANGELOG.md">Changelog</a>
</p>

</div>

---

CLIQ is a small language for writing quantum circuits, and a fast simulator for running them.
You write a circuit in a plain `.cliq` text file, open it in the interactive `cliq>` prompt,
and step through it gate by gate while watching the quantum state change. CLIQ also has a
**VQE mode** that tunes a circuit's angles to find the lowest energy of a Hamiltonian.

CLIQ also reads and writes **OpenQASM 2.0 and 3.0**, and prints results as **JSON**, so
circuits from Qiskit and other tools run in CLIQ and the answers can be compared number by
number. Its gates use Qiskit's matrices, global phase included.

CLIQ is a single native binary written in Rust. It needs no Java and no other runtime.

## Demo

Write a circuit, step through it, watch the state.

```text
# bell.cliq: two qubits that always agree
H [0]
X [0] [1]
```

```text
$ cliq bell.cliq
cliq> run
--> Applying Step 1/2: L2: H C[] T[0]
--> Applying Step 2/2: L3: X C[0] T[1]
Final State Vector:
  |00⟩ : 0.7071 (P = 0.500000)
  |11⟩ : 0.7071 (P = 0.500000)
```

## Features

| | |
|---|---|
| **Step through circuits** | The interactive `cliq>` prompt applies gates one at a time with `forward` and `backward`, and can `draw` the circuit. |
| **A small, readable language** | Gates, controls, macros, loops, measurement with classical control, oracles, noise models and custom `MATRIX` gates. |
| **VQE mode** | Mark angles with `@` and tune them with `bfgs`, `lbfgs`, `cobyla` or `spsa`; built-in UCCSD and QAOA ansatz and Hamiltonian helpers. |
| **Works with other tools** | Reads and writes OpenQASM 2.0 and 3.0, prints JSON, and uses Qiskit's gate matrices, so results can be compared with Qiskit. |
| **Several backends** | State vector (default), density matrix, stabilizer (Clifford circuits, thousands of qubits) and matrix product state. |
| **Fast** | Gate fusion and AVX2/FMA kernels, multi-threaded. Numbers against Qiskit Aer, Cirq, qsim and Qulacs are in [benchmarks/RESULTS.md](benchmarks/RESULTS.md). |
| **Noise** | Noise for every gate, one gate or one qubit, noise that grows while a qubit waits (`T1`, `T2`, idle), joint two-qubit errors, one-sided readout errors and channels of your own. Sampled, or exact with `--density` (up to 13 qubits). The errors of six real IBM chips built in (`NOISE FROM ibm_fez`, a dated snapshot), and `cliq noise` to compare ideal and noisy and see what hurts most. Noise runs on the stabilizer and MPS backends too (large circuits), VQE shows the noisy energy beside the ideal one, and `--mitigate` takes noise back out (readout inversion, zero-noise extrapolation). |
| **Chips and SWAPs** | Give the circuit a chip shape, a bundled IBM coupling map or your device's wiring from a Qiskit, pytket or Braket file, place the qubits, and see the SWAPs it costs with `cliq map`. Add `NOISE SWAP` and a better placement gives better results. |
| **Real hardware** | Send a circuit to IBM Quantum, IonQ or Amazon Braket. Nothing is submitted without your confirmation. |
| **Python and Jupyter** | `pip install cliq-lang` runs CLIQ, OpenQASM, Qiskit and Cirq circuits on the same simulator. |
| **Editor tools** | VS Code extension, a language server (`cliq lsp`) and a [playground](https://cliqlang.org/playground/) that runs in the browser. |
| **Learn by doing** | A [guide book](book/README.md) from one qubit to VQE, with exercises that `cliq check` grades, or [the website](https://cliqlang.org/#/learn) in your browser. |

## Install

### Prebuilt binary

Each [release](https://github.com/7Abdoman7/CLIQLang/releases) has an archive per platform:

| Platform | Archive |
| --- | --- |
| Linux x86_64 | `cliq-v<version>-x86_64-linux.tar.gz` |
| macOS Apple Silicon | `cliq-v<version>-aarch64-macos.tar.gz` |
| macOS Intel | `cliq-v<version>-x86_64-macos.tar.gz` |
| Windows x86_64 | `cliq-v<version>-x86_64-windows.zip` |

Each has a `.sha256` next to it. On Linux or macOS:

```bash
tar xzf cliq-*-linux.tar.gz                    # or cliq-*-macos.tar.gz
mkdir -p ~/.local/bin
install -m 755 cliq-*/cliq ~/.local/bin/cliq   # make sure ~/.local/bin is on your PATH
cliq                                           # prints the usage line
```

On macOS, a downloaded binary is quarantined; clear it with `xattr -d com.apple.quarantine ~/.local/bin/cliq`.
On Windows, unzip and put `cliq.exe` in a folder on your `PATH`.

### With cargo

You need Rust (<https://rustup.rs>).

```bash
cargo install --git https://github.com/7Abdoman7/CLIQLang cliq
```


<details>
<summary><b>Build from source</b></summary>


You need Rust (<https://rustup.rs>).

```bash
git clone https://github.com/7Abdoman7/CLIQLang.git
cd CLIQLang
./install-global.sh      # builds a release binary and links it to ~/.local/bin/cliq
```

Or build without installing: `cd release && ./build.sh` puts the binary at `release/bin/cliq`.
`release/setup.sh` (Linux) and `release/setup.bat` (Windows) install it.

</details>


### Python package

```bash
pip install cliq-lang      # the package is cliq-lang on PyPI; import it as `cliq`
```

It runs CLIQ circuits from Python and Jupyter (see [From Python and Jupyter](#from-python-and-jupyter)).
It does not include the `cliq` command; install that one of the ways above.

### VS Code extension

Install **CLIQ** from the [VS Code Marketplace](https://marketplace.visualstudio.com/items?itemName=7Abdoman7.cliq-lang),
or from a terminal:

```bash
code --install-extension 7Abdoman7.cliq-lang
```

Open a `.cliq` file for highlighting, snippets, diagnostics and the play button. The extension
needs `cliq` on your `PATH` (or the setting `cliq.server.path`). See
[`editors/vscode`](editors/vscode/README.md).


## Quick start

Save the Bell-pair circuit from the [demo](#demo) as `bell.cliq`, then:

```bash
cliq bell.cliq                                            # open the interactive prompt
cliq bell.cliq --expect "ZZ"                              # exact expectation value
cliq bell.cliq --json --shots 1000 --seed 1               # state, probabilities and counts as JSON
cliq bell.cliq --to-qasm                                  # print the circuit as OpenQASM 3.0
```

Every feature has a runnable file in [`docs/examples/`](docs/examples/), and the
beginner-friendly [Walkthrough](docs/WALKTHROUGH.md) explains them one by one.

## Usage

```text
cliq <file.cliq | file.qasm> [options]
```

<details>
<summary><b>All command-line options</b></summary>


| Option | What it does |
|---|---|
| (none) | Open the circuit in the interactive `cliq>` prompt (`.qasm` files are read as OpenQASM) |
| `--vqe` | Run a circuit with `@` parameters in VQE mode |
| `--optimizer NAME`, `--init zero` | With `--vqe`: `bfgs` (default), `lbfgs`, `cobyla` or `spsa`; start the first run at zero |
| `cliq ansatz uccsd` / `qaoa` | Print a UCCSD or QAOA circuit for VQE |
| `cliq hamiltonian --openfermion FILE` / `--maxcut EDGES` | Print a Hamiltonian for the VQE prompt (`@FILE` also reads one there) |
| `--qasm` | Read the file as OpenQASM whatever its name |
| `--to-qasm`, `--to-qasm2` | Print the circuit as OpenQASM 3.0 / 2.0 |
| `cliq map FILE [--json]` | Show the circuit on its chip: which chip qubit each qubit sits on, and the SWAPs that costs (`cliq map --chips` lists the chips). `--save-layout F` writes the start mapping as Qiskit's `initial_layout`; `--routed` checks a circuit that is already on chip qubits and exits with 1 for gates on unjoined ones |
| `cliq draw FILE [width]` | Print the picture of the circuit (up to 1024 qubits) |
| `cliq noise FILE [--json]` | Ideal and noisy chances side by side, total variation distance, fidelity and what each source of noise costs (`--noise ibm_fez` for a real chip's errors) |
| `--chip SHAPE`, `--map PAIRS` | The chip (`"line 5"`, `"grid 2x3"`, `ibm_torino`, a chip file, ...) and placement (`"0->2,1->0"` or a `.json` layout), instead of the file's `CHIP` and `MAP` lines; for `cliq map`, the prompt, `--to-qasm --mapped` and, with `NOISE SWAP`, `LINK`, `T1`, `T2` or `IDLE`, `--json` and `--expect` |
| `--minimize M` | What the router keeps small on the chip: `swaps` (default) or `depth`; `cliq map FILE --compare` shows the routers side by side |
| `--mapped` | With `--to-qasm` or `--to-qasm2`: write the circuit on the chip's qubits, routing SWAPs included |
| `--to-cliq` | Print an OpenQASM file as CLIQ source |
| `--json` | Run the circuit and print the state vector, probabilities, per-qubit marginals and measured bits as JSON |
| `--expect OBS` | Print the exact expectation value of a Pauli sum, such as `"Z0 Z1 + 0.5*X0"` or `"ZZ"` (repeatable; added to the JSON with `--json`) |
| `--shots N` | With `--json`: also sample `N` shots and report the counts, overall and per qubit; for OpenQASM that measures into classical bits, over those bits |
| `--qubits LIST`, `--memory` | With `--json`: the distribution over some qubits; every shot's bitstring |
| `--no-state` | With `--json`: leave out the state vector and probabilities (2^n numbers each), when only expectation values, counts or marginals are wanted |
| `--density` | With `--json` or `--expect`: evolve the density matrix, so `NOISE` is applied as exact channels instead of sampled; up to 13 qubits. The JSON has `density_matrix`, `purity` and `trace` in place of `statevector` |
| `--backend stabilizer\|mps` | With `--json` or `--expect`: run on a stabilizer tableau (Clifford circuits, thousands of qubits) or a matrix product state (low entanglement, tens to hundreds of qubits); the default is the state vector. `NOISE` is sampled, one noisy history per shot. No `--qubits`, no `--density` |
| `--mitigate HOW` | With `--expect` (or `--vqe`): take noise back out of a value, `HOW` being `readout`, `zne` or `readout,zne`; raw and corrected values with their shot errors (`--shots N`, default 4096; up to 13 qubits) |
| `--approximate` | With `--backend stabilizer`: apply relaxation as Pauli errors where `T2` is longer than `T1`, and label the result |
| `--bond-dim N`, `--cutoff X` | With `--backend mps`: keep at most `N` singular values per cut (default 1024) and drop values while the discarded weight stays below `X` (default 1e-16); the JSON reports `max_bond`, `truncation_error` and `fidelity_estimate` |
| `--noise FILE` | Add the noise rates of a file (`DEP = 0.01`, `DEP CNOT = 0.02`, `MEAS_ERROR [0] = 0.03`), as `NOISE FROM "FILE"` in the circuit does |
| `--legacy-seed` | With `--json` or `--expect`: a noisy circuit draws from `--seed` as CLIQ 2.6.0 and earlier did |
| `--seed N` | Seed every random choice (measurements, noise, shots); the JSON reports the seed it used |
| `--bit-order q0-left\|q0-right` | Bit order of bitstrings, state vector and compact Pauli strings; `q0-right` (also `--qiskit-order`) is Qiskit's |

</details>


```bash
cliq bell.qasm --json --shots 1000 --seed 1 --qiskit-order   # compare with Qiskit
cliq bell.cliq --expect "ZZ" --expect "XX - YY"               # exact expectation values
cliq circuit.cliq --to-qasm > circuit.qasm                     # take a CLIQ circuit elsewhere
cliq noisy.cliq --density --expect "Z0"                        # exact noisy expectation value
cliq noisy.cliq --expect "Z0 Z1" --mitigate readout,zne         # noise taken back out
cliq ghz2000.cliq --backend stabilizer --json --shots 1000 --no-state   # Clifford circuit, 2000 qubits
cliq chain.cliq --backend mps --bond-dim 32 --json --no-state --expect "Z0 Z49"
```

The OpenQASM import covers registers, every gate of `qelib1.inc` and `stdgates.inc`, `gate`
definitions, the `ctrl`/`negctrl`/`inv`/`pow` modifiers, measurement, `if`/`else` and `while`
on measured bits. Other constructs (`reset`, `for`, classical variables, timing) stop with an
error naming the line. See the [Walkthrough, chapter 17](docs/WALKTHROUGH.md#17-working-with-other-tools-openqasm-and-json).

<details>
<summary><b>Commands inside the <code>cliq&gt;</code> prompt</b></summary>


Inside the `cliq>` prompt:

| Command | What it does |
|---|---|
| `forward` / `f` | Apply the next gate and show the new state |
| `backward` / `b` | Undo the last gate, with what it measured (up to 19 qubits) |
| `run` | Run from the current step to the end |
| `run <shots>` | Run the whole circuit, measure every qubit `shots` times, show counts |
| `frun` / `rrun` | Run the gates that are left without showing each step / reset and run from the start |
| `state`, `show 0,2` | Show the state vector / marginal probabilities of some qubits |
| `expect Z0 Z1 + 0.5*X0` | Expectation value of a Pauli sum in the current state |
| `draw [width]` | Draw the whole circuit |
| `map`, `map 0 3`, `map auto`, `map save`, `map minimize depth` | With a chip: show the mapping and SWAPs; move circuit qubit 0 to chip qubit 3; take CLIQ's suggestion; write the `MAP` line into the file; keep the depth small instead of the SWAPs (`map minimize swaps` to go back) |
| `recompile` | Reload the file after you edit it |
| `reset`, `help`, `exit` | Start over, list commands, quit |

</details>


Useful environment variables: `CLIQ_SEED` makes measurements repeatable and chooses the noise
(at the prompt and on the command line, the same results as `--seed`), `CLIQ_THREADS`
sets how many threads the simulator and VQE use (default: all logical CPUs),
`CLIQ_COLOR=always|never` (or `NO_COLOR`) controls colour, `CLIQ_DRAW_WIDTH` sets the drawing
width.

<details>
<summary><b>Speed</b></summary>


`frun` and the one-shot `--json`/`--expect` run are the fast paths. From 12 qubits (`frun`) or
14 (`--json`) they fuse neighbouring gates into blocks of up to 4 qubits (5 on several threads
past 20 qubits) and apply each block in one pass over the state, with AVX2/FMA kernels on CPUs
that have them. From 2^17 amplitudes the kernels run on all cores. Results agree with the
gate-by-gate run to about 1e-17. `CLIQ_FUSION=0` turns fusion off, `CLIQ_FUSION=2..5` sets
the block size, and `CLIQ_NO_SIMD=1` uses the plain loops. Stepping with `forward`/`backward`
is unchanged. Numbers against Qiskit Aer, Cirq, qsim and Qulacs are in
[benchmarks/RESULTS.md](benchmarks/RESULTS.md).

</details>

## Put your circuit on a chip

On real hardware a qubit talks only to its neighbours; to bring two others together, one has to
be moved with a **SWAP**. Name a chip with `CHIP`, place your qubits with `MAP`, and `cliq map`
counts the SWAPs:

```text
$ cliq map docs/examples/32-chip.cliq
Chip: line 4 (4 qubits, 3 links)
Mapping (yours): q0 on 1, q1 on 0, q2 on 2, q3 on 3

  0:q1──1:q0──2:q2──3:q3

SWAPs: 1   Gates on 2+ qubits: 3   Depth: 4 -> 5
  line 8: CX q0, q3 needs SWAP 1<->2
Note: exact: no routing from your mapping needs fewer SWAPs with the gates in this order

MAP 0->1, 1->0, 2->2, 3->3
```

The router looks ahead, and on small chips finds the fewest SWAPs for your gate order.
`--minimize depth` keeps the circuit short instead (it can need nearly twice the SWAPs), and
`cliq map FILE --compare` shows the old walk, the look-ahead and the exact router side by side.

`CHIP` can be `line N`, `ring N`, `grid RxC`, `star N`, `full N`, your own `links 0-1, 1-2`, or an
IBM chip such as `ibm_torino` (`cliq map --chips` lists them). Without `MAP`, CLIQ suggests one.
It can also be a file, `CHIP file lab.txt` or `--chip lab.json`: text pairs, or the JSON of a Qiskit
backend configuration, a pytket `Architecture` or Amazon Braket device properties. `--map` takes a
Qiskit layout as a `.json` list, `--save-layout` writes one, and `cliq map FILE --routed` checks a
circuit another tool already routed.

Above 24 qubits (up to 1024) nothing is simulated, but `cliq FILE` still opens the prompt for
`draw`, stepping and `map`, and `cliq draw FILE` prints the picture.
The state and counts are exactly the same with or without these lines, unless you make the SWAPs
noisy: with `NOISE SWAP = 0.02` (or `NOISE LINK 0-1 = 0.05` for one link) each routing SWAP can go
wrong, so a better `MAP` gives better results in shots, the prompt and `--density`.
With `NOISE T1`, `T2` or `IDLE` the SWAPs also take time, so the other qubits age while they wait,
and the results change with `--chip` and `--map` too.
[Walkthrough 19.9](docs/WALKTHROUGH.md#199-chips-and-swaps-chip-map-and-cliq-map) has the rest.

## Build a circuit by clicking

In the [playground](https://cliqlang.org/playground/), the guide book and VS Code (`CLIQ: Open Circuit Builder`)
you can pick a gate and click a wire, or drag it there. Your CLIQ text stays the source: each edit
changes only the lines it needs, so comments survive. You can also move, delete and undo, make your
own gate from a matrix, and step through with a slider. Gates that come from loops, `if`, `while`,
`WITH`, `ORACLE` or macros show as locked boxes.

## Real quantum hardware


CLIQ can send a circuit to IBM Quantum, IonQ or Amazon Braket, through their REST APIs (it calls
the `curl` program that Windows 10+, macOS and Linux ship with, so there is nothing extra to
install). It writes the circuit as OpenQASM, translates it to the device's native gates and
connectivity (IBM's coupling maps are bundled, so a dry run places the qubits and counts SWAPs offline), checks it, and prints the result in the same table or `--json` the simulator uses.

```bash
cliq run bell.cliq --device ibm:ibm_fez --dry-run   # checks + exactly what would be sent; no network, no credentials
cliq estimate bell.cliq                              # simulator memory/time, hardware time and cost (estimates)
cliq doctor --online                                 # check curl and the credentials
cliq login ibm                                       # or set IQP_API_TOKEN + CLIQ_IBM_CRN / IONQ_API_KEY / AWS_* in the environment
cliq devices                                         # what each service offers
cliq run bell.cliq --device ionq:simulator           # asks before it submits (or add --yes)
cliq job status last                                 # also: job results | wait | cancel, and cliq jobs
```

Nothing is submitted without your confirmation (a prompt, or `--yes` without a terminal), and
credentials are only read from the environment or an owner-only file, never printed or logged.
**Status:** tested against mock servers with the real `curl`, and run for real on **IonQ's cloud simulator** (login, devices, submit, poll, result, qubit order). IBM Quantum and Amazon Braket have not been run against the live services yet: try Braket's `sv1` (a few cents) first and report what you see.

The same commands work at the `cliq>` prompt, with the circuit already loaded:

```text
$ cliq bell.cliq
cliq> login ionq                 # asks for the key, hides it as you type
cliq> device ionq:simulator      # or: devices ionq, to see what is available
cliq> preflight                  # checks the circuit for that device; nothing is sent
cliq> run 1000 hardware          # shows the estimate and asks before it submits
cliq> job status last            # also: job results | wait | cancel, jobs
cliq> hardware                   # what is set up, and a first run step by step
```

`run 1000 on ibm:ibm_fez` names the device in the command, and `estimate`, `stats`, `explain`,
`tokens` and `doctor` work there too. `run 1000` (no device) is still the simulator.
`cliq tokens`, `cliq stats` and `cliq explain` show a circuit's lexer tokens, statistics and a
plain-words walk-through. Devices, limits and what is not supported yet (`if`/`while` on
hardware, `NOISE`) are in the [Walkthrough, chapter 19](docs/WALKTHROUGH.md#19-real-quantum-hardware).

## The language at a glance


```text
# Gates: GATE [controls] [targets]; a single list means targets only
H [0]
X [0] [1]                 # CNOT: control 0, target 1
X [0,1] [2]               # Toffoli: any gate takes any number of controls
CCZ [0,1,2]               # also CH, CZ, CSWAP, CRx/CRy/CRz(angle), CP: controls first, one list
Rx(pi/2) [2]              # rotations take an angle in radians
SWAP [] [0,1]
Sdg [0]                   # also Tdg, SX, SXdg
U3(pi/2, 0, pi) [1]       # also U, U2, U1, P (phase)
ISWAP [] [0,1]            # also RXX, RYY, RZZ(angle)
H [range(0,3)]            # qubits 0, 1, 2

DEFINE THETA = pi/4       # named constants
Ry(THETA) [0]

MACRO BELL [a, b]:        # reusable recipes
    H [a]
    X [a] [b]
end
BELL [2, 3]

MEASURE [0]
if [0] == 1:              # classical control on measured bits
    X [1]
endif

for [3]:                  # loops: for, while, with break/continue
    H [0]
endfor

ORACLE [0,1] [2] b[01,10] # flip qubit 2 when the inputs are 01 or 10
NOISE BITFLIP = 0.1       # noise models, including readout error
NOISE DEP CNOT [1] = 0.02 # ...for one gate or qubit; NOISE FROM "file" loads them
# NOISE FROM ibm_fez      # or the errors of a real IBM chip
NOISE T1 = 100us          # qubits age as they wait; also T2, IDLE, TIME
NOISE DEP2 CNOT = 0.01    # a joint error; KRAUS: defines your own
Ry(@) [0]                 # @ marks an angle for VQE mode to tune
```

Custom `MATRIX` gates are supported too. For the full guide, start with the beginner-friendly
**[Walkthrough](docs/WALKTHROUGH.md)**, also [on the website](https://cliqlang.org/#/walkthrough) with circuits you can edit and run. Every feature has a runnable file in
[`docs/examples/`](docs/examples/), from a coin flip up to teleportation, Grover search and
noisy GHZ states.

## From Python and Jupyter


The [`python/`](python/README.md) package runs CLIQ, OpenQASM, Qiskit and Cirq circuits on the
same simulator, with the same seeds and results as `cliq --json`:

```python
import cliq

r = cliq.run("H [0]\nX [0] [1]\n", shots=1000, seed=7)
r.counts                  # {'00': 498, '11': 502}
r.statevector             # numpy array
r.expectation("Z0 Z1")    # 1.0
cliq.run(qiskit_circuit, shots=1000, bit_order="qiskit")
cliq.mapping("H [0]\nX [0] [1]\n", chip=[(0, 1), (1, 2)])          # or a CouplingMap, backend, Architecture
cliq.check_routed("H [0]\nX [0] [2]\n", "line 3").ok               # False: 0 and 2 are not joined
```

Install it with `pip install cliq-lang` (or build from a checkout with `cd python && pip install .`,
which needs Rust). It runs every simulator (`cliq.simulate(..., backend="density" | "stabilizer" | "mps")`) and VQE
(`cliq.vqe`, `cliq.uccsd`, `cliq.maxcut`) and the hardware and helper commands
(`cliq.hardware.preflight`, `run(..., confirm=True)`, `devices`, `job`, `stats`, `estimate`; see the
[package docs](python/README.md#quantum-hardware-and-the-helper-commands)). See the
[quick-start notebook](python/examples/quickstart.ipynb).

## Learn quantum computing with CLIQ


The **[guide book](book/README.md)** is a hands-on course from a single qubit to VQE:
superposition, measurement, entanglement, teleportation, Deutsch-Jozsa, Grover, the quantum
Fourier transform, error correction, the hydrogen molecule, and chips and SWAPs. Each chapter ends with
exercises where you write the circuit yourself, and `cliq check` grades it with hints.
You can take it [on the website](https://cliqlang.org/#/learn), with nothing to install, or in your terminal:

<details>
<summary><b>Example: grading an exercise</b></summary>

```text
$ cliq check 5.1-bell.cliq        # the starter file: no gates yet
Exercise 5.1: A Bell pair
✗ Not yet.
  The circuit has no gates yet. Write your answer below the comments in the file.
Hint 1 of 2: Put qubit 0 in a superposition, then copy its value onto qubit 1 with a controlled X.
  (cliq check 5.1-bell.cliq --hint 2 for the next one)
$ cliq check 5.1-bell.cliq        # after you add H [0] and X [0] [1]
Exercise 5.1: A Bell pair
✓ Passed
$ cliq check --list               # all 37 exercises
```

</details>

## Editor tools

- **VS Code** ([`editors/vscode`](editors/vscode/README.md)): syntax highlighting, snippets, a language client for `cliq lsp`, a play button and **CLIQ: Run with Backend...** (state vector, density matrix, stabilizer, MPS, VQE, error mitigation), OpenQASM export, cost estimates and hardware dry runs, exercise checking and a getting-started page. Install it from the [Marketplace](https://marketplace.visualstudio.com/items?itemName=7Abdoman7.cliq-lang) with `code --install-extension 7Abdoman7.cliq-lang`, or build it with `npm run package` and `code --install-extension cliq-lang.vsix`.
- **Language server**: `cliq lsp` speaks the Language Server Protocol over stdio. Diagnostics come from CLIQ's own parser, plus hover, completion, document symbols and go-to-definition. Any LSP client can use it.
- **Playground** ([cliqlang.org/playground](https://cliqlang.org/playground/)): the simulator compiled to WebAssembly, with an editor, live diagnostics, state vector, shots and OpenQASM import and export in the browser. To run it yourself: `editors/playground/build.sh`, then serve `editors/playground/web/`.

## Development


The source is in [`my-maven-project/rust/app`](my-maven-project/rust/app) (the folder name is
historical: CLIQ started as a Java/Maven project and was ported to Rust).

```bash
cd my-maven-project/rust/app
cargo build --release
cargo test --release
```

Behaviour is pinned by 3,323 recorded end-to-end cases in
[`my-maven-project/rust/app-cases`](my-maven-project/rust/app-cases), originally recorded from
the Java implementation. Where CLIQ's answer was changed on purpose, the case was recorded again and
the reason is in the design decisions below. Replay them against your build with
[rust-anything](https://crates.io/crates/rust-anything):

```bash
cargo install rust-anything --version 5.1.1 --locked
cd my-maven-project
rust-anything app replay --build rust/app/target/release/cliq .
```

CI runs the build, the unit tests and the full replay on every push and pull request.
The unit tests check the standard gates against matrices printed by Qiskit
([`experiments/qasm_gate_reference.py`](experiments/qasm_gate_reference.py)) and round-trip
OpenQASM through CLIQ. With Qiskit installed, `python3 experiments/qasm_qiskit_check.py`
compares CLIQ with Qiskit on 200 random circuits.
Design decisions are recorded in [`my-maven-project/rust/DECISIONS.md`](my-maven-project/rust/DECISIONS.md).

## Cite

If you use CLIQ in research, please cite it. The concept DOI
[10.5281/zenodo.25117347](https://doi.org/10.5281/zenodo.25117347) always resolves to the latest
version; [CITATION.cff](CITATION.cff) has the full metadata (GitHub's "Cite this repository" button reads it).

## Support

CLIQ is free and MIT licensed. The coffee behind it is neither. If it saved you an evening, you can
[support me on PayPal](https://paypal.me/Abdoman77). You get nothing in return except a warm feeling,
which has not been benchmarked. A star on the repository also works, and costs $0.00.

PayPal will show the name Abdelrahman Abdelkareem. That is also me, measured in a different basis.

## Changes

Every release is listed in [CHANGELOG.md](CHANGELOG.md).

## License

[MIT](LICENSE)
