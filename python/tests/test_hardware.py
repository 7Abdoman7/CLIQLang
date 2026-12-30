"""The hardware and helper commands from Python, against a mock IonQ server on 127.0.0.1 and a
temporary settings folder. Nothing here touches the internet and no job reaches real hardware."""

import json
import threading
from http.server import BaseHTTPRequestHandler, HTTPServer

import pytest

import cliq
from cliq import hardware

BELL = "H [0]\nX [0] [1]\n"
KEY = "ionq-secret-key-0123456789"


class Mock:
    def __init__(self, statuses=("submitted", "completed"), probs=None):
        self.statuses = list(statuses)
        self.probs = probs or {"0": 0.5, "3": 0.5}
        self.requests = []
        self.polls = 0
        mock = self

        class H(BaseHTTPRequestHandler):
            def log_message(self, *a):
                pass

            def _send(self, code, body):
                data = json.dumps(body).encode()
                self.send_response(code)
                self.send_header("Content-Type", "application/json")
                self.send_header("Content-Length", str(len(data)))
                self.end_headers()
                self.wfile.write(data)

            def _body(self):
                n = int(self.headers.get("Content-Length") or 0)
                return self.rfile.read(n).decode() if n else ""

            def do_POST(self):
                mock.requests.append(("POST", self.path, self._body(), dict(self.headers)))
                if self.path.split("?")[0] == "/jobs":
                    self._send(201, {"id": "job-1", "status": "submitted"})
                else:
                    self._send(404, {"message": "no such route"})

            def do_PUT(self):
                mock.requests.append(("PUT", self.path, self._body(), dict(self.headers)))
                self._send(200, {"status": "canceled"})

            def do_GET(self):
                mock.requests.append(("GET", self.path, "", dict(self.headers)))
                path = self.path.split("?")[0]
                if path == "/jobs/job-1":
                    s = mock.statuses[min(mock.polls, len(mock.statuses) - 1)]
                    mock.polls += 1
                    self._send(200, {"id": "job-1", "status": s, "backend": "simulator"})
                elif path == "/jobs/job-1/results/probabilities":
                    self._send(200, mock.probs)
                elif path == "/backends":
                    self._send(
                        200,
                        [{"backend": "simulator", "status": "available", "qubits": 29}],
                    )
                else:
                    self._send(404, {"message": "no such route"})

        self.server = HTTPServer(("127.0.0.1", 0), H)
        self.url = f"http://127.0.0.1:{self.server.server_port}"
        threading.Thread(target=self.server.serve_forever, daemon=True).start()

    def posts(self):
        return [r for r in self.requests if r[0] != "GET"]


@pytest.fixture
def env(monkeypatch, tmp_path):
    for k in ("IONQ_API_KEY", "CLIQ_IONQ_API_KEY", "IQP_API_TOKEN", "CLIQ_IBM_API_KEY",
              "QISKIT_IBM_TOKEN", "AWS_ACCESS_KEY_ID", "AWS_SECRET_ACCESS_KEY", "CLIQ_DEVICE"):
        monkeypatch.delenv(k, raising=False)
    monkeypatch.setenv("CLIQ_CONFIG_DIR", str(tmp_path / "cfg"))
    monkeypatch.setenv("CLIQ_POLL_MS", "5")
    monkeypatch.setenv("CLIQ_HTTP_BACKOFF_MS", "1")
    monkeypatch.setenv("CLIQ_COLOR", "never")
    return monkeypatch


@pytest.fixture
def ionq(env):
    m = Mock()
    env.setenv("CLIQ_IONQ_URL", m.url)
    env.setenv("IONQ_API_KEY", KEY)
    return m


def test_module_is_exported():
    assert cliq.hardware is hardware and "hardware" in cliq.__all__


# ---- nothing is sent without confirm ------------------------------------------------------------


def test_run_without_confirm_sends_nothing_and_says_why(ionq):
    with pytest.raises(hardware.ConfirmationRequired) as e:
        hardware.run(BELL, "ionq:simulator", shots=100)
    assert "confirm=True" in str(e.value)
    assert e.value.preflight.valid and e.value.preflight.shots == 100
    assert ionq.posts() == []


@pytest.mark.parametrize("value", [False, None, 1, "yes", "True"])
def test_only_the_value_true_confirms(ionq, value):
    with pytest.raises(hardware.ConfirmationRequired):
        hardware.run(BELL, "ionq:simulator", confirm=value)
    assert ionq.posts() == []


def test_confirmation_is_required_even_for_the_free_simulator_and_for_wait_false(ionq):
    with pytest.raises(hardware.ConfirmationRequired):
        hardware.run(BELL, "ionq:simulator", wait=False)
    assert ionq.posts() == []


def test_the_native_layer_refuses_without_yes(ionq, tmp_path):
    f = tmp_path / "b.cliq"
    f.write_text(BELL)
    ok, out, err = cliq._native.hardware(["run", str(f), "--device", "ionq:simulator"], "")
    assert not ok and "without confirmation" in err
    assert ionq.posts() == []


def test_an_invalid_circuit_is_not_submitted(ionq):
    with pytest.raises(hardware.HardwareError):
        hardware.run("H [0]\nX [0] [99]\n", "ionq:simulator", confirm=True)
    assert ionq.posts() == []


def test_unknown_command_is_rejected_by_the_native_layer():
    with pytest.raises(ValueError):
        cliq._native.hardware(["rm", "-rf"], "")
    with pytest.raises(ValueError):
        cliq._native.hardware([], "")


# ---- preflight ----------------------------------------------------------------------------------


def test_preflight_sends_nothing(ionq):
    p = hardware.preflight(BELL, "ionq:simulator", shots=50)
    assert p.valid and p.provider == "ionq" and p.shots == 50
    assert p.cost_usd == 0 and "estimate" in p.summary()
    assert "ionq.qasm3" in json.dumps(p.request) or "OPENQASM" in p.qasm or p.qasm
    assert ionq.requests == []
    assert KEY not in json.dumps(p.raw)


def test_preflight_reports_a_circuit_the_device_cannot_run(env):
    p = hardware.preflight("H [0]\nX [0] [99]\n", "ionq:simulator")
    assert not p.valid and p.errors
    assert "cannot run" in p.summary()


def test_preflight_accepts_circuit_objects_and_files(ionq, tmp_path):
    f = tmp_path / "bell.cliq"
    f.write_text(BELL)
    a = hardware.preflight(cliq.Circuit(BELL), "ionq:simulator")
    b = hardware.preflight(f, "ionq:simulator")
    c = hardware.preflight(str(f), "ionq:simulator")
    assert a.circuit == b.circuit == c.circuit
    assert ionq.requests == []


# ---- run, jobs ----------------------------------------------------------------------------------


def test_run_submits_waits_and_returns_counts(ionq):
    j = hardware.run(BELL, "ionq:simulator", shots=100, confirm=True)
    assert j.id == "ionq:job-1" and j.provider == "ionq"
    assert j.result.counts == {"00": 50, "11": 50}
    assert j.result.shots == 100 and j.result.approx
    assert j.result.probabilities() == {"00": 0.5, "11": 0.5}
    posts = ionq.posts()
    assert len(posts) == 1
    assert posts[0][3]["Authorization"] == f"apiKey {KEY}"
    assert "ionq.qasm3.v1" in posts[0][2] and '"shots":100' in posts[0][2]


@pytest.mark.parametrize(
    "name, sent",
    [("exp.1", "exp.1.qasm"), ("exp.2", "exp.2.qasm"), ("bell.cliq", "bell.qasm"), ("bell.qasm", "bell.qasm")],
)
def test_a_job_of_an_openqasm_program_keeps_its_name(ionq, name, sent):
    c = cliq.from_qasm("OPENQASM 3.0;\ninclude \"stdgates.inc\";\nqubit[2] q; h q[0]; cx q[0], q[1];\n")
    hardware.run(c, "ionq:simulator", shots=8, confirm=True, wait=False, name=name)
    assert f'"name":"cliq: {sent}"' in ionq.posts()[0][2]


def test_run_wait_false_returns_at_once_and_the_job_can_be_followed(ionq):
    j = hardware.run(BELL, "ionq:simulator", shots=8, confirm=True, wait=False)
    assert j.result is None
    assert hardware.jobs()[-1]["job_id"] == "ionq:job-1"
    assert hardware.job("last").id == j.id
    s = j.wait(timeout=10)
    assert s.done
    r = j.results()
    assert sum(r.counts.values()) == 8
    assert j.status().state == "completed"


def test_a_failed_job_raises(env):
    m = Mock(statuses=("submitted", "failed"))
    env.setenv("CLIQ_IONQ_URL", m.url)
    env.setenv("IONQ_API_KEY", KEY)
    with pytest.raises(hardware.HardwareError) as e:
        hardware.run(BELL, "ionq:simulator", confirm=True)
    assert "failed" in str(e.value) and KEY not in str(e.value)


def test_wait_times_out_without_cancelling(env):
    m = Mock(statuses=("started",))
    env.setenv("CLIQ_IONQ_URL", m.url)
    env.setenv("IONQ_API_KEY", KEY)
    j = hardware.run(BELL, "ionq:simulator", confirm=True, wait=False)
    with pytest.raises(hardware.HardwareError) as e:
        j.wait(timeout=0.05, poll=0.01)
    assert "not cancelled" in str(e.value)
    assert not [r for r in m.requests if r[0] == "PUT"]


def test_cancel(ionq):
    j = hardware.run(BELL, "ionq:simulator", confirm=True, wait=False)
    assert "cancel requested" in j.cancel()
    assert any(r[0] == "PUT" for r in ionq.requests)


def test_job_without_a_circuit_needs_layout_for_results(ionq):
    j = hardware.Job("ionq:job-1")
    with pytest.raises(hardware.HardwareError):
        j.results()


# ---- devices, credentials -----------------------------------------------------------------------


def test_devices_and_one_device(ionq):
    d = hardware.devices("ionq")
    assert d[0]["device"] == "simulator" and d[0]["online"]
    info = hardware.device("ionq:simulator")
    assert info["provider"] == "ionq" and info["simulator"] is True


def test_missing_credentials_are_reported_and_nothing_is_sent(env):
    m = Mock()
    env.setenv("CLIQ_IONQ_URL", m.url)
    with pytest.raises(hardware.HardwareError) as e:
        hardware.run(BELL, "ionq:simulator", confirm=True)
    assert "IONQ_API_KEY" in str(e.value)
    assert m.requests == []


def test_login_logout_credentials_never_show_the_key(env, tmp_path):
    out = hardware.login("ionq", api_key=KEY)
    assert "Saved" in out and KEY not in out
    shown = hardware.credentials()
    assert "ionq" in shown.lower() and KEY not in shown
    assert (tmp_path / "cfg" / "credentials.json").exists()
    assert "Removed" in hardware.logout("ionq")
    assert KEY not in hardware.credentials()


def test_login_rejects_bad_input(env):
    with pytest.raises(hardware.HardwareError):
        hardware.login("nope", api_key="x")
    with pytest.raises(hardware.HardwareError):
        hardware.login("ionq")
    with pytest.raises(hardware.HardwareError) as e:
        hardware.login("ionq", bogus="secretvalue")
    assert "secretvalue" not in str(e.value)


# ---- helpers ------------------------------------------------------------------------------------


def test_stats(env):
    s = hardware.stats(BELL)
    assert s["qubits"] == 2 and s["gates_by_name"] == {"H": 1, "X": 1} and s["clifford"] is True


def test_tokens_explain_estimate_doctor(env):
    assert hardware.tokens(BELL)
    assert "H" in hardware.explain(BELL)
    e = hardware.estimate(BELL, shots=100, sim_only=True)
    assert isinstance(e, dict) and e
    assert hardware.doctor()


def test_preflight_takes_what_the_router_keeps_small(env):
    src = "H [0]\nX [0] [1]\nX [0] [2]\n"
    assert hardware.preflight(src, "ibm:ibm_fez", minimize="depth").valid
    with pytest.raises(hardware.HardwareError, match="swaps or depth"):
        hardware.preflight(src, "ibm:ibm_fez", minimize="speed")
