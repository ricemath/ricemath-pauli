//! Tests of the module `tableau` (seed): the replay of `tableaux.tsv` and `sizes.tsv`, and the
//! properties of route P.

#[expect(
    dead_code,
    elided_lifetimes_in_paths,
    clippy::cast_possible_truncation,
    reason = "lint standard v1 baseline: refactory clears it"
)]
mod common;

use common::{OwnedTableau, Table, all, function, replay, tableau_text};
use ricemath_pauli::tableau::{is_symplectic, tableau_bits_len, tableau_signs_len};
use ricemath_pauli::{Error, Tableau};

#[test]
fn is_symplectic_replays() {
    let r = replay("tableaux.tsv", all, "symplectic", |r| {
        let t = r.tableau("tableau");
        is_symplectic(t.n, &t.bits).map(|s| s.to_string())
    });
    assert_eq!((r.rows, r.error_rows), (12256, 0));
}

/// `Tableau::new` accepts exactly the symplectic rows, and its rows are the rows of the text.
#[test]
fn new_agrees_and_rows_are_kept() {
    let r = replay("tableaux.tsv", all, "symplectic", |r| {
        let owned = r.tableau("tableau");
        match owned.view() {
            Ok(t) => {
                assert_eq!(tableau_text(&t), r.get("tableau"));
                Ok("true".to_string())
            }
            Err(Error::NotSymplectic) => Ok("false".to_string()),
            Err(e) => Err(e),
        }
    });
    assert_eq!(r.rows, 12256);
}

#[test]
fn sizes_replay() {
    let r = replay("sizes.tsv", function("tableau_bits_len"), "o", |r| {
        tableau_bits_len(r.usize("n")).map(|v| v.to_string())
    });
    assert_eq!((r.rows, r.error_rows), (10, 2));
    let r = replay("sizes.tsv", function("tableau_signs_len"), "o", |r| {
        tableau_signs_len(r.usize("n")).map(|v| v.to_string())
    });
    assert_eq!((r.rows, r.error_rows), (10, 2));
}

/// Route P: the identity of the crate is the identity text, and it is the first tableau of the
/// enumeration of 1 and 2 qubits (circuit `-`).
#[test]
fn identity_is_the_empty_circuit() {
    for r in Table::read("tableaux.tsv").each() {
        if r.get("circuit") == "-" && r.get("id").starts_with('c') {
            let n = r.usize("n");
            let mut owned = OwnedTableau::identity(n);
            let t = Tableau::identity(n, &mut owned.bits[..], &mut owned.signs[..]).unwrap();
            assert_eq!(tableau_text(&t), r.get("tableau"));
        }
    }
    for n in [1, 63, 64, 65, 200] {
        let want = OwnedTableau::identity(n);
        let mut bits = vec![u64::MAX; want.bits.len()];
        let mut signs = vec![u64::MAX; want.signs.len()];
        let t = Tableau::identity(n, &mut bits[..], &mut signs[..]).unwrap();
        assert_eq!(tableau_text(&t), tableau_text(&want.view().unwrap()));
    }
}

/// Route P: the group orders. The fixtures hold 24 tableaux of 1 qubit and 11520 of 2 qubits
/// (the Clifford groups modulo phase), all different.
#[test]
fn group_orders() {
    let t = Table::read("tableaux.tsv");
    for (prefix, count) in [("c1-", 24), ("c2-", 11520)] {
        let mut texts: Vec<&str> = t
            .each()
            .filter(|r| r.get("id").starts_with(prefix))
            .map(|r| r.get("tableau"))
            .collect();
        assert_eq!(texts.len(), count);
        texts.sort_unstable();
        texts.dedup();
        assert_eq!(texts.len(), count);
    }
}

#[test]
fn row_and_storage_errors() {
    let mut owned = OwnedTableau::identity(2);
    assert!(owned.view().unwrap().row(4).is_err());
    owned.signs[0] = 1 << 4;
    assert!(matches!(
        owned.view(),
        Err(Error::InvalidInput { name: "signs", .. })
    ));
    assert!(matches!(
        is_symplectic(2, &owned.bits[..7]),
        Err(Error::SizeMismatch { name: "bits", .. })
    ));
    assert!(is_symplectic(0, &[]).is_err());
}
