# Contributing to CLIQ

Thanks for helping. Bug reports, circuits that behave oddly, doc fixes, exercises for the guide
book and code are all welcome. Please read the [code of conduct](CODE_OF_CONDUCT.md) first.

## Report a bug or ask for a feature

Use the issue templates. For a bug, give `cliq --version`, your OS, the smallest `.cliq` or
`.qasm` file that shows it and what you expected. Security problems go to the private form in
[SECURITY.md](SECURITY.md), not an issue.

## Build and test

You need Rust 1.88 or newer (that is the minimum version CI checks).

```bash
cd my-maven-project/rust/app
cargo build --release
cargo test --release                  # unit and CLI tests
cargo clippy --release --all-targets --locked -- -D warnings
```

The simulator's behaviour is pinned by recorded cases (about 3,300 of them). After a change,
replay them from the repository root; they must all pass:

```bash
cargo install rust-anything --version 5.1.1 --locked        # once
cd my-maven-project
rust-anything app replay --build rust/app/target/release/cliq .
```

If a change moves output on purpose (a message, a version number), re-record the affected cases
with `my-maven-project/rust/stat/rerecord.sh` and say why in the pull request.

Other parts, each with its own tests:

| Part | Where | Test |
| --- | --- | --- |
| Python package | `python/` | `pip install maturin pytest numpy && cd python && maturin develop --release && pytest` |
| VS Code extension | `editors/vscode/` | `npm ci && npm test` |
| [Playground](https://cliqlang.org/playground/) (WebAssembly) | `editors/playground/` | `editors/playground/build.sh && node --test editors/playground/tests/` |
| Version files agree | `scripts/check_versions.py` | `python3 scripts/check_versions.py` |

## Pull requests

- Branch from `main`, keep a change to one topic, and add a test for what you fix or add.
- Add a line under `## Unreleased` in `CHANGELOG.md` (create the heading if it is missing).
- Design decisions that are not obvious from the code go in
  `my-maven-project/rust/DECISIONS.md` as a new ADR.
- CI must be green: tests on Linux, macOS and Windows, clippy, rustfmt, the replay, the
  extension and playground builds. Run `cargo fmt` in each Rust crate you change.
- Do not bump versions in a feature pull request; releases are cut with `scripts/release.sh`
  (see [RELEASING.md](RELEASING.md)).

## Adding a guide-book exercise or example

Chapters are in `book/`, runnable examples in `docs/examples/`. An exercise needs a starter
file, a solution and a checker entry in `my-maven-project/rust/app/src/native/check.rs`
(`cliq check --list` shows the existing ones).
