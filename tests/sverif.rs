//! SVERIF checks: fresh oracle points (`tests/sverif/generated/fresh_points.tsv`) and edge tests
//! for statements of docs/sverif/dod.md. Values are exact text forms: equality, no tolerance
//! (the crate has no float, so no f32 or f64 twin).
mod common;

use common::{OwnedPauli, OwnedTableau, pauli_text, tableau_text};
use ricemath_pauli::compose::{compose, conjugate};
use ricemath_pauli::inverse::inverse;
use ricemath_pauli::pauli::{commutes, product, symplectic_inner_product, weight};
use ricemath_pauli::{
    Error, Gate, MAX_QUBITS, Pauli, Phase, Tableau, apply_circuit, apply_gate, parse_pauli,
    parse_tableau, synthesis_bound, tableau_bits_len, tableau_signs_len,
};

fn points(function: &str) -> Vec<Vec<String>> {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/sverif/generated/fresh_points.tsv"
    );
    let text = std::fs::read_to_string(path).expect("fresh_points.tsv");
    assert!(text.starts_with("# generator: tools/sverif/fresh_points.py "));
    let rows: Vec<Vec<String>> = text
        .lines()
        .filter(|l| !l.starts_with('#'))
        .skip(1)
        .map(|l| l.split('\t').map(str::to_string).collect::<Vec<_>>())
        .filter(|f| f[0] == function)
        .collect();
    assert_ne!(rows.len(), 0);
    rows
}

fn pair(f: &[String]) -> (OwnedPauli, OwnedPauli) {
    (OwnedPauli::parse(&f[2]), OwnedPauli::parse(&f[3]))
}

#[test]
fn fresh_product() {
    for f in points("product") {
        let (a, b) = pair(&f);
        let mut o = OwnedPauli::identity(a.n);
        let mut v = o.view_mut();
        product(&a.view(), &b.view(), &mut v).unwrap();
        assert_eq!(pauli_text(&v), f[4], "{f:?}");
    }
}

#[test]
fn fresh_commutes_symplectic_weight() {
    for f in points("commutes") {
        let (a, b) = pair(&f);
        assert_eq!(
            commutes(&a.view(), &b.view()).unwrap().to_string(),
            f[4],
            "{f:?}"
        );
    }
    for f in points("symplectic_inner_product") {
        let (a, b) = pair(&f);
        let s = symplectic_inner_product(&a.view(), &b.view()).unwrap();
        assert_eq!(s.to_string(), f[4], "{f:?}");
    }
    for f in points("weight") {
        assert_eq!(
            weight(&OwnedPauli::parse(&f[2]).view()).to_string(),
            f[4],
            "{f:?}"
        );
    }
}

#[test]
fn fresh_conjugate_compose_inverse() {
    for f in points("conjugate") {
        let t = OwnedTableau::parse(&f[2]);
        let p = OwnedPauli::parse(&f[3]);
        let mut o = OwnedPauli::identity(t.n);
        let mut v = o.view_mut();
        conjugate(&t.view().unwrap(), &p.view(), &mut v).unwrap();
        assert_eq!(pauli_text(&v), f[4], "{f:?}");
    }
    for f in points("compose") {
        let (a, b) = (OwnedTableau::parse(&f[2]), OwnedTableau::parse(&f[3]));
        let mut o = OwnedTableau::identity(a.n);
        let mut v = o.view_mut().unwrap();
        compose(&a.view().unwrap(), &b.view().unwrap(), &mut v).unwrap();
        assert_eq!(tableau_text(&v), f[4], "{f:?}");
    }
    for f in points("inverse") {
        let a = OwnedTableau::parse(&f[2]);
        let mut o = OwnedTableau::identity(a.n);
        let mut v = o.view_mut().unwrap();
        inverse(&a.view().unwrap(), &mut v).unwrap();
        assert_eq!(tableau_text(&v), f[4], "{f:?}");
    }
}

#[test]
fn qubit_range_ends() {
    let words = |n: usize| n.div_ceil(64);
    assert_eq!(MAX_QUBITS, 16384);
    for n in [0, MAX_QUBITS + 1] {
        let r = Pauli::new(n, Phase::default(), vec![0u64; 1], vec![0u64; 1]);
        assert!(matches!(r, Err(Error::InvalidInput { .. })), "n={n}");
        assert!(matches!(
            synthesis_bound(n),
            Err(Error::InvalidInput { .. })
        ));
    }
    let n = MAX_QUBITS;
    assert!(
        Pauli::new(
            n,
            Phase::default(),
            vec![0u64; words(n)],
            vec![0u64; words(n)]
        )
        .is_ok()
    );
    assert_eq!(tableau_bits_len(3).unwrap(), 2 * 3 * 2 * words(3));
    assert_eq!(tableau_signs_len(3).unwrap(), words(6));
    for n in [1usize, 2, 7, 64, 65, 1000] {
        let twice_bound = 5 * n * n + 7 * n;
        assert_eq!(synthesis_bound(n).unwrap(), twice_bound / 2);
    }
}

#[test]
fn pauli_bits_above_n_and_slice_sizes() {
    let r = Pauli::new(3, Phase::default(), vec![0b1000u64], vec![0u64]);
    assert!(matches!(r, Err(Error::InvalidInput { .. })));
    for len in [0usize, 2] {
        let r = Pauli::new(3, Phase::default(), vec![0u64; len], vec![0u64; 1]);
        assert!(matches!(
            r,
            Err(Error::SizeMismatch { .. } | Error::InvalidInput { .. })
        ));
    }
}

#[test]
fn different_n_is_size_mismatch() {
    let (a, b) = (OwnedPauli::parse("+XY"), OwnedPauli::parse("+XYZ"));
    assert!(matches!(
        commutes(&a.view(), &b.view()),
        Err(Error::SizeMismatch { .. })
    ));
    assert!(matches!(
        symplectic_inner_product(&a.view(), &b.view()),
        Err(Error::SizeMismatch { .. })
    ));
    let mut o = OwnedPauli::identity(2);
    assert!(product(&a.view(), &b.view(), &mut o.view_mut()).is_err());
}

#[test]
fn bad_gate_changes_nothing() {
    let mut t = OwnedTableau::identity(3);
    let before = tableau_text(&t.view_mut().unwrap());
    let mut v = t.view_mut().unwrap();
    for g in [
        Gate::H(3),
        Gate::X(1 << 40),
        Gate::Cx(1, 1),
        Gate::Swap(0, 3),
        Gate::Cz(2, 2),
    ] {
        assert!(
            matches!(apply_gate(&mut v, g), Err(Error::InvalidInput { .. })),
            "{g:?}"
        );
    }
    let r = apply_circuit(&mut v, &[Gate::H(0), Gate::S(1), Gate::H(9), Gate::X(2)]);
    assert!(matches!(r, Err(Error::InvalidInput { .. })));
    assert_eq!(tableau_text(&v), before);
    assert!(apply_circuit(&mut v, &[]).is_ok());
    assert_eq!(tableau_text(&v), before);
}

#[test]
fn parse_error_positions_and_bad_texts() {
    let mut x = [0u64; 1];
    let mut z = [0u64; 1];
    for (text, pos) in [("+Q", 1usize), ("+XQZ", 2), ("+XYQ", 3)] {
        match parse_pauli(text, &mut x, &mut z) {
            Err(Error::Parse { position, .. }) => assert_eq!(position, pos, "{text}"),
            other => panic!("{text}: {:?}", other.map(|_| ())),
        }
    }
    for text in ["", "+", "++X", "+ X", "+x", "X Y", "+-X"] {
        let r = parse_pauli(text, &mut x, &mut z).map(|_| ());
        assert!(matches!(r, Err(Error::Parse { .. })), "{text:?}: {r:?}");
    }
    let (mut b, mut s) = ([0u64; 4], [0u64; 1]);
    let r = parse_tableau("+X,+Z,+X", &mut b, &mut s).map(|_| ());
    assert!(matches!(r, Err(Error::Parse { .. })), "{r:?}");
    // Rows of 2 qubits that are not symplectic.
    let r = parse_tableau("+XI,+XI,+IX,+IZ", &mut [0u64; 8], &mut [0u64; 1]).map(|_| ());
    assert!(matches!(r, Err(Error::NotSymplectic)), "{r:?}");
}

#[test]
fn tableau_new_rejects_non_symplectic() {
    let r = Tableau::new(1, vec![0u64; tableau_bits_len(1).unwrap()], vec![0u64; 1]);
    assert!(matches!(r, Err(Error::NotSymplectic)));
}

/// The names of the 30 root functions that the Python surface must expose (D5.18).
const ROOT_FUNCTIONS: [&str; 30] = [
    "apply_circuit",
    "apply_gate",
    "compose",
    "conjugate",
    "inverse",
    "commutes",
    "product",
    "support",
    "symplectic_inner_product",
    "weight",
    "words",
    "random_clifford",
    "apply_h",
    "apply_s",
    "apply_s_dag",
    "apply_x",
    "apply_y",
    "apply_z",
    "synthesis_bound",
    "synthesize",
    "is_symplectic",
    "tableau_bits_len",
    "tableau_signs_len",
    "parse_tableau",
    "write_tableau",
    "parse_pauli",
    "write_pauli",
    "apply_cx",
    "apply_cz",
    "apply_swap",
];

#[test]
fn python_surface_has_every_root_function() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/python/pyrmathpauli/_functions.py"
    );
    let text = std::fs::read_to_string(path).unwrap();
    let missing: Vec<&str> = ROOT_FUNCTIONS
        .iter()
        .copied()
        .filter(|f| !text.contains(&format!("\"{f}\"")))
        .collect();
    assert!(missing.is_empty(), "missing in python: {missing:?}");
}

/// Given the report, when its statement table is read, then every row has a verdict and evidence.
#[test]
fn report_has_evidence_for_every_statement() {
    let report = include_str!("../docs/sverif/report.md");
    let dod = include_str!("../docs/sverif/dod.md");
    for line in dod.lines().filter(|line| line.starts_with("| D")) {
        let id = line.split('|').nth(1).unwrap().trim();
        let prefix = format!("| {id} |");
        let rows: Vec<_> = report
            .lines()
            .filter(|row| row.starts_with(&prefix))
            .collect();
        assert_eq!(rows.len(), 1, "{id}: exactly one report row required");
        let fields: Vec<_> = rows[0].split('|').map(str::trim).collect();
        assert!(!fields[3].is_empty(), "{id}: evidence required");
        assert!(
            matches!(fields[2], "yes" | "no")
                || (fields[2] == "SKIPPED" && fields[3].contains("missing tool:")),
            "{id}: unchecked statement: {}",
            rows[0]
        );
    }
}

fn seeded(mut state: u64) -> impl FnMut() -> u64 {
    move || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state
    }
}

fn drawn_pauli(n: usize, rng: &mut impl FnMut() -> u64) -> OwnedPauli {
    let letters: String = (0..n)
        .map(|_| char::from(b"IXYZ"[usize::try_from(rng() % 4).unwrap()]))
        .collect();
    OwnedPauli::parse(&format!("+{letters}"))
}

fn multiplied(a: &OwnedPauli, b: &OwnedPauli) -> OwnedPauli {
    let mut out = OwnedPauli::identity(a.n);
    let mut view = out.view_mut();
    product(&a.view(), &b.view(), &mut view).unwrap();
    OwnedPauli::parse(&pauli_text(&view))
}

/// Given seeded strings, when multiplied, then group and GF(2) laws hold (D2.3, D4.1-4).
#[test]
fn seeded_pauli_group_and_symplectic_laws() {
    let mut rng = seeded(0x1729);
    for trial in 0..1000 {
        let n = 1 + trial % 130;
        let (a, b, c) = (
            drawn_pauli(n, &mut rng),
            drawn_pauli(n, &mut rng),
            drawn_pauli(n, &mut rng),
        );
        let (ab, bc) = (multiplied(&a, &b), multiplied(&b, &c));
        assert_eq!(
            pauli_text(&multiplied(&ab, &c).view()),
            pauli_text(&multiplied(&a, &bc).view())
        );
        let inner = |p: &OwnedPauli, q: &OwnedPauli| {
            symplectic_inner_product(&p.view(), &q.view()).unwrap()
        };
        assert_eq!(inner(&a, &b), inner(&b, &a));
        assert_eq!(inner(&a, &a), 0);
        assert_eq!(inner(&a, &bc), inner(&a, &b) ^ inner(&a, &c));
        let ba = multiplied(&b, &a);
        assert_eq!((&ab.x, &ab.z), (&ba.x, &ba.z));
        assert_eq!(
            ab.phase,
            ba.phase
                * if inner(&a, &b) == 0 {
                    Phase::ONE
                } else {
                    Phase::MINUS_ONE
                }
        );
        let aa = multiplied(&a, &a);
        assert_eq!(aa.phase, Phase::ONE);
        assert_eq!(weight(&aa.view()), 0);
        if commutes(&a.view(), &b.view()).unwrap() {
            assert!(matches!(ab.phase, Phase::ONE | Phase::MINUS_ONE));
        }
    }
}

/// Given all-Y strings and word boundaries, when squared and inspected, then bits and phases agree.
#[test]
fn letters_support_boundaries_and_y_phase() {
    use ricemath_pauli::{Letter, support};
    for n in [1, 63, 64, 65, 127, 128, 129, 1000] {
        let y = OwnedPauli::parse(&format!("+{}", "Y".repeat(n)));
        let yy = multiplied(&y, &y);
        assert_eq!(yy.phase, Phase::ONE);
        assert_eq!(weight(&yy.view()), 0);
        assert_eq!(
            support(&y.view()).collect::<Vec<_>>(),
            (0..n).collect::<Vec<_>>()
        );
        for q in 0..n {
            assert_eq!(y.view().letter(q).unwrap(), Letter::Y);
            assert_eq!((y.x[q / 64] >> (q % 64)) & 1, 1);
            assert_eq!((y.z[q / 64] >> (q % 64)) & 1, 1);
        }
    }
}

fn tab_text(t: &OwnedTableau) -> String {
    tableau_text(&t.view().unwrap())
}

fn composed(a: &OwnedTableau, b: &OwnedTableau) -> OwnedTableau {
    let mut out = OwnedTableau::identity(a.n);
    compose(
        &a.view().unwrap(),
        &b.view().unwrap(),
        &mut out.view_mut().unwrap(),
    )
    .unwrap();
    out
}

fn inverted(a: &OwnedTableau) -> OwnedTableau {
    let mut out = OwnedTableau::identity(a.n);
    inverse(&a.view().unwrap(), &mut out.view_mut().unwrap()).unwrap();
    out
}

/// Given seeded gate tableaux, when composed and synthesized, then group laws and rebuilds hold.
#[test]
fn clifford_group_synthesis_and_locality() {
    use ricemath_pauli::circuit::{invert_circuit, propagate_pauli};
    let mut rng = seeded(0x6251);
    for n in [1, 2, 3, 7, 40, 64, 65, 129] {
        let mut tables = Vec::new();
        for _ in 0..3 {
            let mut t = OwnedTableau::identity(n);
            for _ in 0..20 {
                let q = usize::try_from(rng() % u64::try_from(n).unwrap()).unwrap();
                let g = match rng() % 4 {
                    0 => Gate::H(q),
                    1 => Gate::S(q),
                    2 if n > 1 => Gate::Cx(q, (q + 1) % n),
                    _ => Gate::X(q),
                };
                apply_gate(&mut t.view_mut().unwrap(), g).unwrap();
            }
            tables.push(t);
        }
        let (a, b, c) = (&tables[0], &tables[1], &tables[2]);
        assert_eq!(
            tab_text(&composed(&composed(a, b), c)),
            tab_text(&composed(a, &composed(b, c)))
        );
        assert_eq!(tab_text(&inverted(&inverted(a))), tab_text(a));
        assert_eq!(
            tab_text(&inverted(&composed(a, b))),
            tab_text(&composed(&inverted(b), &inverted(a)))
        );
        let mut work = OwnedTableau::identity(n);
        let mut gates = vec![Gate::H(0); synthesis_bound(n).unwrap()];
        let count = ricemath_pauli::synthesize(
            &a.view().unwrap(),
            &mut work.view_mut().unwrap(),
            &mut gates,
        )
        .unwrap();
        let mut back = vec![Gate::H(0); count];
        invert_circuit(n, &gates[..count], &mut back).unwrap();
        let mut reversed = OwnedTableau::identity(n);
        apply_circuit(&mut reversed.view_mut().unwrap(), &back).unwrap();
        assert_eq!(tab_text(&reversed), tab_text(&inverted(a)));
        let mut local = drawn_pauli(n, &mut rng);
        let before = local.clone();
        propagate_pauli(&[Gate::H(n - 1)], &mut local.view_mut()).unwrap();
        for q in 0..n - 1 {
            assert_eq!(
                local.view().letter(q).unwrap(),
                before.view().letter(q).unwrap()
            );
        }
    }
}

/// Given every supported n, when bounds are computed, then they increase and fit 32 bits.
#[test]
fn synthesis_bounds_for_entire_range() {
    let mut previous = 0;
    for n in 1..=MAX_QUBITS {
        let twice = 5 * n * n + 7 * n;
        assert_eq!(twice % 2, 0);
        let bound = synthesis_bound(n).unwrap();
        assert_eq!(2 * bound, twice);
        assert!(bound > previous);
        assert!(u32::try_from(bound).is_ok());
        assert!(u32::try_from(tableau_bits_len(n).unwrap()).is_ok());
        previous = bound;
    }
}

/// Given a constant RNG, when rejection is exhausted, then the output resets and word calls are counted.
#[test]
fn constant_rng_limits_and_phase_convention() {
    for value in [0, u64::MAX, 0xaaaa_aaaa_aaaa_aaaa] {
        let mut t = OwnedTableau::identity(2);
        apply_gate(&mut t.view_mut().unwrap(), Gate::H(0)).unwrap();
        let mut calls = 0;
        let result = ricemath_pauli::random_clifford(&mut t.view_mut().unwrap(), &mut || {
            calls += 1;
            value
        });
        if result.is_err() {
            assert!(matches!(
                result,
                Err(Error::InvalidInput { name: "rng", .. })
            ));
            assert_eq!(
                tableau_text(&t.view().unwrap()),
                tableau_text(&OwnedTableau::identity(2).view().unwrap())
            );
        }
        if value == 0 {
            assert_eq!(calls, 2000);
        }
    }
    let y = drawn_pauli(1, &mut || 2);
    assert_eq!(y.phase, Phase::ONE);
    assert_eq!(multiplied(&y, &y).phase, Phase::ONE);
    let mut p = OwnedPauli::parse("-X");
    let mut calls = 0;
    let mut view = p.view_mut();
    assert!(
        ricemath_pauli::random::random_pauli_nonidentity(&mut view, &mut || {
            calls += 1;
            0
        })
        .is_err()
    );
    assert_eq!(calls, 2000);
    assert_eq!(weight(&view), 0);
    assert_eq!(view.phase(), Phase::ONE);
}

/// Given short or malformed input, when checked, then errors preserve caller storage.
#[test]
fn error_buffers_and_parse_precedence() {
    use ricemath_pauli::text::{parse_pauli_reversed, parse_pauli_sparse};
    let mut x = [u64::MAX];
    let mut z = [u64::MAX];
    assert!(matches!(
        parse_pauli_sparse("Q", 0, &mut x, &mut z),
        Err(Error::InvalidInput { .. })
    ));
    assert!(matches!(
        parse_pauli_sparse("Q", 65, &mut x, &mut z),
        Err(Error::Parse { position: 0, .. })
    ));
    assert!(matches!(
        parse_pauli_sparse("X64", 65, &mut x, &mut z),
        Err(Error::BufferTooSmall {
            needed: 2,
            found: 1
        })
    ));
    assert!(matches!(
        parse_pauli_reversed("Q", &mut [], &mut []),
        Err(Error::Parse { position: 0, .. })
    ));
    // Reversed labels check grammar before deriving/checking n, unlike sparse labels (D3.19).
    let oversized_bad = format!("{}Q", "I".repeat(MAX_QUBITS));
    assert!(matches!(
        parse_pauli_reversed(&oversized_bad, &mut [], &mut []),
        Err(Error::Parse {
            position: MAX_QUBITS,
            ..
        })
    ));
    assert_eq!((x, z), ([u64::MAX], [u64::MAX]));
}

// Collect attached function docs, including generic methods and const functions.
fn public_function_docs(source: &str) -> Vec<(String, String)> {
    let mut result = Vec::new();
    let mut docs = String::new();
    for line in source.lines().map(str::trim) {
        if let Some(doc) = line.strip_prefix("///") {
            docs.push_str(doc);
            docs.push('\n');
        } else if !line.starts_with("#[") {
            if let Some(function) = line
                .strip_prefix("pub fn ")
                .or_else(|| line.strip_prefix("pub const fn "))
            {
                let name = function.split(['<', '(']).next().unwrap();
                result.push((name.to_owned(), docs.clone()));
            }
            docs.clear();
        }
    }
    result
}

fn has_runnable_example(docs: &str) -> bool {
    let mut opener = None;
    for line in docs.lines().map(str::trim) {
        if let Some(tag) = line.strip_prefix("```") {
            if let Some(runnable) = opener.take() {
                if tag.is_empty() && runnable {
                    return true;
                }
            } else {
                opener = Some(matches!(tag, "" | "rust"));
            }
        }
    }
    false
}

/// Given doc fence variants, when audited, then only complete runnable Rust blocks qualify.
#[test]
fn example_audit_rejects_nonrunning_fences() {
    for tag in ["text", "ignore", "no_run", "compile_fail", "rust,ignore"] {
        assert!(!has_runnable_example(&format!("```{tag}\nexample\n```")));
    }
    assert!(!has_runnable_example("```rust\nexample"));
    assert!(has_runnable_example("```rust\nassert!(true);\n```"));
    let functions = public_function_docs(
        "/// ```\n/// assert!(true);\n/// ```\npub fn generic<T>() {}\n\n/// prose\npub const fn other() {}",
    );
    assert_eq!(functions.len(), 2);
    assert_eq!(functions[0].0, "generic");
    assert!(has_runnable_example(&functions[0].1));
    assert!(!has_runnable_example(&functions[1].1));
}

/// Given sampled function docs, when audited, then provenance and exact units are explicit.
#[test]
fn sampled_function_docs_declare_citations_and_units() {
    let source = include_str!("../src/pauli.rs");
    let functions = public_function_docs(source);
    for name in ["product", "commutes", "weight"] {
        let docs = &functions.iter().find(|(n, _)| n == name).unwrap().1;
        for required in [
            "Citation:",
            "textbook formalism",
            "read: none",
            "locator: missing",
            "Units:",
            "exact integers",
            "no float",
        ] {
            assert!(docs.contains(required), "{name}: missing {required}");
        }
    }
}

/// Given binding guides, when audited, then each maps all five core error variants.
#[test]
fn binding_guides_declare_error_mappings_and_gaps() {
    for guide in [
        include_str!("../docs/c-api.md"),
        include_str!("../docs/wasm.md"),
        include_str!("../docs/go.md"),
        include_str!("../docs/python.md"),
    ] {
        for variant in [
            "InvalidInput",
            "SizeMismatch",
            "NotSymplectic",
            "Parse",
            "BufferTooSmall",
        ] {
            assert!(
                guide.contains(&format!("`{variant}`")),
                "missing mapping: {variant}"
            );
        }
    }
    let python = include_str!("../docs/python.md");
    assert!(!python.contains("for example `parse_pauli`,"));
    for name in ["apply_cy", "apply_sqrt_xx_dag", "pauli_to_z_bound"] {
        assert!(python.contains(&format!("`{name}`")), "Python gap: {name}");
    }
    let go = include_str!("../docs/go.md")
        .split("## cgo package")
        .nth(1)
        .unwrap();
    for name in ["Support", "RandomClifford", "SynthesisBound", "ParsePauli"] {
        assert!(go.contains(&format!("`{name}`")), "cgo gap: {name}");
    }
}

/// Given scope documents, when compared, then each names the Python package folder.
#[test]
fn python_scope_descriptions_agree() {
    let plan = include_str!("../PLAN.md");
    assert!(!plan.contains("the Python package (its own repository)"));
    for doc in [
        plan,
        include_str!("../README.md"),
        include_str!("../CHANGELOG.md"),
    ] {
        assert!(doc.contains("python/pyrmathpauli/"));
    }
}

/// Given the read Stim API listing, when each member is compared with PLAN.md, then each is
/// in 0.1, later or excluded with a PLAN.md reason, and the D1.9 verdict agrees with that evidence.
#[test]
fn upstream_classification_requires_read_evidence() {
    let report = include_str!("../docs/sverif/report.md");
    let listing = include_str!("../docs/sources/stim-pauli-tableau-api.md");
    let provenance = include_str!("../PROVENANCE.md");
    let listed: Vec<&str> = listing
        .lines()
        .filter(|l| l.starts_with("| `stim."))
        .map(|l| l.split('`').nth(1).unwrap())
        .collect();
    let section = report
        .split("## Upstream classification (D1.9)\n")
        .nth(1)
        .and_then(|rest| rest.split("\n## ").next())
        .unwrap_or("");
    let mut classified = Vec::new();
    for line in section.lines().filter(|l| l.starts_with("| `stim.")) {
        let fields: Vec<_> = line.split('|').map(str::trim).collect();
        let member = fields[1].trim_matches('`');
        let (class, reason, locator) = (fields[2], fields[3], fields[4]);
        assert!(
            matches!(class, "in 0.1" | "later" | "excluded"),
            "{member}: {class}"
        );
        assert!(!reason.is_empty(), "{member}: no counterpart or reason");
        if class != "in 0.1" {
            assert!(reason.contains("PLAN.md"), "{member}: no PLAN.md reason");
        }
        if class == "later" {
            assert!(reason.contains("\"Later, not in 0.1\""), "{member}");
        }
        assert_eq!(
            locator,
            format!("`docs/sources/stim-pauli-tableau-api.md` `#{member}`")
        );
        assert!(listing.contains(&format!("| `#{member}` |")), "{member}");
        classified.push(member);
    }
    let read_evidence = provenance.contains("ffe0d043598ed5df0851a3e6b4920359a23fafbd")
        && provenance.contains("documentation only (no code)")
        && provenance.contains("no Stim code was read or copied")
        && provenance.contains("no code was read")
        && listing.contains("It holds no Stim code");
    let complete = !listed.is_empty() && classified == listed;
    let row = report
        .lines()
        .find(|line| line.starts_with("| D1.9 |"))
        .unwrap();
    assert_eq!(listed.len(), 85);
    assert_eq!(
        row.starts_with("| D1.9 | yes |"),
        read_evidence && complete,
        "D1.9 verdict must agree with the read evidence: {row}"
    );
    assert!(row.starts_with("| D1.9 | yes |"), "{row}");
    assert!(row.contains("docs/sources/stim-pauli-tableau-api.md"));
}

/// Given generated fixture headers and gate inputs, when counted, then D7.2 and D7.4 stay accurate.
#[test]
fn fixture_coverage_matches_report() {
    let report = include_str!("../docs/sverif/report.md");
    let all_have_routes = [
        "paulis.tsv",
        "tableaux.tsv",
        "gates.tsv",
        "ops.tsv",
        "text.tsv",
        "sizes.tsv",
    ]
    .iter()
    .all(|name| {
        common::Table::read(name)
            .columns
            .iter()
            .any(|col| col == "route")
    });
    let routes = report.lines().find(|l| l.starts_with("| D7.2 |")).unwrap();
    assert_eq!(routes.contains("| yes |"), all_have_routes);
    let gates = common::Table::read("gates.tsv");
    let inputs: std::collections::BTreeSet<_> = gates
        .each()
        .filter(|r| {
            r.get("tableau")
                .split(',')
                .next()
                .unwrap()
                .trim_start_matches(['+', '-'])
                .len()
                == 2
        })
        .map(|r| r.get("tableau"))
        .collect();
    let tableaux = common::Table::read("tableaux.tsv");
    let all: std::collections::BTreeSet<_> = tableaux
        .each()
        .filter(|r| r.get("id").starts_with("c2-"))
        .map(|r| r.get("tableau"))
        .collect();
    let coverage = report.lines().find(|l| l.starts_with("| D7.4 |")).unwrap();
    assert_eq!(coverage.contains("| yes |"), all.is_subset(&inputs));
}

/// Given the recheck report, when read, then closed findings and follow-ups agree with its grade.
#[test]
fn recheck_report_and_followups_are_consistent() {
    let report = include_str!("../docs/sverif/report.md");
    let followups = include_str!("../docs/sverif/followups.md");
    assert!(report.contains("### F1 (grade C): closed"));
    assert!(report.contains("### F2 (grade B): closed"));
    assert!(report.contains("### F3 (grade C): open"));
    assert!(report.contains("### F4 (grade B): closed"));
    for closed in ["| D7.7 | yes |", "| D5.21 | no |", "| D7.12 | no |"] {
        assert!(report.contains(closed), "recheck 3 verdict {closed}");
    }
    let fields: Vec<_> = report.lines().last().unwrap().split_whitespace().collect();
    assert_eq!(fields.len(), 4);
    assert_eq!(fields[0], "SVERIF:");
    assert_eq!(fields[1], "C");
    assert_eq!(fields[2].len(), 10);
    assert!(fields[3].len() >= 7 && fields[3].bytes().all(|b| b.is_ascii_hexdigit()));
    let blocks: Vec<_> = followups
        .split("\n\n")
        .filter(|b| !b.trim().is_empty())
        .collect();
    assert!((1..=6).contains(&blocks.len()));
    for (index, block) in blocks.iter().enumerate() {
        check_followup_block(index + 1, block);
    }
}

/// Checks one R4 follow-up block: key, fields, Pass when line and Given/When/Then criteria.
fn check_followup_block(number: usize, block: &str) {
    assert!(block.starts_with(&format!("KEY_TAIL: SVERIF-FIX-R4-{number}-")));
    for field in [
        "TITLE:",
        "SIZE: m",
        "DEPENDS_ON: none",
        "TEXT:",
        "Files it may change:",
        "CRITERIA:",
    ] {
        assert!(block.contains(field), "missing {field}");
    }
    let words = block.lines().next().unwrap().splitn(5, '-').nth(4).unwrap();
    assert!(words.len() <= 40, "{words}");
    let text = &block[block.find("TEXT:").unwrap()..block.find("CRITERIA:").unwrap()];
    assert!(
        text.trim_end()
            .lines()
            .last()
            .unwrap()
            .starts_with("Pass when:")
    );
    let criteria: Vec<_> = block
        .lines()
        .filter(|l| l.starts_with(|c: char| c.is_ascii_digit()))
        .collect();
    assert!((2..=6).contains(&criteria.len()));
    for criterion in criteria {
        for word in ["Given", "When", "Then"] {
            assert!(criterion.contains(word), "{criterion}");
        }
    }
}

/// Given Go cgo, when its surface is read, then every root operation has a wrapper (F3).
#[test]
fn cgo_surface_has_synthesis_and_text() {
    let source = include_str!("../go/cgo/paulicgo.go");
    let header = include_str!("../capi/include/ricemath_pauli.h");
    for line in header
        .lines()
        .filter(|line| line.starts_with("int32_t rm_pauli_"))
    {
        let name = line
            .split("rm_pauli_")
            .nth(1)
            .unwrap()
            .split('(')
            .next()
            .unwrap();
        // The state functions have no Go wrapper yet: the Go module is not in the file list of their task.
        let state_only = [
            "state_work_len",
            "canonical_rows_len",
            "zero_state",
            "state_apply_gate",
            "state_apply_circuit",
            "measure_z",
            "measure_pauli",
            "expectation",
            "reset_z",
            "stabilizer_canonical_form",
            "states_equal",
        ];
        if name == "error_kind" || state_only.contains(&name) {
            continue;
        }
        assert!(
            source.contains(&format!("rm_pauli_{name}(")),
            "missing C wrapper: {name}"
        );
    }
    for name in ["SynthesisBound", "Synthesize", "ParsePauli", "WritePauli"] {
        assert!(source.contains(&format!("func {name}")), "missing {name}");
    }
}

/// Given function docs, when required examples are read, then each has an executable fence (F3).
#[test]
fn every_public_function_has_a_runnable_example() {
    let mut count = 0;
    let mut missing = Vec::new();
    for entry in std::fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/src")).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|ext| ext != "rs") {
            continue;
        }
        let source = std::fs::read_to_string(&path).unwrap();
        for (name, docs) in public_function_docs(&source) {
            count += 1;
            if !has_runnable_example(&docs) {
                missing.push(format!("{}::{name}", path.display()));
            }
        }
    }
    assert!(
        count >= ROOT_FUNCTIONS.len(),
        "public API scan must not be empty"
    );
    assert!(missing.is_empty(), "missing runnable examples: {missing:?}");
    assert!(
        include_str!("../docs/sverif/report.md")
            .lines()
            .any(|line| line.starts_with("| D6.3 | yes |"))
    );
}

/// Given fixture headers, when read, then each table names its independent route (F3).
#[test]
fn every_fixture_table_has_a_route_column() {
    for name in [
        "paulis.tsv",
        "tableaux.tsv",
        "gates.tsv",
        "ops.tsv",
        "text.tsv",
        "sizes.tsv",
    ] {
        assert!(
            common::Table::read(name)
                .columns
                .iter()
                .any(|c| c == "route"),
            "{name}"
        );
    }
}

fn matrix(function: &str) -> Vec<Vec<String>> {
    let text = include_str!("../tools/sverif/generated/surface_matrix.tsv");
    assert!(text.starts_with("# generator: tools/sverif/surface_matrix.py "));
    text.lines()
        .filter(|l| !l.starts_with('#'))
        .skip(1)
        .map(|l| l.split('\t').map(str::to_string).collect::<Vec<_>>())
        .filter(|f| f[0] == function)
        .collect()
}

fn gate_of(text: &str) -> Gate {
    let f: Vec<&str> = text.split_whitespace().collect();
    let q = |i: usize| f[i].parse::<usize>().unwrap();
    match f[0] {
        "H" => Gate::H(q(1)),
        "S" => Gate::S(q(1)),
        "SDG" => Gate::SDag(q(1)),
        "X" => Gate::X(q(1)),
        "Y" => Gate::Y(q(1)),
        "Z" => Gate::Z(q(1)),
        "CX" => Gate::Cx(q(1), q(2)),
        "CZ" => Gate::Cz(q(1), q(2)),
        "SWAP" => Gate::Swap(q(1), q(2)),
        other => panic!("unknown gate {other}"),
    }
}

/// Given 50 oracle inputs for each of ten operations, when the Rust core runs them, then every
/// result equals the route M text exactly. The C API line is PASS; the other three surfaces are
/// explicit prerequisites.
#[test]
fn cross_surface_matrix_core_surface_matches_exactly() {
    let start = std::time::Instant::now();
    for op in [
        "product",
        "commutes",
        "symplectic_inner_product",
        "weight",
        "parse_pauli",
        "conjugate",
        "compose",
        "inverse",
        "apply_circuit",
        "synthesis_bound",
    ] {
        let rows = matrix(op);
        assert_eq!(rows.len(), 50, "{op}: 50 inputs required");
        for f in rows {
            let got = match op {
                "product" => {
                    let (a, b) = pair(&f);
                    let mut o = OwnedPauli::identity(a.n);
                    let mut v = o.view_mut();
                    product(&a.view(), &b.view(), &mut v).unwrap();
                    pauli_text(&v)
                }
                "commutes" => {
                    let (a, b) = pair(&f);
                    commutes(&a.view(), &b.view()).unwrap().to_string()
                }
                "symplectic_inner_product" => {
                    let (a, b) = pair(&f);
                    symplectic_inner_product(&a.view(), &b.view())
                        .unwrap()
                        .to_string()
                }
                "weight" => weight(&OwnedPauli::parse(&f[2]).view()).to_string(),
                "parse_pauli" => pauli_text(&OwnedPauli::parse(&f[2]).view()),
                "conjugate" => {
                    let t = OwnedTableau::parse(&f[2]);
                    let p = OwnedPauli::parse(&f[3]);
                    let mut o = OwnedPauli::identity(t.n);
                    let mut v = o.view_mut();
                    conjugate(&t.view().unwrap(), &p.view(), &mut v).unwrap();
                    pauli_text(&v)
                }
                "compose" => {
                    let (a, b) = (OwnedTableau::parse(&f[2]), OwnedTableau::parse(&f[3]));
                    let mut o = OwnedTableau::identity(a.n);
                    let mut v = o.view_mut().unwrap();
                    compose(&a.view().unwrap(), &b.view().unwrap(), &mut v).unwrap();
                    tableau_text(&v)
                }
                "inverse" => {
                    let a = OwnedTableau::parse(&f[2]);
                    let mut o = OwnedTableau::identity(a.n);
                    let mut v = o.view_mut().unwrap();
                    inverse(&a.view().unwrap(), &mut v).unwrap();
                    tableau_text(&v)
                }
                "apply_circuit" => {
                    let n: usize = f[1].parse().unwrap();
                    let gates: Vec<Gate> = f[2].split(';').map(gate_of).collect();
                    let mut o = OwnedTableau::identity(n);
                    let mut v = o.view_mut().unwrap();
                    apply_circuit(&mut v, &gates).unwrap();
                    tableau_text(&v)
                }
                _ => synthesis_bound(f[1].parse().unwrap()).unwrap().to_string(),
            };
            assert_eq!(got, f[4], "{op}: {f:?}");
        }
    }
    assert!(start.elapsed().as_secs() < 60);
    check_surface_matrix_report();
}

/// The report names the passing surfaces with their tests; every surface names its test.
fn check_surface_matrix_report() {
    let report = include_str!("../docs/sverif/report.md");
    assert!(report.contains("surface matrix: Rust core PASS"));
    assert!(report.contains(
        "surface matrix: C API PASS (capi/tests/surface_matrix.rs surface_matrix_c_api_matches_exactly"
    ));
    assert!(report.contains(
        "surface matrix: Go cgo PASS (go/cgo/surface_matrix_test.go TestSurfaceMatrixGoCgoMatchesExactly"
    ));
    assert!(report.contains(
        "surface matrix: Python PASS (python/tests/test_surface_matrix.py test_surface_matrix_python_matches_exactly"
    ));
    assert!(report.contains(
        "surface matrix: MATLAB/Octave PASS (matlab/tests/test_surface_matrix.m test_surface_matrix"
    ));
}

/// Given the mutation report, when read, then it names scope, score, bar, commands and a reason
/// for every survivor.
#[test]
fn core_mutation_report_has_required_fields() {
    let text = include_str!("../docs/mutants/core-phase.md");
    for key in ["Scope:", "Score:", "Bar:", "Reproduce:", "Survivors:"] {
        assert!(text.lines().any(|l| l.starts_with(key)), "missing {key}");
    }
    let field = |key: &str| text.lines().find(|l| l.starts_with(key)).unwrap();
    assert!(field("Reproduce:").contains("cargo mutants"));
    let count: usize = field("Survivors:")["Survivors:".len()..]
        .trim()
        .parse()
        .unwrap();
    let rows: Vec<_> = text
        .lines()
        .filter(|l| l.starts_with("| SURVIVOR "))
        .collect();
    assert_eq!(rows.len(), count, "one reason row per survivor");
    for row in rows {
        assert!(
            row.split('|').nth(2).unwrap().trim().len() > 10,
            "reason: {row}"
        );
    }
}

/// Given a 32-bit target, when a 2^40 index is converted, then it is rejected, not truncated.
/// Given a 64-bit host with no i686 runner, then the report keeps D3.24 and D4.15 SKIPPED.
#[test]
fn large_index_conversion_rejects_or_stays_skipped() {
    #[cfg(target_pointer_width = "32")]
    assert!(usize::try_from(1u64 << 40).is_err());
    #[cfg(not(target_pointer_width = "32"))]
    {
        let report = include_str!("../docs/sverif/report.md");
        for id in ["D3.24", "D4.15"] {
            let row = report
                .lines()
                .find(|l| l.starts_with(&format!("| {id} |")))
                .unwrap();
            assert!(
                row.contains("| SKIPPED |") && row.contains("missing tool:"),
                "{row}"
            );
        }
    }
}

/// Given the D6.11 search pattern, when files are scanned, then the pattern text does not match itself and an injected path is found.
#[test]
fn machine_paths_search_excludes_itself_and_finds_injected() {
    let forbidden = [concat!("/ho", "me/"), concat!("/Us", "ers/")];
    let dod = include_str!("../docs/sverif/dod.md");
    assert!(dod.contains("/hom[e]/"), "D6.11 uses the bracketed pattern");
    for text in [dod, include_str!("../docs/sverif/report.md")] {
        for f in forbidden {
            assert!(!text.contains(f), "machine path {f} in docs");
        }
    }
    let injected = format!("see {}x/file", forbidden[0]);
    assert!(forbidden.iter().any(|f| injected.contains(f)));
}

// ---- Scope added since 2026-12-07: the state module (D1.16 to D7.14) ----

use ricemath_pauli::state::{
    State, canonical_rows_len, expectation, measure_pauli, measure_z, reset_z,
    stabilizer_canonical_form, state_work_len, states_equal, zero_state,
};

/// Test storage of one state.
struct St {
    n: usize,
    bits: Vec<u64>,
    signs: Vec<u64>,
}

impl St {
    fn zero(n: usize) -> Self {
        let mut s = Self {
            n,
            bits: vec![7; tableau_bits_len(n).unwrap()],
            signs: vec![7; tableau_signs_len(n).unwrap()],
        };
        zero_state(n, &mut s.bits[..], &mut s.signs[..]).unwrap();
        s
    }

    fn from_circuit(n: usize, text: &str) -> Self {
        let mut s = Self::zero(n);
        if text != "-" {
            let gates: Vec<Gate> = text.split(';').map(gate_of).collect();
            ricemath_pauli::state::apply_circuit(&mut s.state(), &gates).unwrap();
        }
        s
    }

    fn state(&mut self) -> State<&mut [u64]> {
        State::from_tableau(Tableau::new(self.n, &mut self.bits[..], &mut self.signs[..]).unwrap())
    }

    fn view(&self) -> State<&[u64]> {
        State::from_tableau(Tableau::new(self.n, &self.bits[..], &self.signs[..]).unwrap())
    }

    fn work(&self) -> Vec<u64> {
        vec![0; state_work_len(self.n).unwrap()]
    }

    fn canonical(&self) -> (Vec<u64>, Vec<u64>) {
        let mut rows = vec![0; canonical_rows_len(self.n).unwrap()];
        let mut signs = vec![0; self.n.div_ceil(64)];
        stabilizer_canonical_form(&self.view(), &mut rows, &mut signs).unwrap();
        (rows, signs)
    }

    fn is_symplectic(&self) -> bool {
        ricemath_pauli::is_symplectic(self.n, &self.bits).unwrap()
    }
}

/// A Hermitian string `+XZ..` or `-XZ..` as (n, phase, x words, z words).
fn herm(text: &str) -> (usize, Phase, Vec<u64>, Vec<u64>) {
    let (sign, letters) = text.split_at(1);
    let n = letters.len();
    let (mut x, mut z) = (vec![0u64; n.div_ceil(64)], vec![0u64; n.div_ceil(64)]);
    for (q, c) in letters.chars().enumerate() {
        x[q / 64] |= u64::from(c == 'X' || c == 'Y') << (q % 64);
        z[q / 64] |= u64::from(c == 'Z' || c == 'Y') << (q % 64);
    }
    let phase = if sign == "-" {
        Phase::MINUS_ONE
    } else {
        Phase::ONE
    };
    (n, phase, x, z)
}

fn z_on(n: usize, q: usize, minus: bool) -> String {
    let mut s = String::from(if minus { "-" } else { "+" });
    (0..n).for_each(|i| s.push(if i == q { 'Z' } else { 'I' }));
    s
}

/// Given the fresh state_expectation rows (route M group membership), when the crate runs them,
/// then expectation equals the value, measure_pauli is fixed exactly when it is not 0, and a
/// random outcome follows random_bit and is then repeated (D2.30, D2.31, D3.30, D4.17).
#[test]
fn fresh_state_expectation_and_measurement() {
    for f in points("state_expectation") {
        let n: usize = f[1].parse().unwrap();
        let (pn, phase, x, z) = herm(&f[3]);
        assert_eq!(pn, n);
        let p = Pauli::new(n, phase, &x[..], &z[..]).unwrap();
        let want: i8 = f[4].parse().unwrap();
        let st = St::from_circuit(n, &f[2]);
        let before = (st.bits.clone(), st.signs.clone());
        let mut work = st.work();
        assert_eq!(expectation(&st.view(), &p, &mut work), Ok(want), "{f:?}");
        assert_eq!((&st.bits, &st.signs), (&before.0, &before.1));
        for bit in [false, true] {
            let mut s = St::from_circuit(n, &f[2]);
            let m = measure_pauli(&mut s.state(), &p, bit, &mut work).unwrap();
            assert_eq!(m.random, want == 0, "{f:?}");
            assert_eq!(m.outcome, if want == 0 { bit } else { want < 0 }, "{f:?}");
            assert!(s.is_symplectic());
            let after = expectation(&s.view(), &p, &mut work).unwrap();
            assert_eq!(after, if m.outcome { -1 } else { 1 }, "{f:?}");
            let again = measure_pauli(&mut s.state(), &p, !bit, &mut work).unwrap();
            assert_eq!((again.outcome, again.random), (m.outcome, false), "{f:?}");
        }
    }
}

/// Given the fresh state_equal rows (route M), when states_equal runs, then it gives the value,
/// is symmetric and reflexive, and equal states have the same canonical form (D2.34, D4.19).
#[test]
fn fresh_state_equal_and_canonical_form() {
    let mut seen = [0usize; 2];
    for f in points("state_equal") {
        let n: usize = f[1].parse().unwrap();
        let (a, b) = (St::from_circuit(n, &f[2]), St::from_circuit(n, &f[3]));
        let mut work = a.work();
        let want = f[4] == "true";
        assert_eq!(states_equal(&a.view(), &b.view(), &mut work), Ok(want), "{f:?}");
        assert_eq!(states_equal(&b.view(), &a.view(), &mut work), Ok(want), "{f:?}");
        assert_eq!(states_equal(&a.view(), &a.view(), &mut work), Ok(true));
        assert_eq!(a.canonical() == b.canonical(), want, "{f:?}");
        seen[usize::from(want)] += 1;
    }
    assert!(seen[0] > 0 && seen[1] > 0, "both verdicts are drawn: {seen:?}");
}

/// Given n from 0 to 130 and the range ends, when the length functions run, then they follow the
/// stated formulas and reject 0 and above MAX_QUBITS (D2.35, D3.27).
#[test]
fn state_lengths_and_range_ends() {
    for n in 1..=130usize {
        let w = n.div_ceil(64);
        assert_eq!(state_work_len(n), Ok(4 * w));
        assert_eq!(canonical_rows_len(n), Ok(2 * n * w));
    }
    for n in [MAX_QUBITS] {
        assert!(state_work_len(n).is_ok() && canonical_rows_len(n).is_ok());
    }
    for n in [0, MAX_QUBITS + 1, usize::MAX] {
        assert!(state_work_len(n).is_err() && canonical_rows_len(n).is_err());
        let r = zero_state(n, &mut [0u64; 4][..], &mut [0u64; 1][..]);
        assert!(r.is_err());
    }
    for n in [1usize, 63, 64, 65] {
        let s = St::zero(n);
        assert!(s.is_symplectic());
        assert_eq!(s.view().n(), n);
    }
}

/// Given bad inputs, when each state function runs, then it returns an error and the state does
/// not change (D3.28); the identity strings give a fixed outcome and the sign (D3.29).
#[test]
fn state_errors_leave_state_and_identity_strings() {
    let n = 3;
    let mut s = St::from_circuit(n, "H 0;CX 0 1;S 2");
    let before = (s.bits.clone(), s.signs.clone());
    let mut work = s.work();
    assert!(measure_z(&mut s.state(), n, false, &mut work).is_err());
    assert!(reset_z(&mut s.state(), n, true, &mut work).is_err());
    assert!(measure_z(&mut s.state(), usize::MAX, true, &mut work).is_err());
    let short = work.len() - 1;
    assert!(matches!(
        measure_z(&mut s.state(), 0, false, &mut work[..short]),
        Err(Error::BufferTooSmall { .. })
    ));
    assert!(matches!(
        reset_z(&mut s.state(), 0, false, &mut work[..short]),
        Err(Error::BufferTooSmall { .. })
    ));
    let (_, _, x, z) = herm("+XXX");
    let imag = Pauli::new(n, Phase::I, &x[..], &z[..]).unwrap();
    let minus_imag = Pauli::new(n, Phase::MINUS_I, &x[..], &z[..]).unwrap();
    for p in [&imag, &minus_imag] {
        assert!(measure_pauli(&mut s.state(), p, false, &mut work).is_err());
        assert!(expectation(&s.view(), p, &mut work).is_err());
    }
    let (_, _, x2, z2) = herm("+XX");
    let two = Pauli::new(2, Phase::ONE, &x2[..], &z2[..]).unwrap();
    assert!(measure_pauli(&mut s.state(), &two, false, &mut work).is_err());
    assert!(expectation(&s.view(), &two, &mut work).is_err());
    assert_eq!((&s.bits, &s.signs), (&before.0, &before.1));
    for (text, want) in [("+III", 1i8), ("-III", -1)] {
        let (_, phase, x, z) = herm(text);
        let p = Pauli::new(n, phase, &x[..], &z[..]).unwrap();
        assert_eq!(expectation(&s.view(), &p, &mut work), Ok(want));
        let m = measure_pauli(&mut s.state(), &p, true, &mut work).unwrap();
        assert_eq!((m.outcome, m.random), (want < 0, false));
    }
    assert_eq!((&s.bits, &s.signs), (&before.0, &before.1));
}

/// Given seeded random circuits and measurements, when run, then measure_z equals measure_pauli
/// with Z on the qubit, reset_z leaves +Z on the qubit, rows stay symplectic and the canonical
/// form is idempotent (D2.32, D2.33, D4.18, D4.20).
#[test]
fn seeded_state_properties() {
    let mut next = seeded(0x5eed_2026_1226);
    for n in [1usize, 2, 5, 70] {
        let mut text = String::new();
        for i in 0..(4 * n + 6) {
            let a = next() as usize % n;
            let g = if n > 1 && i % 3 == 0 {
                let b = (a + 1 + next() as usize % (n - 1)) % n;
                format!("CX {a} {b}")
            } else {
                ["H", "S", "SDG", "X"][next() as usize % 4].to_string() + &format!(" {a}")
            };
            text.push_str(&g);
            text.push(';');
        }
        text.pop();
        for q in [0, n / 2, n - 1] {
            let bit = next() & 1 == 1;
            let (mut a, mut b, mut c) = (
                St::from_circuit(n, &text),
                St::from_circuit(n, &text),
                St::from_circuit(n, &text),
            );
            let mut work = a.work();
            let ma = measure_z(&mut a.state(), q, bit, &mut work).unwrap();
            let (_, _, x, z) = herm(&z_on(n, q, false));
            let pz = Pauli::new(n, Phase::ONE, &x[..], &z[..]).unwrap();
            let mb = measure_pauli(&mut b.state(), &pz, bit, &mut work).unwrap();
            assert_eq!(ma, mb);
            assert_eq!((&a.bits, &a.signs), (&b.bits, &b.signs));
            assert!(a.is_symplectic());
            assert_eq!(states_equal(&a.view(), &b.view(), &mut work), Ok(true));
            reset_z(&mut c.state(), q, bit, &mut work).unwrap();
            assert_eq!(expectation(&c.view(), &pz, &mut work), Ok(1));
            assert!(c.is_symplectic());
            let (rows, signs) = c.canonical();
            let (rows2, signs2) = c.canonical();
            assert_eq!((rows, signs), (rows2, signs2));
        }
        // Idempotence: the stabilizer rows of the form, as a new state, give the same form.
        let s = St::from_circuit(n, &text);
        let (rows, signs) = s.canonical();
        let w = n.div_ceil(64);
        let mut t = St::zero(n);
        let mut bits = t.bits.clone();
        bits[2 * w * n..].copy_from_slice(&rows);
        let mut sg = vec![0u64; t.signs.len()];
        for i in 0..n {
            if (signs[i / 64] >> (i % 64)) & 1 == 1 {
                let r = n + i;
                sg[r / 64] |= 1 << (r % 64);
            }
        }
        t.bits = bits;
        t.signs = sg;
        let mut work = s.work();
        assert_eq!(states_equal(&s.view(), &t.view(), &mut work), Ok(true));
        assert_eq!(t.canonical(), s.canonical());
    }
}

/// Given the C header, the wasm exports and the Python package, when the names are read, then the
/// state operations of D5.23 appear on each surface that is checked here.
#[test]
fn state_names_on_binding_surfaces() {
    let header = include_str!("../capi/include/ricemath_pauli.h");
    for name in [
        "rm_pauli_state_work_len",
        "rm_pauli_zero_state",
        "rm_pauli_measure_z",
        "rm_pauli_measure_pauli",
        "rm_pauli_expectation",
        "rm_pauli_reset_z",
        "rm_pauli_states_equal",
    ] {
        assert!(header.contains(name), "C header lacks {name}");
    }
    let wasm = include_str!("../wasm/js/pauli.d.ts");
    let py = include_str!("../python/pyrmathpauli/__init__.pyi");
    for (text, names) in [
        (wasm, ["measureZ", "expectation", "resetZ"]),
        (py, ["measure_z", "expectation", "reset_z"]),
    ] {
        for name in names {
            assert!(text.contains(name), "a surface lacks {name}");
        }
    }
}
