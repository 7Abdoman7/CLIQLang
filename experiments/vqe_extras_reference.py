"""Reference values for the VQE extras tests (ADR-059): UCCSD, QAOA and OpenFermion import.

Needs OpenFermion, openfermionpyscf, pyscf, Qiskit and SciPy. Writes into
my-maven-project/rust/app/tests/fixtures/:
  h2.of, lih_cas.of, lih.of   the JW Hamiltonians as OpenFermion prints them (str(QubitOperator))
  vqe_extras.json             FCI energies (in the N-electron sector), UCCSD energies at fixed
                              angles, QAOA energies at fixed angles and the best p=1,2 energies

Every UCCSD energy is computed twice, with OpenFermion + SciPy (expm of the fermionic
generator) and with Qiskit (PauliEvolutionGate + Statevector), and the script stops if they
differ by more than 1e-10. Every QAOA energy is computed with Qiskit's QAOAAnsatz and with a
NumPy simulator that is then used to find the best energy for each p.
"""
import itertools, json, os, sys
import numpy as np
from scipy.linalg import expm
from scipy.optimize import minimize
from scipy.sparse.linalg import expm_multiply
from openfermion import (FermionOperator, MolecularData, get_fermion_operator, hermitian_conjugated,
                         jordan_wigner)
from openfermion.linalg import get_sparse_operator
from openfermionpyscf import run_pyscf
from qiskit import QuantumCircuit
from qiskit.circuit.library import PauliEvolutionGate, QAOAAnsatz
from qiskit.quantum_info import SparsePauliOp, Statevector

OUT = os.path.join(os.path.dirname(__file__), "..", "my-maven-project", "rust", "app", "tests", "fixtures")
os.makedirs(OUT, exist_ok=True)
rng = np.random.default_rng(2026)


def excitations(electrons, qubits):
    occ, virt = list(range(electrons)), list(range(electrons, qubits))
    out = [((i,), (a,)) for i in occ for a in virt if i % 2 == a % 2]
    for i, j in itertools.combinations(occ, 2):
        for a, b in itertools.combinations(virt, 2):
            if i % 2 + j % 2 == a % 2 + b % 2:
                out.append(((i, j), (a, b)))
    return out


def generator(ex):
    frm, to = ex
    ops = tuple((a, 1) for a in to) + tuple((i, 0) for i in reversed(frm))
    t = FermionOperator(ops)
    return t - hermitian_conjugated(t)


def sector_ground(h_qubit, n, electrons):
    mat = get_sparse_operator(h_qubit, n_qubits=n).toarray()
    idx = [i for i in range(1 << n) if bin(i).count("1") == electrons]
    return float(np.linalg.eigvalsh(mat[np.ix_(idx, idx)])[0])


def to_sparse_pauli(qop, n):
    labels, coeffs = [], []
    for term, c in qop.terms.items():
        s = ["I"] * n
        for q, p in term:
            s[n - 1 - q] = p
        labels.append("".join(s))
        coeffs.append(c)
    return SparsePauliOp(labels, coeffs)


def uccsd_checks(name, h_qubit, n, electrons, count=3):
    exs = excitations(electrons, n)
    gens = [get_sparse_operator(generator(e), n_qubits=n) for e in exs]
    qgens = [to_sparse_pauli(jordan_wigner(1j * generator(e)), n) for e in exs]
    hf = 0
    for q in range(electrons):
        hf |= 1 << (n - 1 - q)
    ham_sparse = get_sparse_operator(h_qubit, n_qubits=n)
    ham_qiskit = to_sparse_pauli(h_qubit, n)
    checks = []
    for _ in range(count):
        theta = [float(x) for x in rng.uniform(-0.6, 0.6, len(exs))]
        psi = np.zeros(1 << n, complex)
        psi[hf] = 1
        for g, t in zip(gens, theta):
            psi = expm_multiply(t * g, psi)
        e_of = float(np.real(psi.conj() @ (ham_sparse @ psi)))
        qc = QuantumCircuit(n)
        for q in range(electrons):
            qc.x(q)
        for g, t in zip(qgens, theta):
            qc.append(PauliEvolutionGate(g, time=t), range(n))
        e_qk = float(Statevector(qc.decompose(reps=3) if n > 8 else qc).expectation_value(ham_qiskit).real)
        assert abs(e_of - e_qk) < 1e-10, (name, e_of, e_qk)
        checks.append({"theta": theta, "energy": e_of})
    return {"knobs": len(exs), "checks": checks}


def molecule(geometry, name, **kw):
    m = MolecularData(geometry, "sto-3g", 1, 0, filename=os.path.join("/tmp", name))
    m = run_pyscf(m, run_fci=True)
    return m


def write_of(path, qop):
    with open(os.path.join(OUT, path), "w") as f:
        f.write(str(qop))


data = {"molecules": {}, "qaoa": []}

h2 = molecule([("H", (0, 0, 0)), ("H", (0, 0, 0.74))], "h2")
hq = jordan_wigner(get_fermion_operator(h2.get_molecular_hamiltonian()))
write_of("h2.of", hq)
fci = sector_ground(hq, 4, 2)
assert abs(fci - h2.fci_energy) < 1e-9
data["molecules"]["h2"] = {"file": "h2.of", "qubits": 4, "electrons": 2, "fci": fci, "hf": float(h2.hf_energy),
                           "uccsd": uccsd_checks("h2", hq, 4, 2)}

lih = molecule([("Li", (0, 0, 0)), ("H", (0, 0, 1.6))], "lih")
cas = jordan_wigner(get_fermion_operator(
    lih.get_molecular_hamiltonian(occupied_indices=[0], active_indices=[1, 2, 3])))
write_of("lih_cas.of", cas)
data["molecules"]["lih_cas"] = {"file": "lih_cas.of", "qubits": 6, "electrons": 2,
                                "fci": sector_ground(cas, 6, 2),
                                "uccsd": uccsd_checks("lih_cas", cas, 6, 2)}
full = jordan_wigner(get_fermion_operator(lih.get_molecular_hamiltonian()))
write_of("lih.of", full)
data["molecules"]["lih"] = {"file": "lih.of", "qubits": 12, "electrons": 4,
                            "fci": sector_ground(full, 12, 4), "hf": float(lih.hf_energy),
                            "uccsd": uccsd_checks("lih", full, 12, 4, count=1)}
print("molecules done", {k: v["fci"] for k, v in data["molecules"].items()})


# ---- QAOA -------------------------------------------------------------------------------------------
def maxcut_h(n, edges):
    """sum w/2 Z_i Z_j (the constant is left out) as a diagonal and as a SparsePauliOp."""
    diag = np.zeros(1 << n)
    labels, coeffs = [], []
    for a, b, w in edges:
        s = ["I"] * n
        s[n - 1 - a] = s[n - 1 - b] = "Z"
        labels.append("".join(s))
        coeffs.append(w / 2)
        for i in range(1 << n):
            za = 1 - 2 * ((i >> (n - 1 - a)) & 1)
            zb = 1 - 2 * ((i >> (n - 1 - b)) & 1)
            diag[i] += w / 2 * za * zb
    return diag, SparsePauliOp(labels, coeffs)


def qaoa_state(n, diag, betas, gammas):
    psi = np.full(1 << n, 1 / np.sqrt(1 << n), complex)
    rx = lambda b: np.array([[np.cos(b), -1j * np.sin(b)], [-1j * np.sin(b), np.cos(b)]])
    for b, g in zip(betas, gammas):
        psi = np.exp(-1j * g * diag) * psi
        t = psi.reshape([2] * n)
        for q in range(n):
            t = np.moveaxis(np.tensordot(rx(b), t, axes=([1], [q])), 0, q)
        psi = t.reshape(-1)
    return psi


graphs = {
    "single_edge": (2, [(0, 1, 1.0)]),
    "triangle": (3, [(0, 1, 1.0), (1, 2, 1.0), (0, 2, 1.0)]),
    "ring5": (5, [(i, (i + 1) % 5, 1.0) for i in range(5)]),
    "k4_weighted": (4, [(0, 1, 1.0), (0, 2, 2.0), (0, 3, 0.5), (1, 2, 1.5), (1, 3, 1.0), (2, 3, 2.5)]),
    "random6": (6, [(0, 1, 1.0), (0, 2, 1.0), (1, 3, 1.0), (2, 3, 1.0), (2, 4, 1.0), (3, 5, 1.0),
                    (4, 5, 1.0), (1, 4, 1.0)]),
}
for name, (n, edges) in graphs.items():
    diag, op = maxcut_h(n, edges)
    const = -sum(w for _, _, w in edges) / 2
    entry = {"name": name, "edges": ",".join(f"{a}-{b}:{w}" for a, b, w in edges), "qubits": n,
             "max_cut": float(-(diag.min() + const)), "checks": [], "best": {}}
    for p in (1, 2):
        ans = QAOAAnsatz(op, reps=p)
        for _ in range(2):
            betas, gammas = rng.uniform(-1, 1, p), rng.uniform(-1, 1, p)
            binding = {}
            for par in ans.parameters:
                idx = int(par.name.split("[")[1].rstrip("]"))
                binding[par] = betas[idx] if par.name.startswith("β") else gammas[idx]
            e_qk = float(Statevector(ans.assign_parameters(binding)).expectation_value(op).real)
            psi = qaoa_state(n, diag, betas, gammas)
            e_np = float(np.real(np.sum(np.abs(psi) ** 2 * diag)))
            assert abs(e_qk - e_np) < 1e-10, (name, p, e_qk, e_np)
            entry["checks"].append({"p": p, "betas": betas.tolist(), "gammas": gammas.tolist(), "energy": e_np + const})
        f = lambda x: float(np.sum(np.abs(qaoa_state(n, diag, x[:p], x[p:])) ** 2 * diag))
        best = min(minimize(f, rng.uniform(-np.pi, np.pi, 2 * p), method="BFGS", tol=1e-12).fun
                   for _ in range(60))
        entry["best"][str(p)] = best + const
    data["qaoa"].append(entry)
    print(name, entry["max_cut"], entry["best"])

with open(os.path.join(OUT, "vqe_extras.json"), "w") as f:
    json.dump(data, f, indent=1)
