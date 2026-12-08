//! Tests that catch mutants which the other tests did not catch (see `docs/mutants/2-two-circuit.md`).

use ricemath_pauli::random::random_clifford;
use ricemath_pauli::{Tableau, is_symplectic, tableau_bits_len, tableau_signs_len};

/// A row of two words per half whose first x word is zero is not the zero row.
#[test]
fn random_clifford_keeps_a_row_whose_first_x_word_is_zero() {
    let n = 65;
    let mut bits = vec![0u64; tableau_bits_len(n).unwrap()];
    let mut signs = vec![0u64; tableau_signs_len(n).unwrap()];
    let mut t = Tableau::identity(n, &mut bits[..], &mut signs[..]).unwrap();
    // Row X_0 draws X on qubit 64, then row Z_0 draws Z on qubit 64 (x words, then z words).
    let mut scripted = [0u64, 1, 0, 0, 0, 0, 0, 1].into_iter();
    let mut state = 0u64;
    let mut rng = move || {
        scripted.next().unwrap_or_else(|| {
            state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
            let z = (state ^ (state >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
            let z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
            z ^ (z >> 31)
        })
    };
    random_clifford(&mut t, &mut rng).unwrap();

    let x_row = t.row(0).unwrap();
    assert_eq!((x_row.x(), x_row.z()), (&[0, 1][..], &[0, 0][..]));
    let z_row = t.row(n).unwrap();
    assert_eq!((z_row.x(), z_row.z()), (&[0, 0][..], &[0, 1][..]));
    assert_eq!(is_symplectic(n, &bits), Ok(true));
}
