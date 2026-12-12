"""Cross-check `--backend stabilizer` and `--backend mps` against Qiskit (and Stim when installed).

1. Stabilizer: random Clifford circuits (h s sdg x y z sx sxdg cx cz cy swap iswap) given as
   OpenQASM 2. For random Pauli sums the CLIQ value must equal Qiskit's
   `Statevector.expectation_value` and `StabilizerState.expectation_value`; every stabilizer
   generator CLIQ prints must have expectation +1 in Qiskit's state; shot counts only use
   outcomes with probability > 0 in Qiskit's state, and their frequencies follow it (6 sigma).
   With Stim installed the same circuits go through `stim.TableauSimulator` and the
   stabilizer generators are compared as groups.
2. MPS: random circuits with T, rx, ry, rz, cx, cz, ccx, swap on arbitrary (not adjacent)
   qubits. With no truncation the state vector must equal Qiskit's to 1e-9 including the
   global phase, expectations equal Qiskit's. With a bond-dimension limit, CLIQ's real
   infidelity against Qiskit's exact state is compared with Aer's MPS method at the same limit
   (both are printed; each must be below 1 and CLIQ's reported truncation error must be of
   the same order as its real infidelity).

Usage (from the repository root, after `cargo build --release`):

    python3 experiments/backend_qiskit_check.py [path/to/cliq] [circuits]
"""

import json
import math
import os
import random
import subprocess
import sys
import tempfile

import numpy as np
import qiskit.qasm2
from qiskit import QuantumCircuit
from qiskit.quantum_info import SparsePauliOp, Statevector, StabilizerState, Pauli

CLIQ = sys.argv[1] if len(sys.argv) > 1 else "my-maven-project/rust/app/target/release/cliq"
COUNT = int(sys.argv[2]) if len(sys.argv) > 2 else 100
DIR = tempfile.mkdtemp()


def cliq(qc, *args):
    path = os.path.join(DIR, "c.qasm")
    with open(path, "w") as f:
        f.write(qiskit.qasm2.dumps(qc))
    out = subprocess.run([CLIQ, path, "--json", "--bit-order", "q0-right", *args], capture_output=True, text=True)
    if out.returncode != 0:
        raise RuntimeError(out.stderr)
    return json.loads(out.stdout)


def clifford_circuit(rng, n):
    qc = QuantumCircuit(n)
    for _ in range(rng.randint(5, 60)):
        k = rng.random()
        if k < 0.5 or n == 1:
            getattr(qc, rng.choice(["h", "s", "sdg", "x", "y", "z", "sx", "sxdg"]))(rng.randrange(n))
        else:
            a, b = rng.sample(range(n), 2)
            g = rng.choice(["cx", "cz", "cy", "swap", "iswap"])
            getattr(qc, g)(a, b)
    return qc


def general_circuit(rng, n):
    qc = QuantumCircuit(n)
    for _ in range(rng.randint(10, 50)):
        k = rng.random()
        if k < 0.4 or n < 3:
            g = rng.choice(["h", "t", "rx", "ry", "rz"])
            q = rng.randrange(n)
            if g in ("rx", "ry", "rz"):
                getattr(qc, g)(rng.uniform(0, 6), q)
            else:
                getattr(qc, g)(q)
        elif k < 0.8:
            a, b = rng.sample(range(n), 2)
            getattr(qc, rng.choice(["cx", "cz", "swap"]))(a, b)
        else:
            qc.ccx(*rng.sample(range(n), 3))
    return qc


def random_label(rng, n):
    return "".join(rng.choice("IXYZ") for _ in range(n))


def check_stabilizer(rng, trials):
    worst = 0.0
    try:
        import stim  # noqa: F401
        have_stim = True
    except ImportError:
        have_stim = False
    for t in range(trials):
        n = rng.randint(2, 9)
        qc = clifford_circuit(rng, n)
        sv = Statevector(qc)
        st = StabilizerState(qc)
        labels = [random_label(rng, n) for _ in range(4)]
        obs = " + ".join(f"{c}*{l}" for l, c in zip(labels, [0.5, -1.25, 2.0, 0.75]))
        j = cliq(qc, "--backend", "stabilizer", "--shots", "300", "--seed", str(t), "--expect", obs)
        want = sv.expectation_value(SparsePauliOp(labels, [0.5, -1.25, 2.0, 0.75])).real
        also = sum(c * st.expectation_value(Pauli(l)).real for l, c in zip(labels, [0.5, -1.25, 2.0, 0.75]))
        got = j["expectations"][0]["value"]
        worst = max(worst, abs(got - want), abs(got - also))
        assert abs(got - want) < 1e-9 and abs(got - also) < 1e-9, (t, got, want, also)
        # generators: each must be a +1 eigen-operator of Qiskit's state
        for g in j["stabilizers"]:
            sign = -1 if g[0] == "-" else 1
            e = sv.expectation_value(Pauli(g[1:])).real * sign
            assert abs(e - 1) < 1e-9, (t, g, e)
        # shots
        probs = sv.probabilities()
        total = sum(j["counts"].values())
        for bits, c in j["counts"].items():
            p = probs[int(bits, 2)]
            assert p > 1e-12, (t, bits, "impossible outcome")
            assert abs(c - p * total) < 6 * math.sqrt(max(p * (1 - p) * total, 1)), (t, bits, c, p)
        if have_stim:
            import stim
            sim = stim.TableauSimulator()
            for inst in qc.data:
                name = inst.operation.name
                qs = [qc.find_bit(q).index for q in inst.qubits]
                m = {"h": "H", "s": "S", "sdg": "S_DAG", "x": "X", "y": "Y", "z": "Z", "sx": "SQRT_X", "sxdg": "SQRT_X_DAG",
                     "cx": "CX", "cz": "CZ", "cy": "CY", "swap": "SWAP", "iswap": "ISWAP"}[name]
                sim.do(stim.Circuit(f"{m} {' '.join(map(str, qs))}"))
            for g in j["stabilizers"]:
                ps = stim.PauliString(g[1:][::-1] if False else g[1:][::-1])  # Qiskit order: rightmost is qubit 0
                if g[0] == "-":
                    ps = -ps
                assert sim.peek_observable_expectation(ps) == 1, (t, g)
    print(f"stabilizer: {trials} circuits, largest expectation difference {worst:.2e}"
          + ("" if have_stim else " (Stim not installed: Stim comparison skipped)"))


def check_mps(rng, trials):
    worst = 0.0
    for t in range(trials):
        n = rng.randint(3, 9)
        qc = general_circuit(rng, n)
        exact = Statevector(qc)
        j = cliq(qc, "--backend", "mps", "--bond-dim", "1024", "--cutoff", "0")
        got = np.array([complex(a, b) for a, b in j["statevector"]])
        d = np.max(np.abs(got - exact.data))
        worst = max(worst, d)
        assert d < 1e-9, (t, d)
        labels = [random_label(rng, n) for _ in range(3)]
        obs = " + ".join(f"{c}*{l}" for l, c in zip(labels, [0.5, -1.25, 2.0]))
        j = cliq(qc, "--backend", "mps", "--expect", obs)
        want = exact.expectation_value(SparsePauliOp(labels, [0.5, -1.25, 2.0])).real
        assert abs(j["expectations"][0]["value"] - want) < 1e-9
    print(f"mps: {trials} circuits, largest amplitude difference {worst:.2e}")


def check_truncation(rng, trials):
    from qiskit_aer import AerSimulator
    rows = []
    for t in range(trials):
        n = 10
        qc = QuantumCircuit(n)
        for _ in range(4):
            for q in range(n):
                qc.ry(rng.uniform(0.3, 2.8), q)
                qc.rz(rng.uniform(0, 3), q)
            for q in range(rng.randint(0, 1), n - 1, 2):
                qc.cx(q, q + 1)
        exact = Statevector(qc)
        for chi in (2, 4, 8):
            j = cliq(qc, "--backend", "mps", "--bond-dim", str(chi))
            got = np.array([complex(a, b) for a, b in j["statevector"]])
            infid = 1 - abs(np.vdot(exact.data, got)) ** 2
            qa = qc.copy()
            qa.save_statevector()
            sim = AerSimulator(method="matrix_product_state", matrix_product_state_max_bond_dimension=chi,
                               matrix_product_state_truncation_threshold=1e-16)
            av = np.array(sim.run(qa, shots=1).result().data(0)["statevector"])
            av = av / np.linalg.norm(av)
            aer_infid = 1 - abs(np.vdot(exact.data, av)) ** 2
            rows.append((chi, infid, j["truncation_error"], aer_infid))
            assert j["max_bond"] <= chi
            assert infid < 1.0 and aer_infid < 1.0
            assert infid <= 3 * j["truncation_error"] + 1e-9, (t, chi, infid, j["truncation_error"])
    for chi in (2, 4, 8):
        sel = [r for r in rows if r[0] == chi]
        print(f"mps bond {chi}: mean infidelity {np.mean([r[1] for r in sel]):.4f}, mean reported truncation error {np.mean([r[2] for r in sel]):.4f}, Aer MPS infidelity {np.mean([r[3] for r in sel]):.4f}")


if __name__ == "__main__":
    rng = random.Random(2026)
    check_stabilizer(rng, COUNT)
    check_mps(rng, COUNT)
    try:
        check_truncation(rng, max(5, COUNT // 10))
    except ImportError as e:
        print("truncation check skipped:", e)
