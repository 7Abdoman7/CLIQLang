#!/usr/bin/env python3
"""Benchmarks of the stabilizer and MPS backends (ADR-060), against Qiskit Aer when installed.

    python3 benchmarks/backends.py [--cliq PATH] [--repeats 3] [--out benchmarks/BACKENDS.md]

CLIQ is timed as a whole process (`cliq FILE --backend ... --json --no-state --shots N`), so
its time includes reading the circuit and printing the result. Aer is timed inside its Python
process around `AerSimulator.run` only, which favours Aer (no Python start, no imports, no
circuit transpile). One thread. Median of the repeats.
"""

import argparse
import json
import math
import os
import platform
import random
import statistics
import subprocess
import tempfile
import time

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(HERE)
ap = argparse.ArgumentParser()
ap.add_argument("--cliq", default=os.path.join(ROOT, "my-maven-project/rust/app/target/release/cliq"))
ap.add_argument("--repeats", type=int, default=3)
ap.add_argument("--out", default=os.path.join(HERE, "BACKENDS.md"))
ap.add_argument("--quick", action="store_true")
ap.add_argument("--sections", default="1234", help="which tables to run (default all)")
args = ap.parse_args()
TMP = tempfile.mkdtemp()
ENV = dict(os.environ, CLIQ_THREADS="1")

try:
    import numpy  # noqa: F401
    import qiskit.qasm2
    from qiskit import QuantumCircuit
    from qiskit_aer import AerSimulator
    HAVE_AER = True
except ImportError:
    HAVE_AER = False


def qasm_head(n):
    return f'OPENQASM 2.0;\ninclude "qelib1.inc";\nqreg q[{n}];\ncreg c[{n}];\n'


def ghz(n):
    return qasm_head(n) + "h q[0];\n" + "".join(f"cx q[{i}],q[{i+1}];\n" for i in range(n - 1))


def random_clifford(n, depth, seed=1):
    r = random.Random(seed)
    s = qasm_head(n)
    for _ in range(depth):
        for q in range(n):
            s += f"{r.choice(['h', 's', 'sdg', 'x', 'z', 'y'])} q[{q}];\n"
        perm = list(range(n))
        r.shuffle(perm)
        for i in range(0, n - 1, 2):
            s += f"{r.choice(['cx', 'cz'])} q[{perm[i]}],q[{perm[i+1]}];\n"
    return s


def brickwork(n, layers, seed=1):
    r = random.Random(seed)
    s = qasm_head(n)
    for l in range(layers):
        for q in range(n):
            s += f"ry({r.uniform(0.3, 2.8):.5f}) q[{q}];\nrz({r.uniform(0, 3):.5f}) q[{q}];\n"
        for q in range(l % 2, n - 1, 2):
            s += f"cx q[{q}],q[{q+1}];\n"
    return s


def timed_cliq(qasm, *extra):
    path = os.path.join(TMP, "b.qasm")
    open(path, "w").write(qasm)
    times, out = [], None
    for _ in range(args.repeats):
        t = time.perf_counter()
        p = subprocess.run([args.cliq, path, "--json", "--no-state", "--seed", "1", *extra], capture_output=True, text=True, env=ENV, timeout=900)
        times.append(time.perf_counter() - t)
        if p.returncode != 0:
            return None, p.stderr.strip()[:80]
        out = json.loads(p.stdout)
    return statistics.median(times), out


def timed_cliq_frun(qasm):
    path = os.path.join(TMP, "f.qasm")
    open(path, "w").write(qasm)
    times = []
    for _ in range(args.repeats):
        t = time.perf_counter()
        subprocess.run([args.cliq, path], input="frun\nexit\n", capture_output=True, text=True, env=ENV, timeout=900)
        times.append(time.perf_counter() - t)
    return statistics.median(times)


AER_WORKER = """
import json, sys, time
import qiskit.qasm2
from qiskit_aer import AerSimulator
qasm, method, shots, repeats, opts = sys.argv[1], sys.argv[2], int(sys.argv[3]), int(sys.argv[4]), json.loads(sys.argv[5])
qc = qiskit.qasm2.loads(open(qasm).read())
qc.measure(range(qc.num_qubits), range(qc.num_qubits))
sim = AerSimulator(method=method, max_parallel_threads=1, **opts)
ts = []
for _ in range(repeats):
    t = time.perf_counter()
    sim.run(qc, shots=shots).result()
    ts.append(time.perf_counter() - t)
ts.sort()
print(ts[len(ts) // 2])
"""
AER_TIMEOUT = 120


def timed_aer(qasm, method, shots, **opts):
    if not HAVE_AER:
        return None
    path = os.path.join(TMP, "a.qasm")
    open(path, "w").write(qasm)
    try:
        p = subprocess.run(["python3", "-c", AER_WORKER, path, method, str(shots), str(args.repeats), json.dumps(opts)],
                           capture_output=True, text=True, timeout=AER_TIMEOUT * args.repeats)
    except subprocess.TimeoutExpired:
        return f"> {AER_TIMEOUT} s"
    if p.returncode != 0:
        return "error"
    return float(p.stdout.strip().splitlines()[-1])


def fmt(x):
    if x is None:
        return "n/a"
    if isinstance(x, str):
        return x
    return f"{x*1000:.0f} ms" if x < 10 else f"{x:.1f} s"


rows = []
SHOTS = 1000

# 1. GHZ states on the stabilizer backend, 1000 shots
sizes = [100, 1000] if args.quick else [100, 1000, 2000, 5000]
table1 = ["| qubits | CLIQ stabilizer (1000 shots) | Aer stabilizer (1000 shots, run only) | CLIQ MPS (1000 shots) |", "|---|---|---|---|"]
for n in (sizes if '1' in args.sections else []):
    q = ghz(n)
    t, _ = timed_cliq(q, "--backend", "stabilizer", "--shots", str(SHOTS))
    a = timed_aer(q, "stabilizer", SHOTS) if n <= 1000 else None
    m, _ = timed_cliq(q, "--backend", "mps", "--shots", str(SHOTS)) if n <= 1000 else (None, None)
    table1.append(f"| {n} | {fmt(t)} | {fmt(a)} | {fmt(m)} |")
    print(table1[-1], flush=True)

# 2. random Clifford circuits
table2 = ["| qubits x layers | gates | CLIQ stabilizer (100 shots) | Aer stabilizer (100 shots, run only) |", "|---|---|---|---|"]
for n, d in ([] if '2' not in args.sections else [(100, 20)] if args.quick else [(100, 20), (500, 20), (1000, 20)]):
    q = random_clifford(n, d)
    t, _ = timed_cliq(q, "--backend", "stabilizer", "--shots", "100")
    a = timed_aer(q, "stabilizer", 100) if n <= 500 else None
    table2.append(f"| {n} x {d} | {q.count(';') - 4} | {fmt(t)} | {fmt(a)} |")
    print(table2[-1], flush=True)

# 3. low-entanglement circuits on the MPS backend
table3 = ["| qubits | CLIQ MPS bond<=16 (100 shots) | max bond | truncation error | Aer MPS bond<=16 (100 shots, run only) |", "|---|---|---|---|---|"]
for n in ([] if '3' not in args.sections else [30] if args.quick else [24, 30, 50, 100]):
    q = brickwork(n, 12)
    t, j = timed_cliq(q, "--backend", "mps", "--bond-dim", "16", "--shots", "100")
    a = timed_aer(q, "matrix_product_state", 100, matrix_product_state_max_bond_dimension=16)
    table3.append(f"| {n} | {fmt(t)} | {j['max_bond'] if t else '-'} | {j['truncation_error'] if t else '-':.2e} | {fmt(a)} |" if t else f"| {n} | error | | | {fmt(a)} |")
    print(table3[-1], flush=True)

# 4. the state vector's `frun` at its limit, for scale
table4 = ["| qubits | CLIQ state vector `frun` (circuit above) | CLIQ MPS bond<=16 | CLIQ MPS exact (bond<=1024) |", "|---|---|---|---|"]
for n in ([] if '4' not in args.sections else [20] if args.quick else [20, 24]):
    q = brickwork(n, 4)
    f = timed_cliq_frun(q)
    t, _ = timed_cliq(q, "--backend", "mps", "--bond-dim", "16")
    e, _ = timed_cliq(q, "--backend", "mps")
    table4.append(f"| {n} | {fmt(f)} | {fmt(t)} | {fmt(e)} |")
    print(table4[-1], flush=True)

md = f"""# Benchmarks: stabilizer and MPS backends

`benchmarks/backends.py`, {time.strftime('%Y-%m-%d')}, {platform.processor() or platform.machine()}, {os.cpu_count()} logical CPUs (one thread used), median of {args.repeats}.
CLIQ times are whole processes (start, circuit read, run, JSON); Aer times are `run()` only (see the script header).

## GHZ states

{chr(10).join(table1)}

## Random Clifford circuits (H S Sdg X Y Z layers, then CX/CZ on random pairs)

{chr(10).join(table2)}

## Low-entanglement circuits (12 brickwork layers of Ry, Rz, CX, bond limit 16: the exact state needs bond 64)

{chr(10).join(table3)}

## For scale: the state vector at its 24-qubit limit (4 brickwork layers)

{chr(10).join(table4)}
"""
open(args.out, "w").write(md)
print("wrote", args.out)
