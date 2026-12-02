//! Exact reference rows and group laws for square roots of Pauli pairs.
use ricemath_pauli::{Error, Tableau, single, two};
const DATA: &str = include_str!("data/sqrt_pp.tsv");
// This parser does not call the crate's text parser.
fn parse(text: &str) -> Tableau<Vec<u64>> {
    let n = text.split(',').next().unwrap().len() - 1;
    let w = n.div_ceil(64);
    let mut bits = vec![0; 4 * n * w];
    let mut signs = vec![0; (2 * n).div_ceil(64)];
    assert_eq!(text.split(',').count(), 2 * n);
    for (r, row) in text.split(',').enumerate() {
        let (sign, letters) = row.split_at(1);
        assert_eq!(letters.len(), n);
        assert!(sign == "+" || sign == "-");
        signs[r / 64] |= u64::from(sign == "-") << (r % 64);
        for (q, c) in letters.chars().enumerate() {
            assert!("IXYZ".contains(c));
            bits[2 * w * r + q / 64] |= u64::from(c == 'X' || c == 'Y') << (q % 64);
            bits[2 * w * r + w + q / 64] |= u64::from(c == 'Z' || c == 'Y') << (q % 64);
        }
    }
    Tableau::new(n, bits, signs).unwrap()
}
fn apply(i: usize, t: &mut Tableau<Vec<u64>>, a: usize, b: usize) -> Result<(), Error> {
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
        let i = match f[0] {
            "apply_sqrt_xx" => 0,
            "apply_sqrt_xx_dag" => 1,
            "apply_sqrt_yy" => 2,
            "apply_sqrt_yy_dag" => 3,
            "apply_sqrt_zz" => 4,
            "apply_sqrt_zz_dag" => 5,
            _ => panic!("unknown gate"),
        };
        counts[i] += 1;
        let index = |s: &str| usize::try_from(s.parse::<u64>().unwrap()).unwrap_or(usize::MAX);
        let (a, b) = (index(f[2]), index(f[3]));
        let start = parse(f[4]);
        assert_eq!(start.n(), f[1].parse::<usize>().unwrap());
        let mut t = start.clone();
        let result = apply(i, &mut t, a, b);
        if f[5] == "ERROR" {
            assert!(matches!(result, Err(Error::InvalidInput { .. })));
            assert_eq!(t, start, "{} {a} {b}: changed on error", f[0]);
            continue;
        }
        result.unwrap();
        assert_eq!(t.to_string(), f[5], "{} {a} {b}", f[0]);
        let mut reverse = start.clone();
        apply(i, &mut reverse, b, a).unwrap();
        assert_eq!(t, reverse, "symmetry");
        let mut inverse = t.clone();
        apply(i ^ 1, &mut inverse, a, b).unwrap();
        assert_eq!(inverse, start, "inverse");
        apply(i, &mut t, a, b).unwrap();
        let mut expected = start.clone();
        for q in [a, b] {
            match i / 2 {
                0 => single::apply_x(&mut expected, q),
                1 => single::apply_y(&mut expected, q),
                _ => single::apply_z(&mut expected, q),
            }
            .unwrap();
        }
        assert_eq!(t, expected, "square");
    }
    assert_eq!(counts, [11; 6]);
}
