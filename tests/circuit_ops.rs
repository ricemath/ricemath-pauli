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
    for line in include_str!("data/circuit_ops.tsv").lines().skip(2) {
        // A number larger than `usize::MAX` on this system: the row is not possible here.
        if line
            .split(|c: char| !c.is_ascii_digit())
            .filter(|d| !d.is_empty())
            .any(|d| d.parse::<usize>().is_err())
        {
            continue;
        }
        let fields: Vec<_> = line.split('\t').collect();
        let [function, n, circuit, expected, _route] = fields.as_slice() else {
            panic!("bad reference row: {line}");
        };
        let n = n.parse().unwrap();
        let mut gates = parse_circuit(circuit);
        let before = gates.clone();
        let mut out = vec![Gate::Z(0); gates.len()];
        let result = if *function == "invert_circuit" {
            invert_circuit(n, &gates, &mut out).map(|()| out.clone())
        } else {
            assert_eq!(*function, "cancel_inverse_pairs");
            cancel_inverse_pairs(n, &mut gates).map(|m| gates[..m].to_vec())
        };
        if *expected == "ERROR" {
            assert_eq!(result.err(), before.iter().find_map(|g| g.check(n).err()));
            assert_eq!(gates, before, "{line}");
            assert_eq!(out, vec![Gate::Z(0); before.len()], "{line}");
        } else {
            assert_eq!(result.unwrap(), parse_circuit(expected), "{line}");
        }
    }
}
#[test]
fn inverse_checks_gates_before_exact_output_size() {
    for len in [0, 2] {
        let mut out = vec![Gate::Y(0); len];
        let before = out.clone();
        let error = invert_circuit(1, &[Gate::H(0)], &mut out).unwrap_err();
        assert!(matches!(error, Error::SizeMismatch {
            name: "out", expected: 1, found
        } if found == len));
        assert_eq!(out, before);
        assert_eq!(
            invert_circuit(1, &[Gate::H(1)], &mut out),
            Gate::H(1).check(1)
        );
        assert_eq!(out, before);
    }
    invert_circuit(0, &[], &mut []).unwrap();
    assert_eq!(cancel_inverse_pairs(0, &mut []), Ok(0));
}
#[test]
fn route_p_roundtrip_equivalence_and_idempotence_on_fixture_starts() {
    let table = include_str!("fixtures/tableaux.tsv");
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
