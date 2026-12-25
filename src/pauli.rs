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
/// # Usage
///
/// Size each x or z buffer for `n` bits; any `usize` is accepted, including 0.
/// A Pauli string still requires `1..=MAX_QUBITS` qubits. Count words, not bytes;
/// use the tableau size functions for tableau storage.
///
/// # Examples
///
/// ```
/// use ricemath_pauli::words;
/// assert_eq!(words(64), 1);
/// assert_eq!(words(65), 2);
/// ```
///
/// # How it fits
///
/// Call it first to size the `x` and `z` storage of a [`Pauli`], then use [`Pauli::new`] or
/// [`Pauli::identity`]. For a tableau use [`crate::tableau_bits_len`] and
/// [`crate::tableau_signs_len`].
///
/// # See also
///
/// [`crate::tableau_bits_len`] sizes tableau rows;
/// [`crate::tableau_signs_len`] sizes tableau signs.
///
/// # References
///
/// Kind: definition. Method: `docs/methods/pauli.md#words`.
/// Source status: complete.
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
    ///
    /// # Usage
    ///
    /// Decode one pair of Boolean x and z bits; every pair is valid.
    /// Both bits set means Y, not a separate global phase. Use [`Letter::bits`] to encode.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_pauli::Letter;
    /// assert_eq!(Letter::from_bits(true, true), Letter::Y);
    /// ```
    ///
    /// # See also
    ///
    /// [`Letter::bits`] performs the reverse conversion;
    /// [`Pauli::letter`] reads a letter from a string.
    ///
    /// # References
    ///
    /// Kind: definition. Method: `docs/methods/pauli.md#letterfrom_bits`.
    /// Source status: complete.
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
    ///
    /// # Usage
    ///
    /// Encode one letter as Boolean x and z bits; all four letters are valid.
    /// Y sets both bits. These bits exclude the string's global phase;
    /// use [`Letter::from_bits`] to decode them.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_pauli::Letter;
    /// assert_eq!(Letter::Y.bits(), (true, true));
    /// ```
    ///
    /// # See also
    ///
    /// [`Letter::from_bits`] performs the reverse conversion;
    /// [`Pauli::phase`] reads the separate global phase.
    ///
    /// # References
    ///
    /// Kind: definition. Method: `docs/methods/pauli.md#letterbits`.
    /// Source status: complete.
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
    /// Makes a Pauli string from bits that you already have.
    ///
    /// A Pauli string from its parts.
    ///
    /// # Usage
    ///
    /// Construct from existing x and z words for `n` in `1..=MAX_QUBITS` qubits.
    /// Each buffer must have exactly `words(n)` 64-bit words with padding bits zero.
    /// Qubit 0 is the lowest bit; Y sets both x and z. The `Phase` is separate.
    /// Use [`Pauli::identity`] to clear writable storage instead.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] when `n` is not 1 to [`MAX_QUBITS`] or a bit at or above `n` is
    /// set; [`Error::SizeMismatch`] when `x` or `z` does not have [`words`]`(n)` words.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_pauli::{Letter, Pauli, Phase};
    /// let p = Pauli::new(2, Phase::MINUS_ONE, [3u64], [2u64]).unwrap();
    /// assert_eq!(p.letter(1), Ok(Letter::Y));
    /// assert_eq!(p.phase(), Phase::MINUS_ONE);
    /// ```
    ///
    /// # How it fits
    ///
    /// Use [`Pauli::identity`] for a clean string, or [`crate::parse_pauli`] when the data is text.
    /// Then call [`crate::product`], [`crate::commutes`] or [`crate::weight`].
    ///
    /// # See also
    ///
    /// [`Pauli::identity`] creates cleared storage;
    /// [`crate::parse_pauli`] constructs from text.
    ///
    /// # References
    ///
    /// Kind: definition. Method: `docs/methods/pauli.md#paulinew`.
    /// Source status: complete.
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
    ///
    /// # Usage
    ///
    /// Read the length in qubits, always in `1..=MAX_QUBITS`.
    /// This counts identity letters too; use [`weight`] for nonidentity letters.
    /// Do not use this qubit count as the number of storage words.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_pauli::Pauli;
    /// let p = Pauli::identity(65, [0u64; 2], [0u64; 2]).unwrap();
    /// assert_eq!(p.n(), 65);
    /// ```
    ///
    /// # See also
    ///
    /// [`weight`] counts nonidentity letters; [`words`] converts bits to words.
    ///
    /// # References
    ///
    /// Kind: definition. Method: `docs/methods/pauli.md#pauli-accessors`.
    /// Source status: complete.
    #[must_use]
    pub fn n(&self) -> usize {
        self.n
    }

    /// The phase `i^k`.
    ///
    /// # Usage
    ///
    /// Read the global factor as a `Phase`, representing `i^k` modulo 4.
    /// The intrinsic factor in Y is already part of its letter; do not count it again.
    /// Use [`Pauli::letter`] for a qubit's letter.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_pauli::{Pauli, Phase};
    /// let p = Pauli::new(1, Phase::MINUS_I, [1u64], [1u64]).unwrap();
    /// assert_eq!(p.phase(), Phase::MINUS_I);
    /// ```
    ///
    /// # See also
    ///
    /// [`Pauli::set_phase`] replaces this factor;
    /// [`Pauli::letter`] reads a local letter.
    ///
    /// # References
    ///
    /// Kind: definition. Method: `docs/methods/pauli.md#pauli-accessors`.
    /// Source status: complete.
    #[must_use]
    pub fn phase(&self) -> Phase {
        self.phase
    }

    /// The x bits, [`words`]`(n)` words.
    ///
    /// # Usage
    ///
    /// Borrow the x bits as exactly `words(self.n())` 64-bit words.
    /// Qubit `q` uses bit `q % 64` of word `q / 64`; padding bits are zero.
    /// Both X and Y set x bits. Use [`Pauli::letter`] to distinguish them.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_pauli::{Pauli, Phase};
    /// let p = Pauli::new(2, Phase::ONE, [3u64], [2u64]).unwrap();
    /// assert_eq!(p.x(), &[3]);
    /// ```
    ///
    /// # See also
    ///
    /// [`Pauli::z`] borrows the z bits; [`Pauli::letter`] decodes both bits.
    ///
    /// # References
    ///
    /// Kind: definition. Method: `docs/methods/pauli.md#pauli-accessors`.
    /// Source status: complete.
    #[must_use]
    pub fn x(&self) -> &[u64] {
        self.x.as_ref()
    }

    /// The z bits, [`words`]`(n)` words.
    ///
    /// # Usage
    ///
    /// Borrow the z bits as exactly `words(self.n())` 64-bit words.
    /// Qubit `q` uses bit `q % 64` of word `q / 64`; padding bits are zero.
    /// Both Z and Y set z bits. Use [`Pauli::letter`] to distinguish them.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_pauli::{Pauli, Phase};
    /// let p = Pauli::new(2, Phase::ONE, [3u64], [2u64]).unwrap();
    /// assert_eq!(p.z(), &[2]);
    /// ```
    ///
    /// # See also
    ///
    /// [`Pauli::x`] borrows the x bits; [`Pauli::letter`] decodes both bits.
    ///
    /// # References
    ///
    /// Kind: definition. Method: `docs/methods/pauli.md#pauli-accessors`.
    /// Source status: complete.
    #[must_use]
    pub fn z(&self) -> &[u64] {
        self.z.as_ref()
    }

    /// The letter of qubit `q`.
    ///
    /// # Usage
    ///
    /// Read the local letter at the zero-based qubit index `q` in `0..self.n()`.
    /// The global phase is separate; `q == self.n()` is out of range.
    /// Use [`Pauli::x`] and [`Pauli::z`] to inspect whole words.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] when `q >= n`.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_pauli::{Letter, Pauli, Phase};
    /// let p = Pauli::new(2, Phase::ONE, [3u64], [2u64]).unwrap();
    /// assert_eq!(p.letter(0), Ok(Letter::X));
    /// ```
    ///
    /// # See also
    ///
    /// [`Pauli::set_letter`] changes one letter;
    /// [`Pauli::phase`] reads the global factor.
    ///
    /// # References
    ///
    /// Kind: definition. Method: `docs/methods/pauli.md#pauliletter`.
    /// Source status: complete.
    pub fn letter(&self, q: usize) -> Result<Letter, Error> {
        check_qubit("q", q, self.n)?;
        let (w, b) = (q / 64, q % 64);
        Ok(Letter::from_bits(
            (self.x().get(w).ok_or(Error::InvalidInput {
                name: "q",
                reason: "missing x word",
            })? >> b)
                & 1
                == 1,
            (self.z().get(w).ok_or(Error::InvalidInput {
                name: "q",
                reason: "missing z word",
            })? >> b)
                & 1
                == 1,
        ))
    }

    /// The same Pauli string on borrowed storage.
    ///
    /// # Usage
    ///
    /// Borrow a string without copying its words; the qubit count, phase and letters
    /// are preserved. The buffers remain borrowed for the returned view's lifetime.
    /// Use [`Pauli::new`] when supplying different storage or parts.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_pauli::{Pauli, Phase};
    /// let p = Pauli::new(1, Phase::I, [1u64], [0u64]).unwrap();
    /// let view = p.view();
    /// assert_eq!((view.n(), view.phase(), view.x()), (1, Phase::I, &[1u64][..]));
    /// ```
    ///
    /// # See also
    ///
    /// [`Pauli::new`] constructs from separate parts; [`Pauli::x`] borrows only x words.
    ///
    /// # References
    ///
    /// Kind: definition. Method: `docs/methods/pauli.md#pauli-accessors`.
    /// Source status: complete.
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
    /// Makes the string of all `I` letters with phase `+1`.
    ///
    /// The identity `+I...I` of `n` qubits: sets every word of `x` and `z` to 0.
    ///
    /// # Usage
    ///
    /// Initialize writable x and z buffers for `n` in `1..=MAX_QUBITS` qubits.
    /// Each buffer must have exactly `words(n)` 64-bit words. Existing contents,
    /// including padding, are cleared and the phase becomes +1. Use [`Pauli::new`]
    /// to keep existing letters; zero qubits is invalid.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] when `n` is outside `1..=MAX_QUBITS`;
    /// [`Error::SizeMismatch`] when `x` or `z` does not have exactly `words(n)` words.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_pauli::{Pauli, Phase, weight};
    /// let p = Pauli::identity(3, [u64::MAX], [u64::MAX]).unwrap();
    /// assert_eq!((p.phase(), weight(&p)), (Phase::ONE, 0));
    /// ```
    ///
    /// # How it fits
    ///
    /// It gives a clean string to write a result into, for example for [`crate::product`].
    /// [`Pauli::new`] builds a string from bits that you have.
    ///
    /// # See also
    ///
    /// [`Pauli::new`] preserves supplied parts;
    /// [`Pauli::set_letter`] changes letters after initialization.
    ///
    /// # References
    ///
    /// Kind: definition. Method: `docs/methods/pauli.md#pauliidentity`.
    /// Source status: complete.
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
    ///
    /// # Usage
    ///
    /// Replace the global factor with any `Phase` (an exponent modulo 4).
    /// Letters stay fixed. This replaces the phase rather than multiplying it;
    /// use [`product`] to multiply complete Pauli strings.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_pauli::{Pauli, Phase};
    /// let mut p = Pauli::identity(1, [0u64], [0u64]).unwrap();
    /// p.set_phase(Phase::MINUS_ONE);
    /// assert_eq!(p.phase(), Phase::MINUS_ONE);
    /// ```
    ///
    /// # See also
    ///
    /// [`Pauli::phase`] reads the factor; [`product`] multiplies strings with phases.
    ///
    /// # References
    ///
    /// Kind: definition. Method: `docs/methods/pauli.md#pauliset_phase`.
    /// Source status: complete.
    pub fn set_phase(&mut self, phase: Phase) {
        self.phase = phase;
    }

    /// Sets the letter of qubit `q`; the phase does not change.
    ///
    /// # Usage
    ///
    /// Replace one letter at zero-based qubit index `q` in `0..self.n()`.
    /// Every `Letter` is valid, including I; `q == self.n()` is out of range.
    /// This leaves the global phase fixed. Use [`product`] for operator multiplication.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] when `q >= n`.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_pauli::{Letter, Pauli};
    /// let mut p = Pauli::identity(2, [0u64], [0u64]).unwrap();
    /// p.set_letter(1, Letter::Y).unwrap();
    /// assert_eq!(p.letter(1), Ok(Letter::Y));
    /// ```
    ///
    /// # See also
    ///
    /// [`Pauli::letter`] reads one letter; [`Pauli::set_phase`] changes the global factor.
    ///
    /// # References
    ///
    /// Kind: definition. Method: `docs/methods/pauli.md#pauliset_letter`.
    /// Source status: complete.
    pub fn set_letter(&mut self, q: usize, letter: Letter) -> Result<(), Error> {
        check_qubit("q", q, self.n)?;
        let (w, b) = (q / 64, q % 64);
        let (xb, zb) = letter.bits();
        let (x, z) = self.words_mut();
        let x = x.get_mut(w).ok_or(Error::InvalidInput {
            name: "q",
            reason: "missing x word",
        })?;
        let z = z.get_mut(w).ok_or(Error::InvalidInput {
            name: "q",
            reason: "missing z word",
        })?;
        *x = (*x & !(1 << b)) | (u64::from(xb) << b);
        *z = (*z & !(1 << b)) | (u64::from(zb) << b);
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
/// # Usage
///
/// Count nonidentity letters of a valid string of `1..=MAX_QUBITS` qubits.
/// The result is in `0..=p.n()` and ignores global phase; Y counts once,
/// not once per set bit. Use [`support`] for the corresponding indices.
///
/// # Citation
///
/// Citation: textbook formalism (Pauli group algebra); read: none; locator: missing.
///
/// # Units
///
/// Units: qubit counts and bit indices; exact integers, no float.
///
/// # Examples
///
/// ```
/// use ricemath_pauli::{Pauli, Phase, weight};
/// let p = Pauli::new(3, Phase::ONE, [0b101u64], [0b110u64]).unwrap(); // X Z Y
/// assert_eq!(weight(&p), 3);
/// ```
///
/// # How it fits
///
/// [`crate::support`] lists the same qubits one by one. The weight is the [Hamming
/// weight](https://en.wikipedia.org/wiki/Hamming_weight) of `x | z`.
///
/// # See also
///
/// [`support`] iterates the occupied qubits; [`Pauli::n`] counts all qubits.
///
/// # References
///
/// Kind: definition. Method: `docs/methods/pauli.md#weight`.
/// Source status: complete.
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
/// # Usage
///
/// Iterate zero-based nonidentity qubit indices in `0..p.n()` for a valid string
/// of `1..=MAX_QUBITS` qubits. Global phase does not affect support.
/// An identity string yields no indices; use [`weight`] if only the count is needed.
///
/// # Examples
///
/// ```
/// use ricemath_pauli::{Pauli, Phase, support};
/// let p = Pauli::new(70, Phase::ONE, [0b1u64, 0], [0, 0b100u64]).unwrap();
/// let mut s = support(&p);
/// assert_eq!((s.next(), s.next(), s.next()), (Some(0), Some(66), None));
/// ```
///
/// # How it fits
///
/// [`crate::weight`] counts the same qubits. [`crate::synthesis::pauli_to_z_circuit`] uses the
/// lowest qubit of the support as its target.
///
/// # See also
///
/// [`weight`] returns only the count; [`Pauli::letter`] reads a selected letter.
///
/// # References
///
/// Kind: definition. Method: `docs/methods/pauli.md#support`.
/// Source status: complete.
#[must_use]
pub fn support<S: AsRef<[u64]>>(p: &Pauli<S>) -> Support<'_> {
    Support {
        x: p.x(),
        z: p.z(),
        word: 0,
        bits: p.x().first().zip(p.z().first()).map_or(0, |(x, z)| x | z),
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
            self.bits = self.x.get(self.word)? | self.z.get(self.word)?;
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

/// Multiplies two Pauli strings and gives the exact phase of the result.
///
/// The product `out = a b` with its phase.
///
/// The phase follows design point D4: `k = ka + kb + |ax & az| + |bx & bz| + 2 |az & bx| -
/// |x & z| (mod 4)`, with `x = ax ^ bx`, `z = az ^ bz` and `|v|` the number of set bits.
///
/// # Usage
///
/// Multiply equal-length strings of `1..=MAX_QUBITS` qubits into caller storage.
/// `out` must have the same qubit count; its previous contents are replaced.
/// Order matters: `a b` can differ in phase from `b a`. Use [`commutes`]
/// if only their commutation relation is needed.
///
/// # Errors
///
/// [`Error::SizeMismatch`] when `b` or `out` has another number of qubits than `a`.
///
/// # Citation
///
/// Citation: textbook formalism (Pauli group algebra); read: none; locator: missing.
///
/// # Units
///
/// Units: qubit counts and bit indices; exact integers, no float.
///
/// # Examples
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
/// # How it fits
///
/// Use [`crate::commutes`] to learn whether the order of the product matters. The phase turns come
/// from the rules `X Y = iZ`, `Y Z = iX` and `Z X = iY`.
///
/// # See also
///
/// [`commutes`] tests whether order matters;
/// [`symplectic_inner_product`] returns the commutation parity.
///
/// # References
///
/// Kind: derived. Method: `docs/methods/pauli.md#product`.
/// Source status: complete.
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

/// Gives 0 when two Pauli strings commute and 1 when they anticommute.
///
/// The symplectic inner product of the letters of `a` and `b`: `|ax & bz| + |az & bx| mod 2`.
/// It is 0 when `a` and `b` commute and 1 when they anticommute.
///
/// # Usage
///
/// Compute the exact binary commutation parity for equal-length strings
/// of `1..=MAX_QUBITS` qubits. Global phases do not affect the result.
/// The result is 0 or 1, not a signed scalar product; use [`commutes`] for a Boolean.
///
/// # Errors
///
/// [`Error::SizeMismatch`] when `b` has another number of qubits than `a`.
///
/// # Examples
///
/// ```
/// use ricemath_pauli::{Pauli, Phase, symplectic_inner_product};
/// let x = Pauli::new(1, Phase::ONE, [1u64], [0u64]).unwrap();
/// let z = Pauli::new(1, Phase::ONE, [0u64], [1u64]).unwrap();
/// assert_eq!(symplectic_inner_product(&x, &z), Ok(1));
/// ```
///
/// # How it fits
///
/// [`crate::commutes`] gives the same answer as a `bool`. It is the pair rule of the
/// [symplectic](https://en.wikipedia.org/wiki/Symplectic_vector_space) check in
/// [`crate::is_symplectic`].
///
/// # See also
///
/// [`commutes`] returns true for parity 0; [`product`] includes the full phase.
///
/// # References
///
/// Kind: derived. Method: `docs/methods/pauli.md#symplectic_inner_product`.
/// Source status: complete.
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
/// # Usage
///
/// Test equal-length strings of `1..=MAX_QUBITS` qubits, ignoring global phases.
/// Local anticommutation can cancel across qubits, so compare complete strings.
/// Use [`symplectic_inner_product`] for parity 0 or 1, or [`product`] for the operator.
///
/// # Errors
///
/// [`Error::SizeMismatch`] when `b` has another number of qubits than `a`.
///
/// # Citation
///
/// Citation: textbook formalism (Pauli group algebra); read: none; locator: missing.
///
/// # Units
///
/// Units: qubit counts and bit indices; exact integers, no float.
///
/// # Examples
///
/// ```
/// use ricemath_pauli::{Pauli, Phase, commutes};
/// let xx = Pauli::new(2, Phase::ONE, [0b11u64], [0u64]).unwrap();
/// let zz = Pauli::new(2, Phase::ONE, [0u64], [0b11u64]).unwrap();
/// assert_eq!(commutes(&xx, &zz), Ok(true));
/// ```
///
/// # How it fits
///
/// [`crate::symplectic_inner_product`] gives the same test as a bit. Use [`crate::product`] when
/// you also need the phase of the product.
///
/// # See also
///
/// [`symplectic_inner_product`] returns binary parity;
/// [`product`] computes the ordered product and phase.
///
/// # References
///
/// Kind: derived. Method: `docs/methods/pauli.md#commutes`.
/// Source status: complete.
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
