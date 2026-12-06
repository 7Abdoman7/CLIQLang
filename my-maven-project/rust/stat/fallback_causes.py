#!/usr/bin/env python3
"""List the recorded cases the Rust build hands to the jar, with the program text and stdin.
usage: fallback_causes.py > /tmp/fb.json"""
import json, os, re, subprocess, sys, tempfile, shutil
from concurrent.futures import ThreadPoolExecutor
ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))
CASES = os.path.join(ROOT, "rust", "app-cases")
RUST = os.path.join(ROOT, "rust", "app", "target", "release", "cliq-1-0-0-cli")

def one(name):
    t = open(f"{CASES}/{name}.toml").read()
    args = json.loads(re.search(r'^args = (\[.*\])$', t, re.M).group(1))
    stdin = open(f"{CASES}/{name}.stdin", "rb").read() if os.path.exists(f"{CASES}/{name}.stdin") else b""
    with tempfile.TemporaryDirectory() as d, tempfile.NamedTemporaryFile() as log:
        if os.path.isdir(f"{CASES}/{name}.in"):
            shutil.copytree(f"{CASES}/{name}.in", d, dirs_exist_ok=True)
        subprocess.run([RUST] + args, input=stdin, cwd=d, capture_output=True, timeout=60,
                       env=dict(os.environ, RUST_ANYTHING_FALLBACK_LOG=log.name))
        if os.path.getsize(log.name) == 0:
            return None
        files = {}
        for r, _, fs in os.walk(d):
            for f in fs:
                try: files[f] = open(os.path.join(r, f)).read()
                except Exception: pass
    return {"name": name, "args": args, "stdin": stdin.decode(errors="replace"), "files": files}

names = sorted(f[:-5] for f in os.listdir(CASES) if f.endswith(".toml") and f != "rust-anything.toml")
with ThreadPoolExecutor(8) as ex:
    res = [r for r in ex.map(one, names) if r]
json.dump(res, sys.stdout)
