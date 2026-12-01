//! Pauli strings of qubits on caller storage: the type, the letters, the weight, the support,
//! the product with its phase, the commutation test and the symplectic inner product.
//!
//! Design points D2 to D4 (`PLAN.md`). A Pauli string on `n` qubits is `i^k` times the tensor
//! product of one letter `I`, `X`, `Y`, `Z` for each qubit. The letter of qubit `q` is the
//! bit pair `(x_q, z_q)`: `(0, 0)` is `I`, `(1, 0)` is `X`, `(1, 1)` is `Y`, `(0, 1)` is `Z`.
//! So `Y = i X Z` for each qubit, and the operator of `(k, x, z)` is
//! `i^(k + |x & z|) X^x Z^z`. Qubit `q` is bit `q % 64` of word `q / 64` of the slices `x`
//! and `z`. Each slice has exactly [`words`]`(n)` words, and the bits at or above `n` in the
//! last word are 0.

#![expect(
    clippy::indexing_slicing,
    reason = "lint standard v1 baseline: refactory clears it"
)]

use core::iter::FusedIterator;

use crate::error::{Error, check_qubit, check_qubits, check_size};
use crate::phase::Phase;

/// The largest number of qubits of a Pauli string or a tableau: 16384.
///
/// Design point D3: with this limit every storage length and the gate bound of the synthesis
/// fit in a 32-bit `usize`.
pub const MAX_QUBITS: usize = 16384;

/// The number of 64-bit words that hold `n` bits: `ceil(n / 64)`.
///
/// ```
/// assert_eq!(ricemath_pauli::words(64), 1);
/// assert_eq!(ricemath_pauli::words(65), 2);
/// ```
#[must_use]
pub const fn words(n: usize) -> usize {
    n.div_ceil(64)
}

/// The mask of the bits of the last word that hold qubits (crate-internal).
pub(crate) const fn last_mask(n: usize) -> u64 {
    match n % 64 {
        0 => u64::MAX,
        r => (1u64 << r) - 1,
    }
}

/// True when no bit at or above `n` is set in `w` (`w` has `words(n)` words).
pub(crate) fn padding_clear(w: &[u64], n: usize) -> bool {
    w.last().is_none_or(|last| last & !last_mask(n) == 0)
}

/// One letter of a Pauli string.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Letter {
    /// The identity, bits `(0, 0)`.
    I,
    /// Pauli X, bits `(1, 0)`.
    X,
    /// Pauli Y, bits `(1, 1)`.
    Y,
    /// Pauli Z, bits `(0, 1)`.
    Z,
}

impl Letter {
    /// The letter of the bit pair `(x, z)`.
    #[must_use]
    pub const fn from_bits(x: bool, z: bool) -> Self {
        match (x, z) {
            (false, false) => Self::I,
            (true, false) => Self::X,
            (true, true) => Self::Y,
            (false, true) => Self::Z,
        }
    }

    /// The bit pair `(x, z)` of the letter.
    #[must_use]
    pub const fn bits(self) -> (bool, bool) {
        match self {
            Self::I => (false, false),
            Self::X => (true, false),
            Self::Y => (true, true),
            Self::Z => (false, true),
        }
    }
}

/// A Pauli string of `n` qubits on caller storage `S` (`&[u64]`, `&mut [u64]`, an array or a
/// vector of words).
///
/// ```
/// use ricemath_pauli::{Letter, Pauli, Phase};
/// // -X Y on 2 qubits: qubit 0 is X (x bit), qubit 1 is Y (x and z bits).
/// let p = Pauli::new(2, Phase::MINUS_ONE, [0b11u64], [0b10u64]).unwrap();
/// assert_eq!(p.letter(0), Ok(Letter::X));
/// assert_eq!(p.letter(1), Ok(Letter::Y));
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Pauli<S> {
    n: usize,
    phase: Phase,
    x: S,
    z: S,
}

impl<S: AsRef<[u64]>> Pauli<S> {
    /// A Pauli string from its parts.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] when `n` is not 1 to [`MAX_QUBITS`] or a bit at or above `n` is
    /// set; [`Error::SizeMismatch`] when `x` or `z` does not have [`words`]`(n)` words.
    pub fn new(n: usize, phase: Phase, x: S, z: S) -> Result<Self, Error> {
        check_qubits(n)?;
        check_size("x", words(n), x.as_ref().len())?;
        check_size("z", words(n), z.as_ref().len())?;
        if !padding_clear(x.as_ref(), n) || !padding_clear(z.as_ref(), n) {
            return Err(Error::InvalidInput {
                name: "x",
                reason: "a bit at or above the number of qubits is set",
            });
        }
        Ok(Self { n, phase, x, z })
    }

    /// The number of qubits.
    #[must_use]
    pub fn n(&self) -> usize {
        self.n
    }

    /// The phase `i^k`.
    #[must_use]
    pub fn phase(&self) -> Phase {
        self.phase
    }

    /// The x bits, [`words`]`(n)` words.
    #[must_use]
    pub fn x(&self) -> &[u64] {
        self.x.as_ref()
    }

    /// The z bits, [`words`]`(n)` words.
    #[must_use]
    pub fn z(&self) -> &[u64] {
        self.z.as_ref()
    }

    /// The letter of qubit `q`.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] when `q >= n`.
    pub fn letter(&self, q: usize) -> Result<Letter, Error> {
        check_qubit("q", q, self.n)?;
        let (w, b) = (q / 64, q % 64);
        Ok(Letter::from_bits(
            (self.x()[w] >> b) & 1 == 1,
            (self.z()[w] >> b) & 1 == 1,
        ))
    }

    /// The same Pauli string on borrowed storage.
    #[must_use]
    pub fn view(&self) -> Pauli<&[u64]> {
        Pauli {
            n: self.n,
            phase: self.phase,
            x: self.x.as_ref(),
            z: self.z.as_ref(),
        }
    }
}

impl<S: AsRef<[u64]> + AsMut<[u64]>> Pauli<S> {
    /// The identity `+I...I` of `n` qubits: sets every word of `x` and `z` to 0.
    ///
    /// # Errors
    ///
    /// As [`Pauli::new`].
    pub fn identity(n: usize, mut x: S, mut z: S) -> Result<Self, Error> {
        check_qubits(n)?;
        check_size("x", words(n), x.as_ref().len())?;
        check_size("z", words(n), z.as_ref().len())?;
        x.as_mut().fill(0);
        z.as_mut().fill(0);
        Ok(Self {
            n,
            phase: Phase::ONE,
            x,
            z,
        })
    }

    /// Sets the phase.
    pub fn set_phase(&mut self, phase: Phase) {
        self.phase = phase;
    }

    /// Sets the letter of qubit `q`; the phase does not change.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] when `q >= n`.
    pub fn set_letter(&mut self, q: usize, letter: Letter) -> Result<(), Error> {
        check_qubit("q", q, self.n)?;
        let (w, b) = (q / 64, q % 64);
        let (xb, zb) = letter.bits();
        let (x, z) = self.words_mut();
        x[w] = (x[w] & !(1 << b)) | (u64::from(xb) << b);
        z[w] = (z[w] & !(1 << b)) | (u64::from(zb) << b);
        Ok(())
    }

    /// The x and z words for a change (crate-internal: a function that writes them keeps the
    /// bits at or above `n` at 0).
    pub(crate) fn words_mut(&mut self) -> (&mut [u64], &mut [u64]) {
        (self.x.as_mut(), self.z.as_mut())
    }
}

/// The weight: the number of qubits whose letter is not `I`.
///
/// ```
/// use ricemath_pauli::{Pauli, Phase, weight};
/// let p = Pauli::new(3, Phase::ONE, [0b101u64], [0b110u64]).unwrap(); // X Z Y
/// assert_eq!(weight(&p), 3);
/// ```
#[must_use]
pub fn weight<S: AsRef<[u64]>>(p: &Pauli<S>) -> usize {
    p.x()
        .iter()
        .zip(p.z())
        .map(|(x, z)| (x | z).count_ones() as usize)
        .sum()
}

/// The support: the qubits whose letter is not `I`, in rising order, with no allocation.
///
/// ```
/// use ricemath_pauli::{Pauli, Phase, support};
/// let p = Pauli::new(70, Phase::ONE, [0b1u64, 0], [0, 0b100u64]).unwrap();
/// let mut s = support(&p);
/// assert_eq!((s.next(), s.next(), s.next()), (Some(0), Some(66), None));
/// ```
#[must_use]
pub fn support<S: AsRef<[u64]>>(p: &Pauli<S>) -> Support<'_> {
    Support {
        x: p.x(),
        z: p.z(),
        word: 0,
        bits: p.x().first().map_or(0, |x| x | p.z()[0]),
    }
}

/// The iterator of [`support`].
#[derive(Clone, Debug)]
pub struct Support<'a> {
    x: &'a [u64],
    z: &'a [u64],
    word: usize,
    bits: u64,
}

impl Iterator for Support<'_> {
    type Item = usize;

    fn next(&mut self) -> Option<usize> {
        while self.bits == 0 {
            self.word += 1;
            if self.word >= self.x.len() {
                self.word = self.x.len();
                return None;
            }
            self.bits = self.x[self.word] | self.z[self.word];
        }
        let b = self.bits.trailing_zeros() as usize;
        self.bits &= self.bits - 1;
        Some(self.word * 64 + b)
    }
}

impl FusedIterator for Support<'_> {}

/// The phase increment, mod 4 as a wrapping sum, of 64 letter pairs (design point D4).
const fn letter_phase(ax: u64, az: u64, bx: u64, bz: u64, x: u64, z: u64) -> u32 {
    (ax & az)
        .count_ones()
        .wrapping_add((bx & bz).count_ones())
        .wrapping_add(2 * (az & bx).count_ones())
        .wrapping_sub((x & z).count_ones())
}

/// The product of the letters `(ax, az)` times `(bx, bz)`, written over `(ax, az)`, and its
/// phase increment mod 4 (crate-internal; design point D4). All slices have the same length.
pub(crate) fn mul_words_assign(ax: &mut [u64], az: &mut [u64], bx: &[u64], bz: &[u64]) -> u32 {
    let mut g: u32 = 0;
    for ((ax, az), (bx, bz)) in ax.iter_mut().zip(az.iter_mut()).zip(bx.iter().zip(bz)) {
        let (x, z) = (*ax ^ bx, *az ^ bz);
        g = g.wrapping_add(letter_phase(*ax, *az, *bx, *bz, x, z));
        *ax = x;
        *az = z;
    }
    g % 4
}

/// The symplectic inner product of the letters `(ax, az)` and `(bx, bz)`: 0 or 1
/// (crate-internal).
pub(crate) fn symplectic_words(ax: &[u64], az: &[u64], bx: &[u64], bz: &[u64]) -> u32 {
    let mut s = 0;
    for ((ax, az), (bx, bz)) in ax.iter().zip(az).zip(bx.iter().zip(bz)) {
        s ^= ((ax & bz) ^ (az & bx)).count_ones() & 1;
    }
    s
}

/// The product `out = a b` with its phase.
///
/// The phase follows design point D4: `k = ka + kb + |ax & az| + |bx & bz| + 2 |az & bx| -
/// |x & z| (mod 4)`, with `x = ax ^ bx`, `z = az ^ bz` and `|v|` the number of set bits.
///
/// ```
/// use ricemath_pauli::{Pauli, Phase, product};
/// let x = Pauli::new(1, Phase::ONE, [1u64], [0u64]).unwrap();
/// let z = Pauli::new(1, Phase::ONE, [0u64], [1u64]).unwrap();
/// let mut out = Pauli::identity(1, [0u64], [0u64]).unwrap();
/// product(&x, &z, &mut out).unwrap(); // X Z = -i Y
/// assert_eq!((out.phase(), out.x(), out.z()), (Phase::MINUS_I, &[1u64][..], &[1u64][..]));
/// ```
///
/// # Errors
///
/// [`Error::SizeMismatch`] when `b` or `out` has another number of qubits than `a`.
pub fn product<A, B, S>(a: &Pauli<A>, b: &Pauli<B>, out: &mut Pauli<S>) -> Result<(), Error>
where
    A: AsRef<[u64]>,
    B: AsRef<[u64]>,
    S: AsRef<[u64]> + AsMut<[u64]>,
{
    check_size("b", a.n(), b.n())?;
    check_size("out", a.n(), out.n())?;
    let phase = a.phase() * b.phase();
    let (ox, oz) = out.words_mut();
    ox.copy_from_slice(a.x());
    oz.copy_from_slice(a.z());
    let g = mul_words_assign(ox, oz, b.x(), b.z());
    out.set_phase(phase.add(g));
    Ok(())
}

/// The symplectic inner product of the letters of `a` and `b`: `|ax & bz| + |az & bx| mod 2`.
/// It is 0 when `a` and `b` commute and 1 when they anticommute.
///
/// # Errors
///
/// [`Error::SizeMismatch`] when `b` has another number of qubits than `a`.
pub fn symplectic_inner_product<A, B>(a: &Pauli<A>, b: &Pauli<B>) -> Result<u8, Error>
where
    A: AsRef<[u64]>,
    B: AsRef<[u64]>,
{
    check_size("b", a.n(), b.n())?;
    Ok(u8::from(symplectic_words(a.x(), a.z(), b.x(), b.z()) != 0))
}

/// True when `a b = b a`.
///
/// ```
/// use ricemath_pauli::{Pauli, Phase, commutes};
/// let xx = Pauli::new(2, Phase::ONE, [0b11u64], [0u64]).unwrap();
/// let zz = Pauli::new(2, Phase::ONE, [0u64], [0b11u64]).unwrap();
/// assert_eq!(commutes(&xx, &zz), Ok(true));
/// ```
///
/// # Errors
///
/// [`Error::SizeMismatch`] when `b` has another number of qubits than `a`.
pub fn commutes<A, B>(a: &Pauli<A>, b: &Pauli<B>) -> Result<bool, Error>
where
    A: AsRef<[u64]>,
    B: AsRef<[u64]>,
{
    symplectic_inner_product(a, b).map(|s| s == 0)
}

#[cfg(test)]
mod tests {
    use super::{Letter, Pauli, last_mask, padding_clear, words};
    use crate::{Error, Phase};

    #[test]
    fn masks_and_words() {
        assert_eq!(words(0), 0);
        assert_eq!(words(1), 1);
        assert_eq!(words(128), 2);
        assert_eq!(last_mask(1), 1);
        assert_eq!(last_mask(64), u64::MAX);
        assert_eq!(last_mask(65), 1);
        assert!(padding_clear(&[u64::MAX, 1], 65));
        assert!(!padding_clear(&[0, 2], 65));
    }

    #[test]
    fn construction_checks() {
        assert!(Pauli::new(1, Phase::ONE, [1u64], [0u64]).is_ok());
        assert!(matches!(
            Pauli::new(1, Phase::ONE, [2u64], [0u64]),
            Err(Error::InvalidInput { name: "x", .. })
        ));
        assert!(Pauli::new(1, Phase::ONE, [0u64], [2u64]).is_err());
        assert!(matches!(
            Pauli::new(65, Phase::ONE, [0u64], [0u64]),
            Err(Error::SizeMismatch { name: "x", .. })
        ));
        assert!(Pauli::new(0, Phase::ONE, [0u64; 0], [0u64; 0]).is_err());
        let mut x = [7u64];
        let mut z = [9u64];
        let mut p = Pauli::identity(3, &mut x[..], &mut z[..]).unwrap();
        assert_eq!(p.letter(0), Ok(Letter::I));
        p.set_letter(2, Letter::Y).unwrap();
        p.set_letter(0, Letter::Z).unwrap();
        assert!(p.set_letter(3, Letter::X).is_err());
        assert_eq!((p.x(), p.z()), (&[4u64][..], &[5u64][..]));
        assert_eq!(p.letter(1), Ok(Letter::I));
        assert!(p.letter(3).is_err());
        for l in [Letter::I, Letter::X, Letter::Y, Letter::Z] {
            let (x, z) = l.bits();
            assert_eq!(Letter::from_bits(x, z), l);
        }
    }
}
