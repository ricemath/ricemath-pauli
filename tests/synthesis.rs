//! Replay and property tests for Clifford synthesis (routes O, S and P).

#[expect(
    dead_code,
    elided_lifetimes_in_paths,
    clippy::cast_possible_truncation,
    reason = "lint standard v1 baseline: refactory clears it"
)]
mod common;

use common::OwnedTableau;
use ricemath_pauli::circuit::apply_circuit;
use ricemath_pauli::synthesis::{synthesis_bound, synthesize};
use ricemath_pauli::{Error, Gate};

#[test]
fn synthesis_bound_replays_sizes() {
    let r = common::replay("sizes.tsv", common::function("synthesis_bound"), "o", |r| {
        synthesis_bound(r.usize("n")).map(|v| v.to_string())
    });
    assert_eq!((r.rows, r.error_rows), (10, 2));
}

#[test]
fn synthesize_rebuilds_tableaux_and_leaves_the_identity() {
    let r = common::replay(
        "tableaux.tsv",
        |r| r.get("id").starts_with('c'),
        "tableau",
        |r| {
            let n = r.usize("n");
            let src = r.tableau("tableau");
            let t = src.view()?;
            let mut work = OwnedTableau::identity(n);
            let mut w = work.view_mut()?;
            let bound = synthesis_bound(n)?;
            let mut gates = vec![Gate::H(0); bound];
            let m = synthesize(&t, &mut w, &mut gates)?;
            assert!(m <= bound, "{}", r.get("id"));
            assert!(gates[m..].iter().all(|g| *g == Gate::H(0)));
            assert_eq!(common::tableau_text(&t), r.get("tableau"));
            let ident = OwnedTableau::identity(n);
            assert_eq!(w.bits(), ident.bits.as_slice(), "{}", r.get("id"));
            assert_eq!(w.signs(), ident.signs.as_slice(), "{}", r.get("id"));
            let mut rebuilt = OwnedTableau::identity(n);
            let mut v = rebuilt.view_mut()?;
            apply_circuit(&mut v, &gates[..m])?;
            Ok(common::tableau_text(&v))
        },
    );
    assert_eq!((r.rows, r.error_rows), (12112, 0));
}

/// The generator's largest counts: 5 gates on 1 qubit and 15 on 2 qubits.
#[test]
fn largest_counts_are_5_and_15() {
    let table = common::Table::read("tableaux.tsv");
    let mut max1 = 0usize;
    let mut max2 = 0usize;
    for r in table.each() {
        let id = r.get("id");
        let slot = if id.starts_with("c1-") {
            &mut max1
        } else if id.starts_with("c2-") {
            &mut max2
        } else {
            continue;
        };
        let n = r.usize("n");
        let src = r.tableau("tableau");
        let t = src.view().unwrap();
        let mut work = OwnedTableau::identity(n);
        let mut w = work.view_mut().unwrap();
        let bound = synthesis_bound(n).unwrap();
        let mut gates = vec![Gate::H(0); bound];
        let m = synthesize(&t, &mut w, &mut gates).unwrap();
        assert!(m <= bound, "{id}");
        *slot = (*slot).max(m);
    }
    assert_eq!((max1, max2), (5, 15));
}

#[test]
fn short_gate_list_is_buffer_too_small() {
    let table = common::Table::read("tableaux.tsv");
    let r = table
        .each()
        .find(|r| r.get("id").starts_with("c1-"))
        .unwrap();
    let n = r.usize("n");
    let src = r.tableau("tableau");
    let t = src.view().unwrap();
    let mut owned = OwnedTableau::identity(n);
    let before_bits = owned.bits.clone();
    let before_signs = owned.signs.clone();
    let mut work = owned.view_mut().unwrap();
    let needed = synthesis_bound(n).unwrap();
    let mut gates = vec![Gate::X(0); needed - 1];
    let err = synthesize(&t, &mut work, &mut gates).unwrap_err();
    assert_eq!(
        err,
        Error::BufferTooSmall {
            needed,
            found: needed - 1,
        }
    );
    assert!(gates.iter().all(|g| *g == Gate::X(0)));
    assert_eq!(work.bits(), before_bits.as_slice());
    assert_eq!(work.signs(), before_signs.as_slice());
}

#[test]
fn work_of_another_n_is_size_mismatch() {
    let table = common::Table::read("tableaux.tsv");
    let r = table
        .each()
        .find(|r| r.get("id").starts_with("c1-"))
        .unwrap();
    assert_eq!(r.usize("n"), 1);
    let src = r.tableau("tableau");
    let t = src.view().unwrap();
    let mut owned = OwnedTableau::identity(2);
    let before_bits = owned.bits.clone();
    let before_signs = owned.signs.clone();
    let mut work = owned.view_mut().unwrap();
    let mut gates = vec![Gate::H(0); synthesis_bound(1).unwrap()];
    let err = synthesize(&t, &mut work, &mut gates).unwrap_err();
    assert_eq!(
        err,
        Error::SizeMismatch {
            name: "work",
            expected: 1,
            found: 2,
        }
    );
    assert_eq!(work.bits(), before_bits.as_slice());
    assert_eq!(work.signs(), before_signs.as_slice());
    assert!(gates.iter().all(|g| *g == Gate::H(0)));
}

#[test]
fn identity_overwrites_used_scratch_without_writing_gates() {
    let src = OwnedTableau::identity(2);
    let t = src.view().unwrap();
    let mut owned = OwnedTableau::identity(2);
    let mut work = owned.view_mut().unwrap();
    apply_circuit(&mut work, &[Gate::H(0), Gate::Y(1)]).unwrap();
    assert_ne!(work.bits(), t.bits());
    assert_ne!(work.signs(), t.signs());
    let mut gates = vec![Gate::Swap(0, 1); synthesis_bound(2).unwrap()];
    assert_eq!(synthesize(&t, &mut work, &mut gates), Ok(0));
    assert_eq!(work.bits(), t.bits());
    assert_eq!(work.signs(), t.signs());
    assert!(gates.iter().all(|g| *g == Gate::Swap(0, 1)));
}
