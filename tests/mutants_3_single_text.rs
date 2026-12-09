//! Tests that kill the mutants of `src/text.rs` and `src/tableau_text.rs` that other tests miss.
//! The equivalent mutants are listed in `docs/mutants/3-single-text.md`.
use ricemath_pauli::text::parse_pauli_sparse;
use ricemath_pauli::{Error, parse_tableau};

/// The byte offset in the parse error of the sparse text `s` on 4 qubits.
fn sparse_position(s: &str) -> usize {
    let mut x = [0u64; 1];
    let mut z = [0u64; 1];
    match parse_pauli_sparse(s, 4, &mut x, &mut z) {
        Err(Error::Parse { position, .. }) => position,
        other => panic!("{s}: expected a parse error, got {:?}", other.err()),
    }
}

/// Text after the identity is reported at the first byte that follows the `I`.
#[test]
fn text_after_identity_is_reported_after_the_i() {
    assert_eq!(sparse_position("I0"), 1);
    assert_eq!(sparse_position("+I0"), 2);
    assert_eq!(sparse_position("-iI*X1"), 3);
}

/// A letter without an index is reported where the index should start.
#[test]
fn missing_index_is_reported_after_the_letter() {
    assert_eq!(sparse_position("X"), 1);
    assert_eq!(sparse_position("+Z"), 2);
    assert_eq!(sparse_position("X0*Y"), 4);
}

/// A bad letter of a tableau row is reported at its own byte offset.
#[test]
fn bad_tableau_letter_is_reported_at_its_byte() {
    for (text, expected) in [("XQ", 1), ("+XQ", 2), ("+XI,+IX,+ZI,-IQ", 14)] {
        assert_eq!(text.find('Q'), Some(expected), "{text}");
        let mut bits = [0u64; 8];
        let mut signs = [0u64; 1];
        let found = parse_tableau(text, &mut bits, &mut signs).err();
        assert!(
            matches!(found, Some(Error::Parse { position, .. }) if position == expected),
            "{text}: {found:?}"
        );
    }
}
