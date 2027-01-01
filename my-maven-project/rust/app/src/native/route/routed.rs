//! `cliq map FILE --routed`: a circuit another tool already put on a chip, whose qubit
//! numbers are the chip's. Nothing is moved: its gates are counted and checked (ADR-073).

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::path::PathBuf;

use super::super::api::{OffLink, Program, RoutedReport};
use super::super::json::Json;
use super::{Ask, Chip, Circuit, connected, for_each_group, read};

/// One gate or measurement of the program.
struct Applied {
    line: usize,
    name: String,
    qubits: Vec<usize>,
    swap: bool,
}

/// The report, and the warnings of reading the circuit.
pub(super) fn check(src: Program, chip: Option<&str>) -> Result<(RoutedReport, String), String> {
    let mut applied = Vec::new();
    let mut warnings = String::new();
    let mut circuit = None;
    if src.qasm {
        // counted as the program writes them, as Qiskit counts: a gate it defines or includes
        // is one gate, and no qubit is added
        for g in super::super::qasm::gates(src.text)? {
            applied.push(Applied {
                line: g.line,
                swap: g.name == "swap",
                name: g.name,
                qubits: g.qubits,
            });
        }
    }
    let ask = Ask {
        chip: chip.map(String::from),
        ..Ask::default()
    };
    if !src.qasm {
        let read = read(src, &ask)?;
        warnings.clone_from(&read.warnings);
        for_each_group(&read.ops, &mut |op, group| {
            let name = if op.measure {
                "MEASURE".to_string()
            } else {
                format!("{}{}", "C".repeat(op.controls.len()), op.gate)
            };
            applied.push(Applied {
                line: op.line,
                swap: op.gate == "SWAP" && op.controls.is_empty(),
                name,
                qubits: group,
            });
        });
        circuit = Some(read);
    }
    let design = circuit.as_ref().map(|c| &c.design);
    let chip = match chip {
        Some(text) => std::rc::Rc::new(Chip::option(text).map_err(|e| format!("chip: {e}"))?),
        None => design.and_then(|d| d.chip.clone()).ok_or_else(|| {
            design.and_then(|d| d.chip_error.clone()).unwrap_or_else(|| {
                "--routed checks a circuit against a chip: give --chip, for example --chip \"line 5\", or add a CHIP line"
                    .to_string()
            })
        })?,
    };
    let g = chip.graph();
    // a number with no link that the chip does not name as a qubit: nothing can sit there
    let gap = |q: usize| !chip.links.is_empty() && g.adj[q].is_empty() && !chip.lone.contains(&q);
    let mut used = BTreeSet::new();
    let mut off: Vec<OffLink> = Vec::new();
    let mut seen = BTreeSet::new();
    let (mut two, mut swaps) = (0, 0);
    let mut level = std::collections::HashMap::new();
    for a in applied {
        if let Some(&q) = a.qubits.iter().find(|&&q| q >= chip.n) {
            return Err(format!(
                "line {}: there is no chip qubit {q}: {} has qubits 0 to {} (is this circuit routed for another chip?)",
                a.line,
                super::files::short(&chip.name),
                chip.n - 1
            ));
        }
        used.extend(a.qubits.iter().copied());
        let d = a
            .qubits
            .iter()
            .filter_map(|q| level.get(q))
            .max()
            .unwrap_or(&0)
            + 1;
        for &q in &a.qubits {
            level.insert(q, d);
        }
        let wrong = if a.qubits.len() < 2 {
            a.qubits.iter().any(|&q| gap(q))
        } else {
            two += 1;
            swaps += usize::from(a.swap);
            !connected(&g, a.qubits.iter().copied())
        };
        // a loop runs the same line many times: each wrong gate is listed once
        if wrong && seen.insert((a.line, a.name.clone(), a.qubits.clone())) {
            off.push(OffLink {
                line: a.line,
                gate: a.name,
                qubits: a.qubits,
            });
        }
    }
    let report = RoutedReport {
        chip: chip.name.clone(),
        chip_qubits: chip.n,
        qubits_used: used.into_iter().collect(),
        two_qubit_gates: two,
        swaps,
        depth: level.into_values().max().unwrap_or(0),
        ok: off.is_empty(),
        off_link: off,
    };
    Ok((report, warnings))
}

/// The chip file behind `--chip` or the `CHIP` line, if it is one.
pub(super) fn chip_file(circuit: &Circuit, chip: Option<&str>) -> Option<PathBuf> {
    match chip {
        Some(text) => Chip::option(text).ok()?.source,
        None => circuit.design.chip.as_ref()?.source.clone(),
    }
}

pub(super) fn json(r: &RoutedReport) -> String {
    let nums = |v: &[usize]| Json::Arr(v.iter().map(|&n| Json::n(n)).collect());
    let off = r
        .off_link
        .iter()
        .map(|o| {
            Json::obj([
                ("line", Json::n(o.line)),
                ("gate", Json::s(&o.gate)),
                ("qubits", nums(&o.qubits)),
            ])
        })
        .collect();
    Json::obj([
        ("chip", Json::s(&r.chip)),
        ("chip_qubits", Json::n(r.chip_qubits)),
        ("qubits_used", nums(&r.qubits_used)),
        ("two_qubit_gates", Json::n(r.two_qubit_gates)),
        ("swaps", Json::n(r.swaps)),
        ("depth", Json::n(r.depth)),
        ("off_link", Json::Arr(off)),
        ("ok", Json::Bool(r.ok)),
    ])
    .to_string_compact()
}

pub(super) fn text(r: &RoutedReport) -> String {
    const SHOWN: usize = 50;
    let plural = |n: usize, w: &str| format!("{n} {w}{}", if n == 1 { "" } else { "s" });
    let mut s = String::new();
    let _ = writeln!(
        s,
        "Chip: {} ({})",
        super::files::short(&r.chip),
        plural(r.chip_qubits, "qubit")
    );
    let _ = writeln!(s, "Qubits used: {}", r.qubits_used.len());
    let _ = writeln!(
        s,
        "Gates on 2+ qubits: {}   SWAP gates: {}   Depth: {}",
        r.two_qubit_gates, r.swaps, r.depth
    );
    if r.ok {
        let _ = writeln!(s, "Every gate is on joined qubits.");
        return s;
    }
    let _ = writeln!(
        s,
        "{} on qubits that are not joined:",
        plural(r.off_link.len(), "gate")
    );
    for o in r.off_link.iter().take(SHOWN) {
        let qs: Vec<String> = o.qubits.iter().map(usize::to_string).collect();
        let _ = writeln!(s, "  line {}: {} on {}", o.line, o.gate, qs.join(", "));
    }
    if r.off_link.len() > SHOWN {
        let _ = writeln!(
            s,
            "  ... and {} more (--json lists all)",
            r.off_link.len() - SHOWN
        );
    }
    s
}
