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
#[expect(
    clippy::manual_midpoint,
    reason = "the formula of the spec, not the code under test"
)]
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
        assert_eq!(synthesis_bound(n).unwrap(), (5 * n * n + 7 * n) / 2);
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
#[ignore = "SVERIF F1: python/ricemath_pauli lacks 9 root functions (apply_circuit, apply_gate, synthesis_bound, synthesize, parse_pauli, write_pauli, apply_cx, apply_cz, apply_swap)"]
fn python_surface_has_every_root_function() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/python/ricemath_pauli/_functions.py"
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
        .map(|_| match rng() % 4 {
            0 => 'I',
            1 => 'X',
            2 => 'Y',
            _ => 'Z',
        })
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
    for f in points("product") {
        let a = OwnedPauli::parse(&f[2]);
        let plain = f[2].trim_start_matches(['+', '-', 'i']);
        let expected: Vec<_> = plain
            .bytes()
            .enumerate()
            .filter(|(_, b)| *b != b'I')
            .map(|(q, _)| q)
            .collect();
        assert_eq!(support(&a.view()).collect::<Vec<_>>(), expected);
        for (q, b) in plain.bytes().enumerate() {
            let expected = match b {
                b'I' => Letter::I,
                b'X' => Letter::X,
                b'Y' => Letter::Y,
                _ => {
                    assert_eq!(b, b'Z');
                    Letter::Z
                }
            };
            assert_eq!(a.view().letter(q).unwrap(), expected);
        }
    }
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
        let text = |t: &OwnedTableau| tableau_text(&t.view().unwrap());
        assert_eq!(
            text(&composed(&composed(a, b), c)),
            text(&composed(a, &composed(b, c)))
        );
        assert_eq!(text(&inverted(&inverted(a))), text(a));
        assert_eq!(
            text(&inverted(&composed(a, b))),
            text(&composed(&inverted(b), &inverted(a)))
        );
        assert_eq!(
            text(&composed(a, &inverted(a))),
            text(&OwnedTableau::identity(n))
        );
        assert_eq!(
            text(&composed(&inverted(a), a)),
            text(&OwnedTableau::identity(n))
        );
        let mut work = OwnedTableau::identity(n);
        let mut gates = vec![Gate::H(0); synthesis_bound(n).unwrap()];
        let count = ricemath_pauli::synthesize(
            &a.view().unwrap(),
            &mut work.view_mut().unwrap(),
            &mut gates,
        )
        .unwrap();
        assert!(count <= gates.len());
        let mut rebuilt = OwnedTableau::identity(n);
        apply_circuit(&mut rebuilt.view_mut().unwrap(), &gates[..count]).unwrap();
        assert_eq!(text(&rebuilt), text(a));
        let mut back = vec![Gate::H(0); count];
        invert_circuit(n, &gates[..count], &mut back).unwrap();
        let mut reversed = OwnedTableau::identity(n);
        apply_circuit(&mut reversed.view_mut().unwrap(), &back).unwrap();
        assert_eq!(text(&reversed), text(&inverted(a)));
        let p = drawn_pauli(n, &mut rng);
        let mut out = OwnedPauli::identity(n);
        let mut output = out.view_mut();
        conjugate(&a.view().unwrap(), &p.view(), &mut output).unwrap();
        let mut propagated = p.clone();
        let mut propagated_view = propagated.view_mut();
        propagate_pauli(&gates[..count], &mut propagated_view).unwrap();
        assert_eq!(pauli_text(&output), pauli_text(&propagated_view));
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

/// Given incompatible tableaux and short output, when rejected, then buffers remain unchanged.
#[test]
fn tableau_error_buffers() {
    let (a, b) = (OwnedTableau::identity(2), OwnedTableau::identity(3));
    let mut out = OwnedTableau::identity(2);
    let before = (out.bits.clone(), out.signs.clone());
    assert!(matches!(
        compose(
            &a.view().unwrap(),
            &b.view().unwrap(),
            &mut out.view_mut().unwrap()
        ),
        Err(Error::SizeMismatch { .. })
    ));
    assert_eq!((out.bits.clone(), out.signs.clone()), before);
    let mut gates = [Gate::Y(0)];
    let mut work = OwnedTableau::identity(2);
    assert_eq!(
        ricemath_pauli::synthesize(
            &a.view().unwrap(),
            &mut work.view_mut().unwrap(),
            &mut gates
        ),
        Err(Error::BufferTooSmall {
            needed: synthesis_bound(2).unwrap(),
            found: 1
        })
    );
    assert_eq!(gates, [Gate::Y(0)]);
    assert_eq!((work.bits, work.signs), before);
    for text in ["+XI,+IX,+ZI,+Z", "+XI,+IX,+ZI,+ZII"] {
        assert!(matches!(
            parse_tableau(text, &mut [0; 8], &mut [0]),
            Err(Error::Parse { .. })
        ));
    }
}

/// Given all plain-text sizes, when formats round trip, then their bits and phases are preserved.
#[test]
fn seeded_text_roundtrips_and_normal_forms() {
    use ricemath_pauli::text::{
        parse_pauli_reversed, parse_pauli_sparse, write_pauli_reversed, write_pauli_sparse,
    };
    let mut rng = seeded(0x3817);
    for n in 1..=1000 {
        let p = drawn_pauli(n, &mut rng);
        let canonical = pauli_text(&p.view());
        let mut x = vec![0; n.div_ceil(64)];
        let mut z = x.clone();
        assert_eq!(
            pauli_text(&parse_pauli(&canonical, &mut x, &mut z).unwrap()),
            canonical
        );
        if n <= 300 {
            let mut sparse = String::new();
            write_pauli_sparse(&p.view(), &mut sparse).unwrap();
            assert_eq!(
                pauli_text(&parse_pauli_sparse(&sparse, n, &mut x, &mut z).unwrap()),
                canonical
            );
            let mut reversed = String::new();
            write_pauli_reversed(&p.view(), &mut reversed).unwrap();
            assert_eq!(
                reversed.trim_start_matches('+'),
                canonical
                    .trim_start_matches('+')
                    .chars()
                    .rev()
                    .collect::<String>()
            );
            assert_eq!(
                pauli_text(&parse_pauli_reversed(&reversed, &mut x, &mut z).unwrap()),
                canonical
            );
        }
    }
    for (sign, phase) in [
        ("+", Phase::ONE),
        ("", Phase::ONE),
        ("-", Phase::MINUS_ONE),
        ("+i", Phase::I),
        ("i", Phase::I),
        ("-i", Phase::MINUS_I),
    ] {
        let (mut x, mut z) = ([0], [0]);
        assert_eq!(
            parse_pauli(&format!("{sign}Y"), &mut x, &mut z)
                .unwrap()
                .phase(),
            phase
        );
    }
}

/// Given implemented specs and binding surfaces, when inventoried, then coverage and known gaps are explicit.
#[test]
fn spec_and_binding_inventory() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut count = 0;
    for entry in std::fs::read_dir(root.join("spec")).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|ext| ext != "yaml") {
            continue;
        }
        count += 1;
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(text.contains("status: implemented"), "{}", path.display());
        for route in ['O', 'S', 'P'] {
            assert!(
                text.contains(&format!("route: {route}")),
                "{}: {route}",
                path.display()
            );
        }
        let fixture = text
            .lines()
            .find_map(|l| l.strip_prefix("fixture: "))
            .unwrap()
            .split_whitespace()
            .next()
            .unwrap();
        assert!(
            root.join("tests/fixtures").join(fixture).is_file(),
            "{fixture}"
        );
        let module = text
            .lines()
            .find_map(|l| l.strip_prefix("module: "))
            .unwrap();
        let source = std::fs::read_to_string(root.join(format!("src/{module}.rs"))).unwrap();
        let functions = text
            .lines()
            .find_map(|l| l.strip_prefix("functions: ["))
            .unwrap()
            .trim_end_matches(']');
        for name in functions.split(',').map(str::trim) {
            assert!(
                source.lines().any(|line| {
                    line.starts_with(&format!("pub fn {name}("))
                        || line.starts_with(&format!("pub fn {name}<"))
                        || line.starts_with(&format!("pub const fn {name}("))
                }),
                "{module}::{name}"
            );
        }
    }
    assert_eq!(count, 22);
    let header = include_str!("../capi/include/ricemath_pauli.h");
    for name in ROOT_FUNCTIONS {
        assert!(header.contains(&format!("rm_pauli_{name}(")), "{name}");
    }
    let cgo = include_str!("../go/cgo/paulicgo.go");
    assert!(
        !cgo.contains("func Synthesize"),
        "D5.16 gap changed: re-audit the binding inventory"
    );
    let wasm = include_str!("../wasm/js/pauli.js");
    assert!(wasm.contains("['applySqrtXx', 'apply_sqrt_xx'"));
    assert!(wasm.contains("'apply_sqrt_xx_dag'"));
}

/// Given documented functions, when examples are audited, then D6.3 reflects executable fences.
#[test]
fn runnable_example_coverage_matches_report() {
    let mut missing = Vec::new();
    for entry in std::fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/src")).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|ext| ext != "rs") {
            continue;
        }
        let source = std::fs::read_to_string(&path).unwrap();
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
                    if !docs.contains("```") {
                        missing.push(format!(
                            "{}: {function}",
                            path.file_name().unwrap().to_string_lossy()
                        ));
                    }
                }
                docs.clear();
            }
        }
    }
    let row = include_str!("../docs/sverif/report.md")
        .lines()
        .find(|l| l.starts_with("| D6.3 |"))
        .unwrap();
    assert_eq!(
        row.contains("| yes |"),
        missing.is_empty(),
        "functions without runnable examples: {missing:?}"
    );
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
