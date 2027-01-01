"""Run CLIQ circuits on real quantum hardware (IBM Quantum, IonQ, Amazon Braket), and the helper
commands (``stats``, ``estimate``, ``explain``, ``tokens``, ``doctor``), from Python.

Everything here runs the same Rust code as the ``cliq run``, ``cliq devices``, ``cliq job`` ...
commands, so the checks, the estimate, the refusals and the results are the ones the command line
gives.

Nothing is sent to a provider unless you say so. :func:`preflight` and the helpers never submit
anything, and :func:`run` raises :class:`ConfirmationRequired` (after printing nothing and sending
nothing) unless it is given ``confirm=True``. A real job can cost money: read the estimate in the
exception, or from :func:`preflight`, first.

    >>> import cliq
    >>> from cliq import hardware
    >>> p = hardware.preflight("H [0]\\nX [0] [1]\\n", "ionq:simulator")   # sends nothing
    >>> p.valid
    True
    >>> job = hardware.run("H [0]\\nX [0] [1]\\n", "ionq:simulator", confirm=True)  # submits
    >>> job.result.counts                                                  # doctest: +SKIP
    {'00': 507, '11': 493}

Credentials come from the environment (``IONQ_API_KEY``, ``IQP_API_TOKEN`` and
``CLIQ_IBM_CRN``, ``AWS_ACCESS_KEY_ID`` / ``AWS_SECRET_ACCESS_KEY`` / ``CLIQ_BRAKET_S3_BUCKET``)
or from :func:`login`, which saves them where ``cliq login`` does. They are never printed or put
in an error message.
"""

from __future__ import annotations

import json
import threading
import os
import tempfile
import time
from dataclasses import dataclass, field
from typing import Any, Dict, List, Mapping, Optional, Sequence, Union

from . import _native

__all__ = [
    "HardwareError",
    "ConfirmationRequired",
    "Preflight",
    "HardwareResult",
    "JobStatus",
    "Job",
    "preflight",
    "run",
    "devices",
    "device",
    "job",
    "jobs",
    "login",
    "logout",
    "credentials",
    "tokens",
    "stats",
    "estimate",
    "explain",
    "doctor",
    "PROVIDERS",
]

PROVIDERS = ("ibm", "ionq", "braket")


class HardwareError(ValueError):
    """A command the hardware layer refused or a provider failed: missing credentials, a circuit
    the device cannot run, a rejected job. The message is the command line's, with every secret
    removed."""


class ConfirmationRequired(HardwareError):
    """:func:`run` was called without ``confirm=True``, so nothing was sent. ``preflight`` is the
    report of what would have been sent, with the estimate."""

    def __init__(self, message: str, preflight: Optional["Preflight"] = None):
        super().__init__(message)
        self.preflight = preflight


# ---- plumbing -----------------------------------------------------------------------------------

# the folder of the circuit whose temporary copy this thread's command reads
_copied = threading.local()


def _cli(args: Sequence[str], stdin: str = "", allow_failure: bool = False):
    """Runs one command; returns (ok, stdout, stderr). A failure raises unless allowed."""
    try:
        ok, out, err = _native.hardware([str(a) for a in args], stdin, getattr(_copied, "folder", None))
    except ValueError as e:
        raise HardwareError(str(e)) from None
    if not ok and not allow_failure:
        raise HardwareError(_message(err) or _message(out) or f"cliq {args[0]} failed")
    return ok, out, err


def _message(text: str) -> str:
    lines = [ln for ln in text.strip().splitlines() if ln.strip()]
    errors = [ln for ln in lines if ln.startswith("Error:")]
    pick = errors or lines
    return "\n".join(ln[len("Error: ") :] if ln.startswith("Error: ") else ln for ln in pick)


def _json(text: str) -> Any:
    try:
        return json.loads(text)
    except ValueError:
        raise HardwareError(f"unexpected output from the command: {text[:200]!r}") from None


def _still_on_disk(circuit) -> bool:
    """Whether ``circuit`` was loaded from a file that still holds exactly its text. Anything
    else is written out afresh, so that what is sent is always the circuit given."""
    path = getattr(circuit, "_path", None)
    if path is None:
        return False
    try:
        with open(path, "rb") as f:
            return f.read().decode("utf-8", errors="replace") == circuit.source
    except OSError:
        return False


class _File:
    """A circuit as a file path: the one given, or a temporary file holding its text."""

    def __init__(self, circuit, name: str = "circuit.cliq"):
        self.path: str
        self._folder: Optional[str] = None
        self._dir: Optional[tempfile.TemporaryDirectory] = None
        if isinstance(circuit, os.PathLike):
            self.path = os.fspath(circuit)
        elif isinstance(circuit, str) and "\n" not in circuit and os.path.isfile(circuit):
            self.path = circuit
        elif _still_on_disk(circuit):
            # the file itself, so that a CHIP file line is found beside it
            self.path = circuit._path
        else:
            from . import _folder, _program

            src, qasm = _program(circuit)
            # this copy is elsewhere: its CHIP file and NOISE FROM lines still start at the original
            self._folder = _folder(circuit)
            if qasm and not name.endswith(".qasm"):
                name = name.removesuffix(".cliq") + ".qasm"
            self._dir = tempfile.TemporaryDirectory(prefix="cliq-")
            self.path = os.path.join(self._dir.name, name)
            # newline="": Windows would otherwise turn a loaded file's CRLF into CR CR LF
            with open(self.path, "w", encoding="utf-8", newline="") as f:
                f.write(src)

    def __enter__(self) -> str:
        # a loaded file named without a folder is in the working one
        _copied.folder = "." if self._folder == "" else self._folder
        return self.path

    def __exit__(self, *exc) -> None:
        _copied.folder = None
        if self._dir is not None:
            self._dir.cleanup()


def _device_args(
    device: Optional[str],
    shots: Optional[int],
    layout: Optional[Sequence[int]],
    minimize: Optional[str] = None,
) -> List[str]:
    a: List[str] = []
    if minimize is not None:
        a += ["--minimize", str(minimize)]
    if device:
        a += ["--device", device]
    if shots is not None:
        if int(shots) <= 0:
            raise HardwareError("shots must be a positive whole number")
        a += ["--shots", str(int(shots))]
    if layout:
        a += ["--layout", ",".join(str(int(q)) for q in layout)]
    return a


# ---- results ------------------------------------------------------------------------------------


@dataclass
class Preflight:
    """What :func:`preflight` found: the checks, the circuit as it would be sent and an estimate.

    Nothing was sent. ``valid`` is False when the device cannot run the circuit (``errors`` says
    why). ``estimate`` has ``run_seconds``, ``queue_seconds``, ``cost_usd`` and ``basis``; it is an
    estimate, not a quote. ``qasm`` is the program that would be submitted and ``request`` the
    HTTP request (without credentials)."""

    valid: bool
    provider: str
    device: str
    shots: int
    errors: List[str]
    warnings: List[str]
    notes: List[str]
    circuit: Dict[str, Any]
    estimate: Dict[str, Any]
    qasm: str
    request: Dict[str, Any]
    device_facts: str = ""
    raw: Dict[str, Any] = field(default_factory=dict, repr=False)

    @property
    def cost_usd(self) -> Optional[float]:
        """The estimated price in US dollars, or None when it is unknown."""
        return self.estimate.get("cost_usd")

    def summary(self) -> str:
        """One line: the estimate in words, or why it cannot run."""
        if not self.valid:
            return "cannot run: " + "; ".join(self.errors)
        c = self.estimate.get("cost_usd")
        cost = "price unknown" if c is None else f"about ${c:.2f}"
        return f"{self.device}: {self.shots} shots, {cost} (an estimate, not a quote)"

    def __repr__(self) -> str:
        return f"<cliq.hardware.Preflight {self.provider}:{self.device} valid={self.valid} {self.summary()}>"


def _preflight_from(d: Dict[str, Any]) -> Preflight:
    return Preflight(
        valid=bool(d.get("valid")),
        provider=d.get("provider", ""),
        device=d.get("device", ""),
        shots=int(d.get("shots", 0)),
        errors=list(d.get("errors", [])),
        warnings=list(d.get("warnings", [])),
        notes=list(d.get("notes", [])),
        circuit=dict(d.get("circuit", {})),
        estimate=dict(d.get("estimate", {})),
        qasm=d.get("qasm", ""),
        request=dict(d.get("request", {})),
        device_facts=d.get("device_facts", ""),
        raw=d,
    )


class HardwareResult:
    """The counts of a finished hardware job, in the simulator's format (``cliq FILE --json``).

    ``counts`` maps bitstrings (qubit 0 leftmost, the measured qubits only) to counts;
    ``marginal_counts`` has one ``[zeros, ones]`` pair per circuit qubit (None if unmeasured).
    IonQ returns probabilities, so its counts are probabilities times the shots (``approx`` is
    then True)."""

    def __init__(self, data: Dict[str, Any]):
        self.raw = data
        self.counts: Dict[str, int] = {k: int(v) for k, v in data.get("counts", {}).items()}
        self.shots: int = int(data.get("shots", sum(self.counts.values())))
        self.qubits: int = int(data.get("qubits", 0))
        self.marginal_counts = data.get("marginal_counts", [])
        hw = data.get("hardware", {})
        self.provider: str = hw.get("provider", "")
        self.device: str = hw.get("device", "")
        self.job_id: str = hw.get("job_id", "")
        self.measured_qubits: List[int] = list(hw.get("measured_qubits", []))
        self.approx: bool = bool(hw.get("counts_derived_from_probabilities", False))

    def get_counts(self) -> Dict[str, int]:
        return dict(self.counts)

    def probabilities(self) -> Dict[str, float]:
        total = sum(self.counts.values()) or 1
        return {k: v / total for k, v in self.counts.items()}

    def __repr__(self) -> str:
        top = sorted(self.counts.items(), key=lambda kv: -kv[1])[:4]
        return f"<cliq.hardware.HardwareResult {self.provider}:{self.device} shots={self.shots} top={dict(top)}>"


@dataclass
class JobStatus:
    """A job's state: ``queued``, ``running``, ``completed``, ``failed`` or ``cancelled`` (as the
    command prints it)."""

    job_id: str
    state: str
    detail: str = ""
    reason: Optional[str] = None
    device: str = ""

    @property
    def done(self) -> bool:
        return self.state in ("completed", "done")

    @property
    def finished(self) -> bool:
        """The job will not change any more: completed, failed or cancelled."""
        return self.state not in ("queued", "running", "submitted", "unknown") and bool(self.state)


def _poll_seconds(attempt: int) -> float:
    ms = os.environ.get("CLIQ_POLL_MS")
    if ms and ms.isdigit():
        return int(ms) / 1000.0
    return min(2.0 * 1.4**attempt, 15.0)


class Job:
    """A job submitted to a provider. ``id`` is ``provider:id`` as ``cliq run`` prints it.

    ``status()`` asks the provider; ``wait()`` polls until the job ends (Ctrl-C works: the job
    keeps running and can be fetched later); ``results()`` fetches the counts of a finished job
    (also kept as ``result``); ``cancel()`` asks the provider to stop it."""

    def __init__(self, job_id: str, device: str = "", result: Optional[HardwareResult] = None):
        self.id = job_id
        self.device = device
        self.result: Optional[HardwareResult] = result

    @property
    def provider(self) -> str:
        return self.id.split(":", 1)[0]

    def status(self) -> JobStatus:
        _, out, _ = _cli(["job", "status", self.id, "--json"])
        d = _json(out)
        return JobStatus(
            job_id=d.get("job_id", self.id),
            state=d.get("state", ""),
            detail=d.get("detail", "") or "",
            reason=d.get("reason"),
            device=d.get("device", "") or "",
        )

    def wait(self, timeout: Optional[float] = 3600, poll: Optional[float] = None) -> JobStatus:
        """Polls until the job completes. Raises :class:`HardwareError` if it failed, was
        cancelled, or ``timeout`` seconds pass (the job is not cancelled)."""
        start = time.monotonic()
        attempt = 0
        errors = 0
        while True:
            try:
                s = self.status()
                errors = 0
            except HardwareError:
                errors += 1
                if errors >= 3:
                    raise
            else:
                if s.done:
                    return s
                if s.finished:
                    raise HardwareError(
                        f"the job {self.id} {s.state}" + (f": {s.reason}" if s.reason else "")
                    )
            if timeout is not None and time.monotonic() - start >= timeout:
                raise HardwareError(
                    f"stopped waiting after {timeout} s; the job is not cancelled: "
                    f"Job('{self.id}').wait() or .results() picks it up later"
                )
            time.sleep(poll if poll is not None else _poll_seconds(attempt))
            attempt += 1

    def results(
        self, shots: Optional[int] = None, layout: Optional[Sequence[int]] = None
    ) -> HardwareResult:
        """The counts of a finished job. A job submitted from this computer needs no arguments;
        for one submitted elsewhere pass ``layout`` (one entry per measured qubit) and, for IonQ,
        ``shots``."""
        args = ["job", "results", self.id, "--json"]
        if shots:
            args += ["--shots", str(int(shots))]
        if layout:
            args += ["--layout", ",".join(str(int(q)) for q in layout)]
        _, out, _ = _cli(args)
        self.result = HardwareResult(_json(out))
        return self.result

    def cancel(self) -> str:
        """Asks the provider to cancel the job; returns the command's confirmation line."""
        _, out, _ = _cli(["job", "cancel", self.id])
        return out.strip()

    def __repr__(self) -> str:
        return f"<cliq.hardware.Job {self.id}>"


# ---- running ------------------------------------------------------------------------------------


def preflight(
    circuit,
    device: str,
    shots: int = 1000,
    layout: Optional[Sequence[int]] = None,
    online: bool = False,
    minimize: Optional[str] = None,
) -> Preflight:
    """Checks a circuit against a device and estimates the run. Sends nothing, needs no
    credentials (``online=True`` asks the provider for the device's real facts and its own
    estimate, and needs them).

    ``device`` is ``ibm:ibm_fez``, ``ionq:simulator``, ``braket:sv1`` and so on (see
    :func:`devices`). ``circuit`` is a ``cliq.Circuit``, CLIQ source, or a ``.cliq`` / ``.qasm``
    path. ``layout`` (IBM) gives the physical qubit for each circuit qubit, and ``minimize`` (IBM)
    what the router keeps small: ``"swaps"`` (default) or ``"depth"``."""
    with _File(circuit) as path:
        args = ["run", path, "--dry-run", "--json", *_device_args(device, shots, layout, minimize)]
        if online:
            args.append("--online")
        ok, out, err = _cli(args, allow_failure=True)
    if out.strip().startswith("{"):
        return _preflight_from(_json(out))
    raise HardwareError(_message(err) or _message(out) or "preflight failed")


def run(
    circuit,
    device: str,
    shots: int = 1000,
    confirm: bool = False,
    wait: bool = True,
    timeout: Optional[float] = 3600,
    layout: Optional[Sequence[int]] = None,
    name: str = "circuit.cliq",
    minimize: Optional[str] = None,
) -> Job:
    """Submits a circuit to a device and, with ``wait=True`` (the default), waits for the counts.

    **This sends the job, and a real device can cost money.** Without ``confirm=True`` nothing is
    sent: :class:`ConfirmationRequired` is raised, carrying the preflight report and estimate.
    IonQ's ``simulator`` is free but still asks. The circuit is checked first, as in
    :func:`preflight`; one the device cannot run raises :class:`HardwareError`.

    Returns a :class:`Job`. With ``wait=True`` its ``result`` is the :class:`HardwareResult`;
    with ``wait=False`` it returns at once and ``job.wait()`` / ``job.results()`` follow later.
    ``timeout`` (seconds, None for no limit) only stops the waiting, never the job. ``name`` is
    how the temporary file (shown in the job's name) is called when ``circuit`` is source text."""
    with _File(circuit, name=name) as path:
        pre = preflight(path, device, shots, layout, minimize=minimize)
        if not pre.valid:
            raise HardwareError("the device cannot run this circuit: " + "; ".join(pre.errors))
        if confirm is not True:
            raise ConfirmationRequired(
                f"not submitted: {pre.summary()}. Pass confirm=True to submit this job.", pre
            )
        args = ["run", path, "--no-wait", "--json", "--yes", *_device_args(device, shots, layout, minimize)]
        _, out, _ = _cli(args)
    d = _json(out)
    j = Job(d["job_id"], d.get("device", pre.device))
    if wait:
        j.wait(timeout)
        j.results()
    return j


# ---- devices, jobs, credentials ----------------------------------------------------------------


def devices(provider: Optional[str] = None) -> List[Dict[str, Any]]:
    """The devices a provider offers (``"ibm"``, ``"ionq"``, ``"braket"``, or all of them), as
    dicts with ``provider``, ``device``, ``status``, ``online``, ``qubits``, ``queue``,
    ``simulator`` and ``note``. A provider you are not signed in to is skipped."""
    args = ["devices"] + ([provider] if provider else []) + ["--json"]
    _, out, _ = _cli(args)
    return _json(out)


def device(name: str) -> Dict[str, Any]:
    """One device's facts (``"ibm:ibm_fez"``): qubits, basis gates, couplings, max shots."""
    _, out, _ = _cli(["devices", name, "--json"])
    return _json(out)


def job(job_id: str = "last") -> Job:
    """A handle on a job by its id (``provider:id``), or ``"last"`` for the latest one submitted
    from this computer."""
    if job_id == "last":
        h = jobs()
        if not h:
            raise HardwareError("no jobs have been submitted from this computer yet")
        return Job(h[-1]["job_id"], h[-1].get("device", ""))
    return Job(job_id)


def jobs() -> List[Dict[str, Any]]:
    """Jobs submitted from this computer, oldest first: ``job_id``, ``device``, ``shots``,
    ``submitted`` and ``file``."""
    _, out, _ = _cli(["jobs", "--json"])
    return _json(out)


def login(provider: str, **values: str) -> str:
    """Saves credentials for ``"ibm"``, ``"ionq"`` or ``"braket"``, as ``cliq login`` does (the
    file is readable only by you). The setting names are the ones ``cliq login`` asks for, for
    example ``login("ionq", api_key="...")``. They are passed to the command on its standard input,
    never on a command line, and never printed or put in an error message. Returns the
    command's confirmation (where it saved them, and what is still missing)."""
    if provider not in PROVIDERS:
        raise HardwareError(f"unknown provider '{provider}': {', '.join(PROVIDERS)}")
    if not values:
        raise HardwareError("give the settings to save, for example login('ionq', api_key=...)")
    text = "".join(f"{k}={v}\n" for k, v in values.items())
    _, out, _ = _cli(["login", provider, "--stdin"], stdin=text)
    return out.strip()


def logout(provider: str) -> str:
    """Forgets the saved credentials of a provider (environment variables are not touched)."""
    if provider not in PROVIDERS:
        raise HardwareError(f"unknown provider '{provider}': {', '.join(PROVIDERS)}")
    _, out, _ = _cli(["logout", provider])
    return out.strip()


def credentials() -> str:
    """Which providers are ready and where each setting comes from (secrets masked), as
    ``cliq login`` with no arguments prints it."""
    _, out, _ = _cli(["login"])
    return out.strip()


# ---- helpers ------------------------------------------------------------------------------------


def tokens(circuit) -> Any:
    """The lexer's view of a circuit: every token with its line, column and kind."""
    with _File(circuit) as path:
        _, out, _ = _cli(["tokens", path, "--json"])
    return _json(out)


def stats(circuit) -> Dict[str, Any]:
    """Qubits, gate counts by name, depth, measurements and whether the circuit is Clifford."""
    with _File(circuit) as path:
        _, out, _ = _cli(["stats", path, "--json"])
    return _json(out)


def estimate(
    circuit,
    device: Optional[str] = None,
    shots: Optional[int] = None,
    online: bool = False,
    sim_only: bool = False,
) -> Dict[str, Any]:
    """Simulator memory and time on this machine for each backend, and hardware run time and cost
    for each provider (or ``device``). Every figure is an estimate; ``online=True`` asks the
    providers for their own (needs credentials). Sends no job."""
    with _File(circuit) as path:
        args = ["estimate", path, "--json", *_device_args(device, shots, None)]
        if online:
            args.append("--online")
        if sim_only:
            args.append("--sim-only")
        _, out, _ = _cli(args)
    return _json(out)


def explain(circuit) -> str:
    """The circuit in words, one step at a time."""
    with _File(circuit) as path:
        _, out, _ = _cli(["explain", path])
    return out


def doctor(online: bool = False) -> str:
    """Checks the installation, curl and the credentials; returns the report."""
    _, out, _ = _cli(["doctor"] + (["--online"] if online else []))
    return out
