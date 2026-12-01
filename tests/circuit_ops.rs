//! Exact reference replay and route P for inversion and inverse-pair cancellation.

use ricemath_pauli::circuit::{apply_circuit, cancel_inverse_pairs, invert_circuit};
use ricemath_pauli::tableau_text::parse_tableau;
use ricemath_pauli::{Error, Gate};

fn parse_circuit(text: &str) -> Vec<Gate> {
    text.split(';')
        .filter(|s| *s != "-")
        .map(|s| {
            let f: Vec<_> = s.split_whitespace().collect();
            let a = f[1].parse().unwrap();
            match f[0] {
                "H" => Gate::H(a),
                "S" => Gate::S(a),
                "SDG" => Gate::SDag(a),
                "X" => Gate::X(a),
                "Y" => Gate::Y(a),
                "Z" => Gate::Z(a),
                "CX" => Gate::Cx(a, f[2].parse().unwrap()),
                "CZ" => Gate::Cz(a, f[2].parse().unwrap()),
                "SWAP" => Gate::Swap(a, f[2].parse().unwrap()),
                _ => panic!("bad gate"),
            }
        })
        .collect()
}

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
            assert!(n > 4 || route.contains('O'));
            assert!(n > 2 || route.contains('S'));
            if *function == "cancel_inverse_pairs" {
                let once = gates.clone();
                let m = result.as_ref().unwrap().len();
                assert_eq!(cancel_inverse_pairs(n, &mut gates[..m]), Ok(m));
                assert_eq!(gates, once);
            }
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
    let table = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/tableaux.tsv"
    ))
    .unwrap();
    let starts = table.lines().filter(|s| s.starts_with('c')).step_by(97);
    for line in starts {
        let f: Vec<_> = line.split('\t').collect();
        let n: usize = f[1].parse().unwrap();
        if n > 4 {
            continue;
        }
        let gates = parse_circuit(f[2]);
        let mut bits = vec![0; 4 * n];
        let mut signs = [0];
        let mut start = parse_tableau(f[3], &mut bits, &mut signs).unwrap();
        let original = start.to_string();
        let mut inverse = vec![Gate::H(0); gates.len()];
        invert_circuit(n, &gates, &mut inverse).unwrap();
        let mut twice = vec![Gate::H(0); gates.len()];
        invert_circuit(n, &inverse, &mut twice).unwrap();
        assert_eq!(twice, gates);
        apply_circuit(&mut start, &gates).unwrap();
        let after = start.to_string();
        apply_circuit(&mut start, &inverse).unwrap();
        assert_eq!(start.to_string(), original);
        let mut reduced = gates.clone();
        let m = cancel_inverse_pairs(n, &mut reduced).unwrap();
        reduced.truncate(m);
        let once = reduced.clone();
        assert_eq!(cancel_inverse_pairs(n, &mut reduced), Ok(m));
        assert_eq!(reduced, once);
        apply_circuit(&mut start, &reduced).unwrap();
        assert_eq!(start.to_string(), after);
    }
}
