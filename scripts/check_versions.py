#!/usr/bin/env python3
"""Fail when the version files of one CLIQ release disagree.

The crate, the Python package, the lock files, CITATION.cff and the newest CHANGELOG entry must
all carry the same version, and so must the two Rust crates' `rust-version`. The VS Code
extension has its own version, which must match between package.json, package-lock.json and
editors/vscode/CHANGELOG.md. With --tag vX.Y.Z (a release tag) the crate version must equal it.

Standard library only; run it from anywhere:  python3 scripts/check_versions.py [--tag vX.Y.Z]
"""
import argparse
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent


def read(rel):
    return (ROOT / rel).read_text(encoding="utf-8")


def toml_version(rel, section="package"):
    """`version` of the [package] table of a Cargo.toml."""
    in_section = False
    for line in read(rel).splitlines():
        s = line.strip()
        if s.startswith("["):
            in_section = s == f"[{section}]"
        elif in_section:
            m = re.match(r'version\s*=\s*"([^"]+)"', s)
            if m:
                return m.group(1)
    raise SystemExit(f"{rel}: no version in [{section}]")


def toml_key(rel, key):
    m = re.search(rf'^{key}\s*=\s*"([^"]+)"', read(rel), re.M)
    return m.group(1) if m else None


def lock_version(rel, package):
    m = re.search(rf'\[\[package\]\]\nname = "{re.escape(package)}"\nversion = "([^"]+)"', read(rel))
    return m.group(1) if m else None


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--tag", help="a release tag such as v2.4.0: the crate version must equal it")
    args = ap.parse_args()

    crate = toml_version("my-maven-project/rust/app/Cargo.toml")
    checks = [
        ("python/Cargo.toml", toml_version("python/Cargo.toml")),
        ("my-maven-project/rust/app/Cargo.lock (cliq)", lock_version("my-maven-project/rust/app/Cargo.lock", "cliq")),
        ("python/Cargo.lock (cliq)", lock_version("python/Cargo.lock", "cliq")),
        ("python/Cargo.lock (cliq-python)", lock_version("python/Cargo.lock", "cliq-python")),
        ("editors/playground/wasm/Cargo.lock (cliq)", lock_version("editors/playground/wasm/Cargo.lock", "cliq")),
    ]
    m = re.search(r"^version:\s*(\S+)", read("CITATION.cff"), re.M)
    checks.append(("CITATION.cff version", m.group(1).strip("\"'") if m else None))
    m = re.search(r"^## (\d+\.\d+\.\d+)\b", read("CHANGELOG.md"), re.M)
    checks.append(("CHANGELOG.md newest release heading", m.group(1) if m else None))
    checks.append(("web/src/data/facts.json version", json.loads(read("web/src/data/facts.json"))["version"]))
    if args.tag:
        checks.append((f"tag {args.tag}", args.tag[1:] if args.tag.startswith("v") else args.tag))

    bad = [(what, v) for what, v in checks if v != crate]
    msrv = {
        f: toml_key(f, "rust-version")
        for f in ("my-maven-project/rust/app/Cargo.toml", "python/Cargo.toml")
    }
    if len(set(msrv.values())) != 1:
        bad.append((f"rust-version differs between the crates: {msrv}", None))

    ext = json.loads(read("editors/vscode/package.json"))["version"]
    lock = json.loads(read("editors/vscode/package-lock.json"))
    ext_checks = [
        ("editors/vscode/package-lock.json version", lock.get("version")),
        ("editors/vscode/package-lock.json packages[''] version", lock.get("packages", {}).get("", {}).get("version")),
    ]
    m = re.search(r"^## (\d+\.\d+\.\d+)\b", read("editors/vscode/CHANGELOG.md"), re.M)
    ext_checks.append(("editors/vscode/CHANGELOG.md newest heading", m.group(1) if m else None))
    bad += [(what, v) for what, v in ext_checks if v != ext]

    print(f"crate / package version : {crate}")
    print(f"VS Code extension       : {ext}")
    if bad:
        for what, v in bad:
            print(f"MISMATCH: {what}: {v!r}", file=sys.stderr)
        print(f"expected the crate version {crate} (extension files: {ext})", file=sys.stderr)
        return 1
    print("all version files agree")
    return 0


if __name__ == "__main__":
    sys.exit(main())
