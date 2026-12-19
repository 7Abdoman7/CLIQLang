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

## 2. When the change works: documentation, in this order

1. `CHANGELOG.md`, `## Unreleased`: one bullet naming every surface that changed, with the ADR
   number if there is one (and `editors/vscode/CHANGELOG.md` if the extension changed). Decisions
   go in `my-maven-project/rust/DECISIONS.md`.
2. `README.md` (usage table, feature list, the Python and extension sections), and
   `python/README.md` for the package.
3. The guide: `docs/WALKTHROUGH.md` (the chapter for the feature), and `book/` if the change
   affects what a learner types.
4. The website: `web/` (the site sources: feature lists, command reference, install and Python
   pages, screenshots and examples). Build it (`cd web && npm run build`) if you touched it. If
   another branch owns the website, do not edit it here: list in the PR what needs updating.
5. `graphify update .` after code changes.

## 3. Check before saying done

- `grep` the old behaviour in README, WALKTHROUGH, python README, the extension README and `web/`:
  nothing may still describe the old behaviour.
- `cargo test`, `cargo clippy --all-targets -- -D warnings`, `pytest python/tests` (the tests that
  compare with the installed `cliq` binary need `CLIQ_BIN` pointing at a current build), the
  extension tests if it changed.
- Releasing is a separate step with its own rules: use the `release` skill, if present, or
  `RELEASING.md`. Parity work never publishes anything itself.
