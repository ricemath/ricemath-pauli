//! Replay and identity tests for the square-root gates (`SQRT_X`, `SQRT_Y` and their adjoints).

mod common;

use common::{OwnedTableau, Table, tableau_text};
use ricemath_pauli::single::{
    apply_h, apply_s, apply_s_dag, apply_sqrt_x, apply_sqrt_x_dag, apply_sqrt_y, apply_sqrt_y_dag,
    apply_x,
};
use ricemath_pauli::{Error, Tableau};

const DATA: &str = include_str!("data/sqrt_gates.tsv");

fn func<S: AsRef<[u64]> + AsMut<[u64]>>(
    name: &str,
    t: &mut Tableau<S>,
    q: usize,
) -> Result<(), Error> {
    match name {
        "apply_sqrt_x" => apply_sqrt_x(t, q),
        "apply_sqrt_x_dag" => apply_sqrt_x_dag(t, q),
        "apply_sqrt_y" => apply_sqrt_y(t, q),
        "apply_sqrt_y_dag" => apply_sqrt_y_dag(t, q),
        _ => panic!("unknown function {name}"),
    }
}

/// Route O, S and M rows of `tests/data/sqrt_gates.tsv`; ERROR rows give `InvalidInput`.
#[test]
fn sqrt_gate_rows_match() {
    let (mut rows, mut errors, mut not_possible) = (0, 0, 0);
    for line in DATA.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let f: Vec<&str> = line.split('\t').collect();
        assert_eq!(f.len(), 6, "bad row {line:?}");
        // A number larger than `usize::MAX` on this system: the row is not possible here.
        let Ok(q) = f[2].parse::<usize>() else {
            assert!(f[2].bytes().all(|b| b.is_ascii_digit()), "{line}");
            not_possible += 1;
            continue;
        };
        let mut t = OwnedTableau::parse(f[3]);
        assert_eq!(t.n.to_string(), f[1]);
        let mut v = t.view_mut().unwrap();
        let got = func(f[0], &mut v, q);
        if f[4] == "ERROR" {
            assert!(
                matches!(got, Err(Error::InvalidInput { name: "q", .. })),
                "{line}"
            );
            assert_eq!(tableau_text(&v), f[3], "changed: {line}");
            errors += 1;
        } else {
            got.unwrap();
            assert_eq!(tableau_text(&v), f[4], "{line}");
        }
        rows += 1;
    }
    assert_eq!(rows + not_possible, 60);
    if usize::BITS == 64 {
        assert_eq!((rows, errors, not_possible), (60, 8, 0));
    }
}

fn run(start: &OwnedTableau, steps: &[(&str, usize)]) -> String {
    let mut t = start.clone();
    let mut v = t.view_mut().unwrap();
    for &(name, q) in steps {
        match name {
            "H" => apply_h(&mut v, q),
            "S" => apply_s(&mut v, q),
            "SDG" => apply_s_dag(&mut v, q),
            "X" => apply_x(&mut v, q),
            other => func(other, &mut v, q),
        }
        .unwrap();
    }
    tableau_text(&v)
}

/// Route P: identities on the 24 tableaux of one qubit.
#[test]
fn sqrt_gate_identities() {
    let table = Table::read("tableaux.tsv");
    let mut count = 0;
    for r in table.each().filter(|r| r.get("id").starts_with("c1-")) {
        let t = r.tableau("tableau");
        let start = tableau_text(&t.view().unwrap());
        let same = |a: &[(&str, usize)], b: &[(&str, usize)]| {
            assert_eq!(run(&t, a), run(&t, b), "{a:?} {b:?}: {}", r.line());
        };
        same(&[("apply_sqrt_x", 0)], &[("H", 0), ("S", 0), ("H", 0)]);
        same(
            &[("apply_sqrt_x_dag", 0)],
            &[("H", 0), ("SDG", 0), ("H", 0)],
        );
        same(&[("apply_sqrt_y", 0)], &[("H", 0), ("X", 0)]);
        same(&[("apply_sqrt_y_dag", 0)], &[("X", 0), ("H", 0)]);
        same(&[("apply_sqrt_x", 0), ("apply_sqrt_x_dag", 0)], &[]);
        same(&[("apply_sqrt_x_dag", 0), ("apply_sqrt_x", 0)], &[]);
        same(&[("apply_sqrt_y", 0), ("apply_sqrt_y_dag", 0)], &[]);
        same(&[("apply_sqrt_y_dag", 0), ("apply_sqrt_y", 0)], &[]);
        assert_eq!(run(&t, &[]), start);
        count += 1;
    }
    assert_eq!(count, 24);
}
