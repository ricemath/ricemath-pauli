//! Replay and group-law tests for conjugation and composition (routes O, S, M and P).
#[expect(
    dead_code,
    elided_lifetimes_in_paths,
    clippy::cast_possible_truncation,
    reason = "lint standard v1 baseline: refactory clears it"
)]
mod common;

use common::{OwnedPauli, OwnedTableau, Table, function, pauli_text, replay, tableau_text};
use ricemath_pauli::compose::{compose, conjugate};
use ricemath_pauli::pauli::product;
use ricemath_pauli::{Error, Phase};
use std::collections::{BTreeMap, BTreeSet};

#[test]
fn conjugate_replays() {
    let r = replay("ops.tsv", function("conjugate"), "o", |r| {
        let t = r.tableau("a");
        let p = r.pauli("b");
        let mut out = OwnedPauli::identity(t.n);
        let mut v = out.view_mut();
        conjugate(&t.view()?, &p.view(), &mut v)?;
        Ok(pauli_text(&v))
    });
    assert_eq!((r.rows, r.error_rows), (1300, 1));
}

#[test]
fn compose_replays() {
    let r = replay("ops.tsv", function("compose"), "o", |r| {
        let a = r.tableau("a");
        let b = r.tableau("b");
        let mut out = OwnedTableau::identity(a.n);
        let mut v = out.view_mut()?;
        compose(&a.view()?, &b.view()?, &mut v)?;
        Ok(tableau_text(&v))
    });
    assert_eq!((r.rows, r.error_rows), (1490, 1));
}

#[test]
fn conjugation_preserves_products() {
    let table = Table::read("ops.tsv");
    let mut groups: BTreeMap<&str, Vec<OwnedPauli>> = BTreeMap::new();
    for r in table.each().filter(function("conjugate")) {
        if r.get("o") != common::ERROR {
            groups.entry(r.get("a")).or_default().push(r.pauli("b"));
        }
    }
    let mut checked = 0;
    for (text, inputs) in groups {
        let t = OwnedTableau::parse(text);
        let t = t.view().unwrap();
        for (i, p) in inputs.iter().enumerate() {
            let q = &inputs[(i + 1) % inputs.len()];
            let mut pq = OwnedPauli::identity(t.n());
            let mut pq = pq.view_mut();
            product(&p.view(), &q.view(), &mut pq).unwrap();
            let mut lhs = OwnedPauli::identity(t.n());
            let mut lhs = lhs.view_mut();
            conjugate(&t, &pq, &mut lhs).unwrap();
            let mut cp = OwnedPauli::identity(t.n());
            let mut cp = cp.view_mut();
            let mut cq = OwnedPauli::identity(t.n());
            let mut cq = cq.view_mut();
            conjugate(&t, &p.view(), &mut cp).unwrap();
            conjugate(&t, &q.view(), &mut cq).unwrap();
            let mut rhs = OwnedPauli::identity(t.n());
            let mut rhs = rhs.view_mut();
            product(&cp, &cq, &mut rhs).unwrap();
            assert_eq!(lhs, rhs, "tableau {text}, pair {i}");
            checked += 1;
        }
    }
    assert_eq!(checked, 1299);
}

#[test]
fn composition_has_two_sided_identity() {
    let table = Table::read("ops.tsv");
    let rows: Vec<_> = table
        .each()
        .filter(function("compose"))
        .filter(|r| r.get("o") != common::ERROR)
        .take(100)
        .collect();
    assert_eq!(rows.len(), 100);
    for r in rows {
        let a = r.tableau("a");
        let identity = OwnedTableau::identity(a.n);
        // Start from nontrivial signs so composition must replace them, too.
        let mut out = a.clone();
        let mut v = out.view_mut().unwrap();
        compose(&a.view().unwrap(), &identity.view().unwrap(), &mut v).unwrap();
        assert_eq!(tableau_text(&v), r.get("a"));
        compose(&identity.view().unwrap(), &a.view().unwrap(), &mut v).unwrap();
        assert_eq!(tableau_text(&v), r.get("a"));
    }
}

#[test]
fn one_qubit_composition_closes_on_all_24_tableaux() {
    let table = Table::read("ops.tsv");
    let rows: Vec<_> = table
        .each()
        .filter(function("compose"))
        .filter(|r| r.get("o") != common::ERROR && r.tableau("a").n == 1)
        .collect();
    let tableaux: BTreeSet<_> = rows.iter().map(|r| r.get("a")).collect();
    let pairs: BTreeSet<_> = rows.iter().map(|r| (r.get("a"), r.get("b"))).collect();
    assert_eq!(tableaux.len(), 24);
    assert_eq!(pairs.len(), 576);
    for r in rows {
        let a = r.tableau("a");
        let b = r.tableau("b");
        let mut out = OwnedTableau::identity(1);
        let mut v = out.view_mut().unwrap();
        compose(&a.view().unwrap(), &b.view().unwrap(), &mut v).unwrap();
        assert!(tableaux.contains(tableau_text(&v).as_str()));
    }
}

#[test]
fn size_errors_preserve_output() {
    let a = OwnedTableau::identity(1);
    let b = OwnedTableau::identity(2);
    let p = OwnedPauli::identity(1);
    let q = OwnedPauli::identity(2);
    for (input, n, name) in [(&q, 1, "p"), (&p, 2, "out")] {
        let mut out = OwnedPauli::identity(n);
        out.phase = Phase::MINUS_I;
        out.x[0] = 1;
        let mut v = out.view_mut();
        let before = pauli_text(&v);
        assert_eq!(
            conjugate(&a.view().unwrap(), &input.view(), &mut v),
            Err(Error::SizeMismatch {
                name,
                expected: 1,
                found: 2
            })
        );
        assert_eq!(pauli_text(&v), before);
    }
    for (second, n, name) in [(&b, 1, "second"), (&a, 2, "out")] {
        let mut out = OwnedTableau::identity(n);
        out.signs[0] = 1;
        let mut v = out.view_mut().unwrap();
        let before = tableau_text(&v);
        assert_eq!(
            compose(&a.view().unwrap(), &second.view().unwrap(), &mut v),
            Err(Error::SizeMismatch {
                name,
                expected: 1,
                found: 2
            })
        );
        assert_eq!(tableau_text(&v), before);
    }
}
