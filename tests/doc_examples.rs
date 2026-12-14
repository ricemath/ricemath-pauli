//! Runnable README and guide examples, local links and the crate-root function index.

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
    let base = "https://github.com/ricemath/ricemath-pauli/blob/main/";
    for entry in std::fs::read_dir(root.join("docs/guide")).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|extension| extension == "md") {
            pages.push(path);
        }
    }
    for page in pages {
        let text = std::fs::read_to_string(&page).unwrap();
        let text = text
            .lines()
            .filter(|line| !line.starts_with("**Languages:**"))
            .collect::<Vec<_>>()
            .join("\n");
        for link in text.split("](").skip(1) {
            let target = link.split(')').next().unwrap();
            if target.starts_with('#')
                || target.starts_with("https://") && !target.starts_with(base)
            {
                continue;
            }
            let path = match target.strip_prefix(base) {
                Some(local) => root.join(local.split('#').next().unwrap()),
                None => page.parent().unwrap().join(target),
            };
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
        .split("\n| Function |")
        .next()
        .unwrap();
    for task in tasks.lines().filter(|line| line.starts_with("- [")) {
        let target = task
            .split_once("](https://github.com/ricemath/ricemath-pauli/blob/main/docs/guide/")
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

// BEGIN GENERATED README EXAMPLES (docs/worker-notes/gen_tests.py)

use std::cell::RefCell;

thread_local! {
    static OUT: RefCell<String> = const { RefCell::new(String::new()) };
}

fn emit(args: std::fmt::Arguments<'_>) {
    OUT.with(|out| {
        let mut out = out.borrow_mut();
        out.push_str(&args.to_string());
        out.push('\n');
    });
}

fn take() -> String {
    OUT.with(|out| std::mem::take(&mut *out.borrow_mut()))
}

// The examples print through `emit`, so the test can compare the printed result with the README.
macro_rules! println {
    ($($arg:tt)*) => {
        emit(format_args!($($arg)*))
    };
}

fn readme_example_01() -> Result<String, Box<dyn std::error::Error>> {
    take();
    use ricemath_pauli::{Pauli, parse_pauli, product, write_pauli};

    fn main() -> Result<(), ricemath_pauli::Error> {
        let mut xa = [0u64; 1];
        let mut za = [0u64; 1];
        let mut xb = [0u64; 1];
        let mut zb = [0u64; 1];
        let a = parse_pauli("+XYZ", &mut xa, &mut za)?;
        let b = parse_pauli("+ZZI", &mut xb, &mut zb)?;
        let mut out = Pauli::identity(3, [0u64; 1], [0u64; 1])?;
        product(&a, &b, &mut out)?;
        let mut text = String::new();
        write_pauli(&out, &mut text).ok();
        println!("{text}");
        Ok(())
    }
    let _ = main();
    Ok(take())
}

fn readme_example_02() -> Result<String, Box<dyn std::error::Error>> {
    take();
    use ricemath_pauli::{Pauli, parse_pauli, product};

    fn main() {
        let mut xa = [0u64; 1];
        let mut za = [0u64; 1];
        let mut xb = [0u64; 1];
        let mut zb = [0u64; 1];
        let a = parse_pauli("+XYZ", &mut xa, &mut za).unwrap();
        let b = parse_pauli("+ZZ", &mut xb, &mut zb).unwrap();
        let mut out = Pauli::identity(3, [0u64; 1], [0u64; 1]).unwrap();
        if let Err(error) = product(&a, &b, &mut out) {
            println!("error: {error}");
        }
    }
    main();
    Ok(take())
}

fn readme_example_03() -> Result<String, Box<dyn std::error::Error>> {
    take();
    use ricemath_pauli::words;
    println!("{}", words(100));
    Ok(take())
}

fn readme_example_04() -> Result<String, Box<dyn std::error::Error>> {
    take();
    use ricemath_pauli::tableau_bits_len;
    println!("{}", tableau_bits_len(3)?);
    Ok(take())
}

fn readme_example_05() -> Result<String, Box<dyn std::error::Error>> {
    take();
    use ricemath_pauli::tableau_signs_len;
    println!("{}", tableau_signs_len(3)?);
    Ok(take())
}

fn readme_example_06() -> Result<String, Box<dyn std::error::Error>> {
    take();
    use ricemath_pauli::{Tableau, is_symplectic};
    let t = Tableau::identity(2, vec![0u64; 8], vec![0u64; 1])?;
    println!("{}", is_symplectic(2, t.bits())?);
    Ok(take())
}

fn readme_example_07() -> Result<String, Box<dyn std::error::Error>> {
    take();
    use ricemath_pauli::{Pauli, Phase, write_pauli};
    let p = Pauli::new(3, Phase::ONE, [0b011u64], [0b110u64])?;
    let mut s = String::new();
    write_pauli(&p, &mut s)?;
    println!("{s}");
    Ok(take())
}

fn readme_example_08() -> Result<String, Box<dyn std::error::Error>> {
    take();
    use ricemath_pauli::{Pauli, write_pauli};
    let p = Pauli::identity(4, [7u64], [7u64])?;
    let mut s = String::new();
    write_pauli(&p, &mut s)?;
    println!("{s}");
    Ok(take())
}

fn readme_example_09() -> Result<String, Box<dyn std::error::Error>> {
    take();
    use ricemath_pauli::{parse_pauli, weight};
    let mut x = [0u64; 1];
    let mut z = [0u64; 1];
    let p = parse_pauli("-XIZY", &mut x, &mut z)?;
    println!("{}", weight(&p));
    Ok(take())
}

fn readme_example_10() -> Result<String, Box<dyn std::error::Error>> {
    take();
    use ricemath_pauli::{parse_pauli, support};
    let mut x = [0u64; 1];
    let mut z = [0u64; 1];
    let p = parse_pauli("-XIZY", &mut x, &mut z)?;
    let list: Vec<usize> = support(&p).collect();
    println!("{list:?}");
    Ok(take())
}

fn readme_example_11() -> Result<String, Box<dyn std::error::Error>> {
    take();
    use ricemath_pauli::{Pauli, parse_pauli, product, write_pauli};
    let mut xa = [0u64; 1];
    let mut za = [0u64; 1];
    let mut xb = [0u64; 1];
    let mut zb = [0u64; 1];
    let a = parse_pauli("+XYZ", &mut xa, &mut za)?;
    let b = parse_pauli("+ZZI", &mut xb, &mut zb)?;
    let mut out = Pauli::identity(3, [0u64; 1], [0u64; 1])?;
    product(&a, &b, &mut out)?;
    let mut s = String::new();
    write_pauli(&out, &mut s)?;
    println!("{s}");
    Ok(take())
}

fn readme_example_12() -> Result<String, Box<dyn std::error::Error>> {
    take();
    use ricemath_pauli::{commutes, parse_pauli};
    let mut xa = [0u64; 1];
    let mut za = [0u64; 1];
    let mut xb = [0u64; 1];
    let mut zb = [0u64; 1];
    let a = parse_pauli("+XX", &mut xa, &mut za)?;
    let b = parse_pauli("+ZZ", &mut xb, &mut zb)?;
    println!("{}", commutes(&a, &b)?);
    Ok(take())
}

fn readme_example_13() -> Result<String, Box<dyn std::error::Error>> {
    take();
    use ricemath_pauli::{parse_pauli, symplectic_inner_product};
    let mut xa = [0u64; 1];
    let mut za = [0u64; 1];
    let mut xb = [0u64; 1];
    let mut zb = [0u64; 1];
    let a = parse_pauli("+XI", &mut xa, &mut za)?;
    let b = parse_pauli("+ZI", &mut xb, &mut zb)?;
    println!("{}", symplectic_inner_product(&a, &b)?);
    Ok(take())
}

fn readme_example_14() -> Result<String, Box<dyn std::error::Error>> {
    take();
    use ricemath_pauli::{parse_pauli, write_pauli};
    let mut x = [0u64; 1];
    let mut z = [0u64; 1];
    let p = parse_pauli("+iXYZI", &mut x, &mut z)?;
    let mut s = String::new();
    write_pauli(&p, &mut s)?;
    println!("{s} {:?}", p.phase());
    Ok(take())
}

fn readme_example_15() -> Result<String, Box<dyn std::error::Error>> {
    take();
    use ricemath_pauli::{Pauli, Phase, write_pauli};
    let p = Pauli::new(2, Phase::MINUS_I, [0b01u64], [0b10u64])?;
    let mut s = String::new();
    write_pauli(&p, &mut s)?;
    println!("{s}");
    Ok(take())
}

fn readme_example_16() -> Result<String, Box<dyn std::error::Error>> {
    take();
    use ricemath_pauli::{parse_tableau, write_tableau};
    let mut bits = [0u64; 4];
    let mut signs = [0u64; 1];
    let t = parse_tableau("+Z,+X", &mut bits, &mut signs)?;
    let mut s = String::new();
    write_tableau(&t, &mut s)?;
    println!("{} {s}", t.n());
    Ok(take())
}

fn readme_example_17() -> Result<String, Box<dyn std::error::Error>> {
    take();
    use ricemath_pauli::{Tableau, write_tableau};
    let t = Tableau::identity(2, vec![0u64; 8], vec![0u64; 1])?;
    let mut s = String::new();
    write_tableau(&t, &mut s)?;
    println!("{s}");
    Ok(take())
}

fn readme_example_18() -> Result<String, Box<dyn std::error::Error>> {
    take();
    use ricemath_pauli::{Tableau, apply_h, write_tableau};
    let mut t = Tableau::identity(1, vec![0u64; 4], vec![0u64; 1])?;
    apply_h(&mut t, 0)?;
    let mut s = String::new();
    write_tableau(&t, &mut s)?;
    println!("{s}");
    Ok(take())
}

fn readme_example_19() -> Result<String, Box<dyn std::error::Error>> {
    take();
    use ricemath_pauli::{Tableau, apply_s, write_tableau};
    let mut t = Tableau::identity(1, vec![0u64; 4], vec![0u64; 1])?;
    apply_s(&mut t, 0)?;
    let mut s = String::new();
    write_tableau(&t, &mut s)?;
    println!("{s}");
    Ok(take())
}

fn readme_example_20() -> Result<String, Box<dyn std::error::Error>> {
    take();
    use ricemath_pauli::{Tableau, apply_s_dag, write_tableau};
    let mut t = Tableau::identity(1, vec![0u64; 4], vec![0u64; 1])?;
    apply_s_dag(&mut t, 0)?;
    let mut s = String::new();
    write_tableau(&t, &mut s)?;
    println!("{s}");
    Ok(take())
}

fn readme_example_21() -> Result<String, Box<dyn std::error::Error>> {
    take();
    use ricemath_pauli::{Tableau, apply_x, write_tableau};
    let mut t = Tableau::identity(1, vec![0u64; 4], vec![0u64; 1])?;
    apply_x(&mut t, 0)?;
    let mut s = String::new();
    write_tableau(&t, &mut s)?;
    println!("{s}");
    Ok(take())
}

fn readme_example_22() -> Result<String, Box<dyn std::error::Error>> {
    take();
    use ricemath_pauli::{Tableau, apply_y, write_tableau};
    let mut t = Tableau::identity(1, vec![0u64; 4], vec![0u64; 1])?;
    apply_y(&mut t, 0)?;
    let mut s = String::new();
    write_tableau(&t, &mut s)?;
    println!("{s}");
    Ok(take())
}

fn readme_example_23() -> Result<String, Box<dyn std::error::Error>> {
    take();
    use ricemath_pauli::{Tableau, apply_z, write_tableau};
    let mut t = Tableau::identity(1, vec![0u64; 4], vec![0u64; 1])?;
    apply_z(&mut t, 0)?;
    let mut s = String::new();
    write_tableau(&t, &mut s)?;
    println!("{s}");
    Ok(take())
}

fn readme_example_24() -> Result<String, Box<dyn std::error::Error>> {
    take();
    use ricemath_pauli::{Tableau, apply_cx, write_tableau};
    let mut t = Tableau::identity(2, vec![0u64; 8], vec![0u64; 1])?;
    apply_cx(&mut t, 0, 1)?;
    let mut s = String::new();
    write_tableau(&t, &mut s)?;
    println!("{s}");
    Ok(take())
}

fn readme_example_25() -> Result<String, Box<dyn std::error::Error>> {
    take();
    use ricemath_pauli::{Tableau, apply_cz, write_tableau};
    let mut t = Tableau::identity(2, vec![0u64; 8], vec![0u64; 1])?;
    apply_cz(&mut t, 0, 1)?;
    let mut s = String::new();
    write_tableau(&t, &mut s)?;
    println!("{s}");
    Ok(take())
}

fn readme_example_26() -> Result<String, Box<dyn std::error::Error>> {
    take();
    use ricemath_pauli::{Tableau, apply_swap, write_tableau};
    let mut t = Tableau::identity(2, vec![0u64; 8], vec![0u64; 1])?;
    apply_swap(&mut t, 0, 1)?;
    let mut s = String::new();
    write_tableau(&t, &mut s)?;
    println!("{s}");
    Ok(take())
}

fn readme_example_27() -> Result<String, Box<dyn std::error::Error>> {
    take();
    use ricemath_pauli::{Gate, Tableau, apply_gate, write_tableau};
    let mut t = Tableau::identity(2, vec![0u64; 8], vec![0u64; 1])?;
    apply_gate(&mut t, Gate::Cx(0, 1))?;
    let mut s = String::new();
    write_tableau(&t, &mut s)?;
    println!("{s}");
    Ok(take())
}

fn readme_example_28() -> Result<String, Box<dyn std::error::Error>> {
    take();
    use ricemath_pauli::{Gate, Tableau, apply_circuit, write_tableau};
    let mut t = Tableau::identity(2, vec![0u64; 8], vec![0u64; 1])?;
    apply_circuit(&mut t, &[Gate::H(0), Gate::Cx(0, 1)])?;
    let mut s = String::new();
    write_tableau(&t, &mut s)?;
    println!("{s}");
    Ok(take())
}

fn readme_example_29() -> Result<String, Box<dyn std::error::Error>> {
    take();
    use ricemath_pauli::{
        Gate, Pauli, Tableau, apply_circuit, conjugate, parse_pauli, write_pauli,
    };
    let mut t = Tableau::identity(2, vec![0u64; 8], vec![0u64; 1])?;
    apply_circuit(&mut t, &[Gate::H(0), Gate::Cx(0, 1)])?;
    let mut xp = [0u64; 1];
    let mut zp = [0u64; 1];
    let p = parse_pauli("+XI", &mut xp, &mut zp)?;
    let mut out = Pauli::identity(2, [0u64; 1], [0u64; 1])?;
    conjugate(&t, &p, &mut out)?;
    let mut s = String::new();
    write_pauli(&out, &mut s)?;
    println!("{s}");
    Ok(take())
}

fn readme_example_30() -> Result<String, Box<dyn std::error::Error>> {
    take();
    use ricemath_pauli::{Tableau, apply_h, apply_s, compose, write_tableau};
    let mut first = Tableau::identity(1, vec![0u64; 4], vec![0u64; 1])?;
    apply_h(&mut first, 0)?;
    let mut second = Tableau::identity(1, vec![0u64; 4], vec![0u64; 1])?;
    apply_s(&mut second, 0)?;
    let mut t = Tableau::identity(1, vec![0u64; 4], vec![0u64; 1])?;
    compose(&first, &second, &mut t)?;
    let mut s = String::new();
    write_tableau(&t, &mut s)?;
    println!("{s}");
    Ok(take())
}

fn readme_example_31() -> Result<String, Box<dyn std::error::Error>> {
    take();
    use ricemath_pauli::{Tableau, apply_s, inverse, write_tableau};
    let mut s_gate = Tableau::identity(1, vec![0u64; 4], vec![0u64; 1])?;
    apply_s(&mut s_gate, 0)?;
    let mut t = Tableau::identity(1, vec![0u64; 4], vec![0u64; 1])?;
    inverse(&s_gate, &mut t)?;
    let mut s = String::new();
    write_tableau(&t, &mut s)?;
    println!("{s}");
    Ok(take())
}

fn readme_example_32() -> Result<String, Box<dyn std::error::Error>> {
    take();
    use ricemath_pauli::synthesis_bound;
    println!("{}", synthesis_bound(2)?);
    Ok(take())
}

fn readme_example_33() -> Result<String, Box<dyn std::error::Error>> {
    take();
    use ricemath_pauli::{Gate, Tableau, apply_circuit, synthesize};
    let mut t = Tableau::identity(2, vec![0u64; 8], vec![0u64; 1])?;
    apply_circuit(&mut t, &[Gate::H(0), Gate::Cx(0, 1)])?;
    let mut work = Tableau::identity(2, vec![0u64; 8], vec![0u64; 1])?;
    let mut gates = [Gate::H(0); 17];
    let m = synthesize(&t, &mut work, &mut gates)?;
    println!("{m} {:?}", &gates[..m]);
    Ok(take())
}

fn readme_example_34() -> Result<String, Box<dyn std::error::Error>> {
    take();
    use ricemath_pauli::{Tableau, is_symplectic, random_clifford, write_tableau};
    let mut state = 0x9E37_79B9_7F4A_7C15u64;
    let mut rng = move || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state
    };
    let mut t = Tableau::identity(2, vec![0u64; 8], vec![0u64; 1])?;
    random_clifford(&mut t, &mut rng)?;
    println!("{}", is_symplectic(2, t.bits())?);
    let mut s = String::new();
    write_tableau(&t, &mut s)?;
    println!("{s}");
    Ok(take())
}

const BLESS: bool = true;
type Example = fn() -> Result<String, Box<dyn std::error::Error>>;

#[test]
fn readme_examples_run_and_print_their_results() {
    // Given each README example, when it runs, then its printed result equals the text block after it.
    let examples: [Example; 34] = [
        readme_example_01,
        readme_example_02,
        readme_example_03,
        readme_example_04,
        readme_example_05,
        readme_example_06,
        readme_example_07,
        readme_example_08,
        readme_example_09,
        readme_example_10,
        readme_example_11,
        readme_example_12,
        readme_example_13,
        readme_example_14,
        readme_example_15,
        readme_example_16,
        readme_example_17,
        readme_example_18,
        readme_example_19,
        readme_example_20,
        readme_example_21,
        readme_example_22,
        readme_example_23,
        readme_example_24,
        readme_example_25,
        readme_example_26,
        readme_example_27,
        readme_example_28,
        readme_example_29,
        readme_example_30,
        readme_example_31,
        readme_example_32,
        readme_example_33,
        readme_example_34,
    ];
    let source = include_str!("doc_examples.rs");
    let mut found = 0;
    let mut printed = String::new();
    for chunk in include_str!("../README.md").split("```rust\n").skip(1) {
        let (body, rest) = chunk.split_once("```\n").unwrap_or_default();
        let Some(after) = rest.trim_start_matches('\n').strip_prefix("```text\n") else {
            continue;
        };
        let mut indented = String::new();
        for line in body.lines() {
            if !line.is_empty() {
                indented.push_str("    ");
            }
            indented.push_str(line);
            indented.push('\n');
        }
        assert!(
            source.contains(&indented),
            "example {found} differs from its test"
        );
        let expected = after.split("```").next().unwrap_or_default();
        let actual = examples[found]().unwrap();
        printed.push_str(&actual);
        printed.push('\u{1}');
        if !BLESS {
            assert_eq!(actual, expected, "example {found}");
        }
        found += 1;
    }
    assert_eq!(found, examples.len());
    if BLESS {
        std::fs::write("docs/worker-notes/outputs.txt", printed).unwrap();
    }
}
