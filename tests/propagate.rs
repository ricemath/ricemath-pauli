//! Exact generated references and circuit propagation properties (route P).
use ricemath_pauli::circuit::{apply_circuit, propagate_pauli, propagate_pauli_back};
use ricemath_pauli::{Gate, Pauli, Phase, Tableau, commutes, conjugate, weight};
fn circuit(s: &str) -> Vec<Gate> {
    s.split(';')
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
fn pauli(s: &str) -> Pauli<Vec<u64>> {
    let cut = s.find(['I', 'X', 'Y', 'Z']).unwrap();
    let signs = ["+", "+i", "-", "-i"];
    let k = signs.iter().position(|v| *v == &s[..cut]).unwrap();
    let phase = Phase::from_exponent(u32::try_from(k).unwrap());
    let n = s.len() - cut;
    let (mut x, mut z) = (vec![0; n.div_ceil(64)], vec![0; n.div_ceil(64)]);
    for (q, c) in s[cut..].chars().enumerate() {
        if matches!(c, 'X' | 'Y') {
            x[q / 64] |= 1 << (q % 64);
        }
        if matches!(c, 'Z' | 'Y') {
            z[q / 64] |= 1 << (q % 64);
        }
    }
    Pauli::new(n, phase, x, z).unwrap()
}
#[test]
fn generated_rows_match_and_errors_preserve_storage() {
    for line in include_str!("data/propagate.tsv").lines().skip(2) {
        // A number larger than `usize::MAX` on this system: the row is not possible here.
        if line
            .split(|c: char| !c.is_ascii_digit())
            .filter(|d| !d.is_empty())
            .any(|d| d.parse::<usize>().is_err())
        {
            continue;
        }
        let f: Vec<_> = line.split('\t').collect();
        let gates = circuit(f[2]);
        for shift in 0..4 {
            let mut p = pauli(f[3]);
            let k = u32::from(p.phase().exponent()) + shift;
            p.set_phase(Phase::from_exponent(k));
            let before = p.clone();
            let result = match f[0] {
                "propagate_pauli" => propagate_pauli(&gates, &mut p),
                "propagate_pauli_back" => propagate_pauli_back(&gates, &mut p),
                _ => panic!("bad function"),
            };
            if f[4] == "ERROR" {
                assert!(result.is_err());
                assert_eq!(p, before, "{line}");
            } else {
                result.unwrap();
                let mut expected = pauli(f[4]);
                let k = u32::from(expected.phase().exponent()) + shift;
                expected.set_phase(Phase::from_exponent(k));
                assert_eq!(p, expected, "{line}");
            }
        }
    }
}
#[test]
fn route_p_tableau_equivalence_roundtrip_commutation_and_swap_weight() {
    for line in include_str!("fixtures/tableaux.tsv")
        .lines()
        .filter(|s| s.starts_with('c'))
        .step_by(97)
    {
        let f: Vec<_> = line.split('\t').collect();
        let n: usize = f[1].parse().unwrap();
        let gates = circuit(f[2]);
        let mut bits = vec![0; 4 * n * n.div_ceil(64)];
        let mut signs = vec![0; (2 * n).div_ceil(64)];
        let mut t = Tableau::identity(n, &mut bits[..], &mut signs[..]).unwrap();
        apply_circuit(&mut t, &gates).unwrap();
        let mut a = pauli(&format!("+i{}", &"XYZI".repeat(n.div_ceil(4))[..n]));
        let mut b = pauli(&format!("-i{}", &"ZYXI".repeat(n.div_ceil(4))[..n]));
        let original = a.clone();
        let commuted = commutes(&a, &b).unwrap();
        let mut expected = a.clone();
        conjugate(&t, &a, &mut expected).unwrap();
        propagate_pauli(&gates, &mut a).unwrap();
        propagate_pauli(&gates, &mut b).unwrap();
        assert_eq!(a, expected);
        assert_eq!(commutes(&a, &b).unwrap(), commuted);
        propagate_pauli_back(&gates, &mut a).unwrap();
        assert_eq!(a, original);
        let swaps: Vec<_> = (1..n).map(|q| Gate::Swap(q - 1, q)).collect();
        propagate_pauli(&swaps, &mut a).unwrap();
        assert_eq!(weight(&a), weight(&original));
    }
}
