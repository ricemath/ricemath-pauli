//! The last language gaps are bindings under existing names or documented ABI limits.

use std::{fs, path::Path, process::Command};

#[test]
fn last_four_language_gap_lists_are_empty_and_reasons_are_checked() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("tools/check_language_functions.py").is_file() {
        assert!(!root.join(".git").exists());
        return;
    }
    // Given the four completed languages, when checked, then no gap file remains.
    for language in ["excel-xll", "go", "perl", "r"] {
        assert!(
            !root
                .join(format!("tools/language_gaps/{language}.txt"))
                .exists(),
            "{language} still has gaps"
        );
    }
    // Given aliases and ABI limits, when parity runs, then every reason is valid and necessary.
    let checked = Command::new("python3")
        .args(["-I", "tools/check_language_functions.py"])
        .current_dir(root)
        .output()
        .unwrap();
    assert!(
        checked.status.success(),
        "{}",
        String::from_utf8_lossy(&checked.stderr)
    );
    let coverage = fs::read_to_string(root.join("docs/language-coverage.md")).unwrap();
    for (language, function) in [
        ("excel-xll", "random_clifford"),
        ("excel-xll", "random_pauli"),
        ("excel-xll", "random_pauli_nonidentity"),
        ("go", "state_apply_circuit"),
        ("go", "state_apply_gate"),
        ("perl", "set_letter"),
        ("perl", "state_apply_circuit"),
        ("perl", "state_apply_gate"),
        ("perl", "tableau_identity"),
        ("perl", "tableau_row"),
        ("r", "state_apply_circuit"),
        ("r", "state_apply_gate"),
        ("r", "zero_state"),
    ] {
        assert!(coverage.contains(&format!("| {language} | {function} |")));
    }
}
