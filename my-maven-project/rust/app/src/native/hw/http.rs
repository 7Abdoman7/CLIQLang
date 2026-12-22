//! A small HTTP client that runs `curl`, so the binary gains no dependency and no TLS stack
//! (ADR-063).
//!
//! Every request is described to curl on its standard input as a config file. That keeps the
//! secrets (bearer tokens, API keys, AWS keys) out of the process list and out of any log, and
//! it puts the body in the same place, so no temporary file is ever written.
//!
//! Only GET requests are retried. A submit is sent exactly once: retrying it after a timeout
//! could queue (and bill) the same job twice.

use std::io::Write as _;
use std::process::{Command, Stdio};
use std::time::Duration;

#[derive(Clone, Debug, Default)]
pub struct Request {
    pub method: String,
    pub url: String,
    pub headers: Vec<(String, String)>,
    pub body: Option<String>,
    /// `(access key id, secret key, region, service)`: curl signs the request (AWS SigV4).
    pub sigv4: Option<(String, String, String, String)>,
    /// A POST that is safe to repeat (it creates nothing), such as asking for a token.
    pub idempotent: bool,
}

impl Request {
    pub fn get(url: impl Into<String>) -> Request {
        Request {
            method: "GET".into(),
            url: url.into(),
            ..Request::default()
        }
    }

    pub fn post(url: impl Into<String>, body: impl Into<String>) -> Request {
        Request {
            method: "POST".into(),
            url: url.into(),
            body: Some(body.into()),
            ..Request::default()
        }
    }

    pub fn with(mut self, name: &str, value: &str) -> Request {
        self.headers.push((name.to_string(), value.to_string()));
        self
    }

    pub fn method(mut self, m: &str) -> Request {
        self.method = m.to_string();
        self
    }
}

#[derive(Clone, Debug)]
pub struct Response {
    pub status: u16,
    pub body: String,
}

impl Response {
    pub fn ok(&self) -> bool {
        (200..300).contains(&self.status)
    }
}

/// A value for a curl config file: quoted, with the escapes curl reads.
fn quote(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{0b}' => out.push_str("\\v"),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// The curl config that makes the request.
pub fn config(req: &Request) -> String {
    let mut c = String::new();
    c.push_str("silent\nshow-error\n");
    c.push_str("proto = \"=http,https\"\n");
    c.push_str("connect-timeout = 15\nmax-time = 120\n");
    c.push_str(&format!("request = {}\n", quote(&req.method)));
    c.push_str(&format!("url = {}\n", quote(&req.url)));
    for (k, v) in &req.headers {
        c.push_str(&format!("header = {}\n", quote(&format!("{k}: {v}"))));
    }
    if let Some((id, secret, region, service)) = &req.sigv4 {
        c.push_str(&format!(
            "aws-sigv4 = {}\n",
            quote(&format!("aws:amz:{region}:{service}"))
        ));
        c.push_str(&format!("user = {}\n", quote(&format!("{id}:{secret}"))));
    }
    if let Some(b) = &req.body {
        c.push_str(&format!("data-raw = {}\n", quote(b)));
    }
    c.push_str("write-out = \"\\n%{http_code}\"\n");
    c
}

fn curl_program() -> String {
    std::env::var("CLIQ_CURL").unwrap_or_else(|_| "curl".to_string())
}

/// Whether `curl` can be started, and its first output line.
pub fn curl_version() -> Result<String, String> {
    let out = Command::new(curl_program())
        .arg("--version")
        .output()
        .map_err(|e| missing(&e.to_string()))?;
    Ok(String::from_utf8_lossy(&out.stdout)
        .lines()
        .next()
        .unwrap_or("curl")
        .to_string())
}

/// `(major, minor)` from a line like `curl 7.81.0 (...)`.
pub fn version_numbers(line: &str) -> Option<(u32, u32)> {
    let v = line.split_whitespace().nth(1)?;
    let mut it = v.split('.');
    Some((it.next()?.parse().ok()?, it.next()?.parse().ok()?))
}

fn missing(why: &str) -> String {
    format!(
        "cannot run curl ({why}). CLIQ talks to the hardware providers through the curl program, which ships with Windows 10+, macOS and most Linux systems; install it or point CLIQ_CURL at it"
    )
}

fn once(req: &Request) -> Result<Response, String> {
    let mut child = Command::new(curl_program())
        .args(["-K", "-"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| missing(&e.to_string()))?;
    let cfg = config(req);
    let mut stdin = child.stdin.take().ok_or("curl has no standard input")?;
    // write from a thread: a large body must not deadlock against curl's output
    let writer = std::thread::spawn(move || {
        let _ = stdin.write_all(cfg.as_bytes());
    });
    let out = child
        .wait_with_output()
        .map_err(|e| format!("curl failed: {e}"))?;
    let _ = writer.join();
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    if !out.status.success() && text.trim().is_empty() {
        let err = String::from_utf8_lossy(&out.stderr);
        // curl's message can quote the URL, never the headers or the body
        return Err(format!(
            "network error: {}",
            err.trim().trim_start_matches("curl: ")
        ));
    }
    let Some((body, code)) = text.rsplit_once('\n') else {
        return Err("network error: no response".to_string());
    };
    let status: u16 = code.trim().parse().unwrap_or(0);
    if status == 0 {
        let err = String::from_utf8_lossy(&out.stderr);
        return Err(format!(
            "network error: {}",
            err.trim().trim_start_matches("curl: ")
        ));
    }
    Ok(Response {
        status,
        body: body.to_string(),
    })
}

fn backoff() -> Duration {
    let ms = std::env::var("CLIQ_HTTP_BACKOFF_MS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(500u64);
    Duration::from_millis(ms)
}

/// Sends the request. Reads (and token requests) are tried up to three times on a transport
/// error, a 429 or a 5xx; anything else is tried once.
pub fn send(req: &Request) -> Result<Response, String> {
    let safe = req.method == "GET" || req.idempotent;
    let tries = if safe { 3 } else { 1 };
    let mut last = Err("no attempt".to_string());
    for attempt in 0..tries {
        if attempt > 0 {
            std::thread::sleep(backoff() * (1 << (attempt - 1)));
        }
        last = once(req);
        match &last {
            Ok(r) if r.status != 429 && r.status < 500 => return last,
            _ => {}
        }
    }
    last
}

/// The reason in an error body: a JSON `message`/`error`/`detail`/`errors` field when there is
/// one, otherwise the first 200 characters.
pub fn reason(body: &str) -> String {
    if let Ok(j) = super::super::json::Json::parse(body) {
        for key in [
            "message",
            "error_description",
            "detail",
            "error",
            "Message",
            "errors",
        ] {
            match j.get(key) {
                Some(super::super::json::Json::Str(s)) => return s.clone(),
                Some(super::super::json::Json::Arr(a)) if !a.is_empty() => {
                    let mut s = String::new();
                    a[0].write(&mut s);
                    return s.chars().take(300).collect();
                }
                Some(v @ super::super::json::Json::Obj(_)) => {
                    let mut s = String::new();
                    v.write(&mut s);
                    return s.chars().take(300).collect();
                }
                _ => {}
            }
        }
    }
    let t: String = body.trim().chars().take(200).collect();
    if t.is_empty() {
        "(empty body)".to_string()
    } else {
        t
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn config_quotes_everything_a_secret_or_body_can_hold() {
        let req = Request::post("http://h/x", "{\"a\":\"b\\n\"}\nline")
            .with("Authorization", "Bearer a\"b\\c");
        let c = config(&req);
        assert!(c.contains("request = \"POST\""));
        assert!(c.contains("header = \"Authorization: Bearer a\\\"b\\\\c\""));
        assert!(c.contains("data-raw = \"{\\\"a\\\":\\\"b\\\\n\\\"}\\nline\""));
        assert!(c.ends_with("write-out = \"\\n%{http_code}\"\n"));
        assert!(!c.contains("aws-sigv4"));
    }

    #[test]
    fn sigv4_goes_into_the_config() {
        let mut r = Request::get("http://h/");
        r.sigv4 = Some((
            "AK".into(),
            "SK".into(),
            "us-east-1".into(),
            "braket".into(),
        ));
        let c = config(&r);
        assert!(c.contains("aws-sigv4 = \"aws:amz:us-east-1:braket\""));
        assert!(c.contains("user = \"AK:SK\""));
    }

    #[test]
    fn curl_versions_are_read() {
        assert_eq!(
            version_numbers("curl 7.81.0 (x86_64-pc-linux-gnu) libcurl/7.81.0"),
            Some((7, 81))
        );
        assert_eq!(version_numbers("curl 8.4.0 (Windows)"), Some((8, 4)));
        assert_eq!(version_numbers("nonsense"), None);
    }

    #[test]
    fn reasons_come_from_the_usual_json_fields() {
        assert_eq!(reason("{\"message\":\"bad key\"}"), "bad key");
        assert_eq!(reason("{\"error\":{\"code\":1}}"), "{\"code\":1}");
        assert_eq!(reason("plain text"), "plain text");
        assert_eq!(reason(""), "(empty body)");
    }
}
