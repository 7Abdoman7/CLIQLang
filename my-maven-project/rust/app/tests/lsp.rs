//! End-to-end checks of `cliq lsp`: a real server process over stdio, and the diagnostics on
//! every example circuit in the repository.

use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

struct Client {
    child: Child,
    stdin: ChildStdin,
    out: BufReader<ChildStdout>,
    next: u32,
}

impl Client {
    fn start() -> Client {
        let mut child = Command::new(env!("CARGO_BIN_EXE_cliq"))
            .arg("lsp")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        let stdin = child.stdin.take().unwrap();
        let out = BufReader::new(child.stdout.take().unwrap());
        Client {
            child,
            stdin,
            out,
            next: 1,
        }
    }

    fn send(&mut self, body: &str) {
        write!(self.stdin, "Content-Length: {}\r\n\r\n{body}", body.len()).unwrap();
        self.stdin.flush().unwrap();
    }

    fn read(&mut self) -> String {
        let mut len = 0;
        loop {
            let mut h = String::new();
            assert!(self.out.read_line(&mut h).unwrap() > 0, "server closed");
            let h = h.trim_end();
            if h.is_empty() {
                break;
            }
            if let Some(v) = h.strip_prefix("Content-Length: ") {
                len = v.parse().unwrap();
            }
        }
        let mut body = vec![0; len];
        self.out.read_exact(&mut body).unwrap();
        String::from_utf8(body).unwrap()
    }

    fn request(&mut self, method: &str, params: &str) -> String {
        let id = self.next;
        self.next += 1;
        self.send(&format!(
            r#"{{"jsonrpc":"2.0","id":{id},"method":"{method}","params":{params}}}"#
        ));
        self.read()
    }

    fn open(&mut self, uri: &str, text: &str) -> String {
        let text = text
            .replace('\\', "\\\\")
            .replace('"', "\\\"")
            .replace('\r', "\\r")
            .replace('\n', "\\n");
        self.send(&format!(
            r#"{{"jsonrpc":"2.0","method":"textDocument/didOpen","params":{{"textDocument":{{"uri":"{uri}","languageId":"cliq","version":1,"text":"{text}"}}}}}}"#
        ));
        self.read()
    }
}

#[test]
fn session_over_stdio() {
    let mut c = Client::start();
    let init = c.request(
        "initialize",
        r#"{"processId":null,"rootUri":null,"capabilities":{}}"#,
    );
    assert!(
        init.contains(r#""hoverProvider":true"#) && init.contains("cliq-lsp"),
        "{init}"
    );
    c.send(r#"{"jsonrpc":"2.0","method":"initialized","params":{}}"#);

    let d = c.open("file:///t.cliq", "H [0]\nFOO [1]\n");
    assert!(
        d.contains("publishDiagnostics") && d.contains("Unknown gate 'FOO'"),
        "{d}"
    );
    assert!(
        d.contains(r#""line":1"#) && d.contains(r#""severity":1"#),
        "{d}"
    );

    let h = c.request(
        "textDocument/hover",
        r#"{"textDocument":{"uri":"file:///t.cliq"},"position":{"line":0,"character":0}}"#,
    );
    assert!(h.contains("Hadamard"), "{h}");

    let sh = c.request("shutdown", "null");
    assert!(sh.contains(r#""result":null"#), "{sh}");
    c.send(r#"{"jsonrpc":"2.0","method":"exit"}"#);
    assert!(c.child.wait().unwrap().success());
}

#[test]
fn survives_garbage_and_exits_nonzero_without_shutdown() {
    let mut c = Client::start();
    c.send("{not json");
    let r = c.read();
    assert!(r.contains("-32700"), "{r}");
    // still alive
    let init = c.request("initialize", "{}");
    assert!(init.contains("capabilities"));
    c.send(r#"{"jsonrpc":"2.0","method":"exit"}"#);
    assert_eq!(c.child.wait().unwrap().code(), Some(1));
}

#[test]
fn handles_unicode_and_odd_text() {
    let mut c = Client::start();
    c.request("initialize", "{}");
    for text in [
        "",
        "\n\n",
        "# caf\u{e9} \u{1f600}\nH [0]\n",
        "H [0",
        "for [3]:\n",
        "MATRIX: = [\n",
        "ORACLE",
        "\u{0}",
    ] {
        let d = c.open("file:///u.cliq", &text.replace('\u{0}', ""));
        assert!(d.contains("publishDiagnostics"), "{text:?}: {d}");
    }
    let r = c.request(
        "textDocument/hover",
        r#"{"textDocument":{"uri":"file:///nope"},"position":{"line":9,"character":9}}"#,
    );
    assert!(r.contains(r#""result":null"#), "{r}");
}

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../..")
        .canonicalize()
        .unwrap()
}

fn cliq_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(rd) = std::fs::read_dir(dir) else {
        return;
    };
    for e in rd.flatten() {
        let p = e.path();
        if p.is_dir() {
            cliq_files(&p, out);
        } else if p.extension().is_some_and(|x| x == "cliq") {
            out.push(p);
        }
    }
}

#[test]
fn diagnostics_agree_with_the_cli_on_every_example() {
    let mut files = Vec::new();
    for d in ["docs/examples", "test", "release", "book"] {
        cliq_files(&repo().join(d), &mut files);
    }
    assert!(files.len() > 60, "found {} files", files.len());
    let mut c = Client::start();
    c.request("initialize", "{}");
    let (mut clean, mut bad) = (0, 0);
    for f in &files {
        let src = std::fs::read_to_string(f).unwrap();
        // under its own name, so that `NOISE FROM` finds the files beside it
        let path = f.to_string_lossy().replace('\\', "/");
        let root = if path.starts_with('/') { "" } else { "/" };
        let d = c.open(&format!("file://{root}{path}"), &src);
        let has_error = d.contains(r#""severity":1"#);
        // (Windows paths use backslashes)
        // wider than the simulator, but a circuit that draws and maps: not an error in an editor
        if f.ends_with("too-many-qubits.cliq") {
            assert!(!has_error, "{}: {d}", f.display());
        } else if f.to_string_lossy().replace('\\', "/").contains("/errors/") {
            bad += 1;
            // the known-bad examples are bad (except the ones that only warn)
            assert!(
                has_error || d.contains(r#""severity":2"#) || f.ends_with("at-without-vqe.cliq"),
                "{}: {d}",
                f.display()
            );
        } else {
            clean += 1;
            assert!(!has_error, "{}: {d}", f.display());
        }
    }
    assert!(clean > 50 && bad >= 8, "clean {clean} bad {bad}");
}
