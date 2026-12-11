"""Cross-check `cliq --expect` and the `--json` marginals against Qiskit.

For random circuits over Qiskit's standard gates and random Pauli sums:

1. The observable is given to CLIQ twice, as compact Qiskit-order strings with
   `--bit-order q0-right` (`0.3*XIZ`) and as indexed factors (`0.3*X2 Z0`), and both values
   must equal `Statevector(circuit).expectation_value(SparsePauliOp(...))`.
2. `marginals` (per-qubit probabilities) must equal Qiskit's `probabilities([q])`, and the
   `subset` distribution over two qubits must equal `probabilities([a, b])`.

Usage (from the repository root, after `cargo build --release`):

    python3 experiments/expect_qiskit_check.py [path/to/cliq] [circuits]
"""

import json
import os
import random
import subprocess
import sys
import tempfile

import numpy as np
import qiskit.qasm2
from qiskit.quantum_info import SparsePauliOp, Statevector

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from qasm_qiskit_check import random_circuit  # noqa: E402

CLIQ = sys.argv[1] if len(sys.argv) > 1 else "my-maven-project/rust/app/target/release/cliq"
COUNT = int(sys.argv[2]) if len(sys.argv) > 2 else 200


def random_observable(rng, n):
    terms = []
    for _ in range(rng.randint(1, 5)):
        label = "".join(rng.choice("IXYZ") for _ in range(n))
        terms.append((label, round(rng.uniform(-2, 2), 6)))
    return terms


def compact(terms):
    return " + ".join(f"{c!r}*{label}" for label, c in terms)


def indexed(terms, n):
    out = []
    for label, c in terms:
        # Qiskit's label: the rightmost letter is qubit 0
        factors = [f"{p}{n - 1 - k}" for k, p in enumerate(label) if p != "I"]
        out.append(f"{c!r}*" + ("*".join(factors) if factors else "I"))
    return " + ".join(out)


def main():
    rng = random.Random(7)
    worst = 0.0
    with tempfile.TemporaryDirectory() as tmp:
        path = os.path.join(tmp, "c.qasm")
        for k in range(COUNT):
            n = rng.randint(1, 5)
            qc = random_circuit(rng, n, rng.randint(1, 25))
            with open(path, "w") as f:
                f.write(qiskit.qasm2.dumps(qc))
            terms = random_observable(rng, n)
            a, b = (rng.sample(range(n), 2) if n >= 2 else (0, 0))
            args = [CLIQ, path, "--json", "--bit-order", "q0-right",
                    "--expect", compact(terms), "--expect", indexed(terms, n)]
            if n >= 2:
                args += ["--qubits", f"{a},{b}"]
            out = json.loads(subprocess.run(args, capture_output=True, text=True, check=True).stdout)
            sv = Statevector(qc)
            want = sv.expectation_value(SparsePauliOp.from_list(terms)).real
            for e in out["expectations"]:
                worst = max(worst, abs(e["value"] - want))
            for q in range(n):
                worst = max(worst, np.max(np.abs(np.array(out["marginals"][q]) - sv.probabilities([q]))))
            if n >= 2:
                # Qiskit's probabilities([a, b]) index: bit 0 is qubit a. CLIQ's subset in
                # q0-right order puts the first listed qubit rightmost, the same layout.
                got = np.array(out["subset"]["probabilities"])
                worst = max(worst, np.max(np.abs(got - sv.probabilities([a, b]))))
            if worst > 1e-12:
                sys.exit(f"circuit {k}: difference {worst:.3e}\n{qiskit.qasm2.dumps(qc)}\n{terms}")
    print(f"{COUNT} circuits: expectation values, marginals and subsets match Qiskit (max difference {worst:.1e})")


if __name__ == "__main__":
    main()
