//! The documentation cannot rot: every `cliq` code block in the README, the Walkthrough and the
//! guide book is run, every example file runs, every relative link and heading anchor resolves,
//! and the numbers the docs state (flags, cases, exercises, version) match the code.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

fn repo() -> PathBuf {
    {
        // no `\\?\` prefix on Windows: it stops `..` from being resolved
        let p = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../..")
            .canonicalize()
            .unwrap();
        PathBuf::from(p.to_string_lossy().trim_start_matches(r"\\?\"))
    }
}

fn read(rel: &str) -> String {
    let p = repo().join(rel);
    std::fs::read_to_string(&p)
        .unwrap_or_else(|e| panic!("{}: {e}", p.display()))
        .replace("\r\n", "\n")
}

struct Run {
    out: String,
    err: String,
    ok: bool,
}

fn cliq(args: &[&str]) -> Run {
    let o = Command::new(env!("CARGO_BIN_EXE_cliq"))
        .args(args)
        .env_remove("CLIQ_SEED")
        .env("CLIQ_COLOR", "never")
        .output()
        .unwrap();
    Run {
        out: String::from_utf8_lossy(&o.stdout).into_owned(),
        err: String::from_utf8_lossy(&o.stderr).into_owned(),
        ok: o.status.success(),
    }
}

/// Write `src` to a scratch file (with the given extension) and run cliq on it.
fn cliq_src(src: &str, ext: &str, flags: &[&str]) -> Run {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let dir = std::env::temp_dir().join(format!("cliq-docs-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join(format!("b{}.{ext}", NEXT.fetch_add(1, Ordering::Relaxed)));
    std::fs::write(&file, src).unwrap();
    let file = file.to_string_lossy().into_owned();
    let mut args = vec![file.as_str()];
    args.extend_from_slice(flags);
    cliq(&args)
}

// ---- Markdown helpers ----

struct Block {
    /// Words after the opening fence, such as `cliq stabilizer`.
    info: Vec<String>,
    body: String,
    line: usize,
}

/// Fenced code blocks, and the lines outside them.
fn parse_md(text: &str) -> (Vec<Block>, Vec<(usize, String)>) {
    let mut blocks = Vec::new();
    let mut prose = Vec::new();
    let mut open: Option<Block> = None;
    for (i, line) in text.lines().enumerate() {
        let t = line.trim_start();
        if let Some(b) = open.as_mut() {
            if t.trim_end() == "```" {
                blocks.push(open.take().unwrap());
            } else {
                b.body.push_str(line.trim_start_matches(' '));
                b.body.push('\n');
            }
        } else if let Some(rest) = t.strip_prefix("```") {
            open = Some(Block {
                info: rest.split_whitespace().map(str::to_string).collect(),
                body: String::new(),
                line: i + 1,
            });
        } else {
            prose.push((i + 1, line.to_string()));
        }
    }
    assert!(open.is_none(), "unclosed code fence");
    (blocks, prose)
}

/// GitHub's heading anchor.
fn slug(heading: &str) -> String {
    heading
        .trim()
        .to_lowercase()
        .chars()
        .filter(|c| c.is_alphanumeric() || *c == ' ' || *c == '-' || *c == '_')
        .map(|c| if c == ' ' { '-' } else { c })
        .collect()
}

fn anchors(text: &str) -> BTreeSet<String> {
    let (_, prose) = parse_md(text);
    let mut seen: BTreeMap<String, usize> = BTreeMap::new();
    let mut out = BTreeSet::new();
    for (_, l) in prose {
        if let Some(h) = l.strip_prefix('#') {
            let h = h.trim_start_matches('#');
            if !h.starts_with(' ') {
                continue;
            }
            let s = slug(&h.replace('`', ""));
            let n = seen.entry(s.clone()).or_insert(0);
            out.insert(if *n == 0 {
                s.clone()
            } else {
                format!("{s}-{n}")
            });
            *n += 1;
        }
    }
    out
}

/// The targets of `](target)` links in prose (inline code is skipped).
fn links(prose: &[(usize, String)]) -> Vec<(usize, String)> {
    let mut out = Vec::new();
    for (n, line) in prose {
        let mut in_code = false;
        let bytes: Vec<char> = line.chars().collect();
        let mut i = 0;
        while i < bytes.len() {
            if bytes[i] == '`' {
                in_code = !in_code;
            } else if !in_code && bytes[i] == ']' && bytes.get(i + 1) == Some(&'(') {
                let rest: String = bytes[i + 2..].iter().collect();
                if let Some(end) = rest.find(')') {
                    out.push((*n, rest[..end].trim().to_string()));
                }
            }
            i += 1;
        }
    }
    out
}

fn markdown_files() -> Vec<String> {
    let mut v: Vec<String> = [
        "README.md",
        "CHANGELOG.md",
        "python/README.md",
        "editors/vscode/README.md",
        "editors/vscode/CHANGELOG.md",
        "editors/playground/README.md",
        "docs/WALKTHROUGH.md",
        "docs/README_PAPER.md",
        "docs/VQE_AUDIT.md",
        "release/README.md",
        "benchmarks/README.md",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    if let Ok(rd) = std::fs::read_dir(repo().join("book")) {
        for e in rd.flatten() {
            let n = e.file_name().to_string_lossy().into_owned();
            if n.ends_with(".md") {
                v.push(format!("book/{n}"));
            }
        }
    }
    v.retain(|f| repo().join(f).exists());
    v.sort();
    v
}

// ---- the tests ----

/// Flags a code block's info string can carry: how to run it.
fn flags_for(info: &[String]) -> Option<Vec<&'static str>> {
    let mut flags = vec!["--json", "--no-state", "--seed", "1"];
    for w in &info[1..] {
        match w.as_str() {
            "stabilizer" => flags.extend(["--backend", "stabilizer"]),
            "mps" => flags.extend(["--backend", "mps"]),
            "density" => flags.push("--density"),
            "noexec" => return None,
            other => panic!("unknown code block option `{other}`"),
        }
    }
    Some(flags)
}

/// Knobs (`@`, `@t0`) need a value before a plain run; the VQE chapters are about the circuit.
fn fill_knobs(src: &str) -> String {
    let mut out = String::new();
    let mut chars = src.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '@' {
            while chars
                .peek()
                .is_some_and(|c| c.is_alphanumeric() || *c == '_')
            {
                chars.next();
            }
            out.push_str("(0.5)");
        } else {
            out.push(c);
        }
    }
    out
}

#[test]
fn cliq_code_blocks_in_the_docs_run() {
    let mut ran = 0;
    let mut failures = Vec::new();
    for f in markdown_files() {
        let (blocks, _) = parse_md(&read(&f));
        for b in blocks
            .iter()
            .filter(|b| b.info.first().map(String::as_str) == Some("cliq"))
        {
            let Some(flags) = flags_for(&b.info) else {
                continue;
            };
            let r = cliq_src(&fill_knobs(&b.body), "cliq", &flags);
            ran += 1;
            if !r.ok {
                failures.push(format!(
                    "{f}:{}: {}",
                    b.line,
                    r.err.trim().lines().next().unwrap_or("")
                ));
            }
        }
    }
    assert!(
        ran >= 40,
        "found only {ran} cliq blocks: did the fence tags change?"
    );
    assert!(
        failures.is_empty(),
        "cliq blocks that do not run:\n{}",
        failures.join("\n")
    );
}

#[test]
fn qasm_code_blocks_in_the_docs_run() {
    let mut ran = 0;
    for f in markdown_files() {
        let (blocks, _) = parse_md(&read(&f));
        for b in blocks
            .iter()
            .filter(|b| b.info.first().map(String::as_str) == Some("qasm"))
        {
            let r = cliq_src(&b.body, "qasm", &["--json", "--no-state", "--seed", "1"]);
            ran += 1;
            assert!(r.ok, "{f}:{}: {}", b.line, r.err);
        }
    }
    let _ = ran; // the docs may have none; the check is that any that exist run
}

fn files_in(dir: &str, ext: &str) -> Vec<PathBuf> {
    fn walk(d: &Path, ext: &str, out: &mut Vec<PathBuf>) {
        let Ok(rd) = std::fs::read_dir(d) else { return };
        for e in rd.flatten() {
            let p = e.path();
            if p.is_dir() {
                walk(&p, ext, out);
            } else if p.extension().is_some_and(|x| x == ext) {
                out.push(p);
            }
        }
    }
    let mut out = Vec::new();
    walk(&repo().join(dir), ext, &mut out);
    out.sort();
    out
}

#[test]
fn every_example_file_runs_and_every_error_example_complains() {
    let mut checked = 0;
    for dir in ["docs/examples", "book/examples", "test", "release"] {
        for ext in ["cliq", "qasm"] {
            for p in files_in(dir, ext) {
                let rel = p
                    .strip_prefix(repo())
                    .unwrap()
                    .to_string_lossy()
                    .replace('\\', "/");
                let src = std::fs::read_to_string(&p).unwrap();
                let path = p.to_string_lossy().into_owned();
                if rel.starts_with("docs/examples/errors/") {
                    // opened as a user would, with nothing typed: each one errors or warns
                    // above 24 qubits the prompt opens without a state; a run still refuses
                    let run: &[&str] = if rel.ends_with("too-many-qubits.cliq") {
                        &["--json"]
                    } else {
                        &[]
                    };
                    let o = Command::new(env!("CARGO_BIN_EXE_cliq"))
                        .arg(&path)
                        .args(run)
                        .stdin(std::process::Stdio::null())
                        .env("CLIQ_COLOR", "never")
                        .output()
                        .unwrap();
                    let err = String::from_utf8_lossy(&o.stderr);
                    let out = String::from_utf8_lossy(&o.stdout);
                    let says = err.to_lowercase().contains("error")
                        || err.contains("Warning")
                        || out.to_lowercase().contains("error");
                    assert!(says, "{rel} should fail with an error or warn: {out}{err}");
                } else if src.contains('@') {
                    // VQE circuit: a plain run must say so instead of running with unset knobs
                    let r = cliq(&[&path, "--json", "--no-state"]);
                    assert!(!r.ok && r.err.contains("--vqe"), "{rel}: {}", r.err);
                } else {
                    let r = cliq(&[&path, "--json", "--no-state", "--seed", "1"]);
                    assert!(r.ok, "{rel}: {}", r.err);
                }
                checked += 1;
            }
        }
    }
    assert!(checked >= 60, "only {checked} example files found");
}

#[test]
fn links_and_anchors_in_the_docs_resolve() {
    let mut problems = Vec::new();
    for f in markdown_files() {
        let text = read(&f);
        let (_, prose) = parse_md(&text);
        let here = repo().join(&f);
        for (line, target) in links(&prose) {
            if target.starts_with("http") || target.starts_with("mailto:") || target.is_empty() {
                continue;
            }
            let (path, anchor) = match target.split_once('#') {
                Some((p, a)) => (p, Some(a)),
                None => (target.as_str(), None),
            };
            let file = if path.is_empty() {
                here.clone()
            } else {
                here.parent().unwrap().join(path)
            };
            if !file.exists() {
                problems.push(format!("{f}:{line}: {target} does not exist"));
                continue;
            }
            if let Some(a) = anchor
                && file.extension().is_some_and(|e| e == "md")
            {
                let set = anchors(
                    &std::fs::read_to_string(&file)
                        .unwrap()
                        .replace("\r\n", "\n"),
                );
                if !set.contains(a) {
                    problems.push(format!(
                        "{f}:{line}: no heading #{a} in {}",
                        file.file_name().unwrap().to_string_lossy()
                    ));
                }
            }
        }
    }
    assert!(
        problems.is_empty(),
        "broken links:\n{}",
        problems.join("\n")
    );
}

#[test]
fn readme_and_help_list_the_same_options() {
    let help = cliq(&["--help"]).out;
    let help_flags: BTreeSet<String> = help
        .lines()
        .filter_map(|l| l.trim_start().strip_prefix("--"))
        .map(|l| {
            format!(
                "--{}",
                l.split(|c: char| !(c.is_ascii_alphanumeric() || c == '-'))
                    .next()
                    .unwrap()
            )
        })
        .collect();
    assert!(
        help_flags.contains("--backend") && help_flags.contains("--density"),
        "{help}"
    );

    let readme = read("README.md");
    // every option in the README's usage table exists
    let mut table_flags = BTreeSet::new();
    for l in readme.lines().filter(|l| l.starts_with("| `")) {
        let cell = l.split('|').nth(1).unwrap();
        for w in cell.split(|c: char| !(c.is_ascii_alphanumeric() || c == '-')) {
            if w.starts_with("--") && w.len() > 2 {
                table_flags.insert(w.to_string());
            }
        }
    }
    for f in &table_flags {
        assert!(
            help.contains(f.as_str()),
            "README documents {f}, which --help does not list"
        );
    }
    // every option --help lists is in the README
    for f in &help_flags {
        assert!(
            readme.contains(f.as_str()),
            "--help lists {f}, which the README does not mention"
        );
    }
    // and in the Walkthrough's cheat sheet or chapters
    let walk = read("docs/WALKTHROUGH.md");
    for f in &help_flags {
        assert!(
            walk.contains(f.as_str()),
            "--help lists {f}, which the Walkthrough does not mention"
        );
    }
}

#[test]
fn numbers_stated_in_the_docs_match_the_code() {
    // recorded cases
    let cases = std::fs::read_dir(repo().join("my-maven-project/rust/app-cases"))
        .unwrap()
        .flatten()
        .filter(|e| e.path().extension().is_some_and(|x| x == "toml"))
        .count();
    let stated = format!("{} recorded", group_thousands(cases));
    let readme = read("README.md");
    assert!(
        readme.contains(&stated),
        "README should say `{stated}` (the count of cases in app-cases)"
    );
    assert!(
        read("docs/README_PAPER.md").contains(&stated),
        "docs/README_PAPER.md should say `{stated}`"
    );
    let total = group_thousands(cases);
    for f in ["paper/paper.md", "docs/PAPER_DRAFT.md"] {
        let text = read(f).replace("\n", " ");
        assert!(
            text.contains(&format!("{total} ")),
            "{f} should state the case count {total}"
        );
    }

    // exercises
    let list = cliq(&["check", "--list"]).out;
    let n = list
        .lines()
        .filter(|l| {
            l.trim_start()
                .chars()
                .next()
                .is_some_and(|c| c.is_ascii_digit())
        })
        .count();
    assert!(n >= 30, "cliq check --list printed {n} exercises");
    for f in ["README.md", "docs/WALKTHROUGH.md", "book/README.md"] {
        let text = read(f);
        for (i, _) in text.match_indices(" exercises") {
            let before = text[..i].split_whitespace().last().unwrap_or("");
            if let Ok(k) = before.parse::<usize>() {
                assert_eq!(
                    k, n,
                    "{f} says {k} exercises but `cliq check --list` has {n}"
                );
            }
        }
    }
}

fn group_thousands(n: usize) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

#[test]
fn version_is_the_same_everywhere() {
    let v = env!("CARGO_PKG_VERSION");
    assert_eq!(cliq(&["--version"]).out.trim(), format!("cliq {v}"));
    let toml_version = |t: &str| {
        t.lines()
            .find_map(|l| l.strip_prefix("version = \""))
            .map(|l| l.trim_end_matches('"').to_string())
            .unwrap()
    };
    assert_eq!(
        toml_version(&read("python/Cargo.toml")),
        v,
        "python/Cargo.toml"
    );
    assert!(
        read("CITATION.cff").contains(&format!("version: {v}")),
        "CITATION.cff"
    );
    for line in read("docs/WALKTHROUGH.md")
        .lines()
        .filter(|l| l.contains("\"cliq_version\""))
    {
        assert!(
            line.contains(&format!("\"{v}\"")),
            "the Walkthrough's JSON sample says {line}, the version is {v}"
        );
    }
    let changelog = read("CHANGELOG.md");
    assert!(
        changelog.contains(&format!("## {v} ")) || changelog.contains(&format!("## {v}\n")),
        "CHANGELOG.md has no entry for {v}"
    );
}

#[test]
fn walkthrough_table_of_contents_matches_its_chapters() {
    let text = read("docs/WALKTHROUGH.md");
    let (_, prose) = parse_md(&text);
    let chapters: Vec<String> = prose
        .iter()
        .filter_map(|(_, l)| l.strip_prefix("## "))
        .map(str::to_string)
        .collect();
    let toc: Vec<&String> = prose
        .iter()
        .map(|(_, l)| l)
        .filter(|l| l.len() > 3 && l.as_bytes()[0].is_ascii_digit() && l.contains("](#"))
        .collect();
    // chapters are numbered 1..N in order, and the table of contents lists each once
    let numbered: Vec<&String> = chapters
        .iter()
        .filter(|c| c.chars().next().is_some_and(|x| x.is_ascii_digit()))
        .collect();
    assert_eq!(
        numbered.len(),
        toc.len(),
        "chapters {numbered:?}\ntoc {toc:?}"
    );
    for (i, c) in numbered.iter().enumerate() {
        assert!(
            c.starts_with(&format!("{}. ", i + 1)),
            "chapter {c} is out of order"
        );
        assert!(toc[i].starts_with(&format!("{}. ", i + 1)));
    }
}
