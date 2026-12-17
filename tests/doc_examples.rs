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
                assert!(
                    readme.contains(&format!("- [`{name}`](#{name}): returns ")),
                    "missing {name}"
                );
                assert!(
                    readme.contains(&format!("\n### `{name}`\n")),
                    "no section {name}"
                );
            }
        }
    }
}

#[test]
fn readme_examples_run_and_print_the_block_after_them() {
    // Given the README examples, when each runs, then it prints the text block after it.
    let readme = include_str!("../README.md");
    let source = include_str!("doc_examples.rs");
    let mut rest = readme;
    let mut count = 0;
    let mut actual = Vec::new();
    let mut wrong = false;
    while let Some((_, tail)) = rest.split_once("```rust\n") {
        let (body, after) = tail.split_once("```\n").unwrap_or_default();
        let mut indented = String::new();
        for line in body.lines() {
            if !line.is_empty() {
                indented.push_str("        ");
            }
            indented.push_str(line);
            indented.push('\n');
        }
        assert!(
            source.contains(&indented),
            "example {count} differs from its tested copy"
        );
        let (_, text) = after.split_once("```text\n").unwrap_or_default();
        let shown = text.split_once("```").map_or("", |(shown, _)| shown);
        let printed = readme_examples::run(count).unwrap_or_default();
        wrong |= printed != shown;
        actual.push(printed);
        rest = after;
        count += 1;
    }
    assert_eq!(count, readme_examples::COUNT);
    assert!(!wrong, "printed texts: {actual:?}");
}

#[test]
fn readme_function_sections_have_every_part() {
    // Given the README, when reading its function sections, then each has all parts and one example.
    let readme = include_str!("../README.md");
    let mut found = 0;
    for section in readme.split("\n### `").skip(1) {
        let name = section.split('`').next().unwrap_or_default();
        let section = section.split("\n## ").next().unwrap_or_default();
        if !section.contains("**In plain words:**") {
            continue;
        }
        found += 1;
        assert_eq!(
            section.matches("```rust\n").count(),
            1,
            "{name}: one example"
        );
        assert!(section.contains("```text\n"), "{name}: no printed result");
        for label in [
            "**Call:**",
            "**Inputs:**",
            "**Result:**",
            "**Errors:**",
            "**Example:**",
            "**Method:**",
        ] {
            assert!(section.contains(label), "{name}: no {label}");
        }
    }
    assert_eq!(found, readme_examples::COUNT - 2);
}

#[test]
fn readme_has_ordered_task_sections() {
    // Given a landing-page reader, when scanning headings, then tasks precede reference material.
    let readme = include_str!("../README.md");
    let mut remaining = readme;
    for heading in [
        "# ricemath-pauli",
        "**Languages:**",
        "\n## Install\n",
        "\n## Quick start\n",
        "\n## Functions\n",
        "\n## Errors\n",
        "\n## Number types\n",
        "\n## Accuracy\n",
        "\n## Sources\n",
        "\n## Release notes\n",
        "\n## Help\n",
        "<!-- user-page -->",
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
            if target.starts_with("https://") || target.starts_with('#') {
                continue;
            }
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
        .split("\n## Functions\n")
        .nth(1)
        .unwrap()
        .split("The [guide index]")
        .next()
        .unwrap();
    for task in tasks.lines().filter(|line| line.starts_with("- [")) {
        let target = task
            .split_once("/blob/main/docs/guide/")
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

// Generated from README.md by the page row; each body below is a copy of one README example.
mod readme_examples {
    use core::cell::RefCell;
    use ricemath_pauli::Error;

    thread_local! {
        static OUT: RefCell<String> = const { RefCell::new(String::new()) };
    }

    // Each example prints with `println!`. This macro keeps the text, so a test can compare it.
    macro_rules! println {
        ($($arg:tt)*) => {{
            let text = format!($($arg)*);
            OUT.with(|out| {
                let mut out = out.borrow_mut();
                out.push_str(&text);
                out.push('\n');
            })
        }};
    }

    fn example_0() -> Result<(), Error> {
        use ricemath_pauli::{Error, Pauli, Phase, product};

        fn main() -> Result<(), Error> {
            // Qubit 0 is the lowest bit. `a` is XYZ and `b` is ZZI.
            let a = Pauli::new(3, Phase::ONE, [0b011u64], [0b110u64])?;
            let b = Pauli::new(3, Phase::ONE, [0u64], [0b011u64])?;
            let mut out = Pauli::identity(3, [0u64], [0u64])?;
            product(&a, &b, &mut out)?;
            println!("{a} times {b} is {out}");
            Ok(())
        }
        main()
    }

    fn example_1() {
        use ricemath_pauli::{Error, Pauli, Phase};

        fn main() {
            // Bit 3 is set, but the string has only 3 qubits. This is an error.
            match Pauli::new(3, Phase::ONE, [0b1000u64], [0u64]) {
                Ok(p) => println!("made {p}"),
                Err(Error::InvalidInput { name, reason }) => {
                    println!("invalid input {name}: {reason}");
                }
                Err(other) => println!("other error: {other}"),
            }
        }
        main();
    }

    fn example_2() {
        use ricemath_pauli::words;
        println!("{} {} {}", words(1), words(64), words(65));
    }

    fn example_3() -> Result<(), Error> {
        use ricemath_pauli::tableau_bits_len;
        println!("{}", tableau_bits_len(3)?);
        Ok(())
    }

    fn example_4() -> Result<(), Error> {
        use ricemath_pauli::tableau_signs_len;
        println!("{}", tableau_signs_len(3)?);
        Ok(())
    }

    fn example_5() -> Result<(), Error> {
        use ricemath_pauli::{Tableau, is_symplectic};
        let mut bits = [0u64; 8];
        let mut signs = [0u64; 1];
        let t = Tableau::identity(2, &mut bits[..], &mut signs[..])?;
        println!("{}", is_symplectic(2, t.bits())?);
        println!("{}", is_symplectic(2, &[1u64; 8])?);
        Ok(())
    }

    fn example_6() -> Result<(), Error> {
        use ricemath_pauli::{Pauli, Phase};
        let p = Pauli::new(3, Phase::ONE, [0b011u64], [0b110u64])?;
        println!("{p}");
        Ok(())
    }

    fn example_7() -> Result<(), Error> {
        use ricemath_pauli::{Pauli, weight};
        let p = Pauli::identity(3, [0u64], [0u64])?;
        println!("{p} {}", weight(&p));
        Ok(())
    }

    fn example_8() -> Result<(), Error> {
        use ricemath_pauli::{Pauli, Phase, weight};
        let p = Pauli::new(4, Phase::ONE, [0b0011u64], [0b0110u64])?;
        println!("{p} has weight {}", weight(&p));
        Ok(())
    }

    fn example_9() -> Result<(), Error> {
        use ricemath_pauli::{Pauli, Phase, support};
        let p = Pauli::new(4, Phase::ONE, [0b0011u64], [0b0110u64])?;
        for q in support(&p) {
            println!("qubit {q}");
        }
        Ok(())
    }

    fn example_10() -> Result<(), Error> {
        use ricemath_pauli::{Pauli, Phase, product};
        let a = Pauli::new(3, Phase::ONE, [0b011u64], [0b110u64])?;
        let b = Pauli::new(3, Phase::ONE, [0u64], [0b011u64])?;
        let mut out = Pauli::identity(3, [0u64], [0u64])?;
        product(&a, &b, &mut out)?;
        println!("{out}");
        Ok(())
    }

    fn example_11() -> Result<(), Error> {
        use ricemath_pauli::{Pauli, Phase, commutes};
        let a = Pauli::new(3, Phase::ONE, [0b011u64], [0b110u64])?;
        let b = Pauli::new(3, Phase::ONE, [0u64], [0b011u64])?;
        println!("{}", commutes(&a, &b)?);
        Ok(())
    }

    fn example_12() -> Result<(), Error> {
        use ricemath_pauli::{Pauli, Phase, symplectic_inner_product};
        let a = Pauli::new(3, Phase::ONE, [0b011u64], [0b110u64])?;
        let b = Pauli::new(3, Phase::ONE, [0u64], [0b011u64])?;
        println!("{}", symplectic_inner_product(&a, &b)?);
        Ok(())
    }

    fn example_13() -> Result<(), Error> {
        use ricemath_pauli::parse_pauli;
        let (mut x, mut z) = ([0u64], [0u64]);
        let p = parse_pauli("-XZI", &mut x, &mut z)?;
        println!("{p}");
        Ok(())
    }

    fn example_14() -> Result<(), Error> {
        use ricemath_pauli::{Pauli, Phase, write_pauli};
        let p = Pauli::new(4, Phase::I, [0b0111u64], [0b0110u64])?;
        let mut text = String::new();
        write_pauli(&p, &mut text).expect("a String takes all text");
        println!("{text}");
        Ok(())
    }

    fn example_15() -> Result<(), Error> {
        use ricemath_pauli::parse_tableau;
        let (mut bits, mut signs) = ([0u64; 4], [0u64; 1]);
        let t = parse_tableau("+Z,+X", &mut bits, &mut signs)?;
        println!("{} qubit, row 0 is {}", t.n(), t.row(0)?);
        Ok(())
    }

    fn example_16() -> Result<(), Error> {
        use ricemath_pauli::{Tableau, apply_h, write_tableau};
        let mut bits = [0u64; 4];
        let mut signs = [0u64; 1];
        let mut t = Tableau::identity(1, &mut bits[..], &mut signs[..])?;
        apply_h(&mut t, 0)?;
        let mut text = String::new();
        write_tableau(&t, &mut text).expect("a String takes all text");
        println!("{text}");
        Ok(())
    }

    fn example_17() -> Result<(), Error> {
        use ricemath_pauli::{Tableau, apply_h};
        let mut bits = [0u64; 8];
        let mut signs = [0u64; 1];
        let mut t = Tableau::identity(2, &mut bits[..], &mut signs[..])?;
        apply_h(&mut t, 0)?;
        println!("{t}");
        Ok(())
    }

    fn example_18() -> Result<(), Error> {
        use ricemath_pauli::{Tableau, apply_s};
        let mut bits = [0u64; 8];
        let mut signs = [0u64; 1];
        let mut t = Tableau::identity(2, &mut bits[..], &mut signs[..])?;
        apply_s(&mut t, 0)?;
        println!("{t}");
        Ok(())
    }

    fn example_19() -> Result<(), Error> {
        use ricemath_pauli::{Tableau, apply_s_dag};
        let mut bits = [0u64; 8];
        let mut signs = [0u64; 1];
        let mut t = Tableau::identity(2, &mut bits[..], &mut signs[..])?;
        apply_s_dag(&mut t, 0)?;
        println!("{t}");
        Ok(())
    }

    fn example_20() -> Result<(), Error> {
        use ricemath_pauli::{Tableau, apply_x};
        let mut bits = [0u64; 8];
        let mut signs = [0u64; 1];
        let mut t = Tableau::identity(2, &mut bits[..], &mut signs[..])?;
        apply_x(&mut t, 0)?;
        println!("{t}");
        Ok(())
    }

    fn example_21() -> Result<(), Error> {
        use ricemath_pauli::{Tableau, apply_y};
        let mut bits = [0u64; 8];
        let mut signs = [0u64; 1];
        let mut t = Tableau::identity(2, &mut bits[..], &mut signs[..])?;
        apply_y(&mut t, 0)?;
        println!("{t}");
        Ok(())
    }

    fn example_22() -> Result<(), Error> {
        use ricemath_pauli::{Tableau, apply_z};
        let mut bits = [0u64; 8];
        let mut signs = [0u64; 1];
        let mut t = Tableau::identity(2, &mut bits[..], &mut signs[..])?;
        apply_z(&mut t, 0)?;
        println!("{t}");
        Ok(())
    }

    fn example_23() -> Result<(), Error> {
        use ricemath_pauli::{Tableau, apply_cx};
        let mut bits = [0u64; 8];
        let mut signs = [0u64; 1];
        let mut t = Tableau::identity(2, &mut bits[..], &mut signs[..])?;
        apply_cx(&mut t, 0, 1)?;
        println!("{t}");
        Ok(())
    }

    fn example_24() -> Result<(), Error> {
        use ricemath_pauli::{Tableau, apply_cz};
        let mut bits = [0u64; 8];
        let mut signs = [0u64; 1];
        let mut t = Tableau::identity(2, &mut bits[..], &mut signs[..])?;
        apply_cz(&mut t, 0, 1)?;
        println!("{t}");
        Ok(())
    }

    fn example_25() -> Result<(), Error> {
        use ricemath_pauli::{Tableau, apply_swap};
        let mut bits = [0u64; 8];
        let mut signs = [0u64; 1];
        let mut t = Tableau::identity(2, &mut bits[..], &mut signs[..])?;
        apply_swap(&mut t, 0, 1)?;
        println!("{t}");
        Ok(())
    }

    fn example_26() -> Result<(), Error> {
        use ricemath_pauli::{Gate, Tableau, apply_gate};
        let mut bits = [0u64; 8];
        let mut signs = [0u64; 1];
        let mut t = Tableau::identity(2, &mut bits[..], &mut signs[..])?;
        apply_gate(&mut t, Gate::Cx(0, 1))?;
        println!("{t}");
        Ok(())
    }

    fn example_27() -> Result<(), Error> {
        use ricemath_pauli::{Gate, Tableau, apply_circuit};
        let mut bits = [0u64; 8];
        let mut signs = [0u64; 1];
        let mut t = Tableau::identity(2, &mut bits[..], &mut signs[..])?;
        apply_circuit(&mut t, &[Gate::H(0), Gate::Cx(0, 1)])?;
        println!("{t}");
        Ok(())
    }

    #[rustfmt::skip]
    fn example_28() -> Result<(), Error> {
        use ricemath_pauli::{
            Gate,
            Pauli,
            Phase,
            Tableau,
            apply_circuit,
            conjugate,
        };
        let mut bits = [0u64; 8];
        let mut signs = [0u64; 1];
        let mut t = Tableau::identity(2, &mut bits[..], &mut signs[..])?;
        apply_circuit(&mut t, &[Gate::H(0), Gate::Cx(0, 1)])?;
        let p = Pauli::new(2, Phase::ONE, [1u64], [0u64])?;
        let mut out = Pauli::identity(2, [0u64], [0u64])?;
        conjugate(&t, &p, &mut out)?;
        println!("{p} becomes {out}");
        Ok(())
    }

    fn example_29() -> Result<(), Error> {
        use ricemath_pauli::{Tableau, apply_h, apply_s, compose};
        let (mut b1, mut s1) = ([0u64; 4], [0u64; 1]);
        let (mut b2, mut s2) = ([0u64; 4], [0u64; 1]);
        let (mut b3, mut s3) = ([0u64; 4], [0u64; 1]);
        let mut first = Tableau::identity(1, &mut b1[..], &mut s1[..])?;
        let mut second = Tableau::identity(1, &mut b2[..], &mut s2[..])?;
        let mut out = Tableau::identity(1, &mut b3[..], &mut s3[..])?;
        apply_h(&mut first, 0)?;
        apply_s(&mut second, 0)?;
        compose(&first, &second, &mut out)?;
        println!("{out}");
        Ok(())
    }

    fn example_30() -> Result<(), Error> {
        use ricemath_pauli::{Tableau, apply_s, inverse};
        let (mut b1, mut s1) = ([0u64; 4], [0u64; 1]);
        let (mut b2, mut s2) = ([0u64; 4], [0u64; 1]);
        let mut t = Tableau::identity(1, &mut b1[..], &mut s1[..])?;
        let mut out = Tableau::identity(1, &mut b2[..], &mut s2[..])?;
        apply_s(&mut t, 0)?;
        inverse(&t, &mut out)?;
        println!("{out}");
        Ok(())
    }

    fn example_31() -> Result<(), Error> {
        use ricemath_pauli::synthesis_bound;
        println!("{}", synthesis_bound(2)?);
        Ok(())
    }

    #[rustfmt::skip]
    fn example_32() -> Result<(), Error> {
        use ricemath_pauli::{
            Gate,
            Tableau,
            apply_circuit,
            synthesis_bound,
            synthesize,
        };
        let mut bits = [0u64; 8];
        let mut signs = [0u64; 1];
        let mut t = Tableau::identity(2, &mut bits[..], &mut signs[..])?;
        apply_circuit(&mut t, &[Gate::H(0), Gate::Cx(0, 1)])?;
        let (mut wb, mut ws) = ([0u64; 8], [0u64; 1]);
        let mut work = Tableau::identity(2, &mut wb[..], &mut ws[..])?;
        let mut gates = [Gate::H(0); 17];
        assert_eq!(gates.len(), synthesis_bound(2)?);
        let m = synthesize(&t, &mut work, &mut gates)?;
        println!("{:?}", &gates[..m]);
        Ok(())
    }

    fn example_33() -> Result<(), Error> {
        use ricemath_pauli::{Tableau, random_clifford};
        let mut state = 0x9E37_79B9_7F4A_7C15u64;
        let mut rng = || {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            state
        };
        let (mut bits, mut signs) = ([0u64; 8], [0u64; 1]);
        let mut t = Tableau::identity(2, &mut bits[..], &mut signs[..])?;
        random_clifford(&mut t, &mut rng)?;
        println!("{t}");
        Ok(())
    }

    pub(crate) const COUNT: usize = 34;

    /// Runs example `i` and returns the text that it printed.
    pub(crate) fn run(i: usize) -> Result<String, Error> {
        OUT.with(|out| out.borrow_mut().clear());
        match i {
            0 => example_0()?,
            1 => example_1(),
            2 => example_2(),
            3 => example_3()?,
            4 => example_4()?,
            5 => example_5()?,
            6 => example_6()?,
            7 => example_7()?,
            8 => example_8()?,
            9 => example_9()?,
            10 => example_10()?,
            11 => example_11()?,
            12 => example_12()?,
            13 => example_13()?,
            14 => example_14()?,
            15 => example_15()?,
            16 => example_16()?,
            17 => example_17()?,
            18 => example_18()?,
            19 => example_19()?,
            20 => example_20()?,
            21 => example_21()?,
            22 => example_22()?,
            23 => example_23()?,
            24 => example_24()?,
            25 => example_25()?,
            26 => example_26()?,
            27 => example_27()?,
            28 => example_28()?,
            29 => example_29()?,
            30 => example_30()?,
            31 => example_31()?,
            32 => example_32()?,
            33 => example_33()?,
            _ => {}
        }
        Ok(OUT.with(|out| out.borrow().clone()))
    }
}
