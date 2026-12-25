#!/usr/bin/env python3
"""Check that a finished CLIQ release reached the people who install it.

    scripts/release.sh verify                 the newest tag
    scripts/release.sh verify 2.4.0           that release
    scripts/release.sh verify --no-install    skip the pip install and the downloaded program

Looks at what a user gets, not at whether the workflows were green: the GitHub release and its
archives, PyPI (every wheel, then a real `pip install`), the VS Code Marketplace, Open VSX, the
website with its playground, and the Zenodo DOI. It only reads and downloads; it never publishes,
re-runs or changes anything in the repository.

What to expect (archives, wheels, extension version) is read from the files *in the tag*, so a new
platform is checked without editing this script.

Exit code: 0 everything is live, 1 something is wrong or missing, 2 nothing is wrong but a source
could not be reached or a program could not be run here. Python standard library only.
"""
from __future__ import annotations

import argparse
import hashlib
import io
import json
import platform
import re
import subprocess
import sys
import tarfile
import tempfile
import urllib.error
import urllib.request
import zipfile
from pathlib import Path

import release as R

SITE = "https://cliqlang.org/"
OK, BAD, UNKNOWN = "ok", "FAIL", "?"
BELL = "H [0]\nX [0] [1]\n"


class Unreachable(Exception):
    pass


class Report:
    def __init__(self):
        self.rows: list[tuple[str, str, str, str]] = []

    def add(self, where, what, state, note=""):
        self.rows.append((where, what, state, note))
        R.say(f"  {state:<5} {what}" + (f": {note}" if note else ""))

    def check(self, where, what, fn):
        """fn returns a note, raises Fail for a problem, or Unreachable when it cannot tell."""
        try:
            self.add(where, what, OK, fn() or "")
        except Unreachable as e:
            self.add(where, what, UNKNOWN, str(e))
        except R.Fail as e:
            self.add(where, what, BAD, str(e))

    def exit_code(self):
        states = {r[2] for r in self.rows}
        return 1 if BAD in states else 2 if UNKNOWN in states else 0


def fetch(url, data=None, headers=None) -> bytes:
    """The body. A 404 or 410 is a Fail (it is not there); anything else is Unreachable."""
    req = urllib.request.Request(url, data=data, headers={"User-Agent": "cliq-release-check", **(headers or {})})
    try:
        with urllib.request.urlopen(req, timeout=60) as r:
            return r.read()
    except urllib.error.HTTPError as e:
        if e.code in (404, 410):
            raise R.Fail(f"HTTP {e.code} for {url}")
        raise Unreachable(f"HTTP {e.code} from {url.split('/')[2]}")
    except OSError as e:
        raise Unreachable(f"cannot reach {url.split('/')[2]} ({getattr(e, 'reason', e)})")


def fetch_json(url, **kw):
    return json.loads(fetch(url, **kw))


def need(cond, msg):
    if not cond:
        raise R.Fail(msg)


# ---------------------------------------------------------------- what the tag promises
def at_tag(tag, rel):
    return R.git("show", f"{tag}:{rel}")


def expected_archives(tag):
    labels = re.findall(r"^\s*label:\s*(\S+)", at_tag(tag, ".github/workflows/release.yml"), re.M)
    if not labels:
        raise R.Fail("no archive labels found in release.yml at the tag")
    return {l: f"cliq-{tag}-{l}" + (".zip" if "windows" in l else ".tar.gz") for l in labels}


def expected_wheels(tag):
    """(name, regex on the wheel's platform tag) for each entry of the build matrix."""
    pairs = re.findall(r"- os:\s*(\w+)-\S*\s*\n\s*target:\s*(\S+)", at_tag(tag, ".github/workflows/publish-pypi.yml"))
    if not pairs:
        raise R.Fail("no wheel targets found in publish-pypi.yml at the tag")
    system = {"ubuntu": "linux", "macos": "macosx", "windows": "win"}
    out = []
    for os_, arch in pairs:
        if arch.endswith("-apple-darwin"):  # a macOS wheel built on Linux
            os_, arch = "macos", arch.removesuffix("-apple-darwin")
        archs = {"aarch64": "(aarch64|arm64)", "x64": "(amd64|x86_64)", "x86_64": "x86_64"}.get(arch, re.escape(arch))
        out.append((f"{system.get(os_, os_)} {arch}", rf"{system.get(os_, os_)}.*{archs}\.whl$"))
    return out


# ---------------------------------------------------------------- GitHub
def is_program_for(label, head: bytes) -> bool:
    """The file's own header names the platform: catches an archive with the wrong program in it."""
    cpu = {"x86_64": (0x3E, 0x01000007), "aarch64": (0xB7, 0x0100000C)}.get(label.split("-")[0])
    if "windows" in label:
        return head[:2] == b"MZ"
    if cpu is None:
        return True
    if "linux" in label:
        return head[:4] == b"\x7fELF" and int.from_bytes(head[18:20], "little") == cpu[0]
    if "macos" in label:
        return head[:4] == b"\xcf\xfa\xed\xfe" and int.from_bytes(head[4:8], "little") == cpu[1]
    return True


def host_label():
    arch = {"amd64": "x86_64", "arm64": "aarch64"}.get(platform.machine().lower(), platform.machine().lower())
    return f"{arch}-" + {"Linux": "linux", "Darwin": "macos", "Windows": "windows"}.get(platform.system(), "?")


def run_program(cmd, cwd):
    r = subprocess.run([str(c) for c in cmd], cwd=cwd, text=True, capture_output=True, timeout=300)
    need(r.returncode == 0, f"{Path(str(cmd[0])).name} exited {r.returncode}: {(r.stderr or r.stdout).strip()[-300:]}")
    return r.stdout


def check_bell(out: str, version: str):
    """`cliq --json` of a Bell pair: the right version, and |00> and |11> at one half each."""
    d = json.loads(out)
    need(d.get("cliq_version") == version, f"it says version {d.get('cliq_version')}, not {version}")
    probs = [round(p, 9) for p in d["probabilities"]]
    need(probs == [0.5, 0, 0, 0.5], f"a Bell pair gave {probs}")


def github(rep, tag, version, ext, install):
    R.step("GitHub release")
    base = f"https://github.com/{R.slug()}/releases"

    def latest():
        req = urllib.request.Request(f"{base}/latest", method="HEAD", headers={"User-Agent": "cliq-release-check"})
        try:
            with urllib.request.urlopen(req, timeout=60) as r:
                got = r.geturl().rsplit("/", 1)[-1]
        except OSError as e:
            raise Unreachable(f"cannot reach github.com ({e})")
        need(got == tag, f"the releases page calls {got} the latest")

    newest = max(R.git("tag", "-l", "v*").split(), key=lambda t: R.version_key(t[1:]) if R.SEMVER.match(t[1:]) else (0,))
    if tag == newest:
        rep.check("GitHub release", f"{tag} is the latest release", latest)

    for label, name in expected_archives(tag).items():
        def archive():
            blob = fetch(f"{base}/download/{tag}/{name}")
            want = fetch(f"{base}/download/{tag}/{name}.sha256").decode().split()[0]
            need(hashlib.sha256(blob).hexdigest() == want, "the checksum does not match its .sha256 file")
            exe = f"cliq-{tag}-{label}/cliq" + (".exe" if "windows" in label else "")
            try:
                if name.endswith(".zip"):
                    program = zipfile.ZipFile(io.BytesIO(blob)).read(exe)
                else:
                    program = tarfile.open(fileobj=io.BytesIO(blob)).extractfile(exe).read()
            except (KeyError, tarfile.TarError, zipfile.BadZipFile) as e:
                raise R.Fail(f"cannot take {exe} out of it ({e})")
            need(is_program_for(label, program[:64]), f"{exe} is not a program for {label}")
            if not (install and label == host_label()):
                return "checksum and program type match"
            with tempfile.TemporaryDirectory() as td:
                p = Path(td) / Path(exe).name
                p.write_bytes(program)
                p.chmod(0o755)
                (Path(td) / "bell.cliq").write_text(BELL)
                said = run_program([p, "--version"], td)
                need(version in said.split(), f"--version says {said.strip()!r}")
                check_bell(run_program([p, "--json", "bell.cliq"], td), version)
            return "checksum matches; it runs here and simulates a Bell pair"

        rep.check("GitHub release", name, archive)

    rep.check("GitHub release", f"cliq-lang-{ext}.vsix",
              lambda: vsix_version(fetch(f"{base}/download/{tag}/cliq-lang-{ext}.vsix"), ext))


# ---------------------------------------------------------------- PyPI
def pypi(rep, tag, version, install):
    R.step("PyPI")
    try:
        d = fetch_json(f"https://pypi.org/pypi/{R.PYPI_PROJECT}/{version}/json")
        newest = fetch_json(f"https://pypi.org/pypi/{R.PYPI_PROJECT}/json")["info"]["version"]
    except (R.Fail, Unreachable) as e:
        rep.add("PyPI", version, UNKNOWN if isinstance(e, Unreachable) else BAD, str(e))
        return
    files = [u["filename"] for u in d["urls"] if not u["yanked"]]
    ahead = R.version_key(newest) > R.version_key(version)
    rep.add("PyPI", "what `pip install cliq-lang` picks", OK if newest == version or ahead else BAD, newest)
    for name, pattern in expected_wheels(tag):
        hit = [f for f in files if re.search(pattern, f)]
        rep.add("PyPI", f"wheel for {name}", OK if hit else BAD, "" if hit else "missing: pip compiles from source there, or fails")
    sdist = any(f.endswith(".tar.gz") for f in files)
    rep.add("PyPI", "source package", OK if sdist else BAD, "" if sdist else "missing")
    if not install:
        return

    def pip():
        with tempfile.TemporaryDirectory() as td:
            made = subprocess.run([sys.executable, "-m", "venv", f"{td}/venv"], text=True, capture_output=True)
            if made.returncode:
                raise Unreachable("this Python cannot make a virtual environment (Debian/Ubuntu: apt install python3-venv)")
            py = next(p for p in (Path(td, "venv/bin/python"), Path(td, "venv/Scripts/python.exe")) if p.exists())
            r = subprocess.run([py, "-m", "pip", "install", "-q", "--no-cache-dir", "--only-binary", R.PYPI_PROJECT,
                                f"{R.PYPI_PROJECT}=={version}"], text=True, capture_output=True, timeout=600)
            need(r.returncode == 0, r.stderr.strip()[-300:])
            Path(td, "t.py").write_text(
                "import cliq, json, sys\n"
                f"r = cliq.run({BELL!r}, shots=100, seed=1)\n"
                "print(cliq.__version__, sum(r.counts.values()), *sorted(r.counts))\n")
            got = run_program([py, "t.py"], td).split()
            need(got == [version, "100", "00", "11"], f"a Bell pair in Python gave {got}")
        return "installed in a clean environment; a Bell pair runs"

    rep.check("PyPI", f"pip install {R.PYPI_PROJECT}=={version}", pip)


# ---------------------------------------------------------------- extension stores
def vsix_version(blob: bytes, ext: str):
    if blob[:2] == b"\x1f\x8b":  # the Marketplace may send it gzipped
        import gzip
        blob = gzip.decompress(blob)
    try:
        got = json.loads(zipfile.ZipFile(io.BytesIO(blob)).read("extension/package.json"))["version"]
    except (KeyError, zipfile.BadZipFile) as e:
        raise R.Fail(f"not a working extension package ({e})")
    need(got == ext, f"the package inside is version {got}, not {ext}")
    return f"downloads, and is version {ext}"


def stores(rep, ext):
    R.step(f"Extension stores ({R.VSCODE_ID} {ext})")
    pub, name = R.VSCODE_ID.split(".")

    def lists(fn):
        def go():
            try:
                got = fn()
            except urllib.error.HTTPError as e:
                if e.code == 404:
                    raise R.Fail("the extension is not listed")
                raise Unreachable(f"HTTP {e.code}")
            except OSError as e:
                raise Unreachable(str(e))
            need(R.version_key(got) >= R.version_key(ext), f"still offers {got} (normal for some minutes after publishing)")
            return got
        return go

    for store, latest, url in (
        ("VS Code Marketplace", R.latest_marketplace,
         f"https://marketplace.visualstudio.com/_apis/public/gallery/publishers/{pub}/vsextensions/{name}/{ext}/vspackage"),
        ("Open VSX", R.latest_openvsx,
         f"https://open-vsx.org/api/{pub}/{name}/{ext}/file/{R.VSCODE_ID}-{ext}.vsix"),
    ):
        rep.check(store, f"{store} offers", lists(latest))
        rep.check(store, f"{store} download", lambda: vsix_version(fetch(url), ext))


# ---------------------------------------------------------------- website and DOI
def website(rep, version):
    R.step("Website")

    def shows():
        html = fetch(SITE).decode()
        scripts = re.findall(r'(?:src|href)="([^"]+\.js)"', html)
        need(scripts, "the page loads no script")
        text = html + "".join(fetch(urllib.request.urljoin(SITE, s)).decode() for s in scripts)
        # the version is built in from web/src/data/facts.json
        need(re.search(rf"(?<![\d.]){re.escape(version)}(?![\d.]*\d)", text), f"it does not mention {version}: look at the last 'Deploy site' run")

    rep.check("Website", f"shows {version} (its download links use it)", shows)

    def playground():
        fetch(SITE + "playground/")
        need(fetch(SITE + "playground/cliq.wasm")[:4] == b"\0asm", "cliq.wasm is not a WebAssembly file")

    rep.check("Website", "playground loads", playground)


def doi(rep, version):
    R.step("Zenodo DOI")
    found = {}

    def minted():
        try:
            found.update(R.datacite_versions())
        except OSError as e:
            raise Unreachable(f"api.datacite.org ({e})")
        need(version in found, "none yet (Zenodo needs about 10 minutes after the release)")
        return found[version]

    rep.check("Zenodo", f"DOI for {version}", minted)

    def recorded():
        text = R.git("show", f"{R.REMOTE}/main:paper/SUBMITTING.md")
        m = re.search(rf"^- {re.escape(version)}: \[([^\]]+)\]", text, re.M)
        need(m, f"not on main: scripts/release.sh doi {version}")
        need(found.get(version, m.group(1)) == m.group(1), f"main says {m.group(1)}")
        return m.group(1)

    rep.check("Zenodo", "DOI recorded in paper/SUBMITTING.md", recorded)


# ---------------------------------------------------------------- main
def verify(version=None, install=True) -> int:
    R.git("fetch", "--quiet", "--tags", R.REMOTE, check=False)
    if version is None:
        tags = [t[1:] for t in R.git("tag", "-l", "v*").split() if R.SEMVER.match(t[1:])]
        if not tags:
            raise R.Fail("no vX.Y.Z tag here; fetch the tags first")
        version = max(tags, key=R.version_key)
    if not R.SEMVER.match(version):
        raise R.Fail("version must look like X.Y.Z")
    tag = f"v{version}"
    if not R.git("tag", "-l", tag):
        raise R.Fail(f"there is no tag {tag}: the release has not happened")
    ext = json.loads(at_tag(tag, "editors/vscode/package.json"))["version"]
    R.say(f"CLIQ {version}, extension {ext}")

    rep = Report()
    github(rep, tag, version, ext, install)
    pypi(rep, tag, version, install)
    stores(rep, ext)
    website(rep, version)
    doi(rep, version)

    bad = [r for r in rep.rows if r[2] == BAD]
    unknown = [r for r in rep.rows if r[2] == UNKNOWN]
    R.say(f"\n{len(rep.rows)} checks: {len(rep.rows) - len(bad) - len(unknown)} ok, {len(bad)} failed, {len(unknown)} could not be checked here")
    for _, what, state, note in bad + unknown:
        R.say(f"  {state:<5} {what}: {note}")
    return rep.exit_code()


def main(argv=None) -> int:
    ap = argparse.ArgumentParser(prog="release.sh verify", description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("version", nargs="?", help="X.Y.Z (default: the newest tag)")
    ap.add_argument("--no-install", action="store_true", help="do not pip install or run the downloaded program")
    a = ap.parse_args(argv)
    try:
        return verify(a.version, not a.no_install)
    except R.Fail as e:
        R.say(f"error: {e}")
        return 1


if __name__ == "__main__":
    sys.exit(main())
