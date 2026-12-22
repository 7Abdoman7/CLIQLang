# Releasing CLIQ

One helper drives the whole flow from a terminal: `scripts/release.sh` (a thin wrapper over
`scripts/release.py`; Python 3.9+, standard library only). It needs `git`, `cargo`,
`rust-anything` (CI pins 5.1.1) and, for the optional steps, `npm`, `gh`.

```
prepare X.Y.Z  ->  merge the release PR  ->  tag X.Y.Z  ->  publish workflows  ->  doi  ->  status
```

Only `tag` publishes anything, and it asks for a typed confirmation first. Nothing in the helper
pushes to `main`, uploads to PyPI, the Marketplace or Open VSX directly, or skips a gate.

## Everything in one go: `scripts/release.sh all X.Y.Z [--vscode A.B.C]`

`all` walks steps 2 to 6 below: prepare and push the release branch, pause until you type `merged`
after merging the PR, tag (you type the version), start the PyPI and extension workflows only if
the release did not start them (each behind its own typed confirmation), wait for the stores,
wait for Zenodo and record the version DOI, then print `status`. It detects what is done and
skips it (PR merged, tag pushed, version on PyPI or the Marketplace, DOI recorded), so after any
stop or Ctrl-C run the same command again. `--dry-run` reports each step's state and executes
nothing. The DOI branch and PR are still yours to open and merge.

## 1. Before you start

- `CHANGELOG.md` has a `## Unreleased ...` section describing the release. `prepare` renames it to
  `## X.Y.Z (date)`.
- If the VS Code extension changes too, add its `## A.B.C` entry to `editors/vscode/CHANGELOG.md`
  first and pass `--vscode A.B.C`.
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
| extension (`--vscode`) | `editors/vscode/package.json` and `package-lock.json` via `npm version` |

Then it builds, re-records, runs `cargo test --release --locked`, replays all recorded cases
(`rust-anything app replay`), runs the Python package tests in a throwaway venv (maturin build,
pytest; `--skip-python` to skip, needs network for pip), runs `npm ci && npm test` when
`--vscode` is given, and scans the tree for leftover mentions of the old version (history files,
other tools' versions such as "Qiskit 2.3.0" are ignored). It commits `Release X.Y.Z`, pushes the
branch and prints the compare link. Open the PR from that link; CI runs there. Flags:
`--date YYYY-MM-DD`, `--no-push`, `--skip-tests` (prints a warning; do not use for a real release).

If it stops half way, nothing is pushed. Delete the local branch (`git checkout main && git branch -D
release/vX.Y.Z`, and `git checkout -- .` if files were changed) and run it again.

## 3. Merge the release PR

Merge it on GitHub, then locally `git checkout main && git pull --ff-only`.

## 4. `scripts/release.sh tag X.Y.Z`

```bash
scripts/release.sh tag 2.4.0 --dry-run     # run every check, publish nothing
scripts/release.sh tag 2.4.0
```

Checks: on `main` equal to `origin/main`; version files say X.Y.Z; a `Release X.Y.Z` commit is on
`origin/main`; the tag does not exist; the CHANGELOG has the entry. Then it needs an interactive
terminal and you must **type the version** to continue. It then creates the annotated tag
`vX.Y.Z`, pushes it, and creates the GitHub release, with the CHANGELOG entry plus generated
notes, by the first route that is available:

1. `gh release create` if `gh` is installed and logged in;
2. the GitHub REST API if `GITHUB_TOKEN` (or `GH_TOKEN`) is set, with `contents: write` on the repo;
3. otherwise it prints `https://github.com/7Abdoman7/CLIQLang/releases/new?tag=vX.Y.Z` to finish
   in the browser (pick the existing tag, "Generate release notes", Publish).

### What the tag and release trigger

| Workflow | Trigger | Does |
| --- | --- | --- |
| `release.yml` | tag push `v*` | builds `cliq` for four targets, runs the tests, attaches the archives to the release |
| `publish-pypi.yml` | release **published** (or manual) | checks tag == `python/Cargo.toml`, builds wheels and sdist, uploads `cliq-lang` to PyPI |
| `publish-vscode.yml` | release **published** (or manual) | packages the `.vsix`, publishes to the Marketplace and Open VSX, attaches the `.vsix` to the release |

The release must be created by a person or a personal token, which the helper does. GitHub does
not start workflows for events made with the built-in `GITHUB_TOKEN`, so if `release.yml` ever
creates the release first (the helper creates it seconds after the tag push, long before the
build finishes) the two publish workflows will not start by themselves. The helper detects an
existing release and tells you; start them by hand:

```bash
gh workflow run publish-pypi.yml
gh workflow run publish-vscode.yml -f publish=true
```

(or Actions tab > the workflow > Run workflow).

### Secrets and one-time setup

| Need | Where | Without it |
| --- | --- | --- |
| PyPI trusted publishing | pypi.org, project `cliq-lang`: publisher repo `7Abdoman7/CLIQLang`, workflow `publish-pypi.yml`, environment `pypi`. No token is stored | the `publish` job fails; fix the publisher and re-run the failed job |
| `OVSX_PAT` | repo secret, an Open VSX token; namespace `7Abdoman7` must exist and be yours | Open VSX publish is skipped with a notice |
| Marketplace Trusted Publishing | marketplace.visualstudio.com/manage > publisher `7Abdoman7` > Trusted Publishing: a policy for repo `CLIQLang`, workflow `publish-vscode.yml`, no environment. No secret is stored | the Marketplace job fails at login; publish by hand (below) |
| `VSCE_PAT` (optional) | repo secret, an Azure DevOps PAT with Marketplace "Manage" scope. Not needed with Trusted Publishing; when set it is used instead | uses Trusted Publishing |
| `GITHUB_TOKEN` / `gh` | your terminal, only for creating the release | the helper prints the browser URL instead |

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

## 7. `scripts/release.sh dispatch WORKFLOW [--ref REF] [--dry-run]`

Starts a workflow by hand from the terminal (`gh`, else `GITHUB_TOKEN`, else prints the Actions
URL): `pypi` (publish-pypi.yml), `vscode` (Marketplace + Open VSX, `publish=true`),
`vscode-package` (build the .vsix only), `python`, `paper`. Use it when the release was created
before the publish workflows could start, or to retry one store. `pypi` and `vscode` upload to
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
- **PyPI `publish` job fails with a trusted-publisher error**: the PyPI publisher settings do not
  match repo, workflow name and environment `pypi` exactly.
- **Publish workflows did not start**: the release already existed when the helper ran, see above.
- **`doi` says DataCite has no version DOI**: Zenodo has not archived the release yet, or the
  Zenodo GitHub integration is off for the repo.
- **`status` shows `?`**: you are offline or a service is down; rerun later. Set `GITHUB_TOKEN`
  if the GitHub API rate limit is hit.
- **Tagged the wrong thing**: do not retag. Fix forward with a new patch release; a PyPI
  version can never be reused.
