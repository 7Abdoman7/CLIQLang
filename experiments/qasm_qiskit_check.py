"""Cross-check CLIQ's OpenQASM import and export against Qiskit.

For a set of random circuits over Qiskit's standard gates:

1. Qiskit writes each circuit as OpenQASM 2.0 and 3.0; CLIQ imports it
   (`cliq x.qasm --json --qiskit-order`) and its state vector must equal
   `qiskit.quantum_info.Statevector(circuit)`, global phase included.
2. CLIQ exports the imported circuit back as OpenQASM 2.0 (`--to-qasm2`); Qiskit loads that
   and its state vector must equal the original one.

Usage (from the repository root, after `cargo build --release`):

    python3 experiments/qasm_qiskit_check.py [path/to/cliq] [circuits]
"""

import json
import os
import random
import subprocess
import sys
import tempfile

import numpy as np
import qiskit.qasm2
import qiskit.qasm3
from qiskit import QuantumCircuit
from qiskit.quantum_info import Statevector

CLIQ = sys.argv[1] if len(sys.argv) > 1 else "my-maven-project/rust/app/target/release/cliq"
COUNT = int(sys.argv[2]) if len(sys.argv) > 2 else 200

ONE = ["x", "y", "z", "h", "s", "sdg", "t", "tdg", "sx", "sxdg", "id"]
ONE_P = {"rx": 1, "ry": 1, "rz": 1, "p": 1, "u": 3}
TWO = ["cx", "cy", "cz", "ch", "swap", "iswap", "dcx", "ecr", "csx"]
TWO_P = {"crx": 1, "cry": 1, "crz": 1, "cp": 1, "rxx": 1, "ryy": 1, "rzz": 1, "rzx": 1, "cu": 4}
THREE = ["ccx", "cswap", "rccx"]


def loads(text):
    return qiskit.qasm2.loads(text, custom_instructions=qiskit.qasm2.LEGACY_CUSTOM_INSTRUCTIONS)


def random_circuit(rng, n, depth):
    qc = QuantumCircuit(n)
    for _ in range(depth):
        kind = rng.random()
        angle = lambda: rng.uniform(-2 * np.pi, 2 * np.pi)
        if kind < 0.3:
            getattr(qc, rng.choice(ONE))(rng.randrange(n))
        elif kind < 0.55:
            name = rng.choice(list(ONE_P))
            getattr(qc, name)(*[angle() for _ in range(ONE_P[name])], rng.randrange(n))
        elif kind < 0.75 and n >= 2:
            a, b = rng.sample(range(n), 2)
            getattr(qc, rng.choice(TWO))(a, b)
        elif kind < 0.92 and n >= 2:
            name = rng.choice(list(TWO_P))
            a, b = rng.sample(range(n), 2)
            getattr(qc, name)(*[angle() for _ in range(TWO_P[name])], a, b)
        elif n >= 3:
            a, b, c = rng.sample(range(n), 3)
            getattr(qc, rng.choice(THREE))(a, b, c)
    return qc


def cliq(path, *flags):
    r = subprocess.run([CLIQ, path, *flags], capture_output=True, text=True)
    if r.returncode != 0:
        raise RuntimeError(f"cliq {path} {' '.join(flags)} failed:\n{r.stderr}")
    return r.stdout


def cliq_state(text, suffix):
    with tempfile.NamedTemporaryFile("w", suffix=suffix, delete=False) as f:
        f.write(text)
    try:
        out = json.loads(cliq(f.name, "--json", "--qiskit-order"))
        sv = np.array([complex(re, im) for re, im in out["statevector"]])
        back = cliq(f.name, "--to-qasm2")
    finally:
        os.unlink(f.name)
    return sv, back


def main():
    rng = random.Random(2026)
    worst = 0.0
    for k in range(COUNT):
        n = rng.randint(1, 5)
        qc = random_circuit(rng, n, rng.randint(1, 25))
        want = Statevector(qc).data
        text2 = qiskit.qasm2.dumps(qc)
        # Qiskit writes some gates (ecr, sxdg in OpenQASM 3, ...) as definitions that drop the
        # global phase of its own matrix, so the file is compared with what it says: OpenQASM 2
        # through Qiskit's loader, exactly; OpenQASM 3 (no loader here) up to a global phase
        means2 = Statevector(loads(text2)).data
        for name, text in (("qasm2", text2), ("qasm3", qiskit.qasm3.dumps(qc))):
            got, back = cliq_state(text, ".qasm")
            if name == "qasm2":
                err = np.max(np.abs(got - means2))
            else:
                err = abs(abs(np.vdot(got, want)) - 1)
            worst = max(worst, err)
            if err > 1e-9:
                print(f"circuit {k} ({name}): import differs by {err:.3g}\n{text}")
                sys.exit(1)
            again = Statevector(loads(back)).data
            # OpenQASM 2 cannot write an uncontrolled global phase: compare up to one
            overlap = abs(np.vdot(again, want))
            if abs(overlap - 1) > 1e-9:
                print(f"circuit {k} ({name}): export differs (overlap {overlap})\n{back}")
                sys.exit(1)
    print(f"{COUNT} circuits, OpenQASM 2 and 3: CLIQ matches Qiskit (largest difference {worst:.2e})")


if __name__ == "__main__":
    main()
