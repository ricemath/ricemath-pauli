//! The gates of the crate: the type of a gate and its checks.
//!
//! Design point D6 (`PLAN.md`). Applying a gate `G` to a tableau of `C` gives the tableau of
//! `G C`: the gate runs after the operation of the tableau. A gate list is in time order (the
//! first gate runs first). The functions that apply gates are in the modules
//! [`single`](crate::single), [`two`](crate::two) and [`circuit`](crate::circuit).

use crate::error::{Error, check_qubit};

/// One gate of the Clifford gate set of the crate. The `usize` values are qubit indices.
///
/// ```
/// use ricemath_pauli::Gate;
/// assert_eq!(Gate::S(0).inverse(), Gate::SDag(0));
/// assert!(Gate::Cx(1, 1).check(2).is_err());
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Gate {
    /// Hadamard: `X -> Z`, `Z -> X`, `Y -> -Y`.
    H(usize),
    /// Phase gate `S = diag(1, i)`: `X -> Y`, `Y -> -X`, `Z -> Z`.
    S(usize),
    /// `S^dagger = diag(1, -i)`: `X -> -Y`, `Y -> X`, `Z -> Z`.
    SDag(usize),
    /// Pauli X: `Z -> -Z`, `Y -> -Y`.
    X(usize),
    /// Pauli Y: `X -> -X`, `Z -> -Z`.
    Y(usize),
    /// Pauli Z: `X -> -X`, `Y -> -Y`.
    Z(usize),
    /// Controlled X with (control, target): `X_c -> X_c X_t`, `Z_t -> Z_c Z_t`.
    Cx(usize, usize),
    /// Controlled Z: `X_a -> X_a Z_b`, `X_b -> Z_a X_b`.
    Cz(usize, usize),
    /// Swap of two qubits.
    Swap(usize, usize),
}

impl Gate {
    /// Checks the gate for `n` qubits: each qubit index is less than `n`, and the two qubits
    /// of a two-qubit gate differ.
    ///
    /// # Usage
    ///
    /// Use this to validate a gate without applying it. [`crate::apply_gate`] also checks
    /// its input; [`crate::apply_circuit`] checks the entire list before applying any gate.
    /// `n` counts qubits; indices are zero-based in `0..n`, and two-qubit indices must differ.
    /// No gate is valid for `n = 0`. This checks indices only, not tableau storage or its
    /// supported qubit count.
    ///
    /// # Errors
    ///
    /// Returns [`Error::InvalidInput`] (name `"gate"`) if an index is at least `n`, or
    /// if the two indices of `Cx`, `Cz`, or `Swap` are equal.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_pauli::Gate;
    /// assert_eq!(Gate::Cx(0, 1).check(2), Ok(()));
    /// assert!(Gate::Cx(1, 1).check(2).is_err());
    /// ```
    ///
    /// # See also
    ///
    /// - [`crate::apply_gate`] validates and applies one gate to a tableau.
    /// - [`crate::apply_circuit`] validates and applies a list of gates.
    /// - [`Gate::inverse`] reverses a gate without checking its indices.
    ///
    /// # References
    ///
    /// Kind: definition. Method: `docs/methods/gate.md#gatecheck`.
    /// Source status: complete.
    pub fn check(self, n: usize) -> Result<(), Error> {
        match self {
            Self::H(q) | Self::S(q) | Self::SDag(q) | Self::X(q) | Self::Y(q) | Self::Z(q) => {
                check_qubit("gate", q, n)
            }
            Self::Cx(a, b) | Self::Cz(a, b) | Self::Swap(a, b) => {
                check_qubit("gate", a, n)?;
                check_qubit("gate", b, n)?;
                if a == b {
                    Err(Error::InvalidInput {
                        name: "gate",
                        reason: "the two qubits of a two-qubit gate must differ",
                    })
                } else {
                    Ok(())
                }
            }
        }
    }

    /// The inverse gate: `S` and `SDag` swap; every other gate is its own inverse.
    ///
    /// # Usage
    /// Reverse a gate; the qubit indices are preserved without validation.
    /// # Examples
    /// ```
    /// use ricemath_pauli::Gate;
    /// assert_eq!(Gate::S(0).inverse(), Gate::SDag(0));
    /// ```
    ///
    /// # See also
    /// [`Self::check`], [`crate::circuit::invert_circuit`].
    ///
    /// # References
    ///
    /// Kind: definition. Method: `docs/methods/gate.md#gateinverse`.
    /// Source status: complete.
    #[must_use]
    pub const fn inverse(self) -> Self {
        match self {
            Self::S(q) => Self::SDag(q),
            Self::SDag(q) => Self::S(q),
            g => g,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Gate;

    #[test]
    fn checks_and_inverse() {
        assert!(Gate::H(2).check(3).is_ok());
        assert!(Gate::H(3).check(3).is_err());
        assert!(Gate::Swap(0, 2).check(3).is_ok());
        assert!(Gate::Cz(0, 3).check(3).is_err());
        assert!(Gate::Cx(3, 0).check(3).is_err());
        assert!(Gate::Cx(1, 1).check(3).is_err());
        assert_eq!(Gate::SDag(4).inverse(), Gate::S(4));
        assert_eq!(Gate::Cx(0, 1).inverse(), Gate::Cx(0, 1));
        assert_eq!(Gate::Y(0).inverse(), Gate::Y(0));
    }
}
