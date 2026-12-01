//! A uniform random Clifford tableau.
//!
//! [`random_clifford`] draws one tableau of `out.n()` qubits from the caller's words
//! (design point D10 of `PLAN.md`). Spec: `spec/random_clifford.yaml`.
//!
//! Signature:
//!
//! ```text
//! pub fn random_clifford<S: AsRef<[u64]> + AsMut<[u64]>, R: FnMut() -> u64>(out: &mut Tableau<S>, rng: &mut R) -> Result<(), Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/random_clifford.yaml` | `random_clifford` | `tableaux.tsv` (all 24 and 11520 tableaux of 1 and 2 qubits) |
//!
//! `rng` gives independent uniform 64-bit words (the caller's generator; the crate has none).
//! The result is uniform over the Clifford group of `n = out.n()` qubits modulo global phase
//! (all `|Sp(2n, 2)| 4^n` tableaux, 24 for 1 qubit, 11520 for 2) when `rng` is uniform.
//!
//! Method (design point D10 of `PLAN.md`: a symplectic Gram-Schmidt process, written from the
//! definition). Build the rows in the order `X_0, Z_0, X_1, Z_1, ...` (row `j` of `out`, then
//! row `n + j`). For the pair `j`, let `W` be the span of the `2j` rows made so far (a
//! symplectic basis: `<X_i, Z_i> = 1`, every other pair 0). The projection of a vector `v`
//! (2 `words(n)` words: x words, then z words) onto the symplectic complement of `W` is
//! `v' = v + sum_(i < j) (<v, Z_i> X_i + <v, X_i> Z_i)` (`+` is exclusive or; `<,>` the
//! symplectic inner product, `crate::pauli::symplectic_words`).
//!
//! ```text
//! row X_j: draw v (words(n) x words, then words(n) z words, one rng() call each, bits at or
//!          above n cleared), v' = projection of v; draw again while v' = 0.
//! row Z_j: draw v, v' = projection of v; draw again while <X_j, v'> = 0.
//! signs:   after all rows, draw words(2n) words for the sign bits (bits at or above 2n cleared).
//! ```
//!
//! `v'` is uniform on the complement (a projection maps the same number of vectors to each
//! point), so each choice is uniform over its allowed set, and the count of the choices is
//! `prod_j (4^(n-j) - 1) 4^(n-j) / 2 = |Sp(2n, 2)|`: each symplectic basis comes once. A draw
//! loop stops after 1000 draws for one row: then the function sets `out` to the identity and
//! returns `Error::InvalidInput { name: "rng", .. }` (a uniform source fails this with
//! probability below 2^-900). Cost: O(n^2 words(n)) plus the draws.

#![expect(
    clippy::indexing_slicing,
    reason = "lint standard v1 baseline: refactory clears it"
)]

use crate::error::Error;
use crate::pauli::{last_mask, symplectic_words, words};
use crate::tableau::Tableau;

/// Draws used for one row before the source is rejected.
const ROW_DRAW_LIMIT: usize = 1000;

/// Draws a Clifford tableau of `n = out.n()` qubits into `out`.
///
/// The law is uniform over the `|Sp(2n, 2)| 4^n` tableaux (the Clifford group modulo
/// global phase) when `rng` yields independent uniform 64-bit words. `rng` is the
/// caller's generator: this crate has none. One call of `rng` supplies one word. For
/// row `X_j` and then row `Z_j`, `j` from 0 to `n - 1`, a candidate is `words(n)` x
/// words and then `words(n)` z words, with the bits at or above `n` cleared. The row is
/// the projection of that candidate onto the symplectic complement of the pairs already
/// chosen. A zero `X_j`, or a `Z_j` with `<X_j, Z_j> = 0`, is drawn again. After
/// the rows, `words(2n)` words are the sign bits, with the bits at or above `2n` cleared.
///
/// Cost: `O(n^2 words(n))` word operations, plus the draws.
///
/// # Errors
///
/// [`Error::InvalidInput`] with `name: "rng"` when one row is still not allowed after
/// 1000 draws. `out` is then the identity tableau. A uniform source fails this with
/// probability below `2^-900`.
///
/// # Example
///
/// ```
/// use ricemath_pauli::Tableau;
/// let mut bits = [0u64; 4];
/// let mut signs = [0u64; 1];
/// let mut t = Tableau::identity(1, &mut bits[..], &mut signs[..]).unwrap();
/// // Low bits: X = (1, 0), then Z = (0, 1). The sign word keeps two bits.
/// let mut words = [0b1011u64, 0b1100, 0b10, 0b11, 0b101].into_iter();
/// let mut rng = || words.next().unwrap();
/// ricemath_pauli::random::random_clifford(&mut t, &mut rng).unwrap();
/// assert_eq!(t.bits(), &[1, 0, 0, 1]);
/// assert_eq!(t.signs(), &[1]);
/// ```
pub fn random_clifford<S, R>(out: &mut Tableau<S>, rng: &mut R) -> Result<(), Error>
where
    S: AsRef<[u64]> + AsMut<[u64]>,
    R: FnMut() -> u64,
{
    let n = out.n();
    let mask = last_mask(n);
    for j in 0..n {
        if !draw_row(out, j, j, mask, rng, false) || !draw_row(out, n + j, j, mask, rng, true) {
            out.reset();
            return Err(Error::InvalidInput {
                name: "rng",
                reason: "1000 draws for one row gave no allowed vector",
            });
        }
    }
    let sign_mask = last_mask(2 * n);
    let (_, signs) = out.storage_mut();
    write_masked(signs, sign_mask, rng);
    Ok(())
}

/// Writes one candidate into row `dst` and keeps the first allowed projection.
///
/// `z_row` selects the test `<X_pairs, row> = 1`. Otherwise the row must be nonzero.
/// Both tests run on the projected row. `mask` clears the bits at or above `n`.
fn draw_row<S, R>(
    out: &mut Tableau<S>,
    dst: usize,
    pairs: usize,
    mask: u64,
    rng: &mut R,
    z_row: bool,
) -> bool
where
    S: AsRef<[u64]> + AsMut<[u64]>,
    R: FnMut() -> u64,
{
    for _ in 0..ROW_DRAW_LIMIT {
        {
            let (x, z) = out.row_mut(dst);
            write_masked(x, mask, rng);
            write_masked(z, mask, rng);
        }
        project(out, dst, pairs);
        let allowed = if z_row {
            row_product(out, pairs, dst) == 1
        } else {
            !row_is_zero(out, dst)
        };
        if allowed {
            return true;
        }
    }
    false
}

/// `v += sum_{i < pairs} (<v, Z_i> X_i + <v, X_i> Z_i)`, stored in row `dst`.
///
/// Both products are read before either row is added. A correction for pair `i`
/// does not change the products with pair `k > i`: the stored rows are a symplectic
/// basis, so that correction is orthogonal to the later pair.
fn project<S: AsRef<[u64]> + AsMut<[u64]>>(out: &mut Tableau<S>, dst: usize, pairs: usize) {
    let n = out.n();
    let w = words(n);
    let (bits, _) = out.storage_mut();
    for i in 0..pairs {
        let with_z = symplectic_at(bits, w, dst, n + i);
        let with_x = symplectic_at(bits, w, dst, i);
        if with_z == 1 {
            xor_row(bits, w, dst, i);
        }
        if with_x == 1 {
            xor_row(bits, w, dst, n + i);
        }
    }
}

/// One `rng` word per slot. Only the last word is masked: it holds the padding bits.
fn write_masked<R: FnMut() -> u64>(dest: &mut [u64], mask: u64, rng: &mut R) {
    let Some((last, head)) = dest.split_last_mut() else {
        return;
    };
    for slot in head {
        *slot = rng();
    }
    *last = rng() & mask;
}

fn row_is_zero<S: AsRef<[u64]>>(out: &Tableau<S>, r: usize) -> bool {
    let w = words(out.n());
    let start = 2 * w * r;
    out.bits()[start..start + 2 * w]
        .iter()
        .all(|&word| word == 0)
}

fn row_product<S: AsRef<[u64]>>(out: &Tableau<S>, a: usize, b: usize) -> u32 {
    let w = words(out.n());
    symplectic_at(out.bits(), w, a, b)
}

fn symplectic_at(bits: &[u64], w: usize, a: usize, b: usize) -> u32 {
    let a0 = 2 * w * a;
    let b0 = 2 * w * b;
    symplectic_words(
        &bits[a0..a0 + w],
        &bits[a0 + w..a0 + 2 * w],
        &bits[b0..b0 + w],
        &bits[b0 + w..b0 + 2 * w],
    )
}

/// Exclusive-or of row `src` into row `dst`. The rows are distinct.
fn xor_row(bits: &mut [u64], w: usize, dst: usize, src: usize) {
    let len = 2 * w;
    let d0 = len * dst;
    let s0 = len * src;
    if d0 < s0 {
        let (left, right) = bits.split_at_mut(s0);
        xor_words(&mut left[d0..d0 + len], &right[..len]);
    } else {
        let (left, right) = bits.split_at_mut(d0);
        xor_words(&mut right[..len], &left[s0..s0 + len]);
    }
}

fn xor_words(dst: &mut [u64], src: &[u64]) {
    for (d, s) in dst.iter_mut().zip(src) {
        *d ^= *s;
    }
}
