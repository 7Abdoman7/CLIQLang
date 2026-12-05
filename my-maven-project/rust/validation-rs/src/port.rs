//! The Rust port of `src/main/java/CLIQ/VQE/Validation/`.

#![forbid(unsafe_code)]

/// Java `String.trim()`: strips every char <= U+0020 from both ends.
fn java_trim(s: &str) -> &str {
    s.trim_matches(|c: char| c <= ' ')
}

/// Java regex `\s`: ASCII whitespace only.
fn is_java_ws(c: char) -> bool {
    matches!(c, ' ' | '\t' | '\n' | '\u{0B}' | '\u{0C}' | '\r')
}

/// `^\s*<word>\s+` with ASCII case-insensitive `word` (Java's default flags).
fn starts_with_word(line: &str, word: &str) -> bool {
    let rest = line.trim_start_matches(is_java_ws);
    let mut chars = rest.chars();
    for w in word.chars() {
        match chars.next() {
            Some(c) if c.to_ascii_lowercase() == w => {}
            _ => return false,
        }
    }
    matches!(chars.next(), Some(c) if is_java_ws(c))
}

fn is_if(line: &str) -> bool {
    starts_with_word(line, "if")
}
fn is_while(line: &str) -> bool {
    starts_with_word(line, "while")
}
fn is_measure(line: &str) -> bool {
    starts_with_word(line, "measure")
}

/// Port of `makeVQECompatible` (`VQEValidator.java:139`).
pub fn make_vqe_compatible(circuit_lines: Vec<String>) -> Result<Vec<String>, String> {
    let mut out = Vec::with_capacity(circuit_lines.len());
    for line in circuit_lines {
        let trimmed = java_trim(&line);
        if trimmed.is_empty() || trimmed.starts_with('#') {
            out.push(line);
            continue;
        }
        if is_if(trimmed) {
            out.push(format!("# REMOVED: {line} (if not allowed in VQE)"));
        } else if is_while(trimmed) {
            out.push(format!("# REMOVED: {line} (while not allowed in VQE)"));
        } else if is_measure(trimmed) {
            out.push(format!("# REMOVED: {line} (MEASURE not allowed in VQE)"));
        } else {
            out.push(line);
        }
    }
    Ok(out)
}

/// Port of `isVQECompatibleGate` (`VQEValidator.java:180`).
pub fn is_vqe_compatible_gate(gate_name: String) -> Result<bool, String> {
    let lower = gate_name.to_lowercase();
    let gate = java_trim(&lower);
    Ok(match gate {
        "h" | "x" | "y" | "z" | "s" | "sdg" | "t" | "tdg" | "rx" | "ry" | "rz" | "ph" | "rph"
        | "cx" | "cnot" | "swap" | "cz" | "cy" | "ch" => true,
        _ => gate.contains('r') || gate.contains("ph"),
    })
}

struct Validation {
    errors: Vec<String>,
    warnings: Vec<String>,
}

#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "validateForVQE stays in Java until the lift; kept ported and tested"
    )
)]
fn check_potential_issues(line: &str, n: usize, warnings: &mut Vec<String>) {
    if line.contains('$') && !line.contains('@') {
        warnings.push(format!(
            "Line {n}: Variable references without parameters may cause issues in VQE mode. Consider using parameterized gates with '@' instead."
        ));
    }
    let lower = line.to_lowercase();
    if lower.contains("end") && lower.encode_utf16().count() < 5 {
        warnings.push(format!(
            "Line {n}: Multiple nested structures in VQE mode may cause parameter counting issues. Ensure all loops are properly closed."
        ));
    }
    if lower.contains("oracle") || lower.contains("matrix") {
        warnings.push(format!(
            "Line {n}: Advanced features like ORACLE or MATRIX operations may not be fully compatible with VQE parameter optimization."
        ));
    }
}

#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "validateForVQE stays in Java until the lift; kept ported and tested"
    )
)]
fn validate_line(line: &str, n: usize, v: &mut Validation) {
    if is_if(line) {
        v.errors.push(format!(
            "Line {n}: Conditional 'if' statements are not allowed in VQE mode. VQE requires deterministic parameter evolution."
        ));
    }
    if is_while(line) {
        v.errors.push(format!(
            "Line {n}: 'while' loops are not allowed in VQE mode. Use 'for' loops with definite iteration counts instead."
        ));
    }
    if is_measure(line) {
        v.errors.push(format!(
            "Line {n}: 'MEASURE' operations are not allowed in VQE mode. VQE optimization expects unitary operations only."
        ));
    }
    check_potential_issues(line, n, &mut v.warnings);
}

#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "validateForVQE stays in Java until the lift; kept ported and tested"
    )
)]
fn validate_lines(lines: &[&str]) -> Validation {
    let mut v = Validation {
        errors: vec![],
        warnings: vec![],
    };
    for (i, raw) in lines.iter().enumerate() {
        let line = java_trim(raw);
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        validate_line(line, i + 1, &mut v);
    }
    v
}

/// Java `String.split("\n")`: trailing empty strings are dropped.
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "validateForVQE stays in Java until the lift; kept ported and tested"
    )
)]
fn java_split_newline(s: &str) -> Vec<&str> {
    let mut parts: Vec<&str> = s.split('\n').collect();
    while parts.len() > 1 && parts.last() == Some(&"") {
        parts.pop();
    }
    if parts.len() == 1 && parts[0].is_empty() && !s.is_empty() {
        parts.clear();
    }
    parts
}

#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "validateForVQE stays in Java until the lift; kept ported and tested"
    )
)]
fn validate_circuit(circuit: &str) -> Validation {
    if java_trim(circuit).is_empty() {
        return Validation {
            errors: vec![],
            warnings: vec![],
        };
    }
    validate_lines(&java_split_newline(circuit))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn removes_disallowed() {
        let out = make_vqe_compatible(vec![
            "if x:".into(),
            "  WHILE y".into(),
            "H [0]".into(),
            "# c".into(),
        ])
        .unwrap();
        assert_eq!(out[0], "# REMOVED: if x: (if not allowed in VQE)");
        assert_eq!(out[1], "# REMOVED:   WHILE y (while not allowed in VQE)");
        assert_eq!(out[2], "H [0]");
        assert_eq!(out[3], "# c");
    }

    #[test]
    fn if_needs_whitespace_after() {
        let out = make_vqe_compatible(vec!["iffy".into(), "if".into(), "IF\tx".into()]).unwrap();
        assert_eq!(out[0], "iffy");
        assert_eq!(out[1], "if");
        assert!(out[2].starts_with("# REMOVED"));
    }

    #[test]
    fn gates() {
        assert!(is_vqe_compatible_gate(" CNOT ".into()).unwrap());
        assert!(is_vqe_compatible_gate("custom_r".into()).unwrap());
        assert!(!is_vqe_compatible_gate("zzz".into()).unwrap());
    }

    #[test]
    fn validates_circuits() {
        let v = validate_circuit("Rx(@) [0]\nif c:\n  H [0]\nend");
        assert_eq!(v.errors.len(), 1);
        assert!(v.errors[0].starts_with("Line 2: Conditional 'if'"));
        assert!(validate_circuit("  ").errors.is_empty());
        let w = validate_circuit("H $x\nORACLE o\n");
        assert_eq!(w.warnings.len(), 2);
        assert_eq!(java_split_newline("a\n\n"), vec!["a"]);
    }
}
