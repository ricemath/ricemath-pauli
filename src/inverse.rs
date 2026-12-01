//! The inverse of a Clifford tableau.
//!
//! Status: implemented. Row `INVERSE` wrote this module and its test file `tests/inverse.rs`,
//! and set `status: implemented` in `spec/inverse.yaml`.
//!
//! Function to write (keep the signature exactly):
//!
//! ```text
//! pub fn inverse<A: AsRef<[u64]>, S: AsRef<[u64]> + AsMut<[u64]>>(t: &Tableau<A>, out: &mut Tableau<S>) -> Result<(), Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/inverse.yaml` | `inverse` | `ops.tsv` rows `inverse` |
//!
//! Method (design point D5 of `PLAN.md`). The bits: the rows of `t` form the symplectic matrix
//! `M` (row `r` = the x bits, then the z bits), and `M^-1 = Omega M^T Omega` with
//! `Omega = [[0, I], [I, 0]]`. So for `i, q` in `0..n`:
//!
//! ```text
//! out row i      (image of X_i): x bit q = z bit i of t row n+q;  z bit q = z bit i of t row q
//! out row n + i  (image of Z_i): x bit q = x bit i of t row n+q;  z bit q = x bit i of t row q
//! ```
//!
//! The signs, with no scratch storage (row `r` of `out` is the accumulator): for each row `r`,
//! let `v` be its bits by the rule above (read from `t`). (1) Set row `r` of `out` to 0 and
//! `k = |v_x & v_z|`. (2) For `j` in `0..n` in rising order: when `v_x[j] = 1`, multiply row `r`
//! on the right by row `j` of `t` with `crate::pauli::mul_words_assign` and add its increment
//! and 2 when row `j` of `t` has sign `-1` to `k`; then the same for `v_z[j]` and row `n + j`.
//! (3) Row `r` now holds the bits of `X_r` (`r < n`) or `Z_(r - n)`, and `k mod 4` is 0 or 2: the
//! sign bit of row `r` is 1 when it is 2. (Reason: `t` maps `v` to `i^k` times that generator,
//! so the inverse maps the generator to `i^(-k) v`.) (4) Write the bits `v` into row `r`.
//! `Error::SizeMismatch` when `out` has another `n` (checked first). Cost: O(n^2 words(n)).
//! This row does not need `crate::compose`.

#![expect(
    clippy::indexing_slicing,
    reason = "lint standard v1 baseline: refactory clears it"
)]

use crate::error::{Error, check_size};
use crate::pauli::words;
use crate::tableau::Tableau;

/// Bit `q` of the x half (`x_half`) or the z half of the bits `v` of inverse row `r`.
///
/// Read from `t` by the index rule of the module doc: an x bit comes from row `n + q` and a
/// z bit from row `q`; row `r < n` reads a z bit of that row, row `r >= n` an x bit.
fn bit_of_v<A: AsRef<[u64]>>(t: &Tableau<A>, r: usize, q: usize, x_half: bool) -> bool {
    let n = t.n();
    let i = if r < n { r } else { r - n };
    let row = if x_half { n + q } else { q };
    let w = words(n);
    // Row `r < n` reads a z word; row `r >= n` reads an x word.
    let base = 2 * w * row + if r < n { w } else { 0 };
    (t.bits()[base + i / 64] >> (i % 64)) & 1 == 1
}

/// Multiplies accumulator row `acc` on the right by row `src` of `t` and adds the phase to `k`.
fn mul_by_row<A, S>(t: &Tableau<A>, out: &mut Tableau<S>, acc: usize, src: usize, k: &mut u32)
where
    A: AsRef<[u64]>,
    S: AsRef<[u64]> + AsMut<[u64]>,
{
    let minus = t.sign(src);
    let w = words(t.n());
    let start = 2 * w * src;
    let bits = t.bits();
    let inc = {
        let (ox, oz) = out.row_mut(acc);
        crate::pauli::mul_words_assign(
            ox,
            oz,
            &bits[start..start + w],
            &bits[start + w..start + 2 * w],
        )
    };
    *k = k.wrapping_add(inc);
    if minus {
        *k = k.wrapping_add(2);
    }
}

/// Writes the bits `v` of inverse row `r` over the accumulator.
fn write_v<A, S>(t: &Tableau<A>, out: &mut Tableau<S>, r: usize)
where
    A: AsRef<[u64]>,
    S: AsRef<[u64]> + AsMut<[u64]>,
{
    let n = t.n();
    let (x, z) = out.row_mut(r);
    x.fill(0);
    z.fill(0);
    for q in 0..n {
        if bit_of_v(t, r, q, true) {
            x[q / 64] |= 1 << (q % 64);
        }
        if bit_of_v(t, r, q, false) {
            z[q / 64] |= 1 << (q % 64);
        }
    }
}

/// The tableau of the inverse Clifford operation, written into `out`.
///
/// The bits are `M^-1 = Omega M^T Omega`. The rows of `t` are the matrix `M` (row `r` is the
/// x bits, then the z bits) and `Omega = [[0, I], [I, 0]]`. For `i` and `q` in `0..n`, row
/// `i` of the inverse (the image of `X_i`) takes x bit `q` from z bit `i` of row `n + q` of
/// `t` and z bit `q` from z bit `i` of row `q`. Row `n + i` (the image of `Z_i`) takes those
/// same positions from the x half of `t`.
///
/// The sign of each row is computed in that row, with no scratch storage. `t` sends the bits
/// `v` of the row to `i^k` times the generator, so the inverse sends the generator to
/// `i^(-k) v`. The sign bit is 1 when `k mod 4` is 2.
///
/// Cost: `O(n^2 words(n))`.
///
/// # Errors
///
/// [`Error::SizeMismatch`] when `out` has another number of qubits than `t`.
///
/// # Example
///
/// The inverse of the tableau `+Y,+Z` of `S` is `-Y,+Z`, the tableau of `S^dagger`.
///
/// ```
/// use ricemath_pauli::Tableau;
/// use ricemath_pauli::inverse::inverse;
/// let s = Tableau::new(1, &[1u64, 1, 0, 1][..], &[0u64][..]).unwrap();
/// let mut bits = [0u64; 4];
/// let mut signs = [0u64; 1];
/// let mut out = Tableau::identity(1, &mut bits[..], &mut signs[..]).unwrap();
/// inverse(&s, &mut out).unwrap();
/// assert_eq!(out.bits(), &[1u64, 1, 0, 1][..]);
/// assert_eq!(out.signs(), &[1u64][..]);
/// ```
pub fn inverse<A: AsRef<[u64]>, S: AsRef<[u64]> + AsMut<[u64]>>(
    t: &Tableau<A>,
    out: &mut Tableau<S>,
) -> Result<(), Error> {
    check_size("out", t.n(), out.n())?;
    let n = t.n();
    for r in 0..2 * n {
        // (1) Row `r` is the accumulator until step 4. `k` starts at `|v_x & v_z|`.
        {
            let (x, z) = out.row_mut(r);
            x.fill(0);
            z.fill(0);
        }
        let mut k = 0u32;
        for q in 0..n {
            if bit_of_v(t, r, q, true) && bit_of_v(t, r, q, false) {
                k = k.wrapping_add(1);
            }
        }
        // (2) Right-multiply by the rows that `v` selects, the X factor before the Z factor.
        for j in 0..n {
            if bit_of_v(t, r, j, true) {
                mul_by_row(t, out, r, j, &mut k);
            }
            if bit_of_v(t, r, j, false) {
                mul_by_row(t, out, r, n + j, &mut k);
            }
        }
        // (3) `k mod 4` is 0 or 2; the sign bit is 1 when it is 2.
        out.set_sign(r, k % 4 == 2);
        // (4) The accumulator held the generator; the inverse row is `v`.
        write_v(t, out, r);
    }
    Ok(())
}
