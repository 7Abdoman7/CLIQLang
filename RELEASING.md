# Releasing CLIQ

One helper drives the whole flow from a terminal: `scripts/release.sh` (a thin wrapper over
`scripts/release.py`; Python 3.9+, standard library only). It needs `git`, `cargo`,
`rust-anything` (CI pins 5.1.1) and, for the optional steps, `npm`, `gh`.

```
prepare X.Y.Z  ->  merge the release PR  ->  (GitHub tags, builds and publishes)  ->  verify  ->  doi
```

**Merging the release PR publishes it**, and a PyPI version can never be replaced: the merge is the
final yes. No other merge publishes anything. Nothing in the helper
pushes to `main`, uploads to PyPI, the Marketplace or Open VSX directly, or skips a gate.

## Everything in one go: `scripts/release.sh all X.Y.Z [--vscode A.B.C]`

`all` walks steps 2 to 6 below: prepare and push the release branch, pause until you type `merged`
after merging the PR, wait for GitHub's tag, the release build and the stores,
wait for Zenodo and record the version DOI, then print `status`. It detects what is done and
skips it (PR merged, tag pushed, version on PyPI or the Marketplace, DOI recorded), so after any
stop or Ctrl-C run the same command again. `--dry-run` reports each step's state and executes
nothing. The DOI branch and PR are still yours to open and merge.

## 1. Before you start

- `CHANGELOG.md` has a `## Unreleased ...` section describing the release. `prepare` renames it to
  `## X.Y.Z (date)`.
- If `editors/vscode/CHANGELOG.md` has a `## Unreleased` section, the extension changed: pass
  `--vscode A.B.C`, and `prepare` renames that section to `## A.B.C`. It refuses to run without it.
- You are on an up-to-date `main` with a clean tree.

## 2. `scripts/release.sh prepare X.Y.Z`

```bash
scripts/release.sh prepare 2.4.0 --dry-run      # show the plan, change nothing
scripts/release.sh prepare 2.4.0 [--vscode 0.5.0]
```

It checks (clean tree, on `main`, equal to `origin/main`, tag and branch do not exist yet, newer
than the current version), creates `release/vX.Y.Z`, and mirrors what the 2.2.0 and 2.3.0 release
commits touched:

| What | Where |
| --- | --- |
| crate version | `my-maven-project/rust/app/Cargo.toml` and `Cargo.lock` |
| Python package | `python/Cargo.toml` and `python/Cargo.lock` (the wheel's version is read from it) |
| playground lock | `editors/playground/wasm/Cargo.lock` |
| citation | `CITATION.cff` `version` and `date-released` |
| website | `web/src/data/facts.json` `version` |
| changelog | `CHANGELOG.md` Unreleased heading becomes `## X.Y.Z (date)` |
| printed versions | `docs/WALKTHROUGH.md` JSON samples, `python/examples/*.ipynb` output, every recorded `app-cases/*.stdout` with `"cliq_version"` |
| digest cases | cases whose replay digest depends on the version (today `obs-json-measure`) are re-recorded with `my-maven-project/rust/stat/rerecord.sh`, found automatically |
| recorded-case count | "N recorded cases" in `README.md`, `docs/README_PAPER.md`, `docs/PAPER_DRAFT.md`, `paper/paper.md` follow the number of case files |
| extension (`--vscode`) | `editors/vscode/package.json` and `package-lock.json` via `npm version`, and its changelog heading |

Then it builds, re-records, runs `cargo test --release --locked`, replays all recorded cases
(`rust-anything app replay`), runs the Python package tests in a throwaway venv (maturin build,
pytest; `--skip-python` to skip, needs network for pip), runs `npm ci && npm test` when
`--vscode` is given, and scans the tree for leftover mentions of the old version (history files,
other tools' versions such as "Qiskit 2.3.0" are ignored). It commits `Release X.Y.Z`, pushes the
branch and prints the compare link. Open the PR from that link; CI runs there. Flags:
`--date YYYY-MM-DD`, `--no-push`, `--skip-tests` (prints a warning; do not use for a real release).

If it stops half way, nothing is pushed. Delete the local branch (`git checkout main && git branch -D
release/vX.Y.Z`, and `git checkout -- .` if files were changed) and run it again.

## 3. Merge the release PR: this publishes

Check the version in the PR's title and changelog, wait for its checks, and merge it on GitHub (a
merge commit or a squash; keep the `Release X.Y.Z` subject). `tag-release.yml` then tags the merge
`vX.Y.Z` and starts `release.yml` on it. It acts only when the push brings a `Release X.Y.Z`
commit, changes the crate version to X.Y.Z, and that tag does not exist yet. To call a release
off, close the PR instead.

## 4. By hand, only if the tag did not appear: `scripts/release.sh tag X.Y.Z`

```bash
scripts/release.sh tag 2.4.0 --dry-run     # run every check, publish nothing
scripts/release.sh tag 2.4.0
```

Checks: on `main` equal to `origin/main`; version files say X.Y.Z; a `Release X.Y.Z` commit is on
`origin/main`; the tag does not exist; the CHANGELOG has the entry. Then it needs an interactive
terminal and you must **type the version** to continue. It then creates the annotated tag
`vX.Y.Z` and pushes it. Nothing else is needed: no `gh`, no token, no browser.

### What the tag starts

`release.yml` runs these in order and stops at the first failure, so nothing is uploaded unless
every platform built and the tests passed on Linux, Windows and an Intel Mac:

1. checks that the tag equals every version file and that the commit is on `main`;
2. builds `cliq` for four targets and runs the tests. The Apple Silicon program is built on Linux with
   `scripts/build_mac.sh`, because those machines are often not free, so it is not run here: the
   checks of the release PR and of `main` run the tests, and this same build, on a real one. Look at
   `build-test-other-os (macos-latest)` and `test (macos-latest, Python 3.12)` before merging;
3. creates the GitHub release: the CHANGELOG entry, generated notes, the archives;
4. starts the two publish workflows on the tag.

| Workflow | Does |
| --- | --- |
| `publish-pypi.yml` | builds wheels (the macOS ones on Linux too) and sdist, uploads `cliq-lang` to PyPI once every build has succeeded; files PyPI already has are skipped |
| `publish-vscode.yml` | packages the `.vsix`, publishes to the Marketplace and Open VSX (a version a store has is skipped), attaches the `.vsix` to the release |

`release.yml` starts them itself because GitHub does not run workflows for a release made with the
built-in `GITHUB_TOKEN`; that is why they are not triggered by the release. To retry one, re-run its
failed jobs, or use `dispatch` (section 7) on the tag.

### Secrets and one-time setup

| Need | Where | Without it |
| --- | --- | --- |
| PyPI trusted publishing | pypi.org, project `cliq-lang`: publisher repo `7Abdoman7/CLIQLang`, workflow `publish-pypi.yml`, environment `pypi`. No token is stored | the `publish` job fails; fix the publisher and re-run the failed job |
| `OVSX_PAT` | repo secret, an Open VSX token; namespace `7Abdoman7` must exist and be yours | Open VSX publish is skipped with a notice |
| Marketplace Trusted Publishing | marketplace.visualstudio.com/manage > publisher `7Abdoman7` > Trusted Publishing: a policy for repo `CLIQLang`, workflow `publish-vscode.yml`, no environment. No secret is stored | the Marketplace job fails at login; publish by hand (below) |
| `VSCE_PAT` (optional) | repo secret, an Azure DevOps PAT with Marketplace "Manage" scope. Not needed with Trusted Publishing; when set it is used instead | uses Trusted Publishing |
| `GITHUB_TOKEN` / `gh` | your terminal, only for `dispatch` | the helper prints the browser URL instead |

### Marketplace by hand (if Trusted Publishing is not set up or fails)

Only needed when the extension version changed. Download `cliq-lang-X.Y.Z.vsix` from the workflow
run's artifact or the release, then either `npx @vscode/vsce publish --packagePath cliq-lang-X.Y.Z.vsix`
with a PAT, or upload the file at <https://marketplace.visualstudio.com/manage> (publisher
`7Abdoman7` > the extension > Update).

## 5. `scripts/release.sh doi [X.Y.Z]`

A few minutes after the release is published, Zenodo archives it and mints a version DOI (Zenodo
itself may be blocked on your network; the helper uses the DataCite API, which is not).

```bash
scripts/release.sh doi          # the repo version
scripts/release.sh doi 2.3.0
```

It reads the concept DOI `10.5281/zenodo.25117347` on DataCite, finds the version DOI of every
archived release, rewrites the list between the `version-dois` markers in `paper/SUBMITTING.md`,
commits on `release/doi-vX.Y.Z`, pushes that branch and prints the compare link. If DataCite does
not list the version yet, it says so; try again later. The concept DOI never changes, so
`README.md` and `CITATION.cff` keep it (the helper warns if either loses it).

## 6. `scripts/release.sh status`

Prints the repo versions next to PyPI, the VS Code Marketplace, Open VSX, the latest GitHub
release and tag, and the newest Zenodo version DOI, and flags anything behind. A source that is
unreachable shows `?` and does not fail the run; `--strict` exits 1 on any mismatch. The
extension is compared with its own version (`editors/vscode/package.json`), the rest with the
crate version.

### `scripts/release.sh verify [X.Y.Z]`: did it reach people?

`status` compares version numbers; `verify` tries the release the way a user does (default: the
newest tag; 2.4.0 or newer). It downloads every archive and checks its checksum and program type,
runs the one for this computer, looks for every wheel on PyPI and does a clean `pip install`,
downloads the extension from both stores, and checks the website (<https://cliqlang.org/>), the playground and the DOI. It
changes nothing. Exit code 0: all live; 1: something is missing or wrong; 2: something could not be
checked from here. `--no-install` skips running and installing. The project skill
`post-release-check` says what each failure means.

## 7. `scripts/release.sh dispatch WORKFLOW [--ref REF] [--dry-run]`

Starts a workflow by hand from the terminal (`gh`, else `GITHUB_TOKEN`, else prints the Actions
URL): `pypi` (publish-pypi.yml), `vscode` (Marketplace + Open VSX, `publish=true`),
`vscode-package` (build the .vsix only), `python`, `paper`. Use it to retry one store. `pypi` and `vscode` upload to
public indexes, so you must type the workflow name to confirm. Run on a tag
(`--ref vX.Y.Z`) so the artifacts match the release; PyPI refuses a version it already has.

## Troubleshooting

- **"working tree is not clean" / "local main differs"**: commit or stash; `git pull --ff-only`.
- **"no '## Unreleased' section"**: add one to `CHANGELOG.md` and commit it to `main` first.
- **replay mismatch after prepare**: a recorded case prints something else the version bump
  changed; compare `my-maven-project/rust/app-cases/replay-report.md`, re-record with
  `rust/stat/rerecord.sh` (see its header) and re-run.
- **leftover-version warnings**: lines still naming the old version; fix them or confirm they are
  history. Edit the allow-list `LEFTOVER_OK` in `scripts/release.py` if a place is always fine.
- **a Mac job stays queued or is cancelled**: GitHub had no free Mac machine; the code is fine. Open the
  run and press **Re-run failed jobs** (finished builds are kept), later if GitHub is busy. It runs the
  workflow file saved in the tag. After 2.5.0 only the Intel program (`x86_64-apple-darwin` in `Release`)
  still needs a Mac to be published; if its machines get slow too, build it like the Apple Silicon one.
- **`scripts/build_mac.sh` fails after an update of its tools** (`.github/mac-build/requirements.txt`): the
  job `macOS files, built on Linux` shows it on the pull request. Go back to the versions that worked.
- **PyPI `publish` job fails with a trusted-publisher error**: the PyPI publisher settings do not
  match repo, workflow name and environment `pypi` exactly.
- **Publish workflows did not start**: look at the last step of the `Release` run ("Start the PyPI
  and VS Code publish workflows"); then `scripts/release.sh dispatch pypi --ref vX.Y.Z` and
  `dispatch vscode --ref vX.Y.Z`.
- **`doi` says DataCite has no version DOI**: Zenodo has not archived the release yet, or the
  Zenodo GitHub integration is off for the repo.
- **`status` shows `?`**: you are offline or a service is down; rerun later. Set `GITHUB_TOKEN`
  if the GitHub API rate limit is hit.
- **Tagged the wrong thing**: do not retag. Fix forward with a new patch release; a PyPI
  version can never be reused.
