//! Tests of the text form of a Pauli string: `parse_pauli`, `write_pauli` and `Display`.

#[expect(
    dead_code,
    elided_lifetimes_in_paths,
    clippy::cast_possible_truncation,
    reason = "lint standard v1 baseline: refactory clears it"
)]
mod common;

use ricemath_pauli::text::{parse_pauli, write_pauli};
use ricemath_pauli::{Error, MAX_QUBITS};

#[test]
fn parse_pauli_replays() {
    let r = common::replay("text.tsv", common::function("parse_pauli"), "o", |r| {
        let mut x = vec![0u64; 257];
        let mut z = vec![0u64; 257];
        parse_pauli(r.get("input"), &mut x, &mut z).map(|p| common::pauli_text(&p))
    });
    assert_eq!((r.rows, r.error_rows), (51, 18));
}

/// `write(parse(s))` is the canonical column. Inputs such as `X` and `iY` are not canonical.
#[test]
fn write_of_parse_is_canonical() {
    for r in common::Table::read("text.tsv").each() {
        if r.get("function") != "parse_pauli" || r.get("o") == common::ERROR {
            continue;
        }
        let mut x = vec![0u64; 257];
        let mut z = vec![0u64; 257];
        let p = parse_pauli(r.get("input"), &mut x, &mut z).unwrap();
        let mut s = String::new();
        write_pauli(&p, &mut s).unwrap();
        assert_eq!(s, r.get("o"), "{}", r.get("input"));
        assert_eq!(format!("{p}"), r.get("o"));
    }
}

#[test]
fn write_pauli_matches_product_rows() {
    for r in common::Table::read("paulis.tsv").each() {
        if r.get("function") != "product" || r.get("o") == common::ERROR {
            continue;
        }
        for col in ["a", "b", "o"] {
            let p = r.pauli(col);
            let view = p.view();
            let mut s = String::new();
            write_pauli(&view, &mut s).unwrap();
            assert_eq!(s, r.get(col));
            assert_eq!(format!("{view}"), r.get(col));
            let mut x = vec![0u64; 257];
            let mut z = vec![0u64; 257];
            let q = parse_pauli(&s, &mut x, &mut z).unwrap();
            assert_eq!(q.n(), p.n);
            assert_eq!(q.phase(), p.phase);
            assert_eq!(q.x(), p.x.as_slice());
            assert_eq!(q.z(), p.z.as_slice());
        }
    }
}

#[test]
#[expect(
    clippy::cognitive_complexity,
    reason = "lint standard v1 baseline: refactory clears it"
)]
fn parse_pauli_errors() {
    let mut x = [7u64; 3];
    let mut z = [7u64; 3];
    assert!(matches!(
        parse_pauli("XA", &mut x, &mut z),
        Err(Error::Parse { position: 1, .. })
    ));
    assert_eq!((x, z), ([7, 7, 7], [7, 7, 7]));
    assert!(matches!(
        parse_pauli("+", &mut x, &mut z),
        Err(Error::Parse { position: 1, .. })
    ));
    assert_eq!((x, z), ([7, 7, 7], [7, 7, 7]));

    let mut empty: [u64; 0] = [];
    let mut one = [0u64];
    assert_eq!(
        parse_pauli("XX", &mut empty, &mut one),
        Err(Error::BufferTooSmall {
            needed: 1,
            found: 0
        })
    );
    assert_eq!(one, [0]);

    // Z on qubit 0 sets z bit 0 (value 1). Words past words(1) stay 7.
    {
        let p = parse_pauli("-Z", &mut x, &mut z).unwrap();
        assert_eq!(p.n(), 1);
        assert_eq!(p.phase().exponent(), 2);
        assert_eq!(p.to_string(), "-Z");
    }
    assert_eq!((x, z), ([0, 7, 7], [1, 7, 7]));

    // Qubit 64 is the low bit of the second word. Only words(n) words change.
    let mut letters = vec![b'I'; 65];
    letters[0] = b'Z';
    letters[64] = b'X';
    let wide_text = String::from_utf8(letters).unwrap();
    let mut words = [7u64; 4];
    let mut words_z = [7u64; 4];
    {
        let edge = parse_pauli(&wide_text, &mut words, &mut words_z).unwrap();
        assert_eq!(edge.n(), 65);
    }
    assert_eq!(words, [0, 1, 7, 7]);
    assert_eq!(words_z, [1, 0, 7, 7]);

    let mut short: [u64; 0] = [];
    let mut dirty = [7u64];
    assert_eq!(
        parse_pauli("Z", &mut short, &mut dirty),
        Err(Error::BufferTooSmall {
            needed: 1,
            found: 0
        })
    );
    assert_eq!(dirty, [7]);

    let mut buf_x = vec![7u64; 257];
    let mut buf_z = vec![7u64; 257];
    let mut too_long = "I".repeat(MAX_QUBITS + 1);
    assert!(matches!(
        parse_pauli(&too_long, &mut buf_x, &mut buf_z),
        Err(Error::InvalidInput { name: "n", .. })
    ));
    assert!(buf_x.iter().all(|w| *w == 7) && buf_z.iter().all(|w| *w == 7));
    too_long.push('A');
    assert!(matches!(
        parse_pauli(&too_long, &mut buf_x, &mut buf_z),
        Err(Error::Parse { position, .. }) if position == MAX_QUBITS + 1
    ));
    assert!(buf_x.iter().all(|w| *w == 7) && buf_z.iter().all(|w| *w == 7));
}
