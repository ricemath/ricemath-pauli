//! The phase of a Pauli string: a power of `i`, an integer mod 4.
//!
//! Design point D2 (`PLAN.md`).

use core::ops::Mul;

/// The phase `i^k` of a Pauli string, with `k` in `0..4`.
///
/// ```
/// use ricemath_pauli::Phase;
/// assert_eq!(Phase::I * Phase::I, Phase::MINUS_ONE);
/// assert_eq!(Phase::from_exponent(7), Phase::MINUS_I);
/// assert_eq!(Phase::I.conj(), Phase::MINUS_I);
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Phase(u8);

impl Phase {
    /// `+1` (`k = 0`).
    pub const ONE: Self = Self(0);
    /// `+i` (`k = 1`).
    pub const I: Self = Self(1);
    /// `-1` (`k = 2`).
    pub const MINUS_ONE: Self = Self(2);
    /// `-i` (`k = 3`).
    pub const MINUS_I: Self = Self(3);

    /// The phase `i^k` (`k` is taken mod 4).
    ///
    /// # Usage
    /// Construct a phase from any exponent; it is reduced modulo four.
    /// # Examples
    /// ```
    /// use ricemath_pauli::Phase;
    /// assert_eq!(Phase::from_exponent(7), Phase::MINUS_I);
    /// ```
    ///
    /// # See also
    /// [`Self::exponent`].
    ///
    /// # References
    ///
    /// Kind: definition. Method: `docs/methods/phase.md#phasefrom_exponent`.
    /// Source status: complete.
    #[must_use]
    pub const fn from_exponent(k: u32) -> Self {
        Self((k % 4) as u8)
    }

    /// The exponent `k` in `0..4` of `i^k`.
    ///
    /// # Usage
    /// Read the canonical exponent in `0..4`.
    /// # Examples
    /// ```
    /// use ricemath_pauli::Phase;
    /// assert_eq!(Phase::MINUS_I.exponent(), 3);
    /// ```
    ///
    /// # See also
    /// [`Self::from_exponent`].
    ///
    /// # References
    ///
    /// Kind: definition. Method: `docs/methods/phase.md#phaseexponent`.
    /// Source status: complete.
    #[must_use]
    pub const fn exponent(self) -> u8 {
        self.0
    }

    /// True for `+1` and `-1`.
    ///
    /// # Usage
    /// Test whether a phase is a real sign.
    /// # Examples
    /// ```
    /// use ricemath_pauli::Phase;
    /// assert!(Phase::MINUS_ONE.is_real());
    /// ```
    ///
    /// # See also
    /// [`Self::conj`].
    ///
    /// # References
    ///
    /// Kind: definition. Method: `docs/methods/phase.md#phaseis_real`.
    /// Source status: complete.
    #[must_use]
    pub const fn is_real(self) -> bool {
        self.0 & 1 == 0
    }

    /// The complex conjugate, `i^(-k)`.
    ///
    /// # Usage
    /// Conjugate a phase, for example when inverting a Pauli operator.
    /// # Examples
    /// ```
    /// use ricemath_pauli::Phase;
    /// assert_eq!(Phase::I.conj(), Phase::MINUS_I);
    /// ```
    ///
    /// # See also
    /// [`Self::is_real`].
    ///
    /// # References
    ///
    /// Kind: definition. Method: `docs/methods/phase.md#phaseconj`.
    /// Source status: complete.
    #[must_use]
    pub const fn conj(self) -> Self {
        Self((4 - self.0) % 4)
    }

    /// `i^(k + d)`, with `d` taken mod 4 (crate-internal: the phase sums of products).
    pub(crate) const fn add(self, d: u32) -> Self {
        Self(((self.0 as u32 + (d % 4)) % 4) as u8)
    }
}

impl Mul for Phase {
    type Output = Self;

    fn mul(self, rhs: Self) -> Self {
        self.add(u32::from(rhs.0))
    }
}

#[cfg(test)]
mod tests {
    use super::Phase;

    #[test]
    fn group_laws() {
        let all = [Phase::ONE, Phase::I, Phase::MINUS_ONE, Phase::MINUS_I];
        for (i, a) in all.iter().enumerate() {
            assert_eq!(a.exponent() as usize, i);
            assert_eq!(*a * a.conj(), Phase::ONE);
            assert_eq!(a.is_real(), i % 2 == 0);
            for (j, b) in all.iter().enumerate() {
                assert_eq!(*a * *b, all[(i + j) % 4]);
                assert_eq!(*a * *b, *b * *a);
            }
        }
        assert_eq!(Phase::from_exponent(u32::MAX), Phase::MINUS_I);
        assert_eq!(Phase::default(), Phase::ONE);
        assert_eq!(Phase::MINUS_I.add(u32::MAX), Phase::MINUS_ONE);
    }
}
