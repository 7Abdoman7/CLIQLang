---
name: release
description: Cut a new CLIQ release (version bump, changelog, release PR, tag, PyPI, VS Code Marketplace, Open VSX, binaries, Zenodo DOI) or keep the changelog ready for one. Use when the user says release, new version, publish, bump, ship, or after a set of changes has merged and could be released.
---

# Releasing CLIQ

The mechanics are in `scripts/release.sh` (see `RELEASING.md` for every detail and the secrets
table). This skill is the order Claude follows, what Claude does itself, and what only the user can
do. Never skip a gate, never push to `main`, never reuse a version number (a PyPI version can never
be reused: fix forward with a new patch).

## Every change, not only at release time

When a change is made (a PR, a Dependabot merge that matters, a fix), keep `CHANGELOG.md`'s
`## Unreleased` section current in the same PR: one bullet in the style of the existing ones (bold
lead, what changed, ADR number if there is one). If the extension changed, also add an entry to
`editors/vscode/CHANGELOG.md`, under `## Unreleased` too (never a version heading: the version check
fails until `prepare` renames it). When several merged changes are waiting, tell the user what is
unreleased (`git log $(git describe --tags --abbrev=0)..origin/main --oneline`) and ask if they
want to release.

## Release, in order

1. **Preconditions.** `git fetch origin`; local `main` equals `origin/main`; clean tree (the user's
   local `.claude/settings.json` and `.mcp.json` edits are theirs: leave them out). The latest CI
   run on `main` must be green, read from
   `https://api.github.com/repos/7Abdoman7/CLIQLang/actions/runs?branch=main`. A red or still
   running check means stop and say so, including the ones branch protection does not require: the
   `release.yml` build runs the tests on macOS and Windows too, so a red
   `build-test-other-os` job means the release will fail to build.
2. **Pick the version** (semver) from `## Unreleased` and propose it with the reason: fixes only is a
   patch, a new command, gate or option is a minor, a breaking change is a major. The user decides.
   Decide the extension version separately: `git diff $(git describe --tags --abbrev=0)..HEAD --stat -- editors/vscode`.
   No change there means no extension bump (the stores then skip the version they already have).
   If its changelog has `## Unreleased`, a bump is due: `prepare` stops without `--vscode`.
   Recommend both numbers and the tag (`vX.Y.Z`) with a one-line reason; the user accepts or changes them.
3. **Check the changelog** against `git log` since the last tag: nothing missing, nothing that did not
   ship, no secrets or personal data. Fix it on a branch if needed (it needs a normal PR, `main` is
   protected).
3a. **Docs, READMEs, guide and website sweep (before `prepare`).** Everything a reader sees must match
   what ships. Go through each and fix it on a normal PR that merges before the release PR:
   - every README (`README.md`, `python/README.md`, `editors/vscode/README.md`, `web/README.md`,
     `docs/README_PAPER.md`, `paper/paper.md` and any other `README*`): version numbers, command and
     flag lists, install lines, feature lists, test and recorded-case counts, badges;
   - `docs/WALKTHROUGH.md`, `book/` and the other docs: new commands, options, gates, backends and
     their outputs; printed sample output that shows a version;
   - the website (`web/`, `website/`): version and release numbers, download and install commands,
     feature and benchmark numbers, new features from `## Unreleased`, links, and `og`/meta text.
     Build it (`npm ci && npm run build` in `web/`) and look at the result;
   - `CITATION.cff`, `.zenodo.json`, `paper/` metadata that names features or counts.
   Compare against `## Unreleased` bullet by bullet: each new feature must appear where the
   feature-parity skill says it belongs. `prepare` only bumps version strings; it does not update
   prose, data or numbers. Report what you changed, or "nothing to change", to the user.
4. **`scripts/release.sh prepare X.Y.Z [--vscode A.B.C] --dry-run`**, read it, then without
   `--dry-run`. It bumps every version file, re-records the digest cases, runs the Rust and Python
   tests, replays the recorded cases and pushes `release/vX.Y.Z`. If it stops, fix the cause (see
   RELEASING.md, Troubleshooting); never `--skip-tests` for a real release.
5. **Hand the PR to the user.** There is usually no `gh`/token here, so give the compare link
   `https://github.com/7Abdoman7/CLIQLang/compare/main...release/vX.Y.Z?expand=1`. The user opens
   and merges it. **Merging it publishes**, so say so with the link, name the version, the tag and the
   extension version, and never merge it for the user. The website deploys on that merge and its
   download links name the new version, so they 404 for the few minutes until the archives exist.
6. **The tag is automatic.** `tag-release.yml` tags the merge and starts `Release`. If the tag is not
   there a few minutes after the merge, read that workflow's run. The fallback is
   `scripts/release.sh tag X.Y.Z`, which asks the person at a terminal to type the version: give them
   the command, never run it for them or pipe the confirmation in.
7. **Watch what the tag starts** (public API, no login). `Release`
   checks it, builds and tests 4 targets, creates the GitHub release and starts `Publish to PyPI` and
   `Publish VS Code extension` on the tag. Look at `.../actions/runs?per_page=10` for all three, plus CI, Security, CodeQL and, if the site changed, `Deploy site to
   GitHub Pages`. Report each as success, failure or still running. A failed required job: read the
   reason (the job's annotations are public), fix forward, and say so plainly.
   **A Mac job that is queued or cancelled is not a code failure.** GitHub's Mac machines can keep a job
   waiting and then cancel it (2.4.0: both `Release` and `Publish to PyPI`). The build
   itself takes a minute or two. Give the user the run's link and ask for **Re-run failed jobs**, which
   keeps the builds that passed; if it is cancelled again, try later. A re-run uses the workflow file
   saved in the tag, so a workflow fix merged afterwards does not change it. PyPI gets nothing until every
   build has succeeded. If the
   publish workflows did not start, `RELEASING.md` (Troubleshooting) has the `dispatch` commands.
8. **DOI.** About 10 minutes after the release, `scripts/release.sh doi X.Y.Z` records the Zenodo
   version DOI on `release/doi-vX.Y.Z`; give the user the compare link for that PR as in step 5.
   It needs `api.datacite.org`, which a cloud session may not reach: run it on the user's computer then.
   If DataCite does not list it yet, wait and retry (do not poll in a loop: one check per user turn).
9. **Verify what people get, not only that the runs are green.**
   - PyPI: the version's file list has every wheel `publish-pypi.yml` builds (Linux and macOS, two
     each, and Windows) and the sdist. A missing wheel means `pip` compiles from source there. Then
     `pip install cliq-lang==X.Y.Z` in a new virtual environment and run a circuit.
   - Downloads: request the archive links in `web/src/sections/Install.tsx` and the README table; each
     must answer, and the unpacked `cliq --version` must say X.Y.Z.
   - Stores: they list a new version some minutes after the publish job succeeds. An old version
     right after publishing is not a failure; look again later before reporting one.
   - Website: it shows the new version.

   `scripts/release.sh status` shows the repo version against PyPI, the Marketplace,
   Open VSX, the latest GitHub release and the Zenodo DOI. Report a table with what is live, what
   is behind and why. Then update the project memory (`cliq-open-todo`) if anything stays open.

## Rules

- `main` is protected: everything goes through a pull request; required checks are
  `build-test-replay`, `clippy`, `version files agree`, `build on the minimum Rust version (1.88)`,
  `vscode-extension`, `playground`.
- Nothing is published except by the user merging a release PR (or tagging by hand). Do not run `dispatch pypi` or `dispatch vscode`
  (they upload to public indexes) unless the user says to, and then only on a tag.
- Run `python3 scripts/check_versions.py` before and after `prepare`.
- Credentials are never printed, pasted into a chat or written to a file in the repo. PyPI and the
  Marketplace use Trusted Publishing (no secret); only Open VSX uses the repo secret `OVSX_PAT`.
- After code changes run `graphify update .`.
