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

import json
import operator
import os
import re
from dataclasses import dataclass, field
from typing import Any, Dict, Iterable, List, Optional, Sequence, Tuple, Union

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
    "noise_report",
    "NoiseReport",
    "mitigate",
    "Mitigated",
    "load",
    "from_qasm",
    "to_qasm",
    "mapping",
    "Mapping",
    "MapStep",
    "chips",
    "CompareRow",
    "check_routed",
    "RoutedReport",
    "OffLink",
    "from_qiskit",
    "from_cirq",
    "to_qiskit",
    "simulate",
    "SimResult",
    "vqe",
    "VqeResult",
    "uccsd",
    "maxcut",
    "hamiltonian",
    "CliqError",
    "hardware",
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


# the first statement of an OpenQASM program, after its comments
_OPENQASM = re.compile(r"(?:\s|//[^\n]*\n|/\*[^*]*\*+(?:[^/*][^*]*\*+)*/)*OPENQASM\b")


# a `NOISE FROM "file"` line: its file starts at the circuit file's folder
_NOISE_FROM = re.compile(r'^([ \t]*noise[ \t]+from[ \t]+")([^"\n]+)(")', re.IGNORECASE | re.MULTILINE)


def _folder(c) -> Optional[str]:
    """The folder of the file a circuit came from, if it came from one."""
    path = _file_of(c)
    return None if path is None else os.path.dirname(path)


def _reverse_bits(i: int, n: int) -> int:
    return int(format(i, f"0{n}b")[::-1], 2) if n else 0


# a MAP: text ("0->2, 1->0"), {circuit qubit: chip qubit}, a list whose entry i is the chip qubit
# of circuit qubit i (Qiskit's initial_index_layout()), or the path of a .json layout file
MapLike = Union[str, Dict[Union[int, str], int], Sequence[int], os.PathLike, None]
# a chip: its CHIP words ("line 5", "ibm_torino"), a chip file, a list of coupled pairs, a Qiskit
# CouplingMap or backend, or a pytket Architecture
ChipLike = Any


class Circuit:
    """A CLIQ circuit, kept as CLIQ source text.

    Make one from CLIQ source (``Circuit("H [0]")``), a file (:func:`load`), OpenQASM
    (:meth:`from_qasm`), a Qiskit ``QuantumCircuit`` (:func:`from_qiskit`) or a Cirq
    ``Circuit`` (:func:`from_cirq`). Text that starts with ``OPENQASM`` is read as OpenQASM,
    here and in :func:`run` and :func:`simulate`. The source is checked when the circuit is made.
    """

    def __init__(
        self,
        source: str,
        _qasm: Optional[Tuple[str, str]] = None,
        _path: Optional[str] = None,
    ):
        if isinstance(source, Circuit):
            source, _qasm, _path = source.source, source._qasm, source._path
        if not isinstance(source, str):
            raise TypeError(f"Circuit takes CLIQ source text, not {type(source).__name__}")
        if _qasm is None and _OPENQASM.match(source):
            _qasm = (source, _call(_native.qasm_to_cliq, source))
            source = _qasm[1]
        self.source = source
        # an OpenQASM program and its translation, when `source` is one
        self._qasm = _qasm
        # the file it was loaded from: CHIP file and NOISE FROM lines are looked up beside it
        self._path = _path
        self.qubits: int = _call(_native.qubits, *self._program(), path=_path)

    def _program(self) -> Tuple[str, bool]:
        """What to run, and whether it is OpenQASM: the program the circuit came from has the bits
        its counts are over and the line numbers for messages, unless ``source`` was changed."""
        if self._qasm is not None and self._qasm[1] == self.source:
            return self._qasm[0], True
        return self.source, _OPENQASM.match(self.source) is not None

    @classmethod
    def from_qasm(cls, text: str) -> "Circuit":
        """A circuit from an OpenQASM 2.0 or 3.0 program (text, not a path).

        When the program measures into classical bits, the counts of its shots are over those
        bits: see :attr:`Result.registers`."""
        source = _call(_native.qasm_to_cliq, text)
        return cls(source, (text, source))

    @classmethod
    def from_file(cls, path: Union[str, os.PathLike], format: Optional[str] = None) -> "Circuit":
        """A circuit from a ``.cliq`` or ``.qasm`` file (``format`` overrides the extension)."""
        return load(path, format=format)

    def to_qasm(
        self,
        version: int = 3,
        mapped: bool = False,
        chip: ChipLike = None,
        map: MapLike = None,
        minimize: Optional[str] = None,
    ) -> str:
        """The circuit as OpenQASM 3.0 (``version=3``) or 2.0. One that came from an OpenQASM
        program keeps the program's classical registers. ``mapped=True``: see :func:`to_qasm`."""
        if mapped:
            return to_qasm(self, version=version, mapped=True, chip=chip, map=map, minimize=minimize)
        if chip is not None or map is not None or minimize is not None:
            raise ValueError("chip, map and minimize are for mapped=True")
        if version not in (2, 3):
            raise ValueError("version is 2 or 3")
        program, qasm = self._program()
        text, _warnings = _call(
            _native.cliq_to_qasm, program, version == 3, qasm, path=self._path
        )
        return text

    def run(
        self,
        shots: Optional[int] = None,
        seed: Optional[int] = None,
        expect: Union[str, Iterable[str], None] = None,
        bit_order: str = "q0-left",
        chip: ChipLike = None,
        map: MapLike = None,
        minimize: str = "swaps",
        noise: Union[str, os.PathLike, None] = None,
        legacy_seed: bool = False,
    ) -> "Result":
        """Runs the circuit; see :func:`run`."""
        return run(
            self, shots=shots, seed=seed, expect=expect, bit_order=bit_order,
            chip=chip, map=map, minimize=minimize, noise=noise, legacy_seed=legacy_seed,
        )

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
        # two programs with the same gates can count different bits
        return isinstance(other, Circuit) and other._key() == self._key()

    def __hash__(self) -> int:
        return hash(self._key())

    def _key(self):
        # the same text reads other noise files from another folder
        program = self._program()
        return program, _folder(self) if _NOISE_FROM.search(program[0]) else None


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
        counts: ``{bitstring: count}`` over the shots (empty without shots). The bitstrings hold
            every qubit; for an OpenQASM, Qiskit or Cirq circuit that measures into classical
            bits they hold those bits, bit 0 of the first register first, with a space between
            registers (with ``bit_order="qiskit"``, the text Qiskit's ``get_counts()`` gives).
        memory: every shot's bitstring, in order (``None`` without shots).
        registers: ``{name: bits}`` of the classical registers ``counts`` and ``memory`` are over;
            empty when they are over the qubits.
        marginal_counts: array ``(qubits, 2)`` of per-qubit outcome counts over the shots.
        expectations: ``{observable: value}`` for the observables passed as ``expect``.
        warnings: warnings the parser gave.
    """

    def __init__(self, raw, shots, bit_order_qiskit: bool, expect: Sequence[str]):
        n, seed, sv, measured, samples, registers, records, exps, warnings = raw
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
        self.registers: Dict[str, int] = dict(registers)
        self.memory: Optional[List[str]] = None
        if samples is not None and registers:
            self.memory = [r[::-1] for r in records] if bit_order_qiskit else records
        elif samples is not None:
            self.memory = [self._bits(i, n) for i in samples]
        counts: Dict[str, int] = {}
        for b in self.memory or []:
            counts[b] = counts.get(b, 0) + 1
        mc = np.zeros((n, 2), dtype=int)
        for i in samples or []:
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
        """:attr:`counts`, or the counts of only ``qubits`` (in that order), as the qubits are at
        the end of every shot."""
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
    chip: ChipLike = None,
    map: MapLike = None,
    minimize: str = "swaps",
    noise: Union[str, os.PathLike, None] = None,
    legacy_seed: bool = False,
) -> Result:
    """Runs ``circuit`` once from ``|0...0>`` (with its measurements and noise), and samples
    ``shots`` fresh runs for :attr:`Result.counts` when asked.

    ``circuit`` is a :class:`Circuit`, CLIQ source text, a path to a ``.cliq``/``.qasm`` file,
    or a Qiskit/Cirq circuit. ``seed`` makes every random choice repeatable; without it
    ``CLIQ_SEED`` is used, and without that a fresh seed (reported as ``Result.seed``).
    ``expect`` is an observable or a list of them, reported in ``Result.expectations``.
    The results match ``cliq FILE --json --seed SEED --shots SHOTS``.

    With ``NOISE SWAP`` or ``NOISE LINK`` lines the circuit runs routed on its chip, and
    ``chip``, ``map`` and ``minimize`` (those of :func:`mapping`) change the result; without
    those lines they change nothing and are refused.

    ``noise`` is the path of a noise file, read after the circuit (``cliq --noise``). Every
    ``NOISE`` line works in it and in the circuit, among them ``T1``, ``T2``, ``TIME``, ``IDLE``,
    ``DEP2``, ``MEAS_ERROR`` with two rates and ``CHANNEL`` with its ``KRAUS:`` line. With
    noise and a seed, ``legacy_seed=True`` draws from the seed as CLIQ 2.6.0 and earlier did.
    """
    placed = chip is not None or map is not None
    if not placed:
        circuit = _circuit(circuit)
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
    text, qasm = _source(circuit) if placed else circuit._program()
    raw = _call(
        _native.simulate, text, seed, shots, exps, q, qasm,
        _chip_text(chip), _map_text(map, text, qasm, _file_of(circuit)), minimize,
        None if noise is None else os.fspath(noise), bool(legacy_seed),
        path=_file_of(circuit),
    )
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
        return Circuit(text, _path=os.path.abspath(p))
    raise ValueError(f"format is 'cliq' or 'qasm', not {format!r}")


def from_qasm(text: str) -> Circuit:
    """A circuit from OpenQASM 2.0 or 3.0 text."""
    return Circuit.from_qasm(text)


def to_qasm(
    circuit: CircuitLike,
    version: int = 3,
    mapped: bool = False,
    chip: ChipLike = None,
    map: MapLike = None,
    minimize: Optional[str] = None,
) -> str:
    """The circuit as OpenQASM 3.0 or 2.0 text.

    ``mapped=True`` writes it on the chip's qubits with the routing SWAPs included, like
    ``cliq FILE --to-qasm --mapped`` (``--to-qasm2`` with ``version=2``). ``chip``, ``map`` and
    ``minimize`` are those of :func:`mapping`."""
    if not mapped:
        return _circuit(circuit).to_qasm(version, chip=chip, map=map, minimize=minimize)
    if version not in (2, 3):
        raise ValueError("version is 2 or 3")
    program, qasm = _source(circuit)
    text, _warnings = _call(
        _native.mapped_qasm, program, _chip_text(chip),
        _map_text(map, program, qasm, _file_of(circuit)),
        version == 3, qasm, minimize or "swaps", path=_file_of(circuit),
    )
    return text


# ---- placing a circuit on a chip ----


@dataclass(frozen=True)
class MapStep:
    """One gate of :attr:`Mapping.steps`: its line, its circuit qubits (controls first) and the
    pairs of chip qubits swapped for it, in order."""

    line: int
    gate: str
    qubits: List[int]
    swaps: List[Tuple[int, int]]


@dataclass(frozen=True)
class CompareRow:
    """One router's result on the same circuit and chip, in :attr:`Mapping.compare`.

    ``router`` is ``"walk"`` (CLIQ's first router), ``"look-ahead"`` or ``"exact"``; ``exact``
    says no routing needs fewer SWAPs; ``used`` marks the routing the :class:`Mapping` shows;
    ``mapping`` is this router's start and ``link_swaps`` its SWAPs on each of ``links``."""

    router: str
    swaps: int
    depth: int
    exact: bool
    used: bool
    mapping: List[int]
    link_swaps: List[int]


@dataclass(frozen=True)
class Mapping:
    """Where a circuit sits on a chip and what that costs: the fields of ``cliq map --json``.

    ``mapping[q]`` is the chip qubit of circuit qubit ``q``; ``links`` the coupled pairs of chip
    qubits; ``positions`` where to draw each chip qubit (x and y in 0..1); ``how`` is
    ``"yours"``, ``"suggested"`` or ``"mixed"``; ``map_line`` the ``MAP`` line that gives this mapping.
    ``minimize`` is what was asked for; ``exact`` says no routing with the gates in this order
    needs fewer SWAPs; ``link_swaps`` counts the SWAPs on each of ``links``; ``compare`` is empty
    unless it was asked for. With ``NOISE SWAP`` or ``LINK`` lines ``link_noise`` is the chance
    of an error after a SWAP on each of ``links``, and ``no_swap_error`` the chance that no SWAP
    goes wrong; without them they are empty and ``None``.
    """

    chip: str
    chip_qubits: int
    links: List[Tuple[int, int]]
    positions: List[Tuple[float, float]]
    names: List[str]
    mapping: List[int]
    how: str
    swaps: int
    two_qubit_gates: int
    depth_before: int
    depth_after: int
    steps: List[MapStep]
    map_line: str
    notes: List[str]
    minimize: str
    exact: bool
    link_swaps: List[int]
    compare: List[CompareRow]
    link_noise: List[float] = field(default_factory=list)
    no_swap_error: Optional[float] = None


def mapping(
    circuit: CircuitLike,
    chip: ChipLike = None,
    map: MapLike = None,
    minimize: str = "swaps",
    compare: bool = False,
) -> Mapping:
    """Places ``circuit`` on a chip and counts the SWAPs, like ``cliq map``.

    ``chip`` and ``map`` override the circuit's ``CHIP`` and ``MAP`` lines.

    ``chip`` is the words after ``CHIP`` (``"line 4"``, ``"grid 2x3"``, ``"ibm_torino"``, ...; see
    :func:`chips`), the path of a chip file (Qiskit, pytket or Braket JSON, or ``0-1, 1-2``
    text), coupled pairs ``[(0, 1), (1, 2)]`` (a list, set or numpy array), a Qiskit
    ``CouplingMap`` or backend, or a pytket ``Architecture``. Device qubit numbers are kept.

    ``map`` is ``"0->2, 1->0"``, ``{0: 2, "alice": 0}`` (circuit qubit, by number or ``DEFINE``
    name, to chip qubit), a list whose entry ``i`` is the chip qubit of circuit qubit ``i`` (as
    Qiskit's ``initial_index_layout()`` gives; entries for extra ancillas are ignored) or the
    path of a ``.json`` file holding either. Qubits left out get CLIQ's suggestion.
    :attr:`Mapping.mapping` is such a list, ready to be Qiskit's ``initial_layout``.

    ``minimize`` is what the router keeps small: ``"swaps"`` or ``"depth"`` (never deeper, but it
    can need many more SWAPs). ``compare=True`` also fills :attr:`Mapping.compare` with the old
    walk, the look-ahead and, on small chips, the exact router (``cliq map --compare``)."""
    program, qasm = _source(circuit)
    d = json.loads(
        _call(
            _native.mapping_json, program, _chip_text(chip),
            _map_text(map, program, qasm, _file_of(circuit)),
            qasm, minimize, compare, path=_file_of(circuit),
        )
    )
    d["links"] = [tuple(p) for p in d["links"]]
    d["positions"] = [tuple(p) for p in d["positions"]]
    d["steps"] = [
        MapStep(s["line"], s["gate"], s["qubits"], [tuple(p) for p in s["swaps"]]) for s in d["steps"]
    ]
    d["compare"] = [CompareRow(**row) for row in d["compare"]]
    return Mapping(**d)


def chips() -> List[Tuple[str, str]]:
    """The chips ``CHIP`` takes, as ``(name or pattern, description)``: ``cliq map --chips``."""
    return _native.chips()


def _file_of(c) -> Optional[str]:
    """The file the circuit comes from, if any: CLIQ looks a ``CHIP file`` line up beside it."""
    if isinstance(c, Circuit):
        return c._path
    if isinstance(c, os.PathLike) or (
        isinstance(c, str) and "\n" not in c and c.lower().endswith((".cliq", ".qasm")) and os.path.isfile(c)
    ):
        return os.path.abspath(c)
    return None


def _source(c) -> Tuple[str, bool]:
    """:func:`_program`, but a file is not checked first: its ``MAP`` may need the ``chip=``
    given here."""
    if isinstance(c, os.PathLike) or (
        isinstance(c, str) and "\n" not in c and c.lower().endswith((".cliq", ".qasm")) and os.path.isfile(c)
    ):
        path = os.fspath(c)
        with open(path, "rb") as f:
            text = f.read().decode("utf-8", errors="replace")
        return text, path.lower().endswith(".qasm") or _OPENQASM.match(text) is not None
    return _program(c)


def _file_text(path: os.PathLike) -> str:
    """``path`` as the command line would take it for a file, not for a chip's name."""
    p = os.fspath(path)
    if p.lower().endswith((".json", ".txt")) or os.sep in p or "/" in p:
        return p
    return os.path.join(os.curdir, p)


def _chip_text(chip: ChipLike) -> Optional[str]:
    """``chip`` as the words ``--chip`` takes. Objects become their pairs and qubits, so that
    CLIQ needs neither Qiskit nor pytket."""
    if chip is None or isinstance(chip, str):
        return chip
    if isinstance(chip, os.PathLike):
        return _file_text(chip)
    if type(chip).__module__.split(".")[0] == "pytket":
        return _pytket_text(chip)
    # Qiskit: a BackendV2 has .coupling_map and .num_qubits, an older one configuration()
    if hasattr(chip, "coupling_map"):
        if chip.coupling_map is None:  # every pair is joined
            return f"full {chip.num_qubits}"
        cm = chip.coupling_map
        return _device(cm.get_edges(), {*range(chip.num_qubits), *cm.physical_qubits})
    if hasattr(chip, "configuration"):
        config = chip.configuration()
        if config.coupling_map is None:
            return f"full {config.n_qubits}"
        return _device(config.coupling_map, range(config.n_qubits))
    if hasattr(chip, "get_edges"):  # CouplingMap
        return _device(chip.get_edges(), chip.physical_qubits)
    if isinstance(chip, (list, tuple, set, frozenset, np.ndarray)):
        return _device(sorted(chip, key=repr) if isinstance(chip, (set, frozenset)) else chip)
    raise TypeError(
        "chip is a CHIP description, a file path, pairs of qubits, a Qiskit CouplingMap or "
        f"backend, or a pytket Architecture, not {type(chip).__name__}"
    )


def _device(pairs, qubits=()) -> str:
    """``device 0-1, 1-2, 3``: the coupled pairs, then each of ``qubits`` that has no pair. A
    number that appears in neither is no qubit of the device."""
    out, paired = [], set()
    for pair in pairs:
        try:
            a, b = (operator.index(x) for x in pair)
        except (TypeError, ValueError):
            raise CliqError(f"chip: {pair!r} is not a pair of qubit numbers") from None
        paired.update((a, b))
        out.append(f"{a}-{b}")
    out.extend(str(q) for q in sorted(set(qubits) - paired))
    if not out:
        raise CliqError("chip: no coupled pairs")
    return "device " + ", ".join(out)


def _pytket_text(arch) -> str:
    """A pytket ``Architecture``. Nodes keep their number when each has one index in the same
    register (``node[5]`` is chip qubit 5); otherwise (a grid, say) they are numbered in order."""
    if type(arch).__name__ == "FullyConnected":
        return f"full {len(arch.nodes)}"
    nodes = sorted(arch.nodes)
    if all(len(n.index) == 1 for n in nodes) and len({n.reg_name for n in nodes}) <= 1:
        number = {n: n.index[0] for n in nodes}
    else:
        number = {n: i for i, n in enumerate(nodes)}
    return _device(((number[a], number[b]) for a, b in arch.coupling), number.values())


def _map_text(m: MapLike, program: str, qasm: bool, path: Optional[str]) -> Optional[str]:
    if m is None or isinstance(m, str):
        return m
    if isinstance(m, os.PathLike):
        return _file_text(m)
    if not isinstance(m, dict):
        # a list: entry i is circuit qubit i's; a transpiler lists its ancillas after them
        entries = list(m)
        try:
            n = _native.qubits(program, qasm, path=path)
        except ValueError:
            n = len(entries)  # the run reports what is wrong with the program
        m = dict(enumerate(entries[:n]))
    pairs = []
    for q, p in m.items():
        # a circuit qubit is its number or its DEFINE name; CLIQ looks the name up
        try:
            q = q if isinstance(q, str) and q.isidentifier() else operator.index(q)
            pairs.append(f"{q}->{operator.index(p)}")
        except TypeError:
            raise CliqError(
                f"map={{{q!r}: {p!r}}}: a key is a circuit qubit (a number or a DEFINE name) "
                "and a value is a chip qubit number"
            ) from None
    return ", ".join(pairs)


# ---- checking a circuit that is already on chip qubits ----


@dataclass(frozen=True)
class OffLink:
    """A gate on chip qubits the chip does not join: its line, name and qubits."""

    line: int
    gate: str
    qubits: List[int]


@dataclass(frozen=True)
class RoutedReport:
    """What :func:`check_routed` found: the fields of ``cliq map FILE --routed --json``.

    ``ok`` is true when every gate sits on coupled qubits; ``off_link`` lists the ones that do
    not. ``swaps`` counts the SWAP gates and ``qubits_used`` the chip qubits the circuit touches.
    """

    chip: str
    chip_qubits: int
    qubits_used: List[int]
    two_qubit_gates: int
    swaps: int
    depth: int
    off_link: List[OffLink]
    ok: bool


def check_routed(circuit: CircuitLike, chip: ChipLike) -> RoutedReport:
    """Checks a circuit that is already written on chip qubits, such as one Qiskit transpiled:
    qubit ``i`` of the circuit is chip qubit ``i``, and nothing is moved or routed. Like
    ``cliq map FILE --routed``.

    ``chip`` is as in :func:`mapping`."""
    if chip is None:
        raise TypeError("check_routed needs a chip to check against")
    program, qasm = _routed_source(circuit)
    d = json.loads(
        _call(_native.routed_json, program, _chip_text(chip), qasm, path=_file_of(circuit))
    )
    d["off_link"] = [OffLink(**g) for g in d["off_link"]]
    return RoutedReport(**d)


def _routed_source(c) -> Tuple[str, bool]:
    """:func:`_source`, but a Qiskit circuit goes straight to OpenQASM: a transpiled one has every
    qubit of the chip, more than a :class:`Circuit` may."""
    if type(c).__module__.split(".")[0] == "qiskit":
        from qiskit import qasm2, qasm3

        try:
            return qasm2.dumps(c), True
        except Exception:
            return qasm3.dumps(c), True
    return _source(c)


# ---- other backends: density matrix, stabilizer, matrix product state ----

BACKENDS = ("statevector", "density", "stabilizer", "mps")


def _program(c) -> Tuple[str, bool]:
    """The text for any input of :func:`run`, and whether it is OpenQASM. Plain text is passed
    through unchecked, so wide circuits (more than 24 qubits) reach the stabilizer and MPS
    backends; the backend reports any error itself."""
    if isinstance(c, str) and not (
        "\n" not in c and c.lower().endswith((".cliq", ".qasm")) and os.path.isfile(c)
    ):
        return c, _OPENQASM.match(c) is not None
    return _circuit(c)._program()


class SimResult:
    """The document ``cliq FILE --json`` prints on one backend, as attributes.

    Which attributes are set depends on the backend; the others are ``None``:

    ======================  ===========================================================
    ``counts``              with ``shots``: ``{bitstring: how often}`` (see :class:`Result`)
    ``registers``           ``{name: bits}`` when ``counts`` is over classical registers
    ``marginals``           ``(qubits, 2)`` array: P(0), P(1) of every qubit
    ``expectations``        ``{observable: value}`` for the ``expect`` argument
    ``statevector``         complex array (statevector and mps backends, unless ``state=False``)
    ``probabilities``       real array, same condition (the density backend always has it)
    ``density_matrix``      complex ``(2^n, 2^n)`` array (density backend)
    ``purity``, ``trace``   ``Tr(rho^2)`` and ``Tr(rho)`` (density backend)
    ``bond_dimensions``     bond size at every cut; also ``max_bond``, ``truncation_error``,
                            ``fidelity_estimate`` (mps backend)
    ``memory``              with ``memory=True``: the bitstring of every shot
    ``mitigation``          with ``mitigate``: ``{observable: Mitigated}``
    ``approximate``         ``True`` when the stabilizer backend approximated relaxation
    ======================  ===========================================================

    ``data`` is the whole JSON document as a dict.
    """

    def __init__(self, data: Dict, warnings: Sequence[str]):
        self.data = data
        self.warnings: List[str] = list(warnings)
        self.mode: str = data.get("mode", "statevector")
        self.qubits: int = data["qubits"]
        self.seed: int = data["seed"]
        self.shots: Optional[int] = data.get("shots")
        self.counts: Optional[Dict[str, int]] = data.get("counts")
        self.memory: Optional[List[str]] = data.get("memory")
        self.registers: Dict[str, int] = {r["name"]: r["size"] for r in data.get("registers", [])}
        self.measured: Dict[int, int] = {int(q): int(v) for q, v in data.get("measured", {}).items()}
        m = data.get("marginals")
        self.marginals = np.array(m, dtype=float) if m is not None else None
        self.expectations: Dict[str, float] = {e["observable"]: e["value"] for e in data.get("expectations", [])}
        sv = data.get("statevector")
        self.statevector = np.array([complex(a, b) for a, b in sv]) if sv is not None else None
        pr = data.get("probabilities")
        self.probabilities = np.array(pr, dtype=float) if pr is not None else None
        dm = data.get("density_matrix")
        self.density_matrix = (
            np.array([[complex(a, b) for a, b in row] for row in dm]) if dm is not None else None
        )
        self.purity: Optional[float] = data.get("purity")
        self.trace: Optional[float] = data.get("trace")
        self.bond_dimensions: Optional[List[int]] = data.get("bond_dimensions")
        self.max_bond: Optional[int] = data.get("max_bond")
        self.truncation_error: Optional[float] = data.get("truncation_error")
        self.fidelity_estimate: Optional[float] = data.get("fidelity_estimate")
        self.subset: Optional[Dict] = data.get("subset")
        m = data.get("mitigation")
        self.mitigation: Optional[Dict[str, "Mitigated"]] = _mitigated(m) if m else None
        self.approximate: bool = bool(data.get("approximate"))

    def expectation(self, observable: str) -> float:
        """The value computed for ``observable`` (it must have been passed as ``expect``)."""
        try:
            return self.expectations[observable.strip()]
        except KeyError:
            raise KeyError(f"{observable!r} was not asked for; pass it as expect=") from None

    def __repr__(self) -> str:
        bits = [f"mode={self.mode!r}", f"qubits={self.qubits}", f"seed={self.seed}"]
        if self.counts is not None:
            bits.append(f"counts={self.counts}")
        if self.purity is not None:
            bits.append(f"purity={self.purity:.6g}")
        if self.max_bond is not None:
            bits.append(f"max_bond={self.max_bond}")
        return "SimResult(" + ", ".join(bits) + ")"


def simulate(
    circuit: CircuitLike,
    backend: str = "statevector",
    shots: Optional[int] = None,
    seed: Optional[int] = None,
    expect: Union[str, Iterable[str], None] = None,
    bit_order: str = "q0-left",
    state: bool = True,
    qubits: Optional[Sequence[int]] = None,
    memory: bool = False,
    bond_dim: Optional[int] = None,
    cutoff: Optional[float] = None,
    chip: ChipLike = None,
    map: MapLike = None,
    minimize: str = "swaps",
    noise: Union[str, os.PathLike, None] = None,
    legacy_seed: bool = False,
    mitigate: Optional[str] = None,
    approximate: bool = False,
) -> SimResult:
    """Runs ``circuit`` on one of CLIQ's simulators and returns a :class:`SimResult`.

    ``backend`` is ``"statevector"`` (what :func:`run` uses), ``"density"`` (the density matrix,
    so ``NOISE`` is applied as exact channels; up to 13 qubits), ``"stabilizer"`` (Clifford
    circuits with thousands of qubits) or ``"mps"`` (matrix product state for low
    entanglement and many qubits; ``bond_dim`` and ``cutoff`` set the truncation). With
    ``NOISE``, the last two sample one noisy run per shot; the stabilizer backend takes Pauli
    errors and relaxation with ``T2 <= T1``, and with ``approximate=True`` also a longer ``T2``,
    as Pauli errors. ``mitigate`` (``"readout"``, ``"zne"`` or ``"readout,zne"``) also fills
    :attr:`SimResult.mitigation` for the ``expect`` observables, as :func:`mitigate` does.
    Pass ``state=False`` to leave out the state vector and probabilities, which have ``2**n``
    entries. ``chip``, ``map`` and ``minimize`` are those of :func:`run` (only with
    ``NOISE SWAP`` or ``NOISE LINK``), ``noise`` and ``legacy_seed`` too. The numbers match ``cliq FILE --json --seed SEED`` with
    the same options.
    """
    b = backend.lower().replace("-", "_")
    if b in ("state_vector",):
        b = "statevector"
    if b in ("density_matrix",):
        b = "density"
    if b not in BACKENDS:
        raise ValueError(f"backend is one of {', '.join(BACKENDS)}, not {backend!r}")
    if shots is not None:
        shots = int(shots)
        if shots <= 0:
            raise ValueError("shots is a positive whole number")
    seed = _native.default_seed() if seed is None else int(seed)
    if seed < 0:
        raise ValueError("seed is a whole number >= 0")
    if expect is None:
        exps: List[str] = []
    elif isinstance(expect, str):
        exps = [expect]
    else:
        exps = list(expect)
    placed = chip is not None or map is not None
    program, qasm = _source(circuit) if placed else _program(circuit)
    text, warnings = _call(
        _native.run_json,
        program,
        b,
        seed,
        shots,
        exps,
        None if qubits is None else [int(q) for q in qubits],
        bool(memory),
        bool(state),
        _qiskit_order(bit_order),
        None if bond_dim is None else int(bond_dim),
        None if cutoff is None else float(cutoff),
        qasm,
        _chip_text(chip),
        _map_text(map, program, qasm, _file_of(circuit)),
        minimize,
        None if noise is None else os.fspath(noise),
        bool(legacy_seed),
        path=_file_of(circuit),
        mitigate=mitigate,
        approximate=bool(approximate),
    )
    return SimResult(json.loads(text), warnings)


# ---- error mitigation ----


@dataclass(frozen=True)
class Mitigated:
    """One observable as a noisy machine measures it (``raw``), and with noise taken back out
    (``mitigated``), each with its shot error; ``ideal`` is the value without noise."""

    ideal: float
    raw: float
    raw_error: float
    mitigated: float
    mitigated_error: float
    scales: List[Tuple[int, float, float]]
    """With ``zne``: ``(noise scale, value, error)`` of each run."""
    clipped: List[str]
    """Pauli terms whose corrected value left [-1, 1] and was cut back."""
    warnings: List[str] = field(default_factory=list)
    """Why the mitigated value means little, when it does (a readout error close to 50/50)."""


def _mitigated(m: Dict) -> Dict[str, Mitigated]:
    return {
        o["observable"]: Mitigated(
            o["ideal"], o["raw"], o["raw_error"], o["mitigated"], o["mitigated_error"],
            [(int(s["scale"]), s["value"], s["error"]) for s in o["scales"]],
            list(o["clipped"]),
            list(o.get("warnings", [])),
        )
        for o in m["observables"]
    }


def mitigate(
    circuit: CircuitLike,
    expect: Union[str, Iterable[str]],
    method: str = "readout,zne",
    shots: Optional[int] = None,
    seed: Optional[int] = None,
    bit_order: str = "q0-left",
    chip: ChipLike = None,
    map: MapLike = None,
    minimize: str = "swaps",
    noise: Union[str, os.PathLike, None] = None,
) -> Dict[str, Mitigated]:
    """Error mitigation (``cliq FILE --expect OBS --mitigate HOW``): ``{observable: Mitigated}``.

    ``method`` is ``"readout"`` (invert each qubit's readout errors), ``"zne"`` (run every gate
    1, 3 and 5 times over, ``G G^-1 G``, and extrapolate to no noise) or ``"readout,zne"``.
    ``shots`` are the measurements of each Pauli term (4096 by default). The chances come from
    the density matrix, so the circuit has at most 13 qubits and no ``if``/``while``. The other
    arguments are those of :func:`run`.
    """
    exps = [expect] if isinstance(expect, str) else list(expect)
    if shots is not None:
        shots = int(shots)
        if shots <= 0:
            raise ValueError("shots is a positive whole number")
    seed = _native.default_seed() if seed is None else int(seed)
    if seed < 0:
        raise ValueError("seed is a whole number >= 0")
    placed = chip is not None or map is not None
    program, qasm = _source(circuit) if placed else _program(circuit)
    text, _ = _call(
        _native.mitigate, program, exps, method, seed, shots, _qiskit_order(bit_order), qasm,
        _chip_text(chip), _map_text(map, program, qasm, _file_of(circuit)), minimize,
        None if noise is None else os.fspath(noise),
        path=_file_of(circuit),
    )
    return _mitigated(json.loads(text))


@dataclass
class NoiseReport:
    """What :func:`noise_report` found. The bitstrings are in ``bit_order``."""

    qubits: int
    method: str
    """``"density"`` (exact) or ``"shots"``."""
    shots: Optional[int]
    seed: int
    chip: Optional[str]
    """The chip of ``NOISE FROM``, such as ``"ibm_fez"``."""
    chip_date: Optional[str]
    """The day its noise data was measured: a snapshot, not today's machine."""
    notes: List[str]
    ideal: Dict[str, float]
    noisy: Dict[str, float]
    outcomes_total: int
    """How many outcomes either side sees. ``ideal`` and ``noisy`` hold at most the 4096
    likeliest (a warning says when they are cut); the distance and fidelities use all."""
    total_variation: float
    hellinger_fidelity: float
    state_fidelity: Optional[float]
    """``<ideal|rho|ideal>`` before the readout; exact runs of circuits without measurements."""
    sources: List[Dict[str, object]]
    """One dict for each source of noise, the most harmful first: ``source``, ``gain`` (of
    Hellinger fidelity with it off), ``fidelity_without``, ``state_fidelity_without``."""
    warnings: List[str]


def noise_report(
    circuit: CircuitLike,
    shots: Optional[int] = None,
    seed: Optional[int] = None,
    bit_order: str = "q0-left",
    chip: ChipLike = None,
    map: MapLike = None,
    minimize: str = "swaps",
    noise: Union[str, os.PathLike, None] = None,
    legacy_seed: bool = False,
) -> NoiseReport:
    """What the noise of ``circuit`` does to it (``cliq noise FILE``): ideal and noisy chances
    side by side, how far apart they are, and what each source of noise costs.

    Up to 13 qubits without ``if``/``while`` blocks the noisy chances are exact; else, or with
    ``shots``, they are counted. ``noise`` is a noise file, or a chip such as ``"ibm_fez"``.
    The other arguments are those of :func:`run`.
    """
    if shots is not None:
        shots = int(shots)
        if shots <= 0:
            raise ValueError("shots is a positive whole number")
    seed = _native.default_seed() if seed is None else int(seed)
    if seed < 0:
        raise ValueError("seed is a whole number >= 0")
    placed = chip is not None or map is not None
    program, qasm = _source(circuit) if placed else _program(circuit)
    text, warnings = _call(
        _native.noise_report, program, seed, shots, _qiskit_order(bit_order), qasm,
        _chip_text(chip), _map_text(map, program, qasm, _file_of(circuit)), minimize,
        None if noise is None else os.fspath(noise), bool(legacy_seed),
        path=_file_of(circuit),
    )
    r = json.loads(text)
    on = r["chip"] or {}
    listed, total = len(r["outcomes"]), r["outcomes_total"]
    if total > listed:
        warnings = warnings + [
            f"ideal and noisy list the {listed} likeliest of {total} outcomes; "
            "the distance and fidelities use all of them"
        ]
    return NoiseReport(
        qubits=r["qubits"],
        method=r["method"],
        shots=r["shots"],
        seed=int(r["seed"]),
        chip=on.get("name"),
        chip_date=on.get("date"),
        notes=r["notes"],
        ideal={o["bits"]: o["ideal"] for o in r["outcomes"]},
        noisy={o["bits"]: o["noisy"] for o in r["outcomes"]},
        outcomes_total=total,
        total_variation=r["total_variation"],
        hellinger_fidelity=r["hellinger_fidelity"],
        state_fidelity=r["state_fidelity"],
        sources=r["sources"],
        warnings=warnings,
    )


# ---- VQE and the circuits and Hamiltonians that go with it ----


@dataclass
class VqeResult:
    """What :func:`vqe` found."""

    energy: float
    """The optimised energy."""
    exact_energy: Optional[float]
    """The exact ground energy, known up to 16 qubits (else ``None``)."""
    theta: np.ndarray
    """The optimised angle of every ``@`` knob, in the order they appear in the circuit."""
    circuit: Circuit
    """The ansatz with every ``@`` replaced by its optimised angle."""
    qubits: int
    params: int
    iterations: int
    evaluations: int
    history: np.ndarray
    """The energy after each iteration of the best start."""
    warnings: List[str]
    ideal_energy: Optional[float] = None
    """With ``NOISE``, ``energy`` is the noisy one and this the energy of the same angles
    without noise."""
    mitigated_energy: Optional[float] = None
    """With ``mitigate``: the corrected energy, and :attr:`mitigated_error` its shot error."""
    mitigated_error: Optional[float] = None
    measured_energy: Optional[float] = None
    """With ``shots`` or ``mitigate``: the energy as the noisy machine measures it, readout errors
    included (``energy`` leaves them out), and :attr:`measured_error` its shot error."""
    measured_error: Optional[float] = None

    @property
    def error(self) -> Optional[float]:
        """``|energy - exact_energy|``, when the exact energy is known."""
        return None if self.exact_energy is None else abs(self.energy - self.exact_energy)


def vqe(
    ansatz: Union[str, Circuit, os.PathLike],
    hamiltonian: str,
    iterations: int = 300,
    optimizer: str = "bfgs",
    init: str = "random",
    seed: Optional[int] = None,
    noise: Union[str, os.PathLike, None] = None,
    mitigate: Optional[str] = None,
    shots: Optional[int] = None,
) -> VqeResult:
    """Variational quantum eigensolver, as ``cliq FILE --vqe`` runs it.

    ``ansatz`` is CLIQ source (or a path to a ``.cliq`` file) in which the angles VQE may turn are
    written ``@``, as in ``Ry(@) [0]``; :func:`uccsd` and :func:`maxcut` make such circuits.
    ``hamiltonian`` is a Pauli sum (``"Z0 Z1 + 0.5*X0 X1"``) or OpenFermion text. ``optimizer`` is
    ``"bfgs"`` (default), ``"lbfgs"``, ``"cobyla"`` or ``"spsa"``; the best of several seeded
    starts wins, and ``init="zero"`` makes the first start all zeros (the Hartree-Fock state of a
    UCCSD circuit). ``seed`` varies the starts; the default is the one the command line uses.

    With ``NOISE`` lines (or ``noise=``, a noise file or a chip) the angles are refined on the
    energy of the density matrix (up to 13 qubits), which leaves readout errors out. ``shots`` per
    Pauli term also measures the energy as the machine would (``measured_energy``), and
    ``mitigate`` (see :func:`mitigate`) also estimates a corrected energy.
    """
    if init not in ("random", "zero"):
        raise ValueError("init is 'random' or 'zero'")
    if isinstance(ansatz, Circuit):
        src = ansatz.source
    elif isinstance(ansatz, os.PathLike) or (
        isinstance(ansatz, str) and "\n" not in ansatz and ansatz.lower().endswith(".cliq") and os.path.isfile(ansatz)
    ):
        with open(os.fspath(ansatz), "rb") as f:
            src = f.read().decode("utf-8", errors="replace")
    elif isinstance(ansatz, str):
        src = ansatz
    else:
        raise TypeError("ansatz is CLIQ source text, a cliq.Circuit or a path to a .cliq file")
    if seed is not None and int(seed) < 0:
        raise ValueError("seed is a whole number >= 0")
    r = _call(
        _native.vqe,
        src,
        hamiltonian,
        int(iterations),
        optimizer,
        init == "zero",
        None if seed is None else int(seed),
        path=_file_of(ansatz),
        noise=None if noise is None else os.fspath(noise),
        mitigate=mitigate,
        shots=None if shots is None else int(shots),
    )
    (qubits, params, energy, exact, theta, its, evals, history, circuit, warnings, ideal, (fixed, measured)) = r
    return VqeResult(
        ideal_energy=ideal,
        mitigated_energy=None if fixed is None else fixed[0],
        mitigated_error=None if fixed is None else fixed[1],
        measured_energy=None if measured is None else measured[0],
        measured_error=None if measured is None else measured[1],
        energy=energy,
        exact_energy=exact,
        theta=np.array(theta, dtype=float),
        circuit=Circuit(circuit),
        qubits=qubits,
        params=params,
        iterations=its,
        evaluations=evals,
        history=np.array(history, dtype=float),
        warnings=list(warnings),
    )


def uccsd(electrons: int, qubits: int) -> str:
    """A UCCSD ansatz in CLIQ source (``cliq ansatz uccsd``): Hartree-Fock preparation for
    ``electrons`` electrons in ``qubits`` spin orbitals, then one ``@`` knob per excitation. Pass it
    to :func:`vqe` with ``init="zero"``."""
    return _call(_native.uccsd, int(electrons), int(qubits))[0]


def maxcut(edges: str, layers: int = 1):
    """``(hamiltonian, ansatz)`` for MaxCut on a graph (``cliq hamiltonian --maxcut`` and ``cliq
    ansatz qaoa``). ``edges`` is ``"0-1,1-2"`` or weighted ``"0-1:2.5,1-2"``; the ansatz is a QAOA
    circuit with ``layers`` layers. Minimising the Hamiltonian maximises the cut."""
    return _call(_native.maxcut, edges, int(layers))


def hamiltonian(text: str) -> str:
    """A Hamiltonian in CLIQ's Pauli-sum syntax from OpenFermion's text (``cliq hamiltonian
    --openfermion``). CLIQ syntax passes through unchanged."""
    return _call(_native.hamiltonian, text)


# imported last: it uses _program above
from . import hardware  # noqa: E402
