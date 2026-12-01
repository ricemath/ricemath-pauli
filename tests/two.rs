//! Replay of two-qubit gates (routes O and M), exact route S, and route P group laws.
#[expect(
    dead_code,
    elided_lifetimes_in_paths,
    clippy::cast_possible_truncation,
    reason = "lint standard v1 baseline: refactory clears it"
)]
mod common;

use common::{OwnedTableau, Table, tableau_text};
use ricemath_pauli::two::{apply_cx, apply_cz, apply_swap};
use ricemath_pauli::{Error, Gate, Tableau};

fn apply<S: AsRef<[u64]> + AsMut<[u64]>>(t: &mut Tableau<S>, gate: Gate) -> Result<(), Error> {
    match gate {
        Gate::Cx(a, b) => apply_cx(t, a, b),
        Gate::Cz(a, b) => apply_cz(t, a, b),
        Gate::Swap(a, b) => apply_swap(t, a, b),
        g => panic!("unexpected gate {g:?}"),
    }
}

#[test]
fn gates_replay() {
    let report = common::replay(
        "gates.tsv",
        common::gate_named(&["CX", "CZ", "SWAP"]),
        "o",
        |r| {
            let mut t = r.tableau("tableau");
            let mut v = t.view_mut()?;
            apply(&mut v, r.gate("gate"))?;
            Ok(tableau_text(&v))
        },
    );
    assert_eq!((report.rows, report.error_rows), (4348, 4));
}

fn after(t: &OwnedTableau, gates: &[Gate]) -> String {
    let mut out = t.clone();
    let mut v = out.view_mut().unwrap();
    for &gate in gates {
        apply(&mut v, gate).unwrap();
    }
    tableau_text(&v)
}

fn check_laws(t: &OwnedTableau, pairs: impl Iterator<Item = (usize, usize)>) {
    let start = tableau_text(&t.view().unwrap());
    for (a, b) in pairs {
        for gate in [Gate::Cx(a, b), Gate::Cz(a, b), Gate::Swap(a, b)] {
            assert_eq!(after(t, &[gate, gate]), start, "{gate:?}");
        }
        assert_eq!(after(t, &[Gate::Cz(a, b)]), after(t, &[Gate::Cz(b, a)]));
        assert_eq!(
            after(t, &[Gate::Cx(a, b), Gate::Cx(b, a), Gate::Cx(a, b)]),
            after(t, &[Gate::Swap(a, b)])
        );
    }
}

#[test]
fn group_laws() {
    let table = Table::read("tableaux.tsv");
    let mut count = 0;
    for r in table
        .each()
        .filter(|r| r.get("symplectic") == "true" && r.usize("n") >= 2)
        .take(200)
    {
        let t = r.tableau("tableau");
        check_laws(
            &t,
            (0..t.n).flat_map(|a| (0..t.n).filter(move |&b| a != b).map(move |b| (a, b))),
        );
        count += 1;
    }
    assert_eq!(count, 200);
}

#[test]
fn word_boundary_laws() {
    let table = Table::read("tableaux.tsv");
    for n in [64, 65, 129] {
        let r = table
            .each()
            .find(|r| r.usize("n") == n && r.get("symplectic") == "true")
            .unwrap();
        let t = r.tableau("tableau");
        check_laws(
            &t,
            [(0, n - 1), (n - 1, 0), (63, n - 1)]
                .into_iter()
                .filter(|&(a, b)| a != b),
        );
    }
}

#[test]
fn invalid_gates_leave_tableau_unchanged() {
    for n in [1, 2, 64, 65, 129] {
        let mut t = OwnedTableau::identity(n);
        let mut v = t.view_mut().unwrap();
        let start = tableau_text(&v);
        for (a, b) in [
            (0, 0),
            (n - 1, n - 1),
            (0, n),
            (n, 0),
            (usize::MAX, 0),
            (0, usize::MAX),
        ] {
            for gate in [Gate::Cx(a, b), Gate::Cz(a, b), Gate::Swap(a, b)] {
                assert!(matches!(
                    apply(&mut v, gate),
                    Err(Error::InvalidInput { .. })
                ));
                assert_eq!(tableau_text(&v), start, "{gate:?}");
            }
        }
    }
}

// Exact one-qubit letter conjugation supplies the other gates in route S circuits.
fn single_letters(t: &mut OwnedTableau, gate: Gate) {
    let q = match gate {
        Gate::H(q) | Gate::S(q) | Gate::SDag(q) | Gate::X(q) | Gate::Y(q) | Gate::Z(q) => q,
        g => panic!("expected single-qubit gate {g:?}"),
    };
    let rows: Vec<String> = (0..2 * t.n)
        .map(|r| {
            let mut letters: Vec<char> = common::pauli_text(&t.view().unwrap().row(r).unwrap())
                .chars()
                .collect();
            let old = letters[q + 1];
            let (new, minus) = match (gate, old) {
                (Gate::H(_), 'X') => ('Z', false),
                (Gate::H(_), 'Z') => ('X', false),
                (Gate::H(_), 'Y') => ('Y', true),
                (Gate::S(_) | Gate::SDag(_), 'X') => ('Y', matches!(gate, Gate::SDag(_))),
                (Gate::S(_) | Gate::SDag(_), 'Y') => ('X', matches!(gate, Gate::S(_))),
                (Gate::X(_), 'Y' | 'Z') | (Gate::Y(_), 'X' | 'Z') | (Gate::Z(_), 'X' | 'Y') => {
                    (old, true)
                }
                _ => (old, false),
            };
            letters[q + 1] = new;
            if minus {
                letters[0] = if letters[0] == '+' { '-' } else { '+' };
            }
            letters.into_iter().collect()
        })
        .collect();
    *t = OwnedTableau::parse(&rows.join(","));
}

#[test]
fn exact_sympy_circuits_replay() {
    let report = common::replay(
        "tableaux.tsv",
        |r| {
            r.get("route").contains('S')
                && r.get("symplectic") == "true"
                && r.get("circuit") != "-"
                && r.usize("n") >= 2
                && r.circuit("circuit")
                    .iter()
                    .any(|g| matches!(g, Gate::Cx(..) | Gate::Cz(..) | Gate::Swap(..)))
        },
        "tableau",
        |r| {
            let mut t = OwnedTableau::identity(r.usize("n"));
            let mut two_count = 0;
            for gate in r.circuit("circuit") {
                match gate {
                    Gate::Cx(..) | Gate::Cz(..) | Gate::Swap(..) => {
                        apply(&mut t.view_mut()?, gate)?;
                        two_count += 1;
                    }
                    _ => single_letters(&mut t, gate),
                }
            }
            assert!(two_count > 0);
            Ok(tableau_text(&t.view()?))
        },
    );
    assert!(report.rows > 0);
    assert_eq!(report.error_rows, 0);
}
