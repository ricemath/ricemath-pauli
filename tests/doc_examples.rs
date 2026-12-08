//! Runnable README and guide examples, local links and the crate-root function index.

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
        "## Install",
        "## Example",
        "## What you can calculate",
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
        include_str!("../docs/guide/synthesize-clifford-circuits.md"),
        include_str!("../docs/guide/sample-uniform-random-clifford-tableaux.md"),
    ];
    for page in pages {
        let mut count = 0;
        for block in page.split("```rust\n").skip(1) {
            let body = block.split("```").next().unwrap_or_default();
            let mut indented = String::new();
            for line in body.lines() {
                indented.push_str("    ");
                indented.push_str(line);
                indented.push('\n');
            }
            assert!(
                source.contains(&indented),
                "guide example differs from its test"
            );
            count += 1;
        }
        assert_eq!(count, 1);
    }
}

#[test]
fn multiply_pauli_strings_block_1() {
    // Given valid inputs, when running the guide example, then its asserted results hold.
    use ricemath_pauli::{
        Pauli, Phase, commutes, product, support, symplectic_inner_product, weight,
    };
    // One qubit; one u64 word per x and z slice. Operators are dimensionless.
    let x = Pauli::new(1, Phase::ONE, [1u64], [0u64]).unwrap();
    let z = Pauli::new(1, Phase::ONE, [0u64], [1u64]).unwrap();
    let mut out = Pauli::identity(1, [0u64], [0u64]).unwrap();
    product(&x, &z, &mut out).unwrap();
    assert_eq!(out.to_string(), "-iY");
    assert_eq!(commutes(&x, &z), Ok(false));
    assert_eq!(symplectic_inner_product(&x, &z), Ok(1));
    assert_eq!(weight(&out), 1);
    assert_eq!(support(&out).collect::<Vec<_>>(), vec![0]);
    println!("X Z = {out}; weight = {} qubit", weight(&out));
}

#[test]
fn parse_pauli_strings_and_clifford_tableaux_block_1() {
    // Given valid inputs, when running the guide example, then its asserted results hold.
    use ricemath_pauli::{parse_pauli, parse_tableau, write_pauli, write_tableau};
    // Four Pauli qubits need one word in each bit vector.
    let (mut x, mut z) = ([0u64; 1], [0u64; 1]);
    let p = parse_pauli("iXYZI", &mut x, &mut z).unwrap();
    let mut text = String::new();
    write_pauli(&p, &mut text).unwrap();
    assert_eq!(text, "+iXYZI");
    println!("Pauli: {text}");
    // One tableau qubit needs four bit words and one sign word.
    let (mut bits, mut signs) = ([0u64; 4], [0u64; 1]);
    let h = parse_tableau("Z,X", &mut bits, &mut signs).unwrap();
    let mut text = String::new();
    write_tableau(&h, &mut text).unwrap();
    assert_eq!(text, "+Z,+X");
    println!("Hadamard tableau: {text}");
}

#[test]
fn apply_clifford_gates_and_circuits_block_1() {
    // Given valid inputs, when running the guide example, then its asserted results hold.
    use ricemath_pauli::{Error, Gate, Tableau, apply_circuit, apply_gate};
    // Two qubits: eight u64 bit words and one sign word.
    let mut t = Tableau::identity(2, vec![0u64; 8], vec![0u64; 1]).unwrap();
    apply_gate(&mut t, Gate::H(0)).unwrap();
    apply_circuit(&mut t, &[Gate::Cx(0, 1)]).unwrap();
    assert_eq!(t.to_string(), "+ZI,+IX,+XX,+ZZ");
    println!("H(0), CNOT(0, 1): {t}");
    // Even a later invalid gate prevents the whole list from changing t.
    let before = t.to_string();
    assert!(matches!(
        apply_circuit(&mut t, &[Gate::S(0), Gate::Cx(0, 0)]),
        Err(Error::InvalidInput { .. })
    ));
    assert_eq!(t.to_string(), before);
}

#[test]
fn conjugate_pauli_strings_and_compose_clifford_tableaux_block_1() {
    // Given valid inputs, when running the guide example, then its asserted results hold.
    use ricemath_pauli::{Gate, Pauli, Phase, Tableau, apply_gate, compose, conjugate, inverse};
    // One qubit: four bit words and one sign word per tableau.
    let mut h = Tableau::identity(1, vec![0u64; 4], vec![0u64; 1]).unwrap();
    let mut s = Tableau::identity(1, vec![0u64; 4], vec![0u64; 1]).unwrap();
    apply_gate(&mut h, Gate::H(0)).unwrap();
    apply_gate(&mut s, Gate::S(0)).unwrap();
    let y = Pauli::new(1, Phase::ONE, [1u64], [1u64]).unwrap();
    let mut out = Pauli::identity(1, [0u64], [0u64]).unwrap();
    conjugate(&h, &y, &mut out).unwrap();
    assert_eq!(out.to_string(), "-Y");
    println!("H Y H adjoint = {out}");
    let mut combined = Tableau::identity(1, vec![0u64; 4], vec![0u64; 1]).unwrap();
    compose(&h, &s, &mut combined).unwrap();
    assert_eq!(combined.to_string(), "+Z,+Y");
    println!("H then S: {combined}");
    let mut undo = Tableau::identity(1, vec![0u64; 4], vec![0u64; 1]).unwrap();
    inverse(&combined, &mut undo).unwrap();
    let mut identity = Tableau::identity(1, vec![0u64; 4], vec![0u64; 1]).unwrap();
    compose(&combined, &undo, &mut identity).unwrap();
    assert_eq!(identity.to_string(), "+X,+Z");
    println!("Circuit then inverse: {identity}");
}

#[test]
fn readme_and_guide_links_resolve() {
    // Given documentation links, when resolving each relative target, then it exists locally.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut pages = vec![root.join("README.md")];
    for entry in std::fs::read_dir(root.join("docs/guide")).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|extension| extension == "md") {
            pages.push(path);
        }
    }
    for page in pages {
        let text = std::fs::read_to_string(&page).unwrap();
        for link in text.split("](").skip(1) {
            let target = link.split(')').next().unwrap();
            let path = page.parent().unwrap().join(target);
            assert!(path.exists(), "{}: missing {target}", page.display());
        }
    }
}

#[test]
fn guide_index_covers_readme_tasks_and_questions() {
    // Given README task groups, when opening the index, then each has a page and question map.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let index = std::fs::read_to_string(root.join("docs/guide/index.md")).unwrap();
    let readme = include_str!("../README.md");
    let tasks = readme
        .split("## What you can calculate")
        .nth(1)
        .unwrap()
        .split("## Find a function")
        .next()
        .unwrap();
    for task in tasks.lines().filter(|line| line.starts_with("- [")) {
        let target = task
            .split_once("](docs/guide/")
            .unwrap()
            .1
            .split(')')
            .next()
            .unwrap();
        assert!(
            index.contains(&format!("]({target})")),
            "unindexed {target}"
        );
        assert!(root.join("docs/guide").join(target).is_file());
    }
    assert!(index.contains("## Which function do I need?"));
    for question in ["CNOT", "commute", "inverse", "gate list", "random", "text"] {
        assert!(
            index.contains(question),
            "missing question or synonym: {question}"
        );
    }
}

#[test]
fn synthesize_clifford_circuits_block_1() {
    // Given guide inputs, when running the example, then results and error behavior hold.
    use ricemath_pauli::{
        Error, Gate, Tableau, apply_circuit, apply_gate, synthesis_bound, synthesize,
    };
    // One qubit: four bit words and one sign word per tableau.
    let mut target = Tableau::identity(1, vec![0u64; 4], vec![0u64; 1]).unwrap();
    apply_gate(&mut target, Gate::H(0)).unwrap();
    let mut work = Tableau::identity(1, vec![0u64; 4], vec![0u64; 1]).unwrap();
    // The buffer must fit the bound even when the answer needs fewer gates.
    assert!(matches!(
        synthesize(&target, &mut work, &mut []),
        Err(Error::BufferTooSmall { .. })
    ));
    let mut gates = vec![Gate::X(0); synthesis_bound(target.n()).unwrap()];
    let count = synthesize(&target, &mut work, &mut gates).unwrap();
    assert!(count <= gates.len());
    assert_eq!(work.to_string(), "+X,+Z");
    let mut rebuilt = Tableau::identity(1, vec![0u64; 4], vec![0u64; 1]).unwrap();
    apply_circuit(&mut rebuilt, &gates[..count]).unwrap();
    assert_eq!(rebuilt.bits(), target.bits());
    assert_eq!(rebuilt.signs(), target.signs());
    println!("Rebuilt: {rebuilt}");
}

#[test]
fn sample_uniform_random_clifford_tableaux_block_1() {
    // Given guide inputs, when running the example, then results and error behavior hold.
    use ricemath_pauli::{Error, Gate, Tableau, apply_gate, random_clifford};
    // One qubit: four bit words and one sign word.
    let mut out = Tableau::identity(1, vec![0u64; 4], vec![0u64; 1]).unwrap();
    // This scripted stream demonstrates the callback, not uniform randomness.
    // For sampling, replace it with your independent uniform u64 word source.
    let mut words = [1u64, 0, 0, 1, 0].into_iter();
    random_clifford(&mut out, &mut || words.next().unwrap()).unwrap();
    assert_eq!(out.to_string(), "+X,+Z");
    println!("Scripted stream: {out}");
    apply_gate(&mut out, Gate::H(0)).unwrap();
    // A constant zero source cannot produce an allowed nonzero row.
    assert!(matches!(
        random_clifford(&mut out, &mut || 0),
        Err(Error::InvalidInput { name: "rng", .. })
    ));
    assert_eq!(out.to_string(), "+X,+Z");
}
