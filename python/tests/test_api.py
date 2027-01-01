import json
import os
import shutil
import subprocess

import numpy as np
import pytest

import cliq

BELL = "H [0]\nX [0] [1]\n"
GHZ = "H [0]\nX [0] [1]\nX [1] [2]\n"
S = 1 / np.sqrt(2)


def test_version():
    assert cliq.__version__.count(".") == 2


def test_bell_statevector_and_probabilities():
    sv = cliq.statevector(BELL)
    assert np.allclose(sv, [S, 0, 0, S])
    assert np.allclose(cliq.probabilities(BELL), [0.5, 0, 0, 0.5])


def test_circuit_object():
    c = cliq.Circuit(GHZ)
    assert c.qubits == 3
    assert "qubits=3" in repr(c)
    assert str(c) == GHZ
    assert c == cliq.Circuit(GHZ)


def test_counts_are_seeded():
    a = cliq.run(BELL, shots=500, seed=11)
    b = cliq.run(BELL, shots=500, seed=11)
    assert a.counts == b.counts
    assert set(a.counts) == {"00", "11"}
    assert sum(a.counts.values()) == 500
    assert a.seed == 11 and a.shots == 500
    assert len(a.memory) == 500
    assert a.marginal_counts.sum(axis=1).tolist() == [500, 500]


def test_no_shots():
    r = cliq.run(BELL, seed=1)
    assert r.counts == {} and r.memory is None
    with pytest.raises(ValueError):
        r.get_counts()


def test_seed_is_reported():
    r = cliq.run(BELL)
    assert isinstance(r.seed, int)
    assert cliq.run(BELL, shots=50, seed=r.seed).seed == r.seed


def test_expectation():
    assert cliq.expectation(BELL, "Z0 Z1") == pytest.approx(1.0)
    assert cliq.expectation(BELL, "XX") == pytest.approx(1.0)
    assert cliq.expectation(BELL, "YY") == pytest.approx(-1.0)
    assert cliq.expectation(BELL, ["Z0", "0.5*X0 X1 + 2"]) == pytest.approx([0.0, 2.5])
    r = cliq.run(BELL, seed=1, expect="ZZ")
    assert r.expectations == {"ZZ": pytest.approx(1.0)}
    value, terms = r.expectation("Z0 Z1 + 0.5*X0", terms=True)
    assert value == pytest.approx(1.0)
    assert [t.pauli for t in terms] == ["Z0 Z1", "X0"]


def test_compact_pauli_follows_bit_order():
    src = "X [0]\nH [1]\nH [1]\n"  # qubit 0 is 1, qubit 1 is 0
    assert cliq.expectation(src, "ZI") == pytest.approx(-1.0)
    assert cliq.expectation(src, "ZI", bit_order="qiskit") == pytest.approx(1.0)
    assert cliq.expectation(src, "IZ", bit_order="qiskit") == pytest.approx(-1.0)


def test_qiskit_bit_order():
    src = "X [0]\nH [1]\nH [1]\n"  # qubit 0 is 1, qubit 1 is 0
    assert cliq.run(src, shots=10, seed=1).counts == {"10": 10}
    q = cliq.run(src, shots=10, seed=1, bit_order="qiskit")
    assert q.counts == {"01": 10}
    assert np.allclose(q.statevector, [0, 1, 0, 0])
    assert np.allclose(cliq.statevector(src), [0, 0, 1, 0])
    with pytest.raises(ValueError):
        cliq.run(src, bit_order="sideways")


def test_subsets():
    r = cliq.run(GHZ, shots=300, seed=5)
    assert r.distribution() == {"000": pytest.approx(0.5), "111": pytest.approx(0.5)}
    assert r.distribution([2, 0]) == {"00": pytest.approx(0.5), "11": pytest.approx(0.5)}
    sub = r.get_counts([0, 2])
    assert set(sub) == {"00", "11"} and sum(sub.values()) == 300
    assert np.allclose(r.marginals, [[0.5, 0.5]] * 3)
    with pytest.raises(ValueError):
        r.distribution([3])
    with pytest.raises(ValueError):
        r.distribution([1, 1])


def test_measurement_collapses_and_is_reported():
    src = "H [0]\nX [0] [1]\nMEASURE [0]\n"
    r = cliq.run(src, seed=3)
    v = r.measured[0]
    assert v in (0, 1)
    expected = np.zeros(4)
    expected[3 if v else 0] = 1
    assert np.allclose(np.abs(r.statevector), expected)


def test_parse_error():
    with pytest.raises(cliq.CliqError, match="Unknown gate"):
        cliq.Circuit("FOO [0]\n")
    with pytest.raises(cliq.CliqError):
        cliq.expectation(BELL, "Q0")


def test_bad_arguments():
    with pytest.raises(ValueError):
        cliq.run(BELL, shots=0)
    with pytest.raises(ValueError):
        cliq.run(BELL, seed=-1)
    with pytest.raises(TypeError):
        cliq.run(42)


def test_qasm_round_trip():
    c = cliq.Circuit(GHZ + "Ry(pi/3) [1]\n")
    for v in (2, 3):
        text = c.to_qasm(v)
        assert text.startswith(f"OPENQASM {v}.0;")
        back = cliq.from_qasm(text)
        assert np.allclose(back.statevector(), c.statevector())


def test_load_files(tmp_path):
    p = tmp_path / "bell.cliq"
    p.write_text(BELL)
    assert cliq.load(p).qubits == 2
    assert cliq.run(str(p), shots=10, seed=1).counts.keys() <= {"00", "11"}
    q = tmp_path / "bell.qasm"
    q.write_text(cliq.Circuit(BELL).to_qasm(2))
    assert np.allclose(cliq.load(q).statevector(), [S, 0, 0, S])
    assert np.allclose(cliq.statevector(q), [S, 0, 0, S])
    other = tmp_path / "bell.txt"
    other.write_text(cliq.Circuit(BELL).to_qasm(3))
    assert cliq.load(other, format="qasm").qubits == 2


def test_cliq_seed_env(monkeypatch):
    monkeypatch.setenv("CLIQ_SEED", "1234")
    assert cliq.run(BELL).seed == 1234


def test_noise_is_seeded():
    src = "NOISE DEP = 0.2\n" + GHZ
    a = cliq.run(src, shots=200, seed=9)
    b = cliq.run(src, shots=200, seed=9)
    assert a.counts == b.counts and np.allclose(a.statevector, b.statevector)
    assert set(a.counts) > {"000", "111"}  # the noise is there


@pytest.mark.skipif(
    not (os.environ.get("CLIQ_BIN") or shutil.which("cliq")),
    reason="needs the cliq command (set CLIQ_BIN)",
)
def test_matches_command_line(tmp_path):
    exe = os.environ.get("CLIQ_BIN") or shutil.which("cliq")
    src = "NOISE DEP = 0.05\n" + GHZ + "Ry(0.3) [2]\n"
    f = tmp_path / "c.cliq"
    f.write_text(src)
    for order in ("q0-left", "q0-right"):
        out = subprocess.run(
            [exe, str(f), "--json", "--seed", "42", "--shots", "400", "--memory",
             "--expect", "Z0 Z2 + 0.25*XXI", "--bit-order", order],
            capture_output=True, text=True, check=True,
        ).stdout
        j = json.loads(out)
        r = cliq.run(src, shots=400, seed=42, expect="Z0 Z2 + 0.25*XXI", bit_order=order)
        assert r.counts == j["counts"]
        assert r.memory == j["memory"]
        assert np.allclose(r.statevector, [complex(a, b) for a, b in j["statevector"]])
        assert r.expectations["Z0 Z2 + 0.25*XXI"] == pytest.approx(j["expectations"][0]["value"])
        assert np.allclose(r.marginals, j["marginals"])


def test_noise_file_and_legacy_seed(tmp_path):
    noise = tmp_path / "dev.noise"
    noise.write_text("BITFLIP [1] = 1\n")
    assert np.allclose(cliq.run("I [0,1]\n", noise=noise).probabilities, [0, 1, 0, 0])
    assert np.allclose(cliq.Circuit("I [0,1]\n").run(noise=str(noise)).probabilities, [0, 1, 0, 0])
    sim = cliq.simulate("I [0,1]\n", backend="density", noise=noise)
    assert np.allclose(sim.probabilities, [0, 1, 0, 0])
    flip = "NOISE BITFLIP = 0.3\nX [0]\n"
    new = [cliq.run(flip, seed=s).probabilities[0] for s in range(1, 41)]
    old = [cliq.run(flip, seed=s, legacy_seed=True).probabilities[0] for s in range(1, 11)]
    assert 0 < sum(new) < 40 and sum(old) == 0
    assert cliq.simulate(flip, seed=1, legacy_seed=True).probabilities[1] == 1


def test_noise_from_starts_at_the_circuit_file(tmp_path, monkeypatch):
    folder = tmp_path / "circuits #1"
    folder.mkdir()
    (folder / "dev.noise").write_bytes(b"BITFLIP [1] = 1\n")
    text = 'NOISE FROM "dev.noise"\nI [0,1]\n'
    path = folder / "c.cliq"
    path.write_bytes(text.encode())
    monkeypatch.chdir(tmp_path)
    for c in (cliq.load(path), cliq.load("circuits #1/c.cliq"), cliq.Circuit(cliq.load(path))):
        assert c.source == text and str(c) == text
        assert np.allclose(c.run().probabilities, [0, 1, 0, 0])
        assert "NOISE" not in c.to_qasm()
    for c in (path, str(path)):
        assert np.allclose(cliq.run(c).probabilities, [0, 1, 0, 0])
        assert np.allclose(cliq.simulate(c, backend="density").probabilities, [0, 1, 0, 0])
        assert cliq.mapping(c, chip="line 2").chip_qubits == 2
        assert cliq.to_qasm(c, mapped=True, chip="line 2")
    # VQE reads the noise file beside its circuit too
    assert cliq.vqe(_ansatz(folder), "Z0").ideal_energy is not None
    # the commands get a copy of the circuit in a temporary folder
    cliq.hardware.stats(cliq.load(path))
    edited = cliq.load(path)
    edited.source += "X [0]\n"
    cliq.hardware.stats(edited)
    # a line of the circuit cannot leave its folder
    (tmp_path / "out.noise").write_bytes(b"BITFLIP = 1\n")
    with pytest.raises(cliq.CliqError, match="is not allowed"):
        cliq.run('NOISE FROM "../out.noise"\nI [0]\n')
    # text has no folder of its own: the working directory, and nothing is left from the calls above
    with pytest.raises(cliq.CliqError, match="cannot read noise file"):
        cliq.run(text)


def _ansatz(folder):
    path = folder / "v.cliq"
    path.write_text('NOISE FROM "dev.noise"\nRy(@) [0]\n')
    return path


def test_relaxation_joint_errors_and_channels():
    decay = "KRAUS: D = [1 0 0 0.9] [0 0.4358898943540674 0 0]\nNOISE CHANNEL D = 1\nX [0]\n"
    sim = cliq.simulate(decay, backend="density")
    assert np.allclose(sim.probabilities, [0.19, 0.81])
    t1 = cliq.simulate("NOISE T1 = 100us\nNOISE TIME 1Q = 10us\nX [0]\n", backend="density")
    assert np.allclose(t1.probabilities, [1 - np.exp(-0.1), np.exp(-0.1)])
    shots = cliq.run("NOISE DEP2 CNOT = 0.9\nCNOT [0,1]\n", seed=1, shots=2000)
    assert set(shots.counts) == {"00", "01", "10", "11"}
    with pytest.raises(cliq.CliqError):
        cliq.run("NOISE T1 = 1us\nNOISE T2 = 3us\nH [0]\n")


def test_noise_report_says_when_the_outcomes_are_cut():
    wide = "".join(f"H [{q}]\n" for q in range(13)) + "NOISE MEAS_ERROR = 0.01\n"
    r = cliq.noise_report(wide, shots=1, seed=1)
    assert r.outcomes_total == 8192
    assert len(r.ideal) == len(r.noisy) == 4096
    assert any("4096 likeliest of 8192" in w for w in r.warnings), r.warnings
    r = cliq.noise_report("H [0]\nNOISE MEAS_ERROR = 0.01\n")
    assert r.outcomes_total == len(r.ideal) == 2
    assert not r.warnings
