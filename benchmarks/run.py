#!/usr/bin/env python3
"""Benchmark CLIQ against Qiskit Aer, Cirq, qsim and Qulacs.

Every (workload, qubits) pair is written once as an OpenQASM 2.0 file, and that same file is
given to every tool. Every measured run is a fresh process wrapped in ``/usr/bin/time``, so each
tool pays its own process start and its peak memory (max RSS) is its own:

* CLIQ runs as ``cliq FILE.qasm --json --bit-order q0-right [--expect H]``.
* The Python tools run as ``python run.py worker ...``, which reports, from inside the process,
  how long the imports, the QASM load and the simulation took.

The first repeat of each run also saves its result (state vector, or energy for ``vqe``),
which is compared against Qiskit Aer's (fidelity and max |amplitude difference|, or |energy
difference|). Results land in ``OUT/results.json`` and ``OUT/results.csv``.

Usage (from the repository root, after ``cargo build --release`` in my-maven-project/rust/app):

    benchmarks/.venv/bin/python benchmarks/run.py                  # full sweep
    benchmarks/.venv/bin/python benchmarks/run.py --qubits 4,8 --repeats 2 --out /tmp/quick
"""

import argparse
import json
import math
import os
import platform
import random
import shutil
import signal
import statistics
import subprocess
import sys
import tempfile
import time

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(HERE)
DEFAULT_CLIQ = os.path.join(ROOT, "my-maven-project/rust/app/target/release/cliq")

# "cliq" pipes `frun` (the REPL's fast run) into the interactive prompt; "cliq-json" is the
# one-shot `cliq FILE --json` mode, which also prints every intermediate state (see RESULTS.md)
# "cliq-json-nostate" adds --no-state: the same run without writing the state vector
TOOLS = ["cliq", "cliq-json", "cliq-json-nostate", "qiskit-aer", "cirq", "qsim", "qulacs"]
WORKLOADS = ["ghz", "qft", "random", "vqe"]
DEFAULT_QUBITS = [4, 8, 12, 16, 20, 22, 24]

RANDOM_DEPTH = 20  # layers in the random circuit
VQE_LAYERS = 4  # layers in the hardware-efficient ansatz
TFIM_FIELD = 0.7  # H = sum Z_i Z_{i+1} + 0.7 * sum X_i (open chain)


# --------------------------------------------------------------------------------------------
# Workloads: OpenQASM 2.0 text, standard qelib1.inc gates only
# --------------------------------------------------------------------------------------------

def _header(n):
    return f'OPENQASM 2.0;\ninclude "qelib1.inc";\nqreg q[{n}];\n'


def qasm_ghz(n):
    lines = ["h q[0];"] + [f"cx q[{i}],q[{i + 1}];" for i in range(n - 1)]
    return _header(n) + "\n".join(lines) + "\n"


def qasm_qft(n):
    """QFT (with the final swaps) applied to the basis state with every odd qubit set."""
    lines = [f"x q[{i}];" for i in range(1, n, 2)]
    for j in reversed(range(n)):
        lines.append(f"h q[{j}];")
        for k in reversed(range(j)):
            lines.append(f"cu1({math.pi / 2 ** (j - k)!r}) q[{k}],q[{j}];")
    for i in range(n // 2):
        lines.append(f"swap q[{i}],q[{n - 1 - i}];")
    return _header(n) + "\n".join(lines) + "\n"


def qasm_random(n, depth=RANDOM_DEPTH, seed=1234):
    """``depth`` layers: a random one-qubit gate on every qubit, then a brick of CX/CZ."""
    rng = random.Random(seed * 1000 + n)
    lines = []
    for layer in range(depth):
        for q in range(n):
            g = rng.choice(["h", "sx", "t", "rx", "ry", "rz"])
            if g in ("rx", "ry", "rz"):
                lines.append(f"{g}({rng.uniform(-math.pi, math.pi)!r}) q[{q}];")
            else:
                lines.append(f"{g} q[{q}];")
        for a in range(layer % 2, n - 1, 2):
            lines.append(f"{rng.choice(['cx', 'cz'])} q[{a}],q[{a + 1}];")
    return _header(n) + "\n".join(lines) + "\n"


def qasm_vqe(n, layers=VQE_LAYERS, seed=99):
    """Hardware-efficient ansatz with fixed (seeded) angles: RY, RZ on every qubit, CX chain."""
    rng = random.Random(seed * 1000 + n)
    lines = []
    for _ in range(layers):
        for q in range(n):
            lines.append(f"ry({rng.uniform(-math.pi, math.pi)!r}) q[{q}];")
            lines.append(f"rz({rng.uniform(-math.pi, math.pi)!r}) q[{q}];")
        lines += [f"cx q[{i}],q[{i + 1}];" for i in range(n - 1)]
    for q in range(n):
        lines.append(f"ry({rng.uniform(-math.pi, math.pi)!r}) q[{q}];")
    return _header(n) + "\n".join(lines) + "\n"


QASM = {"ghz": qasm_ghz, "qft": qasm_qft, "random": qasm_random, "vqe": qasm_vqe}


def tfim_terms(n):
    """[(coeff, {qubit: pauli})] for the transverse-field Ising Hamiltonian."""
    terms = [(1.0, {i: "Z", i + 1: "Z"}) for i in range(n - 1)]
    terms += [(TFIM_FIELD, {i: "X"}) for i in range(n)]
    return terms


def check_terms(n):
    """Pauli terms used to check CLIQ's `frun` state, which the prompt cannot print in full
    precision: X, Y, Z on every qubit and Z Z on every neighbouring pair."""
    terms = []
    for q in range(n):
        terms += [{q: "Z"}, {q: "X"}, {q: "Y"}]
    terms += [{q: "Z", q + 1: "Z"} for q in range(n - 1)]
    return terms


def pauli_cliq(terms):
    return " + ".join(" ".join(f"{p}{q}" for q, p in t.items()) for t in terms)


def pauli_values(sv, terms):
    """<P> for each term on a Qiskit-order state vector (bit q of the index is qubit q)."""
    import numpy as np
    idx = np.arange(sv.size)
    probs = np.abs(sv) ** 2
    out = []
    for t in terms:
        sign = np.ones(sv.size)
        flip = 0
        ys = []
        for q, p in t.items():
            b = (idx >> q) & 1
            if p == "Z":
                sign = sign * (1 - 2 * b)
            else:
                flip |= 1 << q
                if p == "Y":
                    ys.append(b)
        if not flip:
            out.append(float(np.dot(probs, sign)))
            continue
        phase = sign.astype(complex)
        for b in ys:  # Y|0> = i|1>, Y|1> = -i|0>: (Y psi)[j] = (-i if bit 0 else i) psi[j^m]
            phase = phase * np.where(b == 0, -1j, 1j)
        out.append(float(np.real(np.vdot(sv, phase * sv[idx ^ flip]))))
    return out


def parse_cliq_expect(text):
    """The term values `expect` prints after its total (`+1 * <Z0>    = 0.123`), in order,
    and the total."""
    import re
    total = None
    vals = []
    for ln in text.splitlines():
        m = re.search(r"\* <([^>]*)>\s*= (\S+)$", ln.strip())
        if m:
            vals.append(float(m.group(2)))
            continue
        m = re.search(r"cliq> <[^>]*> = (\S+)$", ln.strip())
        if m:
            total = float(m.group(1))
    return total, vals


def parse_frun_ms(text):
    import re
    m = re.search(r"Time elapsed: ([0-9.]+) ms", text)
    return float(m.group(1)) / 1000.0 if m else None


def tfim_cliq(n):
    return " + ".join(f"{c!r}*" + " ".join(f"{p}{q}" for q, p in t.items())
                      for c, t in tfim_terms(n))


# --------------------------------------------------------------------------------------------
# Worker: runs one Python tool on one QASM file, in its own process
# --------------------------------------------------------------------------------------------

def _qiskit_circuit(text):
    import qiskit.qasm2
    return qiskit.qasm2.loads(text, custom_instructions=qiskit.qasm2.LEGACY_CUSTOM_INSTRUCTIONS)


def _qulacs_from_qiskit(qc):
    """Builds a Qulacs circuit gate by gate from a Qiskit circuit (qubit k -> qulacs index k).

    Qulacs' rotation gates use the opposite sign (RX(t) = exp(+i t X / 2)), so the angles are
    negated; cu1 becomes a controlled diagonal matrix.
    """
    import numpy as np
    from qulacs import QuantumCircuit
    from qulacs import gate as G

    c = QuantumCircuit(qc.num_qubits)
    for inst in qc.data:
        name = inst.operation.name
        qs = [qc.find_bit(b).index for b in inst.qubits]
        ps = [float(p) for p in inst.operation.params]
        if name == "h":
            c.add_gate(G.H(qs[0]))
        elif name == "x":
            c.add_gate(G.X(qs[0]))
        elif name == "t":
            c.add_gate(G.T(qs[0]))
        elif name == "sx":
            c.add_gate(G.sqrtX(qs[0]))
        elif name == "rx":
            c.add_gate(G.RX(qs[0], -ps[0]))
        elif name == "ry":
            c.add_gate(G.RY(qs[0], -ps[0]))
        elif name == "rz":
            c.add_gate(G.RZ(qs[0], -ps[0]))
        elif name == "cx":
            c.add_gate(G.CNOT(qs[0], qs[1]))
        elif name == "cz":
            c.add_gate(G.CZ(qs[0], qs[1]))
        elif name == "swap":
            c.add_gate(G.SWAP(qs[0], qs[1]))
        elif name in ("cu1", "cp"):
            m = G.DenseMatrix(qs[1], np.diag([1.0, np.exp(1j * ps[0])]))
            m.add_control_qubit(qs[0], 1)
            c.add_gate(m)
        else:
            raise ValueError(f"no Qulacs mapping for gate {name!r}")
    return c


def worker(args):
    t0 = time.perf_counter()
    import numpy as np  # noqa: F401  (counted in the import time of every tool)

    tool, workload = args.tool, args.workload
    threads = args.threads
    if tool == "qiskit-aer":
        import qiskit.qasm2  # noqa: F401
        from qiskit.quantum_info import SparsePauliOp
        from qiskit_aer import AerSimulator
    elif tool in ("cirq", "qsim"):
        import cirq
        from cirq.contrib.qasm_import import circuit_from_qasm
        if tool == "qsim":
            import qsimcirq
    elif tool == "qulacs":
        import qulacs
        from qulacs import Observable
        if args.qulacs_loader == "native":
            from qulacs.converter import convert_QASM_to_qulacs_circuit
        else:
            import qiskit.qasm2  # noqa: F401
    else:
        raise SystemExit(f"unknown tool {tool}")
    t_import = time.perf_counter() - t0
    if args.import_only:
        print(json.dumps({"import_s": t_import}))
        return

    with open(args.qasm) as f:
        text = f.read()
    n = None
    t1 = time.perf_counter()
    if tool == "qiskit-aer":
        circ = _qiskit_circuit(text)
        n = circ.num_qubits
    elif tool in ("cirq", "qsim"):
        circ = circuit_from_qasm(text)
        qubits = sorted(circ.all_qubits(), key=lambda q: int(str(q).split("_")[1]))
        n = len(qubits)
    elif tool == "qulacs":
        if args.qulacs_loader == "native":
            circ = convert_QASM_to_qulacs_circuit(text.splitlines())
        else:
            circ = _qulacs_from_qiskit(_qiskit_circuit(text))
        n = circ.get_qubit_count()
    t_load = time.perf_counter() - t1

    energy = None
    sv = None
    t2 = time.perf_counter()
    if tool == "qiskit-aer":
        sim = AerSimulator(method="statevector", max_parallel_threads=threads,
                           precision="double")
        if workload == "vqe":
            labels, coeffs = [], []
            for c, t in tfim_terms(n):
                lab = ["I"] * n
                for q, p in t.items():
                    lab[n - 1 - q] = p  # Qiskit labels: rightmost letter is qubit 0
                labels.append("".join(lab))
                coeffs.append(c)
            circ.save_expectation_value(SparsePauliOp(labels, coeffs), list(range(n)), "e")
            energy = float(np.real(sim.run(circ).result().data()["e"]))
        else:
            circ.save_statevector()
            sv = np.asarray(sim.run(circ).result().get_statevector())
    elif tool == "cirq":
        sim = cirq.Simulator(dtype=np.complex128)
        res = sim.simulate(circ, qubit_order=qubits)
        state = res.final_state_vector
        if workload == "vqe":
            op = sum(c * cirq.PauliString({qubits[q]: getattr(cirq, p) for q, p in t.items()})
                     for c, t in tfim_terms(n))
            energy = float(np.real(op.expectation_from_state_vector(
                state, {q: i for i, q in enumerate(qubits)})))
        else:
            sv = state
    elif tool == "qsim":
        sim = qsimcirq.QSimSimulator(qsimcirq.QSimOptions(cpu_threads=threads))
        if workload == "vqe":
            op = sum(c * cirq.PauliString({qubits[q]: getattr(cirq, p) for q, p in t.items()})
                     for c, t in tfim_terms(n))
            energy = float(np.real(sim.simulate_expectation_values(
                circ, [op], qubit_order=qubits)[0]))
        else:
            sv = sim.simulate(circ, qubit_order=qubits).final_state_vector
    elif tool == "qulacs":
        state = qulacs.QuantumState(n)
        circ.update_quantum_state(state)
        if workload == "vqe":
            obs = Observable(n)
            for c, t in tfim_terms(n):
                obs.add_operator(c, " ".join(f"{p} {q}" for q, p in t.items()))
            energy = float(np.real(obs.get_expectation_value(state)))
        else:
            sv = state.get_vector()
    t_sim = time.perf_counter() - t2

    if args.result:
        if energy is not None:
            np.save(args.result, np.array([energy]))
        else:
            sv = np.asarray(sv, dtype=np.complex128)
            if tool in ("cirq", "qsim"):  # big-endian (q0 = most significant) -> Qiskit order
                sv = sv.reshape([2] * n).transpose(list(reversed(range(n)))).reshape(-1)
            np.save(args.result, sv)
    print(json.dumps({"import_s": t_import, "load_s": t_load, "sim_s": t_sim, "qubits": n}))


# --------------------------------------------------------------------------------------------
# Orchestrator
# --------------------------------------------------------------------------------------------

def thread_env(threads):
    env = dict(os.environ)
    for k in ("OMP_NUM_THREADS", "OPENBLAS_NUM_THREADS", "MKL_NUM_THREADS",
              "NUMEXPR_NUM_THREADS", "QULACS_NUM_THREADS", "CLIQ_THREADS"):
        env[k] = str(threads)
    env["CLIQ_SEED"] = "1"
    return env


CPUS = None  # set from --cpus: every run is pinned to these logical CPUs with taskset


def timed(cmd, env, timeout, stdout_path=None, stdin_text=None):
    """Runs ``cmd`` under /usr/bin/time; returns (wall_s, max_rss_mb, stdout_text_or_None)."""
    if CPUS:
        cmd = ["taskset", "-c", CPUS] + cmd
    with tempfile.NamedTemporaryFile("r", suffix=".time", delete=False) as tf:
        tpath = tf.name
    full = ["/usr/bin/time", "-f", "%e %M", "-o", tpath] + cmd
    out = open(stdout_path, "w") if stdout_path else subprocess.PIPE
    try:
        start = time.perf_counter()
        # own process group, so a timeout kills the tool too, not just /usr/bin/time (a leaked
        # tool would keep running on the pinned CPU and slow every later run)
        p = subprocess.Popen(full, stdout=out, stderr=subprocess.PIPE, env=env, text=True,
                             start_new_session=True,
                             stdin=subprocess.PIPE if stdin_text is not None else None)
        try:
            sout, err = p.communicate(input=stdin_text, timeout=timeout)
        except subprocess.TimeoutExpired:
            os.killpg(p.pid, signal.SIGKILL)
            p.communicate()
            raise
        wall = time.perf_counter() - start
        r = subprocess.CompletedProcess(full, p.returncode, sout, err)
    finally:
        if stdout_path:
            out.close()
    with open(tpath) as f:
        last = [ln for ln in f.read().splitlines() if ln.strip()][-1]
    os.unlink(tpath)
    if r.returncode != 0:
        raise RuntimeError(f"exit {r.returncode}: {r.stderr.strip()[-800:]}")
    _, rss_kb = last.split()
    return wall, int(rss_kb) / 1024.0, (None if stdout_path else r.stdout)


def parse_cliq_json(path):
    """Reads CLIQ's --json output without building 2^n Python objects.

    At 24 qubits the file is 1.2 GB. Splitting it into Python strings took ~6 GB, which pushed
    the machine into swap and slowed the timed repeats that followed; this keeps the peak to
    about two copies of the bytes plus the array."""
    import gc
    import numpy as np
    with open(path, "rb") as f:
        text = f.read()
    a = text.index(b'"statevector": [') + len(b'"statevector": [')
    b = text.index(b'],\n  "probabilities"', a)
    body = text[a:b].translate(None, b"[] \n")
    flat = np.fromstring(body, dtype=float, sep=",")
    del body
    sv = flat[0::2] + 1j * flat[1::2]
    del flat
    energy = None
    k = text.find(b'"expectations"')
    if k >= 0:
        tail = json.loads("{" + text[k:].decode().rstrip().rstrip("}") + "}")
        energy = tail["expectations"][0]["value"]
    del text
    gc.collect()
    return sv, energy


def compare(ref, got, workload):
    import numpy as np
    if workload == "vqe":
        return {"energy_abs_diff": float(abs(ref[0] - got[0]))}
    fid = float(abs(np.vdot(ref, got)) ** 2)
    # amplitude difference after removing any global phase
    k = int(np.argmax(abs(ref)))
    phase = got[k] / ref[k] if abs(ref[k]) > 0 else 1.0
    phase = phase / abs(phase) if abs(phase) > 0 else 1.0
    return {"fidelity": fid, "max_abs_diff": float(np.max(abs(got - phase * ref)))}


def tolerance(tool, workload):
    # qsim computes in single precision (complex64); everything else in double
    if workload == "vqe":
        return 1e-4 if tool == "qsim" else 1e-8
    return 1e-5 if tool == "qsim" else 1e-10


def machine_info(cliq):
    info = {"platform": platform.platform(), "python": sys.version.split()[0]}
    try:
        for ln in open("/proc/cpuinfo"):
            if ln.startswith("model name"):
                info["cpu"] = ln.split(":", 1)[1].strip()
                break
        info["logical_cpus"] = os.cpu_count()
        for ln in open("/proc/meminfo"):
            if ln.startswith("MemTotal"):
                info["ram_gb"] = round(int(ln.split()[1]) / 1024 / 1024, 1)
    except OSError:
        pass
    for cmd, key in (([cliq, "--version"], "cliq"), (["rustc", "--version"], "rustc")):
        try:
            info[key] = subprocess.run(cmd, capture_output=True, text=True).stdout.strip()
        except OSError:
            info[key] = None
    from importlib.metadata import version, PackageNotFoundError
    for pkg in ("qiskit", "qiskit-aer", "cirq-core", "qsimcirq", "qulacs", "numpy"):
        try:
            info[pkg] = version(pkg)
        except PackageNotFoundError:
            info[pkg] = None
    return info


def median(xs):
    return statistics.median(xs) if xs else None


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    sub = ap.add_subparsers(dest="cmd")
    w = sub.add_parser("worker", help="(internal) run one Python tool on one QASM file")
    w.add_argument("--tool", required=True)
    w.add_argument("--workload", default="ghz")
    w.add_argument("--qasm")
    w.add_argument("--result")
    w.add_argument("--threads", type=int, default=1)
    w.add_argument("--qulacs-loader", default="qiskit", choices=["native", "qiskit"])
    w.add_argument("--import-only", action="store_true")

    ap.add_argument("--tools", default=",".join(TOOLS))
    ap.add_argument("--workloads", default=",".join(WORKLOADS))
    ap.add_argument("--qubits", default=",".join(map(str, DEFAULT_QUBITS)))
    ap.add_argument("--repeats", type=int, default=3)
    ap.add_argument("--threads", type=int, default=1,
                    help="threads for every tool (OMP_NUM_THREADS etc.); default 1")
    ap.add_argument("--cpus", default="4",
                    help="logical CPUs to pin every run to (taskset -c); '' = no pinning")
    ap.add_argument("--timeout", type=float, default=180.0,
                    help="seconds per run; a tool that times out skips larger sizes")
    ap.add_argument("--out", default=os.path.join(HERE, "results"))
    ap.add_argument("--cliq", default=DEFAULT_CLIQ)
    ap.add_argument("--merge", action="store_true",
                    help="keep the rows of tools not run now from OUT/results.json")
    args = ap.parse_args()
    if args.cmd == "worker":
        return worker(args)

    import numpy as np

    global CPUS
    CPUS = args.cpus or None
    tools = args.tools.split(",")
    workloads = args.workloads.split(",")
    sizes = [int(x) for x in args.qubits.split(",")]
    os.makedirs(args.out, exist_ok=True)
    qdir = os.path.join(args.out, "qasm")
    os.makedirs(qdir, exist_ok=True)
    scratch = tempfile.mkdtemp(prefix="cliq-bench-")
    env = thread_env(args.threads)
    py = sys.executable
    me = os.path.abspath(__file__)

    info = machine_info(args.cliq)
    try:
        info["cliq_commit"] = subprocess.run(
            ["git", "-C", os.path.dirname(os.path.abspath(args.cliq)), "rev-parse", "--short",
             "HEAD"], capture_output=True, text=True).stdout.strip() or None
    except OSError:
        info["cliq_commit"] = None
    info["threads"] = args.threads
    info["cpus"] = args.cpus
    info["repeats"] = args.repeats
    info["timeout_s"] = args.timeout
    print(json.dumps(info, indent=2), flush=True)

    # ---- process start / import overhead, measured on their own
    overhead = {}
    for name, cmd in [("python -c pass", [py, "-c", "pass"]),
                      ("cliq --version", [args.cliq, "--version"]),
                      ("cliq prompt, exit", [args.cliq, os.path.join(qdir, "ghz_4.qasm")])] + \
                     [(f"import {t}", [py, me, "worker", "--tool", t, "--import-only"])
                      for t in tools if not t.startswith("cliq")]:
        if name == "cliq prompt, exit" and not os.path.exists(cmd[1]):
            with open(cmd[1], "w") as f:
                f.write(QASM["ghz"](4))
        walls, rss, inner = [], [], []
        for _ in range(5):
            wall, mb, out = timed(cmd, env, 120,
                                  stdin_text="exit\n" if "prompt" in name else None)
            walls.append(wall)
            rss.append(mb)
            if out and out.strip().startswith("{"):
                inner.append(json.loads(out)["import_s"])
        overhead[name] = {"wall_s": median(walls), "max_rss_mb": median(rss),
                          "import_s": median(inner)}
        print(f"overhead {name:22s} wall {median(walls):.3f}s rss {median(rss):.0f} MB",
              flush=True)

    # ---- Qulacs' own QASM converter: which workloads can it load?
    qulacs_loader = {}
    if "qulacs" in tools:
        for wl in workloads:
            path = os.path.join(scratch, f"probe_{wl}.qasm")
            with open(path, "w") as f:
                f.write(QASM[wl](4))
            try:
                timed([py, me, "worker", "--tool", "qulacs", "--workload", wl, "--qasm", path,
                       "--qulacs-loader", "native", "--result",
                       os.path.join(scratch, "probe_q.npy")], env, 60)
                timed([py, me, "worker", "--tool", "qiskit-aer", "--workload", wl, "--qasm",
                       path, "--result", os.path.join(scratch, "probe_a.npy")], env, 60)
                c = compare(np.load(os.path.join(scratch, "probe_a.npy")),
                            np.load(os.path.join(scratch, "probe_q.npy")), wl)
                ok = (c.get("energy_abs_diff", 0) < 1e-8 and c.get("fidelity", 1) > 1 - 1e-10)
                qulacs_loader[wl] = "native" if ok else "qiskit"
                note = "loads and agrees" if ok else f"loads but disagrees {c}"
            except Exception as e:  # noqa: BLE001
                qulacs_loader[wl] = "qiskit"
                note = f"fails: {str(e).splitlines()[-1][:200]}"
            print(f"qulacs native converter on {wl}: {note}", flush=True)
            info.setdefault("qulacs_native_converter", {})[wl] = note

    rows = []
    for wl in workloads:
        for tool in tools:
            dead = None  # set once this tool times out or fails at a smaller size
            for n in sizes:
                qpath = os.path.join(qdir, f"{wl}_{n}.qasm")
                if not os.path.exists(qpath):
                    with open(qpath, "w") as f:
                        f.write(QASM[wl](n))
                row = {"workload": wl, "tool": tool, "qubits": n, "status": "ok",
                       "loader": None, "wall_s": [], "max_rss_mb": [], "import_s": [],
                       "load_s": [], "sim_s": []}
                if dead:
                    row["status"] = f"skipped ({dead} at fewer qubits)"
                    rows.append(row)
                    print(f"{wl:7s} {tool:10s} n={n:2d} {row['status']}", flush=True)
                    continue
                res_path = os.path.join(scratch, f"{wl}_{n}_{tool}.npy")
                for rep in range(args.repeats):
                    try:
                        if tool == "cliq":
                            row["loader"] = "cliq (prompt: frun)"
                            script = "frun\n"
                            if wl == "vqe":
                                script += f"expect {tfim_cliq(n)}\n"
                            wall, mb, out = timed([args.cliq, qpath], env, args.timeout,
                                                  stdin_text=script + "exit\n")
                            row["sim_s"].append(parse_frun_ms(out))
                            if rep == 0:
                                if wl == "vqe":
                                    energy, _ = parse_cliq_expect(out)
                                    np.save(res_path, np.array([energy]))
                                else:
                                    # untimed second process: the check observables
                                    _, _, chk = timed(
                                        [args.cliq, qpath], env, args.timeout,
                                        stdin_text=f"frun\nexpect {pauli_cliq(check_terms(n))}"
                                                   "\nexit\n")
                                    np.save(res_path, np.array(parse_cliq_expect(chk)[1]))
                        elif tool == "cliq-json-nostate":
                            row["loader"] = "cliq --json --no-state"
                            cmd = [args.cliq, qpath, "--json", "--no-state", "--bit-order",
                                   "q0-right"]
                            if wl == "vqe":
                                cmd += ["--expect", tfim_cliq(n)]
                            wall, mb, out = timed(cmd, env, args.timeout)
                            row["out_bytes"] = len(out.encode())
                            if rep == 0:
                                if wl == "vqe":
                                    vals = [json.loads(out)["expectations"][0]["value"]]
                                else:
                                    # untimed second process: the check observables
                                    _, _, chk = timed(
                                        cmd + ["--expect", pauli_cliq(check_terms(n))], env,
                                        args.timeout)
                                    vals = [t["value"] for t in
                                            json.loads(chk)["expectations"][0]["terms"]]
                                np.save(res_path, np.array(vals))
                        elif tool == "cliq-json":
                            row["loader"] = "cliq --json"
                            cmd = [args.cliq, qpath, "--json", "--bit-order", "q0-right"]
                            if wl == "vqe":
                                cmd += ["--expect", tfim_cliq(n)]
                            jpath = os.path.join(scratch, "cliq_out.json")
                            wall, mb, _ = timed(cmd, env, args.timeout, stdout_path=jpath)
                            if rep == 0:
                                sv, energy = parse_cliq_json(jpath)
                                np.save(res_path, np.array([energy]) if wl == "vqe" else sv)
                            row["out_bytes"] = os.path.getsize(jpath)
                            os.unlink(jpath)
                        else:
                            ld = qulacs_loader.get(wl, "qiskit") if tool == "qulacs" else \
                                ("cirq.contrib.qasm_import" if tool in ("cirq", "qsim")
                                 else "qiskit.qasm2")
                            row["loader"] = "qiskit.qasm2 -> qulacs gates" if ld == "qiskit" \
                                and tool == "qulacs" else ("qulacs.converter" if ld == "native"
                                                           else ld)
                            cmd = [py, me, "worker", "--tool", tool, "--workload", wl,
                                   "--qasm", qpath, "--threads", str(args.threads),
                                   "--qulacs-loader", qulacs_loader.get(wl, "qiskit")]
                            if rep == 0:
                                cmd += ["--result", res_path]
                            wall, mb, out = timed(cmd, env, args.timeout)
                            inner = json.loads(out.strip().splitlines()[-1])
                            for k in ("import_s", "load_s", "sim_s"):
                                row[k].append(inner[k])
                        row["wall_s"].append(wall)
                        row["max_rss_mb"].append(mb)
                    except subprocess.TimeoutExpired:
                        row["status"] = f"timeout (>{args.timeout:.0f}s)"
                        dead = "timed out"
                        break
                    except Exception as e:  # noqa: BLE001
                        row["status"] = "error: " + str(e).strip().splitlines()[-1][:300]
                        dead = "failed"
                        break
                rows.append(row)
                if row["status"] == "ok":
                    print(f"{wl:7s} {tool:10s} n={n:2d} wall {median(row['wall_s']):8.3f}s "
                          f"sim {median(row['sim_s']) or float('nan'):8.3f}s "
                          f"rss {median(row['max_rss_mb']):7.0f} MB", flush=True)
                else:
                    print(f"{wl:7s} {tool:10s} n={n:2d} {row['status']}", flush=True)

        # correctness for this workload: everyone against Qiskit Aer
        for n in sizes:
            ref_path = os.path.join(scratch, f"{wl}_{n}_qiskit-aer.npy")
            ref = np.load(ref_path) if os.path.exists(ref_path) else None
            for row in rows:
                if row["workload"] != wl or row["qubits"] != n:
                    continue
                p = os.path.join(scratch, f"{wl}_{n}_{row['tool']}.npy")
                if ref is None or not os.path.exists(p):
                    continue
                got = np.load(p)
                if row["tool"] in ("cliq", "cliq-json-nostate") and wl != "vqe":
                    want = np.array(pauli_values(ref, check_terms(n)))
                    if got.shape != want.shape:
                        c = {"check_max_abs_diff": float("inf")}
                    else:
                        c = {"check_max_abs_diff": float(np.max(np.abs(got - want)))}
                    row.update(c)
                    row["agrees"] = bool(c["check_max_abs_diff"] <= 1e-10)
                    if not row["agrees"]:
                        print(f"DISAGREEMENT {wl} n={n} {row['tool']}: {c}", flush=True)
                    continue
                c = compare(ref, got, wl)
                if wl == "vqe":
                    row["energy"] = float(got[0])
                row.update(c)
                err = c.get("energy_abs_diff", 1 - c.get("fidelity", 1))
                if wl != "vqe":
                    err = max(err, c["max_abs_diff"])
                row["agrees"] = bool(err <= tolerance(row["tool"], wl))
                if not row["agrees"]:
                    print(f"DISAGREEMENT {wl} n={n} {row['tool']}: {c}", flush=True)
            for f in os.listdir(scratch):
                if f.startswith(f"{wl}_{n}_"):
                    os.unlink(os.path.join(scratch, f))

    shutil.rmtree(scratch, ignore_errors=True)

    for row in rows:
        for k in ("wall_s", "max_rss_mb", "import_s", "load_s", "sim_s"):
            row[k + "_median"] = median([x for x in row[k] if x is not None])
    old_path = os.path.join(args.out, "results.json")
    if args.merge and os.path.exists(old_path):
        with open(old_path) as f:
            old = json.load(f)
        kept = [r for r in old["runs"] if r["tool"] not in tools]
        rows = kept + rows
        order = {t: i for i, t in enumerate(TOOLS)}
        wls = {w: i for i, w in enumerate(WORKLOADS)}
        rows.sort(key=lambda r: (wls.get(r["workload"], 99), order.get(r["tool"], 99),
                                 r["qubits"]))
        overhead = {**old.get("overhead", {}), **overhead}
        prev = old.get("machine", {})
        info = {**prev, **info, "merged": sorted({r["tool"] for r in kept})}
    with open(os.path.join(args.out, "results.json"), "w") as f:
        json.dump({"machine": info, "overhead": overhead, "runs": rows}, f, indent=1)
    cols = ["workload", "tool", "qubits", "status", "loader", "wall_s_median",
            "sim_s_median", "load_s_median", "import_s_median", "max_rss_mb_median",
            "fidelity", "max_abs_diff", "check_max_abs_diff", "energy", "energy_abs_diff",
            "agrees", "out_bytes"]
    with open(os.path.join(args.out, "results.csv"), "w") as f:
        f.write(",".join(cols) + "\n")
        for row in rows:
            vals = []
            for c in cols:
                v = row.get(c)
                vals.append("" if v is None else (f"{v:.6g}" if isinstance(v, float) else
                                                  str(v).replace(",", ";")))
            f.write(",".join(vals) + "\n")
    print(f"wrote {args.out}/results.json and results.csv", flush=True)


if __name__ == "__main__":
    main()
