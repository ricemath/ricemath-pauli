//! Fixture and round-trip checks for inverse Pauli conjugation.
use ricemath_pauli::inverse::conjugate_inverse;
use ricemath_pauli::{Error, Pauli, Phase, Tableau, conjugate, inverse};

fn pauli(s: &str) -> Pauli<Vec<u64>> {
    let cut = s.find(['I', 'X', 'Y', 'Z']).unwrap();
    let k = ["+", "+i", "-", "-i"]
        .iter()
        .position(|v| *v == &s[..cut])
        .unwrap();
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
    Pauli::new(n, Phase::from_exponent(u32::try_from(k).unwrap()), x, z).unwrap()
}

fn tableau(s: &str, n: usize) -> Tableau<Vec<u64>> {
    let rows: Vec<_> = s.split(',').map(pauli).collect();
    let mut bits = vec![0; 4 * n * n.div_ceil(64)];
    let mut signs = vec![0; (2 * n).div_ceil(64)];
    let _t = Tableau::identity(n, &mut bits[..], &mut signs[..]).unwrap();
    for (r, p) in rows.iter().enumerate() {
        let w = n.div_ceil(64);
        let start = 2 * w * r;
        bits[start..start + w].copy_from_slice(p.x());
        bits[start + w..start + 2 * w].copy_from_slice(p.z());
        if p.phase() == Phase::MINUS_ONE {
            signs[r / 64] |= 1 << (r % 64);
        }
    }
    Tableau::new(n, bits, signs).unwrap()
}

#[test]
fn generated_rows_match_and_errors_preserve_output() {
    for line in include_str!("data/conjugate_inverse.tsv").lines().skip(2) {
        let f: Vec<_> = line.split('\t').collect();
        let n = f[1].parse().unwrap();
        let t = tableau(f[2], n);
        let p = pauli(f[3]);
        let mut out = Pauli::identity(n, vec![0; n.div_ceil(64)], vec![0; n.div_ceil(64)]).unwrap();
        let before = out.clone();
        let mut work = vec![0; 2 * n.div_ceil(64)];
        if f[4] == "ERROR" {
            assert_eq!(
                conjugate_inverse(&t, &p, &mut out, &mut work),
                Err(Error::SizeMismatch {
                    name: "p",
                    expected: n,
                    found: p.n()
                })
            );
            assert_eq!(out, before);
            continue;
        }
        conjugate_inverse(&t, &p, &mut out, &mut work).unwrap();
        let mut actual = String::new();
        ricemath_pauli::write_pauli(&out, &mut actual).unwrap();
        assert_eq!(actual, f[4]);
        let mut round = p.clone();
        conjugate(&t, &out, &mut round).unwrap();
        assert_eq!(round, p);
        let mut inv_bits = vec![0; 4 * n * n.div_ceil(64)];
        let mut inv_signs = vec![0; (2 * n).div_ceil(64)];
        let mut inv = Tableau::identity(n, &mut inv_bits, &mut inv_signs).unwrap();
        inverse(&t, &mut inv).unwrap();
        let mut expected = p.clone();
        conjugate(&inv, &p, &mut expected).unwrap();
        assert_eq!(out, expected);
    }
}

#[test]
fn short_work_preserves_output() {
    let mut bits = [0u64; 4];
    let mut signs = [0u64; 1];
    let t = Tableau::identity(1, &mut bits[..], &mut signs[..]).unwrap();
    let p = pauli("+X");
    let mut out = pauli("-Z");
    let before = out.clone();
    assert_eq!(
        conjugate_inverse(&t, &p, &mut out, &mut [0]),
        Err(Error::BufferTooSmall {
            needed: 2,
            found: 1
        })
    );
    assert_eq!(out, before);
}
