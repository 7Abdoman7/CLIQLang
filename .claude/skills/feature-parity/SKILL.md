---
name: feature-parity
description: Keep CLIQ's surfaces in step. Use whenever a feature, option, command, gate, backend or behaviour is added, changed or removed, to decide where else it must go (command line, Python package, VS Code extension) and which docs and website pages to update.
---

# Feature parity

CLIQ reaches people through several surfaces. A change made in one and not the others leaves users
of the rest with a missing or contradicting feature. Before calling any change done, walk this
list.

## 1. Code: every surface that can have it

| Surface | Where | Notes |
|---|---|---|
| Command line | `my-maven-project/rust/app/src/native/` (`cmd.rs`, `hw/`, ...) | The reference implementation. |
| `cliq>` prompt | `native.rs`, `hw/prompt.rs` | Commands typed at the prompt run the same code as the CLI. |
| Python package | `my-maven-project/rust/app/src/native/api.rs` (plain-data API), `python/src/lib.rs` (pyo3 wrappers), `python/cliq/` | Wrap the Rust API; never re-implement logic in Python. Same numbers as `cliq --json`. |
| Playground | `editors/playground/` (WebAssembly build of the same Rust, and its page) | One circuit at a time in a browser: no files, terminal, network or threads. |
| VS Code extension | `editors/vscode/` (grammar, snippets, language server in `lsp.rs`, commands, walkthrough) | Language changes (new gate, keyword, diagnostic, hover) belong here too. |

Rules:

- Put the logic once, in Rust. The Python package and the extension call it or mirror its output.
- Not every feature fits every surface (a terminal prompt has no place in the extension; a Jupyter
  helper has none on the command line). When a surface does not get the change, say why in the
  PR description and in the changelog entry, instead of leaving it silently out.
- Safety behaviour is part of the feature: anything that submits, spends money, deletes or writes
  credentials keeps the same confirmation on every surface, or a stricter one (see ADR-063 and
  ADR-064: no submission without an explicit yes, `confirm=True` in Python).
- Add tests on each surface that got the change (`cargo test`; `python/tests`; `editors/vscode`
  tests). The docs are tested too (`tests/docs.rs`): `cargo test --test docs`.

## 2. Automation that has to follow

A change to what is built, tested, versioned or published also changes these. Check each:

| Changed | Update |
|---|---|
| New crate, package, lock file or file carrying the version | `scripts/release.py` (`prepare`), `scripts/check_versions.py`, the table in `RELEASING.md` |
| New test suite or surface | a job in `.github/workflows/ci.yml` or `python.yml`, and `prepare` in `release.py` |
| New command, option or extension command | `scripts/parity.json` |
| New release target or package, or an archive name | `release.yml` or `publish-*.yml`, `README.md` install table, `web/src/sections/Install.tsx`. The archives are `cliq-vX.Y.Z-<target>` (with the `v`); the three places must agree, and nothing checks that but you |
| New file the website or playground reads | `web/scripts/gen-facts.mjs` and the `paths` in `pages.yml` |
| Chapter, exercise or solution in `book/` | the exercise table in `check.rs`; then `npm run build` in `web/`, which regenerates `web/src/book/book.json` for the website's Guide book tab: commit it |
| `docs/WALKTHROUGH.md` | `npm run build` in `web/`, which regenerates `web/src/walkthrough/walkthrough.json` for the Walkthrough tab: commit it |
| Code the browser runs (`api.rs`, `check.rs`, the simulators) | the WebAssembly build (`editors/playground/`, its `tests/`): the playground and the Guide book tab both use it. It has no threads, so code that spawns them needs an inline path for one thread |
| New section on the website | an `id` on it, a link in `web/src/lib/nav.ts` and a particle shape in `SCENES` (`web/src/components/QuantumField.tsx`); `web/README.md`, "Motion", explains the rest |
| New directory with its own dependencies | `.github/dependabot.yml` and `security.yml` |

Code that opens files, spawns programs or talks to the terminal must work on Windows: use `Path`
methods, not `/` prefixes, and check the Windows CI job even though it is not a required check.

## 3. When the change works: documentation, in this order

**The user's rule: every feature is clearly presented in all the docs, on the website and in the
guide book, in the same pull request as the code.** Not "if it seems affected", and not in a later
PR. Clear means a reader can find it under its own heading or entry and try it from what is there,
not one word in a list. Go through all of 1 to 4 for every feature. In the PR description, list
each place and what was added; a place that truly cannot show the feature gets its reason there.
A fix or internal change updates whatever described the old behaviour.

1. `CHANGELOG.md`, `## Unreleased`: one bullet naming every surface that changed, with the ADR
   number if there is one (and `editors/vscode/CHANGELOG.md`, also under `## Unreleased`, if the extension changed). Decisions
   go in `my-maven-project/rust/DECISIONS.md`.
2. `README.md` (usage table, feature list, the Python and extension sections), and
   `python/README.md` for the package.
3. The walkthrough, `docs/WALKTHROUGH.md` (the chapter for the feature, and 18.5 for a Python
   function), **and** the guide book, `book/` (a section in the chapter it belongs to, or a new
   chapter). Rebuild the website so both tabs show it.
4. The website, <https://cliqlang.org/>: `web/` (a visible entry in the feature section for a new
   feature, and the command reference, install and Python pages, screenshots and examples). Build
   it (`cd web && npm run build && npm run lint`) and look at it in a browser: desktop and phone
   width, reduced motion, no console errors. Try the commands it tells people to copy. The
   extension's `editors/vscode/README.md` and the playground's README are docs too. A merge that
   touches the site deploys it (`pages.yml`); if the site will show the feature before a
   release does, say so in the PR.
5. `graphify update .` after code changes.

## 4. Check before saying done

- `python3 scripts/check_parity.py --base origin/main`. CI runs it in the required "version files agree"
  check. A new command or option needs an entry in `scripts/parity.json`: its Python and VS Code
  counterpart, or `none: reason`. Prefer adding the counterpart; write a reason only when the
  feature truly does not fit. `Parity-exempt: reason` in a commit message skips only the changelog
  part, for a change no user can see.
- The check cannot read prose. Status claims ("tested on", "not yet"), new gates and website text
  still need the next step by hand, in every file:
- `grep` the old behaviour in README, WALKTHROUGH, python README, the extension README, `docs/README_PAPER.md`,
  `docs/PAPER_DRAFT.md`, `paper/paper.md` and `web/`:
  nothing may still describe the old behaviour.
- `cargo fmt` for all three crates (`my-maven-project/rust/app`, `python`, `editors/playground/wasm`):
  CI fails on unformatted code.
- `cargo test`, `cargo clippy --all-targets -- -D warnings`, `pytest python/tests` (the tests that
  compare with the installed `cliq` binary need `CLIQ_BIN` pointing at a current build), the
  extension tests if it changed.
- Releasing is a separate step with its own rules: use the `release` skill, if present, or
  `RELEASING.md`. Parity work never publishes anything itself.

## 5. Several changes at once

Branches made side by side from `main` conflict in the files they all edit: `CHANGELOG.md` (every one
adds to `## Unreleased`), `web/src/App.tsx` and `graphify-out/`. So:

- Agree first who owns which files, and add to a shared file as little as possible.
- Before giving the user several PR links, merge the branches together locally. If they conflict,
  resolve it yourself in one combined branch, test that, and give one link. Say which separate PRs it
  replaces. If they do not conflict, say so, and give the order if it matters.
- Run `graphify update .` once, on the combined branch.
