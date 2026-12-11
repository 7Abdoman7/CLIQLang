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
