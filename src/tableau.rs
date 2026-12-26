//! Clifford tableaux on caller storage: the type, the storage sizes, the identity, the rows and
//! the symplectic check.
//!
//! Design point D5 (`PLAN.md`). A tableau of `n` qubits describes a Clifford operation `C` up
//! to a global phase by the images of the generators under conjugation: row `j` is
//! `C X_j C^dagger` and row `n + j` is `C Z_j C^dagger`, for `j` in `0..n`. Each row is a
//! Hermitian Pauli string, so its phase is `+1` or `-1`: a sign bit.
//!
//! Storage: `bits` holds the `2n` rows, each `2 W` words with `W = words(n)`: first the `W`
//! x words, then the `W` z words (row `r` starts at word `2 W r`); length
//! [`tableau_bits_len`]`(n) = 4 n W`. `signs` holds one bit for each row (bit `r % 64` of word
//! `r / 64`; 1 is the sign `-1`); length [`tableau_signs_len`]`(n) = words(2 n)`. Every bit at or
//! above `n` in a row and at or above `2n` in `signs` is 0.
//!
//! A [`Tableau`] value is always symplectic: [`Tableau::new`] checks it, and every function
//! of the crate that changes a tableau keeps it so.

use crate::error::{Error, check_qubit, check_qubits, check_size};
use crate::pauli::{Pauli, padding_clear, symplectic_words, words};
use crate::phase::Phase;

/// The number of words of the `bits` storage of a tableau of `n` qubits: `4 n words(n)`.
///
/// # Usage
///
/// Use to size the `bits` storage; use [`tableau_signs_len`] for `signs`.
/// `n` is a number of qubits, 1 to [`MAX_QUBITS`](crate::MAX_QUBITS).
/// A common mistake: the result counts `u64` words, not bits or bytes.
///
/// # Errors
///
/// [`Error::InvalidInput`] (name `"n"`) when `n` is not 1 to [`MAX_QUBITS`](crate::MAX_QUBITS).
///
/// # Examples
///
/// ```
/// use ricemath_pauli::tableau_bits_len;
/// fn main() -> Result<(), ricemath_pauli::Error> {
///     assert_eq!(tableau_bits_len(1)?, 4);
///     assert_eq!(tableau_bits_len(65)?, 520);
///     Ok(())
/// }
/// ```
///
/// # How it fits
///
/// Use it with [`crate::tableau_signs_len`] to make the two arrays of a tableau, then call
/// [`Tableau::identity`]. [`crate::words`] gives the size of one row part.
///
/// # See also
///
/// - [`tableau_signs_len`]: the size of the `signs` storage.
/// - [`Tableau::identity`]: takes storage of these sizes.
/// - [`crate::words`]: the words of one bit vector of `n` qubits.
///
/// # References
///
/// Kind: definition. Method: `docs/methods/tableau.md#tableau_bits_len`.
/// Source status: complete.
pub fn tableau_bits_len(n: usize) -> Result<usize, Error> {
    check_qubits(n)?;
    Ok(4 * n * words(n))
}

/// The number of words of the `signs` storage of a tableau of `n` qubits: `words(2 n)`.
///
/// # Usage
///
/// Use to size the `signs` storage; use [`tableau_bits_len`] for `bits`.
/// `n` is a number of qubits, 1 to [`MAX_QUBITS`](crate::MAX_QUBITS).
/// A common mistake: there is one sign bit for each of the `2 n` rows, not for each qubit.
///
/// # Errors
///
/// [`Error::InvalidInput`] (name `"n"`) when `n` is not 1 to [`MAX_QUBITS`](crate::MAX_QUBITS).
///
/// # Examples
///
/// ```
/// use ricemath_pauli::tableau_signs_len;
/// fn main() -> Result<(), ricemath_pauli::Error> {
///     assert_eq!(tableau_signs_len(1)?, 1);
///     assert_eq!(tableau_signs_len(65)?, 3);
///     Ok(())
/// }
/// ```
///
/// # How it fits
///
/// Use it with [`crate::tableau_bits_len`] to size the storage of a tableau, then call
/// [`Tableau::identity`] or [`crate::parse_tableau`].
///
/// # See also
///
/// - [`tableau_bits_len`]: the size of the `bits` storage.
/// - [`Tableau::identity`]: takes storage of these sizes.
/// - [`crate::words`]: the words of one bit vector.
///
/// # References
///
/// Kind: definition. Method: `docs/methods/tableau.md#tableau_signs_len`.
/// Source status: complete.
pub fn tableau_signs_len(n: usize) -> Result<usize, Error> {
    check_qubits(n)?;
    Ok(words(2 * n))
}

/// Checks the sizes and the bits at or above `n` of the storage of a tableau.
fn check_storage(n: usize, bits: &[u64], signs: Option<&[u64]>) -> Result<(), Error> {
    check_size("bits", tableau_bits_len(n)?, bits.len())?;
    if !bits.chunks_exact(words(n)).all(|w| padding_clear(w, n)) {
        return Err(Error::InvalidInput {
            name: "bits",
            reason: "a bit at or above the number of qubits is set",
        });
    }
    if let Some(signs) = signs {
        check_size("signs", tableau_signs_len(n)?, signs.len())?;
        if !padding_clear(signs, 2 * n) {
            return Err(Error::InvalidInput {
                name: "signs",
                reason: "a bit at or above 2 n is set",
            });
        }
    }
    Ok(())
}

/// Tells you if a table of bits can come from a real Clifford operation. Use it to check data that
/// you read from outside.
///
/// True when the rows in `bits` are the images of `X_0 .. X_(n-1), Z_0 .. Z_(n-1)` under a
/// Clifford operation: for rows `r < s`, the symplectic inner product of rows `r` and `s` is 1
/// when `s = r + n` and `r < n`, and 0 otherwise. Signs play no part.
///
/// Cost: `(2n)^2 / 2` inner products of `2 words(n)` words.
///
/// # Usage
///
/// Use to test raw rows; [`Tableau::new`] already runs this check.
/// `n` is a number of qubits, 1 to [`MAX_QUBITS`](crate::MAX_QUBITS).
/// `bits` has [`tableau_bits_len`]`(n)` words: `2 n` rows, x words then z words.
/// A common mistake: rows that are not symplectic give `Ok(false)`, not an error.
///
/// # Errors
///
/// [`Error::InvalidInput`] when `n` is not 1 to [`MAX_QUBITS`](crate::MAX_QUBITS) or a bit at or
/// above `n` is set; [`Error::SizeMismatch`] when `bits` does not have
/// [`tableau_bits_len`]`(n)` words.
///
/// # Examples
///
/// ```
/// use ricemath_pauli::is_symplectic;
/// fn main() -> Result<(), ricemath_pauli::Error> {
///     assert!(is_symplectic(1, &[1, 0, 0, 1])?); // X, Z
///     assert!(!is_symplectic(1, &[1, 0, 1, 0])?); // X, X
///     Ok(())
/// }
/// ```
///
/// # How it fits
///
/// [`crate::parse_tableau`] and [`Tableau::new`] check the same rule. It applies
/// [`crate::symplectic_inner_product`] to each pair of rows, as in the
/// [symplectic](https://en.wikipedia.org/wiki/Symplectic_vector_space) rule.
///
/// # See also
///
/// - [`Tableau::new`]: checks the rows and builds a tableau.
/// - [`crate::symplectic_inner_product`]: the product of one pair of Pauli strings.
/// - [`tableau_bits_len`]: the length `bits` must have.
///
/// # References
///
/// Kind: derived. Method: `docs/methods/tableau.md#is_symplectic`.
/// Source status: complete.
pub fn is_symplectic(n: usize, bits: &[u64]) -> Result<bool, Error> {
    check_qubits(n)?;
    check_storage(n, bits, None)?;
    let w = words(n);
    let rows = bits.chunks_exact(2 * w);
    for (r, a) in rows.clone().enumerate() {
        for (s, b) in rows.clone().enumerate().skip(r + 1) {
            let want = u32::from(r < n && s == r + n);
            let (ax, az) = a.split_at(w);
            let (bx, bz) = b.split_at(w);
            if symplectic_words(ax, az, bx, bz) != want {
                return Ok(false);
            }
        }
    }
    Ok(true)
}

/// A Clifford tableau of `n` qubits on caller storage `S` (always symplectic).
///
/// ```
/// use ricemath_pauli::{Tableau, tableau_bits_len, tableau_signs_len};
/// let mut bits = [0u64; 4];
/// let mut signs = [0u64; 1];
/// assert_eq!((tableau_bits_len(1), tableau_signs_len(1)), (Ok(4), Ok(1)));
/// let t = Tableau::identity(1, &mut bits[..], &mut signs[..]).unwrap();
/// assert_eq!(t.row(1).unwrap().z(), &[1u64][..]); // row 1 is +Z
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Tableau<S> {
    n: usize,
    bits: S,
    signs: S,
}

impl<S: AsRef<[u64]>> Tableau<S> {
    /// A tableau from its storage.
    ///
    /// # Usage
    ///
    /// Use for rows you already have; use [`Tableau::identity`] to start from the identity.
    /// `n` is a number of qubits, 1 to [`MAX_QUBITS`](crate::MAX_QUBITS).
    /// `bits` and `signs` have [`tableau_bits_len`] and [`tableau_signs_len`] words.
    /// A common mistake: bits at or above `n` (rows) or `2 n` (`signs`) must be 0.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] when `n` is not 1 to [`MAX_QUBITS`](crate::MAX_QUBITS) or a bit
    /// at or above `n` (a row) or `2n` (`signs`) is set; [`Error::SizeMismatch`] for a storage
    /// length; [`Error::NotSymplectic`] when the rows are not symplectic ([`is_symplectic`]).
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_pauli::Tableau;
    /// fn main() -> Result<(), ricemath_pauli::Error> {
    ///     // The tableau of H on 1 qubit: rows `+Z`, `+X`.
    ///     let t = Tableau::new(1, &[0u64, 1, 1, 0][..], &[0u64][..])?;
    ///     assert_eq!(t.n(), 1);
    ///     Ok(())
    /// }
    /// ```
    ///
    /// # See also
    ///
    /// - [`Tableau::identity`]: writes the identity over the storage.
    /// - [`is_symplectic`]: the row check alone.
    /// - [`crate::parse_tableau`]: builds a tableau from text.
    ///
    /// # References
    ///
    /// Kind: definition. Method: `docs/methods/tableau.md#tableaunew`.
    /// Source status: complete.
    pub fn new(n: usize, bits: S, signs: S) -> Result<Self, Error> {
        check_qubits(n)?;
        check_storage(n, bits.as_ref(), Some(signs.as_ref()))?;
        if !is_symplectic(n, bits.as_ref())? {
            return Err(Error::NotSymplectic);
        }
        Ok(Self { n, bits, signs })
    }

    /// The number of qubits.
    ///
    /// # Usage
    ///
    /// Use to size buffers that match this tableau.
    /// A common mistake: there are `2 n` rows, not `n`.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_pauli::Tableau;
    /// let t = Tableau::new(1, &[0u64, 1, 1, 0][..], &[0u64][..]).unwrap(); // H
    /// assert_eq!(t.n(), 1);
    /// ```
    ///
    /// # See also
    ///
    /// - [`Tableau::row`]: one of the `2 n` rows.
    /// - [`tableau_bits_len`]: the `bits` length for this `n`.
    ///
    /// # References
    ///
    /// Kind: definition. Method: `docs/methods/tableau.md#tableau-accessors`.
    /// Source status: complete.
    #[must_use]
    pub fn n(&self) -> usize {
        self.n
    }

    /// The `bits` storage.
    ///
    /// # Usage
    ///
    /// Use for the raw row words; use [`Tableau::row`] to read one row as a Pauli string.
    /// A common mistake: row `r` starts at word `2 W r` with `W = words(n)`; signs are not here.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_pauli::Tableau;
    /// let t = Tableau::new(1, &[0u64, 1, 1, 0][..], &[0u64][..]).unwrap(); // H
    /// assert_eq!(t.bits(), &[0, 1, 1, 0][..]);
    /// ```
    ///
    /// # See also
    ///
    /// - [`Tableau::signs`]: the sign bits.
    /// - [`Tableau::row`]: one row with its phase.
    /// - [`tableau_bits_len`]: the length of this slice.
    ///
    /// # References
    ///
    /// Kind: definition. Method: `docs/methods/tableau.md#tableau-accessors`.
    /// Source status: complete.
    #[must_use]
    pub fn bits(&self) -> &[u64] {
        self.bits.as_ref()
    }

    /// The `signs` storage.
    ///
    /// # Usage
    ///
    /// Use for the raw sign words; use [`Tableau::row`] to read the sign as a phase.
    /// A common mistake: bit `r % 64` of word `r / 64` is row `r`, and 1 means `-1`.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_pauli::Tableau;
    /// let t = Tableau::new(1, &[0u64, 1, 1, 0][..], &[0u64][..]).unwrap(); // H
    /// assert_eq!(t.signs(), &[0][..]);
    /// ```
    ///
    /// # See also
    ///
    /// - [`Tableau::bits`]: the row words.
    /// - [`Tableau::row`]: one row with its phase.
    /// - [`tableau_signs_len`]: the length of this slice.
    ///
    /// # References
    ///
    /// Kind: definition. Method: `docs/methods/tableau.md#tableau-accessors`.
    /// Source status: complete.
    #[must_use]
    pub fn signs(&self) -> &[u64] {
        self.signs.as_ref()
    }

    /// Row `r` as a Pauli string with phase `+1` or `-1`: the image of `X_r` for `r < n`, of
    /// `Z_(r - n)` for `n <= r < 2n`.
    ///
    /// # Usage
    ///
    /// Use to read one image; use [`Tableau::bits`] for the raw words.
    /// `r` is a zero-based row, `0..2 n`: the image of `X_r`, or of `Z_(r - n)` when `r >= n`.
    /// A common mistake: row `q` is the image of `X_q`, not of `Z_q` (that is row `n + q`).
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] (name `"r"`) when `r >= 2n`.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_pauli::{Letter, Phase, Tableau};
    /// fn main() -> Result<(), ricemath_pauli::Error> {
    ///     let t = Tableau::new(1, &[0u64, 1, 1, 0][..], &[0u64][..])?; // H
    ///     assert_eq!(t.row(0)?.letter(0)?, Letter::Z);
    ///     assert_eq!(t.row(0)?.phase(), Phase::ONE);
    ///     assert!(t.row(2).is_err());
    ///     Ok(())
    /// }
    /// ```
    ///
    /// # See also
    ///
    /// - [`Tableau::bits`]: all rows as words.
    /// - [`crate::conjugate`]: the image of any Pauli string.
    /// - [`crate::write_tableau`]: all rows as text.
    ///
    /// # References
    ///
    /// Kind: definition. Method: `docs/methods/tableau.md#tableaurow`.
    /// Source status: complete.
    pub fn row(&self, r: usize) -> Result<Pauli<&[u64]>, Error> {
        check_qubit("r", r, 2 * self.n)?;
        let w = words(self.n);
        let row = self.bits().split_at(2 * w * r).1.split_at(2 * w).0;
        let (x, z) = row.split_at(w);
        let phase = if self.sign(r) {
            Phase::MINUS_ONE
        } else {
            Phase::ONE
        };
        Pauli::new(self.n, phase, x, z)
    }

    /// The same tableau on borrowed storage.
    ///
    /// # Usage
    ///
    /// Use to pass this tableau on borrowed `&[u64]` storage without a copy of the words.
    /// A common mistake: a view is read-only, so no gate can be applied to it.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_pauli::Tableau;
    /// let t = Tableau::new(1, &[0u64, 1, 1, 0][..], &[0u64][..]).unwrap(); // H
    /// let v = t.view();
    /// assert_eq!((v.n(), v.bits()), (t.n(), t.bits()));
    /// ```
    ///
    /// # See also
    ///
    /// - [`Tableau::bits`]: only the row words.
    /// - [`Tableau::signs`]: only the sign words.
    ///
    /// # References
    ///
    /// Kind: definition. Method: `docs/methods/tableau.md#tableau-accessors`.
    /// Source status: complete.
    #[must_use]
    pub fn view(&self) -> Tableau<&[u64]> {
        Tableau {
            n: self.n,
            bits: self.bits.as_ref(),
            signs: self.signs.as_ref(),
        }
    }

    /// The sign bit of row `r < 2n` (crate-internal; true is `-1`).
    pub(crate) fn sign(&self, r: usize) -> bool {
        self.signs()
            .get(r / 64)
            .is_some_and(|word| (word >> (r % 64)) & 1 == 1)
    }
}

impl<S: AsRef<[u64]> + AsMut<[u64]>> Tableau<S> {
    /// The identity tableau of `n` qubits (rows `+X_j`, then `+Z_j`), written over the storage.
    ///
    /// # Usage
    ///
    /// Use to start a circuit; use [`Tableau::new`] to keep rows already in the storage.
    /// `n` is a number of qubits, 1 to [`MAX_QUBITS`](crate::MAX_QUBITS).
    /// `bits` and `signs` have [`tableau_bits_len`] and [`tableau_signs_len`] words.
    /// A common mistake: the old content of the storage is overwritten.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] when `n` is not 1 to [`MAX_QUBITS`](crate::MAX_QUBITS);
    /// [`Error::SizeMismatch`] for a storage length.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_pauli::Tableau;
    /// fn main() -> Result<(), ricemath_pauli::Error> {
    ///     let mut bits = [0u64; 4];
    ///     let mut signs = [0u64; 1];
    ///     let t = Tableau::identity(1, &mut bits[..], &mut signs[..])?;
    ///     assert_eq!(t.bits(), &[1, 0, 0, 1][..]); // +X, +Z
    ///     Ok(())
    /// }
    /// ```
    ///
    /// # See also
    ///
    /// - [`Tableau::new`]: checks and keeps existing rows.
    /// - [`crate::apply_circuit`]: applies gates to this start.
    /// - [`tableau_bits_len`]: sizes the storage.
    ///
    /// # References
    ///
    /// Kind: definition. Method: `docs/methods/tableau.md#tableauidentity`.
    /// Source status: complete.
    pub fn identity(n: usize, bits: S, signs: S) -> Result<Self, Error> {
        check_qubits(n)?;
        check_size("bits", tableau_bits_len(n)?, bits.as_ref().len())?;
        check_size("signs", tableau_signs_len(n)?, signs.as_ref().len())?;
        let mut t = Self { n, bits, signs };
        t.reset();
        Ok(t)
    }

    /// Sets this tableau to the identity (crate-internal: also a reset after a failure).
    pub(crate) fn reset(&mut self) {
        let n = self.n;
        let (bits, signs) = self.storage_mut();
        bits.fill(0);
        signs.fill(0);
        for j in 0..n {
            if let Some(word) = self.row_mut(j).0.get_mut(j / 64) {
                *word = 1 << (j % 64);
            }
            if let Some(word) = self.row_mut(n + j).1.get_mut(j / 64) {
                *word = 1 << (j % 64);
            }
        }
    }

    /// The x and z words of row `r < 2n` for a change (crate-internal: the caller keeps the
    /// tableau symplectic and the bits at or above `n` at 0).
    pub(crate) fn row_mut(&mut self, r: usize) -> (&mut [u64], &mut [u64]) {
        let w = words(self.n);
        self.bits
            .as_mut()
            .split_at_mut(2 * w * r)
            .1
            .split_at_mut(2 * w)
            .0
            .split_at_mut(w)
    }

    /// All rows for a change, and the signs (crate-internal; same rule as `row_mut`).
    pub(crate) fn storage_mut(&mut self) -> (&mut [u64], &mut [u64]) {
        (self.bits.as_mut(), self.signs.as_mut())
    }

    /// Sets the sign bit of row `r < 2n` (crate-internal; true is `-1`).
    pub(crate) fn set_sign(&mut self, r: usize, minus: bool) {
        if let Some(s) = self.signs.as_mut().get_mut(r / 64) {
            *s = (*s & !(1 << (r % 64))) | (u64::from(minus) << (r % 64));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Tableau, is_symplectic, tableau_bits_len, tableau_signs_len};
    use crate::{Error, Phase};

    #[test]
    fn identity_rows_and_sizes() {
        let mut bits = [9u64; 4 * 65 * 2];
        let mut signs = [7u64; 3];
        let mut t = Tableau::identity(65, &mut bits[..], &mut signs[..]).unwrap();
        assert_eq!(t.row(64).unwrap().x(), &[0, 1][..]);
        assert_eq!(t.row(65 + 64).unwrap().z(), &[0, 1][..]);
        assert_eq!(t.row(0).unwrap().phase(), Phase::ONE);
        assert!(t.row(130).is_err());
        t.set_sign(129, true);
        assert_eq!(t.row(129).unwrap().phase(), Phase::MINUS_ONE);
        assert_eq!(t.signs()[2], 2);
        t.set_sign(129, false);
        t.row_mut(0).0[0] = 0;
        t.reset();
        assert_eq!(t.row(0).unwrap().x(), &[1, 0][..]);
        assert!(is_symplectic(65, t.bits()).unwrap());
        assert_eq!(tableau_bits_len(65), Ok(520));
        assert_eq!(tableau_signs_len(65), Ok(3));
        assert!(tableau_bits_len(0).is_err());
    }

    #[test]
    fn new_checks() {
        let s0: &[u64] = &[0];
        assert!(Tableau::new(1, &[1, 0, 0, 1][..], s0).is_ok());
        assert_eq!(
            Tableau::new(1, &[1, 0, 1, 0][..], s0),
            Err(Error::NotSymplectic)
        );
        assert!(matches!(
            Tableau::new(1, &[1, 0, 0, 3][..], s0),
            Err(Error::InvalidInput { name: "bits", .. })
        ));
        assert!(matches!(
            Tableau::new(1, &[1, 0, 0, 1][..], &[4][..]),
            Err(Error::InvalidInput { name: "signs", .. })
        ));
        assert!(matches!(
            Tableau::new(1, &[1, 0, 0][..], s0),
            Err(Error::SizeMismatch { name: "bits", .. })
        ));
        assert!(Tableau::new(1, &[1, 0, 0, 1][..], &[0, 0][..]).is_err());
    }
}
