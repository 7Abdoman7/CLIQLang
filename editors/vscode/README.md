# CLIQ for VS Code

Language support and one-click runs for [CLIQ](https://github.com/7Abdoman7/CLIQLang), a small
language for quantum circuits (`.cliq` files) with a fast simulator and a VQE mode.

```text
# bell.cliq: two qubits that always agree
H [0]
X [0] [1]
MEASURE [0, 1]
```

## Features

**Editing**
- Syntax highlighting: gates, rotation angles, `@` variational knobs, `if`/`while`/`for`/`with`, `DEFINE`, `NOISE`, `MATRIX:`, `MACRO`, `ORACLE`, `MEASURE`, comments.
- `#` comments, bracket matching, auto-indent and folding of blocks.
- Snippets: type `bell`, `ghz`, `for`, `while`, `if`, `macro`, `noise`, `vqe`, ... and press Tab.
- A file icon for `.cliq` files in themes that show language icons.

**Language server** (`cliq lsp`)
- Diagnostics from CLIQ's own parser, as you type.
- Hover documentation for gates and keywords, completion, document symbols, go to definition for `DEFINE`/`MACRO`/`MATRIX`.

**Running circuits**

| Command | What it does |
|---|---|
| `CLIQ: Run File` (play button, `Ctrl+Alt+R`) | Open the circuit in the stepping `cliq>` prompt in a terminal |
| `CLIQ: Run with Backend...` | Run with the state vector, density matrix (exact noise), stabilizer (Clifford circuits, thousands of qubits) or matrix product state simulator; prints JSON |
| `CLIQ: Run VQE` | Tune the `@` angles of the circuit to find the lowest energy |
| `CLIQ: Check Exercise` | Grade the open file with `cliq check`, for the [guide book](https://github.com/7Abdoman7/CLIQLang/blob/main/book/README.md) exercises |
| `CLIQ: Show as OpenQASM` | Open the circuit as OpenQASM 3.0 beside the editor |
| `CLIQ: Estimate Memory, Time and Cost` | `cliq estimate`: simulator memory and time per backend, hardware run time and price (estimates) |
| `CLIQ: Check for a Quantum Device (dry run)` | `cliq preflight`: checks the circuit for an IBM, IonQ or Braket device and shows what would be sent; nothing is submitted |
| `CLIQ: List Quantum Devices` | `cliq devices` |
| `CLIQ: Show Tokens`, `CLIQ: Explain Circuit`, `CLIQ: Show Circuit Statistics` | `cliq tokens`, `cliq explain` and `cliq stats` |
| `CLIQ: Check the CLIQ Installation` | `cliq doctor`: the version, `curl` and which providers have credentials (offline) |
| `CLIQ: Restart Language Server` | Restart `cliq lsp` |
| `CLIQ: Open Getting Started` | The walkthrough (also on the Welcome page) |
| `CLIQ: Open the Walkthrough (docs)`, `CLIQ: Open the Guide Book` | The language guide and the exercise course, in the browser |

## Requirements

Highlighting and snippets work on their own. Everything else runs the `cliq` command, so
[install it](https://github.com/7Abdoman7/CLIQLang#install) and make sure it is on your PATH,
or set `cliq.server.path`. Without it the extension shows one warning and keeps highlighting.

## Settings

| Setting | Default | |
|---|---|---|
| `cliq.server.enabled` | `true` | Run `cliq lsp` for diagnostics, hover and completion |
| `cliq.server.path` | `cliq` | Path to the `cliq` executable (used for the server and for runs) |
| `cliq.run.extraArgs` | `[]` | Extra arguments for every run, such as `["--seed", "7"]` |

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

[CLIQ repository](https://github.com/7Abdoman7/CLIQLang) ·
[Language walkthrough](https://github.com/7Abdoman7/CLIQLang/blob/main/docs/WALKTHROUGH.md) ·
[Issues](https://github.com/7Abdoman7/CLIQLang/issues) · MIT licence
