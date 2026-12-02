//! Exact reference rows and group laws for square roots of Pauli pairs.

use ricemath_pauli::{Error, Tableau, single, two};

const DATA: &str = include_str!("data/sqrt_pp.tsv");
const NAMES: [&str; 6] = [
    "apply_sqrt_xx",
    "apply_sqrt_xx_dag",
    "apply_sqrt_yy",
    "apply_sqrt_yy_dag",
    "apply_sqrt_zz",
    "apply_sqrt_zz_dag",
];

/// Test storage of a tableau, read from its text by this file.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Owned {
    n: usize,
    bits: Vec<u64>,
    signs: Vec<u64>,
}

impl Owned {
    /// `2n` rows separated by `,`, each a sign and `n` letters; x words, then z words.
    fn parse(text: &str) -> Self {
        let n = text.split(',').next().unwrap().len() - 1;
        let w = n.div_ceil(64);
        let mut t = Self {
            n,
            bits: vec![0; 4 * n * w],
            signs: vec![0; (2 * n).div_ceil(64)],
        };
        assert_eq!(text.split(',').count(), 2 * n);
        for (r, row) in text.split(',').enumerate() {
            let (sign, letters) = row.split_at(1);
            assert_eq!(letters.len(), n);
            assert!(sign == "+" || sign == "-");
            t.signs[r / 64] |= u64::from(sign == "-") << (r % 64);
            for (q, c) in letters.chars().enumerate() {
                assert!("IXYZ".contains(c));
                let x = u64::from(c == 'X' || c == 'Y');
                let z = u64::from(c == 'Z' || c == 'Y');
                t.bits[2 * w * r + q / 64] |= x << (q % 64);
                t.bits[2 * w * r + w + q / 64] |= z << (q % 64);
            }
        }
        t
    }

    fn view_mut(&mut self) -> Tableau<&mut [u64]> {
        Tableau::new(self.n, &mut self.bits[..], &mut self.signs[..]).unwrap()
    }
}

/// The text of a tableau, written here from its rows.
fn tableau_text(t: &Tableau<&mut [u64]>) -> String {
    let rows: Vec<String> = (0..2 * t.n())
        .map(|r| {
            let row = t.row(r).unwrap();
            let mut s = String::from(if row.phase().exponent() == 0 {
                "+"
            } else {
                "-"
            });
            for q in 0..t.n() {
                let x = (row.x()[q / 64] >> (q % 64)) & 1 == 1;
                let z = (row.z()[q / 64] >> (q % 64)) & 1 == 1;
                s.push(match (x, z) {
                    (false, false) => 'I',
                    (true, false) => 'X',
                    (false, true) => 'Z',
                    (true, true) => 'Y',
                });
            }
            s
        })
        .collect();
    rows.join(",")
}

fn apply(i: usize, t: &mut Tableau<&mut [u64]>, a: usize, b: usize) -> Result<(), Error> {
    match i {
        0 => two::apply_sqrt_xx(t, a, b),
        1 => two::apply_sqrt_xx_dag(t, a, b),
        2 => two::apply_sqrt_yy(t, a, b),
        3 => two::apply_sqrt_yy_dag(t, a, b),
        4 => two::apply_sqrt_zz(t, a, b),
        5 => two::apply_sqrt_zz_dag(t, a, b),
        _ => unreachable!(),
    }
}

#[test]
fn reference_rows_and_group_laws() {
    let mut lines = DATA.lines().filter(|l| !l.starts_with('#'));
    assert_eq!(lines.next(), Some("function\tn\ta\tb\ttableau\to\troute"));
    let mut counts = [0; 6];
    for line in lines {
        let f: Vec<_> = line.split('\t').collect();
        assert_eq!(f.len(), 7);
        assert_eq!(f[6], "OS");
        let i = NAMES.iter().position(|&v| v == f[0]).unwrap();
        counts[i] += 1;
        let index = |s: &str| usize::try_from(s.parse::<u64>().unwrap()).unwrap_or(usize::MAX);
        let (a, b) = (index(f[2]), index(f[3]));
        let start = Owned::parse(f[4]);
        assert_eq!(start.n, f[1].parse::<usize>().unwrap());
        let mut t = start.clone();
        let result = apply(i, &mut t.view_mut(), a, b);
        if f[5] == "ERROR" {
            assert!(matches!(result, Err(Error::InvalidInput { .. })));
            assert_eq!(t, start, "{} {a} {b}: changed on error", f[0]);
            continue;
        }
        result.unwrap();
        assert_eq!(tableau_text(&t.view_mut()), f[5], "{} {a} {b}", f[0]);
        let mut reverse = start.clone();
        apply(i, &mut reverse.view_mut(), b, a).unwrap();
        assert_eq!(t, reverse, "symmetry");
        let mut inverse = t.clone();
        apply(i ^ 1, &mut inverse.view_mut(), a, b).unwrap();
        assert_eq!(inverse, start, "inverse");
        apply(i, &mut t.view_mut(), a, b).unwrap();
        let mut expected = start.clone();
        for q in [a, b] {
            match i / 2 {
                0 => single::apply_x(&mut expected.view_mut(), q),
                1 => single::apply_y(&mut expected.view_mut(), q),
                _ => single::apply_z(&mut expected.view_mut(), q),
            }
            .unwrap();
        }
        assert_eq!(t, expected, "square");
    }
    assert_eq!(counts, [12; 6]);
}
