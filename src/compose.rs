//! The conjugation of a Pauli string by a tableau, and the composition of two tableaux.
//!
//! Row `CONJUGATE-AND-COMPOSE`; validated by `tests/compose.rs` and specified in
//! `spec/compose.yaml`.
//!
//! Public signatures:
//!
//! ```text
//! pub fn conjugate<A, B, S>(t: &Tableau<A>, p: &Pauli<B>, out: &mut Pauli<S>) -> Result<(), Error>
//! pub fn compose<A, B, S>(first: &Tableau<A>, second: &Tableau<B>, out: &mut Tableau<S>) -> Result<(), Error>
//! where A: AsRef<[u64]>, B: AsRef<[u64]>, S: AsRef<[u64]> + AsMut<[u64]>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/compose.yaml` | `conjugate`, `compose` | `ops.tsv` rows `conjugate` and `compose` |
//!
//! `conjugate` writes `C P C^dagger` to `out`, for the tableau `t` of `C`. Method (design point
//! D4): with `P = (k, x, z)`, `P = i^(k + |x & z|) prod_j X_j^(x_j) Z_j^(z_j)` (the product
//! over `j = 0 .. n-1` in rising order, the X factor before the Z factor of each qubit), so
//! `C P C^dagger = i^(k + |x & z|) prod_j row(j)^(x_j) row(n + j)^(z_j)`. Set `out` to the
//! identity with phase `i^(k + |x & z|)`; for each qubit `j` in rising order, multiply `out` on
//! the right by row `j` when `x_j = 1`, then by row `n + j` when `z_j = 1`, each with its sign
//! (`-1` adds 2 to the phase) and with the crate-internal `crate::pauli::mul_words_assign` (it
//! returns the phase increment). Cost: up to `2n` row products of `words(n)` words.
//!
//! `compose` writes to `out` the tableau of `D C`, where `first` is the tableau of `C` (it runs
//! first) and `second` the tableau of `D`: row `r` of `out` is `conjugate(second, first.row(r))`.
//! The phase of each result row is `+1` or `-1`; write it as the sign bit. Errors, checked
//! first (no output changes on an error): `Error::SizeMismatch` when `p`, `out` or `second` has
//! another `n` than `t` or `first`. `out` must not be `first` or `second` (the borrow rules
//! make this so).

#![expect(
    clippy::indexing_slicing,
    reason = "lint standard v1 baseline: refactory clears it"
)]

use crate::error::{Error, check_size};
use crate::pauli::{Pauli, mul_words_assign, words};
use crate::phase::Phase;
use crate::tableau::Tableau;

/// Writes `C P C^dagger = i^(k + |x & z|) prod_j row(j)^x_j row(n+j)^z_j`.
/// Factors are ordered by increasing qubit, with X before Z at each qubit.
///
/// # Errors
///
/// Returns [`Error::SizeMismatch`] when `p` or `out` has a different number of
/// qubits from `t`. The output is unchanged on error.
///
/// # Example
///
/// ```
/// use ricemath_pauli::{Pauli, Phase, Tableau};
/// let (mut bits, mut signs) = ([0u64; 4], [0u64; 1]);
/// let t = Tableau::identity(1, &mut bits[..], &mut signs[..]).unwrap();
/// let x = Pauli::new(1, Phase::ONE, [1u64], [0u64]).unwrap();
/// let mut out = Pauli::identity(1, [0u64], [0u64]).unwrap();
/// ricemath_pauli::compose::conjugate(&t, &x, &mut out).unwrap();
/// assert_eq!(out, x);
/// ```
pub fn conjugate<A, B, S>(t: &Tableau<A>, p: &Pauli<B>, out: &mut Pauli<S>) -> Result<(), Error>
where
    A: AsRef<[u64]>,
    B: AsRef<[u64]>,
    S: AsRef<[u64]> + AsMut<[u64]>,
{
    check_size("p", t.n(), p.n())?;
    check_size("out", t.n(), out.n())?;
    let (x, z) = out.words_mut();
    let phase = conjugate_words(t, p, x, z);
    out.set_phase(phase);
    Ok(())
}

/// Writes the tableau of `D C`, where `first` represents C and `second` represents D.
/// Row `r` of the result is `D first.row(r) D^dagger`.
///
/// # Errors
///
/// Returns [`Error::SizeMismatch`] when `second` or `out` has a different number of
/// qubits from `first`. The output is unchanged on error.
///
/// # Example
///
/// ```
/// use ricemath_pauli::{Pauli, Phase, Tableau};
/// let (mut bits, mut signs) = ([0u64; 4], [0u64; 1]);
/// let t = Tableau::identity(1, &mut bits[..], &mut signs[..]).unwrap();
/// let (mut out_bits, mut out_signs) = ([0u64; 4], [0u64; 1]);
/// let mut out = Tableau::identity(1, &mut out_bits[..], &mut out_signs[..]).unwrap();
/// ricemath_pauli::compose::compose(&t, &t, &mut out).unwrap();
/// let x = Pauli::new(1, Phase::ONE, [1u64], [0u64]).unwrap();
/// assert_eq!(out.row(0).unwrap(), x.view());
/// ```
pub fn compose<A, B, S>(
    first: &Tableau<A>,
    second: &Tableau<B>,
    out: &mut Tableau<S>,
) -> Result<(), Error>
where
    A: AsRef<[u64]>,
    B: AsRef<[u64]>,
    S: AsRef<[u64]> + AsMut<[u64]>,
{
    check_size("second", first.n(), second.n())?;
    check_size("out", first.n(), out.n())?;
    for r in 0..2 * first.n() {
        let p = first.row(r)?;
        let (x, z) = out.row_mut(r);
        let phase = conjugate_words(second, &p, x, z);
        debug_assert!(phase.is_real());
        out.set_sign(r, phase == Phase::MINUS_ONE);
    }
    Ok(())
}

// Inputs have matching sizes. Products of valid rows preserve zero padding.
fn conjugate_words<A: AsRef<[u64]>, B: AsRef<[u64]>>(
    t: &Tableau<A>,
    p: &Pauli<B>,
    x: &mut [u64],
    z: &mut [u64],
) -> Phase {
    x.fill(0);
    z.fill(0);
    let overlap: u32 = p
        .x()
        .iter()
        .zip(p.z())
        .map(|(x, z)| (x & z).count_ones())
        .sum();
    let mut phase = p.phase().add(overlap);
    let w = words(t.n());
    for q in 0..t.n() {
        for (bits, r) in [(p.x(), q), (p.z(), t.n() + q)] {
            if (bits[q / 64] >> (q % 64)) & 1 != 0 {
                let row = &t.bits()[2 * w * r..2 * w * (r + 1)];
                phase = phase.add(mul_words_assign(x, z, &row[..w], &row[w..]));
                if t.sign(r) {
                    phase = phase.add(2);
                }
            }
        }
    }
    phase
}
