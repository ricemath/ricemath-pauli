//! The text form of a Pauli string.
//!
//! Design point D8 (`PLAN.md`). A string is a sign and then one upper-case letter `I`, `X`,
//! `Y` or `Z` for each qubit, qubit 0 first. [`write_pauli`] writes the sign `+`, `+i`, `-`
//! or `-i` for phase `k` = 0, 1, 2, 3, for example `+iXYZI`. [`parse_pauli`] also accepts the
//! sign `i` (the same phase as `+i`) and no sign (the same phase as `+`).
//!
//! The checks run in this order: [`Error::Parse`] (the whole text), then the number of
//! qubits, then [`Error::BufferTooSmall`]. A failure writes no word.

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
/// # Usage
///
/// Use it for dense text, one letter per qubit; for indexed factors such as `X0*Z5` use
/// [`parse_pauli_sparse`], and for a whole tableau [`parse_tableau`](crate::parse_tableau).
/// `n` is the letter count, 1 to [`MAX_QUBITS`](crate::MAX_QUBITS) qubits; `x` and `z` need
/// [`words`]`(n)` words each. Common mistakes: the leftmost letter is qubit 0 (the lowest
/// bit), not the highest; lower-case letters are refused.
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
/// use ricemath_pauli::parse_pauli;
/// let p = parse_pauli("+iXYZI", &mut x, &mut z).unwrap();
/// assert_eq!(p.phase().exponent(), 1);
/// assert_eq!((p.x(), p.z()), (&[0b0011u64][..], &[0b0110u64][..]));
/// ```
///
/// # How it fits
///
/// [`crate::write_pauli`] is the reverse. [`crate::parse_tableau`] reads a whole tableau. Use
/// [`Pauli::identity`] or [`crate::words`] to size `x` and `z`.
///
/// # See also
///
/// - [`write_pauli`]: the inverse, Pauli string to text.
/// - [`parse_pauli_sparse`]: indexed factors, with `n` given by the caller.
/// - [`parse_tableau`](crate::parse_tableau): `2n` signed rows of a tableau.
///
/// # References
///
/// Kind: definition. Method: `docs/methods/text.md#parse_pauli`.
/// Source status: complete.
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
    let x = x.split_at_mut(w).0;
    let z = z.split_at_mut(w).0;
    x.fill(0);
    z.fill(0);
    for (q, &b) in bytes.iter().skip(start).enumerate() {
        let Some((xb, zb)) = letter_bits(b) else {
            continue;
        };
        let bit = q % 64;
        if let Some(word) = x.get_mut(q / 64) {
            *word |= xb << bit;
        }
        if let Some(word) = z.get_mut(q / 64) {
            *word |= zb << bit;
        }
    }
    Pauli::new(n, phase, x, z)
}

/// Writes the text form of a Pauli string.
///
/// The sign is `+`, `+i`, `-` or `-i` for phase `k` = 0, 1, 2, 3, then one letter `I`, `X`,
/// `Y` or `Z` for each qubit, qubit 0 first.
///
/// # Usage
///
/// Use it to write dense text to a [`core::fmt::Write`] sink without allocation; for long
/// strings that are mostly identity use [`write_pauli_sparse`]. `p` has `n` qubits, 1 to
/// [`MAX_QUBITS`](crate::MAX_QUBITS). Common mistake: expecting no sign for phase 0; the
/// `+` is always written.
///
/// # Errors
///
/// Returns an error when `w` cannot take the next character.
///
/// # Examples
///
/// ```
/// use ricemath_pauli::{parse_pauli, write_pauli};
/// let mut x = [0u64; 1];
/// let mut z = [0u64; 1];
/// let p = parse_pauli("+iXYZI", &mut x, &mut z).unwrap();
/// let mut s = String::new();
/// write_pauli(&p, &mut s).unwrap();
/// assert_eq!(s, "+iXYZI");
/// ```
///
/// # How it fits
///
/// [`crate::parse_pauli`] reads the text back. Use it to show the result of [`crate::product`],
/// [`crate::conjugate`] or [`crate::circuit::propagate_pauli`].
///
/// # See also
///
/// - [`parse_pauli`]: the inverse, text to Pauli string.
/// - [`write_pauli_sparse`]: writes only the nonidentity factors with their indices.
/// - [`write_tableau`](crate::write_tableau): the text of a whole tableau.
///
/// # References
///
/// Kind: definition. Method: `docs/methods/text.md#write_pauli`.
/// Source status: complete.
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

/// Parses an optional D8 sign followed by `I` or ascending factors such as `X0*Z5*Y64`.
/// Indices are decimal without leading zeros; only the first [`words`]`(n)` words change.
///
/// # Usage
/// Supply the qubit count and caller storage for the sparse factors.
///
/// # Errors
/// Checks `n` ([`Error::InvalidInput`], name `"n"`), grammar ([`Error::Parse`] at the
/// first bad byte, including indices >= `n`), then storage ([`Error::BufferTooSmall`]).
/// Errors leave both slices unchanged.
///
/// # Examples
/// ```
/// let (mut x, mut z) = ([0; 2], [0; 2]);
/// let p = ricemath_pauli::text::parse_pauli_sparse("-iX0*Y64", 65, &mut x, &mut z).unwrap();
/// assert_eq!((p.phase().exponent(), p.x()), (3, &[1, 1][..]));
/// ```
///
/// # See also
/// [`write_pauli_sparse`], [`parse_pauli`].
///
/// # References
///
/// Kind: definition. Method: `docs/methods/text.md#parse_pauli_sparse`.
/// Source status: complete.
pub fn parse_pauli_sparse<'a>(
    s: &str,
    n: usize,
    x: &'a mut [u64],
    z: &'a mut [u64],
) -> Result<Pauli<&'a mut [u64]>, Error> {
    check_qubits(n)?;
    let bytes = s.as_bytes();
    let negative = bytes.first() == Some(&b'-');
    let mut start = usize::from(matches!(bytes.first(), Some(b'+' | b'-')));
    let imaginary = bytes.get(start) == Some(&b'i');
    start += usize::from(imaginary);
    let phase = Phase::from_exponent(2 * u32::from(negative) + u32::from(imaginary));
    sparse_factors(bytes, start, n, |_, _| {})?;
    let w = words(n);
    let found = x.len().min(z.len());
    if found < w {
        return Err(Error::BufferTooSmall { needed: w, found });
    }
    let x = x.split_at_mut(w).0;
    let z = z.split_at_mut(w).0;
    x.fill(0);
    z.fill(0);
    sparse_factors(bytes, start, n, |letter, q| {
        if let Some((xb, zb)) = letter_bits(letter) {
            if let Some(word) = x.get_mut(q / 64) {
                *word |= xb << (q % 64);
            }
            if let Some(word) = z.get_mut(q / 64) {
                *word |= zb << (q % 64);
            }
        }
    })?;
    Pauli::new(n, phase, x, z)
}

// Validate before invoking the visitor; the second pass visits the same immutable bytes.
fn sparse_factors(
    bytes: &[u8],
    mut at: usize,
    n: usize,
    mut visit: impl FnMut(u8, usize),
) -> Result<(), Error> {
    let bad = |position| Error::Parse {
        position,
        reason: "expected I or ascending XYZ indices joined by *",
    };
    if bytes.get(at) == Some(&b'I') {
        return (at + 1 == bytes.len())
            .then_some(())
            .ok_or_else(|| bad(at + 1));
    }
    let mut previous = None;
    for factor in bytes
        .get(at..)
        .ok_or_else(|| bad(at))?
        .split(|&b| b == b'*')
    {
        let (&letter, index) = factor.split_first().ok_or_else(|| bad(at))?;
        if !matches!(letter, b'X' | b'Y' | b'Z') {
            return Err(bad(at));
        }
        if index.is_empty() {
            return Err(bad(at + 1));
        }
        let mut q = 0;
        for (offset, &digit) in index.iter().enumerate() {
            let position = at + 1 + offset;
            if !digit.is_ascii_digit() || (offset > 0 && index.first() == Some(&b'0')) {
                return Err(bad(position));
            }
            // q < n <= MAX_QUBITS at each iteration, so this cannot overflow.
            q = q * 10 + usize::from(digit - b'0');
            if q >= n {
                return Err(bad(position));
            }
        }
        if previous.is_some_and(|p| q <= p) {
            return Err(bad(at + 1));
        }
        visit(letter, q);
        previous = Some(q);
        at += factor.len() + 1;
    }
    Ok(())
}

/// Writes a D8 sign and `I` or ascending nonidentity factors joined by `*`.
///
/// # Usage
/// Write only nonidentity factors to the supplied text sink.
///
/// # Errors
/// Returns the error from the output sink if any character cannot be written.
///
/// # Examples
/// ```
/// let p = ricemath_pauli::Pauli::new(3, ricemath_pauli::Phase::I, [5], [4]).unwrap();
/// let mut text = String::new();
/// ricemath_pauli::text::write_pauli_sparse(&p, &mut text).unwrap();
/// assert_eq!(text, "+iX0*Y2");
/// ```
///
/// # See also
/// [`parse_pauli_sparse`], [`write_pauli`].
///
/// # References
///
/// Kind: definition. Method: `docs/methods/text.md#write_pauli_sparse`.
/// Source status: complete.
pub fn write_pauli_sparse<S: AsRef<[u64]>, W: core::fmt::Write>(
    p: &Pauli<S>,
    w: &mut W,
) -> core::fmt::Result {
    w.write_str(match p.phase().exponent() {
        0 => "+",
        1 => "+i",
        2 => "-",
        _ => "-i",
    })?;
    let mut separator = "";
    for q in crate::pauli::support(p) {
        let letter = p.letter(q).map_err(|_| core::fmt::Error)?;
        write!(w, "{separator}{letter:?}{q}")?;
        separator = "*";
    }
    if separator.is_empty() {
        w.write_char('I')?;
    }
    Ok(())
}

/// Parses a Pauli label with qubit zero as the last letter.
///
/// The accepted prefixes and errors match [`parse_pauli`], while the letters are in reverse
/// qubit order. Errors leave both buffers unchanged.
///
/// # Usage
/// Use caller-owned x and z buffers sized with [`words`]`(n)` for a dense external label.
///
/// # Errors
/// Returns [`Error::Parse`] for an invalid label, [`Error::InvalidInput`] for too many qubits,
/// or [`Error::BufferTooSmall`] when either output buffer is short.
///
/// # Examples
/// ```
/// let mut x = [0u64]; let mut z = [0u64];
/// let p = ricemath_pauli::text::parse_pauli_reversed("iIZYX", &mut x, &mut z).unwrap();
/// assert_eq!(p.n(), 4);
/// ```
///
/// # See also
/// [`write_pauli_reversed`] writes the same label order; [`parse_pauli`] uses qubit zero first.
///
/// # References
///
/// Kind: definition. Method: `docs/methods/text.md#parse_pauli_reversed`.
/// Source status: complete.
pub fn parse_pauli_reversed<'a>(
    s: &str,
    x: &'a mut [u64],
    z: &'a mut [u64],
) -> Result<Pauli<&'a mut [u64]>, Error> {
    let bytes = s.as_bytes();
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
    let letters = bytes.split_at(start).1;
    for (i, &b) in letters.iter().enumerate() {
        if letter_bits(b).is_none() {
            return Err(Error::Parse {
                position: start + i,
                reason: "a Pauli letter is I, X, Y or Z",
            });
        }
    }
    if letters.is_empty() {
        return Err(Error::Parse {
            position: start,
            reason: "a Pauli string needs at least one letter",
        });
    }
    check_qubits(letters.len())?;
    let w = words(letters.len());
    let found = x.len().min(z.len());
    if found < w {
        return Err(Error::BufferTooSmall { needed: w, found });
    }
    let x = x.split_at_mut(w).0;
    let z = z.split_at_mut(w).0;
    x.fill(0);
    z.fill(0);
    for (q, &b) in letters.iter().rev().enumerate() {
        if let Some((xb, zb)) = letter_bits(b) {
            if let Some(word) = x.get_mut(q / 64) {
                *word |= xb << (q % 64);
            }
            if let Some(word) = z.get_mut(q / 64) {
                *word |= zb << (q % 64);
            }
        }
    }
    Pauli::new(letters.len(), phase, x, z)
}

/// Writes a Pauli label with qubit zero as the last letter.
///
/// # Usage
/// Use [`write_pauli`] when the destination format puts qubit zero first.
///
/// # Errors
/// Returns an error when the formatting sink cannot accept the next character.
///
/// # Examples
/// ```
/// use ricemath_pauli::text::{parse_pauli_reversed, write_pauli_reversed};
/// let mut x = [0u64]; let mut z = [0u64];
/// let p = parse_pauli_reversed("iIZYX", &mut x, &mut z).unwrap();
/// let mut s = String::new(); write_pauli_reversed(&p, &mut s).unwrap();
/// assert_eq!(s, "iIZYX");
/// ```
///
/// # See also
/// [`parse_pauli_reversed`] parses this format; [`write_pauli`] writes qubit zero first.
///
/// # References
///
/// Kind: definition. Method: `docs/methods/text.md#write_pauli_reversed`.
/// Source status: complete.
pub fn write_pauli_reversed<S: AsRef<[u64]>, W: core::fmt::Write>(
    p: &Pauli<S>,
    w: &mut W,
) -> core::fmt::Result {
    let sign = match p.phase().exponent() {
        0 => "+",
        1 => "i",
        2 => "-",
        3 => "-i",
        _ => return Err(core::fmt::Error),
    };
    w.write_str(sign)?;
    for q in (0..p.n()).rev() {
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
