#!/usr/bin/env python3
"""CLIQ release helper. Run it through scripts/release.sh. See RELEASING.md.

    release.sh prepare X.Y.Z   bump versions, re-record, test, commit, push release/vX.Y.Z
    release.sh tag X.Y.Z       after the release PR merged: confirm, tag, push, create the release
    release.sh doi [X.Y.Z]     after Zenodo archived the release: record its version DOI
    release.sh status          repo version vs PyPI, Marketplace, Open VSX, GitHub, Zenodo

Only the Python standard library is used. Nothing here touches main, uploads to a package
index or publishes to a store; `tag` is the one command that publishes, and it asks first.
"""
from __future__ import annotations

import argparse
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile
import urllib.error
import urllib.request
from pathlib import Path

ROOT = Path(
    subprocess.run(
        ["git", "rev-parse", "--show-toplevel"],
        cwd=Path(__file__).resolve().parent,
        capture_output=True,
        text=True,
        check=True,
    ).stdout.strip()
)

REMOTE = "origin"
DEFAULT_SLUG = "7Abdoman7/CLIQLang"
CONCEPT_DOI = "10.5281/zenodo.25117347"
PYPI_PROJECT = "cliq-lang"
VSCODE_ID = "7Abdoman7.cliq-lang"

APP = "my-maven-project/rust/app"
CASES = "my-maven-project/rust/app-cases"
LOCKS = [  # (file, package names whose version follows the release)
    (f"{APP}/Cargo.lock", ["cliq"]),
    ("python/Cargo.lock", ["cliq", "cliq-python"]),
    ("editors/playground/wasm/Cargo.lock", ["cliq"]),
]
# Files where an old version number may legitimately stay (history, other tools' versions).
LEFTOVER_OK = (
    "CHANGELOG.md",
    "editors/vscode/CHANGELOG.md",
    "my-maven-project/rust/DECISIONS.md",
    "benchmarks/",
    "paper/SUBMITTING.md",
    "paper/paper.bib",
)
# Prose that quotes the number of recorded cases; kept in step with the case files.
COUNT_FILES = ["README.md", "docs/README_PAPER.md", "docs/PAPER_DRAFT.md", "paper/paper.md"]

SEMVER = re.compile(r"^\d+\.\d+\.\d+$")
DOI_BLOCK = re.compile(r"(<!-- version-dois:start -->\n)(.*?)(<!-- version-dois:end -->)", re.S)


# ---------------------------------------------------------------- small helpers
class Fail(Exception):
    pass


def say(msg: str = "") -> None:
    print(msg, flush=True)


def step(msg: str) -> None:
    say(f"\n==> {msg}")


def warn(msg: str) -> None:
    say(f"warning: {msg}")


def run(cmd, cwd=ROOT, check=True, env=None, capture=False):
    say("$ " + " ".join(str(c) for c in cmd) + (f"   (in {Path(cwd).relative_to(ROOT)})" if Path(cwd) != ROOT else ""))
    r = subprocess.run(
        [str(c) for c in cmd],
        cwd=cwd,
        env={**os.environ, **(env or {})},
        text=True,
        capture_output=capture,
    )
    if check and r.returncode != 0:
        raise Fail(f"command failed ({r.returncode}): {' '.join(str(c) for c in cmd)}")
    return r


def git(*args, check=True):
    r = subprocess.run(["git", *args], cwd=ROOT, text=True, capture_output=True)
    if check and r.returncode != 0:
        raise Fail(f"git {' '.join(args)}: {r.stderr.strip()}")
    return r.stdout.strip()


def version_key(v: str):
    return tuple(int(x) for x in v.split("."))


def slug() -> str:
    url = git("remote", "get-url", REMOTE, check=False)
    m = re.search(r"github\.com[:/]+([^/]+/[^/]+?)(?:\.git)?/?$", url)
    return m.group(1) if m else DEFAULT_SLUG


def http(url, data=None, headers=None, method=None, timeout=20):
    h = {"User-Agent": "cliq-release-script", **(headers or {})}
    req = urllib.request.Request(url, data=data, headers=h, method=method)
    with urllib.request.urlopen(req, timeout=timeout) as r:
        return json.loads(r.read().decode())


def token():
    return os.environ.get("GITHUB_TOKEN") or os.environ.get("GH_TOKEN")


def read(rel):
    return (ROOT / rel).read_text()


# ---------------------------------------------------------------- version reading
def toml_version(rel: str) -> str:
    m = re.search(r'^version\s*=\s*"([^"]+)"', read(rel), re.M)
    if not m:
        raise Fail(f"no version in {rel}")
    return m.group(1)


def repo_versions() -> dict:
    cit = re.search(r"^version:\s*(\S+)", read("CITATION.cff"), re.M)
    return {
        "crate": toml_version(f"{APP}/Cargo.toml"),
        "python": toml_version("python/Cargo.toml"),
        "citation": cit.group(1) if cit else "?",
        "vscode": json.loads(read("editors/vscode/package.json"))["version"],
    }


def current_version() -> str:
    v = repo_versions()
    if len({v["crate"], v["python"], v["citation"]}) != 1:
        raise Fail(f"version files disagree: {v}")
    return v["crate"]


# ---------------------------------------------------------------- git state
def require_main(allow_branch: bool):
    git("fetch", REMOTE, "--tags", "--prune")
    if git("status", "--porcelain"):
        raise Fail("working tree is not clean; commit or stash first")
    br = git("rev-parse", "--abbrev-ref", "HEAD")
    if allow_branch:
        warn(f"--allow-branch: working from '{br}', not main (testing only)")
        return
    if br != "main":
        raise Fail(f"must run on main (you are on '{br}')")
    if git("rev-parse", "HEAD") != git("rev-parse", f"{REMOTE}/main"):
        raise Fail(f"local main differs from {REMOTE}/main; run: git pull --ff-only")


def tag_exists(tag: str) -> bool:
    return bool(git("tag", "-l", tag)) or bool(git("ls-remote", "--tags", REMOTE, tag, check=False))


def branch_exists(br: str) -> bool:
    return bool(git("branch", "--list", br)) or bool(git("ls-remote", "--heads", REMOTE, br, check=False))


def compare_link(branch: str) -> str:
    return f"https://github.com/{slug()}/compare/main...{branch}?expand=1"


def confirm(prompt: str, expected: str):
    if not sys.stdin.isatty():
        raise Fail("this step needs an interactive terminal for its confirmation")
    say(prompt)
    try:
        with open("/dev/tty") as tty:
            sys.stdout.write(f'Type "{expected}" to continue: ')
            sys.stdout.flush()
            answer = tty.readline().strip()
    except OSError:
        answer = input(f'Type "{expected}" to continue: ').strip()
    if answer != expected:
        raise Fail("not confirmed; nothing was changed")


# ---------------------------------------------------------------- edits (dry-run aware)
class Edits:
    def __init__(self, dry: bool):
        self.dry = dry
        self.changed: dict[str, int] = {}

    def edit(self, rel: str, fn, quiet=False):
        p = ROOT / rel
        old = p.read_text()
        new = fn(old)
        if new == old:
            if not quiet:
                warn(f"{rel}: nothing to change")
            return False
        self.changed[rel] = self.changed.get(rel, 0) + 1
        if not self.dry:
            p.write_text(new)
        return True


def sub_one(pattern, repl, text, what, flags=re.M):
    new, n = re.subn(pattern, repl, text, count=1, flags=flags)
    if n != 1:
        raise Fail(f"could not find {what}")
    return new


def bump_toml(old, new):
    return lambda t: sub_one(rf'^version\s*=\s*"{re.escape(old)}"', f'version = "{new}"', t, "Cargo.toml version")


def bump_lock(old, new, names):
    def fn(t):
        for n in names:
            t = sub_one(
                rf'(name = "{re.escape(n)}"\nversion = ")' + re.escape(old) + '"',
                rf'\g<1>{new}"',
                t,
                f"Cargo.lock entry for {n}",
            )
        return t

    return fn


def changelog_section(version: str) -> str:
    m = re.search(rf"^## {re.escape(version)}\b.*?\n(.*?)(?=^## |\Z)", read("CHANGELOG.md"), re.S | re.M)
    return m.group(1).strip() if m else ""


def case_count() -> int:
    return sum(1 for p in (ROOT / CASES).glob("*.toml") if not p.name.startswith("rust-anything"))


# ---------------------------------------------------------------- prepare
def cmd_prepare(a):
    new, dry = a.version, a.dry_run
    if not SEMVER.match(new):
        raise Fail("version must look like X.Y.Z")
    old = current_version()
    if version_key(new) <= version_key(old):
        raise Fail(f"{new} is not newer than the current version {old}")
    branch = f"release/v{new}"
    step(f"prepare {old} -> {new} on branch {branch}" + ("   [dry run]" if dry else ""))

    require_main(a.allow_branch)
    if tag_exists(f"v{new}"):
        raise Fail(f"tag v{new} already exists")
    if branch_exists(branch):
        raise Fail(f"branch {branch} already exists (locally or on {REMOTE}); delete it first")
    if not re.search(r"^## Unreleased", read("CHANGELOG.md"), re.M):
        raise Fail("CHANGELOG.md has no '## Unreleased' section to turn into the release entry")
    if a.vscode:
        if not SEMVER.match(a.vscode):
            raise Fail("--vscode takes X.Y.Z")
        vs_old = repo_versions()["vscode"]
        if version_key(a.vscode) <= version_key(vs_old):
            raise Fail(f"--vscode {a.vscode} is not newer than {vs_old}")
        if not re.search(rf"^## {re.escape(a.vscode)}\b", read("editors/vscode/CHANGELOG.md"), re.M):
            raise Fail(f"editors/vscode/CHANGELOG.md has no '## {a.vscode}' section; write it first")

    # Cases whose recorded digest depends on the printed version must be re-recorded.
    cases_json = json.loads(read(f"{CASES}/rust-anything.cases.json"))["cases"]
    needle = f'"cliq_version": "{old}"'
    rerecord = sorted(
        n
        for n, v in cases_json.items()
        if "digest" in v and needle in (ROOT / CASES / f"{n}.stdout").read_text()
    )

    if not dry:
        run(["git", "checkout", "-b", branch])
    ed = Edits(dry)

    step("bump versions")
    ed.edit(f"{APP}/Cargo.toml", bump_toml(old, new))
    ed.edit("python/Cargo.toml", bump_toml(old, new))
    for rel, names in LOCKS:
        ed.edit(rel, bump_lock(old, new, names))
    date = a.date
    ed.edit("CITATION.cff", lambda t: sub_one(r"^version:\s*\S+", f"version: {new}", t, "CITATION version"))
    ed.edit("CITATION.cff", lambda t: sub_one(r"^date-released:\s*\S+", f"date-released: {date}", t, "CITATION date"))
    ed.edit(
        "CHANGELOG.md",
        lambda t: sub_one(r"^## Unreleased.*$", f"## {new} ({date})", t, "'## Unreleased' heading"),
    )
    if a.vscode:
        if dry:
            say(f"  would run: npm version {a.vscode} --no-git-tag-version (editors/vscode)")
        else:
            run(["npm", "version", a.vscode, "--no-git-tag-version"], cwd=ROOT / "editors/vscode")

    # printed versions: walkthrough samples, notebook output, recorded stdout/stderr
    ver_line = re.compile(rf'("cliq_version": "){re.escape(old)}(")')
    for rel in ["docs/WALKTHROUGH.md"]:
        ed.edit(rel, lambda t: ver_line.sub(rf"\g<1>{new}\2", t))
    for nb in (ROOT / "python/examples").glob("*.ipynb"):
        ed.edit(str(nb.relative_to(ROOT)), lambda t: t.replace(f"'{old}'", f"'{new}'"), quiet=True)
    n_cases = 0
    for p in sorted((ROOT / CASES).glob("*.std*")):
        t = p.read_text(errors="replace")
        if needle in t:
            n_cases += 1
            ed.edit(str(p.relative_to(ROOT)), lambda t: ver_line.sub(rf"\g<1>{new}\2", t), quiet=True)
    say(f"  {n_cases} recorded outputs print the version")

    # the website's copy of the version (a build rewrites it, but a checkout of web/ alone reads it)
    ed.edit("web/src/data/facts.json", lambda t: sub_one(rf'("version": "){re.escape(old)}(")', rf"\g<1>{new}\2", t, "facts.json version"))

    # prose counts
    n = case_count()
    pretty = f"{n:,}"
    for rel in COUNT_FILES:
        ed.edit(
            rel,
            lambda t: re.sub(r"(\d,\d{3})(\s+recorded\b)", lambda m: pretty + m.group(2) if m.group(1) != pretty else m.group(0), t),
            quiet=True,
        )

    say("\nfiles " + ("that would change" if dry else "changed") + ":")
    for rel in sorted(ed.changed):
        if not rel.startswith(CASES) or rel.endswith(".json"):
            say(f"  {rel}")
    say(f"  + {sum(1 for r in ed.changed if r.startswith(CASES) and not r.endswith('.json'))} recorded outputs under {CASES}")
    if a.vscode:
        say("  editors/vscode/package.json, package-lock.json (npm version)")
    say(f"digest cases to re-record: {', '.join(rerecord) or 'none'}")

    if dry:
        say("\nwould then: cargo build --release --locked; re-record those cases (rust/stat/rerecord.sh);")
        say("  cargo test --release --locked; rust-anything app replay; python tests; " + ("npm test; " if a.vscode else "") + "leftover-version scan;")
        say(f"  commit 'Release {new}' on {branch}; push; print compare link")
        return

    app = ROOT / APP
    step("build")
    run(["cargo", "build", "--release", "--locked"], cwd=app)

    if rerecord:
        step("re-record cases that print the version: " + ", ".join(rerecord))
        if not shutil.which("rust-anything"):
            raise Fail("rust-anything is not installed (cargo install rust-anything --version 5.1.1 --locked)")
        with tempfile.TemporaryDirectory() as td:
            fail = Path(td) / "failing.txt"
            fail.write_text("\n".join(rerecord) + "\n")
            run(["bash", "my-maven-project/rust/stat/rerecord.sh", fail, "/dev/null"])

    if not a.skip_tests:
        step("tests")
        run(["cargo", "test", "--release", "--locked"], cwd=app)
        if not shutil.which("rust-anything"):
            raise Fail("rust-anything is not installed; cannot replay the recorded cases")
        run(["rust-anything", "app", "replay", "--build", "rust/app/target/release/cliq", "."], cwd=ROOT / "my-maven-project")
        # replay rewrites its tracked report; the release must not carry that noise
        run(["git", "checkout", "--", f"{CASES}/replay-report.md"], check=False)
        if not a.skip_python:
            python_tests()
        if a.vscode:
            run(["npm", "ci"], cwd=ROOT / "editors/vscode")
            run(["npm", "test"], cwd=ROOT / "editors/vscode")
        real = case_count()
        if real != n:
            raise Fail(f"case count changed during the run ({n} -> {real})")
    else:
        warn("--skip-tests: cargo, replay, python and extension tests were NOT run")

    scan_leftovers(old, new)

    step("commit and push")
    run(["git", "add", "-A"])
    msg = (
        f"Release {new}\n\n"
        f"Bump the crate and the Python package to {new}. CHANGELOG moves Unreleased under {new};\n"
        f"CITATION.cff version and date follow. The walkthrough JSON samples, the notebook output\n"
        f"and the recorded cases that print cliq_version follow; {', '.join(rerecord) or 'no digest case'}\n"
        f"re-recorded.\n"
    )
    run(["git", "commit", "-q", "-m", msg])
    if a.no_push:
        warn(f"--no-push: {branch} stays local")
    else:
        run(["git", "push", "-u", REMOTE, branch])
        say(f"\nOpen the release PR:\n  {compare_link(branch)}")
    say(f"\nNext: merge the PR, then `scripts/release.sh tag {new}`.")


def python_tests():
    step("python package tests")
    with tempfile.TemporaryDirectory() as td:
        venv = Path(td) / "venv"
        try:
            run([sys.executable, "-m", "venv", venv])
            vpy = venv / "bin" / "python"
            run([vpy, "-m", "pip", "-q", "install", "maturin", "pytest"])
            dist = Path(td) / "dist"
            run([vpy, "-m", "maturin", "build", "--release", "--locked", "-m", "python/Cargo.toml", "--out", dist],
                env={"VIRTUAL_ENV": str(venv), "PATH": f"{venv / 'bin'}:{os.environ['PATH']}"})
            wheel = next(dist.glob("*.whl"))
            run([vpy, "-m", "pip", "-q", "install", wheel])
            run([vpy, "-m", "pytest", "-q", "."], cwd=ROOT / "python/tests",
                env={"CLIQ_BIN": str(ROOT / APP / "target/release/cliq")})
        finally:
            shutil.rmtree(ROOT / "python/target", ignore_errors=True)


def scan_leftovers(old: str, new: str):
    step(f"scan for leftover '{old}'")
    r = subprocess.run(
        ["git", "grep", "-nIP", rf"(?<![\d.]){re.escape(old)}(?![\d])", "--", ".", ":!*.lock", ":!*package-lock.json"],
        cwd=ROOT, text=True, capture_output=True,
    )
    other_tool = re.compile(r"qiskit|aer\b|cirq|qulacs|qsim|pillow", re.I)  # their versions, not ours
    hits = [l for l in r.stdout.splitlines() if not l.startswith(LEFTOVER_OK) and not other_tool.search(l)]
    if not hits:
        say("none")
        return
    for l in hits[:40]:
        say("  " + l[:160])
    warn(f"{len(hits)} line(s) still mention {old}; fix them or confirm they are history")


# ---------------------------------------------------------------- tag
def cmd_tag(a):
    new = a.version
    if not SEMVER.match(new):
        raise Fail("version must look like X.Y.Z")
    tag = f"v{new}"
    step(f"tag {tag}" + ("   [dry run]" if a.dry_run else ""))
    require_main(a.allow_branch)
    if current_version() != new:
        raise Fail(f"repo files say {current_version()}, not {new}; is the release PR merged and main pulled?")
    if not git("log", f"{REMOTE}/main", "--fixed-strings", f"--grep=Release {new}", "--format=%h %s", "-n", "1"):
        raise Fail(f"no 'Release {new}' commit found on {REMOTE}/main")
    if tag_exists(tag):
        raise Fail(f"tag {tag} already exists")
    if not re.search(rf"^## {re.escape(new)}\b", read("CHANGELOG.md"), re.M):
        raise Fail(f"CHANGELOG.md has no '## {new}' section")
    head = git("rev-parse", "--short", "HEAD")
    notes = changelog_section(new)
    say(f"main is at {head}; release {new} is present; CHANGELOG entry found.")
    if a.dry_run:
        say(f"would: confirm, git tag -a {tag}, git push {REMOTE} {tag}, create the GitHub release")
        say(f"  via: {release_route()}")
        return

    confirm(
        f"\nThis will PUBLISH {tag}: it tags {head}, pushes the tag (starting the release build) and\n"
        f"creates the GitHub release, which starts the PyPI and VS Code publish workflows.\n"
        f"Pushed tags and PyPI uploads cannot be taken back.",
        new,
    )
    run(["git", "tag", "-a", tag, "-m", f"CLIQ {tag}"])
    run(["git", "push", REMOTE, tag])
    create_release(tag, notes)


def release_route() -> str:
    if shutil.which("gh"):
        return "gh release create"
    if token():
        return "GitHub REST API (GITHUB_TOKEN)"
    return f"manual: https://github.com/{slug()}/releases/new?tag=<tag>"


def release_exists(tag: str) -> bool:
    try:
        http(f"https://api.github.com/repos/{slug()}/releases/tags/{tag}")
        return True
    except urllib.error.HTTPError as e:
        return e.code != 404
    except OSError:
        return False


def create_release(tag: str, notes: str):
    step("create the GitHub release")
    if release_exists(tag):
        warn(f"a release for {tag} already exists (created by the 'Release' workflow?). The publish workflows only")
        say("start on a release created by a person. Start them by hand: gh workflow run publish-pypi.yml;")
        say("gh workflow run publish-vscode.yml -f publish=true  (or Actions tab > Run workflow).")
        return
    title = f"CLIQ {tag}"
    if shutil.which("gh"):
        with tempfile.NamedTemporaryFile("w", suffix=".md", delete=False) as f:
            f.write(notes + "\n")
        try:
            run(["gh", "release", "create", tag, "--repo", slug(), "--verify-tag", "--title", title,
                 "--generate-notes", "--notes-file", f.name])
        finally:
            os.unlink(f.name)
    elif token():
        body = json.dumps({"tag_name": tag, "name": title, "body": notes, "generate_release_notes": True}).encode()
        out = http(
            f"https://api.github.com/repos/{slug()}/releases",
            data=body,
            method="POST",
            headers={"Authorization": f"Bearer {token()}", "Accept": "application/vnd.github+json",
                     "Content-Type": "application/json"},
        )
        say(f"created {out.get('html_url')}")
    else:
        say(f"Tag pushed. gh and GITHUB_TOKEN are unavailable, so finish in the browser:")
        say(f"  https://github.com/{slug()}/releases/new?tag={tag}")
        say("Choose the existing tag, set the title, click 'Generate release notes', then Publish release.")
        return
    say(f"\nThe publish workflows now run: https://github.com/{slug()}/actions")
    say("If the Marketplace job fails at login, see 'Secrets and one-time setup' in RELEASING.md.")
    say(f"Later: `scripts/release.sh doi` once Zenodo has archived {tag}; `scripts/release.sh status` any time.")


# ---------------------------------------------------------------- doi / status lookups
def datacite_versions() -> dict[str, str]:
    """version string -> version DOI, from the concept DOI record."""
    root = http(f"https://api.datacite.org/dois/{CONCEPT_DOI}")["data"]
    out = {}
    for item in root["relationships"]["versions"]["data"]:
        d = http(f"https://api.datacite.org/dois/{item['id']}")["data"]["attributes"]
        v = (d.get("version") or "").lstrip("v")
        if not v:
            for rel in d.get("relatedIdentifiers") or []:
                m = re.search(r"/tree/v(\d+\.\d+\.\d+)$", rel.get("relatedIdentifier", ""))
                if m:
                    v = m.group(1)
        if SEMVER.match(v):
            out[v] = item["id"]
    return out


def cmd_doi(a):
    new = a.version or current_version()
    if not SEMVER.match(new):
        raise Fail("version must look like X.Y.Z")
    step(f"version DOI for {new}" + ("   [dry run]" if a.dry_run else ""))
    try:
        versions = datacite_versions()
    except OSError as e:
        raise Fail(f"DataCite is unreachable: {e}")
    if new not in versions:
        raise Fail(f"DataCite has no version DOI for {new} yet (it lists {', '.join(sorted(versions, key=version_key))}); "
                   "Zenodo archives a release a few minutes after it is published")
    for v in sorted(versions, key=version_key):
        say(f"  {v}: {versions[v]}")
    require_main(a.allow_branch)

    for rel, needle in [("README.md", CONCEPT_DOI), ("CITATION.cff", CONCEPT_DOI)]:
        if needle not in read(rel):
            warn(f"{rel} does not mention the concept DOI {needle}")

    block = "".join(
        f"- {v}: [{versions[v]}](https://doi.org/{versions[v]})\n" for v in sorted(versions, key=version_key)
    )
    ed = Edits(a.dry_run)
    branch = f"release/doi-v{new}"
    if not a.dry_run:
        if branch_exists(branch):
            raise Fail(f"branch {branch} already exists")
        run(["git", "checkout", "-b", branch])
    try:
        changed = ed.edit(
            "paper/SUBMITTING.md",
            lambda t: DOI_BLOCK.sub(lambda m: m.group(1) + block + m.group(3), t, count=1)
            if DOI_BLOCK.search(t) else (_ for _ in ()).throw(Fail("paper/SUBMITTING.md lost its version-dois markers")),
        )
        if not changed:
            say("version DOI list already up to date; nothing to do")
            if not a.dry_run:
                run(["git", "checkout", "-"])
                run(["git", "branch", "-D", branch])
            return
    except Fail:
        if not a.dry_run:
            run(["git", "checkout", "-"], check=False)
            run(["git", "branch", "-D", branch], check=False)
        raise
    if a.dry_run:
        say(f"would update the version DOI list in paper/SUBMITTING.md and commit on {branch}")
        return
    run(["git", "add", "paper/SUBMITTING.md"])
    run(["git", "commit", "-q", "-m", f"Record the {new} Zenodo version DOI\n\n{versions[new]}\n"])
    if a.no_push:
        warn(f"--no-push: {branch} stays local")
    else:
        run(["git", "push", "-u", REMOTE, branch])
        say(f"\nOpen the PR:\n  {compare_link(branch)}")


def _missing():
    return urllib.error.HTTPError("", 404, "", None, None)


def latest_pypi() -> str:
    return http(f"https://pypi.org/pypi/{PYPI_PROJECT}/json")["info"]["version"]


def latest_marketplace() -> str:
    body = json.dumps({"filters": [{"criteria": [{"filterType": 7, "value": VSCODE_ID}]}], "flags": 914}).encode()
    r = http("https://marketplace.visualstudio.com/_apis/public/gallery/extensionquery", data=body, method="POST",
             headers={"Content-Type": "application/json", "Accept": "application/json;api-version=3.0-preview.1"})
    ext = r["results"][0]["extensions"]
    if not ext:
        raise _missing()
    return ext[0]["versions"][0]["version"]


def latest_openvsx() -> str:
    r = http(f"https://open-vsx.org/api/{VSCODE_ID.replace('.', '/')}")
    if "version" not in r:
        raise _missing()
    return r["version"]


def probe_version(fn):
    """Version string, or None when not published or unreachable."""
    try:
        return fn()
    except Exception:
        return None


def cmd_status(a):
    rv = repo_versions()
    rows: list[tuple[str, str, str]] = []  # (component, version, note)

    def probe(name, fn):
        try:
            rows.append((name, fn(), ""))
        except urllib.error.HTTPError as e:
            rows.append((name, "-", "not published" if e.code == 404 else f"HTTP {e.code}"))
        except Exception as e:  # offline, DNS, timeout, odd payload
            rows.append((name, "?", f"unreachable ({type(e).__name__})"))

    probe("PyPI cliq-lang", latest_pypi)
    probe("VS Code Marketplace", latest_marketplace)
    probe("Open VSX", latest_openvsx)

    def gh_headers():
        return {"Authorization": f"Bearer {token()}"} if token() else {}

    probe("GitHub release", lambda: http(f"https://api.github.com/repos/{slug()}/releases/latest", headers=gh_headers())["tag_name"].lstrip("v"))

    def gh_tag():
        out = subprocess.run(["git", "ls-remote", "--tags", "--refs", REMOTE, "v*"], cwd=ROOT, text=True, capture_output=True, timeout=30)
        tags = [m.group(1) for l in out.stdout.splitlines() if (m := re.search(r"refs/tags/v(\d+\.\d+\.\d+)$", l))]
        if out.returncode != 0:
            raise OSError("git ls-remote failed")
        return max(tags, key=version_key)

    probe("GitHub tag", gh_tag)
    probe("Zenodo version DOI", lambda: (lambda v: f"{max(v, key=version_key)}")(datacite_versions()))

    want = {"PyPI cliq-lang": rv["python"], "GitHub release": rv["crate"], "GitHub tag": rv["crate"], "Zenodo version DOI": rv["crate"],
            "VS Code Marketplace": rv["vscode"], "Open VSX": rv["vscode"]}
    say(f"\nrepo: crate {rv['crate']}  python {rv['python']}  CITATION {rv['citation']}  vscode extension {rv['vscode']}\n")
    say(f"{'where':<22}{'published':<12}{'repo':<10}state")
    mism = 0
    for name, ver, note in rows:
        target = want[name]
        if ver in ("?", "-"):
            state = note
            if ver == "-":
                mism += 1
        elif version_key(ver) == version_key(target):
            state = "ok"
        elif version_key(ver) < version_key(target):
            state = "BEHIND: not released yet"
            mism += 1
        else:
            state = "AHEAD of the repo files: check your checkout"
            mism += 1
        say(f"{name:<22}{ver:<12}{target:<10}{state}")
    if len({rv["crate"], rv["python"], rv["citation"]}) != 1:
        say("\nMISMATCH inside the repo: crate / python / CITATION versions differ")
        mism += 1
    say(f"\n{mism} mismatch(es)." if mism else "\nAll in step.")
    if a.strict and mism:
        return 1


# ---------------------------------------------------------------- dispatch
WORKFLOWS = {  # name -> (file, publishes?, inputs)
    "pypi": ("publish-pypi.yml", True, {}),
    "vscode": ("publish-vscode.yml", True, {"publish": "true"}),
    "vscode-package": ("publish-vscode.yml", False, {"publish": "false"}),
    "python": ("python.yml", False, {}),
    "paper": ("paper.yml", False, {}),
}


def cmd_dispatch(a):
    """Start a workflow by hand (workflow_dispatch) from the terminal."""
    wf, publishes, inputs = WORKFLOWS[a.workflow]
    ref = a.ref or "main"
    step(f"dispatch {wf} on {ref}" + ("   [dry run]" if a.dry_run else ""))
    if a.dry_run:
        say(f"would run: gh workflow run {wf} --ref {ref} " + " ".join(f"-f {k}={v}" for k, v in inputs.items()))
        return
    if publishes:
        git("fetch", REMOTE)
        say(f"{wf} on {ref} publishes release artifacts of {git('rev-parse', '--short', f'{REMOTE}/{ref}', check=False) or ref}.")
        confirm("This UPLOADS to a package index or store. Published versions cannot be replaced.", a.workflow)
    if shutil.which("gh"):
        run(["gh", "workflow", "run", wf, "--repo", slug(), "--ref", ref] + [x for k, v in inputs.items() for x in ("-f", f"{k}={v}")])
    elif token():
        http(f"https://api.github.com/repos/{slug()}/actions/workflows/{wf}/dispatches", method="POST",
             data=json.dumps({"ref": ref, "inputs": inputs}).encode(),
             headers={"Authorization": f"Bearer {token()}", "Accept": "application/vnd.github+json", "Content-Type": "application/json"})
        say("dispatched")
    else:
        say(f"No gh or GITHUB_TOKEN. Use: https://github.com/{slug()}/actions/workflows/{wf} > Run workflow")
        return
    say(f"watch: https://github.com/{slug()}/actions/workflows/{wf}")


# ---------------------------------------------------------------- all
def run_started(workflow: str, tag: str) -> bool:
    """True if a run of `workflow` exists for the release event on `tag`."""
    try:
        r = http(f"https://api.github.com/repos/{slug()}/actions/workflows/{workflow}/runs?per_page=20",
                 headers={"Authorization": f"Bearer {token()}"} if token() else {})
    except OSError:
        return False
    return any(x.get("head_branch") == tag and x.get("event") == "release" for x in r.get("workflow_runs", []))


def wait_for(what: str, fn, minutes: int, interval=30) -> bool:
    import time
    end = time.time() + minutes * 60
    while True:
        if fn():
            say(f"  {what}: done")
            return True
        if time.time() > end:
            warn(f"gave up waiting for {what} after {minutes} min; rerun `release.sh all` later to resume")
            return False
        say(f"  waiting for {what} ...")
        time.sleep(interval)


def started_soon(workflow: str, tag: str, tries: int = 6) -> bool:
    """A run can take a few seconds to show after the release is published: look again before
    offering to dispatch one, which would upload the same version twice."""
    import time
    for _ in range(tries):
        time.sleep(10)
        if run_started(workflow, tag):
            return True
    return False


def cmd_all(a):
    new, dry = a.version, a.dry_run
    if not SEMVER.match(new):
        raise Fail("version must look like X.Y.Z")
    tag, branch = f"v{new}", f"release/v{new}"
    say(f"release {new}" + ("   [dry run: nothing below is executed]" if dry else "") +
        "\nSteps already done are skipped; rerun after any stop to resume.")
    ns = lambda **kw: argparse.Namespace(**{**dict(version=new, dry_run=False, vscode=a.vscode, date=a.date, no_push=False,
                                                    skip_tests=False, skip_python=a.skip_python, allow_branch=False), **kw})
    git("fetch", REMOTE, "--tags", "--prune")
    on_main = git("show", f"{REMOTE}/main:{APP}/Cargo.toml", check=False)
    merged = bool(re.search(rf'^version\s*=\s*"{re.escape(new)}"', on_main, re.M))
    vs_new = bool(a.vscode)

    step("1. prepare")
    if merged:
        say(f"  main already has {new}: skip")
    elif git("ls-remote", "--heads", REMOTE, branch, check=False):
        say(f"  {branch} is already pushed: skip. PR: {compare_link(branch)}")
    elif dry:
        cmd_prepare(ns(dry_run=True))
    else:
        cmd_prepare(ns())

    step("2. release PR merged?")
    if merged:
        say("  yes: skip")
    elif dry:
        say(f"  would pause until you type 'merged' (PR: {compare_link(branch)})")
    else:
        confirm(f"Merge the release PR on GitHub now: {compare_link(branch)}", "merged")
        run(["git", "checkout", "main"])
        run(["git", "pull", "--ff-only", REMOTE, "main"])

    step("3. tag and GitHub release")
    if git("ls-remote", "--tags", REMOTE, tag, check=False):
        say(f"  {tag} already on {REMOTE}: skip")
    elif dry:
        say(f"  would run `tag {new}` (asks you to type {new})")
    else:
        cmd_tag(ns())

    if not dry and not release_exists(tag):
        # no gh and no token: the release is made in the browser, and publishing it is what starts
        # the publish workflows. Dispatching them before that would upload the same version twice.
        confirm(f"Publish the GitHub release now: https://github.com/{slug()}/releases/new?tag={tag}", "published")

    step("4. publish workflows")
    todo = [("pypi", "publish-pypi.yml", lambda: probe_version(latest_pypi) == new)]
    if vs_new:
        todo.append(("vscode", "publish-vscode.yml", lambda: probe_version(latest_marketplace) == a.vscode))
    for name, wf, done in todo:
        if done():
            say(f"  {name}: version already published: skip")
        elif run_started(wf, tag) or (not dry and started_soon(wf, tag)):
            say(f"  {name}: workflow already started for {tag}")
        elif dry:
            say(f"  {name}: would dispatch {wf} on {tag} (asks you to type '{name}')")
        else:
            cmd_dispatch(argparse.Namespace(workflow=name, ref=tag, dry_run=False))

    step("5. wait for the stores")
    if dry:
        say(f"  would poll PyPI for {new}" + (f", Marketplace and Open VSX for {a.vscode}" if vs_new else ""))
    else:
        wait_for(f"PyPI {new}", lambda: probe_version(latest_pypi) == new, 40)
        if vs_new:
            wait_for(f"Marketplace {a.vscode}", lambda: probe_version(latest_marketplace) == a.vscode, 20)
            if probe_version(latest_openvsx) != a.vscode:
                warn("Open VSX does not show the new version (is OVSX_PAT set?); the Marketplace may also need `vsce publish` by hand")

    step("6. version DOI")
    block = DOI_BLOCK.search(read("paper/SUBMITTING.md"))
    if block and f"\n- {new}:" in "\n" + block.group(2):
        say("  already recorded: skip")
    elif dry:
        say(f"  would wait up to 20 min for Zenodo, then run `doi {new}`")
    else:
        if wait_for(f"Zenodo version DOI for {new}", lambda: new in (probe_datacite() or {}), 20, interval=60):
            cmd_doi(ns())

    step("7. status")
    if dry:
        say("  would run `status`")
    else:
        cmd_status(argparse.Namespace(strict=False))


def probe_datacite():
    try:
        return datacite_versions()
    except Exception:
        return None


# ---------------------------------------------------------------- main
def main(argv=None) -> int:
    ap = argparse.ArgumentParser(prog="release.sh", description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = ap.add_subparsers(dest="cmd", required=True)

    p = sub.add_parser("prepare", help="bump versions, re-record, test, commit, push release/vX.Y.Z")
    p.add_argument("version")
    p.add_argument("--dry-run", action="store_true", help="show the plan, change nothing")
    p.add_argument("--vscode", metavar="X.Y.Z", help="also bump the VS Code extension to this version")
    p.add_argument("--date", default=__import__("datetime").date.today().isoformat(), help="release date (default: today)")
    p.add_argument("--no-push", action="store_true", help="commit but do not push")
    p.add_argument("--skip-tests", action="store_true")
    p.add_argument("--skip-python", action="store_true", help="skip the Python package tests (slow, needs network)")
    p.add_argument("--allow-branch", action="store_true", help="testing: do not require main")
    p.set_defaults(fn=cmd_prepare)

    p = sub.add_parser("tag", help="after the PR merged: tag, push and create the GitHub release (asks first)")
    p.add_argument("version")
    p.add_argument("--dry-run", action="store_true")
    p.add_argument("--allow-branch", action="store_true", help="testing: do not require main")
    p.set_defaults(fn=cmd_tag)

    p = sub.add_parser("doi", help="record the Zenodo version DOI (from DataCite) on release/doi-vX.Y.Z")
    p.add_argument("version", nargs="?", help="default: the repo version")
    p.add_argument("--dry-run", action="store_true")
    p.add_argument("--no-push", action="store_true")
    p.add_argument("--allow-branch", action="store_true", help="testing: do not require main")
    p.set_defaults(fn=cmd_doi)

    p = sub.add_parser("status", help="repo version vs PyPI, Marketplace, Open VSX, GitHub, Zenodo")
    p.add_argument("--strict", action="store_true", help="exit 1 on any mismatch")
    p.set_defaults(fn=cmd_status)

    p = sub.add_parser("dispatch", help="start a workflow by hand: pypi, vscode, vscode-package, python, paper")
    p.add_argument("workflow", choices=sorted(WORKFLOWS))
    p.add_argument("--ref", help="branch or tag to run on (default main)")
    p.add_argument("--dry-run", action="store_true")
    p.set_defaults(fn=cmd_dispatch)

    p = sub.add_parser("all", help="walk every step (prepare, PR, tag, publish, doi, status); resumable")
    p.add_argument("version")
    p.add_argument("--vscode", metavar="A.B.C", help="the extension version, when it changes too")
    p.add_argument("--date", default=__import__("datetime").date.today().isoformat())
    p.add_argument("--skip-python", action="store_true")
    p.add_argument("--dry-run", action="store_true", help="report each step's state, execute nothing")
    p.set_defaults(fn=cmd_all)

    a = ap.parse_args(argv)
    try:
        return a.fn(a) or 0
    except Fail as e:
        say(f"error: {e}")
        return 1
    except KeyboardInterrupt:
        say("interrupted")
        return 130


if __name__ == "__main__":
    sys.exit(main())
