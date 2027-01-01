# CLIQ for VS Code

Language support and one-click runs for [CLIQ](https://cliqlang.org/), a small
language for quantum circuits (`.cliq` files) with a fast simulator and a VQE mode.

```text
# bell.cliq: two qubits that always agree
H [0]
X [0] [1]
MEASURE [0, 1]
```

## Features

**Editing**
- Syntax highlighting: gates, rotation angles, `@` variational knobs, `if`/`while`/`for`/`with`, `DEFINE`, `NOISE`, `MATRIX:`, `MACRO`, `ORACLE`, `MEASURE`, `CHIP`, `MAP`, comments.
- Noise can be set for one gate or qubit (`NOISE DEP CNOT [1] = 0.02`), grouped in `NOISE { ... }` or loaded with `NOISE FROM "file"`, and can grow with time (`T1`, `T2`, `IDLE`), hit two qubits at once (`DEP2`) or be your own (`KRAUS:`), if your `cliq` is new enough.
- `CHIP` and `MAP` put a circuit on a chip with limited connections, and `NOISE SWAP` / `NOISE LINK` make the routing SWAPs noisy. To see the mapping and SWAPs, type `map` at the `cliq>` prompt that Run File opens.
- Circuits above 24 qubits (up to 1024) open in the builder and at the prompt to draw and map, without simulating. `CHIP file NAME` reads a Qiskit, pytket, Braket or plain-pairs chip file. Layouts (`--map`, `--save-layout`) and checking an already-routed circuit (`cliq map --routed`) are terminal commands.
- `#` comments, bracket matching, auto-indent and folding of blocks.
- Snippets: type `bell`, `ghz`, `for`, `while`, `if`, `macro`, `noise`, `vqe`, ... and press Tab.
- A file icon for `.cliq` files in themes that show language icons.

**Language server** (`cliq lsp`)
- Diagnostics from CLIQ's own parser, as you type.
- Hover documentation for gates and keywords, completion, document symbols, go to definition for `DEFINE`/`MACRO`/`MATRIX`.

**Circuit builder**

`CLIQ: Open Circuit Builder` (the circuit button above the editor) opens the diagram of the file beside it.
Pick a gate and click a wire, or drag it there; move, duplicate and delete gates; change an angle; make your own
gate from a matrix. Each change is a small edit of the text, so your comments stay and VS Code's undo
(`Ctrl+Z`, also from the panel) takes it back. Typing in the file updates the diagram. Below it are the
likeliest outcomes of one run of `cliq` (up to 14 qubits), and the step slider shows them part of the way
through the circuit. Gates from loops, `if`, `while`, `WITH`, `ORACLE` and macros are shown locked: change those in the text.

With the keyboard: arrows move over the diagram, `H X Y Z S T M` choose a gate, `/` finds any other,
`Enter` places or picks up, `Delete` removes, `Escape` cancels.

The builder needs the language server (`cliq.server.enabled`) and a `cliq` new enough to know it; an older one
is reported when you open the panel. OpenQASM files have no builder: convert them with `cliq --to-cliq` first.

**Running circuits**

| Command | What it does |
|---|---|
| `CLIQ: Run File` (play button, `Ctrl+Alt+R`) | Open the circuit in the stepping `cliq>` prompt in a terminal |
| `CLIQ: Run with Backend...` | Run with the state vector, density matrix (exact noise), stabilizer (Clifford circuits, thousands of qubits) or matrix product state simulator (the last two take `NOISE` too), VQE, or error mitigation of an average value; prints the results |
| `CLIQ: Open Circuit Builder` | Click and drag gates onto the wires of the open file (see Circuit builder above) |
| `CLIQ: Run VQE` | Tune the `@` angles of the circuit to find the lowest energy |
| `CLIQ: Check Exercise` | Grade the open file with `cliq check`, for the [guide book](https://cliqlang.org/#/learn) exercises |
| `CLIQ: Show as OpenQASM` | Open the circuit as OpenQASM 3.0 beside the editor |
| `CLIQ: Estimate Memory, Time and Cost` | `cliq estimate`: simulator memory and time per backend, hardware run time and price (estimates) |
| `CLIQ: Check for a Quantum Device (dry run)` | `cliq preflight`: checks the circuit for an IBM, IonQ or Braket device and shows what would be sent; nothing is submitted |
| `CLIQ: List Quantum Devices` | `cliq devices` |
| `CLIQ: Noise Report (ideal against noisy)` | `cliq noise`: ideal and noisy chances side by side, fidelity and what hurts most, for `NOISE` lines or a real chip (`NOISE FROM ibm_fez`) |
| `CLIQ: Show Tokens`, `CLIQ: Explain Circuit`, `CLIQ: Show Circuit Statistics` | `cliq tokens`, `cliq explain` and `cliq stats` |
| `CLIQ: Check the CLIQ Installation` | `cliq doctor`: the version, `curl` and which providers have credentials (offline) |
| `CLIQ: Restart Language Server` | Restart `cliq lsp` |
| `CLIQ: Open Getting Started` | The walkthrough (also on the Welcome page) |
| `CLIQ: Open the Walkthrough (docs)`, `CLIQ: Open the Guide Book` | The language guide and the exercise course, in the browser |

## Requirements

Highlighting and snippets work on their own. Everything else runs the `cliq` command, so
[install it](https://cliqlang.org/#install) and make sure it is on your PATH,
or set `cliq.server.path`. Without it the extension shows one warning and keeps highlighting.

## Settings

| Setting | Default | |
|---|---|---|
| `cliq.server.enabled` | `true` | Run `cliq lsp` for diagnostics, hover and completion |
| `cliq.server.path` | `cliq` | Path to the `cliq` executable (used for the server and for runs) |
| `cliq.run.extraArgs` | `[]` | Extra arguments for runs, such as `["--seed", "7"]`. The builder takes only simulator options; Run File never adds `--yes` |

## Install

From the [Marketplace](https://marketplace.visualstudio.com/items?itemName=7Abdoman7.cliq-lang) or
[Open VSX](https://open-vsx.org/extension/7Abdoman7/cliq-lang):

```bash
code --install-extension 7Abdoman7.cliq-lang
```

Build the `.vsix` yourself (needs Node 18+):

```bash
cd editors/vscode
npm install
npm run package
```

## Develop

```bash
npm test                  # unit tests: grammar over every tracked .cliq file, command lines, manifest checks
npm run test:integration  # builds, then starts a real VS Code (xvfb-run on Linux) and activates the extension
```

Run `npm run build` (bundles `src/` into `dist/extension.js`), then press F5 in VS Code with this folder open to try the extension in a development host.
Changes are listed in [CHANGELOG.md](CHANGELOG.md).

## Links

[Website](https://cliqlang.org/) ·
[CLIQ repository](https://github.com/7Abdoman7/CLIQLang) ·
[Language walkthrough](https://cliqlang.org/#/walkthrough) ·
[Issues](https://github.com/7Abdoman7/CLIQLang/issues) · MIT licence
