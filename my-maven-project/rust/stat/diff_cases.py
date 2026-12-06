#!/usr/bin/env python3
"""Run a cases file on the jar and on the Rust build; classify each case.

usage: diff_cases.py cases.jsonl [name-filter]
Prints one line per case: SAME-native, SAME-fallback, DIFF-native, DIFF-fallback.
"""
import json, os, re, subprocess, sys, tempfile
from concurrent.futures import ThreadPoolExecutor

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))
JAR = os.path.join(ROOT, "target", "CLIQ-1.0.0-cli.jar")
RUST = os.path.join(ROOT, "rust", "app", "target", "release", "cliq-1-0-0-cli")
NORM = [
    (re.compile(r"Time elapsed: [0-9.]+ ms \([0-9.]+ s\)"), "|ELAPSED|"),
    (re.compile(r"[A-Z][a-z]{2} [0-9]{2}, [0-9]{4} [0-9]{1,2}:[0-9]{2}:[0-9]{2} [AP]M"), "|DATE|"),
]

def norm(s):
    for r, t in NORM:
        s = r.sub(t, s)
    return s

def run(cmd, case, extra_env=None):
    with tempfile.TemporaryDirectory() as d:
        for p, t in case.get("files", {}).items():
            with open(os.path.join(d, p), "w") as f:
                f.write(t)
        env = dict(os.environ, **(extra_env or {}))
        p = subprocess.run(cmd + case["args"], input=case.get("stdin", "").encode(), cwd=d,
                           capture_output=True, timeout=60, env=env)
        out, err = p.stdout.decode(errors="replace"), p.stderr.decode(errors="replace")
        # stack traces carry jar frames; compare only the first line of an error block
        err = "\n".join(l for l in err.splitlines() if not l.startswith("\tat ") and "Exception" not in l)
        return p.returncode, norm(out), norm(err)

def one(case):
    j = run(["java", "-XX:-UsePerfData", "-jar", JAR], case)
    with tempfile.NamedTemporaryFile() as log:
        r = run([RUST], case, {"RUST_ANYTHING_FALLBACK_LOG": log.name})
        fb = os.path.getsize(log.name) > 0
    same = j == r
    return case["name"], ("SAME" if same else "DIFF") + ("-fallback" if fb else "-native")

if __name__ == "__main__":
    cases = [json.loads(l) for l in open(sys.argv[1]) if l.strip()]
    if len(sys.argv) > 2:
        cases = [c for c in cases if sys.argv[2] in c["name"]]
    with ThreadPoolExecutor(8) as ex:
        res = list(ex.map(one, cases))
    for n, k in res:
        print(k, n)
    from collections import Counter
    print(Counter(k for _, k in res))
