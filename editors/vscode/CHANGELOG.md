# Changelog

## Unreleased

- `CLIQ: Run with Backend` offers error mitigation (an average value, or a VQE energy), and the stabilizer, matrix product state and VQE entries run circuits with `NOISE`. All need a `cliq` of the same release.
- Highlighting for `CHIP file NAME`, the line that reads a chip's wiring from a file.
- Circuits of more than 24 qubits (up to 1024) are no longer marked as errors, and `CLIQ: Open Circuit Builder` draws all their wires. Needs a `cliq` of the same release.
- `CLIQ: Noise Report` runs `cliq noise` on the file. Highlighting and a `noisechip` snippet for `NOISE FROM ibm_fez`. Both need a `cliq` that has them.
- Highlighting, snippets and completion for `NOISE T1`, `T2`, `TIME`, `IDLE`, `DEP2`, `CHANNEL` and `KRAUS:` lines.
- Highlighting and completion for noise by gate and qubit (`NOISE DEP CNOT [0] = p`), `NOISE { ... }` blocks and `NOISE FROM "file"`, and a `noisefrom` snippet. Completion and error checking need a `cliq` that reads them. The builder's live results also read `NOISE FROM` files.

## 0.5.0

- VS Code: the builder and Run File pass only simulator options from `cliq.run.extraArgs`; the builder keeps a fixed list and Run File drops `--yes`, `-y` and any argument that contains a quote.
- `CLIQ: Open Circuit Builder`: a panel beside the editor to click and drag gates onto wires, move, duplicate, delete, change angles and define matrix gates, with a step slider and the likeliest outcomes. The changes are ordinary edits of the file, so VS Code's undo works. Needs a `cliq` that has the builder's requests; an older one is reported.
- Highlighting and snippet for `NOISE SWAP` and `NOISE LINK`.
- Highlighting for `CHIP` and `MAP` lines, and snippets for them. To see the mapping and SWAPs, type `map` at the `cliq>` prompt that Run File opens.

## 0.4.2
- Run, Run with Backend, Run VQE and Check Exercise hand every file name to `cliq` unchanged, whatever is in it: curly
  quotes and commas in PowerShell, `%` in cmd, backslashes in fish. A name that cannot be handed over safely (one with a
  control character, or with quotes and other special characters in a shell CLIQ does not know, such as Nushell) is
  refused with a message.
- Messages show the text of errors and file names as it is.

## 0.4.1
- Highlighting for the controlled gates' usual names: `CX`, `CNOT`, `CY`, `CZ`, `CH`, `CS`, `CT`, `CCX`, `TOFFOLI`, `CCZ`, `CSWAP`, `FREDKIN`, `CRx`, `CRy`, `CRz`, `CP`, `CPHASE`.
- README: how to install from the stores, and the two commands that open the docs.

## 0.4.0
- Commands for real hardware work, all read-only (none of them can submit a job): `CLIQ: Estimate Memory, Time and Cost`, `Check for a Quantum Device (dry run)` (IBM, IonQ or Braket: checks the circuit and shows what would be sent), `List Quantum Devices`, `Show Tokens`, `Explain Circuit`, `Show Circuit Statistics` and `Check the CLIQ Installation` (`cliq doctor`). They show `cliq`'s report beside the editor. Submit from a terminal with `cliq run FILE --device ...`, where `cliq` asks for confirmation.

## 0.3.0
- Marketplace polish: the CLIQ logo as extension icon and `.cliq` file icon, gallery banner, categories, keywords, links, a fuller README.
- Commands: `CLIQ: Run File` (play button in the editor title, `Ctrl+Alt+R`), `Run with Backend...` (state vector, density matrix, stabilizer, matrix product state, VQE), `Run VQE`, `Check Exercise`, `Show as OpenQASM`, `Open Getting Started`, `Open the Walkthrough (docs)`, `Open the Guide Book`.
- Setting `cliq.run.extraArgs`.
- A "Get started with CLIQ" walkthrough.
- Tests: command-line quoting for POSIX, PowerShell and cmd, manifest checks (every command registered and contributed, every referenced file packaged), and an integration test that activates the extension in a real VS Code.

## 0.2.0
- Language client for `cliq lsp`: diagnostics, hover, completion, symbols, go-to-definition. Settings `cliq.server.enabled` and `cliq.server.path`; command `CLIQ: Restart Language Server`.

## 0.1.0
- TextMate grammar for `.cliq` files: gates, `@` knobs, control flow, `DEFINE`/`NOISE`/`MATRIX`/`MACRO`/`ORACLE`/`MEASURE`, angle expressions, comments.
- Language configuration: `#` comments, brackets, auto-indent and folding for `if`/`while`/`for`/`with`/`macro` blocks.
- Snippets for common circuits and statements.
