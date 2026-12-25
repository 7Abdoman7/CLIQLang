---
name: post-release-check
description: Check that a finished CLIQ release really reached people - GitHub downloads, PyPI wheels and pip install, VS Code Marketplace, Open VSX, website, playground, Zenodo DOI. Use after a release PR has merged and its workflows succeeded, or when the user asks whether a version is live, published or working on PyPI, VS Code or the other stores.
---

# After a release: is it really out?

The `release` skill ends when the workflows are green. Green is not the same as delivered: 2.4.0's
workflow finished while PyPI had no Mac wheels. This skill looks at what a user gets. It only reads,
downloads and installs into a temporary folder; it never publishes, tags or re-runs anything.

## 1. Has the release finished?

Read `https://api.github.com/repos/7Abdoman7/CLIQLang/actions/runs?branch=vX.Y.Z` (public; a tag works as
the branch) for `Release`, `Publish to PyPI` and `Publish VS Code extension`, and `?branch=main` for `Deploy
site to GitHub Pages`. Mention any other red run on `main` too. If one is still running, say so and come back later; do not poll in a loop. If one
failed, or a Mac job was cancelled, go to the `release` skill, step 7, first.

## 2. Run the check

```bash
git fetch origin --tags
scripts/release.sh verify            # the newest tag; or: verify X.Y.Z (2.4.0 or newer)
```

It takes under a minute and expects what the files in the tag promise:

| Where | What it proves |
|---|---|
| GitHub release | it is the latest; every archive downloads, matches its `.sha256` and holds a program for that platform; the one for this computer runs, says X.Y.Z and simulates a Bell pair; the `.vsix` is attached |
| PyPI | a wheel for every platform `publish-pypi.yml` builds, and the source package; `pip install cliq-lang==X.Y.Z` in a clean environment runs a circuit |
| VS Code Marketplace, Open VSX | each lists the extension's version (its own number, not X.Y.Z), and the package downloads |
| Website (<https://cliqlang.org/>) | shows X.Y.Z, which its download links use; the playground loads |
| Zenodo | the version has a DOI, and `paper/SUBMITTING.md` on `main` records it |

`FAIL` is a real problem or something not there yet. `?` means this machine could not look (blocked
network, no `venv`): never report it as fine; look another way or name it as not checked.
A cloud session needs these hosts allowed: `cliqlang.org`, `api.datacite.org`,
`open-vsx.org`, `openvsx.eclipsecontent.org`, `marketplace.visualstudio.com`.

## 3. What a FAIL means

| FAIL | Usually | Do |
|---|---|---|
| a store still offers the old version | normal for some minutes after publishing | check again after 15 minutes, then read the `Publish VS Code extension` run |
| PyPI: version not there | its API can lag a minute or two, or the upload has not run | check again, then read the `Publish to PyPI` run |
| PyPI: a wheel is missing | a build was cancelled or failed | give the user the run's link and ask for **Re-run failed jobs** |
| archive or `.vsix` gives HTTP 404 | the `Release` run, or the `attach` job of the extension run, did not finish | read that run |
| website shows the old version | the Pages deploy failed or is still running | read `Deploy site to GitHub Pages` |
| DOI: none yet | Zenodo takes about 10 minutes | check again later; it does not block anything |
| DOI not on `main` | the DOI pull request is not made or not merged | `scripts/release.sh doi X.Y.Z`, then give the link |
| wrong checksum or version, or a program that does not run | the release itself is broken | say so at once and propose a patch release: a PyPI version can never be replaced |

Check again at most a few times, further apart each time, and only what failed matters then.

## 4. What the script cannot see

- The Mac and Windows programs are checked for the right type, not run. The Intel Mac and Windows ones
  were tested where they were built; the Apple Silicon program and the Mac wheels are built on Linux, and
  `test (macos-latest, Python 3.12)` in `Python package` runs the same build on a Mac. Say so if asked.
- The store pages as people see them. Open them when the extension's README, icon or description
  changed: <https://marketplace.visualstudio.com/items?itemName=7Abdoman7.cliq-lang> and
  <https://open-vsx.org/extension/7Abdoman7/cliq-lang>; and <https://pypi.org/project/cliq-lang/>
  when `python/README.md` changed.

## 5. Report

One line first: "X.Y.Z is live everywhere", or what is not and what the user has to do, with the
link. Then a short table: place, version, state. If anything stays open, say so for the project memory.

If a platform, store or page is added to a release, archives and wheels are picked up from the
workflows by themselves; anything else needs a check in `scripts/check_release.py`.
