"""Converters between CLIQ and Qiskit / Cirq circuits, through OpenQASM.

Qiskit and Cirq are optional: install them with ``pip install cliq-lang[qiskit]`` or
``pip install cliq-lang[cirq]``. Neither is imported until a converter is called.

Qubit ``i`` of the source circuit is qubit ``i`` in CLIQ. Qiskit prints bitstrings with
qubit 0 on the right, so compare with Qiskit using ``bit_order="qiskit"``. Cirq qubits are
numbered in Cirq's sorted order (``cirq.LineQubit(0)`` first), which matches CLIQ's default
order.
"""

from __future__ import annotations

def _circuit_cls():
    from . import Circuit

    return Circuit


def from_qiskit(qc):
    """A :class:`cliq.Circuit` from a Qiskit ``QuantumCircuit``.

    The circuit goes through OpenQASM 2.0 (``qiskit.qasm2.dumps``), or OpenQASM 3.0 when
    Qiskit cannot write it as 2.0. Gates CLIQ does not read are first rewritten by
    ``qiskit.transpile`` into ``u``/``cx`` and the standard library.
    """
    try:
        from qiskit import qasm2, qasm3
    except ImportError as e:  # pragma: no cover - depends on the environment
        raise ImportError("from_qiskit needs Qiskit: pip install 'cliq-lang[qiskit]'") from e
    Circuit = _circuit_cls()
    from . import CliqError

    def via_qasm(c):
        try:
            text = qasm2.dumps(c)
        except Exception:
            text = qasm3.dumps(c)
        return Circuit.from_qasm(text)

    try:
        return via_qasm(qc)
    except CliqError as first:
        from qiskit import transpile

        try:
            lowered = transpile(qc, basis_gates=["u", "cx", "measure"], optimization_level=0)
            return via_qasm(lowered)
        except Exception:
            raise first from None


def to_qiskit(circuit):
    """A Qiskit ``QuantumCircuit`` from a :class:`cliq.Circuit` (or CLIQ source)."""
    try:
        from qiskit import QuantumCircuit
    except ImportError as e:  # pragma: no cover
        raise ImportError("to_qiskit needs Qiskit: pip install 'cliq-lang[qiskit]'") from e
    from . import _circuit

    return QuantumCircuit.from_qasm_str(_circuit(circuit).to_qasm(version=2))


def from_cirq(circuit):
    """A :class:`cliq.Circuit` from a Cirq ``Circuit`` (through ``cirq.qasm``).

    Qubits are taken in Cirq's sorted order, so ``cirq.LineQubit(i)`` becomes CLIQ qubit
    ``i`` when the circuit uses ``LineQubit(0)`` to ``LineQubit(n-1)``.
    """
    try:
        import cirq  # noqa: F401
    except ImportError as e:  # pragma: no cover
        raise ImportError("from_cirq needs Cirq: pip install 'cliq-lang[cirq]'") from e
    Circuit = _circuit_cls()
    qubits = sorted(circuit.all_qubits())
    text = circuit.to_qasm(qubit_order=qubits)
    return Circuit.from_qasm(text)
