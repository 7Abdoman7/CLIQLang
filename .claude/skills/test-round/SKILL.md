---
name: test-round
description: The hands-on test round before a CLIQ release - try everything merged since the last release on the live website, playground, guide book, a real terminal and VS Code, compare the numbers, and report what works, what fails and what could not be tried. Use before every release, and when the user asks to test the site or "try everything".
---

# The test round

Green tests are not enough before a release: someone has to use the new work the way a user will. Follow
`desktop-check` for the real computer.

## 1. What to try

List everything merged since the last release tag (`git log --merges v<last>..origin/main` and
`## Unreleased` in `CHANGELOG.md`). For each item write down the surfaces `feature-parity` says it is on.
Put first what has never been tried by hand.

## 2. Build once

`cargo build --release` in `my-maven-project/rust/app`, and use `target/release/cliq` by its full path: a
`cliq` on the `PATH` may be an old build.

## 3. Surfaces

- **Website and guide book** (<https://cliqlang.org>): every new feature has text on the home page, in
  `/#/walkthrough` and on a lesson page of `/#/learn` (one address per lesson, from
  `web/src/book/book.json`).
- **Playground** (`/playground/`): run each feature, open every tab it adds, and try a circuit above its
  limits: it must say why there is no result.
- **Terminal**: `draw`, `f`, `b`, `run` and `map` at the prompt with a circuit above 24 qubits and one with
  200. Never simulate a state vector that the computer's memory cannot hold.
- **VS Code**: an Extension Development Host with its own `--user-data-dir` and `--extensions-dir` in a
  scratch folder, so the installed extension and the user's settings are not touched. Set
  `cliq.server.path` to the new build.
- **Other tools' files** (chip files, layouts, OpenQASM): export them with the real library when one is
  installed already. Hand-written look-alikes don't count.

## 4. Compare

The same circuit and seed give the same numbers in the terminal, the playground, VS Code and Python. Try
chip drawings with and without `NOISE FROM`, which takes broken links out of the chip.

## 5. Accounts and platforms

Use an account only if it is already signed in; never ask for or type a key. What could not be tried (no
account, no Windows, a library that is not installed) goes in the report by name.

## 6. Report

One table: item, surface, result. Then each failure with the smallest input that shows it, what was fixed
in which pull request, what was not tried and why, and whether you would release. The release itself is the
user's decision.
