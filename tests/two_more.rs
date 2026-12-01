//! CY, ISWAP and `ISWAP_DAG` on a tableau: the rows of `data/two_more.tsv` and the route P identities.

use ricemath_pauli::{Error, Gate, Tableau, circuit, two};

const DATA: &str = include_str!("data/two_more.tsv");
const TABLEAUX: &str = include_str!("fixtures/tableaux.tsv");
const NAMES: [&str; 3] = ["apply_cy", "apply_iswap", "apply_iswap_dag"];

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

/// One gate of a header list.
fn parse_gate(text: &str) -> Gate {
    let mut f = text.split(' ');
    let name = f.next().unwrap();
    let q: Vec<usize> = f.map(|v| v.parse().unwrap()).collect();
    match (name, q.as_slice()) {
        ("H", &[a]) => Gate::H(a),
        ("S", &[a]) => Gate::S(a),
        ("SDG", &[a]) => Gate::SDag(a),
        ("CX", &[a, b]) => Gate::Cx(a, b),
        ("CZ", &[a, b]) => Gate::Cz(a, b),
        ("SWAP", &[a, b]) => Gate::Swap(a, b),
        _ => panic!("bad gate {text:?}"),
    }
}

fn apply(name: &str, t: &mut Tableau<&mut [u64]>, a: usize, b: usize) -> Result<(), Error> {
    match name {
        "apply_cy" => two::apply_cy(t, a, b),
        "apply_iswap" => two::apply_iswap(t, a, b),
        "apply_iswap_dag" => two::apply_iswap_dag(t, a, b),
        _ => panic!("unknown function {name}"),
    }
}

/// The text of the tableau after the function.
fn after(name: &str, start: &Owned, a: usize, b: usize) -> String {
    let mut t = start.clone();
    let mut view = t.view_mut();
    apply(name, &mut view, a, b).unwrap();
    tableau_text(&view)
}

/// The text of the tableau after a gate list.
fn after_gates(start: &Owned, gates: &[Gate]) -> String {
    let mut t = start.clone();
    let mut view = t.view_mut();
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
    list.split(';').map(parse_gate).collect()
}

/// 60 tableaux of 2 qubits, spread over the whole group.
fn two_qubit_tableaux() -> Vec<Owned> {
    let out: Vec<Owned> = TABLEAUX
        .lines()
        .filter(|l| l.starts_with("c2-"))
        .step_by(192)
        .map(|l| Owned::parse(l.split('\t').nth(3).unwrap()))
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
        // b = 2^40 does not fit a 32-bit usize; it stays out of range as usize::MAX.
        let index = |s: &str| usize::try_from(s.parse::<u64>().unwrap()).unwrap_or(usize::MAX);
        let (a, b) = (index(f[2]), index(f[3]));
        let start = Owned::parse(f[4]);
        assert_eq!(start.n, n);
        let mut t = start.clone();
        let mut view = t.view_mut();
        let got = apply(name, &mut view, a, b);
        if f[5] == "ERROR" {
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
            let mut view = t.view_mut();
            two::apply_iswap(&mut view, a, b).unwrap();
            two::apply_iswap_dag(&mut view, a, b).unwrap();
            assert_eq!(t, start);

            let mut view = t.view_mut();
            two::apply_cy(&mut view, a, b).unwrap();
            two::apply_cy(&mut view, a, b).unwrap();
            assert_eq!(t, start);

            let list = [Gate::SDag(b), Gate::Cx(a, b), Gate::S(b)];
            assert_eq!(after("apply_cy", &start, a, b), after_gates(&start, &list));
        }
    }
}
