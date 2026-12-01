//! Sparse text reference cases, error atomicity, and route P round trips.
use ricemath_pauli::text::{parse_pauli, parse_pauli_sparse, write_pauli_sparse};
use ricemath_pauli::{Error, MAX_QUBITS, words};

#[test]
fn reference_rows() {
    let mut routes = String::new();
    for line in include_str!("data/sparse_text.tsv")
        .lines()
        .filter(|s| !s.starts_with('#'))
        .skip(1)
    {
        let cells: Vec<_> = line.split('\t').collect();
        let [function, n, input, output, route] = cells.as_slice() else {
            panic!("bad row")
        };
        routes.push_str(route);
        let n: usize = n.parse().unwrap();
        let (mut x, mut z) = ([7; 257], [7; 257]);
        if *function == "parse_pauli_sparse" {
            let result = parse_pauli_sparse(input, n, &mut x, &mut z);
            if *output == "ERROR" {
                assert!(result.is_err(), "{line}");
                assert_eq!((x, z), ([7; 257], [7; 257]));
            } else {
                assert_eq!(result.unwrap().to_string(), *output, "{line}");
                assert!(x[words(n)..].iter().chain(&z[words(n)..]).all(|&v| v == 7));
            }
        } else {
            assert_eq!(*function, "write_pauli_sparse");
            let p = parse_pauli(input, &mut x, &mut z).unwrap();
            let mut text = String::new();
            write_pauli_sparse(&p, &mut text).unwrap();
            assert_eq!(text, *output, "{line}");
        }
    }
    assert!(['M', 'O', 'S'].iter().all(|&r| routes.contains(r)));
}

#[test]
fn round_trip_every_fixture_pauli() {
    for line in include_str!("fixtures/paulis.tsv")
        .lines()
        .filter(|s| !s.starts_with('#'))
        .skip(1)
    {
        for text in line.split('\t').skip(2).take(3) {
            if text.len() < 2 || !text.starts_with(['+', '-']) {
                continue;
            }
            let (mut x, mut z, mut a, mut b) = ([0; 256], [0; 256], [0; 256], [0; 256]);
            let p = parse_pauli(text, &mut x, &mut z).unwrap();
            let mut sparse = String::new();
            write_pauli_sparse(&p, &mut sparse).unwrap();
            let q = parse_pauli_sparse(&sparse, p.n(), &mut a, &mut b).unwrap();
            assert_eq!(p, q);
        }
    }
}

#[test]
fn error_order_and_positions() {
    for (text, n, position) in [
        ("", 1, 0),
        ("-i", 1, 2),
        ("X01", 2, 2),
        ("X0*X0", 2, 4),
        ("X5*X3", 6, 4),
        ("X64", 64, 2),
        ("X0*", 1, 3),
        ("Xé", 1, 1),
    ] {
        assert!(
            matches!(parse_pauli_sparse(text, n, &mut [], &mut []),
            Err(Error::Parse { position: p, .. }) if p == position),
            "{text}"
        );
    }
    for n in [0, MAX_QUBITS + 1] {
        assert!(matches!(
            parse_pauli_sparse("?", n, &mut [], &mut []),
            Err(Error::InvalidInput { name: "n", .. })
        ));
    }
    for (nx, nz) in [(0, 2), (2, 0), (1, 2), (2, 1)] {
        let (mut x, mut z) = ([7; 2], [7; 2]);
        assert_eq!(
            parse_pauli_sparse("X64", 65, &mut x[..nx], &mut z[..nz]),
            Err(Error::BufferTooSmall {
                needed: 2,
                found: nx.min(nz)
            })
        );
        assert_eq!((x, z), ([7; 2], [7; 2]));
    }
}

#[test]
fn writer_propagates_errors() {
    struct Refuse;
    impl core::fmt::Write for Refuse {
        fn write_str(&mut self, _: &str) -> core::fmt::Result {
            Err(core::fmt::Error)
        }
    }
    let (mut x, mut z) = ([0], [0]);
    let p = parse_pauli("+I", &mut x, &mut z).unwrap();
    assert!(write_pauli_sparse(&p, &mut Refuse).is_err());
}
