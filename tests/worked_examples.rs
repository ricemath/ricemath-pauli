//! Runnable Rust examples for the worked examples page.

#[test]
fn worked_examples_page_matches_rust_outputs_and_python_pairs() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("docs/pages").is_dir() {
        println!("pages folder not in the packaged crate; page check skipped");
        return;
    }
    let page = std::fs::read_to_string(root.join("docs/pages/examples.md"))
        .expect("docs/pages/examples.md is missing");
    let source = std::fs::read_to_string(root.join("tests/worked_examples.rs"))
        .expect("tests/worked_examples.rs is missing");
    let cases = [
        (
            "Multiply two three-qubit checks",
            "+XYZ times +ZZI is +YXZ\n",
            "+YXZ\n",
        ),
        (
            "Check a two-qubit circuit",
            "H(0), CNOT(0, 1): +ZI,+IX,+XX,+ZZ\n",
            "+ZI,+IX,+XX,+ZZ\n",
        ),
        (
            "Find qubits touched by a string",
            "qubit 0\nqubit 1\nqubit 2\n",
            "(0, 1, 2)\n",
        ),
    ];
    for (heading, rust_output, python_output) in cases {
        let section = page
            .split(&format!("## {heading}\n"))
            .nth(1)
            .unwrap_or_else(|| panic!("missing example: {heading}"));
        let rust = section
            .split_once("```rust\n")
            .unwrap()
            .1
            .split_once("```\n")
            .unwrap()
            .0;
        let mut indented = String::new();
        for line in rust.lines() {
            indented.push_str("    ");
            indented.push_str(line);
            indented.push('\n');
        }
        assert!(
            source.contains(indented.trim_end()),
            "Rust example differs: {heading}"
        );
        let python = section.split_once("```python\n").unwrap().1;
        let python = python.split_once("```\n").unwrap().0;
        assert!(python.contains("import pyrmathpauli as rp"));
        let printed = section
            .split_once("```text\n")
            .unwrap()
            .1
            .split_once("```\n")
            .unwrap()
            .0;
        assert!(
            printed.contains(rust_output),
            "wrong Rust result: {heading}"
        );
        assert!(
            printed.contains(python_output),
            "wrong Python result: {heading}"
        );
    }
}

#[test]
fn multiply_two_three_qubit_checks_block_1() {
    use ricemath_pauli::{Pauli, Phase, product};
    let a = Pauli::new(3, Phase::ONE, [0b011u64], [0b110u64]).unwrap();
    let b = Pauli::new(3, Phase::ONE, [0u64], [0b011u64]).unwrap();
    let mut out = Pauli::identity(3, [0u64], [0u64]).unwrap();
    product(&a, &b, &mut out).unwrap();
    assert_eq!(out.to_string(), "+YXZ");
    println!("{a} times {b} is {out}");
}

#[test]
fn check_two_qubit_circuit_block_1() {
    use ricemath_pauli::{Gate, Tableau, apply_circuit, apply_gate};
    let mut t = Tableau::identity(2, vec![0u64; 8], vec![0u64; 1]).unwrap();
    apply_gate(&mut t, Gate::H(0)).unwrap();
    apply_circuit(&mut t, &[Gate::Cx(0, 1)]).unwrap();
    assert_eq!(t.to_string(), "+ZI,+IX,+XX,+ZZ");
    println!("H(0), CNOT(0, 1): {t}");
}

#[test]
fn find_qubits_touched_by_a_string_block_1() {
    use ricemath_pauli::{Pauli, Phase, support};
    let p = Pauli::new(4, Phase::ONE, [0b0011u64], [0b0110u64]).unwrap();
    assert_eq!(support(&p).collect::<Vec<_>>(), vec![0, 1, 2]);
    for q in support(&p) {
        println!("qubit {q}");
    }
}
