//! Runnable README examples and coverage of the crate-root function index.

#[test]
fn readme_quick_start_block_1() -> Result<(), ricemath_pauli::Error> {
    use ricemath_pauli::{Pauli, Phase, commutes, product};
    let a = Pauli::new(3, Phase::ONE, [0b011u64], [0b110u64])?;
    let b = Pauli::new(3, Phase::ONE, [0u64], [0b011u64])?;
    assert_eq!(commutes(&a, &b), Ok(true));
    let mut out = Pauli::identity(3, [0u64], [0u64])?;
    product(&a, &b, &mut out)?;
    assert_eq!(out.phase(), Phase::ONE);
    assert_eq!(out.x(), &[0b011]);
    assert_eq!(out.z(), &[0b101]);
    Ok::<(), ricemath_pauli::Error>(())
}

#[test]
fn readme_indexes_every_root_function() {
    // Given root re-exports, when reading the index, then each free function has a row.
    let readme = include_str!("../README.md");
    for export in include_str!("../src/lib.rs").split("\npub use ").skip(1) {
        let statement = export.split(';').next().unwrap_or_default();
        let names = statement.rsplit_once("::{").map_or("", |(_, names)| names);
        for name in names.trim_end_matches('}').split(',').map(str::trim) {
            if name.starts_with(char::is_lowercase) {
                assert!(readme.contains(&format!("| `{name}` |")), "missing {name}");
            }
        }
    }
}

#[test]
fn readme_rust_blocks_match_runnable_examples() {
    // Given README Rust blocks, when copying their bodies, then every body matches a test.
    let source = include_str!("doc_examples.rs");
    let mut count = 0;
    for block in include_str!("../README.md").split("```rust\n").skip(1) {
        let body = block.split("```").next().unwrap_or_default();
        let mut indented = String::new();
        for line in body.lines() {
            indented.push_str("    ");
            indented.push_str(line);
            indented.push('\n');
        }
        assert!(source.contains(&indented));
        count += 1;
    }
    assert_eq!(count, 1);
}

#[test]
fn readme_has_ordered_task_sections() {
    // Given a landing-page reader, when scanning headings, then tasks precede reference material.
    let readme = include_str!("../README.md");
    let mut remaining = readme;
    for heading in [
        "# ricemath-pauli",
        "## What you can compute",
        "## Install and multiply Pauli strings",
        "## Find a function",
        "## Handle errors and choose storage",
        "## Check accuracy and validation",
        "## Citations and licence",
    ] {
        let found = remaining.split_once(heading);
        assert!(
            found.is_some(),
            "missing or out-of-order heading: {heading}"
        );
        if let Some((_, tail)) = found {
            remaining = tail;
        }
    }
}

#[test]
fn guide_rust_blocks_match_runnable_examples() {
    // Given the guide pages, when extracting Rust blocks, then each body is a runnable test.
    let source = include_str!("doc_examples.rs");
    let pages = [
        include_str!("../docs/guide/multiply-pauli-strings.md"),
        include_str!("../docs/guide/parse-pauli-strings-and-clifford-tableaux.md"),
        include_str!("../docs/guide/apply-clifford-gates-and-circuits.md"),
        include_str!("../docs/guide/conjugate-pauli-strings-and-compose-clifford-tableaux.md"),
    ];
    for page in pages {
        let mut count = 0;
        for block in page.split("```rust\n").skip(1) {
            let body = block.split("```").next().unwrap_or_default();
            let indented: String = body.lines().map(|line| format!("    {line}\n")).collect();
            assert!(source.contains(&indented), "guide example differs from its test");
            count += 1;
        }
        assert_eq!(count, 1);
    }
}
