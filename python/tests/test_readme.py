"""The code in python/README.md and the main README has to run, so the docs cannot rot."""
import pathlib
import re

import numpy as np

import cliq

ROOT = pathlib.Path(__file__).resolve().parents[2]


def python_blocks(path):
    text = (ROOT / path).read_text(encoding="utf-8")
    return re.findall(r"^```python\n(.*?)^```", text, re.S | re.M)


def test_quick_start_block_runs():
    block = python_blocks("python/README.md")[0]
    assert "cliq.Circuit(" in block
    ns = {}
    exec(compile(block, "python/README.md quick start", "exec"), ns)
    r = ns["r"]
    assert sum(r.counts.values()) == 1000 and set(r.counts) <= {"00", "11"}
    assert np.isclose(r.expectation("Z0 Z1"), 1.0)
    assert r.seed == 7


def test_main_readme_example_runs():
    block = python_blocks("README.md")[0]
    # the last line needs Qiskit; run the rest
    code = "\n".join(l for l in block.splitlines() if "qiskit_circuit" not in l)
    ns = {}
    exec(compile(code, "README.md", "exec"), ns)
    assert ns["r"].counts and ns["r"].statevector.shape == (4,)


def test_readme_values_in_comments_are_true():
    r = cliq.run("H [0]\nX [0] [1]\n", shots=1000, seed=7)
    assert set(r.counts) == {"00", "11"}
    assert np.allclose(r.probabilities, [0.5, 0, 0, 0.5])
    assert np.isclose(r.expectation("Z0 Z1"), 1.0)
