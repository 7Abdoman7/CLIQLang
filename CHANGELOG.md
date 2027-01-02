# Changelog

Notable changes to CLIQ, newest first. Design decisions and their reasons are in
[`my-maven-project/rust/DECISIONS.md`](my-maven-project/rust/DECISIONS.md) (the ADR numbers below).
The VS Code extension has its own [changelog](editors/vscode/CHANGELOG.md).

## 2.7.0 (2027-01-02)

- Fix: at the `cliq>` prompt, noise ignored `CLIQ_SEED`: `run <shots>` printed the same table for every seed, and
  `f`, `run` and `frun` had the same accidents. With the variable set, the prompt now draws noise as `--seed` does
  (ADR-078), so `run N` gives the counts of `--json --shots N --seed SEED`. Noisy results at the prompt with
  `CLIQ_SEED` set therefore differ from 2.6.0. Without it, and for circuits without noise, nothing changes. The
  VS Code extension gets this through the `cliq` it runs; Python and the playground have no prompt and already used
  their seed.
- Fix: with `NOISE FROM` an IBM chip, `cliq map` and the playground drew the chip as one large circle instead of
  its rows: the broken links that the noise data removes no longer move the qubits.

- **Noise on large circuits, noisy VQE and error mitigation** (ADR-077). `--backend mps` runs every kind of `NOISE`
  as sampled histories; `--backend stabilizer` runs Pauli errors and relaxation with `T2 <= T1`, and `--approximate`
  also a longer `T2` as Pauli errors, labelled so. VQE takes `NOISE` (and `--noise`): the angles are refined on the
  density-matrix energy, shown with the ideal energy at the same angles. `--mitigate readout|zne|readout,zne` with
  `--expect` or `--vqe` gives raw and corrected values with shot errors; also `mitigate` at the prompt,
  `cliq.mitigate` in Python, a Mitigate tab in the playground and an entry in VS Code's Run with Backend. VQE and the
  two backends refused `NOISE` before; other results do not change. With shots that run one by one, MPS reports the
  worst truncation of all of them; `--vqe` refuses `--shots`; Python's `vqe` returns `measured_energy`; a mitigated
  value whose shots all agree keeps an error bar, and a readout error close to 50/50 is warned about.

- Docs: the guide book (chapter 12), the website's feature list and the extension README now show wide circuits,
  chip files and mapping import; the team skills require this of every feature in its own pull request.

- **Wide circuits** (ADR-073). Above 24 qubits, up to 1024, `cliq FILE` now opens the prompt without simulating: `draw`,
  `f`, `b`, `map` and the hardware commands work, and `--json`, `--expect` and `--shots` refuse as before. New command
  `cliq draw FILE [width]`. The VS Code extension no longer marks such a circuit as an error and its builder draws it;
  the playground draws and maps it and says why there are no results (it simulates up to 22 qubits). In Python a wide
  `Circuit` can be made, exported and mapped.
- **Chip files** (ADR-073): `CHIP file NAME` in a circuit and `--chip PATH` read text pairs, a Qiskit backend
  configuration or list of pairs, a pytket `Architecture` or Amazon Braket device properties, keeping the device's qubit
  numbers; `--chip "device 10-11, 11-12, 3"` writes the same by hand. Python's `chip=` also takes pairs (list, set,
  numpy array), a Qiskit `CouplingMap` or backend, and a pytket `Architecture`. The extension highlights `CHIP file`.
  The playground cannot open files and says so.
- **Mappings to and from other tools** (ADR-073): `--map` takes a `.json` layout (Qiskit's `initial_index_layout()` or
  `{"0": 3}`), `cliq map --save-layout` writes one, and `cliq map FILE --routed --chip CHIP` checks a circuit that is
  already on chip qubits (exit 1 when a gate is on unjoined ones). Python: `map=` takes a list or a file, and
  `cliq.check_routed(circuit, chip)` is new. No extension command: use the terminal.
- **Noise of real chips, and a noise report** (ADR-076). `NOISE FROM ibm_fez` (or `--noise ibm_fez`) puts the
  circuit on the chip and applies its gate errors, `T1`, `T2` and one-sided readout errors, from a dated snapshot of
  six IBM chips built in (reduced from qiskit-ibm-runtime, Apache 2.0; `cliq noise --license`). With an account,
  `cliq devices ibm:ibm_fez` saves the current numbers on your computer. `cliq noise FILE` shows ideal and noisy
  chances side by side, total variation distance, Hellinger and state fidelity, and which source hurts most; also
  `noise` at the prompt, `cliq.noise_report` in Python, `CLIQ: Noise Report` in VS Code and a Noise tab in the
  playground (up to 14 qubits there). Above 14 qubits the report counts fewer shots by default (18 qubits: 125)
  and says how long it will take; `--shots` sets them. Circuits without `NOISE FROM` a chip give the same results as before.
- Fixed: when a routing SWAP cut a line such as `X [0] [1,2]` in two, `--density` applied the noise of its control
  twice; sampled shots applied it once. `--density` results of such circuits change.
- **Noise over time, on two qubits at once, and of your own** (ADR-075). `NOISE T1 = 100us` and `T2 = 80us` relax
  each qubit for as long as its gates and its waits take (`NOISE TIME` changes the gate times: 32 ns, 68 ns and
  2.3 us for the readout by default); `NOISE IDLE = p` hits a qubit for each layer it waits; `NOISE DEP2 CNOT = p`
  is a joint two-qubit error; `NOISE MEAS_ERROR = a b` reads 0 as 1 with chance `a` and 1 as 0 with chance `b`;
  `KRAUS: NAME = [..] [..]` with `NOISE CHANNEL NAME = p` is a channel of your own. Noisy shot counts with Pauli
  errors only and no measurement are faster, with the same results.
  On a chip, `T1`, `T2` or `IDLE` also put the routing SWAPs on the clock, so `--chip` and `--map` change the results.
  Works in the command line, the prompt, Python and the playground; the VS Code extension highlights, completes and
  has snippets for the new lines. No new command, option or Python function. Stabilizer, `mps`, VQE and hardware
  runs do not use these rates, as before.
- **Noise rates by gate and by qubit, and noise files** (ADR-074). `NOISE DEP CNOT = 0.02`, `NOISE DEP [0] = 0.01`
  and both together (`NOISE DEP CNOT [1] = 0.05`) override the rate for every gate; `NOISE { ... }` groups rates;
  `NOISE FROM "device.noise"` and `--noise FILE` read them from a file. Python: `noise=` on `cliq.run` and
  `cliq.simulate`. The VS Code extension highlights and completes the new lines. A noise line with a misspelled gate
  is now an error, no longer a skipped line, and so is a kind with no `=` (`NOISE DEP: 0.5`). `draw` lists the
  narrower rates. `NOISE FROM` reads only files below the
  circuit's folder, as `CHIP file` does (no `..`, absolute paths or links leading out); `--noise` takes any path.
  The playground and the website read rates written in the circuit, but have no files, so `NOISE FROM` does not work
  there. `--noise` does not go with `--vqe`, `--to-qasm` or `cliq map`, and rates are not sent to hardware.
- **Fixed: `--seed` gave the same noise for small seeds** (ADR-074). `NOISE BITFLIP = 0.3` on `X [0]` never flipped
  with `--seed 1` to `--seed 10`. **The state, probabilities, measurements and expectations of a noisy run with a seed
  (`--seed`, `CLIQ_SEED`, Python `seed=`) change**; shot counts and circuits without noise do not. `--legacy-seed`
  (Python `legacy_seed=True`) gives the old results.

## 2.6.0 (2026-12-30)

- Limits on nesting and gate width (ADR-072): expressions nest at most 200 deep and blocks 64, and the chip router takes gates of at most 64 qubits, each with a plain error. Messages write control characters from a file as `\x1b`, `cliq ... | head` ends quietly, and `map --json` prints noise rates as written (`0.3`).
- Python: the wheel and the source archive include the licence text.
- VS Code: the builder and Run File pass only simulator options from `cliq.run.extraArgs`; the builder keeps a fixed list and Run File drops `--yes`, `-y` and any argument that contains a quote.
- **Build circuits by clicking** (ADR-071). Pick a gate and click a wire, or drag it there, in the playground, the
  guide book on the website and a new VS Code panel (`CLIQ: Open Circuit Builder`), with touch or keyboard, undo,
  custom matrix gates and a step slider. The CLIQ text stays the source: each edit changes only the lines it needs.
  `cliq lsp` gained the requests behind it, to describe a circuit as a diagram and edit its text. No new command or
  option, and no change to the Python package: a click-and-drag builder needs a page.
- **Noise on routing SWAPs** (ADR-070). `NOISE SWAP = p` puts a depolarizing error on both chip qubits after each SWAP
  the router adds, and `NOISE LINK a-b = p` sets the chance for one link, so a better `MAP` now gives measurably better
  results in shots, the prompt's steps and `--density`. Both need a chip; without them results do not change. With them
  `--chip`, `--map` and `--minimize` also work with `--json`, `--expect` and `--density` (Python: `chip=`, `map=`,
  `minimize=` on `cliq.run` and `cliq.simulate`). `cliq map`, `cliq.mapping` and the playground show the rates on the
  links used and the chance that no SWAP goes wrong. The VS Code extension highlights both lines and
  has snippets for them.
- **A better SWAP router** (ADR-069). The router now looks ahead at the next gates, and on small chips finds the
  fewest SWAPs for the circuit's gate order. **It replaces the first router everywhere, the IBM dry run and submission
  included, so SWAP counts, suggested `MAP` lines and mapped circuits change**; simulation results do not. Choose what
  stays small with `--minimize swaps|depth` (`map minimize depth` at the prompt; depth can nearly double the SWAPs), and
  see the old walk, the look-ahead and the exact router side by side with `cliq map --compare`. Exported OpenQASM and
  IBM circuits drop CNOTs that cancel next to a SWAP. Python has `minimize=` and `compare=` (`cliq.mapping`,
  `to_qasm`, `hardware.run` and `hardware.preflight`); the playground has the swaps or depth choice, a comparison table
  and the SWAPs per link drawn on the chip. No change to the VS Code extension: use the command line or its terminal.
- **Chips, qubit mapping and SWAPs** (ADR-068). A circuit can name a chip with `CHIP` (`line`, `ring`, `grid`, `star`,
  `full`, your own `links`, or a bundled IBM coupling map) and place its qubits with `MAP`; `cliq map` draws it and
  counts the SWAPs, `--chip`, `--map` and `--to-qasm --mapped` work with any file, and the prompt has `map`, with
  routing SWAPs as their own steps in `draw`, `f` and `b`. Simulation results are unchanged. **`cliq run --dry-run` on
  IBM now places the qubits and counts SWAPs offline.** Python has `cliq.mapping`, `cliq.chips` and
  `to_qasm(..., mapped=True)`; the playground shows the chip and lets you drag qubits; the VS Code extension colours the
  two lines (no new panel: use `map` in its terminal). The guide book has a new chapter 12 with four "fewest SWAPs"
  exercises (37 in all).
- Maintenance: a release no longer waits for an Apple Silicon machine at GitHub, which often did not come. The macOS
  packages for Python and the program for Apple Silicon are now built on Linux (`scripts/build_mac.sh`), and the checks
  run those builds on a real Mac.
- Maintenance: the project's agent team has a workflow for making short videos (`.claude/skills/video-shorts`).

## 2.5.0 (2026-12-25)

- **Wrong results corrected: `run <shots>` runs the `if` and `while` blocks** (ADR-065). With more than 10 shots, a
  circuit without `NOISE` and with no `MEASURE` outside a block was, on most computers, counted as if its blocks were
  not there: a loop that repeats until it measures 1 gave 0 every time. Every shot now runs the whole circuit. **The
  counts of such circuits change.** At the prompt, a table of theirs that repeated from 11 to 999 shots no longer does:
  if the circuit measures, it draws fresh luck each time unless `CLIQ_SEED` is set. Nothing changes here for circuits
  without `if` and `while`. Prompt, `--json --shots`, Python package and playground (more than 5 qubits there);
  the stabilizer and MPS backends were right already.
- **Wrong results corrected: `frun` runs the gates that are left, each one once** (ADR-065). It counted groups of gates
  where the rest of the prompt counts gates. So `f` and then `frun` could skip gates (two `H` in a row ended as a coin
  instead of `|0⟩`), `run` after `frun` could apply the last gates again, and `state` and `draw` could show finished
  gates as still to do. Now `frun` starts at the step you are on and ends after the last gate, and `b` after it undoes
  the last step (one gate, or a whole `while`). A plain `frun` from the start gave the right state before and gives the
  same one now. Prompt only, so also the terminal the VS Code extension opens; `--json`, `--expect` and Python have no
  steps to count.
- **Wrong results corrected: `frun` with `NOISE BITFLIP` or `PHASEFLIP`** (ADR-065) gave a whole group of gates one
  chance of an error. Now every gate has its own, so `frun` ends in the same state as `run`. **The state after a noisy
  `frun` changes.** Prompt only; `--density`, `--json` and Python did not have the mistake.
- **`b` takes back the whole step** (ADR-065, ADR-066): the measured bits and the round of a `while` loop, and not only
  the state. Before, stepping back over a `MEASURE` and forward again could make an `if` choose differently, and `b`
  after a round of a `while` left the loop. Measuring again still draws a new result. Prompt only.
- **`b` in big circuits** (ADR-065, ADR-066). From 20 qubits CLIQ keeps no earlier states, but `b` still moved the step
  number, so the next `f` applied a gate a second time. Now it says that it cannot step back and changes nothing. Below
  20 qubits the states kept for `b` take at most 1 GB, where a long circuit could fill the memory: the last 128 steps
  at 19 qubits, 1,024 at 16. Prompt only.
- **Every step and message names the right line** (ADR-066). Inside loops, macros, `WITH`, and blocks with comments or
  empty lines, the line numbers were counted wrongly: the third round of a loop on line 2 said `L4`, and a mistake in a
  macro was reported on a line after the call. Now a step, an error, a warning, `cliq explain` and the marks in the
  editor all name the line where the text stands in your file. A macro's steps show the lines of its definition, and an
  error there says on a second line where the macro was called. For a `.qasm` file they are the lines of that file.
  Command line, Python package, language server (so also the VS Code extension) and playground; for OpenQASM the
  playground still counts the lines of the converted CLIQ text, which it shows.
- **`endfor` closes a `for` inside an `if` or a `while`** (ADR-066). Only `end` worked there, and `endfor` gave an error
  about a missing `end`. Command line, Python package, language server and playground.
- **Python: `warnings` is filled in** (ADR-065). `cliq.run` and `cliq.simulate` always returned an empty list, so a line
  that CLIQ skipped went unnoticed. The quick start notebook had one: `NOISE DEPOLARIZING 0.05` was ignored, and it is
  now `NOISE DEP = 0.05`. The command line printed these warnings already.
- **`run` shows its steps as it goes** (ADR-065) instead of collecting all of them first, which could fill the memory
  when there are many qubits. Prompt only.
- **Wrong results corrected: noise hits every qubit of a gate** (ADR-067). A gate's errors skipped its control qubits,
  so a controlled NOT had half of its noise. Now each qubit of the gate has its own chance of an error, targets first
  and then controls. **All noisy counts, states and expectation values of circuits with controlled gates change**, and
  `NOISE` breaks more runs than before: a Bell pair with 5% bit flips now has `<Z0 Z1>` = 0.81 with `--density`, and
  had 0.9. Prompt, `--json`, `--expect`, `--density`, Python package and playground; the stabilizer and MPS backends
  take no `NOISE`.
- **Wrong results corrected: `NOISE DAMP` is amplitude damping when it is sampled** (ADR-067). A run moved the whole
  `|1⟩` part to `|0⟩` or did nothing, which lost too much of the superposition. Now a qubit that does not leak changes
  too, and the step says so (`No decay on qubit [0], so |1> is less likely`). The average of many shots
  is what `--density` gives, for every kind of noise. `NOISE DAMP` also works with a `MATRIX` gate on several qubits,
  which was refused. **The results of sampled runs with `NOISE DAMP` change.** Prompt, `--json`, `--expect`, Python
  package and playground.
- **Wrong results corrected: counts of an OpenQASM, Qiskit or Cirq circuit are over its own classical bits** (ADR-067).
  They were over all its qubits, so `measure q[0] -> a[1]` landed in the wrong place and qubits that nobody measured
  were counted. **A script that reads `counts` or `memory` of such a circuit sees other keys.** For `31-bits.qasm` in
  `docs/examples/` (3 qubits, registers `a` of 2 bits and `b` of 1), before: `{"100": 507, "110": 493}`, now:
  `{"01 0": 507, "01 1": 493}`. A key has the registers in the order they are declared, bit 0 first, with a space
  between them, and a new field `registers` names them. With `--qiskit-order` (`bit_order="qiskit"` in Python) the keys
  are the ones of Qiskit's `get_counts()`. `.cliq` files and programs that measure nothing are counted as before, and
  `marginal_counts` stays per qubit. `--density --shots` refuses a program that changes a qubit after measuring it.
  Prompt, `--json` on every backend and Python package; the playground turns OpenQASM into CLIQ first, so it still
  counts qubits (a comment in the converted text says so), and hardware results are as before.
- **OpenQASM programs keep their registers in the export** (ADR-067): `--to-qasm`, `--to-qasm2` and Python's `to_qasm`
  and `to_qiskit` measured qubit 0 into bit 0, whatever the program said. OpenQASM 2 has no `if` on one bit of a
  register, so there each bit gets a register of its own when the program has one, with a warning. A program can have
  up to 100,000 classical bits, and an `if` on a register of more than 64 bits, which never held, works. Command line
  and Python package.
- **A `NOISE` rate has to be a number from 0 to 1** (ADR-067). `NOISE BITFLIP = 1e-3` was read as 9.718, so an error came
  after every gate; it is 0.001 now. `2` and `-0.5` were accepted and a word counted as 0; they are errors that name the
  line. Command line, Python package, language server and playground.
- **Python: OpenQASM text is recognised** (ADR-067). `cliq.run`, `cliq.simulate` and `cliq.Circuit` read text that starts
  with `OPENQASM` as OpenQASM, where they ran it as an empty circuit. Two circuits that measure into different bits are
  no longer equal, and a hardware job name with a dot, such as `exp.1`, stays whole. The command line goes by the file's
  name, or `--qasm`.
- **VS Code extension: file names reach `cliq` unchanged** from PowerShell, cmd and fish, whatever is in them, and a name
  that cannot be handed over safely is refused with a message. Extension only: the command line and Python get the name
  from the shell or the caller.
- **Many shots need less memory** (ADR-067): 20 million shots of a Bell pair with `--json` take 160 MB instead of 1.2 GB.
  Command line and Python package.
- **An agent team for working on CLIQ** (`.claude/agents/`, led by the project skill `cliq-team`): fifteen
  specialists who plan, build, check, secure, release and promote it, and an engineer who interviews the
  maintainer before a feature is built. For maintainers; the command line, Python package and extension
  do not change.
- **Building the Python source package works with maturin 1.17**, which packed its own unfinished archive
  into itself until the disk was full. For maintainers; nothing changes for users.
- **The guide book's grader runs in the browser**: the WebAssembly build has a `check` function
  (`cliq::api::check`), the same grader as `cliq check`, VQE exercises included.
- **Website: the guide book, lesson by lesson** (`#/learn`): every chapter split into short lessons,
  with circuits you can edit and run, exercises graded in the browser, hints, solutions and saved
  progress. The command line, Python package and extension need no change.
- Website: an "About me" section with the author's photo, work, research, projects and community.
- **Website: the walkthrough is a tab** (`#/walkthrough`): `docs/WALKTHROUGH.md`, a chapter at a time, with
  its circuits editable and runnable in the browser. Links from the guide book to it stay on the site.
- Website: the guide book has its own block on the landing page, with the first exercise ready to solve; pages
  slide in from the side of their tab, and scrolling to a section is smoother; the existing colours are
  used in 60-30-10 proportions (canvas, charcoal surfaces, blue). The command line, Python package and
  extension need no change.
- **Release check** (`scripts/release.sh verify`, and the project skill `post-release-check`): after a
  release it downloads, installs and runs what users get from GitHub, PyPI, the VS Code Marketplace
  and Open VSX, and checks the website, the playground and the DOI. For maintainers; the command line,
  Python package and extension do not change.
- **Website: phones get the full show.** Every section has its particle shape in the open instead of behind the
  text, and the particles follow the finger; the demo builds its circuit as you scroll; features are a pile of
  cards with small moving pictures; testimonials and chapters are rows to swipe; the menu, the charts and the
  install box fit small screens, and the install command can be sent to a computer. Larger screens look the same.
  The command line, Python package and extension need no change.
- **The website is at <https://cliqlang.org/>** (playground at <https://cliqlang.org/playground/>). The old
  github.io address redirects there. The README, the citation file, the guide book, the walkthrough, the
  PyPI page and the extension's store page link to it, and the extension's guide book and walkthrough commands
  open it; the `cliq` command does not change.
- The README and the website open with what sets CLIQ apart: it works like a debugger for quantum
  circuits. Text only; the command line, Python package and extension do not change.
- **A way to say thanks**: a "Support me" section on the website, the README, the walkthrough and the guide
  book, and GitHub's Sponsor button, all linking to the author's PayPal. The command line, Python package
  and extension do not change.
- **Playground: it keeps your circuit, shares it and says when results are old.** A reload brings back what you wrote, "Copy
  link" puts the circuit in the address, and editing marks the results on screen as old until the next Run. It has the
  website's colours and links back to it. Browser only; the command line, Python package and extension need no change.
- **Install steps fixed** on the website and in the README: they create `~/.local/bin` first, Windows gets a download
  button, and the last block of the page no longer suggests that `pip install cliq-lang` installs the `cliq` command.
- **The playground runs OpenQASM**: paste OpenQASM 2 or 3 (what Qiskit prints) and it runs, with the CLIQ version in the
  last tab. Pasted Python gets a message saying how to export the circuit. The two VQE examples, which only the command
  line can run, are no longer in its list. Browser only; the command line and Python already read OpenQASM.
- **A clearer error for `CX [0] [1]`** and the other standard controlled gates written with two lists: it shows the
  one-list form and the two-list form instead of a gate list that already has `CX` in it. Command line, Python, language
  server and playground.
- Walkthrough: chapter 3 starts with the ready-made downloads instead of building from source.

## 2.4.0 (2026-12-22)

- **Windows fixes** (command line and prompt, so also the terminal the VS Code extension opens):
  with a path such as `C:\circuits\bell.cliq`, `recompile` and the hardware commands at the `cliq>`
  prompt said the file was gone or had changed; and `cliq login` now hides what you type for a
  secret, as it already did on Linux and macOS. The Python package and the extension's own code
  need no change.
- **Merging the release pull request releases everything**: GitHub tags the merge (`tag-release.yml`,
  only for a `Release X.Y.Z` commit that changes the version), and the tag builds the downloads, creates the
  GitHub release with this changelog's entry, and starts the PyPI, Marketplace and Open VSX uploads
  itself. Before, the uploads waited for a release made by a person and had to be started by hand.
  The tag must match the version files and be on `main`.
- **Parity check** (`scripts/check_parity.py`, in the required "version files agree" check): a pull
  request fails when a command, option or Python function is missing from the Python package, the
  extension or the docs without a stated reason, or when a product change has no changelog line.
- **Docs**: the guide covers the whole Python package (`cliq.simulate`, `cliq.vqe`, `cliq.maxcut`,
  the converters), and the guide, the papers and the website say that CLIQ has run on IonQ's live
  simulator.
- **Release automation**: `release.sh prepare` also bumps the website's version and the version
  check covers it; it turns the extension's
  `## Unreleased` entry into the new version's; the extension publish jobs skip a version the store already
  has; the Python workflow no longer runs twice on a pull request branch.
- **New website** (`web/`): a dark, scroll-driven site with a live circuit demo, features, benchmark
  charts and tables read from `benchmarks/`, install tabs, FAQ and a link to the playground. Version
  and counts come from the repo at build time (`web/scripts/gen-facts.mjs`). Deploys to GitHub Pages
  (with the playground at `/playground/`) and, through `vercel.json`, to Vercel.
- **Python: hardware and helper commands** (`cliq.hardware`): `preflight`, `run`, `devices`, `device`,
  `job`/`jobs` (`Job.status`, `wait`, `results`, `cancel`), `login`/`logout`/`credentials`, and the
  helpers `stats`, `tokens`, `estimate`, `explain`, `doctor`, for IBM Quantum, IonQ and Amazon
  Braket. They run the same code as the `cliq` commands (`cliq::api::hardware`, which captures
  what the command prints), with the same checks, estimates and refusals. `run` never submits
  without `confirm=True` (not even IonQ's free simulator), never asks a question, and credentials
  go through standard input and stay out of every message (ADR-064).
- **Feature parity rule**: the project skill `feature-parity` (`.claude/skills/feature-parity`) says
  a change goes in the command line, the Python package and the VS Code extension where each can
  have it, and the README, the guide and the website follow; `CLAUDE.md` points to it.
- **Controlled gates by their usual names**: `CX`, `CNOT`, `CY`, `CZ`, `CH`, `CS`, `CT`, `CCX`,
  `TOFFOLI`, `CCZ`, `CSWAP`, `FREDKIN`, `CRx`, `CRy`, `CRz`, `CP`, `CPHASE` with one flat qubit
  list, controls first (`CCZ [0,1,2]` is `Z [0,1] [2]`). A `MATRIX:` of the same name wins. The
  "Unknown gate" hint now lists the standard gates and these names.
- **Python package**: `cliq.simulate(circuit, backend="density" | "stabilizer" | "mps", ...)`
  returns a `SimResult` (density matrix, purity, bond dimensions, counts, expectations);
  `cliq.vqe(ansatz, hamiltonian, optimizer=..., init=...)` returns a `VqeResult`; `cliq.uccsd`,
  `cliq.maxcut` and `cliq.hamiltonian` make the ansatz circuits and Hamiltonians. Same code and
  numbers as the command (`cliq::api::run_json` and `cliq::api::vqe`).
- **Hardware commands at the `cliq>` prompt**: `login ionq|ibm|braket`, `devices`, `device NAME`,
  `run 1000 hardware`, `run 1000 on NAME`, `preflight`, `estimate`, `stats`, `explain`, `tokens`,
  `doctor`, `job status|results|wait|cancel`, `jobs`, and `hardware` (what is set up and a first run
  step by step), all for the circuit the prompt has loaded and listed in `help`. They run the same
  code as `cliq run` and friends, so the confirmation question, the refusals and the hidden key
  entry are the same; a submit is also refused when the file changed since it was loaded.
- **IonQ simulator verified live** (login, devices, submit, polling, result layout, qubit order).
- **Minimum Rust version is 1.88**, not 1.85 as `Cargo.toml` said: the code uses `let` chains.
  CI now builds on 1.88.
- **CI and project hygiene**: clippy (`-D warnings`), an advisory rustfmt report, `cargo audit`
  and `npm audit`, CodeQL, Dependabot, a check that every version file agrees
  (`scripts/check_versions.py`), no duplicate runs for a branch with a pull request. Added
  `SECURITY.md`, `CONTRIBUTING.md`, `CODE_OF_CONDUCT.md`, issue and pull request templates and
  `.zenodo.json`. The extension's `package-lock.json` said 0.3.0 while `package.json` said 0.4.0.

## 2.3.0 (2026-12-12)

- **Real quantum hardware** (ADR-063): `cliq run FILE --device ibm:ibm_fez | ionq:qpu.forte-1 |
  braket:sv1` (also `cliq FILE --backend hardware:PROVIDER:DEVICE`) submits a circuit to IBM
  Quantum, IonQ or Amazon Braket through their REST APIs, using `curl` (no new dependency). CLIQ
  lowers the circuit to one-qubit gates and CNOTs, rewrites it for IBM's native gates, places it on
  the device's coupling map (adding SWAPs when needed) and sends OpenQASM 3. It asks before every
  submission (`--yes` without a terminal), polls with progress, and prints the result as the
  simulator's `run <shots>` table or `--json`. `--dry-run` (or `cliq preflight`) checks the circuit
  and shows exactly what would be sent with no network and no credentials. Also `cliq devices`,
  `cliq job status|results|wait|cancel`, `cliq jobs`, `cliq login|logout` (credentials from the
  environment or an owner-only file, never printed or logged). Tested against mock servers, not yet
  against the live services.
- **Helper commands**: `cliq tokens` (lexer tokens), `cliq stats`, `cliq estimate` (simulator memory
  and time per backend, hardware run time and cost per provider, clearly labelled as estimates;
  `--online` uses IonQ's own estimate), `cliq explain` and `cliq doctor`.
- **Faster simulation** (ADR-058): kernels that touch only the amplitudes a gate changes, a thread
  pool from 2^17 amplitudes (`CLIQ_THREADS`), gate fusion into blocks of up to 5 qubits
  (`CLIQ_FUSION`), AVX2/FMA kernels (`CLIQ_NO_SIMD`). Benchmarks against Qiskit Aer, Cirq, qsim and
  Qulacs in `benchmarks/RESULTS.md`.
- **`--density`** (ADR-058): evolve the density matrix, so `NOISE` is applied as exact channels,
  up to 13 qubits; the JSON has `density_matrix`, `purity` and `trace`.
- **VQE extras** (ADR-059): `--optimizer lbfgs|cobyla|spsa`, `--init zero`, tied knobs (`@name`),
  `cliq ansatz uccsd|qaoa`, `cliq hamiltonian --openfermion|--maxcut`, and `@FILE` at the
  Hamiltonian prompt.
- **Stabilizer and MPS backends** (ADR-060): `--backend stabilizer` (Clifford circuits, thousands
  of qubits) and `--backend mps [--bond-dim N] [--cutoff X]` (low entanglement, tens to hundreds of
  qubits), with `--json` and `--expect`.
- **Editor tools**: `cliq lsp` (diagnostics, hover, completion, symbols, go to definition), a VS Code
  extension (`editors/vscode`), and a browser playground compiled to WebAssembly
  (`editors/playground`).
- The CLIQ logo set (`assets/logo`), used in the README, the website and the VS Code extension.
- `cliq --help` lists the VQE options, the other commands (`check`, `ansatz`, `hamiltonian`, `lsp`)
  and the environment variables.
- Fixed: `--json`, `--expect`, `--density`, `--backend` and `--to-qasm` silently skipped lines CLIQ did not recognise (`H 0`); they now print the same `Warning: Unrecognized syntax on line N` on stderr as the prompt (ADR-062).
- Pre-release audit: `cliq tokens|stats|estimate|explain|doctor --help` show their own usage; the
  website no longer describes the Java version (Java 22, GPU, BLAS, the dead web demo) and its
  examples run; benchmarks rerun on the final code (`benchmarks/RESULTS.md`); the paper pages state
  the current case and test counts; the VS Code extension gains `Show Circuit Statistics` and `Check
  the CLIQ Installation`; removed the Java-era `release/manual.pdf` and `scripts/cliq-run`. The
  docs tests now also check the case count in the paper pages and the version in the JSON samples.
- Docs: Walkthrough chapters on exact noise, speed, and editors/Python/the guide book (new chapter
  18; the old 18 and 19 are now 19 and 20); the Python and paper pages describe the new backends;
  the Java-era documents moved to `docs/history/`. Code blocks in the README, Walkthrough and guide
  book are run by the tests, and their links are checked.

## 2.2.0 (2026-12-12)

- Zenodo DOI, `CITATION.cff` and the JOSS paper (`paper/`).
- Reproducible benchmarks against Qiskit Aer, Cirq, qsim and Qulacs (`benchmarks/`).
- `--json` is fast on big states; `--no-state` leaves out the state vector and probabilities.

## 2.1.0 (2026-12-11)

- The Python package `cliq` (PyO3 and maturin): run CLIQ, OpenQASM, Qiskit and Cirq circuits.
- The guide book (`book/`) and the `cliq check` exercise grader with hints (33 exercises).
- Measurement tools (ADR-057): `--expect`, the prompt's `expect`, `--qubits`, `--memory`,
  `--bit-order`, one `--seed` for every random choice.
- OpenQASM 2.0 and 3.0 import and export, `--json`, and the standard gates with Qiskit's matrices
  (ADR-056).

## 2.0.0 (2026-12-10)

- The Java implementation is retired: CLIQ is one native Rust binary. The web API is dropped.
- Complex amplitudes in f64 (ADR-055); the VQE audit (ADR-052 to ADR-054, `docs/VQE_AUDIT.md`);
  the circuit drawing renderer (ADR-051).
- Prebuilt binaries for Linux, macOS (Apple Silicon and Intel) and Windows; MIT licence.
- 3,279 recorded end-to-end cases (3,323 today) replayed in CI against every build.

## 1.0.0 and 0.1.0-preview

The original Java implementation (a language, an interactive prompt, a simulator and a VQE mode).
