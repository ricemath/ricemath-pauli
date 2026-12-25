//! The one-qubit gates applied to a tableau: H, S, S^dagger, X, Y, Z, and the square roots
//! `SQRT_X`, `SQRT_X^dagger`, `SQRT_Y`, `SQRT_Y^dagger`.
//!
//! Implements row `SINGLE-QUBIT-GATES`, tested in `tests/single.rs` and specified in
//! `spec/single_qubit_gates.yaml`.
//!
//! Public signatures:
//!
//! ```text
//! pub fn apply_h<S: AsRef<[u64]> + AsMut<[u64]>>(t: &mut Tableau<S>, q: usize) -> Result<(), Error>
//! pub fn apply_s<S: AsRef<[u64]> + AsMut<[u64]>>(t: &mut Tableau<S>, q: usize) -> Result<(), Error>
//! pub fn apply_s_dag<S: AsRef<[u64]> + AsMut<[u64]>>(t: &mut Tableau<S>, q: usize) -> Result<(), Error>
//! pub fn apply_x<S: AsRef<[u64]> + AsMut<[u64]>>(t: &mut Tableau<S>, q: usize) -> Result<(), Error>
//! pub fn apply_y<S: AsRef<[u64]> + AsMut<[u64]>>(t: &mut Tableau<S>, q: usize) -> Result<(), Error>
//! pub fn apply_z<S: AsRef<[u64]> + AsMut<[u64]>>(t: &mut Tableau<S>, q: usize) -> Result<(), Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/single_qubit_gates.yaml` | the six functions | `gates.tsv` rows `H`, `S`, `SDG`, `X`, `Y`, `Z` |
//! | `spec/sqrt_gates.yaml` | `apply_sqrt_x`, `apply_sqrt_x_dag`, `apply_sqrt_y`, `apply_sqrt_y_dag` | `tests/data/sqrt_gates.tsv` |
//!
//! Each function makes the tableau of `G C` from the tableau of `C` (design point D6): it
//! conjugates every row by the gate. First `crate::error::check_qubit("q", q, t.n())`; on an
//! error the tableau does not change. Then for each row `r` in `0..2n`, with `a` the x bit and
//! `b` the z bit of qubit `q` in row `r` and `s` its sign bit (`t.row_mut(r)`, `t.sign(r)`,
//! `t.set_sign(r, ..)` of `src/tableau.rs`), the update is (`^` exclusive or, `&` and, `!b` = 1 - b):
//!
//! ```text
//! H:     s ^= a & b;   swap a and b
//! S:     s ^= a & b;   b ^= a
//! S_dag: s ^= a & !b;  b ^= a
//! X:     s ^= b
//! Y:     s ^= a ^ b
//! Z:     s ^= a
//! ```
//!
//! The square roots use the same update, on the old values `a`, `b`:
//!
//! ```text
//! SQRT_X:     s ^= !a & b;  a ^= b
//! SQRT_X_dag: s ^= a & b;   a ^= b
//! SQRT_Y:     s ^= a & !b;  swap a and b
//! SQRT_Y_dag: s ^= !a & b;  swap a and b
//! ```
//!
//! These rules were checked against dense matrices for every row of `tests/fixtures/gates.tsv`
//! with at most 4 qubits (`tools/oracle/model.py`, `apply_gate`). Cost: `2n` rows, O(1) each.

use crate::error::{Error, check_qubit};
use crate::tableau::Tableau;

/// Conjugates each row at `q`, preserving every other bit and checking before mutation.
fn update<S: AsRef<[u64]> + AsMut<[u64]>>(
    t: &mut Tableau<S>,
    q: usize,
    rule: impl Fn(bool, bool) -> (bool, bool, bool),
) -> Result<(), Error> {
    check_qubit("q", q, t.n())?;
    let word = q / 64;
    let mask = 1u64 << (q % 64);
    for r in 0..2 * t.n() {
        let (x, z) = t.row_mut(r);
        let x = x.get_mut(word).ok_or(Error::InvalidInput {
            name: "q",
            reason: "missing x word",
        })?;
        let z = z.get_mut(word).ok_or(Error::InvalidInput {
            name: "q",
            reason: "missing z word",
        })?;
        let (a, b, flip) = rule(*x & mask != 0, *z & mask != 0);
        *x = (*x & !mask) | (u64::from(a) * mask);
        *z = (*z & !mask) | (u64::from(b) * mask);
        t.set_sign(r, t.sign(r) ^ flip);
    }
    Ok(())
}

/// Adds the Hadamard gate on qubit `q` to a tableau.
///
/// Applies H on qubit `q`: `X -> Z, Z -> X, Y -> -Y` under conjugation.
///
/// Changes the tableau of `C` into the tableau of `G C`, with `G = H` on `q`.
///
/// # Usage
///
/// Use to swap the X and Z bases on one qubit.
/// It appends the gate after the operation of `t` (`G C`, not `C G`).
/// `q` is a zero-based qubit index, `0..t.n()` (no units).
/// A common mistake: H is not a square root of a Pauli gate.
///
/// # Errors
///
/// [`Error::InvalidInput`] when `q >= t.n()`; the tableau does not change.
///
/// # Examples
///
/// ```
/// use ricemath_pauli::{apply_h, Letter, Phase, Tableau};
/// fn main() -> Result<(), ricemath_pauli::Error> {
///     let mut bits = [0u64; 4];
///     let mut signs = [0u64; 1];
///     let mut t = Tableau::identity(1, &mut bits[..], &mut signs[..])?;
///     apply_h(&mut t, 0)?;
///     assert_eq!(t.row(0)?.letter(0)?, Letter::Z);
///     assert_eq!(t.row(0)?.phase(), Phase::ONE);
///     Ok(())
/// }
/// ```
///
/// # How it fits
///
/// [`crate::apply_s`] is the phase gate and [`crate::apply_cx`] is a two-qubit gate.
/// [`crate::apply_gate`] picks a gate from data. See the [Hadamard
/// gate](https://en.wikipedia.org/wiki/Quantum_logic_gate#Hadamard_gate).
///
/// # See also
///
/// - [`apply_s`]: maps `X` to `Y` and keeps `Z`.
/// - [`crate::apply_cx`]: the two-qubit controlled-X gate.
/// - [`crate::apply_gate`]: the same gate chosen by a [`crate::Gate`] value.
///
/// # References
///
/// Kind: derived. Method: `docs/methods/single.md#apply_h`.
/// - Aaronson, S., Gottesman, D. (2004), Improved simulation of stabilizer circuits; role: see-also; locator: missing; not read by the authors.
///
/// Source status: complete.
pub fn apply_h<S: AsRef<[u64]> + AsMut<[u64]>>(t: &mut Tableau<S>, q: usize) -> Result<(), Error> {
    update(t, q, |a, b| (b, a, a & b))
}

/// Adds the phase gate S on qubit `q` to a tableau.
///
/// Applies S on qubit `q`: `X -> Y, Y -> -X, Z -> Z` under conjugation.
///
/// Changes the tableau of `C` into the tableau of `G C`, with `G = S` on `q`.
///
/// # Usage
///
/// Use for the phase gate; use [`apply_s_dag`] for its inverse.
/// It appends the gate after the operation of `t` (`G C`, not `C G`).
/// `q` is a zero-based qubit index, `0..t.n()` (no units).
/// A common mistake: S is not its own inverse (`S S = Z`).
///
/// # Errors
///
/// [`Error::InvalidInput`] when `q >= t.n()`; the tableau does not change.
///
/// # Examples
///
/// ```
/// use ricemath_pauli::{apply_s, Letter, Phase, Tableau};
/// fn main() -> Result<(), ricemath_pauli::Error> {
///     let mut bits = [0u64; 4];
///     let mut signs = [0u64; 1];
///     let mut t = Tableau::identity(1, &mut bits[..], &mut signs[..])?;
///     apply_s(&mut t, 0)?;
///     assert_eq!(t.row(0)?.letter(0)?, Letter::Y);
///     assert_eq!(t.row(0)?.phase(), Phase::ONE);
///     Ok(())
/// }
/// ```
///
/// # How it fits
///
/// [`crate::apply_s_dag`] undoes it. [`crate::apply_h`] is the Hadamard gate. See the [phase
/// gate](https://en.wikipedia.org/wiki/Quantum_logic_gate#Phase_shift_gates).
///
/// # See also
///
/// - [`apply_s_dag`]: the inverse.
/// - [`apply_z`]: equals S applied two times.
/// - [`crate::apply_gate`]: the same gate chosen by a [`crate::Gate`] value.
///
/// # References
///
/// Kind: derived. Method: `docs/methods/single.md#apply_s`.
/// - Aaronson, S., Gottesman, D. (2004), Improved simulation of stabilizer circuits; role: see-also; locator: missing; not read by the authors.
///
/// Source status: complete.
pub fn apply_s<S: AsRef<[u64]> + AsMut<[u64]>>(t: &mut Tableau<S>, q: usize) -> Result<(), Error> {
    update(t, q, |a, b| (a, b ^ a, a & b))
}

/// Adds the gate that undoes S on qubit `q` to a tableau.
///
/// Applies S^dagger on qubit `q`: `X -> -Y, Y -> X, Z -> Z` under conjugation.
///
/// Changes the tableau of `C` into the tableau of `G C`, with `G = S^dagger` on `q`.
///
/// # Usage
///
/// Use to undo [`apply_s`].
/// It appends the gate after the operation of `t` (`G C`, not `C G`).
/// `q` is a zero-based qubit index, `0..t.n()` (no units).
/// A common mistake: `X` maps to `-Y` here, but to `+Y` under S.
///
/// # Errors
///
/// [`Error::InvalidInput`] when `q >= t.n()`; the tableau does not change.
///
/// # Examples
///
/// ```
/// use ricemath_pauli::{apply_s_dag, Letter, Phase, Tableau};
/// fn main() -> Result<(), ricemath_pauli::Error> {
///     let mut bits = [0u64; 4];
///     let mut signs = [0u64; 1];
///     let mut t = Tableau::identity(1, &mut bits[..], &mut signs[..])?;
///     apply_s_dag(&mut t, 0)?;
///     assert_eq!(t.row(0)?.letter(0)?, Letter::Y);
///     assert_eq!(t.row(0)?.phase(), Phase::MINUS_ONE);
///     Ok(())
/// }
/// ```
///
/// # How it fits
///
/// It undoes [`crate::apply_s`]. [`crate::circuit::invert_circuit`] uses it to reverse a circuit.
///
/// # See also
///
/// - [`apply_s`]: the inverse.
/// - [`apply_z`]: equals this gate applied two times.
/// - [`crate::apply_gate`]: the same gate chosen by a [`crate::Gate`] value.
///
/// # References
///
/// Kind: derived. Method: `docs/methods/single.md#apply_s_dag`.
/// - Aaronson, S., Gottesman, D. (2004), Improved simulation of stabilizer circuits; role: see-also; locator: missing; not read by the authors.
///
/// Source status: complete.
pub fn apply_s_dag<S: AsRef<[u64]> + AsMut<[u64]>>(
    t: &mut Tableau<S>,
    q: usize,
) -> Result<(), Error> {
    update(t, q, |a, b| (a, b ^ a, a && !b))
}

/// Adds the Pauli X gate (the bit flip) on qubit `q` to a tableau.
///
/// Applies X on qubit `q`: `X -> X, Y -> -Y, Z -> -Z` under conjugation.
///
/// Changes the tableau of `C` into the tableau of `G C`, with `G = X` on `q`.
///
/// # Usage
///
/// Use for a Pauli X; it changes signs only, never letters.
/// It appends the gate after the operation of `t` (`G C`, not `C G`).
/// `q` is a zero-based qubit index, `0..t.n()` (no units).
/// A common mistake: the sign changes on the `Z` image (row `n + q`), not on `X`.
///
/// # Errors
///
/// [`Error::InvalidInput`] when `q >= t.n()`; the tableau does not change.
///
/// # Examples
///
/// ```
/// use ricemath_pauli::{apply_x, Letter, Phase, Tableau};
/// fn main() -> Result<(), ricemath_pauli::Error> {
///     let mut bits = [0u64; 4];
///     let mut signs = [0u64; 1];
///     let mut t = Tableau::identity(1, &mut bits[..], &mut signs[..])?;
///     apply_x(&mut t, 0)?;
///     assert_eq!(t.row(1)?.letter(0)?, Letter::Z);
///     assert_eq!(t.row(1)?.phase(), Phase::MINUS_ONE);
///     Ok(())
/// }
/// ```
///
/// # How it fits
///
/// [`crate::apply_y`] and [`crate::apply_z`] are the other Pauli gates. They change signs only.
///
/// # See also
///
/// - [`apply_y`]: flips the signs of both the `X` and `Z` images.
/// - [`apply_z`]: flips the sign of the `X` image.
/// - [`crate::apply_gate`]: the same gate chosen by a [`crate::Gate`] value.
///
/// # References
///
/// Kind: derived. Method: `docs/methods/single.md#apply_x`.
/// - Aaronson, S., Gottesman, D. (2004), Improved simulation of stabilizer circuits; role: see-also; locator: missing; not read by the authors.
///
/// Source status: complete.
pub fn apply_x<S: AsRef<[u64]> + AsMut<[u64]>>(t: &mut Tableau<S>, q: usize) -> Result<(), Error> {
    update(t, q, |a, b| (a, b, b))
}

/// Adds the Pauli Y gate on qubit `q` to a tableau.
///
/// Applies Y on qubit `q`: `X -> -X, Y -> Y, Z -> -Z` under conjugation.
///
/// Changes the tableau of `C` into the tableau of `G C`, with `G = Y` on `q`.
///
/// # Usage
///
/// Use for a Pauli Y; it changes signs only, never letters.
/// It appends the gate after the operation of `t` (`G C`, not `C G`).
/// `q` is a zero-based qubit index, `0..t.n()` (no units).
/// A common mistake: a tableau drops the global phase, so `Y` and `X Z` look the same.
///
/// # Errors
///
/// [`Error::InvalidInput`] when `q >= t.n()`; the tableau does not change.
///
/// # Examples
///
/// ```
/// use ricemath_pauli::{apply_y, Letter, Phase, Tableau};
/// fn main() -> Result<(), ricemath_pauli::Error> {
///     let mut bits = [0u64; 4];
///     let mut signs = [0u64; 1];
///     let mut t = Tableau::identity(1, &mut bits[..], &mut signs[..])?;
///     apply_y(&mut t, 0)?;
///     assert_eq!(t.row(0)?.letter(0)?, Letter::X);
///     assert_eq!(t.row(0)?.phase(), Phase::MINUS_ONE);
///     Ok(())
/// }
/// ```
///
/// # How it fits
///
/// See [`crate::apply_x`] and [`crate::apply_z`] for the other Pauli gates. They change signs only.
///
/// # See also
///
/// - [`apply_x`]: flips the sign of the `Z` image only.
/// - [`apply_z`]: flips the sign of the `X` image only.
/// - [`crate::apply_gate`]: the same gate chosen by a [`crate::Gate`] value.
///
/// # References
///
/// Kind: derived. Method: `docs/methods/single.md#apply_y`.
/// - Aaronson, S., Gottesman, D. (2004), Improved simulation of stabilizer circuits; role: see-also; locator: missing; not read by the authors.
///
/// Source status: complete.
pub fn apply_y<S: AsRef<[u64]> + AsMut<[u64]>>(t: &mut Tableau<S>, q: usize) -> Result<(), Error> {
    update(t, q, |a, b| (a, b, a ^ b))
}

/// Adds the Pauli Z gate (the phase flip) on qubit `q` to a tableau.
///
/// Applies Z on qubit `q`: `X -> -X, Y -> -Y, Z -> Z` under conjugation.
///
/// Changes the tableau of `C` into the tableau of `G C`, with `G = Z` on `q`.
///
/// # Usage
///
/// Use for a Pauli Z; it changes signs only, never letters.
/// It appends the gate after the operation of `t` (`G C`, not `C G`).
/// `q` is a zero-based qubit index, `0..t.n()` (no units).
/// A common mistake: the sign changes on the `X` image (row `q`), not on `Z`.
///
/// # Errors
///
/// [`Error::InvalidInput`] when `q >= t.n()`; the tableau does not change.
///
/// # Examples
///
/// ```
/// use ricemath_pauli::{apply_z, Letter, Phase, Tableau};
/// fn main() -> Result<(), ricemath_pauli::Error> {
///     let mut bits = [0u64; 4];
///     let mut signs = [0u64; 1];
///     let mut t = Tableau::identity(1, &mut bits[..], &mut signs[..])?;
///     apply_z(&mut t, 0)?;
///     assert_eq!(t.row(0)?.letter(0)?, Letter::X);
///     assert_eq!(t.row(0)?.phase(), Phase::MINUS_ONE);
///     Ok(())
/// }
/// ```
///
/// # How it fits
///
/// See [`crate::apply_x`] and [`crate::apply_y`]. Two [`crate::apply_s`] gates in a row make one Z
/// gate.
///
/// # See also
///
/// - [`apply_x`]: flips the sign of the `Z` image only.
/// - [`apply_s`]: a square root of `Z`.
/// - [`crate::apply_gate`]: the same gate chosen by a [`crate::Gate`] value.
///
/// # References
///
/// Kind: derived. Method: `docs/methods/single.md#apply_z`.
/// - Aaronson, S., Gottesman, D. (2004), Improved simulation of stabilizer circuits; role: see-also; locator: missing; not read by the authors.
///
/// Source status: complete.
pub fn apply_z<S: AsRef<[u64]> + AsMut<[u64]>>(t: &mut Tableau<S>, q: usize) -> Result<(), Error> {
    update(t, q, |a, b| (a, b, a))
}

/// Applies `SQRT_X` on qubit `q`.
///
/// Changes the tableau of `C` into the tableau of `G C`, with `G = SQRT_X` on `q`.
///
/// # Usage
/// Apply a positive square root of X to an existing tableau.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] when `q >= t.n()`, leaving the tableau unchanged.
///
/// # Examples
///
/// ```
/// use ricemath_pauli::Tableau;
/// let mut bits = [0u64; 4];
/// let mut signs = [0u64; 1];
/// let mut t = Tableau::identity(1, &mut bits[..], &mut signs[..]).unwrap();
/// assert!(ricemath_pauli::single::apply_sqrt_x(&mut t, 0).is_ok());
/// assert!(ricemath_pauli::single::apply_sqrt_x(&mut t, 1).is_err());
/// ```
///
/// # See also
/// [`apply_sqrt_x_dag`], [`apply_x`].
///
/// # References
///
/// Kind: derived. Method: `docs/methods/single.md#apply_sqrt_x`.
/// - Aaronson, S., Gottesman, D. (2004), Improved simulation of stabilizer circuits; role: see-also; locator: missing; not read by the authors.
///
/// Source status: complete.
pub fn apply_sqrt_x<S: AsRef<[u64]> + AsMut<[u64]>>(
    t: &mut Tableau<S>,
    q: usize,
) -> Result<(), Error> {
    update(t, q, |a, b| (a ^ b, b, !a && b))
}

/// Applies `SQRT_X^dagger` on qubit `q`.
///
/// Changes the tableau of `C` into the tableau of `G C`, with `G = SQRT_X^dagger` on `q`.
///
/// # Usage
/// Apply the inverse square root of X to an existing tableau.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] when `q >= t.n()`, leaving the tableau unchanged.
///
/// # Examples
///
/// ```
/// use ricemath_pauli::Tableau;
/// let mut bits = [0u64; 4];
/// let mut signs = [0u64; 1];
/// let mut t = Tableau::identity(1, &mut bits[..], &mut signs[..]).unwrap();
/// assert!(ricemath_pauli::single::apply_sqrt_x_dag(&mut t, 0).is_ok());
/// assert!(ricemath_pauli::single::apply_sqrt_x_dag(&mut t, 1).is_err());
/// ```
///
/// # See also
/// [`apply_sqrt_x`], [`apply_x`].
///
/// # References
///
/// Kind: derived. Method: `docs/methods/single.md#apply_sqrt_x_dag`.
/// - Aaronson, S., Gottesman, D. (2004), Improved simulation of stabilizer circuits; role: see-also; locator: missing; not read by the authors.
///
/// Source status: complete.
pub fn apply_sqrt_x_dag<S: AsRef<[u64]> + AsMut<[u64]>>(
    t: &mut Tableau<S>,
    q: usize,
) -> Result<(), Error> {
    update(t, q, |a, b| (a ^ b, b, a && b))
}

/// Applies `SQRT_Y` on qubit `q`.
///
/// Changes the tableau of `C` into the tableau of `G C`, with `G = SQRT_Y` on `q`.
///
/// # Usage
/// Apply a positive square root of Y to an existing tableau.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] when `q >= t.n()`, leaving the tableau unchanged.
///
/// # Examples
///
/// ```
/// use ricemath_pauli::Tableau;
/// let mut bits = [0u64; 4];
/// let mut signs = [0u64; 1];
/// let mut t = Tableau::identity(1, &mut bits[..], &mut signs[..]).unwrap();
/// assert!(ricemath_pauli::single::apply_sqrt_y(&mut t, 0).is_ok());
/// assert!(ricemath_pauli::single::apply_sqrt_y(&mut t, 1).is_err());
/// ```
///
/// # See also
/// [`apply_sqrt_y_dag`], [`apply_y`].
///
/// # References
///
/// Kind: derived. Method: `docs/methods/single.md#apply_sqrt_y`.
/// - Aaronson, S., Gottesman, D. (2004), Improved simulation of stabilizer circuits; role: see-also; locator: missing; not read by the authors.
///
/// Source status: complete.
pub fn apply_sqrt_y<S: AsRef<[u64]> + AsMut<[u64]>>(
    t: &mut Tableau<S>,
    q: usize,
) -> Result<(), Error> {
    update(t, q, |a, b| (b, a, a && !b))
}

/// Applies `SQRT_Y^dagger` on qubit `q`.
///
/// Changes the tableau of `C` into the tableau of `G C`, with `G = SQRT_Y^dagger` on `q`.
///
/// # Usage
/// Apply the inverse square root of Y to an existing tableau.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] when `q >= t.n()`, leaving the tableau unchanged.
///
/// # Examples
///
/// ```
/// use ricemath_pauli::Tableau;
/// let mut bits = [0u64; 4];
/// let mut signs = [0u64; 1];
/// let mut t = Tableau::identity(1, &mut bits[..], &mut signs[..]).unwrap();
/// assert!(ricemath_pauli::single::apply_sqrt_y_dag(&mut t, 0).is_ok());
/// assert!(ricemath_pauli::single::apply_sqrt_y_dag(&mut t, 1).is_err());
/// ```
///
/// # See also
/// [`apply_sqrt_y`], [`apply_y`].
///
/// # References
///
/// Kind: derived. Method: `docs/methods/single.md#apply_sqrt_y_dag`.
/// - Aaronson, S., Gottesman, D. (2004), Improved simulation of stabilizer circuits; role: see-also; locator: missing; not read by the authors.
///
/// Source status: complete.
pub fn apply_sqrt_y_dag<S: AsRef<[u64]> + AsMut<[u64]>>(
    t: &mut Tableau<S>,
    q: usize,
) -> Result<(), Error> {
    update(t, q, |a, b| (b, a, !a && b))
}
