//! Checks of the fixture files themselves: every function of the plan has rows, every gate of
//! the gate set has rows, the hard cases are there, and each row names its routes.

#[expect(
    dead_code,
    elided_lifetimes_in_paths,
    clippy::cast_possible_truncation,
    reason = "lint standard v1 baseline: refactory clears it"
)]
mod common;

use common::Table;

fn values(file: &str, column: &str) -> Vec<String> {
    let t = Table::read(file);
    let mut v: Vec<String> = t.each().map(|r| r.get(column).to_string()).collect();
    v.sort();
    v.dedup();
    v
}

#[test]
fn every_function_of_the_plan_has_rows() {
    assert_eq!(
        values("paulis.tsv", "function"),
        [
            "commutes",
            "product",
            "support",
            "symplectic_inner_product",
            "weight"
        ]
    );
    assert_eq!(
        values("sizes.tsv", "function"),
        [
            "synthesis_bound",
            "tableau_bits_len",
            "tableau_signs_len",
            "words"
        ]
    );
    assert_eq!(
        values("text.tsv", "function"),
        ["parse_pauli", "parse_tableau"]
    );
    assert_eq!(
        values("ops.tsv", "function"),
        ["compose", "conjugate", "inverse"]
    );
    let t = Table::read("gates.tsv");
    let mut names: Vec<&str> = t
        .each()
        .map(|r| r.get("gate").split(' ').next().unwrap_or(""))
        .collect();
    names.sort_unstable();
    names.dedup();
    assert_eq!(names, ["CX", "CZ", "H", "S", "SDG", "SWAP", "X", "Y", "Z"]);
}

/// Each row names its routes: `O` (numpy) for every row of at most 4 qubits in `paulis.tsv`
/// (product rows) and in the tableaux with a circuit of 1 to 3 qubits; `M` (or `S`) elsewhere.
#[test]
fn routes_are_named() {
    let t = Table::read("paulis.tsv");
    for r in t.each() {
        let route = r.get("route");
        assert!(!route.is_empty() && route.chars().all(|c| "OMS".contains(c)));
        let small = r.get("n").parse::<usize>().is_ok_and(|n| n <= 4);
        if r.get("function") == "product" && small {
            assert!(route.contains('O') && route.contains('S'), "{}", r.line());
        }
    }
    let t = Table::read("tableaux.tsv");
    for r in t.each() {
        let n = r.usize("n");
        if r.get("id").starts_with('c') && n <= 3 {
            assert!(r.get("route").contains('O'), "{}", r.line());
        }
        if r.get("id").starts_with("c1-") {
            assert_eq!(r.get("route"), "OMS");
        }
    }
}

/// The hard cases of `PLAN.md`: strings across a word boundary (63, 64, 65, 127, 128, 129
/// qubits), all-Y strings of 1000 qubits, tableaux of 64, 65 and 129 qubits, and tableaux that
/// are not symplectic.
#[test]
fn the_hard_cases_have_rows() {
    let ns = values("paulis.tsv", "n");
    for n in ["63", "64", "65", "127", "128", "129", "1000"] {
        assert!(ns.iter().any(|v| v == n), "paulis.tsv: no row with n = {n}");
    }
    let t = Table::read("paulis.tsv");
    assert!(t.each().any(|r| r.get("n") == "1000"
        && r.get("a").ends_with(&"Y".repeat(1000))
        && r.get("function") == "product"));
    let ns = values("tableaux.tsv", "n");
    for n in ["64", "65", "129"] {
        assert!(
            ns.iter().any(|v| v == n),
            "tableaux.tsv: no row with n = {n}"
        );
    }
    let t = Table::read("tableaux.tsv");
    assert_eq!(
        t.each().filter(|r| r.get("symplectic") == "false").count(),
        132
    );
}
