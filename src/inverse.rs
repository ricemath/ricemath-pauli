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

use crate::error::{Error, check_size};
use crate::pauli::{Pauli, words};
use crate::phase::Phase;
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
    t.bits()
        .get(base + i / 64)
        .is_some_and(|word| (word >> (i % 64)) & 1 == 1)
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
    let (rx, rz) = bits.split_at(start).1.split_at(2 * w).0.split_at(w);
    let inc = {
        let (ox, oz) = out.row_mut(acc);
        crate::pauli::mul_words_assign(ox, oz, rx, rz)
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
            if let Some(word) = x.get_mut(q / 64) {
                *word |= 1 << (q % 64);
            }
        }
        if bit_of_v(t, r, q, false) {
            if let Some(word) = z.get_mut(q / 64) {
                *word |= 1 << (q % 64);
            }
        }
    }
}

/// Gives the operation that undoes a Clifford operation.
///
/// The tableau of the inverse Clifford operation, written into `out`.
///
/// # Usage
///
/// Use this to undo a Clifford operation stored as a tableau. For one gate, use
/// [`crate::Gate::inverse`] instead. `t` and the caller-provided `out` must have the same
/// `1..=16384` qubits. Inverting only the bits misses the signs; this computes both.
///
/// Cost: `O(n^2 words(n))`, with no scratch storage.
///
/// # Errors
///
/// Returns [`Error::SizeMismatch`] when `out` has another number of qubits than `t`.
/// The output is unchanged on error.
///
/// # Examples
///
/// The inverse of the tableau `+Y,+Z` of `S` is `-Y,+Z`, the tableau of `S^dagger`.
///
/// ```
/// use ricemath_pauli::{inverse, Tableau};
/// let s = Tableau::new(1, &[1u64, 1, 0, 1][..], &[0u64][..]).unwrap();
/// let mut bits = [0u64; 4];
/// let mut signs = [0u64; 1];
/// let mut out = Tableau::identity(1, &mut bits[..], &mut signs[..]).unwrap();
/// inverse(&s, &mut out).unwrap();
/// assert_eq!(out.bits(), &[1u64, 1, 0, 1][..]);
/// assert_eq!(out.signs(), &[1u64][..]);
/// ```
///
/// # How it fits
///
/// [`conjugate_inverse`] pulls one Pauli string back without building this tableau.
/// [`crate::circuit::invert_circuit`] inverts a gate list. The bits use the
/// [transpose](https://en.wikipedia.org/wiki/Transpose) of a [symplectic
/// matrix](https://en.wikipedia.org/wiki/Symplectic_matrix).
///
/// # See also
///
/// - [`crate::compose()`] combines an operation with its inverse to obtain the identity.
/// - [`crate::conjugate`] transforms a Pauli string by a tableau.
/// - [`crate::Gate::inverse`] reverses a single gate.
///
/// # References
///
/// Kind: derived. Method: `docs/methods/inverse.md#inverse`.
/// - Aaronson, S., Gottesman, D. (2004), Improved simulation of stabilizer circuits; role: see-also; locator: missing; not read by the authors.
///
/// Source status: complete.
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

/// Pulls a Pauli string back through the Clifford operation stored in `t`.
///
/// # Usage
///
/// Computes `C^dagger P C` without constructing the inverse tableau. `work` must contain
/// `2 * words(t.n())` words for the conjugated intermediate Pauli.
///
/// # Errors
///
/// Returns [`Error::SizeMismatch`] for a size mismatch, or [`Error::BufferTooSmall`] for short
/// scratch storage. The output remains unchanged on error.
///
/// # Examples
///
/// ```
/// use ricemath_pauli::{Pauli, Phase, Tableau};
/// use ricemath_pauli::inverse::conjugate_inverse;
/// let (mut bits, mut signs) = ([0u64; 4], [0u64; 1]);
/// let t = Tableau::identity(1, &mut bits[..], &mut signs[..]).unwrap();
/// let p = Pauli::new(1, Phase::I, [1u64], [0u64]).unwrap();
/// let mut out = Pauli::identity(1, [0u64], [0u64]).unwrap();
/// conjugate_inverse(&t, &p, &mut out, &mut [0u64; 2]).unwrap();
/// assert_eq!(out, p);
/// ```
///
/// # How it fits
///
/// Use it in place of [`inverse()`] followed by [`crate::conjugate`] when you have one string to
/// pull back.
///
/// # See also
///
/// [`crate::conjugate`] applies the forward transform; [`inverse`] builds inverse tableau.
///
/// # References
///
/// Kind: derived. Method: `docs/methods/inverse.md#conjugate_inverse`.
/// - Aaronson, S., Gottesman, D. (2004), Improved simulation of stabilizer circuits; role: see-also; locator: missing; not read by the authors.
///
/// Source status: complete.
pub fn conjugate_inverse<A, B, S>(
    t: &Tableau<A>,
    p: &Pauli<B>,
    out: &mut Pauli<S>,
    work: &mut [u64],
) -> Result<(), Error>
where
    A: AsRef<[u64]>,
    B: AsRef<[u64]>,
    S: AsRef<[u64]> + AsMut<[u64]>,
{
    check_size("p", t.n(), p.n())?;
    check_size("out", t.n(), out.n())?;
    let w = words(t.n());
    if work.len() < 2 * w {
        return Err(Error::BufferTooSmall {
            needed: 2 * w,
            found: work.len(),
        });
    }
    let mut exponent = p.phase().exponent();
    let (x, z) = out.words_mut();
    x.fill(0);
    z.fill(0);
    for j in 0..t.n() {
        let xr = t.row(j)?;
        let zr = t.row(t.n() + j)?;
        let xb = crate::pauli::symplectic_inner_product(p, &zr)?;
        let zb = crate::pauli::symplectic_inner_product(p, &xr)?;
        *x.get_mut(j / 64).ok_or(Error::InvalidInput {
            name: "out",
            reason: "missing x word",
        })? |= u64::from(xb) << (j % 64);
        *z.get_mut(j / 64).ok_or(Error::InvalidInput {
            name: "out",
            reason: "missing z word",
        })? |= u64::from(zb) << (j % 64);
    }
    out.set_phase(Phase::ONE);
    let (rx, rz) = work.split_at_mut(w);
    let phase = conjugate_words(t, out, rx, rz);
    exponent = ((u32::from(exponent) + 4 - u32::from(phase.exponent())) % 4) as u8;
    out.set_phase(Phase::from_exponent(u32::from(exponent)));
    Ok(())
}

fn conjugate_words<A: AsRef<[u64]>, B: AsRef<[u64]>>(
    t: &Tableau<A>,
    p: &Pauli<B>,
    x: &mut [u64],
    z: &mut [u64],
) -> Phase {
    use crate::pauli::mul_words_assign;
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
        for (bits, row_index) in [(p.x(), q), (p.z(), t.n() + q)] {
            if bits
                .get(q / 64)
                .is_some_and(|word| (word >> (q % 64)) & 1 != 0)
            {
                let start = 2 * w * row_index;
                let row = t.bits().split_at(start).1.split_at(2 * w).0;
                let (rx, rz) = row.split_at(w);
                phase = phase.add(mul_words_assign(x, z, rx, rz));
                if t.sign(row_index) {
                    phase = phase.add(2);
                }
            }
        }
    }
    phase
}
