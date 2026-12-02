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
type SingleGate = fn(&mut Tableau<Vec<u64>>, usize) -> Result<(), Error>;
const PAULIS: [SingleGate; 3] = [single::apply_x, single::apply_y, single::apply_z];
type PairGate = fn(&mut Tableau<Vec<u64>>, usize, usize) -> Result<(), Error>;
const GATES: [PairGate; 6] = [
    two::apply_sqrt_xx,
    two::apply_sqrt_xx_dag,
    two::apply_sqrt_yy,
    two::apply_sqrt_yy_dag,
    two::apply_sqrt_zz,
    two::apply_sqrt_zz_dag,
];
#[test]
fn reference_rows_and_group_laws() {
    let mut lines = DATA.lines();
    for line in lines.by_ref() {
        if !line.starts_with('#') {
            assert_eq!(line, "function\tn\ta\tb\ttableau\to\troute");
            break;
        }
    }
    let mut counts = [0; 6];
    for line in lines {
        let f: Vec<_> = line.split('\t').collect();
        assert_eq!(f.len(), 7);
        assert_eq!(f[6], "OS");
        let mut i = 0;
        while NAMES[i] != f[0] {
            i += 1;
        }
        counts[i] += 1;
        let mut indices = [0; 2];
        for (index, text) in indices.iter_mut().zip(&f[2..4]) {
            *index = usize::try_from(text.parse::<u64>().unwrap()).unwrap_or(usize::MAX);
        }
        let [a, b] = indices;
        let text = f[4];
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
        let start = Tableau::new(n, bits, signs).unwrap();
        assert_eq!(start.n(), f[1].parse::<usize>().unwrap());
        let mut t = start.clone();
        let result = GATES[i](&mut t, a, b);
        if f[5] == "ERROR" {
            assert!(matches!(result, Err(Error::InvalidInput { .. })));
            assert_eq!(t, start, "{} {a} {b}: changed on error", f[0]);
            continue;
        }
        result.unwrap();
        assert_eq!(t.to_string(), f[5], "{} {a} {b}", f[0]);
        let mut reverse = start.clone();
        GATES[i](&mut reverse, b, a).unwrap();
        assert_eq!(t, reverse, "symmetry");
        let mut inverse = t.clone();
        GATES[i ^ 1](&mut inverse, a, b).unwrap();
        assert_eq!(inverse, start, "inverse");
        GATES[i](&mut t, a, b).unwrap();
        let mut expected = start.clone();
        for q in [a, b] {
            PAULIS[i / 2](&mut expected, q).unwrap();
        }
        assert_eq!(t, expected, "square");
    }
    assert_eq!(counts, [11; 6]);
}
