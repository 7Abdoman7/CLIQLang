//! Chips and start mappings read from files (ADR-073): the formats other tools write, and
//! the rules about which files a circuit may name.
//!
//! No message here repeats anything from inside a file: a circuit from somewhere else must not
//! be able to show the text of a file on this computer.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::io::Read as _;
use std::path::{Path, PathBuf};

use super::super::json::Json;
use super::{Chip, MAX_CHIP, Shape, tidy};

/// The largest chip or layout file that is read (a Qiskit backend configuration of a large
/// chip is a few megabytes).
const MAX_FILE: u64 = 16 << 20;
/// The most links of a chip from a file (1024 qubits in a lattice have about 2000).
const MAX_LINKS: usize = 20_000;
/// The largest chip from a file that may join every pair.
const MAX_ALL_PAIRS: usize = 128;

thread_local! {
    /// The folder of the circuit file being run: what a `CHIP file` line starts from.
    static FOLDER: RefCell<Option<PathBuf>> = const { RefCell::new(None) };
    /// The folder the circuit really came from, while a copy of it elsewhere is read.
    static ORIGINAL: RefCell<Option<PathBuf>> = const { RefCell::new(None) };
}

/// Runs `call` on a copy of a circuit whose file is in `folder`.
pub(in crate::native) fn copy_of<T>(folder: PathBuf, call: impl FnOnce() -> T) -> T {
    let before = ORIGINAL.with(|f| f.borrow_mut().replace(folder));
    let out = call();
    ORIGINAL.with(|f| *f.borrow_mut() = before);
    out
}

/// Where the circuit being read was copied from, as the program that made the copy says
/// (`copy_of`, or `CLIQ_CIRCUIT_DIR`). The circuit itself cannot set it.
pub(in crate::native) fn original() -> Option<PathBuf> {
    ORIGINAL.with(|f| f.borrow().clone()).or_else(|| {
        std::env::var_os("CLIQ_CIRCUIT_DIR")
            .filter(|d| !d.is_empty())
            .map(PathBuf::from)
    })
}

/// While it lives, `CHIP file NAME` and `NOISE FROM` are looked up beside the circuit file.
pub(in crate::native) struct Folder(Option<PathBuf>);

impl Folder {
    pub(in crate::native) fn of(circuit: impl AsRef<Path>) -> Folder {
        let parent = circuit.as_ref().parent();
        let folder = parent
            .filter(|p| !p.as_os_str().is_empty())
            .map_or_else(|| PathBuf::from("."), Path::to_path_buf);
        Folder(FOLDER.with(|f| f.borrow_mut().replace(folder)))
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        FOLDER.with(|f| *f.borrow_mut() = self.0.take());
    }
}

/// The folder of the circuit file being read, if it came from one.
pub(in crate::native) fn folder() -> Option<PathBuf> {
    original().or_else(|| FOLDER.with(|f| f.borrow().clone()))
}

/// Whether the text being read came from a file, so that `CHIP file` can be followed.
pub(super) fn has_folder() -> bool {
    folder().is_some()
}

/// `NAME` of `file NAME`.
pub(super) fn file_word(text: &str) -> Option<&str> {
    let (word, rest) = text.trim().split_once(char::is_whitespace)?;
    (word.eq_ignore_ascii_case("file") && !rest.trim().is_empty()).then(|| rest.trim())
}

/// Whether a `--chip` or `--map` value names a file.
pub(super) fn names_file(value: &str) -> bool {
    let lower = value.trim().to_ascii_lowercase();
    lower.ends_with(".json") || lower.ends_with(".txt") || lower.contains(['/', '\\'])
}

fn read(path: &Path, shown: &str) -> Result<String, String> {
    let no_files = if cfg!(target_arch = "wasm32") {
        " (there are no files here: write the chip as CHIP links 0-1, 1-2)"
    } else {
        ""
    };
    let cannot =
        |why: &dyn std::fmt::Display| format!("cannot read the file {shown}: {why}{no_files}");
    // asked before opening: opening a pipe waits for a writer
    let meta = std::fs::metadata(path).map_err(|e| cannot(&e.kind()))?;
    if !meta.is_file() {
        return Err(cannot(&"it is not a file"));
    }
    let mut bytes = Vec::new();
    std::fs::File::open(path)
        .and_then(|f| f.take(MAX_FILE + 1).read_to_end(&mut bytes))
        .map_err(|e| cannot(&e.kind()))?;
    if bytes.len() as u64 > MAX_FILE {
        return Err(cannot(&"it is larger than 16 MB"));
    }
    String::from_utf8(bytes).map_err(|_| cannot(&"it is not UTF-8 text"))
}

/// Where a `CHIP file NAME` line points.
pub(super) fn beside(name: &str) -> Option<PathBuf> {
    folder().map(|f| f.join(name))
}

/// A chip's name as a message shows it: a long list of pairs is counted, not printed.
pub(super) fn short(name: &str) -> String {
    match name.split_once(' ') {
        Some((word @ ("links" | "device"), pairs)) if name.len() > 100 => {
            format!("{word} ({} pairs)", pairs.matches('-').count())
        }
        _ => name.to_string(),
    }
}

pub(super) fn device_item(item: &str) -> String {
    format!(
        "device takes pairs of two different qubits and single qubits below {MAX_CHIP}, like device 0-1, 1-2, 3, not '{item}'"
    )
}

/// Whether the name in a circuit's line points out of its folder by its own words.
pub(in crate::native) fn leaves(name: &str) -> bool {
    let absolute = name.starts_with(['/', '\\']) || name.contains(':');
    absolute || name.split(['/', '\\']).any(|part| part == "..")
}

/// The file `name` of `folder`, links followed; `None` when a link leads outside the folder.
/// What cannot be followed to its end cannot be checked, so it is an error and is not read.
pub(in crate::native) fn below(folder: &Path, name: &str) -> std::io::Result<Option<PathBuf>> {
    let real = std::fs::canonicalize(folder.join(name))?;
    let inside = std::fs::canonicalize(folder).is_ok_and(|f| real.starts_with(f));
    Ok(inside.then_some(real))
}

/// The chip of a `CHIP file NAME` line: `NAME` stays inside the circuit's folder.
pub(super) fn in_circuit(name: &str) -> Result<Chip, String> {
    if leaves(name) {
        return Err(format!(
            "'{name}' is not allowed: a CHIP file line takes a path below the circuit's folder, without '..' (copy the chip file next to the circuit, or give it with --chip)"
        ));
    }
    let folder = folder().ok_or_else(|| {
        format!(
            "CHIP file {name} is looked up beside the circuit file, and this text came without one: give the chip file with --chip (chip=\"path\" in Python), or write the pairs as CHIP links 0-1, 1-2"
        )
    })?;
    let real = below(&folder, name)
        .map_err(|e| format!("cannot read the file {name}: {}", e.kind()))?
        .ok_or_else(|| {
            format!(
                "'{name}' is not allowed: it is a link to a file outside the circuit's folder (copy the chip file next to the circuit, or give it with --chip)"
            )
        })?;
    load(&real, name)
}

impl Chip {
    /// A chip from `--chip` or the api: a shape, a bundled chip or a file.
    pub(super) fn option(text: &str) -> Result<Chip, String> {
        let text = text.trim();
        match file_word(text) {
            Some(path) => load(Path::new(path), path),
            None if names_file(text) => load(Path::new(text), text),
            None => Chip::parse(text),
        }
    }
}

fn load(path: &Path, shown: &str) -> Result<Chip, String> {
    let text = read(path, shown)?;
    let (n, links, lone) = coupling(&text).map_err(|e| format!("chip file {shown}: {e}"))?;
    Ok(Chip {
        name: format!("file {shown}"),
        n,
        links,
        shape: Shape::File,
        source: Some(path.to_path_buf()),
        lone,
    })
}

const FORMATS: &str = "CLIQ reads a Qiskit backend configuration or a list of pairs in JSON, a pytket Architecture.to_dict(), Amazon Braket device properties, or text pairs like 0-1, 1-2";

/// A number of a chip qubit.
fn qubit(v: &Json) -> Option<usize> {
    let n = match v {
        Json::Num(n) => *n,
        Json::Str(s) => s.parse::<usize>().ok()? as f64,
        _ => return None,
    };
    (n >= 0.0 && n.fract() == 0.0 && n < MAX_CHIP as f64).then_some(n as usize)
}

fn not_qubit(what: &str, i: usize) -> String {
    format!(
        "{what} {i} does not hold whole qubit numbers from 0 to {}",
        MAX_CHIP - 1
    )
}

type Pairs = Vec<(usize, usize)>;

fn all_pairs(n: usize) -> Pairs {
    (0..n)
        .flat_map(|a| (a + 1..n).map(move |b| (a, b)))
        .collect()
}

fn pairs(list: &[Json]) -> Result<Pairs, String> {
    list.iter()
        .enumerate()
        .map(|(i, p)| match p.arr() {
            Some([a, b]) => qubit(a)
                .zip(qubit(b))
                .ok_or_else(|| not_qubit("pair", i + 1)),
            _ => Err(format!("entry {} is not a pair [a, b]", i + 1)),
        })
        .collect()
}

/// The number of qubits, the links and the qubits a chip file names.
fn coupling(text: &str) -> Result<(usize, Pairs, Vec<usize>), String> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let start = text.trim_start();
    // the qubits the file says there are, linked or not
    let mut alone: Vec<usize> = Vec::new();
    // a count that says how far the numbers go without saying which are qubits
    let mut upto = None;
    let links = if start.starts_with(['{', '[']) {
        let json = Json::parse(text).map_err(|e| format!("not valid JSON ({e})"))?;
        from_json(&json, &mut alone, &mut upto)?
    } else {
        from_text(text)?
    };
    let highest = links
        .iter()
        .flat_map(|&(a, b)| [a, b])
        .chain(alone.iter().copied())
        .chain(upto)
        .max();
    let Some(highest) = highest else {
        return Err(format!("it names no qubits. {FORMATS}"));
    };
    let links = tidy(links);
    if links.len() > MAX_LINKS {
        return Err(format!("it has more than {MAX_LINKS} links"));
    }
    Ok((highest + 1, links, alone))
}

fn from_text(text: &str) -> Result<Pairs, String> {
    let mut out = Vec::new();
    for (no, line) in text.lines().enumerate() {
        let code = line.split('#').next().unwrap_or("");
        for item in code.split(',').map(str::trim).filter(|p| !p.is_empty()) {
            let pair = item
                .split_once('-')
                .and_then(|(a, b)| {
                    let n = |s: &str| s.trim().parse::<usize>().ok().filter(|&n| n < MAX_CHIP);
                    n(a).zip(n(b))
                })
                .ok_or_else(|| {
                    format!(
                        "line {} is not pairs of qubit numbers below {MAX_CHIP} like 0-1, 1-2",
                        no + 1
                    )
                })?;
            out.push(pair);
        }
    }
    Ok(out)
}

/// `["node", [3]]`: a pytket node, its register and indices.
fn pytket_node(v: &Json) -> Option<(String, Vec<usize>)> {
    let [name, index] = v.arr()? else {
        return None;
    };
    let index = index.arr()?.iter().map(qubit).collect::<Option<_>>()?;
    Some((name.str()?.to_string(), index))
}

const PYTKET: &str = "its pytket nodes are not all [\"name\", [numbers]] and listed under nodes";

/// A node keeps its number when all are of one register with one index each. Otherwise (a
/// grid, say) they are numbered in pytket's own order, by register and then indices, as the
/// Python package numbers an `Architecture`.
fn pytket(nodes: &[Json], links: &[Json], alone: &mut Vec<usize>) -> Result<Pairs, String> {
    let mut number = BTreeMap::new();
    for node in nodes {
        number.insert(pytket_node(node).ok_or(PYTKET)?, 0);
    }
    if number.len() > MAX_CHIP {
        return Err(format!("it has more than {MAX_CHIP} nodes"));
    }
    let register = number.keys().next().map(|n| n.0.clone());
    let plain = number
        .keys()
        .all(|(name, index)| index.len() == 1 && Some(name) == register.as_ref());
    for (k, (node, n)) in number.iter_mut().enumerate() {
        *n = if plain { node.1[0] } else { k };
    }
    alone.extend(number.values().copied());
    let of = |v: &Json| pytket_node(v).and_then(|n| number.get(&n).copied());
    links
        .iter()
        .map(|l| {
            let ends = l.get("link").and_then(Json::arr).and_then(|e| match e {
                [a, b] => of(a).zip(of(b)),
                _ => None,
            });
            ends.ok_or_else(|| PYTKET.to_string())
        })
        .collect()
}

fn from_json(
    json: &Json,
    alone: &mut Vec<usize>,
    upto: &mut Option<usize>,
) -> Result<Pairs, String> {
    if let Some(list) = json.arr() {
        return pairs(list);
    }
    let count = |v: &Json, key: &str| -> Result<usize, String> {
        v.num()
            .filter(|&n| n >= 1.0 && n.fract() == 0.0 && n <= MAX_CHIP as f64)
            .map(|n| n as usize)
            .ok_or_else(|| format!("{key} must be a whole number from 1 to {MAX_CHIP}"))
    };
    // Qiskit: backend.configuration().to_dict()
    if let Some(map) = json.get("coupling_map") {
        let list = map.arr().ok_or(
            "coupling_map is not a list of pairs (a simulator that joins every pair has none: use --chip \"full N\")",
        )?;
        if let Some(n) = json.get("n_qubits") {
            alone.extend(0..count(n, "n_qubits")?);
        }
        return pairs(list);
    }
    // pytket: Architecture.to_dict()
    if let (Some(nodes), Some(links)) = (
        json.get("nodes").and_then(Json::arr),
        json.get("links").and_then(Json::arr),
    ) {
        return pytket(nodes, links, alone);
    }
    // pytket: FullyConnected.to_dict() has its nodes and no links
    if let Some(nodes) = json.get("nodes").and_then(Json::arr)
        && json.get("links").is_none()
        && nodes
            .iter()
            .all(|n| pytket_node(n).is_some_and(|n| n.0 == "fcNode"))
    {
        let n = nodes.len();
        if !(1..=MAX_ALL_PAIRS).contains(&n) {
            return Err(format!(
                "a fully connected device has from 1 to {MAX_ALL_PAIRS} nodes"
            ));
        }
        alone.extend(0..n);
        return Ok(all_pairs(n));
    }
    // Amazon Braket: the device properties, their paradigm, or the connectivity alone
    let paradigm = json.get("paradigm").unwrap_or(json);
    let connectivity = paradigm.get("connectivity").unwrap_or(paradigm);
    let full = connectivity.get("fullyConnected");
    let graph = connectivity.get("connectivityGraph");
    if full.is_none() && graph.is_none() {
        return Err(format!("its JSON has no qubit pairs. {FORMATS}"));
    }
    let stated = paradigm
        .get("qubitCount")
        .map(|n| count(n, "qubitCount"))
        .transpose()?;
    if full == Some(&Json::Bool(true)) {
        let n = stated.filter(|&n| n <= MAX_ALL_PAIRS).ok_or_else(|| {
            format!(
                "a fully connected device needs the qubitCount beside it, at most {MAX_ALL_PAIRS} (give the whole paradigm object, or --chip \"full N\")"
            )
        })?;
        alone.extend(0..n);
        return Ok(all_pairs(n));
    }
    let Some(Json::Obj(graph)) = graph else {
        return Err("connectivityGraph is missing or is not an object".into());
    };
    let mut out = Vec::new();
    let mut named = BTreeSet::new();
    for (i, (from, to)) in graph.iter().enumerate() {
        let from = qubit(&Json::Str(from.clone())).ok_or_else(|| not_qubit("entry", i + 1))?;
        named.insert(from);
        for t in to.arr().ok_or_else(|| not_qubit("entry", i + 1))? {
            let t = qubit(t).ok_or_else(|| not_qubit("entry", i + 1))?;
            out.push((from, t));
        }
        if out.len() > 2 * MAX_LINKS {
            return Err(format!("it has more than {MAX_LINKS} links"));
        }
    }
    alone.extend(named);
    *upto = stated.map(|n| n - 1);
    Ok(out)
}

/// A chip that keeps a device's numbers can have numbers with no link. Circuit qubits placed
/// there move to joined ones, and only when those run out to the qubits the chip names without
/// a link; a number that is no qubit is never used.
pub(super) fn off_gaps(
    chip: &Chip,
    at: &mut [usize],
    pins: &[(usize, usize)],
) -> Result<(), String> {
    if chip.shape != Shape::File || chip.links.is_empty() {
        return Ok(());
    }
    let mut joined = vec![false; chip.n];
    for &(a, b) in &chip.links {
        joined[a] = true;
        joined[b] = true;
    }
    let lone: BTreeSet<usize> = chip.lone.iter().copied().filter(|&p| !joined[p]).collect();
    let mut taken = vec![false; chip.n];
    for &p in at.iter() {
        taken[p] = true;
    }
    for (q, p) in at.iter_mut().enumerate() {
        if joined[*p] || pins.iter().any(|x| x.0 == q) {
            continue;
        }
        let free = (0..chip.n)
            .find(|&f| joined[f] && !taken[f])
            .or_else(|| lone.iter().copied().find(|&f| f == *p || !taken[f]));
        let Some(free) = free else {
            return Err(format!(
                "{} has {} qubits and the circuit uses more",
                short(&chip.name),
                joined.iter().filter(|&&j| j).count() + lone.len()
            ));
        };
        taken[*p] = false;
        taken[free] = true;
        *p = free;
    }
    Ok(())
}

/// `--map`: pairs as text, or a file holding a JSON list (Qiskit's `initial_index_layout()`:
/// entry i is the chip qubit of circuit qubit i) or an object `{"0": 3}`.
pub(super) fn pins(
    text: &str,
    defines: &[(String, usize)],
    qubits: usize,
) -> Result<Vec<(usize, usize)>, String> {
    if !names_file(text) {
        return super::parse_pins(text, defines);
    }
    let path = text.trim();
    let content = read(Path::new(path), path)?;
    layout(&content, qubits).map_err(|e| format!("layout file {path}: {e}"))
}

fn layout(text: &str, qubits: usize) -> Result<Vec<(usize, usize)>, String> {
    const SHAPE: &str =
        "it must be a JSON list of chip qubits, [3, 4, 5], or an object {\"0\": 3, \"1\": 4}";
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let json = Json::parse(text).map_err(|_| SHAPE)?;
    let pins: Vec<(usize, usize)> = match &json {
        // a transpiled circuit's ancillas follow the circuit's own qubits
        Json::Arr(list) => list
            .iter()
            .take(qubits)
            .enumerate()
            .map(|(q, p)| {
                qubit(p)
                    .map(|p| (q, p))
                    .ok_or_else(|| not_qubit("entry", q + 1))
            })
            .collect::<Result<_, _>>()?,
        Json::Obj(map) => map
            .iter()
            .enumerate()
            .map(|(i, (q, p))| {
                q.parse::<usize>()
                    .ok()
                    .zip(qubit(p))
                    .ok_or_else(|| not_qubit("entry", i + 1))
            })
            .collect::<Result<_, _>>()?,
        _ => return Err(SHAPE.into()),
    };
    let mut seen_q = BTreeSet::new();
    let mut seen_p = BTreeSet::new();
    for &(q, p) in &pins {
        if !seen_q.insert(q) {
            return Err(format!("circuit qubit {q} is placed twice"));
        }
        if !seen_p.insert(p) {
            return Err(format!("chip qubit {p} is used twice"));
        }
    }
    if pins.is_empty() {
        return Err(SHAPE.into());
    }
    Ok(pins)
}

/// `--save-layout`: the start mapping as a JSON list, Qiskit's `initial_layout`. Never over
/// the files the mapping was made from.
pub(super) fn save_layout(out: &str, at: &[usize], keep: &[&Path]) -> Result<(), String> {
    if keep.iter().any(|k| same_file(Path::new(out), k)) {
        return Err(format!(
            "--save-layout {out} would overwrite the circuit or chip file: give another name, for example layout.json"
        ));
    }
    let list: Vec<String> = at.iter().map(usize::to_string).collect();
    std::fs::write(out, format!("[{}]\n", list.join(", ")))
        .map_err(|e| format!("cannot write {out}: {e}"))
}

fn same_file(a: &Path, b: &Path) -> bool {
    // by device and file number, which also sees through a second hard link
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt as _;
        if let (Ok(x), Ok(y)) = (std::fs::metadata(a), std::fs::metadata(b)) {
            return x.dev() == y.dev() && x.ino() == y.ino();
        }
    }
    matches!(
        (std::fs::canonicalize(a), std::fs::canonicalize(b)),
        (Ok(x), Ok(y)) if x == y
    )
}
