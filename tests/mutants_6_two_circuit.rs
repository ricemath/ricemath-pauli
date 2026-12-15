//! Tests for the mutants of `src/two.rs`, `circuit.rs`, `tableau.rs`, `inverse.rs`, `pauli.rs` and
//! `single.rs` that other tests missed. The equivalent mutants are in `docs/mutants/6-two-circuit.md`.
use ricemath_pauli::circuit::propagate_pauli;
use ricemath_pauli::single::{apply_h, apply_s};
use ricemath_pauli::tableau::is_symplectic;
use ricemath_pauli::two::{apply_cx, apply_iswap, apply_sqrt_xx};
use ricemath_pauli::{Gate, Pauli, Phase, Tableau};

fn identity(n: usize) -> Tableau<Vec<u64>> {
    Tableau::identity(n, vec![0u64; 4 * n], vec![0u64; 1]).unwrap()
}

/// The identity tableau is symplectic for every size, and a changed row is not.
#[test]
fn identity_tableaus_are_symplectic() {
    for n in 1..=4usize {
        let t = identity(n);
        assert_eq!(is_symplectic(n, t.bits()), Ok(true), "n={n}");
    }
    // Row 1 gets the x bit of qubit 0 as well: it now anticommutes with row 2 (Z of qubit 0).
    let mut t = identity(2);
    let mut bits = t.bits().to_vec();
    bits[2] |= 1;
    assert_eq!(is_symplectic(2, &bits), Ok(false));
    apply_cx(&mut t, 0, 1).unwrap();
    assert_eq!(is_symplectic(2, t.bits()), Ok(true));
}

/// ISWAP maps X of qubit 0 to Z Y exactly, and the other gates keep the tableau symplectic.
#[test]
fn iswap_and_sqrt_xx_rows() {
    let mut t = identity(2);
    apply_iswap(&mut t, 0, 1).unwrap();
    let r = t.row(0).unwrap();
    assert_eq!(
        (r.x(), r.z(), r.phase()),
        (&[2u64][..], &[3u64][..], Phase::ONE)
    );
    let mut t = identity(2);
    apply_s(&mut t, 0).unwrap();
    apply_h(&mut t, 1).unwrap();
    apply_sqrt_xx(&mut t, 0, 1).unwrap();
    assert_eq!(is_symplectic(2, t.bits()), Ok(true));
}

/// A phase of every exponent survives propagation of Y through S (Y goes to -X).
#[test]
fn propagate_keeps_phase_and_letters() {
    for e in 0..4u32 {
        let mut p = Pauli::new(1, Phase::from_exponent(e), vec![1], vec![1]).unwrap();
        propagate_pauli(&[Gate::S(0)], &mut p).unwrap();
        assert_eq!(
            (p.x(), p.z(), u32::from(p.phase().exponent())),
            (&[1u64][..], &[0u64][..], (2 + e) % 4)
        );
    }
}
