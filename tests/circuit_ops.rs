//! Exact reference replay and route P for inversion and inverse-pair cancellation.

#[expect(
    dead_code,
    elided_lifetimes_in_paths,
    clippy::cast_possible_truncation,
    reason = "shared fixture helpers retain the repository lint baseline"
)]
mod common;

use common::{parse_circuit, tableau_text};
use ricemath_pauli::circuit::{apply_circuit, cancel_inverse_pairs, invert_circuit};
use ricemath_pauli::{Error, Gate};

#[test]
fn generated_rows_match_and_errors_preserve_storage() {
    let mut counts = [0; 3];
    for line in include_str!("data/circuit_ops.tsv").lines().skip(2) {
        let fields: Vec<_> = line.split('\t').collect();
        let [function, n, circuit, expected, route] = fields.as_slice() else {
            panic!("bad reference row: {line}");
        };
        let n = n.parse().unwrap();
        let mut gates = parse_circuit(circuit);
        let before = gates.clone();
        let mut out = vec![Gate::Z(0); gates.len()];
        let original_out = out.clone();
        let result = match *function {
            "invert_circuit" => {
                counts[0] += 1;
                invert_circuit(n, &gates, &mut out).map(|()| out.clone())
            }
            "cancel_inverse_pairs" => {
                counts[1] += 1;
                cancel_inverse_pairs(n, &mut gates).map(|m| gates[..m].to_vec())
            }
            _ => panic!("unknown function"),
        };
        if *expected == "ERROR" {
            counts[2] += 1;
            assert!(matches!(
                result,
                Err(Error::InvalidInput { name: "gate", .. })
            ));
            assert_eq!(gates, before, "{line}");
            assert_eq!(out, original_out, "{line}");
        } else {
            assert!(route.contains('M'));
            assert_eq!(result.unwrap(), parse_circuit(expected), "{line}");
        }
    }
    assert_eq!(counts, [17, 43, 5]);
}

#[test]
fn inverse_checks_gates_before_exact_output_size() {
    for len in [0, 2] {
        let mut out = vec![Gate::Y(0); len];
        let before = out.clone();
        assert_eq!(
            invert_circuit(1, &[Gate::H(0)], &mut out),
            Err(Error::SizeMismatch {
                name: "out",
                expected: 1,
                found: len
            })
        );
        assert_eq!(out, before);
        assert!(matches!(
            invert_circuit(1, &[Gate::H(1)], &mut out),
            Err(Error::InvalidInput { name: "gate", .. })
        ));
        assert_eq!(out, before);
    }
    invert_circuit(0, &[], &mut []).unwrap();
    assert_eq!(cancel_inverse_pairs(0, &mut []), Ok(0));
}

#[test]
fn route_p_roundtrip_equivalence_and_idempotence_on_fixture_starts() {
    let table = common::Table::read("tableaux.tsv");
    let starts = table.each().filter(|r| r.get("id").starts_with('c'));
    for r in starts.filter(|r| r.usize("n") <= 4).step_by(97) {
        let gates = r.circuit("circuit");
        let n = r.usize("n");
        let mut start = r.tableau("tableau");
        let original = tableau_text(&start.view().unwrap());
        let mut inverse = vec![Gate::H(0); gates.len()];
        invert_circuit(n, &gates, &mut inverse).unwrap();
        let mut twice = vec![Gate::H(0); gates.len()];
        invert_circuit(n, &inverse, &mut twice).unwrap();
        assert_eq!(twice, gates);
        apply_circuit(&mut start.view_mut().unwrap(), &gates).unwrap();
        let after = tableau_text(&start.view().unwrap());
        apply_circuit(&mut start.view_mut().unwrap(), &inverse).unwrap();
        assert_eq!(tableau_text(&start.view().unwrap()), original);
        let mut reduced = gates.clone();
        let m = cancel_inverse_pairs(n, &mut reduced).unwrap();
        reduced.truncate(m);
        let once = reduced.clone();
        assert_eq!(cancel_inverse_pairs(n, &mut reduced), Ok(m));
        assert_eq!(reduced, once);
        apply_circuit(&mut start.view_mut().unwrap(), &reduced).unwrap();
        assert_eq!(tableau_text(&start.view().unwrap()), after);
    }
}
