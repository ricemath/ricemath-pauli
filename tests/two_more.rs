//! CY, ISWAP and `ISWAP_DAG` on a tableau: the rows of `data/two_more.tsv` and the route P identities.

#[expect(
    dead_code,
    elided_lifetimes_in_paths,
    clippy::cast_possible_truncation,
    reason = "the shared helpers: this test file uses a part of them"
)]
mod common;

use common::{ERROR, OwnedTableau, Table, parse_circuit, tableau_text};
use ricemath_pauli::{Error, Gate, Tableau, circuit, two};

const DATA: &str = include_str!("data/two_more.tsv");
const NAMES: [&str; 3] = ["apply_cy", "apply_iswap", "apply_iswap_dag"];

fn apply(name: &str, t: &mut Tableau<&mut [u64]>, a: usize, b: usize) -> Result<(), Error> {
    match name {
        "apply_cy" => two::apply_cy(t, a, b),
        "apply_iswap" => two::apply_iswap(t, a, b),
        "apply_iswap_dag" => two::apply_iswap_dag(t, a, b),
        _ => panic!("unknown function {name}"),
    }
}

/// The text of the tableau after the function.
fn after(name: &str, start: &OwnedTableau, a: usize, b: usize) -> String {
    let mut t = start.clone();
    let mut view = t.view_mut().unwrap();
    apply(name, &mut view, a, b).unwrap();
    tableau_text(&view)
}

/// The text of the tableau after a gate list.
fn after_gates(start: &OwnedTableau, gates: &[Gate]) -> String {
    let mut t = start.clone();
    let mut view = t.view_mut().unwrap();
    for &g in gates {
        circuit::apply_gate(&mut view, g).unwrap();
    }
    tableau_text(&view)
}

/// The header list of a function, with qubit 0 as `a` and qubit 1 as `b`.
fn equal_list(name: &str) -> Vec<Gate> {
    let prefix = format!("# equal: {name} ");
    let list = DATA
        .lines()
        .find_map(|l| l.strip_prefix(prefix.as_str()))
        .unwrap_or_else(|| panic!("no equal list for {name}"));
    parse_circuit(list)
}

/// 60 tableaux of 2 qubits, spread over the whole group.
fn two_qubit_tableaux() -> Vec<OwnedTableau> {
    let table = Table::read("tableaux.tsv");
    let out: Vec<OwnedTableau> = table
        .each()
        .filter(|r| r.get("id").starts_with("c2-"))
        .step_by(192)
        .map(|r| r.tableau("tableau"))
        .collect();
    assert_eq!(out.len(), 60);
    out
}

#[test]
fn data_rows_match() {
    let mut lines = DATA.lines().filter(|l| !l.starts_with('#'));
    assert_eq!(lines.next(), Some("function\tn\ta\tb\ttableau\to\troute"));
    let mut counts = [0usize; 3];
    let mut errors = 0;
    for line in lines {
        let f: Vec<&str> = line.split('\t').collect();
        assert_eq!(f.len(), 7);
        let name = f[0];
        counts[NAMES.iter().position(|&v| v == name).unwrap()] += 1;
        let n: usize = f[1].parse().unwrap();
        let a = usize::try_from(f[2].parse::<u64>().unwrap()).unwrap_or(usize::MAX);
        let b = usize::try_from(f[3].parse::<u64>().unwrap()).unwrap_or(usize::MAX);
        let start = OwnedTableau::parse(f[4]);
        assert_eq!(start.n, n);
        let mut t = start.clone();
        let mut view = t.view_mut().unwrap();
        let got = apply(name, &mut view, a, b);
        if f[5] == ERROR {
            errors += 1;
            assert!(
                matches!(got, Err(Error::InvalidInput { .. })),
                "{name} {n} {a} {b}: {got:?}"
            );
            assert_eq!(t, start, "{name} {n} {a} {b}: changed on error");
        } else {
            assert_eq!(got, Ok(()), "{name} {n} {a} {b}");
            assert_eq!(tableau_text(&view), f[5], "{name} {n} {a} {b}");
        }
    }
    assert_eq!(counts, [18, 18, 18]);
    assert_eq!(errors, 9);
}

#[test]
fn each_gate_equals_its_header_list() {
    for name in NAMES {
        let list = equal_list(name);
        for start in two_qubit_tableaux() {
            assert_eq!(
                after(name, &start, 0, 1),
                after_gates(&start, &list),
                "{name}"
            );
        }
    }
}

#[test]
fn identities() {
    for start in two_qubit_tableaux() {
        for (a, b) in [(0, 1), (1, 0)] {
            let mut t = start.clone();
            let mut view = t.view_mut().unwrap();
            two::apply_iswap(&mut view, a, b).unwrap();
            two::apply_iswap_dag(&mut view, a, b).unwrap();
            assert_eq!(t, start);

            let mut view = t.view_mut().unwrap();
            two::apply_cy(&mut view, a, b).unwrap();
            two::apply_cy(&mut view, a, b).unwrap();
            assert_eq!(t, start);

            let list = [Gate::SDag(b), Gate::Cx(a, b), Gate::S(b)];
            assert_eq!(after("apply_cy", &start, a, b), after_gates(&start, &list));
        }
    }
}
