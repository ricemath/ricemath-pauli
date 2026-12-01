//! The text form of a Pauli string.
//!
//! Design point D8 (`PLAN.md`). A string is a sign and then one upper-case letter `I`, `X`,
//! `Y` or `Z` for each qubit, qubit 0 first. [`write_pauli`] writes the sign `+`, `+i`, `-`
//! or `-i` for phase `k` = 0, 1, 2, 3, for example `+iXYZI`. [`parse_pauli`] also accepts the
//! sign `i` (the same phase as `+i`) and no sign (the same phase as `+`).
//!
//! The checks run in this order: [`Error::Parse`] (the whole text), then the number of
//! qubits, then [`Error::BufferTooSmall`]. A failure writes no word.

#![expect(
    clippy::indexing_slicing,
    reason = "lint standard v1 baseline: refactory clears it"
)]

use crate::error::{Error, check_qubits};
use crate::pauli::{Letter, Pauli, words};
use crate::phase::Phase;

/// Parses the text form of a Pauli string into the first [`words`]`(n)` words of `x` and `z`.
///
/// The text is an optional sign (`+`, `-`, `+i`, `-i` or `i`) and then at least one letter
/// `I`, `X`, `Y` or `Z`, qubit 0 first. No sign means `+`, and `i` means `+i`. Nothing else
/// is accepted: no space, no lower-case letter, no `_`. Bits at or above `n` are 0. Words
/// after the first [`words`]`(n)` of each slice are left as they were.
///
/// # Errors
///
/// [`Error::Parse`] at the first bad byte, or at the end of the text when no letter follows
/// the sign. [`Error::InvalidInput`] with name `"n"` when there are more than
/// [`crate::MAX_QUBITS`] letters. [`Error::BufferTooSmall`] when `x` or `z` is
/// shorter than [`words`]`(n)` words; `found` is the shorter of the two lengths. These checks
/// run in that order, and an error writes no word.
///
/// # Examples
///
/// ```
/// let mut x = [0u64; 1];
/// let mut z = [0u64; 1];
/// let p = ricemath_pauli::text::parse_pauli("+iXYZI", &mut x, &mut z).unwrap();
/// assert_eq!(p.phase().exponent(), 1);
/// assert_eq!((p.x(), p.z()), (&[0b0011u64][..], &[0b0110u64][..]));
/// ```
pub fn parse_pauli<'a>(
    s: &str,
    x: &'a mut [u64],
    z: &'a mut [u64],
) -> Result<Pauli<&'a mut [u64]>, Error> {
    let bytes = s.as_bytes();
    // Pass 1. Longer signs come first, so `+i` is not read as `+` and a bad letter.
    let (phase, start) = if bytes.starts_with(b"+i") {
        (Phase::I, 2)
    } else if bytes.starts_with(b"-i") {
        (Phase::MINUS_I, 2)
    } else if bytes.starts_with(b"+") {
        (Phase::ONE, 1)
    } else if bytes.starts_with(b"-") {
        (Phase::MINUS_ONE, 1)
    } else if bytes.starts_with(b"i") {
        (Phase::I, 1)
    } else if matches!(bytes.first(), Some(b'I' | b'X' | b'Y' | b'Z')) {
        (Phase::ONE, 0)
    } else {
        return Err(Error::Parse {
            position: 0,
            reason: "a Pauli string starts with a sign or a letter I, X, Y or Z",
        });
    };
    let mut n = 0usize;
    for (i, &b) in bytes.iter().enumerate().skip(start) {
        if letter_bits(b).is_none() {
            return Err(Error::Parse {
                position: i,
                reason: "a Pauli letter is I, X, Y or Z",
            });
        }
        n += 1;
    }
    if n == 0 {
        return Err(Error::Parse {
            position: start,
            reason: "a Pauli string needs at least one letter",
        });
    }
    check_qubits(n)?;
    let w = words(n);
    let found = x.len().min(z.len());
    if found < w {
        return Err(Error::BufferTooSmall { needed: w, found });
    }
    // Pass 2. The slices are long enough, and only these words change.
    x[..w].fill(0);
    z[..w].fill(0);
    for (q, &b) in bytes[start..].iter().enumerate() {
        let Some((xb, zb)) = letter_bits(b) else {
            continue;
        };
        let bit = q % 64;
        x[q / 64] |= xb << bit;
        z[q / 64] |= zb << bit;
    }
    Pauli::new(n, phase, &mut x[..w], &mut z[..w])
}

/// Writes the text form of a Pauli string.
///
/// The sign is `+`, `+i`, `-` or `-i` for phase `k` = 0, 1, 2, 3, then one letter `I`, `X`,
/// `Y` or `Z` for each qubit, qubit 0 first.
///
/// # Errors
///
/// Returns an error when `w` cannot take the next character.
///
/// # Examples
///
/// ```
/// let mut x = [0u64; 1];
/// let mut z = [0u64; 1];
/// let p = ricemath_pauli::text::parse_pauli("+iXYZI", &mut x, &mut z).unwrap();
/// let mut s = String::new();
/// ricemath_pauli::text::write_pauli(&p, &mut s).unwrap();
/// assert_eq!(s, "+iXYZI");
/// ```
pub fn write_pauli<S: AsRef<[u64]>, W: core::fmt::Write>(
    p: &Pauli<S>,
    w: &mut W,
) -> core::fmt::Result {
    let sign = match p.phase().exponent() {
        0 => "+",
        1 => "+i",
        2 => "-",
        3 => "-i",
        _ => return Err(core::fmt::Error),
    };
    w.write_str(sign)?;
    for q in 0..p.n() {
        let ch = match p.letter(q) {
            Ok(Letter::I) => 'I',
            Ok(Letter::X) => 'X',
            Ok(Letter::Y) => 'Y',
            Ok(Letter::Z) => 'Z',
            Err(_) => return Err(core::fmt::Error),
        };
        w.write_char(ch)?;
    }
    Ok(())
}

/// The text form of the Pauli string, the same characters as [`write_pauli`].
///
/// # Errors
///
/// Returns an error when the formatter cannot take the next character.
///
/// # Examples
///
/// ```
/// let mut x = [0u64; 1];
/// let mut z = [0u64; 1];
/// let p = ricemath_pauli::text::parse_pauli("-Z", &mut x, &mut z).unwrap();
/// assert_eq!(p.to_string(), "-Z");
/// ```
impl<S: AsRef<[u64]>> core::fmt::Display for Pauli<S> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write_pauli(self, f)
    }
}

/// The x and z bits of one letter, or `None` when `b` is not `I`, `X`, `Y` or `Z`.
const fn letter_bits(b: u8) -> Option<(u64, u64)> {
    match b {
        b'I' => Some((0, 0)),
        b'X' => Some((1, 0)),
        b'Y' => Some((1, 1)),
        b'Z' => Some((0, 1)),
        _ => None,
    }
}
