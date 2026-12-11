"""CLIQ from Python: run CLIQ or OpenQASM circuits on CLIQ's statevector simulator.

    >>> import cliq
    >>> bell = cliq.Circuit("H [0]\\nX [0] [1]\\n")
    >>> r = bell.run(shots=1000, seed=7)
    >>> sorted(r.counts)
    ['00', '11']
    >>> round(r.expectation("Z0 Z1"), 6)
    1.0

Bit order: by default bitstrings and state vectors put qubit 0 first (leftmost bit, most
significant index bit), as the ``cliq`` command does. Pass ``bit_order="qiskit"`` (or
``"q0-right"``) to get Qiskit's order, where qubit 0 is the rightmost bit.
"""

from __future__ import annotations

import os
from typing import Dict, Iterable, List, Mapping, Optional, Sequence, Union

import numpy as np

from . import _native
from .convert import from_cirq, from_qiskit, to_qiskit

__version__ = _native.__version__

__all__ = [
    "Circuit",
    "Result",
    "Term",
    "run",
    "statevector",
    "probabilities",
    "expectation",
    "load",
    "from_qasm",
    "to_qasm",
    "from_qiskit",
    "from_cirq",
    "to_qiskit",
    "CliqError",
    "__version__",
]


class CliqError(ValueError):
    """A circuit that does not parse, an observable that does not read, and the like."""


def _call(fn, *args, **kwargs):
    try:
        return fn(*args, **kwargs)
    except ValueError as e:  # the extension raises plain ValueError
        raise CliqError(str(e)) from None


def _qiskit_order(bit_order: str) -> bool:
    b = bit_order.lower().replace("_", "-")
    if b in ("q0-left", "cliq", "q0-leftmost"):
        return False
    if b in ("q0-right", "qiskit", "q0-rightmost"):
        return True
    raise ValueError(
        f"bit_order is 'q0-left' (CLIQ's order) or 'q0-right' / 'qiskit' (Qiskit's), not {bit_order!r}"
    )


def _reverse_bits(i: int, n: int) -> int:
    return int(format(i, f"0{n}b")[::-1], 2) if n else 0


class Circuit:
    """A CLIQ circuit, kept as CLIQ source text.

    Make one from CLIQ source (``Circuit("H [0]")``), a file (:func:`load`), OpenQASM
    (:meth:`from_qasm`), a Qiskit ``QuantumCircuit`` (:func:`from_qiskit`) or a Cirq
    ``Circuit`` (:func:`from_cirq`). The source is checked when the circuit is made.
    """

    def __init__(self, source: str):
        if isinstance(source, Circuit):
            source = source.source
        if not isinstance(source, str):
            raise TypeError(f"Circuit takes CLIQ source text, not {type(source).__name__}")
        self.source = source
        self.qubits: int = _call(_native.qubits, source)

    @classmethod
    def from_qasm(cls, text: str) -> "Circuit":
        """A circuit from an OpenQASM 2.0 or 3.0 program (text, not a path)."""
        return cls(_call(_native.qasm_to_cliq, text))

    @classmethod
    def from_file(cls, path: Union[str, os.PathLike], format: Optional[str] = None) -> "Circuit":
        """A circuit from a ``.cliq`` or ``.qasm`` file (``format`` overrides the extension)."""
        return load(path, format=format)

    def to_qasm(self, version: int = 3) -> str:
        """The circuit as OpenQASM 3.0 (``version=3``) or 2.0."""
        if version not in (2, 3):
            raise ValueError("version is 2 or 3")
        text, _warnings = _call(_native.cliq_to_qasm, self.source, version == 3)
        return text

    def run(
        self,
        shots: Optional[int] = None,
        seed: Optional[int] = None,
        expect: Union[str, Iterable[str], None] = None,
        bit_order: str = "q0-left",
    ) -> "Result":
        """Runs the circuit; see :func:`run`."""
        return run(self, shots=shots, seed=seed, expect=expect, bit_order=bit_order)

    def statevector(self, seed: Optional[int] = None, bit_order: str = "q0-left") -> np.ndarray:
        return self.run(seed=seed, bit_order=bit_order).statevector

    def probabilities(self, seed: Optional[int] = None, bit_order: str = "q0-left") -> np.ndarray:
        return self.run(seed=seed, bit_order=bit_order).probabilities

    def expectation(self, observable: str, seed: Optional[int] = None, bit_order: str = "q0-left") -> float:
        return self.run(seed=seed, bit_order=bit_order).expectation(observable)

    def __str__(self) -> str:
        return self.source

    def __repr__(self) -> str:
        lines = [l for l in self.source.splitlines() if l.strip()]
        head = "; ".join(lines[:3]) + ("; ..." if len(lines) > 3 else "")
        return f"<cliq.Circuit qubits={self.qubits}: {head}>"

    def __eq__(self, other) -> bool:
        return isinstance(other, Circuit) and other.source == self.source

    def __hash__(self) -> int:
        return hash(self.source)


class Term:
    """One Pauli string of an observable: label (``Z0 Z1``), coefficient and value."""

    __slots__ = ("pauli", "coeff", "value")

    def __init__(self, pauli: str, coeff: float, value: float):
        self.pauli, self.coeff, self.value = pauli, coeff, value

    def __repr__(self) -> str:
        return f"Term({self.pauli!r}, coeff={self.coeff}, value={self.value})"


class Result:
    """The outcome of :func:`run`: the final state of one run, and sampled shots if asked.

    Attributes:
        qubits: number of qubits.
        seed: the seed used (pass it back to reproduce the run).
        bit_order: ``"q0-left"`` or ``"qiskit"``.
        statevector: complex amplitudes (numpy array) in ``bit_order``.
        probabilities: ``|amplitude|^2`` (numpy array) in ``bit_order``.
        marginals: array of shape ``(qubits, 2)``, row ``q`` = ``[P(q=0), P(q=1)]``.
        measured: ``{qubit: value}`` for the measurements the run made.
        shots: number of shots, or ``None``.
        counts: ``{bitstring: count}`` over the shots (empty without shots).
        memory: every shot's bitstring, in order (``None`` without shots).
        marginal_counts: array ``(qubits, 2)`` of per-qubit outcome counts over the shots.
        expectations: ``{observable: value}`` for the observables passed as ``expect``.
        warnings: warnings the parser gave.
    """

    def __init__(self, raw, shots, bit_order_qiskit: bool, expect: Sequence[str]):
        n, seed, sv, measured, samples, exps, warnings = raw
        self.qubits: int = n
        self.seed: int = seed
        self.bit_order = "qiskit" if bit_order_qiskit else "q0-left"
        self._qiskit = bit_order_qiskit
        amps = np.array([complex(re, im) for re, im in sv], dtype=complex)
        self._amps = amps  # CLIQ order
        if bit_order_qiskit and n > 1:
            idx = np.array([_reverse_bits(i, n) for i in range(len(amps))])
            ordered = np.empty_like(amps)
            ordered[idx] = amps
        else:
            ordered = amps.copy()
        self.statevector: np.ndarray = ordered
        self.probabilities: np.ndarray = np.abs(ordered) ** 2
        p = np.abs(amps) ** 2
        marg = np.zeros((n, 2))
        for q in range(n):
            bit = (np.arange(len(p)) >> (n - 1 - q)) & 1
            marg[q, 0] = p[bit == 0].sum()
            marg[q, 1] = p[bit == 1].sum()
        self.marginals: np.ndarray = marg
        self.measured: Dict[int, int] = dict(measured)
        self.shots: Optional[int] = shots
        self._samples: Optional[List[int]] = samples
        self.memory: Optional[List[str]] = (
            None if samples is None else [self._bits(i, n) for i in samples]
        )
        counts: Dict[str, int] = {}
        mc = np.zeros((n, 2), dtype=int)
        for i in samples or []:
            b = self._bits(i, n)
            counts[b] = counts.get(b, 0) + 1
            for q in range(n):
                mc[q, (i >> (n - 1 - q)) & 1] += 1
        self.counts: Dict[str, int] = dict(sorted(counts.items()))
        self.marginal_counts: np.ndarray = mc
        self.expectations: Dict[str, float] = {
            obs: v for obs, (v, _terms) in zip(expect, exps)
        }
        self._expectation_terms = {
            obs: [Term(*t) for t in terms] for obs, (_v, terms) in zip(expect, exps)
        }
        self.warnings: List[str] = list(warnings)

    def _bits(self, idx: int, width: int) -> str:
        b = format(idx, f"0{width}b") if width else ""
        return b[::-1] if self._qiskit else b

    def _check_qubits(self, qubits: Sequence[int]) -> List[int]:
        qs = [int(q) for q in qubits]
        for k, q in enumerate(qs):
            if not 0 <= q < self.qubits:
                raise ValueError(f"qubit {q} is not in the circuit (0..{self.qubits - 1})")
            if q in qs[:k]:
                raise ValueError(f"qubit {q} is named twice")
        return qs

    @staticmethod
    def _sub_index(i: int, n: int, qs: Sequence[int]) -> int:
        out = 0
        for q in qs:
            out = (out << 1) | ((i >> (n - 1 - q)) & 1)
        return out

    def get_counts(self, qubits: Optional[Sequence[int]] = None) -> Dict[str, int]:
        """Counts over the shots, on all qubits or only on ``qubits`` (in that order)."""
        if self._samples is None:
            raise ValueError("this result has no shots: run with shots=N")
        if qubits is None:
            return dict(self.counts)
        qs = self._check_qubits(qubits)
        c: Dict[str, int] = {}
        for i in self._samples:
            b = self._bits(self._sub_index(i, self.qubits, qs), len(qs))
            c[b] = c.get(b, 0) + 1
        return dict(sorted(c.items()))

    def distribution(
        self, qubits: Optional[Sequence[int]] = None, tol: float = 1e-12
    ) -> Dict[str, float]:
        """``{bitstring: probability}`` of the final state, on all qubits or on ``qubits``,
        leaving out outcomes with probability ``<= tol``."""
        n = self.qubits
        qs = list(range(n)) if qubits is None else self._check_qubits(qubits)
        p = np.abs(self._amps) ** 2
        acc: Dict[str, float] = {}
        for i, pi in enumerate(p):
            if pi <= 0:
                continue
            b = self._bits(self._sub_index(i, n, qs), len(qs))
            acc[b] = acc.get(b, 0.0) + float(pi)
        return {b: v for b, v in sorted(acc.items()) if v > tol}

    def expectation(self, observable: str, terms: bool = False):
        """``<psi|O|psi>`` for a Pauli sum such as ``"Z0 Z1 + 0.5*X0"`` or ``"ZZ"`` (compact
        strings follow ``bit_order``). With ``terms=True``, returns ``(value, [Term, ...])``."""
        if observable in self.expectations and not terms:
            return self.expectations[observable]
        sv = [(float(a.real), float(a.imag)) for a in self._amps]
        value, ts = _call(_native.expectation, observable, sv, self._qiskit)
        return (value, [Term(*t) for t in ts]) if terms else value

    def __repr__(self) -> str:
        shots = f", shots={self.shots}" if self.shots else ""
        return f"<cliq.Result qubits={self.qubits} seed={self.seed}{shots}>"


CircuitLike = Union[Circuit, str]


def _circuit(c: CircuitLike) -> Circuit:
    if isinstance(c, Circuit):
        return c
    if isinstance(c, os.PathLike):
        return load(c)
    if isinstance(c, str):
        if "\n" not in c and c.lower().endswith((".cliq", ".qasm")) and os.path.isfile(c):
            return load(c)
        return Circuit(c)
    # Qiskit and Cirq circuits, without importing either library up front
    mod = type(c).__module__.split(".")[0]
    if mod == "qiskit":
        return from_qiskit(c)
    if mod == "cirq":
        return from_cirq(c)
    raise TypeError(
        f"expected a cliq.Circuit, CLIQ source, a file path, or a Qiskit/Cirq circuit, not {type(c).__name__}"
    )


def run(
    circuit: CircuitLike,
    shots: Optional[int] = None,
    seed: Optional[int] = None,
    expect: Union[str, Iterable[str], None] = None,
    bit_order: str = "q0-left",
) -> Result:
    """Runs ``circuit`` once from ``|0...0>`` (with its measurements and noise), and samples
    ``shots`` fresh runs for :attr:`Result.counts` when asked.

    ``circuit`` is a :class:`Circuit`, CLIQ source text, a path to a ``.cliq``/``.qasm`` file,
    or a Qiskit/Cirq circuit. ``seed`` makes every random choice repeatable; without it
    ``CLIQ_SEED`` is used, and without that a fresh seed (reported as ``Result.seed``).
    ``expect`` is an observable or a list of them, reported in ``Result.expectations``.
    The results match ``cliq FILE --json --seed SEED --shots SHOTS``.
    """
    c = _circuit(circuit)
    if shots is not None:
        shots = int(shots)
        if shots <= 0:
            raise ValueError("shots is a positive whole number")
    if seed is None:
        seed = _native.default_seed()
    seed = int(seed)
    if seed < 0:
        raise ValueError("seed is a whole number >= 0")
    if expect is None:
        exps: List[str] = []
    elif isinstance(expect, str):
        exps = [expect]
    else:
        exps = list(expect)
    q = _qiskit_order(bit_order)
    raw = _call(_native.simulate, c.source, seed, shots, exps, q)
    return Result(raw, shots, q, exps)


def statevector(circuit: CircuitLike, seed: Optional[int] = None, bit_order: str = "q0-left") -> np.ndarray:
    """The final state vector of one run (measurements collapse it, so pass a seed to
    repeat a circuit that measures)."""
    return run(circuit, seed=seed, bit_order=bit_order).statevector


def probabilities(circuit: CircuitLike, seed: Optional[int] = None, bit_order: str = "q0-left") -> np.ndarray:
    """``|amplitude|^2`` of the final state vector."""
    return run(circuit, seed=seed, bit_order=bit_order).probabilities


def expectation(
    circuit: CircuitLike,
    observable: Union[str, Sequence[str]],
    seed: Optional[int] = None,
    bit_order: str = "q0-left",
):
    """``<psi|O|psi>`` of the final state for a Pauli sum (``"Z0 Z1 + 0.5*X0"``, ``"ZZ"``),
    or a list of values for a list of observables."""
    if isinstance(observable, str):
        return run(circuit, seed=seed, expect=observable, bit_order=bit_order).expectations[observable]
    obs = list(observable)
    r = run(circuit, seed=seed, expect=obs, bit_order=bit_order)
    return [r.expectations[o] for o in obs]


def load(path: Union[str, os.PathLike], format: Optional[str] = None) -> Circuit:
    """A circuit from a ``.cliq`` or OpenQASM file. ``format`` is ``"cliq"`` or ``"qasm"``;
    by default ``.qasm`` files are read as OpenQASM and the rest as CLIQ."""
    p = os.fspath(path)
    with open(p, "rb") as f:
        text = f.read().decode("utf-8", errors="replace")
    fmt = (format or ("qasm" if p.lower().endswith(".qasm") else "cliq")).lower()
    if fmt in ("qasm", "openqasm"):
        return Circuit.from_qasm(text)
    if fmt == "cliq":
        return Circuit(text)
    raise ValueError(f"format is 'cliq' or 'qasm', not {format!r}")


def from_qasm(text: str) -> Circuit:
    """A circuit from OpenQASM 2.0 or 3.0 text."""
    return Circuit.from_qasm(text)


def to_qasm(circuit: CircuitLike, version: int = 3) -> str:
    """The circuit as OpenQASM 3.0 or 2.0 text."""
    return _circuit(circuit).to_qasm(version)
