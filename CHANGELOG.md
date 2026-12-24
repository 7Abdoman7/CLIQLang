# Changelog

Notable changes to CLIQ, newest first. Design decisions and their reasons are in
[`my-maven-project/rust/DECISIONS.md`](my-maven-project/rust/DECISIONS.md) (the ADR numbers below).
The VS Code extension has its own [changelog](editors/vscode/CHANGELOG.md).

## Unreleased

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
