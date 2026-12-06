#!/usr/bin/env python3
"""Show the jar-vs-Rust diff of one case: cmp_one.py cases.jsonl name"""
import json, sys, difflib, tempfile, os
sys.path.insert(0, os.path.dirname(__file__))
from diff_cases import run, JAR, RUST
case = next(c for c in map(json.loads, open(sys.argv[1])) if c["name"] == sys.argv[2])
j = run(["java", "-XX:-UsePerfData", "-jar", JAR], case)
r = run([RUST], case)
strip = lambda s: __import__("re").sub(r"\x1b\[[0-9;]*m", "", s)
print("exit", j[0], r[0])
for name, a, b in (("stdout", j[1], r[1]), ("stderr", j[2], r[2])):
    d = list(difflib.unified_diff(strip(a).splitlines(), strip(b).splitlines(), "jar", "rust", lineterm="", n=2))
    print(f"--- {name}:", "same" if not d else "")
    print("\n".join(d))
