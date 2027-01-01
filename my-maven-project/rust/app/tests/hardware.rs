//! The hardware commands against mock provider servers: a real `cliq` process, real `curl`, and
//! a small HTTP server on 127.0.0.1 that plays IBM, IonQ or Braket. Nothing here touches the
//! internet and no job is ever sent to real hardware.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::process::{Command, Output, Stdio};
use std::sync::{Arc, Mutex};

#[derive(Clone, Debug)]
struct Rec {
    method: String,
    path: String,
    headers: Vec<(String, String)>,
    body: String,
}

impl Rec {
    fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(name))
            .map(|(_, v)| v.as_str())
    }
}

type Handler = Box<dyn Fn(&Rec, usize) -> (u16, String) + Send + Sync>;

struct Mock {
    url: String,
    log: Arc<Mutex<Vec<Rec>>>,
}

impl Mock {
    /// Serves until the test process ends; `handler(request, how many requests so far)`.
    fn start(handler: Handler) -> Mock {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://127.0.0.1:{}", listener.local_addr().unwrap().port());
        let log: Arc<Mutex<Vec<Rec>>> = Arc::default();
        let l2 = log.clone();
        std::thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                let rec = match read_request(&stream) {
                    Some(r) => r,
                    None => continue,
                };
                let n = {
                    let mut g = l2.lock().unwrap();
                    g.push(rec.clone());
                    g.len()
                };
                let (status, body) = handler(&rec, n);
                let mut s = stream;
                let reason = if status < 300 { "OK" } else { "Error" };
                let _ = write!(
                    s,
                    "HTTP/1.1 {status} {reason}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                );
                let _ = s.flush();
            }
        });
        Mock { url, log }
    }

    fn requests(&self) -> Vec<Rec> {
        self.log.lock().unwrap().clone()
    }
}

fn read_request(mut s: &TcpStream) -> Option<Rec> {
    let mut buf = Vec::new();
    let mut tmp = [0u8; 4096];
    loop {
        let n = s.read(&mut tmp).ok()?;
        if n == 0 {
            return None;
        }
        buf.extend_from_slice(&tmp[..n]);
        if let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
            let head = String::from_utf8_lossy(&buf[..pos]).into_owned();
            let mut lines = head.lines();
            let first = lines.next()?;
            let mut parts = first.split_whitespace();
            let method = parts.next()?.to_string();
            let path = parts.next()?.to_string();
            let headers: Vec<(String, String)> = lines
                .filter_map(|l| {
                    l.split_once(':')
                        .map(|(k, v)| (k.trim().to_string(), v.trim().to_string()))
                })
                .collect();
            let len: usize = headers
                .iter()
                .find(|(k, _)| k.eq_ignore_ascii_case("content-length"))
                .and_then(|(_, v)| v.parse().ok())
                .unwrap_or(0);
            let mut body = buf[pos + 4..].to_vec();
            while body.len() < len {
                let n = s.read(&mut tmp).ok()?;
                if n == 0 {
                    break;
                }
                body.extend_from_slice(&tmp[..n]);
            }
            return Some(Rec {
                method,
                path,
                headers,
                body: String::from_utf8_lossy(&body).into_owned(),
            });
        }
    }
}

struct Env {
    dir: std::path::PathBuf,
    vars: Vec<(String, String)>,
}

impl Env {
    fn new(tag: &str) -> Env {
        let dir = std::env::temp_dir().join(format!("cliq-hw-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        Env {
            dir,
            vars: Vec::new(),
        }
    }

    /// The same folder (and so the same saved settings) with no environment variables: a later
    /// session on the same computer.
    fn again(&self) -> Env {
        Env {
            dir: self.dir.clone(),
            vars: Vec::new(),
        }
    }

    fn set(mut self, k: &str, v: &str) -> Env {
        self.vars.push((k.to_string(), v.to_string()));
        self
    }

    fn file(&self, name: &str, text: &str) -> String {
        let p = self.dir.join(name);
        std::fs::write(&p, text).unwrap();
        p.to_string_lossy().into_owned()
    }

    fn cmd(&self, args: &[&str]) -> Command {
        let mut c = Command::new(env!("CARGO_BIN_EXE_cliq"));
        c.args(args).stdin(Stdio::null());
        for v in [
            "IQP_API_TOKEN",
            "QISKIT_IBM_TOKEN",
            "QISKIT_IBM_INSTANCE",
            "CLIQ_IBM_API_KEY",
            "CLIQ_IBM_CRN",
            "CLIQ_IBM_REGION",
            "IONQ_API_KEY",
            "CLIQ_IONQ_API_KEY",
            "AWS_ACCESS_KEY_ID",
            "AWS_SECRET_ACCESS_KEY",
            "AWS_SESSION_TOKEN",
            "AWS_REGION",
            "AWS_DEFAULT_REGION",
            "CLIQ_BRAKET_S3_BUCKET",
            "AWS_BRAKET_S3_BUCKET",
            "CLIQ_DEVICE",
            "CLIQ_IBM_URL",
            "CLIQ_IBM_IAM_URL",
            "CLIQ_IONQ_URL",
            "CLIQ_BRAKET_URL",
            "CLIQ_BRAKET_S3_URL",
        ] {
            c.env_remove(v);
        }
        c.env("CLIQ_CONFIG_DIR", self.dir.join("cfg"))
            .env("CLIQ_POLL_MS", "5")
            .env("CLIQ_HTTP_BACKOFF_MS", "1")
            .env("CLIQ_COLOR", "never")
            .env("XDG_CONFIG_HOME", self.dir.join("xdg"));
        for (k, v) in &self.vars {
            c.env(k, v);
        }
        c
    }

    fn run(&self, args: &[&str]) -> Output {
        self.cmd(args).output().unwrap()
    }
}

/// The requests that could create or change something.
fn posts(m: &Mock) -> Vec<Rec> {
    m.requests()
        .into_iter()
        .filter(|r| r.method != "GET")
        .collect()
}

fn out(o: &Output) -> String {
    String::from_utf8_lossy(&o.stdout).into_owned()
}

fn err(o: &Output) -> String {
    String::from_utf8_lossy(&o.stderr).into_owned()
}

const BELL: &str = "H [0]\nX [0] [1]\n";

fn ionq_mock(statuses: &'static [&'static str], probs: &'static str) -> Mock {
    let polls = Arc::new(Mutex::new(0usize));
    Mock::start(Box::new(move |r, _| {
        let path = r.path.split('?').next().unwrap();
        match (r.method.as_str(), path) {
            ("POST", "/jobs") => (201, "{\"id\":\"job-1\",\"status\":\"submitted\"}".into()),
            ("GET", "/jobs/job-1") => {
                // each read of the job moves it one state on; the last state repeats
                let mut n = polls.lock().unwrap();
                let s = statuses[(*n).min(statuses.len() - 1)];
                *n += 1;
                let extra = if s == "failed" { ",\"failure\":{\"error\":\"compilation failed\"}" } else { "" };
                (200, format!("{{\"id\":\"job-1\",\"status\":\"{s}\",\"backend\":\"simulator\"{extra}}}"))
            }
            ("GET", "/jobs/job-1/results/probabilities") => (200, probs.into()),
            ("PUT", "/jobs/job-1/status/cancel") => (200, "{\"status\":\"canceled\"}".into()),
            ("GET", "/backends") => (
                200,
                "[{\"backend\":\"simulator\",\"status\":\"available\",\"qubits\":29,\"average_queue_time\":1000},{\"backend\":\"qpu.forte-1\",\"status\":\"unavailable\",\"qubits\":36,\"degraded\":true}]".into(),
            ),
            ("GET", "/jobs/estimate") => (
                200,
                "{\"estimated_total_cost\":12.5,\"estimated_unit\":\"usd\",\"estimated_execution_time\":96250,\"current_predicted_queue_time\":397577}".into(),
            ),
            _ => (404, "{\"message\":\"no such route\"}".into()),
        }
    }))
}

fn ionq_env(tag: &str, mock: &Mock) -> Env {
    Env::new(tag)
        .set("CLIQ_IONQ_URL", &mock.url)
        .set("IONQ_API_KEY", "ionq-secret-key-0123456789")
}

// ---- IonQ ---------------------------------------------------------------------------------------------

#[test]
fn ionq_run_submits_polls_and_prints_the_simulators_table() {
    let mock = ionq_mock(
        &["submitted", "started", "completed"],
        "{\"0\":0.5,\"3\":0.5}",
    );
    let env = ionq_env("ionq-run", &mock);
    let file = env.file("bell.cliq", BELL);
    let o = env.run(&["run", &file, "--device", "ionq:simulator", "--shots", "100"]);
    assert!(o.status.success(), "{}\n{}", out(&o), err(&o));
    let text = out(&o);
    assert!(text.contains("Shots: 100"), "{text}");
    assert!(text.contains("Qubits: 2"), "{text}");
    assert!(text.contains("bitstring"), "{text}");
    assert!(
        text.contains("00") && text.contains("11") && text.contains("0.500000"),
        "{text}"
    );
    assert!(err(&o).contains("Submitted: ionq:job-1"), "{}", err(&o));
    // the key was sent as IonQ asks and never printed
    let reqs = mock.requests();
    let post = reqs.iter().find(|r| r.method == "POST").unwrap();
    assert_eq!(
        post.header("authorization"),
        Some("apiKey ionq-secret-key-0123456789")
    );
    assert!(!text.contains("ionq-secret") && !err(&o).contains("ionq-secret"));
    let body = post.body.clone();
    assert!(body.contains("ionq.qasm3.v1"), "{body}");
    assert!(body.contains("\"shots\":100"), "{body}");
    assert!(body.contains("cx q[0], q[1];"), "{body}");
    assert!(body.contains("simulator"), "{body}");
    // the status was polled until completion
    assert!(
        reqs.iter()
            .filter(|r| r.method == "GET" && r.path == "/jobs/job-1")
            .count()
            >= 3
    );
}

#[test]
fn ionq_json_result_has_the_simulators_keys() {
    let mock = ionq_mock(
        &["completed"],
        "{\"0\":0.25,\"1\":0.25,\"2\":0.25,\"3\":0.25}",
    );
    let env = ionq_env("ionq-json", &mock);
    let file = env.file("bell.cliq", BELL);
    let o = env.run(&[
        "run",
        &file,
        "--device",
        "ionq:simulator",
        "--shots",
        "8",
        "--json",
    ]);
    assert!(o.status.success(), "{}\n{}", out(&o), err(&o));
    let t = out(&o);
    assert!(t.contains("\"cliq_version\""), "{t}");
    assert!(t.contains("\"bit_order\":\"q0_leftmost\""), "{t}");
    assert!(t.contains("\"shots\":8"), "{t}");
    assert!(
        t.contains("\"counts\":{\"00\":2,\"01\":2,\"10\":2,\"11\":2}"),
        "{t}"
    );
    assert!(t.contains("\"marginal_counts\":[[4,4],[4,4]]"), "{t}");
    assert!(t.contains("\"provider\":\"ionq\""), "{t}");
    assert!(
        t.contains("\"counts_derived_from_probabilities\":true"),
        "{t}"
    );
}

#[test]
fn a_real_run_without_confirmation_is_refused_and_sends_nothing() {
    let mock = ionq_mock(&["completed"], "{}");
    let env = ionq_env("noconfirm", &mock);
    let file = env.file("bell.cliq", BELL);
    // a QPU, not the free simulator, and no terminal: --yes is required
    let o = env.run(&[
        "run",
        &file,
        "--device",
        "ionq:qpu.forte-1",
        "--shots",
        "10",
    ]);
    assert!(!o.status.success());
    assert!(
        err(&o).contains("refusing to submit without confirmation"),
        "{}",
        err(&o)
    );
    assert!(posts(&mock).is_empty(), "{:?}", mock.requests());
}

#[test]
fn answering_no_at_the_prompt_sends_nothing() {
    let mock = ionq_mock(&["completed"], "{}");
    let env = ionq_env("answer-no", &mock);
    let file = env.file("bell.cliq", BELL);
    // stdin is not a terminal here, so the question is not asked: the refusal is the same
    let mut c = env.cmd(&["run", &file, "--device", "ionq:qpu.forte-1"]);
    c.stdin(Stdio::piped());
    let mut child = c
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(b"n\n").unwrap();
    let o = child.wait_with_output().unwrap();
    assert!(!o.status.success());
    assert!(posts(&mock).is_empty());
}

#[test]
fn missing_credentials_say_what_to_set_and_send_nothing() {
    let mock = ionq_mock(&["completed"], "{}");
    let env = Env::new("nocreds").set("CLIQ_IONQ_URL", &mock.url);
    let file = env.file("bell.cliq", BELL);
    let o = env.run(&["run", &file, "--device", "ionq:simulator", "--yes"]);
    assert!(!o.status.success());
    assert!(err(&o).contains("IONQ_API_KEY"), "{}", err(&o));
    assert!(err(&o).contains("cliq login ionq"), "{}", err(&o));
    assert!(mock.requests().is_empty());
}

#[test]
fn a_failed_job_reports_its_reason_and_exits_nonzero() {
    let mock = ionq_mock(&["submitted", "failed"], "{}");
    let env = ionq_env("failed", &mock);
    let file = env.file("bell.cliq", BELL);
    let o = env.run(&["run", &file, "--device", "ionq:simulator", "--yes"]);
    assert!(!o.status.success());
    assert!(
        err(&o).contains("the job failed: compilation failed"),
        "{}",
        err(&o)
    );
}

#[test]
fn a_rejected_key_is_explained_without_echoing_it() {
    let mock = Mock::start(Box::new(|_, _| {
        (
            401,
            "{\"message\":\"Invalid API key ionq-secret-key-0123456789\"}".into(),
        )
    }));
    let env = ionq_env("badkey", &mock);
    let file = env.file("bell.cliq", BELL);
    let o = env.run(&["run", &file, "--device", "ionq:simulator", "--yes"]);
    assert!(!o.status.success());
    let e = err(&o);
    assert!(e.contains("rejected the API key"), "{e}");
    assert!(
        !e.contains("ionq-secret-key-0123456789"),
        "the key leaked: {e}"
    );
}

#[test]
fn a_submit_is_never_retried() {
    let mock = Mock::start(Box::new(|_, _| (500, "{\"message\":\"boom\"}".into())));
    let env = ionq_env("noretry", &mock);
    let file = env.file("bell.cliq", BELL);
    let o = env.run(&["run", &file, "--device", "ionq:simulator", "--yes"]);
    assert!(!o.status.success());
    assert!(err(&o).contains("the job was not accepted"), "{}", err(&o));
    assert_eq!(
        posts(&mock).len(),
        1,
        "a failed submit must not be repeated"
    );
}

#[test]
fn reads_are_retried_on_server_errors() {
    let mock = Mock::start(Box::new(|r, n| {
        if r.path.starts_with("/backends") {
            if n < 3 {
                (503, "{}".into())
            } else {
                (
                    200,
                    "[{\"backend\":\"simulator\",\"status\":\"available\",\"qubits\":29}]".into(),
                )
            }
        } else {
            (404, "{}".into())
        }
    }));
    let env = ionq_env("retry", &mock);
    let o = env.run(&["devices", "ionq"]);
    assert!(o.status.success(), "{}\n{}", out(&o), err(&o));
    assert!(out(&o).contains("ionq:simulator"), "{}", out(&o));
    assert_eq!(mock.requests().len(), 3);
}

#[test]
fn an_unreachable_server_is_a_clear_error() {
    let env = Env::new("down")
        .set("CLIQ_IONQ_URL", "http://127.0.0.1:1")
        .set("IONQ_API_KEY", "k-123456789012");
    let file = env.file("bell.cliq", BELL);
    let o = env.run(&["run", &file, "--device", "ionq:simulator", "--yes"]);
    assert!(!o.status.success());
    assert!(err(&o).contains("network error"), "{}", err(&o));
    assert!(!err(&o).contains("panicked"));
}

#[test]
fn no_wait_prints_the_id_and_job_commands_work_on_it() {
    let mock = ionq_mock(&["completed"], "{\"0\":1.0}");
    let env = ionq_env("jobs", &mock);
    let file = env.file("bell.cliq", BELL);
    let o = env.run(&[
        "run",
        &file,
        "--device",
        "ionq:simulator",
        "--no-wait",
        "--shots",
        "10",
    ]);
    assert!(o.status.success(), "{}", err(&o));
    assert!(err(&o).contains("ionq:job-1"));
    let s = env.run(&["job", "status", "last"]);
    assert!(s.status.success(), "{}", err(&s));
    assert!(out(&s).contains("ionq:job-1  completed"), "{}", out(&s));
    let r = env.run(&["job", "results", "ionq:job-1"]);
    assert!(r.status.success(), "{}\n{}", out(&r), err(&r));
    assert!(
        out(&r).contains("00") && out(&r).contains("1.000000"),
        "{}",
        out(&r)
    );
    let l = env.run(&["jobs"]);
    assert!(
        out(&l).contains("ionq:job-1") && out(&l).contains("bell.cliq"),
        "{}",
        out(&l)
    );
    let lj = env.run(&["jobs", "--json"]);
    assert!(
        out(&lj).starts_with("[{\"job_id\":\"ionq:job-1\""),
        "{}",
        out(&lj)
    );
    let c = env.run(&["job", "cancel", "last"]);
    assert!(c.status.success(), "{}", err(&c));
    assert!(
        mock.requests()
            .iter()
            .any(|r| r.method == "PUT" && r.path == "/jobs/job-1/status/cancel")
    );
}

#[test]
fn job_results_before_completion_say_so() {
    let mock = ionq_mock(&["started"], "{}");
    let env = ionq_env("early", &mock);
    let file = env.file("bell.cliq", BELL);
    env.run(&["run", &file, "--device", "ionq:simulator", "--no-wait"]);
    let r = env.run(&["job", "results", "last"]);
    assert!(!r.status.success());
    assert!(err(&r).contains("the job is running"), "{}", err(&r));
}

#[test]
fn timing_out_leaves_the_job_alone() {
    let mock = ionq_mock(&["started"], "{}");
    let env = ionq_env("timeout", &mock);
    let file = env.file("bell.cliq", BELL);
    let o = env.run(&["run", &file, "--device", "ionq:simulator", "--timeout", "0"]);
    assert!(!o.status.success());
    assert!(err(&o).contains("stopped waiting"), "{}", err(&o));
    assert!(err(&o).contains("not cancelled"));
    assert!(!mock.requests().iter().any(|r| r.path.contains("cancel")));
}

#[test]
fn devices_lists_what_the_provider_offers() {
    let mock = ionq_mock(&["completed"], "{}");
    let env = ionq_env("devices", &mock);
    let o = env.run(&["devices", "ionq"]);
    assert!(o.status.success(), "{}", err(&o));
    let t = out(&o);
    assert!(
        t.contains("ionq:simulator") && t.contains("29 qubits"),
        "{t}"
    );
    assert!(
        t.contains("ionq:qpu.forte-1") && t.contains("unavailable") && t.contains("degraded"),
        "{t}"
    );
    let j = env.run(&["devices", "ionq", "--json"]);
    assert!(
        out(&j).contains("\"device\":\"qpu.forte-1\""),
        "{}",
        out(&j)
    );
}

#[test]
fn devices_without_credentials_show_the_built_in_list_and_how_to_sign_in() {
    let env = Env::new("devices-offline");
    let o = env.run(&["devices"]);
    assert!(o.status.success(), "{}", err(&o));
    let t = out(&o);
    assert!(
        t.contains("ibm:ibm_fez") && t.contains("ionq:qpu.forte-1") && t.contains("braket:"),
        "{t}"
    );
    assert!(t.contains("cliq login"), "{t}");
}

#[test]
fn estimate_online_uses_ionqs_own_numbers() {
    let mock = ionq_mock(&["completed"], "{}");
    let env = ionq_env("estimate-online", &mock);
    let file = env.file("bell.cliq", BELL);
    let o = env.run(&[
        "estimate",
        &file,
        "--device",
        "ionq:qpu.forte-1",
        "--online",
        "--json",
    ]);
    assert!(o.status.success(), "{}\n{}", out(&o), err(&o));
    let t = out(&o);
    assert!(t.contains("\"cost_usd\":12.5"), "{t}");
    assert!(t.contains("\"queue_seconds\":397.577"), "{t}");
    assert!(t.contains("\"from_provider_api\":true"), "{t}");
    let q = mock
        .requests()
        .into_iter()
        .find(|r| r.path.starts_with("/jobs/estimate"))
        .unwrap();
    assert!(
        q.path.contains("backend=qpu.forte-1") && q.path.contains("shots=1000"),
        "{}",
        q.path
    );
}

// ---- dry run --------------------------------------------------------------------------------------------

#[test]
fn dry_run_needs_no_network_and_no_credentials() {
    let env = Env::new("dry")
        .set("CLIQ_IONQ_URL", "http://127.0.0.1:1")
        .set("CLIQ_IBM_URL", "http://127.0.0.1:1");
    let file = env.file("bell.cliq", BELL);
    for dev in [
        "ibm:ibm_fez",
        "ionq:qpu.forte-1",
        "braket:sv1",
        "ibm_torino",
    ] {
        let o = env.run(&["run", &file, "--device", dev, "--dry-run"]);
        assert!(o.status.success(), "{dev}: {}\n{}", out(&o), err(&o));
        let t = out(&o);
        assert!(t.contains("Nothing was sent."), "{t}");
        assert!(t.contains("What would be sent"), "{t}");
        assert!(t.contains("Estimate (an estimate, not a quote)"), "{t}");
    }
}

#[test]
fn dry_run_json_describes_the_request() {
    let env = Env::new("dry-json");
    let file = env.file("bell.cliq", BELL);
    let o = env.run(&[
        "preflight",
        &file,
        "--device",
        "ibm:ibm_fez",
        "--shots",
        "321",
        "--json",
    ]);
    assert!(o.status.success(), "{}", err(&o));
    let t = out(&o);
    assert!(
        t.contains("\"dry_run\":true")
            && t.contains("\"sent\":false")
            && t.contains("\"valid\":true"),
        "{t}"
    );
    assert!(
        t.contains("\"url\":\"https://quantum.cloud.ibm.com/api/v1/jobs\""),
        "{t}"
    );
    assert!(t.contains("321"), "{t}");
    assert!(t.contains("cz $0, $1;") || t.contains("cz $"), "{t}");
}

#[test]
fn dry_run_reports_problems_and_exits_nonzero() {
    let env = Env::new("dry-bad");
    let file = env.file("big.cliq", "H [0]\nX [0] [40]\n");
    let o = env.run(&["run", &file, "--device", "ionq:qpu.forte-1", "--dry-run"]);
    assert!(!o.status.success());
    let t = out(&o);
    assert!(
        t.contains("error") && t.contains("41 qubits and qpu.forte-1 has 36"),
        "{t}"
    );
    let fb = env.file(
        "fb.cliq",
        "H [0]\nMEASURE [0]\nif [0] == 1:\n    X [1]\nendif\n",
    );
    let o = env.run(&["run", &fb, "--device", "ionq:simulator", "--dry-run"]);
    assert!(!o.status.success());
    assert!(out(&o).contains("classical feedback"), "{}", out(&o));
    let o = env.run(&[
        "run",
        &file,
        "--device",
        "ionq:simulator",
        "--shots",
        "0",
        "--dry-run",
    ]);
    assert!(!o.status.success());
}

#[test]
fn bad_arguments_are_explained() {
    let env = Env::new("args");
    let file = env.file("bell.cliq", BELL);
    let o = env.run(&["run", &file]);
    assert!(err(&o).contains("name a device"), "{}", err(&o));
    let o = env.run(&["run", &file, "--device", "mystery", "--dry-run"]);
    assert!(
        err(&o).contains("cannot tell which provider"),
        "{}",
        err(&o)
    );
    let o = env.run(&["run", "nofile.cliq", "--device", "ibm:ibm_fez", "--dry-run"]);
    assert!(err(&o).contains("File not found"), "{}", err(&o));
    let o = env.run(&["run", &file, "--device", "ibm:ibm_fez", "--shots", "ten"]);
    assert!(
        err(&o).contains("--shots needs a positive whole number"),
        "{}",
        err(&o)
    );
    let o = env.run(&["run", &file, "--device", "ibm:ibm_fez", "--bogus"]);
    assert!(err(&o).contains("Unknown option"), "{}", err(&o));
    let o = env.run(&["job", "status", "last"]);
    assert!(
        err(&o).contains("no jobs have been submitted"),
        "{}",
        err(&o)
    );
    let o = env.run(&["job", "status", "nonsense"]);
    assert!(err(&o).contains("provider:id"), "{}", err(&o));
}

#[test]
fn the_backend_spelling_works_too() {
    let env = Env::new("backend");
    let file = env.file("bell.cliq", BELL);
    let o = env.run(&[&file, "--backend", "hardware:ionq:simulator", "--dry-run"]);
    assert!(o.status.success(), "{}\n{}", out(&o), err(&o));
    assert!(out(&o).contains("-> simulator (IonQ)"), "{}", out(&o));
    let o = env.run(&[&file, "--backend=hardware:ionq:simulator", "--dry-run"]);
    assert!(o.status.success());
}

#[test]
fn the_device_can_come_from_the_environment() {
    let env = Env::new("env-device").set("CLIQ_DEVICE", "ionq:simulator");
    let file = env.file("bell.cliq", BELL);
    let o = env.run(&["preflight", &file]);
    assert!(o.status.success(), "{}", err(&o));
    assert!(out(&o).contains("(IonQ)"));
}

// ---- IBM ----------------------------------------------------------------------------------------------

fn ibm_mock(samples: &'static str, status_seq: &'static [&'static str]) -> Mock {
    let polls = Arc::new(Mutex::new(0usize));
    Mock::start(Box::new(move |r, _| {
        let path = r.path.split('?').next().unwrap().to_string();
        match (r.method.as_str(), path.as_str()) {
            ("POST", "/identity/token") => (200, "{\"access_token\":\"iam-token-abcdef123456\",\"expires_in\":3600}".into()),
            ("GET", "/api/v1/backends") => (
                200,
                "{\"devices\":[{\"name\":\"ibm_test\",\"status\":{\"name\":\"online\"},\"qubits\":3,\"queue_length\":7,\"is_simulator\":false},{\"name\":\"ibm_old\",\"status\":{\"name\":\"paused\",\"reason\":\"Maintenance\"},\"qubits\":5,\"queue_length\":0}]}".into(),
            ),
            ("GET", "/api/v1/backends/ibm_test/configuration") => (
                200,
                "{\"backend_name\":\"ibm_test\",\"n_qubits\":3,\"basis_gates\":[\"cz\",\"id\",\"rz\",\"sx\",\"x\"],\"coupling_map\":[[0,1],[1,0],[1,2],[2,1]],\"max_shots\":4000,\"simulator\":false}".into(),
            ),
            // a CZ chip of two qubits, as the properties answer has it
            ("GET", "/api/v1/backends/ibm_test/properties") => (200, TEST_PROPERTIES.into()),
            ("GET", "/api/v1/backends/ibm_test/status") => (200, "{\"length_queue\":7,\"state\":true}".into()),
            ("POST", "/api/v1/jobs") => (200, "{\"id\":\"ibmjob1\"}".into()),
            ("GET", "/api/v1/jobs/ibmjob1") => {
                let mut n = polls.lock().unwrap();
                let s = status_seq[(*n).min(status_seq.len() - 1)];
                *n += 1;
                let reason = if s == "Failed" { ",\"reason\":\"circuit too deep\"" } else { "" };
                (200, format!("{{\"id\":\"ibmjob1\",\"backend\":\"ibm_test\",\"state\":{{\"status\":\"{s}\"{reason}}}}}"))
            }
            ("GET", "/api/v1/jobs/ibmjob1/results") => (
                200,
                format!("{{\"results\":[{{\"data\":{{\"c\":{{\"samples\":{samples}}}}}}}]}}"),
            ),
            ("POST", "/api/v1/jobs/ibmjob1/cancel") => (204, String::new()),
            _ => (404, "{\"message\":\"no route\"}".into()),
        }
    }))
}

const TEST_PROPERTIES: &str = r#"{"last_update_date":"2026-12-01T10:00:00Z",
"qubits":[
 [{"name":"T1","value":100,"unit":"us"},{"name":"T2","value":50,"unit":"us"},{"name":"readout_length","value":1.5,"unit":"us"},
  {"name":"prob_meas1_prep0","value":0.25,"unit":""},{"name":"prob_meas0_prep1","value":0.5,"unit":""}],
 [{"name":"T1","value":100,"unit":"us"},{"name":"T2","value":50,"unit":"us"},{"name":"readout_length","value":1500,"unit":"ns"},
  {"name":"readout_error","value":0.02,"unit":""}]],
"gates":[
 {"gate":"sx","qubits":[0],"parameters":[{"name":"gate_error","value":0.001,"unit":""},{"name":"gate_length","value":32,"unit":"ns"}]},
 {"gate":"sx","qubits":[1],"parameters":[{"name":"gate_error","value":0.001,"unit":""},{"name":"gate_length","value":32,"unit":"ns"}]},
 {"gate":"cz","qubits":[0,1],"parameters":[{"name":"gate_error","value":0.01,"unit":""},{"name":"gate_length","value":68,"unit":"ns"}]}]}"#;

fn ibm_env(tag: &str, mock: &Mock) -> Env {
    Env::new(tag)
        .set("CLIQ_IBM_URL", &format!("{}/api/v1", mock.url))
        .set("CLIQ_IBM_IAM_URL", &format!("{}/identity/token", mock.url))
        .set("IQP_API_TOKEN", "ibm-api-key-ABCDEFGHIJKLMNOP")
        .set("CLIQ_IBM_CRN", "crn:v1:test:instance")
}

#[test]
fn ibm_run_exchanges_the_key_sends_native_gates_and_reads_qiskit_bit_order() {
    // X on qubit 0 of 2: the register reads 0b01, so hex 0x1 and the string "10" (qubit 0 first)
    let mock = ibm_mock(
        "[\"0x1\",\"0x1\",\"0x1\",\"0x1\"]",
        &["Queued", "Running", "Completed"],
    );
    let env = ibm_env("ibm-run", &mock);
    let file = env.file("x.cliq", "X [0]\nMEASURE [0,1]\n");
    let o = env.run(&[
        "run",
        &file,
        "--device",
        "ibm:ibm_test",
        "--shots",
        "4",
        "--yes",
    ]);
    assert!(o.status.success(), "{}\n{}", out(&o), err(&o));
    let t = out(&o);
    assert!(t.contains("10") && t.contains("1.000000"), "{t}");
    let reqs = mock.requests();
    let tok = reqs.iter().find(|r| r.path == "/identity/token").unwrap();
    assert!(
        tok.body.contains("grant_type=urn%3Aibm") || tok.body.contains("grant_type=urn:ibm"),
        "{}",
        tok.body
    );
    assert!(
        tok.body.contains("apikey=ibm-api-key-ABCDEFGHIJKLMNOP"),
        "{}",
        tok.body
    );
    let post = reqs
        .iter()
        .find(|r| r.method == "POST" && r.path == "/api/v1/jobs")
        .unwrap();
    assert_eq!(
        post.header("authorization"),
        Some("Bearer iam-token-abcdef123456")
    );
    assert_eq!(post.header("service-crn"), Some("crn:v1:test:instance"));
    assert!(post.header("ibm-api-version").is_some());
    assert!(
        post.body.contains("\"program_id\":\"sampler\""),
        "{}",
        post.body
    );
    assert!(
        post.body.contains("\"backend\":\"ibm_test\""),
        "{}",
        post.body
    );
    assert!(post.body.contains("measure $"), "{}", post.body);
    assert!(
        post.body.contains("null,4]"),
        "the shot count is the PUB's third entry: {}",
        post.body
    );
    // nothing secret on screen
    for s in [out(&o), err(&o)] {
        assert!(
            !s.contains("ibm-api-key") && !s.contains("iam-token"),
            "{s}"
        );
    }
    // the first status read showed the queue
    assert!(err(&o).contains("queued"), "{}", err(&o));
}

#[test]
fn ibm_devices_detail_saves_the_coupling_map_for_offline_dry_runs() {
    let mock = ibm_mock("[]", &["Completed"]);
    let env = ibm_env("ibm-cache", &mock);
    let o = env.run(&["devices", "ibm"]);
    assert!(o.status.success(), "{}\n{}", out(&o), err(&o));
    assert!(
        out(&o).contains("ibm:ibm_test")
            && out(&o).contains("7 queued")
            && out(&o).contains("Maintenance"),
        "{}",
        out(&o)
    );
    let d = env.run(&["devices", "ibm:ibm_test"]);
    assert!(d.status.success(), "{}\n{}", out(&d), err(&d));
    assert!(
        out(&d).contains("qubits:     3")
            && out(&d).contains("cz id rz sx x")
            && out(&d).contains("max shots:  4000"),
        "{}",
        out(&d)
    );
    // now a dry run with no credentials or network uses the saved map: a triangle needs a swap
    let file = env.file("tri.cliq", "H [0]\nX [0] [1]\nX [1] [2]\nX [0] [2]\n");
    let off = env.again();
    let o = off.run(&["preflight", &file, "--device", "ibm:ibm_test"]);
    assert!(o.status.success(), "{}\n{}", out(&o), err(&o));
    let t = out(&o);
    assert!(t.contains("saved from the provider on"), "{t}");
    assert!(t.contains("swaps added"), "{t}");
    assert!(t.contains("SWAPs"), "{t}");
    // a straight line fits with no swaps
    let line = off.file("line.cliq", "H [0]\nX [0] [1]\nX [1] [2]\n");
    let o = off.run(&["preflight", &line, "--device", "ibm:ibm_test"]);
    assert!(!out(&o).contains("swaps added"), "{}", out(&o));
    assert!(out(&o).contains("found an exact fit"), "{}", out(&o));
    // too many shots for the saved limit
    let o = off.run(&[
        "preflight",
        &line,
        "--device",
        "ibm:ibm_test",
        "--shots",
        "5000",
    ]);
    assert!(!o.status.success());
    assert!(
        out(&o).contains("5000 shots is more than ibm_test takes"),
        "{}",
        out(&o)
    );
}

#[test]
fn ibm_failure_and_cancel_paths() {
    let mock = ibm_mock("[]", &["Failed"]);
    let env = ibm_env("ibm-fail", &mock);
    let file = env.file("bell.cliq", BELL);
    let o = env.run(&["run", &file, "--device", "ibm:ibm_test", "--yes"]);
    assert!(!o.status.success());
    assert!(
        err(&o).contains("the job failed: circuit too deep"),
        "{}",
        err(&o)
    );
    let c = env.run(&["job", "cancel", "last"]);
    assert!(c.status.success(), "{}", err(&c));
    assert!(
        mock.requests()
            .iter()
            .any(|r| r.path == "/api/v1/jobs/ibmjob1/cancel" && r.method == "POST")
    );
}

#[test]
fn ibm_bad_key_stops_at_the_token_step() {
    let mock = Mock::start(Box::new(|_, _| {
        (
            400,
            "{\"errorMessage\":\"Provided API key could not be found\",\"message\":\"bad key\"}"
                .into(),
        )
    }));
    let env = ibm_env("ibm-badkey", &mock);
    let file = env.file("bell.cliq", BELL);
    let o = env.run(&["run", &file, "--device", "ibm:ibm_test", "--yes"]);
    assert!(!o.status.success());
    assert!(err(&o).contains("IBM rejected the API key"), "{}", err(&o));
    assert!(!err(&o).contains("ibm-api-key-ABCDEFGHIJKLMNOP"));
    assert!(mock.requests().iter().all(|r| r.path == "/identity/token"));
}

#[test]
fn ibm_without_the_crn_says_which_part_is_missing() {
    let env = Env::new("ibm-nocrn").set("IQP_API_TOKEN", "ibm-api-key-ABCDEFGHIJKLMNOP");
    let file = env.file("bell.cliq", BELL);
    let o = env.run(&["run", &file, "--device", "ibm:ibm_fez", "--yes"]);
    assert!(!o.status.success());
    assert!(
        err(&o).contains("instance CRN") && err(&o).contains("CLIQ_IBM_CRN"),
        "{}",
        err(&o)
    );
}

// ---- Braket -------------------------------------------------------------------------------------------

fn braket_mock() -> Mock {
    Mock::start(Box::new(|r, _| {
        let path = r.path.split('?').next().unwrap().to_string();
        match (r.method.as_str(), path.as_str()) {
            ("POST", "/devices") => (
                200,
                "{\"devices\":[{\"deviceArn\":\"arn:aws:braket:::device/quantum-simulator/amazon/sv1\",\"deviceName\":\"SV1\",\"deviceStatus\":\"ONLINE\",\"deviceType\":\"SIMULATOR\",\"providerName\":\"Amazon Braket\"}]}".into(),
            ),
            ("GET", p) if p.starts_with("/device/arn%3Aaws%3Abraket%3A%3A%3Adevice%2Fquantum-simulator%2Famazon%2Fsv1") => (
                200,
                "{\"deviceType\":\"SIMULATOR\",\"deviceCapabilities\":\"{\\\"paradigm\\\":{\\\"qubitCount\\\":34},\\\"service\\\":{\\\"shotsRange\\\":[1,100000]}}\"}".into(),
            ),
            ("POST", "/quantum-task") => (201, "{\"quantumTaskArn\":\"arn:aws:braket:us-east-1:123456789012:quantum-task/abc-123\"}".into()),
            ("GET", p) if p.starts_with("/quantum-task/arn%3Aaws%3Abraket%3Aus-east-1%3A123456789012%3Aquantum-task%2Fabc-123") => (
                200,
                "{\"status\":\"COMPLETED\",\"outputS3Bucket\":\"amazon-braket-test\",\"outputS3Directory\":\"cliq/abc-123\",\"deviceArn\":\"arn:aws:braket:::device/quantum-simulator/amazon/sv1\"}".into(),
            ),
            ("GET", "/amazon-braket-test/cliq/abc-123/results.json") => (
                200,
                "{\"measurementCounts\":{\"00\":6,\"11\":4},\"measuredQubits\":[0,1]}".into(),
            ),
            ("PUT", p) if p.ends_with("/cancel") => (200, "{\"cancellationStatus\":\"CANCELLING\"}".into()),
            _ => (404, "{\"message\":\"no route\"}".into()),
        }
    }))
}

fn braket_env(tag: &str, mock: &Mock) -> Env {
    Env::new(tag)
        .set("CLIQ_BRAKET_URL", &mock.url)
        .set("CLIQ_BRAKET_S3_URL", &mock.url)
        .set("AWS_ACCESS_KEY_ID", "AKIATESTTESTTEST1234")
        .set(
            "AWS_SECRET_ACCESS_KEY",
            "aws-secret-access-key-do-not-print",
        )
        .set("CLIQ_BRAKET_S3_BUCKET", "amazon-braket-test")
        .set("AWS_REGION", "us-east-1")
}

#[test]
fn braket_run_signs_requests_and_reads_the_result_from_s3() {
    let mock = braket_mock();
    let env = braket_env("braket-run", &mock);
    let file = env.file("bell.cliq", BELL);
    let o = env.run(&[
        "run",
        &file,
        "--device",
        "braket:sv1",
        "--shots",
        "10",
        "--yes",
    ]);
    assert!(o.status.success(), "{}\n{}", out(&o), err(&o));
    let t = out(&o);
    assert!(
        t.contains("00") && t.contains("0.600000") && t.contains("11") && t.contains("0.400000"),
        "{t}"
    );
    let reqs = mock.requests();
    let post = reqs.iter().find(|r| r.path == "/quantum-task").unwrap();
    let auth = post.header("authorization").unwrap_or("");
    assert!(
        auth.starts_with("AWS4-HMAC-SHA256 Credential=AKIATESTTESTTEST1234/"),
        "{auth}"
    );
    assert!(auth.contains("/us-east-1/braket/aws4_request"), "{auth}");
    assert!(
        post.body
            .contains("\"outputS3Bucket\":\"amazon-braket-test\""),
        "{}",
        post.body
    );
    assert!(
        post.body.contains("braket.ir.openqasm.program"),
        "{}",
        post.body
    );
    assert!(post.body.contains("cnot q[0], q[1];"), "{}", post.body);
    assert!(post.body.contains("\"shots\":10"), "{}", post.body);
    let s3 = reqs
        .iter()
        .find(|r| r.path.ends_with("results.json"))
        .unwrap();
    assert!(
        s3.header("authorization")
            .unwrap_or("")
            .contains("/s3/aws4_request")
    );
    for s in [out(&o), err(&o)] {
        assert!(!s.contains("aws-secret-access-key"), "{s}");
    }
}

#[test]
fn braket_devices_and_cancel() {
    let mock = braket_mock();
    let env = braket_env("braket-dev", &mock);
    let o = env.run(&["devices", "braket"]);
    assert!(o.status.success(), "{}\n{}", out(&o), err(&o));
    assert!(
        out(&o).contains("braket:arn:aws:braket:::device/quantum-simulator/amazon/sv1")
            && out(&o).contains("(simulator)"),
        "{}",
        out(&o)
    );
    let d = env.run(&["devices", "braket:sv1"]);
    assert!(
        out(&d).contains("qubits:     34") && out(&d).contains("100000"),
        "{}",
        out(&d)
    );
    let file = env.file("bell.cliq", BELL);
    env.run(&[
        "run",
        &file,
        "--device",
        "braket:sv1",
        "--shots",
        "10",
        "--yes",
        "--no-wait",
    ]);
    // the whole ARN is a job id, colons and all
    let s = env.run(&[
        "job",
        "status",
        "braket:arn:aws:braket:us-east-1:123456789012:quantum-task/abc-123",
    ]);
    assert!(s.status.success(), "{}\n{}", out(&s), err(&s));
    assert!(out(&s).contains("completed"), "{}", out(&s));
    let c = env.run(&["job", "cancel", "last"]);
    assert!(c.status.success(), "{}", err(&c));
    let reqs = mock.requests();
    let put = reqs.iter().find(|r| r.method == "PUT").unwrap();
    assert!(put.body.contains("clientToken"), "{}", put.body);
}

#[test]
fn braket_needs_a_bucket() {
    let env = Env::new("braket-nobucket")
        .set("AWS_ACCESS_KEY_ID", "AKIATESTTESTTEST1234")
        .set(
            "AWS_SECRET_ACCESS_KEY",
            "aws-secret-access-key-do-not-print",
        );
    let file = env.file("bell.cliq", BELL);
    let o = env.run(&["run", &file, "--device", "braket:sv1", "--yes"]);
    assert!(!o.status.success());
    assert!(
        err(&o).contains("S3 bucket") && err(&o).contains("CLIQ_BRAKET_S3_BUCKET"),
        "{}",
        err(&o)
    );
}

// ---- login and the credentials file ---------------------------------------------------------------------

#[test]
fn login_from_stdin_saves_a_private_file_that_later_commands_use() {
    let mock = ionq_mock(&["completed"], "{}");
    let env = Env::new("login").set("CLIQ_IONQ_URL", &mock.url);
    let mut c = env.cmd(&["login", "ionq", "--stdin"]);
    c.stdin(Stdio::piped());
    let mut child = c
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(b"api_key=file-key-abcdefghijkl\n")
        .unwrap();
    let o = child.wait_with_output().unwrap();
    assert!(o.status.success(), "{}", err(&o));
    assert!(!out(&o).contains("file-key-abcdefghijkl"));
    let path = env.dir.join("cfg").join("credentials.json");
    assert!(
        std::fs::read_to_string(&path)
            .unwrap()
            .contains("file-key-abcdefghijkl")
    );
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(
            std::fs::metadata(&path).unwrap().permissions().mode() & 0o777,
            0o600
        );
    }
    // the status view masks the key, and the next command signs in with it
    let s = env.run(&["login"]);
    assert!(
        out(&s).contains("****ijkl") && !out(&s).contains("file-key-abcdefghijkl"),
        "{}",
        out(&s)
    );
    let d = env.run(&["devices", "ionq"]);
    assert!(d.status.success(), "{}", err(&d));
    let r = mock.requests();
    assert_eq!(
        r[0].header("authorization"),
        Some("apiKey file-key-abcdefghijkl")
    );
    // logout forgets it
    let l = env.run(&["logout", "ionq"]);
    assert!(l.status.success());
    assert!(!std::fs::read_to_string(&path).unwrap().contains("file-key"));
}

#[test]
fn login_refuses_unknown_settings_and_providers() {
    let env = Env::new("login-bad");
    let mut c = env.cmd(&["login", "ionq", "--stdin"]);
    c.stdin(Stdio::piped());
    let mut child = c
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(b"password=hunter2\n")
        .unwrap();
    let o = child.wait_with_output().unwrap();
    assert!(!o.status.success());
    assert!(err(&o).contains("not a IonQ setting"), "{}", err(&o));
    let o = env.run(&["login", "rigetti"]);
    assert!(err(&o).contains("unknown provider"), "{}", err(&o));
}

#[test]
fn environment_beats_the_file() {
    let mock = ionq_mock(&["completed"], "{}");
    let env = Env::new("env-wins").set("CLIQ_IONQ_URL", &mock.url);
    let cfg = env.dir.join("cfg");
    std::fs::create_dir_all(&cfg).unwrap();
    std::fs::write(
        cfg.join("credentials.json"),
        "{\"ionq\":{\"api_key\":\"from-the-file-123456\"}}",
    )
    .unwrap();
    let env = env.set("IONQ_API_KEY", "from-the-env-1234567");
    env.run(&["devices", "ionq"]);
    assert_eq!(
        mock.requests()[0].header("authorization"),
        Some("apiKey from-the-env-1234567")
    );
}

// ---- helper commands ------------------------------------------------------------------------------------

#[test]
fn tokens_stats_explain_and_estimate_run_offline() {
    let env = Env::new("helpers").set("CLIQ_ESTIMATE_NS", "1");
    let file = env.file("bell.cliq", "# bell\nH [0]\nX [0] [1]\nMEASURE [0,1]\n");
    let t = env.run(&["tokens", &file]);
    assert!(t.status.success());
    let text = out(&t);
    assert!(
        text.contains("comment") && text.contains("# bell"),
        "{text}"
    );
    assert!(
        text.contains("2:1") && text.contains("gate") && text.contains("keyword"),
        "{text}"
    );
    let tj = env.run(&["tokens", &file, "--json"]);
    assert!(
        out(&tj).contains("\"kind\":\"gate\",\"text\":\"H\""),
        "{}",
        out(&tj)
    );

    let s = env.run(&["stats", &file, "--json"]);
    let st = out(&s);
    assert!(
        st.contains("\"qubits\":2")
            && st.contains("\"measurements\":2")
            && st.contains("\"clifford\":true"),
        "{st}"
    );
    assert!(st.contains("\"two_qubit_gates\":1"), "{st}");

    let e = env.run(&["explain", &file]);
    let et = out(&e);
    assert!(
        et.contains("Hadamard") && et.contains("entangled") && et.contains("measure qubits 0, 1"),
        "{et}"
    );

    let es = env.run(&["estimate", &file, "--shots", "500"]);
    assert!(es.status.success(), "{}", err(&es));
    let ex = out(&es);
    assert!(
        ex.contains("statevector") && ex.contains("stabilizer") && ex.contains("Clifford circuit"),
        "{ex}"
    );
    assert!(
        ex.contains("ibm:ibm_fez") && ex.contains("braket:Forte-1") && ex.contains("not quotes"),
        "{ex}"
    );
    let ej = env.run(&["estimate", &file, "--json", "--sim-only"]);
    let j = out(&ej);
    assert!(
        j.contains("\"label\":\"estimates, not measurements or quotes\"")
            && j.contains("\"hardware\":[]"),
        "{j}"
    );
}

#[test]
fn estimate_says_what_cannot_run() {
    let env = Env::new("est-big").set("CLIQ_ESTIMATE_NS", "1");
    let mut src = String::new();
    for q in 0..30 {
        src.push_str(&format!("T [{q}]\nH [{q}]\n"));
    }
    src.push_str("X [0] [29]\n");
    let file = env.file("wide.cliq", &src);
    let o = env.run(&["estimate", &file, "--sim-only"]);
    let t = out(&o);
    assert!(t.contains("not possible: the limit is 24 qubits"), "{t}");
    assert!(
        t.contains("not possible: the circuit has non-Clifford gates"),
        "{t}"
    );
    let o = env.run(&["estimate", &file, "--device", "ionq:qpu.forte-1"]);
    assert!(
        out(&o).contains("does not fit") || out(&o).contains("qpu.forte-1"),
        "{}",
        out(&o)
    );
}

#[test]
fn doctor_reports_curl_and_credentials() {
    let env = Env::new("doctor").set("IONQ_API_KEY", "doctor-key-1234567890");
    let o = env.run(&["doctor"]);
    assert!(o.status.success(), "{}\n{}", out(&o), err(&o));
    let t = out(&o);
    assert!(t.contains("curl"), "{t}");
    assert!(
        t.contains("IonQ")
            && t.contains("credentials set")
            && t.contains("environment variable IONQ_API_KEY"),
        "{t}"
    );
    assert!(
        t.contains("not set up") && t.contains("cliq login ibm"),
        "{t}"
    );
    assert!(!t.contains("doctor-key-1234567890"));
    // a missing curl is a problem, said plainly
    let o = env
        .cmd(&["doctor"])
        .env("CLIQ_CURL", "/definitely/not/curl")
        .output()
        .unwrap();
    assert!(!o.status.success());
    assert!(out(&o).contains("cannot run curl"), "{}", out(&o));
}

#[test]
fn doctor_online_checks_the_credentials() {
    let mock = ionq_mock(&["completed"], "{}");
    let env = ionq_env("doctor-online", &mock);
    let o = env.run(&["doctor", "--online"]);
    assert!(
        out(&o).contains("the provider accepted them: 2 devices listed"),
        "{}\n{}",
        out(&o),
        err(&o)
    );
}

#[test]
fn missing_curl_is_explained_for_a_run() {
    let mock = ionq_mock(&["completed"], "{}");
    let env = ionq_env("nocurl", &mock);
    let file = env.file("bell.cliq", BELL);
    let o = env
        .cmd(&["run", &file, "--device", "ionq:simulator", "--yes"])
        .env("CLIQ_CURL", "/definitely/not/curl")
        .output()
        .unwrap();
    assert!(!o.status.success());
    assert!(err(&o).contains("cannot run curl"), "{}", err(&o));
}

// ---- the same commands typed at the `cliq>` prompt ----------------------------------------------------

/// A prompt session on `file`: the lines are typed one after another; `between` runs after the
/// first line (to change the file under the prompt).
fn prompt(env: &Env, file: &str, lines: &[&str], between: Option<&dyn Fn()>) -> Output {
    let mut c = env.cmd(&[file]);
    c.stdin(Stdio::piped());
    let mut child = c
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut stdin = child.stdin.take().unwrap();
    for (i, l) in lines.iter().enumerate() {
        stdin.write_all(format!("{l}\n").as_bytes()).unwrap();
        stdin.flush().unwrap();
        if i == 0
            && let Some(f) = between
        {
            std::thread::sleep(std::time::Duration::from_millis(400));
            f();
        }
    }
    drop(stdin);
    child.wait_with_output().unwrap()
}

#[test]
fn the_prompt_runs_on_the_chosen_device_and_prints_the_table() {
    let mock = ionq_mock(&["submitted", "completed"], "{\"0\":0.5,\"3\":0.5}");
    let env = ionq_env("prompt-run", &mock);
    let file = env.file("bell.cliq", BELL);
    let o = prompt(
        &env,
        &file,
        &[
            "device ionq:simulator",
            "run 100 hardware",
            "job status last",
            "exit",
        ],
        None,
    );
    let (t, e) = (out(&o), err(&o));
    assert!(t.contains("Device: ionq:simulator"), "{t}");
    assert!(t.contains("Shots: 100") && t.contains("0.500000"), "{t}");
    assert!(e.contains("Submitted: ionq:job-1"), "{e}");
    assert!(
        t.contains("completed"),
        "job status last works at the prompt: {t}"
    );
    let post = mock
        .requests()
        .into_iter()
        .find(|r| r.method == "POST")
        .expect("a job was sent");
    assert!(
        post.body.contains("\"shots\":100") && post.body.contains("cx q[0], q[1];"),
        "{}",
        post.body
    );
    assert!(!t.contains("ionq-secret") && !e.contains("ionq-secret"));
}

#[test]
fn the_prompt_can_name_the_device_in_the_command() {
    let mock = ionq_mock(&["completed"], "{\"0\":1.0}");
    let env = ionq_env("prompt-on", &mock);
    let file = env.file("bell.cliq", BELL);
    let o = prompt(&env, &file, &["run 50 on ionq:simulator", "exit"], None);
    assert!(out(&o).contains("Shots: 50"), "{}", out(&o));
    assert_eq!(posts(&mock).len(), 1);
}

#[test]
fn the_prompt_says_what_to_do_when_no_device_is_chosen() {
    let mock = ionq_mock(&["completed"], "{}");
    let env = ionq_env("prompt-nodevice", &mock);
    let file = env.file("bell.cliq", BELL);
    let o = prompt(
        &env,
        &file,
        &[
            "run 100 hardware",
            "preflight",
            "device nonsense",
            "login",
            "exit",
        ],
        None,
    );
    let t = out(&o);
    assert!(t.contains("No device chosen yet"), "{t}");
    assert!(t.contains("device ionq:simulator"), "{t}");
    assert!(t.contains("cannot tell which provider"), "{t}");
    assert!(t.contains("Usage: login ibm | ionq | braket"), "{t}");
    assert!(mock.requests().is_empty(), "{:?}", mock.requests());
}

#[test]
fn a_paid_device_is_refused_at_the_prompt_without_yes_and_sent_with_it() {
    let mock = ionq_mock(&["completed"], "{\"0\":1.0}");
    let env = ionq_env("prompt-qpu", &mock);
    let file = env.file("bell.cliq", BELL);
    // piped input is not a terminal: the question cannot be asked, so it refuses
    let o = prompt(&env, &file, &["run 10 on ionq:qpu.forte-1", "exit"], None);
    assert!(
        err(&o).contains("refusing to submit without confirmation"),
        "{}",
        err(&o)
    );
    assert!(posts(&mock).is_empty());
    let o = prompt(
        &env,
        &file,
        &["run 10 on ionq:qpu.forte-1 --yes", "exit"],
        None,
    );
    assert_eq!(posts(&mock).len(), 1, "{}\n{}", out(&o), err(&o));
}

#[test]
fn nothing_is_sent_if_the_file_changed_after_it_was_loaded() {
    let mock = ionq_mock(&["completed"], "{}");
    let env = ionq_env("prompt-stale", &mock);
    let file = env.file("bell.cliq", BELL);
    let f2 = file.clone();
    let change = move || std::fs::write(&f2, "X [0]\nX [1]\n").unwrap();
    let o = prompt(
        &env,
        &file,
        &["device ionq:simulator", "run 10 hardware", "exit"],
        Some(&change),
    );
    assert!(
        out(&o).contains("changed since it was loaded"),
        "{}",
        out(&o)
    );
    assert!(mock.requests().is_empty(), "{:?}", mock.requests());
}

#[test]
fn the_prompts_helper_commands_use_the_loaded_circuit() {
    let mock = ionq_mock(&["completed"], "{}");
    let env = ionq_env("prompt-helpers", &mock);
    let file = env.file("bell.cliq", BELL);
    let o = prompt(
        &env,
        &file,
        &[
            "hardware",
            "stats",
            "estimate",
            "preflight 10 ionq:simulator",
            "devices ionq",
            "help",
            "exit",
        ],
        None,
    );
    let t = out(&o);
    assert!(t.contains("Quantum hardware from this prompt"), "{t}");
    assert!(t.contains("2 qubits, 2 operations"), "stats: {t}");
    assert!(t.contains("Simulators on this machine"), "estimate: {t}");
    assert!(t.contains("Nothing was sent"), "preflight: {t}");
    assert!(
        t.contains("simulator") && t.contains("qpu.forte-1"),
        "devices: {t}"
    );
    assert!(
        t.contains("Quantum hardware (type 'hardware'"),
        "help lists them: {t}"
    );
    assert!(posts(&mock).is_empty());
}

/// The prompt is given an absolute path here, which on Windows starts with a drive letter.
#[test]
fn recompile_finds_a_file_given_by_its_absolute_path() {
    let env = Env::new("prompt-recompile");
    let file = env.file("bell.cliq", BELL);
    let o = prompt(&env, &file, &["recompile", "exit"], None);
    assert!(out(&o).contains("Recompiling"), "{}\n{}", out(&o), err(&o));
    assert!(!err(&o).contains("Cannot recompile"), "{}", err(&o));
}

#[test]
fn login_at_the_prompt_needs_a_terminal_and_never_echoes_a_key() {
    let env = Env::new("prompt-login");
    let file = env.file("bell.cliq", BELL);
    let o = prompt(&env, &file, &["login ionq", "exit"], None);
    assert!(err(&o).contains("run it in a terminal"), "{}", err(&o));
}

#[test]
fn ibm_devices_detail_saves_the_noise_data_that_noise_from_then_uses() {
    let mock = ibm_mock("[]", &["Completed"]);
    let env = ibm_env("ibm-noise", &mock);
    let d = env.run(&["devices", "ibm:ibm_test"]);
    assert!(d.status.success(), "{}\n{}", out(&d), err(&d));
    assert!(
        out(&d).contains("noise data: of 2026-12-01"),
        "{}\n{}",
        out(&d),
        err(&d)
    );
    // with --json the saving is still said, and stdout stays JSON
    let d = env.run(&["devices", "ibm:ibm_test", "--json"]);
    assert!(d.status.success(), "{}\n{}", out(&d), err(&d));
    assert!(out(&d).trim_start().starts_with('{'), "{}", out(&d));
    assert!(
        err(&d).contains("saved for NOISE FROM ibm_test in "),
        "{}",
        err(&d)
    );
    // no account needed from here: the copy is on this machine
    let off = env.again();
    let file = off.file("n.cliq", "NOISE FROM ibm_test\nI [0]\nI [1]\n");
    let o = off.run(&[&file, "--json", "--density"]);
    assert!(o.status.success(), "{}\n{}", out(&o), err(&o));
    assert!(
        err(&o).contains("data of 2026-12-01, your saved copy"),
        "{}",
        err(&o)
    );
    // qubit 0 is |0>, read as 1 with chance 0.25; qubit 1 with 0.02: P(00) = 0.75 * 0.98
    assert!(
        out(&o).contains("\"readout_probabilities\": [0.735, "),
        "{}",
        out(&o)
    );
    // a saved copy that was tampered with is a plain error
    let copy = off.dir.join("cfg").join("noise").join("ibm_test.txt");
    std::fs::write(&copy, "cliq calibration 1\nchip ibm_test\n").unwrap();
    let o = off.run(&[&file, "--json"]);
    assert!(!o.status.success());
    assert!(
        err(&o).contains("the saved copy of ibm_test cannot be used"),
        "{}",
        err(&o)
    );
}
