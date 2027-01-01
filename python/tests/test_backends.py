"""The density, stabilizer and MPS backends and VQE from Python. The numbers are compared with
the `cliq` command (set CLIQ_BIN) when it is available, and with exact values otherwise."""

import json
import os
import shutil
from pathlib import Path
import subprocess

import numpy as np
import pytest

import cliq

BELL = "H [0]\nX [0] [1]\n"
GHZ = "H [0]\nX [0] [1]\nX [1] [2]\n"
NOISY = "H [0]\nX [0] [1]\nNOISE DEP = 0.1\nH [1]\n"
EXE = os.environ.get("CLIQ_BIN") or shutil.which("cliq")
needs_cli = pytest.mark.skipif(not EXE, reason="needs the cliq command (set CLIQ_BIN)")


def cli_json(src, tmp_path, *args):
    f = tmp_path / "c.cliq"
    f.write_text(src)
    out = subprocess.run([EXE, str(f), "--json", *args], capture_output=True, text=True, check=True).stdout
    return json.loads(out)


def test_statevector_backend_matches_run():
    r = cliq.simulate(BELL, shots=50, seed=3, expect="Z0 Z1")
    p = cliq.run(BELL, shots=50, seed=3, expect="Z0 Z1")
    assert r.mode == "statevector"
    assert r.counts == p.counts
    assert np.allclose(r.statevector, p.statevector)
    assert r.expectation("Z0 Z1") == pytest.approx(1.0)
    assert r.density_matrix is None and r.purity is None


def test_density_noise_is_exact():
    r = cliq.simulate(NOISY, backend="density", seed=1, expect="Z0 Z1")
    assert r.mode == "density"
    assert r.density_matrix.shape == (4, 4)
    assert r.trace == pytest.approx(1.0)
    assert 0.25 < r.purity < 1.0  # noise made the state mixed
    assert np.allclose(r.density_matrix, r.density_matrix.conj().T)
    assert r.probabilities.sum() == pytest.approx(1.0)


def test_density_pure_circuit_has_purity_one():
    r = cliq.simulate(BELL, backend="density")
    assert r.purity == pytest.approx(1.0)
    sv = cliq.statevector(BELL)
    assert np.allclose(r.density_matrix, np.outer(sv, sv.conj()))


def test_stabilizer_handles_a_thousand_qubits():
    n = 1000
    src = "H [0]\n" + "".join(f"X [{i}] [{i + 1}]\n" for i in range(n - 1))
    r = cliq.simulate(src, backend="stabilizer", shots=20, seed=5, expect="Z0 Z999", state=False)
    assert r.qubits == n
    assert r.statevector is None
    assert r.expectation("Z0 Z999") == pytest.approx(1.0)
    assert set(r.counts) <= {"0" * n, "1" * n}


def test_stabilizer_refuses_non_clifford():
    with pytest.raises(cliq.CliqError):
        cliq.simulate("T [0]\n", backend="stabilizer")


def test_mps_matches_the_state_vector():
    r = cliq.simulate(GHZ, backend="mps", expect="Z0 Z2", seed=2)
    assert r.mode == "mps"
    assert np.allclose(r.probabilities, cliq.probabilities(GHZ))
    assert r.max_bond == 2 and r.bond_dimensions == [2, 2]
    assert r.expectation("Z0 Z2") == pytest.approx(1.0)


def test_mps_bond_dimension_limits_the_state():
    src = "H [0,1,2,3]\n" + "".join(f"X [{a}] [{b}]\nRz(0.7) [{b}]\n" for a, b in [(0, 3), (1, 2), (0, 2), (1, 3)])
    r = cliq.simulate(src, backend="mps", bond_dim=1, state=False)
    assert r.max_bond == 1


def test_bit_order_and_subsets_and_memory():
    src = "X [0]\n"
    assert cliq.simulate(src + "H [1]\n", shots=10, seed=1, memory=True).memory is not None
    left = cliq.simulate(src + "X [1]\nI [2]\n", backend="stabilizer", shots=3, seed=1).counts
    right = cliq.simulate("X [0]\nI [2]\n", backend="stabilizer", shots=3, seed=1, bit_order="qiskit").counts
    assert list(left) == ["110"] and list(right) == ["001"]
    r = cliq.simulate(GHZ, shots=10, seed=1, qubits=[0, 2])
    assert set(r.subset["counts"]) <= {"00", "11"}


def test_bad_input_is_a_cliq_error():
    with pytest.raises(ValueError):
        cliq.simulate(BELL, backend="quantum-magic")
    with pytest.raises(cliq.CliqError):
        cliq.simulate(BELL, backend="statevector", bond_dim=4)
    with pytest.raises(cliq.CliqError):
        cliq.simulate(BELL, qubits=[0, 5])
    with pytest.raises(cliq.CliqError):
        cliq.simulate("FOO [0]\n")
    with pytest.raises(ValueError):
        cliq.simulate(BELL, shots=0)


@needs_cli
def test_density_matches_the_command(tmp_path):
    ref = cli_json(NOISY, tmp_path, "--density", "--seed", "4", "--shots", "30", "--expect", "Z0 Z1")
    r = cliq.simulate(NOISY, backend="density", seed=4, shots=30, expect="Z0 Z1")
    assert r.counts == ref["counts"]
    assert r.purity == ref["purity"]
    assert r.expectations["Z0 Z1"] == ref["expectations"][0]["value"]
    assert np.allclose(r.density_matrix[0, 1].real, ref["density_matrix"][0][1][0])


@needs_cli
@pytest.mark.parametrize("backend", ["stabilizer", "mps"])
def test_wide_backends_match_the_command(tmp_path, backend):
    ref = cli_json(GHZ, tmp_path, "--backend", backend, "--seed", "9", "--shots", "40", "--no-state")
    r = cliq.simulate(GHZ, backend=backend, seed=9, shots=40, state=False)
    assert r.counts == ref["counts"]


H2 = "-0.81054798 + 0.17218393*Z0 - 0.2257535*Z1 + 0.12091263*Z0 Z1 + 0.16614543*X0 X1"
ONE_QUBIT = "Ry(@) [0]\n"


def test_vqe_finds_the_ground_state():
    r = cliq.vqe(ONE_QUBIT, "Z0 + 0.5*X0", iterations=100)
    assert r.exact_energy == pytest.approx(-np.sqrt(1.25))
    assert r.energy == pytest.approx(r.exact_energy, abs=1e-6)
    assert r.error < 1e-6
    assert r.params == 1 and r.theta.shape == (1,) and r.qubits == 1
    assert "@" not in r.circuit.source
    # the printed circuit prepares the state with that energy
    assert cliq.expectation(r.circuit, "Z0 + 0.5*X0") == pytest.approx(r.energy, abs=1e-6)
    assert len(r.history) >= 1


@pytest.mark.parametrize("optimizer", ["bfgs", "lbfgs", "cobyla", "spsa"])
def test_every_optimizer_runs(optimizer):
    r = cliq.vqe("Ry(@) [0]\n", "Z0", iterations=400, optimizer=optimizer, seed=1)
    assert r.energy < -0.9


def test_vqe_is_repeatable_and_seeded():
    a = cliq.vqe("Ry(@) [0]\nRy(@) [1]\nX [0] [1]\n", "Z0 Z1 + X0", iterations=50, seed=3)
    b = cliq.vqe("Ry(@) [0]\nRy(@) [1]\nX [0] [1]\n", "Z0 Z1 + X0", iterations=50, seed=3)
    assert a.energy == b.energy and list(a.theta) == list(b.theta)


def test_vqe_errors():
    with pytest.raises(cliq.CliqError):
        cliq.vqe("H [0]\n", "Z0")  # no knobs
    with pytest.raises(cliq.CliqError):
        cliq.vqe(ONE_QUBIT, "W0")  # bad Hamiltonian
    with pytest.raises(cliq.CliqError):
        cliq.vqe(ONE_QUBIT, "Z0", optimizer="newton")
    with pytest.raises(cliq.CliqError):
        cliq.vqe(ONE_QUBIT, "Z0", iterations=0)
    with pytest.raises(ValueError):
        cliq.vqe(ONE_QUBIT, "Z0", init="warm")
    with pytest.raises(cliq.CliqError, match="noise"):
        cliq.vqe(ONE_QUBIT, "Z0", mitigate="zne")  # nothing to mitigate


def test_vqe_from_a_file(tmp_path):
    f = tmp_path / "a.cliq"
    f.write_text(ONE_QUBIT)
    assert cliq.vqe(f, "Z0", iterations=100).energy == pytest.approx(-1.0, abs=1e-6)
    assert cliq.vqe(str(f), "Z0", iterations=100).energy == pytest.approx(-1.0, abs=1e-6)


H2_FCI = -1.1372838344885015


def test_uccsd_reaches_the_h2_ground_energy_from_openfermion_text():
    text = (Path(__file__).parent / "h2.of").read_text()
    ham = cliq.hamiltonian(text)
    assert "[" not in ham  # CLIQ's own Pauli-sum syntax now
    src = cliq.uccsd(2, 4)
    assert "@" in src
    for optimizer, its, tol in [("bfgs", 200, 1e-9), ("lbfgs", 200, 1e-9)]:
        r = cliq.vqe(src, text, iterations=its, optimizer=optimizer, init="zero")
        assert r.energy == pytest.approx(H2_FCI, abs=tol), optimizer
        assert r.exact_energy == pytest.approx(H2_FCI, abs=1e-9)
        assert r.qubits == 4


def test_maxcut_qaoa_finds_the_best_cut():
    ham, ansatz = cliq.maxcut("0-1,1-2,2-3,3-0", layers=2)
    r = cliq.vqe(ansatz, ham, iterations=300, seed=1)
    # a 4-cycle has a cut of size 4: the minimum energy is -4 plus the constant offset
    assert r.exact_energy is not None
    assert r.exact_energy == pytest.approx(-4.0)  # the biggest cut of a 4-cycle has 4 edges
    assert r.energy < -3.0
    with pytest.raises(cliq.CliqError):
        cliq.maxcut("0-1", layers=0)
    with pytest.raises(cliq.CliqError):
        cliq.maxcut("zero-one")


def test_hamiltonian_passes_clique_syntax_through():
    assert cliq.hamiltonian("Z0 Z1 + 0.5*X0") == "Z0 Z1 + 0.5*X0"
    with pytest.raises(cliq.CliqError):
        cliq.uccsd(5, 4)
