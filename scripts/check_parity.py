#!/usr/bin/env python3
"""Fail when a CLIQ feature reached one surface and not the others.

Always checked:
  * every `cliq` command and every option in `cliq --help` has an entry in scripts/parity.json,
    which names its Python and VS Code counterpart or says why there is none, and those
    counterparts exist;
  * every public function of the Python package is in python/README.md and docs/WALKTHROUGH.md;
  * every command of the extension is in its README, by title.

With --base REF (pull requests), also: a change to the product since REF comes with a line in
CHANGELOG.md, and a change to the extension with one in its own changelog. A commit message
line `Parity-exempt: reason` skips this part, for a change no user can see.

What it cannot see: whether the text of the docs and the website is right, or whether a new gate
or behaviour inside an existing command is described. That is the feature-parity skill's job.

Standard library only:  python3 scripts/check_parity.py [--base origin/main]
"""
import argparse
import ast
import json
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
RUST = "my-maven-project/rust/app/src"
# What users get. Manifests, lock files and tests are left out: Dependabot bumps the first two.
PRODUCT = re.compile(rf"^({RUST}/|python/(cliq|src)/|editors/vscode/(src|syntaxes|snippets|walkthrough)/|editors/vscode/language-)")
TESTS = re.compile(r"(^|/|_)tests?(/|\.rs$)|\.test\.")


def read(rel):
    return (ROOT / rel).read_text(encoding="utf-8")


def commands():
    """The words `cliq` takes as a command, from the code that dispatches them."""
    m = re.search(r"const COMMANDS: \[&str; \d+\] = \[(.*?)\];", read(f"{RUST}/native/hw/cmd.rs"), re.S)
    found = set(re.findall(r'"([a-z]+)"', m.group(1))) if m else set()
    main = read(f"{RUST}/native.rs")
    found |= set(re.findall(r'args\.first\(\)\.is_some_and\(\|a\| a == "([a-z]+)"\)', main))
    for group in re.findall(r"matches!\(sub, ([^)]*)\)", main):
        found |= set(re.findall(r'"([a-z]+)"', group))
    # a refactor that moves these must not turn the check into one that finds nothing
    if not {"run", "check", "ansatz", "lsp"} <= found:
        raise SystemExit(f"check_parity.py no longer finds the commands in the Rust source (found {sorted(found)}): update commands()")
    return found


def options():
    """The options `cliq --help` lists."""
    src = read(f"{RUST}/native/tools.rs")
    m = re.search(r"Usage: cliq <file\.cliq.*?Environment:", src, re.S)
    if not m:
        raise SystemExit("check_parity.py no longer finds the --help text in tools.rs: update options()")
    return set(re.findall(r"--[a-z][a-z0-9-]*", m.group(0)))


def python_api():
    """Public name -> its parameters (empty for a class or a constant)."""
    api = {}
    for prefix, rel in (("", "python/cliq/__init__.py"), ("hardware.", "python/cliq/hardware.py")):
        params, public = {}, []
        for node in ast.parse(read(rel)).body:
            if isinstance(node, ast.FunctionDef):
                params[node.name] = [a.arg for a in node.args.args + node.args.kwonlyargs]
            elif isinstance(node, ast.Assign) and getattr(node.targets[0], "id", "") == "__all__":
                public = ast.literal_eval(node.value)
        for name in public:
            api[prefix + name] = params.get(name)
    # functions imported from convert.py
    for node in ast.parse(read("python/cliq/convert.py")).body:
        if isinstance(node, ast.FunctionDef) and node.name in api:
            api[node.name] = [a.arg for a in node.args.args]
    return api


def python_has(api, ref):
    if ref in api:
        return True
    name, _, param = ref.rpartition(".")
    return param in (api.get(name) or [])


def surfaces():
    bad = []
    table = json.loads(read("scripts/parity.json"))
    api = python_api()
    ext = json.loads(read("editors/vscode/package.json"))["contributes"]["commands"]
    ext_ids = {c["command"] for c in ext}

    for kind, real in (("commands", commands()), ("options", options())):
        listed = table[kind]
        for name in sorted(real - set(listed)):
            bad.append(f"`{name}` is new: add it to \"{kind}\" in scripts/parity.json with its Python and VS Code counterpart, or 'none: reason'")
        for name in sorted(set(listed) - real):
            bad.append(f"`{name}` is in scripts/parity.json but the cliq command no longer has it")
        for name, where in listed.items():
            for surface, exists in (("python", lambda r: python_has(api, r)), ("vscode", lambda r: r in ext_ids)):
                value = where.get(surface, "")
                if value.startswith("none:"):
                    if not value[5:].strip():
                        bad.append(f"`{name}`: 'none:' for {surface} needs a reason")
                elif not exists(value):
                    bad.append(f"`{name}`: the {surface} counterpart {value!r} does not exist")

    for rel in ("python/README.md", "docs/WALKTHROUGH.md"):
        text = read(rel)
        for name, params in api.items():
            if params is None:  # classes and constants are described with the functions
                continue
            short = name.rpartition(".")[2]
            pattern = rf"\bhardware\.{short}\b|`{short}[`(]" if name.startswith("hardware.") else rf"\bcliq\.{short}\b"
            if not re.search(pattern, text):
                bad.append(f"{rel} does not mention the Python function cliq.{name}")

    readme = read("editors/vscode/README.md")
    for c in ext:
        if c["title"] not in readme:
            bad.append(f"editors/vscode/README.md does not mention the command \"{c['title']}\"")
    return bad


def git(*args):
    return subprocess.run(["git", *args], cwd=ROOT, text=True, capture_output=True, check=True).stdout


def changelogs(base):
    if re.search(r"^Parity-exempt: *\S", git("log", "--format=%B", f"{base}..HEAD"), re.M):
        print("changelog check skipped: a commit says Parity-exempt")
        return []
    files = git("diff", "--name-only", f"{base}...HEAD").splitlines()
    product = [f for f in files if PRODUCT.match(f) and not TESTS.search(f)]
    bad = []
    if product and "CHANGELOG.md" not in files:
        bad.append(f"{product[0]} and {len(product) - 1} other product file(s) changed: add a line under '## Unreleased' in CHANGELOG.md")
    if any(f.startswith("editors/vscode/") for f in product) and "editors/vscode/CHANGELOG.md" not in files:
        bad.append("the extension changed: add a line under '## Unreleased' in editors/vscode/CHANGELOG.md")
    return bad


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--base", help="also require changelog lines for what changed since this ref")
    args = ap.parse_args()
    bad = surfaces() + (changelogs(args.base) if args.base else [])
    for line in bad:
        print(f"PARITY: {line}", file=sys.stderr)
    if bad:
        print(f"{len(bad)} problem(s). See .claude/skills/feature-parity/SKILL.md", file=sys.stderr)
        return 1
    print("every command, option and Python function is on the surfaces it should be")
    return 0


if __name__ == "__main__":
    sys.exit(main())
