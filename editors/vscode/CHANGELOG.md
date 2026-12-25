# Changelog

## Unreleased
- Run, Run with Backend, Run VQE and Check Exercise hand every file name to `cliq` unchanged, whatever is in it: curly
  quotes and commas in PowerShell, `%` in cmd, backslashes in fish. A name with a control character, which cannot be
  typed in a terminal, is refused with a message.
- The homepage link, and the commands that open the guide book and the walkthrough, now go to the CLIQ website,
  <https://cliqlang.org/>, where the circuits run in the page.
- Mistakes inside a loop, a macro, a `WITH` or a block with comments are underlined on the line where they stand,
  and a mistake in a macro says where the macro was called. `endfor` is accepted for a `for` inside an `if` or a `while`.
  This comes with the next `cliq` program, which the extension runs; the extension itself does not change.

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
