//! The error type of every function, and the shared input checks.
//!
//! Design point D7 (`PLAN.md`). The checks are crate-internal: a function calls them first and
//! changes no output before they pass.

use core::fmt;

use crate::pauli::MAX_QUBITS;

/// Why a function gave no result.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// An input is not valid: a number of qubits outside 1 to [`MAX_QUBITS`], a qubit index
    /// at or above the number of qubits, two equal qubits of a two-qubit gate, a storage bit
    /// at or above the number of qubits that is set, or a random source that gives no usable
    /// words.
    InvalidInput {
        /// The name of the input (`"n"`, `"q"`, `"x"`, `"z"`, `"bits"`, `"signs"`, `"gate"`,
        /// `"rng"`).
        name: &'static str,
        /// What is wrong.
        reason: &'static str,
    },
    /// Two inputs must have the same size and do not: a storage slice of the wrong length, or
    /// two Pauli strings or tableaux of different numbers of qubits.
    SizeMismatch {
        /// The name of the input with the wrong size.
        name: &'static str,
        /// The size that the function needs.
        expected: usize,
        /// The size that the input has.
        found: usize,
    },
    /// The bits of a tableau are not a symplectic matrix: the rows are not the images of
    /// `X_0 .. X_(n-1), Z_0 .. Z_(n-1)` under a Clifford operation.
    NotSymplectic,
    /// A text is not in the text form of the crate.
    Parse {
        /// The byte position in the text where the fault is.
        position: usize,
        /// What is wrong.
        reason: &'static str,
    },
    /// An output slice is too short.
    BufferTooSmall {
        /// The length that the function needs.
        needed: usize,
        /// The length of the slice.
        found: usize,
    },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidInput { name, reason } => write!(f, "invalid input {name}: {reason}"),
            Self::SizeMismatch {
                name,
                expected,
                found,
            } => write!(f, "size of {name} is {found}, expected {expected}"),
            Self::NotSymplectic => write!(f, "the tableau is not symplectic"),
            Self::Parse { position, reason } => {
                write!(f, "parse error at byte {position}: {reason}")
            }
            Self::BufferTooSmall { needed, found } => {
                write!(f, "output slice has length {found}, needs {needed}")
            }
        }
    }
}

impl core::error::Error for Error {}

/// Checks a number of qubits: 1 to [`MAX_QUBITS`] (name `"n"`).
pub(crate) fn check_qubits(n: usize) -> Result<(), Error> {
    if (1..=MAX_QUBITS).contains(&n) {
        Ok(())
    } else {
        Err(Error::InvalidInput {
            name: "n",
            reason: "the number of qubits must be 1 to MAX_QUBITS",
        })
    }
}

/// Checks a qubit index: less than `n`.
pub(crate) fn check_qubit(name: &'static str, q: usize, n: usize) -> Result<(), Error> {
    if q < n {
        Ok(())
    } else {
        Err(Error::InvalidInput {
            name,
            reason: "the qubit index must be less than the number of qubits",
        })
    }
}

/// Checks that a size is the expected size.
pub(crate) fn check_size(name: &'static str, expected: usize, found: usize) -> Result<(), Error> {
    if expected == found {
        Ok(())
    } else {
        Err(Error::SizeMismatch {
            name,
            expected,
            found,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{Error, check_qubit, check_qubits, check_size};
    use crate::pauli::MAX_QUBITS;

    #[test]
    fn checks() {
        assert_eq!(check_qubits(1), Ok(()));
        assert_eq!(check_qubits(MAX_QUBITS), Ok(()));
        assert!(matches!(
            check_qubits(0),
            Err(Error::InvalidInput { name: "n", .. })
        ));
        assert!(check_qubits(MAX_QUBITS + 1).is_err());
        assert_eq!(check_qubit("q", 2, 3), Ok(()));
        assert!(matches!(
            check_qubit("q", 3, 3),
            Err(Error::InvalidInput { name: "q", .. })
        ));
        assert_eq!(check_size("x", 2, 2), Ok(()));
        assert_eq!(
            check_size("x", 2, 3),
            Err(Error::SizeMismatch {
                name: "x",
                expected: 2,
                found: 3
            })
        );
    }

    #[cfg(feature = "std")]
    #[test]
    fn errors_display() {
        extern crate std;
        use std::string::ToString;
        let e = Error::InvalidInput {
            name: "q",
            reason: "r",
        };
        assert_eq!(e.to_string(), "invalid input q: r");
        let e = Error::SizeMismatch {
            name: "x",
            expected: 1,
            found: 2,
        };
        assert_eq!(e.to_string(), "size of x is 2, expected 1");
        assert_eq!(
            Error::NotSymplectic.to_string(),
            "the tableau is not symplectic"
        );
        let e = Error::Parse {
            position: 3,
            reason: "r",
        };
        assert_eq!(e.to_string(), "parse error at byte 3: r");
        let e = Error::BufferTooSmall {
            needed: 5,
            found: 4,
        };
        assert_eq!(e.to_string(), "output slice has length 4, needs 5");
        let e: &dyn core::error::Error = &e;
        assert!(e.source().is_none());
    }
}
