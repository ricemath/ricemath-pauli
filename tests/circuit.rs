//! Replay and route P tests for one gate and a gate list on a tableau.

mod common;

use common::{OwnedTableau, tableau_text};
use ricemath_pauli::circuit::{apply_circuit, apply_gate};
use ricemath_pauli::{Error, Gate};

#[test]
fn apply_gate_replays_every_gate_row() {
    let r = common::replay("gates.tsv", common::all, "o", |r| {
        let mut t = r.tableau("tableau");
        let mut v = t.view_mut()?;
        apply_gate(&mut v, r.gate("gate"))?;
        Ok(tableau_text(&v))
    });
    // On a system where `usize` is 64 bits every row runs. On a 32-bit system the rows with a
    // number larger than `usize::MAX` (the qubit 2^40) are not possible and are counted apart;
    // the other rows still run.
    assert_eq!(r.rows + r.not_possible, 21476);
    assert!(r.rows > 0 && r.error_rows <= 8);
    if usize::BITS == 64 {
        assert_eq!((r.rows, r.error_rows, r.not_possible), (21476, 8, 0));
    }
}

#[test]
fn apply_circuit_rebuilds_circuit_tableaux() {
    let r = common::replay(
        "tableaux.tsv",
        |r| r.get("id").starts_with('c'),
        "tableau",
        |r| {
            let mut t = OwnedTableau::identity(r.usize("n"));
            let mut v = t.view_mut()?;
            apply_circuit(&mut v, &r.circuit("circuit"))?;
            Ok(tableau_text(&v))
        },
    );
    assert_eq!((r.rows, r.error_rows), (12112, 0));
}

/// Route P: the error of a bad gate, including one at the end of the list, leaves the text.
#[test]
fn bad_gate_and_empty_list_leave_tableau_unchanged() {
    for n in [1usize, 2, 64, 65, 129] {
        let mut t = OwnedTableau::identity(n);
        let mut v = t.view_mut().unwrap();
        let start = tableau_text(&v);

        let err = apply_circuit(&mut v, &[Gate::H(n)]);
        assert!(matches!(err, Err(Error::InvalidInput { name: "gate", .. })));
        assert_eq!(tableau_text(&v), start, "only a bad gate");

        let err = apply_circuit(&mut v, &[Gate::H(0), Gate::S(0), Gate::H(n)]);
        assert!(matches!(err, Err(Error::InvalidInput { name: "gate", .. })));
        assert_eq!(tableau_text(&v), start, "bad gate last");

        let err = apply_circuit(&mut v, &[Gate::Cx(0, 0), Gate::H(n)]);
        assert!(matches!(
            err,
            Err(Error::InvalidInput {
                name: "gate",
                reason: "the two qubits of a two-qubit gate must differ",
            })
        ));
        assert_eq!(tableau_text(&v), start, "first bad gate");

        apply_circuit(&mut v, &[]).unwrap();
        assert_eq!(tableau_text(&v), start, "empty list");

        apply_gate(&mut v, Gate::H(0)).unwrap();
        let changed = tableau_text(&v);
        assert_ne!(changed, start);
        apply_circuit(&mut v, &[]).unwrap();
        assert_eq!(tableau_text(&v), changed, "empty list after a gate");
    }
}

/// Route P: a circuit is the same tableau as each gate applied in time order.
#[test]
fn apply_circuit_matches_apply_gate_in_order() {
    let table = common::Table::read("tableaux.tsv");
    let mut count = 0usize;
    for r in table
        .each()
        .filter(|r| r.get("id").starts_with('c') && r.fits())
    {
        let n = r.usize("n");
        let gates = r.circuit("circuit");
        let mut by_list = OwnedTableau::identity(n);
        let mut list_view = by_list.view_mut().unwrap();
        apply_circuit(&mut list_view, &gates).unwrap();
        let mut by_gate = OwnedTableau::identity(n);
        let mut gate_view = by_gate.view_mut().unwrap();
        for &gate in &gates {
            apply_gate(&mut gate_view, gate).unwrap();
        }
        assert_eq!(
            tableau_text(&gate_view),
            tableau_text(&list_view),
            "{}",
            r.line()
        );
        count += 1;
    }
    if usize::BITS == 64 {
        assert_eq!(count, 12112);
    } else {
        assert!(count > 0);
    }
}
