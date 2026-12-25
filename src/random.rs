//! Uniform random Clifford tableaux and random Hermitian Pauli strings.
//!
//! [`random_clifford`] draws one tableau of `out.n()` qubits from the caller's words
//! (design point D10 of `PLAN.md`). Spec: `spec/random_clifford.yaml`.
//! [`random_pauli`] and [`random_pauli_nonidentity`] draw uniform Hermitian Pauli strings.
//! Spec: `spec/random_pauli.yaml`.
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

use crate::error::Error;
use crate::pauli::{Pauli, last_mask, symplectic_words, words};
use crate::tableau::Tableau;

/// Draws used for one row before the source is rejected.
const ROW_DRAW_LIMIT: usize = 1000;

/// Makes a random Clifford operation, where each possible operation is equally likely.
///
/// Draws a Clifford tableau of `n = out.n()` qubits into `out`.
///
/// # Usage
///
/// Fill an existing tableau of `1..=crate::MAX_QUBITS` qubits using a caller's
/// source of independent uniform 64-bit words. Existing rows and signs are replaced.
/// Uniform words give a uniform Clifford modulo global phase; biased words need not.
/// A constant source can exhaust the retry limit. Use [`crate::apply_circuit`]
/// to build a specified operation instead. Cost: `O(n^2 words(n))` plus draws.
///
/// # Errors
///
/// [`Error::InvalidInput`] with `name: "rng"` when one row is still not allowed after
/// 1000 draws. `out` is then the identity tableau. A uniform source fails this with
/// probability below `2^-900`.
///
/// # Examples
///
/// ```
/// use ricemath_pauli::{Tableau, random_clifford};
/// let mut bits = [0u64; 4];
/// let mut signs = [0u64; 1];
/// let mut t = Tableau::identity(1, &mut bits[..], &mut signs[..]).unwrap();
/// // A fixed stream illustrates the calls; use a uniform generator for sampling.
/// let mut words = [1u64, 0, 0, 1, 0].into_iter();
/// random_clifford(&mut t, &mut || words.next().unwrap()).unwrap();
/// assert_eq!(t.bits(), &[1, 0, 0, 1]);
/// assert_eq!(t.signs(), &[0]);
/// ```
///
/// # How it fits
///
/// Make the output with [`Tableau::identity`] first. Then use [`crate::synthesize`] to turn it into
/// gates, or [`crate::conjugate`] to test it on strings. The method is a symplectic form of the
/// [Gram-Schmidt process](https://en.wikipedia.org/wiki/Gram%E2%80%93Schmidt_process).
///
/// # See also
///
/// [`Tableau::identity`] initializes the output storage;
/// [`crate::apply_circuit`] builds a specified Clifford;
/// [`crate::synthesize`] converts a sampled tableau into gates.
///
/// # References
///
/// Kind: algorithm. Method: `docs/methods/random.md#random_clifford`.
/// - Bravyi, S., Maslov, D. (2021), Hadamard-Free Circuits Expose the Structure of the Clifford Group; role: see-also; locator: missing; not read by the authors.
/// - Koenig, R., Smolin, J. A. (2014), How to efficiently select an arbitrary Clifford group element; role: see-also; locator: missing; not read by the authors.
///
/// Source status: not complete yet (no complete source: no full derivation and the source was not read).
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

/// Makes a random Pauli string with a real sign. Each string, including the identity, is equally
/// likely.
///
/// Draws a uniform Hermitian Pauli string into caller-provided storage.
///
/// # Usage
///
/// Fill an existing Pauli string of `1..=crate::MAX_QUBITS` qubits from a caller's source
/// of independent uniform 64-bit words. Existing letters and phase are replaced. The source
/// provides `words(n)` words for x, then `words(n)` for z, then one word for the sign. Bits at
/// or above `n` are discarded. Uniform words give a uniform string among `2 * 4^n` Hermitian
/// strings; biased words need not. Cost: O(words(n)) plus three word groups of draws.
///
/// # Errors
///
/// No error is returned for a valid `Pauli`, since this sampler has no rejection loop.
///
/// # Examples
///
/// ```
/// use ricemath_pauli::random::random_pauli;
/// use ricemath_pauli::{Pauli, Phase};
/// let mut x = [0u64; 1];
/// let mut z = [0u64; 1];
/// let mut p = Pauli::identity(1, &mut x[..], &mut z[..]).unwrap();
/// let mut words = [1u64, 1, 1].into_iter();
/// random_pauli(&mut p, &mut || words.next().unwrap()).unwrap();
/// assert_eq!((p.x(), p.z(), p.phase()), (&[1][..], &[1][..], Phase::MINUS_ONE));
/// ```
///
/// # How it fits
///
/// [`random_pauli_nonidentity`] leaves out the identity. [`random_clifford`] makes a random
/// operation instead.
///
/// # See also
///
/// [`random_pauli_nonidentity`] samples from the nonidentity strings;
/// [`random_clifford`] samples a Clifford tableau.
///
/// # References
///
/// Kind: definition. Method: `docs/methods/random.md#random_pauli`.
/// Source status: complete.
pub fn random_pauli<S, R>(out: &mut Pauli<S>, rng: &mut R) -> Result<(), Error>
where
    S: AsRef<[u64]> + AsMut<[u64]>,
    R: FnMut() -> u64,
{
    let mask = last_mask(out.n());
    let (x, z) = out.words_mut();
    write_masked(x, mask, rng);
    write_masked(z, mask, rng);
    out.set_phase(if rng() & 1 == 1 {
        crate::phase::Phase::MINUS_ONE
    } else {
        crate::phase::Phase::ONE
    });
    Ok(())
}

/// Makes a random Pauli string with a real sign and at least one letter other than `I`.
///
/// Draws a uniform nonidentity Hermitian Pauli string into caller-provided storage.
///
/// # Usage
///
/// Fill an existing Pauli string from a caller's source of independent uniform 64-bit
/// words. It rejects identity letter draws and accepts one of the `2 * (4^n - 1)` nonidentity
/// strings uniformly. Each attempt uses x words followed by z words; the sign word follows
/// the accepted letters. Bits at or above `n` are discarded. Cost: O(words(n)) per attempt.
///
/// # Errors
///
/// [`Error::InvalidInput`] with `name: "rng"` after 1000 all-identity letter draws. On
/// failure, `out` is the identity string with phase +1.
///
/// # Examples
///
/// ```
/// use ricemath_pauli::random::random_pauli_nonidentity;
/// use ricemath_pauli::{Pauli, Phase};
/// let mut x = [0u64; 1];
/// let mut z = [0u64; 1];
/// let mut p = Pauli::identity(1, &mut x[..], &mut z[..]).unwrap();
/// let mut words = [1u64, 0, 0].into_iter();
/// random_pauli_nonidentity(&mut p, &mut || words.next().unwrap()).unwrap();
/// assert_eq!((p.x(), p.z(), p.phase()), (&[1][..], &[0][..], Phase::ONE));
/// ```
///
/// # How it fits
///
/// Use it to get a random error that does something. [`random_pauli`] allows the identity.
///
/// # See also
///
/// [`random_pauli`] also samples the identity string;
/// [`random_clifford`] samples a Clifford tableau.
///
/// # References
///
/// Kind: derived. Method: `docs/methods/random.md#random_pauli_nonidentity`.
/// Source status: complete.
pub fn random_pauli_nonidentity<S, R>(out: &mut Pauli<S>, rng: &mut R) -> Result<(), Error>
where
    S: AsRef<[u64]> + AsMut<[u64]>,
    R: FnMut() -> u64,
{
    let mask = last_mask(out.n());
    let mut accepted = false;
    for _ in 0..ROW_DRAW_LIMIT {
        let (x, z) = out.words_mut();
        write_masked(x, mask, rng);
        write_masked(z, mask, rng);
        if x.iter().any(|&word| word != 0) || z.iter().any(|&word| word != 0) {
            accepted = true;
            break;
        }
    }
    if !accepted {
        let (x, z) = out.words_mut();
        x.fill(0);
        z.fill(0);
        out.set_phase(crate::phase::Phase::ONE);
        return Err(Error::InvalidInput {
            name: "rng",
            reason: "1000 draws gave only identity letters",
        });
    }
    out.set_phase(if rng() & 1 == 1 {
        crate::phase::Phase::MINUS_ONE
    } else {
        crate::phase::Phase::ONE
    });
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
    out.bits()
        .split_at(start)
        .1
        .split_at(2 * w)
        .0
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
    let (ax, az) = bits.split_at(a0).1.split_at(2 * w).0.split_at(w);
    let (bx, bz) = bits.split_at(b0).1.split_at(2 * w).0.split_at(w);
    symplectic_words(ax, az, bx, bz)
}

/// Exclusive-or of row `src` into row `dst`. The rows are distinct.
fn xor_row(bits: &mut [u64], w: usize, dst: usize, src: usize) {
    let len = 2 * w;
    let d0 = len * dst;
    let s0 = len * src;
    if d0 < s0 {
        let (left, right) = bits.split_at_mut(s0);
        xor_words(
            left.split_at_mut(d0).1.split_at_mut(len).0,
            right.split_at(len).0,
        );
    } else {
        let (left, right) = bits.split_at_mut(d0);
        xor_words(
            right.split_at_mut(len).0,
            left.split_at(s0).1.split_at(len).0,
        );
    }
}

fn xor_words(dst: &mut [u64], src: &[u64]) {
    for (d, s) in dst.iter_mut().zip(src) {
        *d ^= *s;
    }
}

#[cfg(test)]
mod tests {
    use super::row_is_zero;
    use crate::tableau::Tableau;

    #[test]
    fn row_is_zero_reads_every_word_of_a_row() {
        // 129 qubits: 3 words per half, so a row has 6 words.
        let mut bits = [0u64; 2 * 129 * 6];
        let mut signs = [0u64; 5];
        let mut t = Tableau::identity(129, &mut bits[..], &mut signs[..]).unwrap();
        // Row 128 is X on qubit 128 (third x word); row 257 is Z on qubit 128 (last z word).
        assert!(!row_is_zero(&t, 128));
        assert!(!row_is_zero(&t, 257));
        let (x, _) = t.row_mut(128);
        x.fill(0);
        assert!(row_is_zero(&t, 128));
    }
}
