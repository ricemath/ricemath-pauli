//! Replay and algebraic tests for the six single-qubit tableau gates.

#[expect(
    dead_code,
    elided_lifetimes_in_paths,
    clippy::cast_possible_truncation,
    reason = "lint standard v1 baseline: refactory clears it"
)]
mod common;

use common::{OwnedTableau, Table, tableau_text};
use ricemath_pauli::single::{apply_h, apply_s, apply_s_dag, apply_x, apply_y, apply_z};
use ricemath_pauli::{Error, Gate, Tableau};

fn apply<S: AsRef<[u64]> + AsMut<[u64]>>(t: &mut Tableau<S>, gate: Gate) -> Result<(), Error> {
    match gate {
        Gate::H(q) => apply_h(t, q),
        Gate::S(q) => apply_s(t, q),
        Gate::SDag(q) => apply_s_dag(t, q),
        Gate::X(q) => apply_x(t, q),
        Gate::Y(q) => apply_y(t, q),
        Gate::Z(q) => apply_z(t, q),
        g => panic!("{g:?}"),
    }
}

fn after(start: &OwnedTableau, gates: &[Gate]) -> String {
    let mut t = start.clone();
    let mut v = t.view_mut().unwrap();
    for &gate in gates {
        apply(&mut v, gate).unwrap();
    }
    tableau_text(&v)
}

#[test]
fn single_qubit_gates_replay() {
    let r = common::replay(
        "gates.tsv",
        common::gate_named(&["H", "S", "SDG", "X", "Y", "Z"]),
        "o",
        |r| {
            let mut t = r.tableau("tableau");
            let mut v = t.view_mut()?;
            apply(&mut v, r.gate("gate"))?;
            Ok(tableau_text(&v))
        },
    );
    assert_eq!((r.rows, r.error_rows), (5908, 4));
}

/// Route P: the inverse and conjugation identities hold on valid fixture tableaux.
#[test]
fn single_qubit_group_laws() {
    let table = Table::read("tableaux.tsv");
    let mut count = 0;
    for r in table
        .each()
        .filter(|r| r.get("symplectic") == "true")
        .take(200)
    {
        let t = r.tableau("tableau");
        let start = tableau_text(&t.view().unwrap());
        for q in 0..t.n {
            for pair in [
                [Gate::H(q), Gate::H(q)],
                [Gate::S(q), Gate::SDag(q)],
                [Gate::SDag(q), Gate::S(q)],
                [Gate::X(q), Gate::X(q)],
                [Gate::Y(q), Gate::Y(q)],
                [Gate::Z(q), Gate::Z(q)],
            ] {
                assert_eq!(after(&t, &pair), start, "{pair:?}: {}", r.line());
            }
            assert_eq!(
                after(&t, &[Gate::S(q), Gate::S(q)]),
                after(&t, &[Gate::Z(q)])
            );
            assert_eq!(
                after(&t, &[Gate::H(q), Gate::S(q), Gate::S(q), Gate::H(q)]),
                after(&t, &[Gate::X(q)])
            );
        }
        count += 1;
    }
    assert_eq!(count, 200);
}

#[test]
fn invalid_qubits_leave_tableau_unchanged() {
    let table = Table::read("tableaux.tsv");
    for r in table
        .each()
        .filter(|r| r.get("symplectic") == "true")
        .take(200)
    {
        let start = r.tableau("tableau");
        for q in [start.n, usize::MAX] {
            for gate in [
                Gate::H(q),
                Gate::S(q),
                Gate::SDag(q),
                Gate::X(q),
                Gate::Y(q),
                Gate::Z(q),
            ] {
                let mut t = start.clone();
                let mut v = t.view_mut().unwrap();
                let text = tableau_text(&v);
                assert!(matches!(
                    apply(&mut v, gate),
                    Err(Error::InvalidInput { name: "q", .. })
                ));
                assert_eq!(tableau_text(&v), text);
                assert_eq!(t, start);
            }
        }
    }
}

/// Route S: reproduce the one-qubit circuits checked by exact sympy matrices.
#[test]
fn one_qubit_sympy_circuits_replay() {
    let table = Table::read("tableaux.tsv");
    let mut count = 0;
    for r in table
        .each()
        .filter(|r| r.get("id").starts_with("c1-") && r.get("route").contains('S'))
    {
        let mut bits = [0u64; 4];
        let mut signs = [0u64; 1];
        let mut t = Tableau::identity(1, &mut bits[..], &mut signs[..]).unwrap();
        for gate in r.circuit("circuit") {
            apply(&mut t, gate).unwrap();
        }
        assert_eq!(tableau_text(&t), r.get("tableau"), "{}", r.line());
        count += 1;
    }
    assert_eq!(count, 24);
}
