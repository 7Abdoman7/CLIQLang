import numpy as np
import pytest

import cliq


def overlap(a, b):
    return abs(np.vdot(a, b))


def test_from_qiskit_matches_statevector():
    qiskit = pytest.importorskip("qiskit")
    from qiskit.quantum_info import Statevector

    qc = qiskit.QuantumCircuit(3)
    qc.h(0)
    qc.cx(0, 1)
    qc.ry(0.3, 2)
    qc.cp(0.7, 1, 2)
    qc.sx(0)
    qc.swap(0, 2)
    qc.rzz(0.4, 0, 1)
    qc.ccx(0, 1, 2)
    qc.u(0.1, 0.2, 0.3, 1)
    c = cliq.from_qiskit(qc)
    assert c.qubits == 3
    sv = cliq.statevector(c, bit_order="qiskit")
    assert np.allclose(sv, Statevector(qc).data)


def test_from_qiskit_lowers_unknown_gates():
    qiskit = pytest.importorskip("qiskit")
    from qiskit.circuit.library import QFTGate, UnitaryGate
    from qiskit.quantum_info import Statevector, random_unitary

    qc = qiskit.QuantumCircuit(3)
    qc.x(1)
    qc.append(QFTGate(3), [0, 1, 2])
    qc.append(UnitaryGate(random_unitary(4, seed=1)), [0, 2])
    sv = cliq.statevector(cliq.from_qiskit(qc), bit_order="qiskit")
    assert overlap(sv, Statevector(qc).data) == pytest.approx(1.0)


def test_qiskit_measurement_counts_and_direct_run():
    qiskit = pytest.importorskip("qiskit")
    qc = qiskit.QuantumCircuit(2, 2)
    qc.x(0)
    qc.measure([0, 1], [0, 1])
    # run() takes the Qiskit circuit directly
    r = cliq.run(qc, shots=20, seed=1, bit_order="qiskit")
    assert r.counts == {"01": 20}


PROGRAM = """OPENQASM 2.0;
include "qelib1.inc";
qreg q[3];
creg a[2];
creg b[1];
x q[0];
h q[2]; h q[2];
measure q[0] -> a[1];

t q[1];
measure q[1] -> b[0];
"""


def test_counts_are_over_the_programs_bits(tmp_path):
    f = tmp_path / "p.qasm"
    f.write_text(PROGRAM)
    for c in (cliq.from_qasm(PROGRAM), cliq.load(f), cliq.Circuit(cliq.from_qasm(PROGRAM)), str(f)):
        r = cliq.run(c, shots=20, seed=1, bit_order="q0-left")
        assert r.counts == r.get_counts() == {"01 0": 20}
        assert r.memory == ["01 0"] * 20
        assert r.registers == {"a": 2, "b": 1}
        # the qubits are still there by number
        assert r.get_counts([0, 1, 2]) == {"100": 20}
        assert r.marginal_counts.tolist() == [[0, 20], [20, 0], [20, 0]]
        # Qiskit's order is Qiskit's text
        assert cliq.run(c, shots=20, seed=1, bit_order="qiskit").counts == {"0 10": 20}
        for backend in ("statevector", "mps"):
            s = cliq.simulate(c, backend=backend, shots=20, seed=1, memory=True)
            assert s.counts == {"01 0": 20} and s.memory == ["01 0"] * 20
            assert s.registers == {"a": 2, "b": 1}
    # the translation alone is a CLIQ circuit: it counts its qubits
    plain = cliq.run(cliq.from_qasm(PROGRAM).source, shots=20, seed=1)
    assert plain.counts == {"100": 20} and plain.registers == {}
    # and so does a circuit whose source was changed by hand
    c = cliq.from_qasm(PROGRAM)
    c.source += "X [2]\n"
    assert cliq.run(c, shots=20, seed=1).counts == {"101": 20}


@pytest.mark.parametrize("lead", ["", "\n  ", "// a note\n", "/* two\nlines // */ /* */\n// OPENQASM next\n"])
def test_openqasm_text_is_read_as_openqasm(lead):
    text = lead + PROGRAM
    assert cliq.run(text, shots=20, seed=1).counts == {"01 0": 20}
    assert cliq.simulate(text, shots=20, seed=1).counts == {"01 0": 20}
    c = cliq.Circuit(text)
    assert c.qubits == 3 and c == cliq.from_qasm(text)
    assert cliq.run(c, shots=20, seed=1).counts == {"01 0": 20}
    assert cliq.run("OPENQASM 2.0; qreg q[2]; U(pi,0,pi) q[1];", shots=5).counts == {"01": 5}


def test_cliq_text_stays_cliq_text():
    # the word in a comment, and a macro called like it, do not make it OpenQASM
    for text in ("# OPENQASM 2.0;\nX [1]\n", "X [1]\n// OPENQASM 2.0;\n"):
        assert cliq.run(text, shots=5).counts == {"01": 5}
    with pytest.raises(cliq.CliqError):
        cliq.run("OPENQASM 2.0; qreg q[2]; nonsense q[1];")


def test_programs_that_count_differently_are_not_equal():
    swapped = PROGRAM.replace("a[1]", "a[0]")
    a, b, c = cliq.from_qasm(PROGRAM), cliq.from_qasm(PROGRAM), cliq.from_qasm(swapped)
    assert a.source == c.source and cliq.run(a, shots=5).counts != cliq.run(c, shots=5).counts
    assert a == b and hash(a) == hash(b)
    assert a != c and len({a, b, c}) == 2
    # the translation alone counts its qubits, so it is another circuit too
    assert a != cliq.Circuit(a.source) and cliq.Circuit("H [0]") == cliq.Circuit("H [0]")


def test_to_qasm_keeps_the_programs_registers():
    c = cliq.from_qasm(PROGRAM)
    for version in (2, 3):
        back = cliq.from_qasm(c.to_qasm(version))
        r = cliq.run(back, shots=20, seed=1)
        assert r.counts == {"01 0": 20} and r.registers == {"a": 2, "b": 1}
    # a changed source is a CLIQ circuit: qubit q is measured into bit q
    c.source += "X [2]\n"
    assert cliq.run(cliq.from_qasm(c.to_qasm()), shots=20).counts == {"100": 20}


def test_qiskit_registers_survive_the_way_there_and_back():
    qiskit = pytest.importorskip("qiskit")
    from qiskit import ClassicalRegister, QuantumRegister

    q, a, b = QuantumRegister(3, "q"), ClassicalRegister(2, "a"), ClassicalRegister(1, "b")
    qc = qiskit.QuantumCircuit(q, a, b)
    qc.x([0, 2])
    qc.measure(q[0], b[0])
    qc.measure(q[1], a[0])
    qc.measure(q[2], a[1])
    back = cliq.to_qiskit(cliq.from_qiskit(qc))
    assert [(r.name, r.size) for r in back.cregs] == [("a", 2), ("b", 1)]
    want = [(i.qubits[0]._index, back.find_bit(i.clbits[0]).index) for i in back.data if i.name == "measure"]
    assert want == [(0, 2), (1, 0), (2, 1)]


def test_messages_name_the_programs_lines(tmp_path):
    f = tmp_path / "p.qasm"
    f.write_text(PROGRAM)
    for c in (cliq.from_qasm(PROGRAM), f):
        with pytest.raises(cliq.CliqError, match="line 10"):
            cliq.simulate(c, backend="stabilizer")


def test_qiskit_registers_and_order():
    qiskit = pytest.importorskip("qiskit")
    from qiskit import ClassicalRegister, QuantumRegister

    q, a, b = QuantumRegister(3), ClassicalRegister(2, "a"), ClassicalRegister(2, "b")
    qc = qiskit.QuantumCircuit(q, a, b)
    qc.x([0, 1, 2])
    qc.measure(q[2], a[0])
    qc.measure(q[1], a[1])
    qc.measure(q[0], b[1])
    qc.x(0)
    qc.measure(q[0], b[0])
    # what Qiskit's own get_counts() writes
    assert cliq.run(qc, shots=20, seed=1, bit_order="qiskit").counts == {"10 11": 20}
    assert cliq.run(qc, shots=20, seed=1).counts == {"11 01": 20}


def test_to_qiskit():
    pytest.importorskip("qiskit")
    from qiskit.quantum_info import Statevector

    c = cliq.Circuit("H [0]\nX [0] [1]\nRy(0.4) [1]\n")
    qc = cliq.to_qiskit(c)
    assert np.allclose(Statevector(qc).data, c.statevector(bit_order="qiskit"))


def test_from_cirq_matches_statevector():
    cirq = pytest.importorskip("cirq")
    a, b, d = cirq.LineQubit.range(3)
    circuit = cirq.Circuit(
        [cirq.H(a), cirq.CNOT(a, b), cirq.rx(0.4)(d), cirq.CZ(b, d), cirq.T(a),
         cirq.ISWAP(a, d) ** 0.5, cirq.SWAP(b, d)]
    )
    c = cliq.from_cirq(circuit)
    want = cirq.final_state_vector(circuit, qubit_order=[a, b, d])
    assert overlap(c.statevector(), want) == pytest.approx(1.0, abs=1e-6)


def test_from_cirq_measurement_and_direct_run():
    cirq = pytest.importorskip("cirq")
    a, b = cirq.LineQubit.range(2)
    circuit = cirq.Circuit([cirq.X(a), cirq.measure(a, b, key="m")])
    assert cliq.run(circuit, shots=10, seed=1).counts == {"10": 10}
    # the bits of a key are in the order the qubits were given to measure
    circuit = cirq.Circuit([cirq.X(a), cirq.measure(b, a, key="m")])
    assert cliq.run(circuit, shots=10, seed=1).counts == {"01": 10}
