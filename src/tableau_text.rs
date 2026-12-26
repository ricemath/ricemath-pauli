//! The text form of a Clifford tableau: parse and write.
//!
//! Row `TABLEAU-TEXT`; specification: `spec/tableau_text.yaml`; tests: `tests/tableau_text.rs`.
//!
//! Functions to write (keep each signature exactly; the spec file holds the rules, the
//! citations and the routes):
//!
//! ```text
//! pub fn parse_tableau<'a>(s: &str, bits: &'a mut [u64], signs: &'a mut [u64]) -> Result<Tableau<&'a mut [u64]>, Error>
//! pub fn write_tableau<S: AsRef<[u64]>, W: core::fmt::Write>(t: &Tableau<S>, w: &mut W) -> core::fmt::Result
//! impl<S: AsRef<[u64]>> core::fmt::Display for Tableau<S>   (calls write_tableau)
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/tableau_text.yaml` | `parse_tableau`, `write_tableau` | `text.tsv parse_tableau` |
//!
//! The text form (design point D8 of `PLAN.md`): the `2n` rows (row `j` is the image of `X_j`,
//! row `n + j` the image of `Z_j`) separated by `,` with no space, each a sign `+` or `-` and
//! `n` letters of `IXYZ`, qubit 0 first; for example `+Z,+X` is the Hadamard gate. `write_tableau`
//! always writes the sign. `parse_tableau` accepts a row with no sign (`+`) and refuses the signs
//! `i`, `+i`, `-i` (a row of a tableau is Hermitian). `n` is the number of letters of the first
//! row; `n > MAX_QUBITS` is `Error::InvalidInput` (name `"n"`). A row with another number of
//! letters, a number of rows other than `2n`, an empty row or a bad byte is `Error::Parse` with
//! the byte position of the fault. `bits` and `signs` must have at least `tableau_bits_len(n)` and
//! `tableau_signs_len(n)` words, else `Error::BufferTooSmall`. The result uses the first words of
//! each. Rows that are not symplectic give `Error::NotSymplectic` (from `Tableau::new`).
//!
//! The checks come in this order: `Error::Parse` (the whole text), then `n`, then
//! `Error::BufferTooSmall`, then `Error::NotSymplectic`. Method: a first pass over the bytes
//! checks the shape and counts `n`; a second pass writes the letters straight into the row words
//! of the storage layout of `src/tableau.rs` (row `r` at word `2 words(n) r`: x words, then z
//! words) and the sign bits (all other words of the used part set to 0); then
//! `Tableau::new(n, &mut bits[..len], &mut signs[..slen])`. Do not call `crate::text` (another
//! row writes it): write the letter loop in this module.

use core::fmt;

use crate::error::Error;
use crate::pauli::words;
use crate::tableau::{Tableau, tableau_bits_len, tableau_signs_len};

/// Parses comma-separated Hermitian Pauli rows, each with an optional `+` or `-` sign.
/// The first row determines `n`; exactly `2n` rows of `n` letters are required.
/// Only the required prefix of each buffer is used; trailing words are preserved.
///
/// # Usage
///
/// Use it to read a whole Clifford tableau; for one Pauli string use
/// [`parse_pauli`](crate::parse_pauli). `n` is 1 to [`MAX_QUBITS`](crate::MAX_QUBITS) qubits.
/// `bits` and `signs` need at least [`tableau_bits_len`]`(n)` and
/// [`tableau_signs_len`]`(n)` words (`u64`). Rows `0..n` are the images of `X_j`, rows
/// `n..2n` those of `Z_j`. Common mistakes: spaces between rows, or a phase `i` on a row
/// (rows are Hermitian).
///
/// # Errors
///
/// Checks the entire text for [`Error::Parse`] (empty row, bad byte, unequal row lengths,
/// row count other than `2n`) before checking `n` for [`Error::InvalidInput`] (more than
/// `MAX_QUBITS` letters), storage lengths for [`Error::BufferTooSmall`], and the rows for
/// [`Error::NotSymplectic`], in that order. Parse positions are byte offsets.
///
/// # Examples
///
/// ```
/// use ricemath_pauli::parse_tableau;
/// let mut bits = [0; 4];
/// let mut signs = [0; 1];
/// let h = parse_tableau("+Z,+X", &mut bits, &mut signs).unwrap();
/// assert_eq!(h.n(), 1); // Hadamard gate
/// ```
///
/// # How it fits
///
/// [`crate::write_tableau`] is the reverse. Size the storage with [`crate::tableau_bits_len`] and
/// [`crate::tableau_signs_len`]. The rows must obey the rule of [`crate::is_symplectic`].
///
/// # See also
///
/// - [`write_tableau`]: the inverse, tableau to text.
/// - [`parse_pauli`](crate::parse_pauli): one Pauli string, which may carry a phase `i`.
/// - [`Tableau::new`]: builds a tableau from words you already have.
///
/// # References
///
/// Kind: definition. Method: `docs/methods/tableau_text.md#parse_tableau`.
/// Source status: complete.
pub fn parse_tableau<'a>(
    s: &str,
    bits: &'a mut [u64],
    signs: &'a mut [u64],
) -> Result<Tableau<&'a mut [u64]>, Error> {
    let mut n = 0;
    let mut rows = 0;
    let mut offset = 0;
    for row in s.split(',') {
        let bytes = row.as_bytes();
        let start = usize::from(matches!(bytes.first(), Some(b'+' | b'-')));
        let letters = bytes.split_at(start).1;
        if letters.is_empty() {
            return Err(Error::Parse {
                position: offset + start,
                reason: "empty row",
            });
        }
        for (q, byte) in letters.iter().enumerate() {
            if !matches!(byte, b'I' | b'X' | b'Y' | b'Z') {
                return Err(Error::Parse {
                    position: offset + start + q,
                    reason: "expected an I, X, Y or Z letter",
                });
            }
        }
        if rows == 0 {
            n = letters.len();
        } else if letters.len() != n {
            return Err(Error::Parse {
                position: offset + start + n.min(letters.len()),
                reason: "row length differs from the first row",
            });
        }
        rows += 1;
        offset += row.len() + 1;
    }
    if rows != 2 * n {
        return Err(Error::Parse {
            position: s.len(),
            reason: "expected 2 n rows",
        });
    }
    let len = tableau_bits_len(n)?;
    let slen = tableau_signs_len(n)?;
    if bits.len() < len {
        return Err(Error::BufferTooSmall {
            needed: len,
            found: bits.len(),
        });
    }
    if signs.len() < slen {
        return Err(Error::BufferTooSmall {
            needed: slen,
            found: signs.len(),
        });
    }
    let bits = bits.split_at_mut(len).0;
    let signs = signs.split_at_mut(slen).0;
    write_rows(s, n, bits, signs);
    Tableau::new(n, bits, signs)
}

/// Writes `2n` signed rows of `n` letters, separated by commas, qubit 0 first.
/// Each row always has a `+` or `-` sign; no spaces are written.
///
/// # Usage
///
/// Use it to write a whole tableau to a [`core::fmt::Write`] sink without allocation; for one
/// Pauli string use [`write_pauli`](crate::write_pauli). `t` holds `n` qubits, 1 to
/// [`MAX_QUBITS`](crate::MAX_QUBITS). Common mistake: reading a row as a matrix row of one
/// qubit; row `j` is the image of `X_j` and row `n + j` the image of `Z_j`.
///
/// # Errors
///
/// Returns the error from the supplied writer if writing fails.
///
/// # Examples
///
/// ```
/// use ricemath_pauli::{parse_tableau, write_tableau};
/// let mut bits = [0; 4];
/// let mut signs = [0; 1];
/// let h = parse_tableau("+Z,+X", &mut bits, &mut signs).unwrap();
/// let mut text = String::new();
/// write_tableau(&h, &mut text).unwrap();
/// assert_eq!(text, "+Z,+X"); // Hadamard gate
/// ```
///
/// # How it fits
///
/// [`crate::parse_tableau`] reads the text back. [`crate::write_pauli`] writes one string.
///
/// # See also
///
/// - [`parse_tableau`]: the inverse, text to tableau.
/// - [`write_pauli`](crate::write_pauli): the text of one Pauli string.
///
/// # References
///
/// Kind: definition. Method: `docs/methods/tableau_text.md#write_tableau`.
/// Source status: complete.
pub fn write_tableau<S: AsRef<[u64]>, W: fmt::Write>(t: &Tableau<S>, w: &mut W) -> fmt::Result {
    for r in 0..2 * t.n() {
        if r != 0 {
            w.write_char(',')?;
        }
        let row = t.row(r).map_err(|_| fmt::Error)?;
        w.write_char(if t.sign(r) { '-' } else { '+' })?;
        for q in 0..t.n() {
            let letter = row.letter(q).map_err(|_| fmt::Error)?;
            w.write_char(match letter {
                crate::pauli::Letter::I => 'I',
                crate::pauli::Letter::X => 'X',
                crate::pauli::Letter::Y => 'Y',
                crate::pauli::Letter::Z => 'Z',
            })?;
        }
    }
    Ok(())
}

/// Formats a tableau as comma-separated signed Pauli rows (for example `+Z,+X`).
/// Writer errors are propagated by [`write_tableau`].
impl<S: AsRef<[u64]>> fmt::Display for Tableau<S> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write_tableau(self, f)
    }
}

// The first pass validated every row, and both buffers have their exact required sizes.
fn write_rows(s: &str, n: usize, bits: &mut [u64], signs: &mut [u64]) {
    bits.fill(0);
    signs.fill(0);
    let w = words(n);
    for (r, row) in s.split(',').enumerate() {
        let bytes = row.as_bytes();
        if bytes.first() == Some(&b'-') {
            if let Some(word) = signs.get_mut(r / 64) {
                *word |= 1 << (r % 64);
            }
        }
        let start = usize::from(matches!(bytes.first(), Some(b'+' | b'-')));
        for (q, byte) in bytes.iter().skip(start).enumerate() {
            let index = 2 * w * r + q / 64;
            let mask = 1 << (q % 64);
            if matches!(byte, b'X' | b'Y') {
                if let Some(word) = bits.get_mut(index) {
                    *word |= mask;
                }
            }
            if matches!(byte, b'Z' | b'Y') {
                if let Some(word) = bits.get_mut(index + w) {
                    *word |= mask;
                }
            }
        }
    }
}
