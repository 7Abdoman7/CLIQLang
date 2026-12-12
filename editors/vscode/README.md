# CLIQ for VS Code

Language support for [CLIQ](https://github.com/7Abdoman7/CLIQLang) quantum circuit files (`.cliq`).

- Syntax highlighting: gates, rotation angles, `@` variational knobs, `if`/`while`/`for`/`with`, `DEFINE`, `NOISE`, `MATRIX:`, `MACRO`, `ORACLE`, `MEASURE`, comments.
- `#` line comments, bracket matching, auto-indent and folding of blocks.
- Language server (`cliq lsp`, needs the `cliq` command on your PATH or `cliq.server.path`): diagnostics from CLIQ's own parser, hover docs for gates and keywords, completion, document symbols and go-to-definition for `DEFINE`/`MACRO`/`MATRIX`.
- Snippets: type `bell`, `ghz`, `for`, `while`, `if`, `macro`, `noise`, `vqe`, ... and press Tab.

## Install

```bash
code --install-extension cliq-lang.vsix
```

Build the `.vsix` yourself (needs Node 18+):

```bash
cd editors/vscode
npm install
npm run package
```

## Develop

```bash
npm test      # grammar tests: every tracked .cliq file in the repo, plus sync checks against the Rust gate/keyword tables
```

Press F5 in VS Code with this folder open to try the extension in a development host.
