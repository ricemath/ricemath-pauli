//! Tests for Pauli labels with qubit zero as the last letter.
use ricemath_pauli::Error;
use ricemath_pauli::text::{parse_pauli, parse_pauli_reversed, write_pauli_reversed};

#[test]
fn fixture_rows_and_round_trips() {
    let data = include_str!("data/reversed_text.tsv");
    let mut x = vec![0u64; 257];
    let mut z = vec![0u64; 257];
    for line in data
        .lines()
        .filter(|line| !line.starts_with('#') && !line.is_empty())
    {
        let fields: Vec<_> = line.split('\t').collect();
        if fields[0] != "parse_pauli_reversed" {
            continue;
        }
        let input = fields[2];
        let result = parse_pauli_reversed(input, &mut x, &mut z);
        if fields[3] == "ERROR" {
            assert!(result.is_err(), "{input}");
        } else {
            let p = result.unwrap();
            let mut written = String::new();
            write_pauli_reversed(&p, &mut written).unwrap();
            let canonical = if fields[3].starts_with("+i") {
                fields[3].replacen("+i", "i", 1)
            } else {
                fields[3].to_string()
            };
            assert_eq!(written, canonical, "{input}");
            let prefix = if fields[3].starts_with("+i") {
                "+i"
            } else if fields[3].starts_with("-i") {
                "-i"
            } else if fields[3].starts_with('+') || fields[3].starts_with('-') {
                &fields[3][..1]
            } else {
                ""
            };
            let body = &fields[3][prefix.len()..];
            let conventional = format!("{prefix}{}", body.chars().rev().collect::<String>());
            let mut a = vec![0u64; 257];
            let mut b = vec![0u64; 257];
            let q = parse_pauli(&conventional, &mut a, &mut b).unwrap();
            assert_eq!((p.x(), p.z(), p.phase()), (q.x(), q.z(), q.phase()));
        }
    }
}

#[test]
fn errors_do_not_change_storage() {
    let mut x = [7u64; 2];
    let mut z = [9u64; 2];
    assert!(matches!(
        parse_pauli_reversed("X ", &mut x, &mut z),
        Err(Error::Parse { position: 1, .. })
    ));
    assert_eq!((x, z), ([7, 7], [9, 9]));
}
