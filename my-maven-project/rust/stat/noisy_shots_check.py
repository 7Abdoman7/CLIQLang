#!/usr/bin/env python3
"""Statistical check of noisy `run <shots>` (ADR-044): rates match the models, runs are identical."""
import os, re, subprocess, sys, tempfile
ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))
RUST = os.path.join(ROOT, "rust", "app", "target", "release", "cliq")
SHOTS = 20000

def run(prog):
    with tempfile.TemporaryDirectory() as d:
        open(os.path.join(d, "c.cliq"), "w").write(prog)
        out = subprocess.run([RUST, "c.cliq"], input=f"run {SHOTS}\nexit\n".encode(), cwd=d,
                             capture_output=True, timeout=120).stdout.decode()
    out = re.sub(r"\x1b\[[0-9;]*m", "", out)
    counts = {}
    for m in re.finditer(r"^\s+([01]+)\s+(\d+)\s+[0-9.]+$", out, re.M):
        counts[m.group(1)] = int(m.group(2))
    return counts, out

def p_of(counts, key):
    return counts.get(key, 0) / SHOTS

ok = True
def check(name, got, want, tol=0.015):
    global ok
    good = abs(got - want) <= tol
    ok &= good
    print(f"{'ok  ' if good else 'FAIL'} {name}: {got:.4f} (expected {want:.4f})")

c, _ = run("NOISE BITFLIP = 0.3\nX [] [0]\n");        check("bit flip 0.3 on |1>", p_of(c, "0"), 0.3)
c, _ = run("NOISE DEP = 0.3\nX [] [0]\n");            check("depolarizing 0.3 on |1> (X or Y flips)", p_of(c, "0"), 0.3 * 2 / 3)
c, _ = run("NOISE DAMP = 0.5\nX [] [0]\n");           check("damping 0.5 on |1>", p_of(c, "0"), 0.5)
c, _ = run("NOISE DAMP = 0.5\nH [] [0]\n");           check("damping 0.5 on (|0> + |1>)/sqrt(2)", p_of(c, "1"), 0.25)
c, _ = run("NOISE BITFLIP = 0.3\nX [0] [1]\n");      check("no bit flip on the target nor on the control", p_of(c, "00"), 0.49)
c, _ = run("NOISE PHASEFLIP = 0.2\nH [] [0]\nH [] [0]\n"); check("phase flip 0.2 between two H", p_of(c, "1"), 0.2)
prog = "MATRIX: BIG = [0 1 0 0 1 0 0 0 0 0 1 0 0 0 0 1]\nX [] [0]\nBIG [] [0,1]\n"
base, _ = run(prog)
key = max(base, key=base.get)
c, _ = run("NOISE BITFLIP = 0.1\n" + prog)
check("no bit flip after X (1 event) and a 2-qubit matrix (2 events)", p_of(c, key), 0.9 ** 3, 0.02)
c, _ = run("NOISE MEAS_ERROR = 0.2\nX [] [0]\n");     check("readout error 0.2 on |1>", p_of(c, "0"), 0.2)
c, _ = run("NOISE MEAS_ERROR = 0.3\nX [] [0]\nMEASURE [0]\nif [0] == 0:\nX [] [1]\nend\n")
check("misread 0.3 seen by if, then final readout", p_of(c, "11"), 0.3 * 0.7 * 0.7 + 0.7 * 0.7 * 0.3, 0.02)
a, _ = run("NOISE DEP = 0.2\nH [] [0]\nX [0] [1]\n"); b, _ = run("NOISE DEP = 0.2\nH [] [0]\nX [0] [1]\n")
same = a == b; ok &= same; print(f"{'ok  ' if same else 'FAIL'} two runs give the same table")
sys.exit(0 if ok else 1)
