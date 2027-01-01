"""Noise on large circuits, noisy VQE and error mitigation, through the Python package."""

import math

import pytest

import cliq

NOISY_BELL = "NOISE DEP = 0.05\nNOISE MEAS_ERROR = 0.02\nH [0]\nCNOT [0,1]\n"


def test_mitigate_brings_the_value_back():
    r = cliq.mitigate(NOISY_BELL, "Z0 Z1", shots=200_000, seed=1)["Z0 Z1"]
    assert math.isclose(r.ideal, 1.0)
    assert abs(r.mitigated - 1) < abs(r.raw - 1)
    assert [s for s, _, _ in r.scales] == [1, 3, 5]
    same = cliq.simulate(NOISY_BELL, expect="Z0 Z1", mitigate="readout,zne", shots=200_000, seed=1)
    assert same.mitigation["Z0 Z1"] == r
    with pytest.raises(cliq.CliqError, match="readout, zne"):
        cliq.mitigate(NOISY_BELL, "Z0", method="pec")


def test_noisy_circuits_run_on_the_large_backends():
    ghz = "NOISE DEP = 0.01\nH [0]\n" + "".join(f"CNOT [{q},{q + 1}]\n" for q in range(39))
    for backend in ("stabilizer", "mps"):
        r = cliq.simulate(ghz, backend=backend, shots=50, seed=3, state=False)
        assert sum(r.counts.values()) == 50 and len(r.counts) > 1
    relaxing = "NOISE T1 = 1us\nX [0]\n"
    with pytest.raises(cliq.CliqError, match="approximate"):
        cliq.simulate(relaxing, backend="stabilizer")
    assert cliq.simulate(relaxing, backend="stabilizer", approximate=True).approximate


def test_noisy_vqe():
    r = cliq.vqe("NOISE DEP = 0.1\nRy(@) [0]\n", "Z0", mitigate="zne", shots=400_000)
    assert math.isclose(r.energy, -(1 - 4 * 0.1 / 3), abs_tol=1e-6)
    assert math.isclose(r.ideal_energy, -1, abs_tol=1e-6)
    assert abs(r.mitigated_energy + 1) < 0.03 and r.mitigated_error > 0
    assert cliq.vqe("Ry(@) [0]\n", "Z0").ideal_energy is None


def test_vqe_shots_give_the_measured_energy():
    # <Z> = -1 read with 0.1 of errors each way: -0.8, while energy leaves readout out
    r = cliq.vqe("NOISE MEAS_ERROR = 0.1\nRy(@) [0]\n", "Z0", iterations=50, shots=100_000)
    assert abs(r.measured_energy + 0.8) < 5 * r.measured_error
    assert abs(r.energy + 1) < 1e-9 and r.mitigated_energy is None
    assert cliq.vqe("NOISE DEP = 0.1\nRy(@) [0]\n", "Z0", iterations=50).measured_energy is None


def test_a_readout_near_half_warns():
    m = cliq.mitigate("NOISE MEAS_ERROR = 0.48\nX [0]\n", "Z0", "readout", shots=1000)["Z0"]
    assert "close to 50/50" in m.warnings[0]
