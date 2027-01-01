//! A tiny C-ABI wrapper around `cliq::api` for the browser playground: no wasm-bindgen, just
//! `alloc`/`dealloc` for passing text in and a JSON string out.
//!
//! Every function takes UTF-8 source text and returns a pointer to a JSON document, laid out as
//! a little-endian `u32` byte length followed by the bytes. Free it with `dealloc(ptr, 4 + len)`.

use std::fmt::Write as _;

/// The most qubits the playground simulates (2^22 amplitudes is 64 MB). Placing a circuit on a
/// chip needs no state, so it goes further.
const MAX_QUBITS: usize = 22;
/// Basis states listed in the result (the most probable first).
const MAX_STATES: usize = 64;

#[unsafe(no_mangle)]
pub extern "C" fn alloc(len: usize) -> *mut u8 {
    let mut v = Vec::<u8>::with_capacity(len.max(1));
    let p = v.as_mut_ptr();
    std::mem::forget(v);
    p
}

/// # Safety
/// `ptr` must come from `alloc(cap)` or from a result of this module with its full size.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dealloc(ptr: *mut u8, cap: usize) {
    unsafe { drop(Vec::from_raw_parts(ptr, 0, cap.max(1))) }
}

fn esc(s: &str, out: &mut String) {
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
}

fn list(items: &[String], out: &mut String) {
    out.push('[');
    for (i, s) in items.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        esc(s, out);
    }
    out.push(']');
}

fn num(x: f64) -> String {
    if x.is_finite() {
        format!("{x}")
    } else {
        "null".into()
    }
}

fn input<'a>(ptr: *const u8, len: usize) -> &'a str {
    // SAFETY: the caller wrote `len` bytes at `ptr` (from `alloc`)
    let bytes = unsafe { std::slice::from_raw_parts(ptr, len) };
    std::str::from_utf8(bytes).unwrap_or("")
}

fn ret(json: String) -> *mut u8 {
    let mut v = Vec::with_capacity(4 + json.len());
    v.extend_from_slice(&(json.len() as u32).to_le_bytes());
    v.extend_from_slice(json.as_bytes());
    v.shrink_to_fit();
    let p = v.as_mut_ptr();
    std::mem::forget(v);
    p
}

fn bits(index: usize, n: usize) -> String {
    // CLIQ's order: qubit 0 is the most significant bit
    (0..n)
        .map(|q| {
            if index >> (n - 1 - q) & 1 == 1 {
                '1'
            } else {
                '0'
            }
        })
        .collect()
}

/// Runs the circuit once and `shots` more times; `{ok, qubits, seed, states, measured, counts,
/// warnings}` or `{ok:false, error, warnings}`. `depth` (0 or 1) is the router's choice, which
/// changes results only under `NOISE SWAP` or `LINK` (and is refused without them).
#[unsafe(no_mangle)]
pub extern "C" fn run(ptr: *const u8, len: usize, seed: u32, shots: u32, depth: u32) -> *mut u8 {
    let src = input(ptr, len);
    let mut o = String::from("{");
    let fail = |o: &mut String, msg: &str, warnings: &[String]| {
        o.push_str("\"ok\":false,\"error\":");
        esc(msg, o);
        o.push_str(",\"warnings\":");
        list(warnings, o);
        o.push('}');
    };
    let (error, warnings) = cliq::api::diagnose(src);
    if let Some(e) = error {
        fail(&mut o, &e, &warnings);
        return ret(o);
    }
    if src.contains('@') {
        fail(
            &mut o,
            "This circuit has '@' knobs: they are VQE parameters. Replace them with angles to run it here.",
            &warnings,
        );
        return ret(o);
    }
    let n = match cliq::api::qubits(src) {
        Ok(n) => n,
        Err(e) => {
            fail(&mut o, &e, &warnings);
            return ret(o);
        }
    };
    if n > MAX_QUBITS {
        fail(
            &mut o,
            &format!(
                "The playground simulates up to {MAX_QUBITS} qubits and this circuit has {n}, so there are no results here. The circuit builder still draws it and a CHIP line shows the mapping and its SWAPs; for results use the cliq command on your computer."
            ),
            &warnings,
        );
        return ret(o);
    }
    let shots = shots.min(100_000) as usize;
    let on = cliq::api::Placement {
        minimize: if depth != 0 {
            cliq::api::Minimize::Depth
        } else {
            cliq::api::Minimize::Swaps
        },
        ..Default::default()
    };
    match cliq::api::simulate_on(
        src,
        u64::from(seed),
        (shots > 0).then_some(shots),
        &[],
        false,
        &on,
    ) {
        Err(e) => fail(&mut o, &e, &warnings),
        Ok(run) => {
            let mut probs: Vec<(usize, f64)> = run
                .statevector
                .iter()
                .enumerate()
                .map(|(i, &(re, im))| (i, re * re + im * im))
                .filter(|&(_, p)| p > 1e-12)
                .collect();
            probs.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
            let _ = write!(o, "\"ok\":true,\"qubits\":{n},\"seed\":{seed},\"states\":[");
            for (k, &(i, p)) in probs.iter().take(MAX_STATES).enumerate() {
                let (re, im) = run.statevector[i];
                if k > 0 {
                    o.push(',');
                }
                let _ = write!(
                    o,
                    "{{\"bits\":\"{}\",\"p\":{},\"re\":{},\"im\":{}}}",
                    bits(i, n),
                    num(p),
                    num(re),
                    num(im)
                );
            }
            let _ = write!(o, "],\"states_total\":{},\"measured\":[", probs.len());
            for (k, &(q, v)) in run.measured.iter().enumerate() {
                if k > 0 {
                    o.push(',');
                }
                let _ = write!(o, "[{q},{v}]");
            }
            o.push_str("],\"counts\":{");
            if let Some(samples) = &run.samples {
                let mut counts = std::collections::BTreeMap::new();
                for &s in samples {
                    *counts.entry(s).or_insert(0usize) += 1;
                }
                for (k, (i, c)) in counts.iter().enumerate() {
                    if k > 0 {
                        o.push(',');
                    }
                    let _ = write!(o, "\"{}\":{c}", bits(*i, n));
                }
            }
            o.push_str("},\"warnings\":");
            list(&run.warnings, &mut o);
            o.push('}');
        }
    }
    ret(o)
}

/// Above this the report counts shots: a density matrix holds 4^n numbers.
const EXACT_REPORT_QUBITS: usize = 10;
const REPORT_SHOTS: usize = 500;
/// The report reruns the circuit on the page's only thread: wider circuits would freeze it.
const MAX_REPORT_QUBITS: usize = 14;

/// `cliq noise --json` for a CLIQ circuit with noise, or `{error}`.
#[unsafe(no_mangle)]
pub extern "C" fn noise_report(ptr: *const u8, len: usize, seed: u32, depth: u32) -> *mut u8 {
    let src = input(ptr, len);
    let on = cliq::api::Placement {
        minimize: if depth != 0 {
            cliq::api::Minimize::Depth
        } else {
            cliq::api::Minimize::Swaps
        },
        ..Default::default()
    };
    let report = cliq::api::qubits(src).and_then(|n| {
        if n > MAX_REPORT_QUBITS {
            return Err(format!(
                "The noise report here goes up to {MAX_REPORT_QUBITS} qubits and this circuit has {n}: it reruns the circuit many times, which would freeze the page. On your computer, run: cliq noise FILE"
            ));
        }
        let shots = (n > EXACT_REPORT_QUBITS).then_some(REPORT_SHOTS);
        cliq::api::noise_report(src, u64::from(seed), shots, false, &on)
    });
    match report {
        Ok((json, _)) => ret(json),
        Err(e) => {
            let mut o = String::from("{\"error\":");
            esc(&e, &mut o);
            o.push('}');
            ret(o)
        }
    }
}

/// Mitigation holds three runs of a 4^n density matrix on the page's thread.
const MAX_MITIGATE_QUBITS: usize = 9;

/// `cliq --expect OBS --mitigate HOW --json`'s `"mitigation"` value, or `{error}`. `how` is
/// 1 for readout, 2 for zne, 3 for both.
#[unsafe(no_mangle)]
pub extern "C" fn mitigate(
    ptr: *const u8,
    len: usize,
    obs_ptr: *const u8,
    obs_len: usize,
    how: u32,
    seed: u32,
    depth: u32,
) -> *mut u8 {
    let src = input(ptr, len);
    let observables = [input(obs_ptr, obs_len).to_string()];
    let method = match how {
        1 => "readout",
        2 => "zne",
        _ => "readout,zne",
    };
    let on = cliq::api::Placement {
        minimize: if depth != 0 {
            cliq::api::Minimize::Depth
        } else {
            cliq::api::Minimize::Swaps
        },
        ..Default::default()
    };
    let found = cliq::api::qubits(src).and_then(|n| {
        if n > MAX_MITIGATE_QUBITS {
            return Err(format!(
                "Mitigation here goes up to {MAX_MITIGATE_QUBITS} qubits and this circuit has {n}. On your computer, run: cliq FILE --expect OBS --mitigate readout,zne"
            ));
        }
        cliq::api::mitigate(
            src,
            &observables,
            method,
            None,
            u64::from(seed),
            false,
            &on,
        )
    });
    match found {
        Ok((json, _)) => ret(json),
        Err(e) => {
            let mut o = String::from("{\"error\":");
            esc(&e, &mut o);
            o.push('}');
            ret(o)
        }
    }
}

/// `{error, warnings}`: what the parser says (no run).
#[unsafe(no_mangle)]
pub extern "C" fn diagnose(ptr: *const u8, len: usize) -> *mut u8 {
    let (error, warnings) = cliq::api::diagnose(input(ptr, len));
    let mut o = String::from("{\"error\":");
    match error {
        Some(e) => esc(&e, &mut o),
        None => o.push_str("null"),
    }
    o.push_str(",\"warnings\":");
    list(&warnings, &mut o);
    o.push('}');
    ret(o)
}

/// The circuit as OpenQASM 3.0: `{qasm}` or `{error}`.
#[unsafe(no_mangle)]
pub extern "C" fn to_qasm(ptr: *const u8, len: usize) -> *mut u8 {
    let mut o = String::from("{");
    match cliq::api::cliq_to_qasm(input(ptr, len), true) {
        Ok((q, _)) => {
            o.push_str("\"qasm\":");
            esc(&q, &mut o);
        }
        Err(e) => {
            o.push_str("\"error\":");
            esc(&e, &mut o);
        }
    }
    o.push('}');
    ret(o)
}

/// OpenQASM 2 or 3 as a CLIQ circuit: `{cliq}` or `{error}`.
#[unsafe(no_mangle)]
pub extern "C" fn from_qasm(ptr: *const u8, len: usize) -> *mut u8 {
    let mut o = String::from("{");
    match cliq::api::qasm_to_cliq(input(ptr, len)) {
        Ok(c) => {
            o.push_str("\"cliq\":");
            esc(&c, &mut o);
        }
        Err(e) => {
            o.push_str("\"error\":");
            esc(&e, &mut o);
        }
    }
    o.push('}');
    ret(o)
}

/// Grades a guide-book exercise like `cliq check`: `{id, title, passed, message, hints}` or `{error}`.
#[unsafe(no_mangle)]
pub extern "C" fn check(ptr: *const u8, len: usize) -> *mut u8 {
    let mut o = String::from("{");
    match cliq::api::check(input(ptr, len)) {
        Ok(r) => {
            o.push_str("\"id\":");
            esc(r.id, &mut o);
            o.push_str(",\"title\":");
            esc(r.title, &mut o);
            let _ = write!(o, ",\"passed\":{},\"message\":", r.passed);
            esc(&r.message, &mut o);
            o.push_str(",\"hints\":");
            let hints: Vec<String> = r.hints.iter().map(|h| h.to_string()).collect();
            list(&hints, &mut o);
        }
        Err(e) => {
            o.push_str("\"error\":");
            esc(&e, &mut o);
        }
    }
    o.push('}');
    ret(o)
}

/// `cliq map --json` for a CLIQ circuit (`mapping_json`), or `{error}`. An empty `chip` or `map`
/// leaves that to the circuit's own `CHIP` and `MAP` lines. `depth` and `compare` are flags
/// (0 or 1): keep the depth small instead of the SWAPs, and add the comparison of the routers.
#[unsafe(no_mangle)]
pub extern "C" fn mapping(
    ptr: *const u8,
    len: usize,
    chip_ptr: *const u8,
    chip_len: usize,
    map_ptr: *const u8,
    map_len: usize,
    depth: u32,
    compare: u32,
) -> *mut u8 {
    let chip = Some(input(chip_ptr, chip_len)).filter(|s| !s.is_empty());
    let map = Some(input(map_ptr, map_len)).filter(|s| !s.is_empty());
    let options = cliq::api::MapOptions {
        minimize: if depth != 0 {
            cliq::api::Minimize::Depth
        } else {
            cliq::api::Minimize::Swaps
        },
        compare: compare != 0,
    };
    match cliq::api::mapping_with(input(ptr, len), chip, map, options) {
        Ok(m) => ret(cliq::api::mapping_json(&m)),
        Err(e) => {
            let mut o = String::from("{\"error\":");
            esc(&e, &mut o);
            o.push('}');
            ret(o)
        }
    }
}

/// How many qubits the circuit has (it is only parsed): `{qubits}` or `{error}`.
#[unsafe(no_mangle)]
pub extern "C" fn qubits(ptr: *const u8, len: usize) -> *mut u8 {
    match cliq::api::qubits(input(ptr, len)) {
        Ok(n) => ret(format!("{{\"qubits\":{n}}}")),
        Err(e) => {
            let mut o = String::from("{\"error\":");
            esc(&e, &mut o);
            o.push('}');
            ret(o)
        }
    }
}

/// The chip shapes and bundled chips: `[[name or pattern, description], ...]`.
#[unsafe(no_mangle)]
pub extern "C" fn chips() -> *mut u8 {
    let mut o = String::from("[");
    for (i, (name, about)) in cliq::api::chips().into_iter().enumerate() {
        if i > 0 {
            o.push(',');
        }
        list(&[name, about], &mut o);
    }
    o.push(']');
    ret(o)
}

/// The circuit as the click-and-drag builder shows it (`cliq::api::diagram`, ADR-071).
#[unsafe(no_mangle)]
pub extern "C" fn diagram(ptr: *const u8, len: usize) -> *mut u8 {
    ret(cliq::api::diagram(input(ptr, len)))
}

/// One edit from the builder (`cliq::api::diagram_edit`): the new text, or why not.
#[unsafe(no_mangle)]
pub extern "C" fn diagram_edit(
    ptr: *const u8,
    len: usize,
    edit_ptr: *const u8,
    edit_len: usize,
) -> *mut u8 {
    ret(cliq::api::diagram_edit(
        input(ptr, len),
        input(edit_ptr, edit_len),
    ))
}

/// The text cut to its first `steps` diagram steps (`cliq::api::diagram_prefix`).
#[unsafe(no_mangle)]
pub extern "C" fn diagram_prefix(ptr: *const u8, len: usize, steps: usize) -> *mut u8 {
    ret(cliq::api::diagram_prefix(input(ptr, len), steps))
}

/// The gates the builder offers (`cliq::api::diagram_palette`).
#[unsafe(no_mangle)]
pub extern "C" fn diagram_palette() -> *mut u8 {
    ret(cliq::api::diagram_palette())
}

#[unsafe(no_mangle)]
pub extern "C" fn version() -> *mut u8 {
    let mut o = String::new();
    esc(cliq::api::version(), &mut o);
    ret(o)
}
