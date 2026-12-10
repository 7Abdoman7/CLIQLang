#!/usr/bin/env python3
"""Differential check of the Rust CLI against a reference build of the Java jar.

The Java source is retired from the tree; build the reference jar from git history first:
    git worktree add --detach /tmp/javaref 16bdaad
    (cd /tmp/javaref/my-maven-project && mvn -q -o -DskipTests package)

Usage: jar_diff.py JAR RUST_BIN PROGRAMS.jsonl [--record CASES_DIR]
Each JSONL line: {"name", "cliq", "stdin", "args"?}. Prints one line per case that differs.
With --record, cases where the jar and Rust agree, each the same on two runs, are written in
the app-cases format (name.toml, name.in/c.cliq, name.stdin/.stdout/.stderr) from the jar's run.
"""
import json, os, re, subprocess, sys, tempfile

JLINE = re.compile(r"^.* org\.jline\.utils\.Log logr$", re.M)
ELAPSED = re.compile(r"Time elapsed: [0-9.]+ ms \([0-9.]+ s\)")
TRACE = re.compile(r"^\s+at .*$\n?|^java\.lang\.\S+: .*$\n?", re.M)


def norm(text):
    text = JLINE.sub("[..] org.jline.utils.Log logr", text)
    return ELAPSED.sub("Time elapsed: [..]", text)


def run(cmd, case, d):
    with open(os.path.join(d, "c.cliq"), "w") as f:
        f.write(case["cliq"])
    p = subprocess.run(cmd + case.get("args", ["c.cliq"]), cwd=d, input=case["stdin"].encode(),
                       capture_output=True, timeout=120)
    return p.returncode, p.stdout.decode(errors="replace"), p.stderr.decode(errors="replace")


def main():
    jar, rust, programs = sys.argv[1:4]
    record = sys.argv[sys.argv.index("--record") + 1] if "--record" in sys.argv else None
    java = ["java", "-XX:-UsePerfData", "-jar", os.path.abspath(jar)]
    rust = [os.path.abspath(rust)]
    cases = [json.loads(l) for l in open(programs) if l.strip()]

    def check(case):
        with tempfile.TemporaryDirectory() as d:
            j = run(java, case, d)
            j2 = run(java, case, d)
            r = run(rust, case, d)
            r2 = run(rust, case, d)
        return case, j, j2, r, r2

    bad = 0
    from concurrent.futures import ThreadPoolExecutor
    with ThreadPoolExecutor(max(1, (os.cpu_count() or 2) // 2)) as pool:
        for case, j, j2, r, r2 in pool.map(check, cases):
            jn = (j[0], norm(j[1]), norm(TRACE.sub("", j[2])))
            stable = jn == (j2[0], norm(j2[1]), norm(TRACE.sub("", j2[2])))
            rn = (r[0], norm(r[1]), norm(r[2]))
            if jn != rn:
                bad += 1
                what = [k for k, a, b in zip(("code", "stdout", "stderr"), jn, rn) if a != b]
                print(f"DIFF {case['name']}: {', '.join(what)}{'' if stable else ' (jar unstable)'}",
                      flush=True)
            # only cases both programs answer the same way every time, and alike
            if record and stable and jn == rn and r == r2:
                base = os.path.join(record, case["name"])
                os.makedirs(base + ".in", exist_ok=True)
                open(base + ".in/c.cliq", "w").write(case["cliq"])
                open(base + ".stdin", "w").write(case["stdin"])
                open(base + ".stdout", "w").write(jn[1])
                open(base + ".stderr", "w").write(jn[2])
                args = json.dumps(case.get("args", ["c.cliq"]))
                open(base + ".toml", "w").write(
                    f'bin.name = "cliq-1.0.0-cli"\nargs = {args}\nstatus.code = {jn[0]}\n'
                    f'fs.sandbox = true\nfs.base = "{case["name"]}.in"\n')
    print(f"{bad} differing case(s)")


if __name__ == "__main__":
    main()
