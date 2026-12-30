"""CHIP and MAP: cliq.mapping, cliq.chips and to_qasm(mapped=True)."""

import json
import os
import shutil
import subprocess

import numpy as np
import pytest

import cliq

STAR = "CHIP line 4\nH [0]\nX [0] [1]\nX [0] [2]\nX [0] [3]\n"
IN_ORDER = {0: 0, 1: 1, 2: 2, 3: 3}


def test_a_better_map_costs_fewer_swaps():
    worse = cliq.mapping(STAR, map=IN_ORDER)
    better = cliq.mapping(STAR)
    assert (worse.how, better.how) == ("yours", "suggested")
    assert better.swaps < worse.swaps
    assert worse.mapping == [0, 1, 2, 3]
    assert worse.map_line == "MAP 0->0, 1->1, 2->2, 3->3"
    assert cliq.mapping(STAR, map="0->0, 1->1, 2->2, 3->3") == worse


def test_fields():
    m = cliq.mapping("DEFINE hub = 0\n" + STAR.replace("[0] ", "[hub] "))
    assert m.chip == "line 4" and m.chip_qubits == 4 and m.two_qubit_gates == 3
    assert m.links == [(0, 1), (1, 2), (2, 3)]
    assert len(m.positions) == 4 and m.names[0] == "q0 hub"
    assert sum(len(s.swaps) for s in m.steps) == m.swaps
    assert m.depth_after >= m.depth_before


def test_results_do_not_depend_on_the_chip():
    plain = STAR.replace("CHIP line 4\n", "")
    np.testing.assert_allclose(
        cliq.statevector(STAR + "MAP 0->3\n", seed=1), cliq.statevector(plain, seed=1)
    )


def test_chip_argument_and_openqasm():
    qasm = cliq.to_qasm(STAR.replace("CHIP line 4\n", ""))
    m = cliq.mapping(qasm, chip="ring 4", map=IN_ORDER)
    assert m.chip == "ring 4"
    out = cliq.to_qasm(qasm, mapped=True, chip="line 4", map=IN_ORDER)
    # the SWAP is written as CNOTs where one of them cancels a CNOT of the circuit
    assert out.startswith("OPENQASM 3") and out != cliq.to_qasm(STAR, mapped=True, map=IN_ORDER, chip="full 4")
    assert out.count("cx ") > 3
    assert cliq.to_qasm(STAR, mapped=True) == cliq.Circuit(STAR).to_qasm(mapped=True)


def test_mistakes():
    with pytest.raises(cliq.CliqError, match="CHIP"):
        cliq.mapping("H [0]\n")
    with pytest.raises(cliq.CliqError, match="too small"):
        cliq.mapping(STAR, chip="line 2")
    with pytest.raises(ValueError, match="mapped=True"):
        cliq.to_qasm(STAR, chip="line 4")
    with pytest.raises(cliq.CliqError, match="chip qubit number"):
        cliq.mapping(STAR, map={0: "alice"})
    with pytest.raises(cliq.CliqError, match="DEFINE name"):
        cliq.mapping(STAR, map={"0, 1": 2})
    with pytest.raises(cliq.CliqError, match="nobody"):
        cliq.mapping(STAR, map={"nobody": 2})


def test_chips():
    names = [name for name, _ in cliq.chips()]
    assert "line N" in names and "ibm_torino" in names
    assert cliq.mapping(STAR, chip="ibm_torino").chip_qubits == 133


def test_same_numbers_as_the_command_line(tmp_path):
    cli = os.environ.get("CLIQ_BIN") or shutil.which("cliq")
    if not cli:
        pytest.skip("no cliq binary")
    f = tmp_path / "star.cliq"
    f.write_text(STAR)
    out = subprocess.run([cli, "map", str(f), "--json"], capture_output=True, text=True, check=True)
    d = json.loads(out.stdout)
    m = cliq.mapping(f)
    assert (d["swaps"], d["mapping"], d["map_line"]) == (m.swaps, m.mapping, m.map_line)


def test_a_chip_argument_serves_a_file_that_only_has_a_map(tmp_path):
    f = tmp_path / "map-only.cliq"
    f.write_text("MAP 0->1\nH [0]\nX [0] [1]\n")
    assert cliq.mapping(f, chip="line 3").mapping[0] == 1
    assert cliq.mapping(str(f), chip="line 3").how == "mixed"


def test_version_2_and_names():
    out = cliq.to_qasm(STAR, version=2, mapped=True, map=IN_ORDER)
    assert out.startswith("OPENQASM 2.0") and out.count("cx ") > 3
    named = "DEFINE alice = 0\n" + STAR.replace("[0] ", "[alice] ")
    assert cliq.mapping(named, map={"alice": 2}).mapping[0] == 2


MANY = "CHIP line 6\nH [0]\n" + "".join(
    f"X [{a}] [{b}]\n" for a, b in [(0, 5), (1, 4), (2, 3), (0, 3), (5, 1), (4, 2), (0, 4), (5, 2), (1, 3)]
)


def test_minimize_and_compare():
    plain = cliq.mapping(MANY)
    assert (plain.minimize, plain.compare) == ("swaps", [])
    assert sum(plain.link_swaps) == plain.swaps and len(plain.link_swaps) == len(plain.links)
    deep = cliq.mapping(MANY, minimize="depth", compare=True)
    assert deep.minimize == "depth" and deep.depth_after <= plain.depth_after
    rows = cliq.mapping(MANY, compare=True).compare
    assert [r.router for r in rows] == ["walk", "look-ahead", "exact"]
    assert rows[2].exact and rows[2].used and rows[2].swaps == plain.swaps < rows[0].swaps
    assert all(isinstance(r, cliq.CompareRow) and sum(r.link_swaps) == r.swaps for r in rows)


def test_minimize_in_qasm_and_mistakes():
    assert cliq.to_qasm(MANY, mapped=True, minimize="depth").startswith("OPENQASM 3")
    assert cliq.Circuit(MANY).to_qasm(mapped=True, minimize="depth") == cliq.to_qasm(
        MANY, mapped=True, minimize="depth"
    )
    with pytest.raises(cliq.CliqError, match="swaps or depth"):
        cliq.mapping(MANY, minimize="speed")
    with pytest.raises(cliq.CliqError, match="swaps or depth"):
        cliq.to_qasm(MANY, mapped=True, minimize="speed")
    with pytest.raises(ValueError, match="mapped=True"):
        cliq.to_qasm(MANY, minimize="depth")


@pytest.mark.parametrize("minimize", ["swaps", "depth"])
def test_compare_is_the_same_as_the_command_line(tmp_path, minimize):
    cli = os.environ.get("CLIQ_BIN") or shutil.which("cliq")
    if not cli:
        pytest.skip("no cliq binary")
    f = tmp_path / "many.cliq"
    f.write_text(MANY)
    args = [cli, "map", str(f), "--json", "--compare", "--minimize", minimize]
    d = json.loads(subprocess.run(args, capture_output=True, text=True, check=True).stdout)
    m = cliq.mapping(f, minimize=minimize, compare=True)
    assert (d["swaps"], d["link_swaps"], d["exact"]) == (m.swaps, m.link_swaps, m.exact)
    assert [(r["router"], r["swaps"], r["depth"]) for r in d["compare"]] == [(r.router, r.swaps, r.depth) for r in m.compare]


SWAPPY = "CHIP line 3\nNOISE SWAP = 0.3\nX [] [0]\nX [0] [1]\n"


def test_swap_noise_makes_the_mapping_matter(tmp_path):
    good = cliq.simulate(SWAPPY, backend="density", map="0->0, 1->1")
    bad = cliq.simulate(SWAPPY, backend="density", map="0->0, 1->2")
    assert good.probabilities[3] == pytest.approx(1.0)
    assert bad.probabilities[3] == pytest.approx(0.8)
    counts = cliq.run(SWAPPY, map="0->0, 1->2", shots=4000, seed=3).counts
    assert counts["11"] / 4000 == pytest.approx(0.8, abs=0.03)
    assert cliq.run(SWAPPY, map={0: 0, 1: 1}, shots=50, seed=3).counts == {"11": 50}
    # a file that gets its chip from the argument
    path = tmp_path / "s.cliq"
    path.write_text(SWAPPY.replace("CHIP line 3\n", ""))
    assert cliq.run(path, chip="line 2", shots=20, seed=1).counts == {"11": 20}

    m = cliq.mapping(SWAPPY, map="0->0, 1->2")
    assert m.no_swap_error == pytest.approx(0.7)
    assert m.link_noise == pytest.approx([0.3, 0.3])
    quiet = cliq.mapping("CHIP line 2\nX [0] [1]\n")
    assert quiet.link_noise == [] and quiet.no_swap_error is None


def test_placement_without_swap_noise_is_refused():
    with pytest.raises(cliq.CliqError, match="NOISE SWAP"):
        cliq.run("H [0]\nX [0] [1]\n", chip="line 2")


def test_circuit_run_takes_the_placement_of_run():
    c = cliq.Circuit(SWAPPY)
    kw = dict(shots=50, seed=3, map="0->0, 1->2", minimize="depth")
    assert c.run(**kw).counts == cliq.run(SWAPPY, **kw).counts
