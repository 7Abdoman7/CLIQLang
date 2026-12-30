//! `CHIP` and `MAP` through the `cliq` binary: what only a whole session shows.

use std::io::{Read as _, Write as _};
use std::process::{Command, Stdio};

fn session(name: &str, circuit: &str, args: &[&str], keys: &str) -> (bool, String) {
    let dir = std::env::temp_dir().join(format!("cliq-chip-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("c.cliq"), circuit).unwrap();
    let mut child = Command::new(env!("CARGO_BIN_EXE_cliq"))
        .arg("c.cliq")
        .args(args)
        .current_dir(&dir)
        // no credentials and no saved devices of whoever runs the test
        .env("HOME", &dir)
        .env("CLIQ_HOME", &dir)
        .env("XDG_CONFIG_HOME", &dir)
        .env("APPDATA", &dir)
        .env("CLIQ_COLOR", "never")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    // a run that fails at once does not read its input
    let _ = child.stdin.take().unwrap().write_all(keys.as_bytes());
    let out = child.wait_with_output().unwrap();
    std::fs::remove_dir_all(dir).unwrap();
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    (out.status.success(), text)
}

const STAR: &str = "CHIP ibm_torino\nH [0]\nX [0] [1]\nX [0] [2]\n";

#[test]
fn a_wrong_chip_or_map_option_ends_the_run() {
    for args in [
        ["--chip", "triangle 3"],
        ["--chip", "line 1"],
        ["--map", "0->999"],
    ] {
        let (ok, text) = session("bad", STAR, &args, "f\n");
        assert!(!ok && !text.contains("cliq>"), "{args:?}\n{text}");
        assert!(text.contains("Error:"), "{text}");
    }
}

#[test]
fn hardware_commands_at_the_prompt_start_where_the_prompt_shows() {
    let keys =
        "map 0 5\nmap 1 6\nmap 2 4\npreflight ibm:ibm_torino\nrun 10 on ibm:ibm_torino --dry-run\n";
    let (ok, text) = session("screen", STAR, &[], keys);
    assert!(ok, "{text}");
    assert_eq!(text.matches("q0->5 q1->6 q2->4").count(), 2, "{text}");
    // the same for a mapping given at the start
    let (_, text) = session(
        "start",
        STAR,
        &["--map", "0->9, 1->8, 2->10"],
        "preflight ibm:ibm_torino\n",
    );
    assert!(text.contains("q0->9 q1->8 q2->10"), "{text}");
}

/// A session whose file is rewritten to `after` once the first prompt shows, then `recompile`d.
fn recompiled(name: &str, before: &str, after: &str, args: &[&str]) -> (bool, String) {
    let dir = std::env::temp_dir().join(format!("cliq-chip-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("c.cliq"), before).unwrap();
    let mut child = Command::new(env!("CARGO_BIN_EXE_cliq"))
        .arg("c.cliq")
        .args(args)
        .current_dir(&dir)
        .env("CLIQ_COLOR", "never")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut out = child.stdout.take().unwrap();
    let mut seen = Vec::new();
    let mut byte = [0];
    while !seen.ends_with(b"cliq> ") && out.read(&mut byte).unwrap() == 1 {
        seen.push(byte[0]);
    }
    std::fs::write(dir.join("c.cliq"), after).unwrap();
    let _ = child.stdin.take().unwrap().write_all(b"recompile\nstate\n");
    out.read_to_end(&mut seen).unwrap();
    let end = child.wait_with_output().unwrap();
    std::fs::remove_dir_all(dir).unwrap();
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&seen),
        String::from_utf8_lossy(&end.stderr)
    );
    (end.status.success(), text)
}

#[test]
fn a_recompile_that_no_longer_fits_the_chip_option_keeps_the_session() {
    let before = "H [0]\nX [0] [1]\n";
    let after = "H [0]\nX [0] [1]\nH [2]\n";
    let (ok, text) = recompiled("grown", before, after, &["--chip", "line 2"]);
    assert!(ok, "{text}");
    assert!(
        text.contains("Error:") && text.contains("Current step"),
        "{text}"
    );
}

#[test]
fn a_recompile_that_cannot_carry_swap_noise_ends_the_session() {
    // stepping on would leave the noise out
    let before = "CHIP line 2\nNOISE SWAP = 0.1\nH [0]\nX [0] [1]\n";
    let after = "CHIP line 3\nNOISE SWAP = 0.1\nH [0]\nX [0] [1]\nH [2]\n";
    let (ok, text) = recompiled("noisy", before, after, &["--chip", "line 2"]);
    assert!(!ok && !text.contains("Current step"), "{text}");
    assert!(text.contains("Error:"), "{text}");
}
