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
//! The modules provide text conversion, Clifford gates, circuits, conjugation, composition,
//! inverse, synthesis and uniform random Clifford generation. Their public functions are also
//! available at the crate root.
//!
//! The `_f32` forms take `f32`. The `_ratio` forms take integers and exact ratios ([`ExactNumber`]).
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
#![forbid(unsafe_code)]
#![cfg_attr(not(feature = "std"), no_std)]

mod error;
mod number;
mod phase;

pub mod circuit;
pub mod compose;
pub mod gate;
pub mod inverse;
pub mod pauli;
pub mod random;
pub mod single;
pub mod state;
pub mod synthesis;
pub mod tableau;
pub mod tableau_text;
pub mod text;
pub mod two;

pub use error::Error;
pub use number::{ExactNumber, Fraction};
pub use gate::Gate;
pub use pauli::{Letter, MAX_QUBITS, Pauli, Support};
pub use phase::Phase;

// Public functions are available both through their modules and at the crate root.
pub use circuit::{apply_circuit, apply_gate};
pub use compose::{compose, conjugate};
pub use inverse::inverse;
pub use pauli::{commutes, product, support, symplectic_inner_product, weight, words};
pub use random::random_clifford;
pub use single::{apply_h, apply_s, apply_s_dag, apply_x, apply_y, apply_z};
pub use synthesis::{synthesis_bound, synthesize};
pub use tableau::{Tableau, is_symplectic, tableau_bits_len, tableau_signs_len};
pub use tableau_text::{parse_tableau, write_tableau};
pub use text::{parse_pauli, write_pauli};
pub use two::{apply_cx, apply_cz, apply_swap};

/// The crate version, from `Cargo.toml`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert_ne!(super::VERSION, "");
    }
}
