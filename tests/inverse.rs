//! Tests of `inverse`: the replay of the `inverse` rows of `ops.tsv` and the properties of route P.

#[expect(
    dead_code,
    elided_lifetimes_in_paths,
    clippy::cast_possible_truncation,
    reason = "lint standard v1 baseline: refactory clears it"
)]
mod common;

use common::{OwnedTableau, Table, tableau_text};
use ricemath_pauli::Error;
use ricemath_pauli::inverse::inverse;

/// The text of `inverse(t)`.
fn inverted(t: &OwnedTableau) -> String {
    let mut out = OwnedTableau::identity(t.n);
    let mut v = out.view_mut().expect("identity is symplectic");
    inverse(&t.view().expect("fixture tableau"), &mut v).expect("same n");
    tableau_text(&v)
}

#[test]
fn inverse_replays() {
    let r = common::replay("ops.tsv", common::function("inverse"), "o", |r| {
        let a = r.tableau("a");
        let mut out = OwnedTableau::identity(a.n);
        let mut v = out.view_mut()?;
        inverse(&a.view()?, &mut v)?;
        Ok(tableau_text(&v))
    });
    assert_eq!((r.rows, r.error_rows), (839, 0));
}

/// Route P: `inverse(inverse(t))` is `t` on every `inverse` row of `ops.tsv`.
#[test]
fn inverse_twice_is_the_tableau() {
    for r in Table::read("ops.tsv").each() {
        if r.get("function") != "inverse" {
            continue;
        }
        let t = r.tableau("a");
        let once = OwnedTableau::parse(&inverted(&t));
        assert_eq!(inverted(&once), r.get("a"), "{}", r.line());
    }
}

/// Route P: the inverse of the identity is the identity, including across a word boundary.
#[test]
fn inverse_of_identity_is_identity() {
    for n in [1, 64, 65] {
        let id = OwnedTableau::identity(n);
        assert_eq!(inverted(&id), tableau_text(&id.view().unwrap()));
    }
}

/// Route P: the inverses of the 24 tableaux `c1-*` are those 24 texts again.
#[test]
fn inverses_of_one_qubit_tableaux_stay_in_the_24() {
    let table = Table::read("tableaux.tsv");
    let mut originals: Vec<&str> = table
        .each()
        .filter(|r| r.get("id").starts_with("c1-"))
        .map(|r| r.get("tableau"))
        .collect();
    assert_eq!(originals.len(), 24);
    let mut inverses: Vec<String> = table
        .each()
        .filter(|r| r.get("id").starts_with("c1-"))
        .map(|r| inverted(&r.tableau("tableau")))
        .collect();
    originals.sort_unstable();
    inverses.sort();
    assert_eq!(inverses, originals);
}

/// Route P: `out` of another `n` is [`Error::SizeMismatch`] and is left unchanged.
#[test]
fn size_mismatch_is_rejected() {
    for (n, m) in [(1, 2), (64, 65)] {
        let t = OwnedTableau::identity(n);
        let mut out = OwnedTableau::identity(m);
        let before = tableau_text(&out.view().unwrap());
        {
            let view = t.view().unwrap();
            let mut out_view = out.view_mut().unwrap();
            assert!(matches!(
                inverse(&view, &mut out_view),
                Err(Error::SizeMismatch { .. })
            ));
        }
        assert_eq!(tableau_text(&out.view().unwrap()), before);
    }
}
