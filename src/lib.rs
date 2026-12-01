//! Pauli strings and Clifford tableaux of qubits, on caller storage.
//!
//! A [`Pauli`] string of `n` qubits is a phase `i^k` ([`Phase`]) and one letter `I`, `X`,
//! `Y`, `Z` for each qubit, held as two bit vectors `x` and `z` in slices of `u64` words that
//! the caller owns. A [`Tableau`] holds a Clifford operation (up to a global phase) by the
//! images of `X_j` and `Z_j` under conjugation, also in caller words. The crate gives the
//! product of Pauli strings with its exact phase, the commutation test, the symplectic inner
//! product, the weight and the support, and the symplectic check of a tableau. The arithmetic is
//! exact (bits and integers): there is no floating point in the crate.
//!
//! This crate is at its start: `PLAN.md` in the repository lists the rows that build it. Today
//! the modules [`pauli`], [`tableau`] and [`gate`] are written. Each other module holds the
//! description of the functions that a row writes; those functions are called by their module
//! path, for example `ricemath_pauli::single::apply_h`.
//!
//! The crate is `no_std` without the default feature `std`. It allocates nothing and has no
//! dependency.
//!
//! ```
//! use ricemath_pauli::{Pauli, Phase, commutes, product};
//! // X Y Z on 3 qubits: x bits 0b011, z bits 0b110 (qubit 0 is the lowest bit).
//! let a = Pauli::new(3, Phase::ONE, [0b011u64], [0b110u64]).unwrap();
//! // Z Z I
//! let b = Pauli::new(3, Phase::ONE, [0u64], [0b011u64]).unwrap();
//! assert_eq!(commutes(&a, &b), Ok(true));
//! let mut c = Pauli::identity(3, [0u64], [0u64]).unwrap();
//! product(&a, &b, &mut c).unwrap(); // (X Z)(Y Z)(Z I) = (-i Y)(i X) Z = Y X Z
//! assert_eq!((c.phase(), c.x(), c.z()), (Phase::ONE, &[0b011u64][..], &[0b101u64][..]));
//! ```
//! Given the crate root exports, importing the release functions compiles.
//! ```
//! use ricemath_pauli::{parse_pauli, write_tableau, apply_h, apply_cx,
//!     apply_circuit, conjugate, compose, inverse, synthesize, random_clifford};
//! ```
#![cfg_attr(not(feature = "std"), no_std)]

mod error;
mod phase;

pub mod circuit;
pub mod compose;
pub mod gate;
pub mod inverse;
pub mod pauli;
pub mod random;
pub mod single;
pub mod synthesis;
pub mod tableau;
pub mod tableau_text;
pub mod text;
pub mod two;

pub use error::Error;
pub use gate::Gate;
pub use pauli::{Letter, MAX_QUBITS, Pauli, Support};
pub use phase::Phase;

// Root-level re-exports of the functions. A function row adds nothing here: the report row of
// release 0.1 adds the re-exports of the functions that the other rows wrote.
pub use pauli::{commutes, product, support, symplectic_inner_product, weight, words};
pub use tableau::{Tableau, is_symplectic, tableau_bits_len, tableau_signs_len};

/// The crate version, from `Cargo.toml`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert!(!super::VERSION.is_empty());
    }
}
