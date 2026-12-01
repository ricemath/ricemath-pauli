//! A gate or a gate list applied to a tableau.
//!
//! Status: implemented. Row `CIRCUIT`, tested in `tests/circuit.rs` and specified in
//! `spec/circuit.yaml`.
//!
//! Public signatures:
//!
//! ```text
//! pub fn apply_gate<S: AsRef<[u64]> + AsMut<[u64]>>(t: &mut Tableau<S>, gate: Gate) -> Result<(), Error>
//! pub fn apply_circuit<S: AsRef<[u64]> + AsMut<[u64]>>(t: &mut Tableau<S>, gates: &[Gate]) -> Result<(), Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/circuit.yaml` | `apply_gate`, `apply_circuit` | `gates.tsv` (all rows), `tableaux.tsv` (column `circuit`) |
//!
//! `apply_gate` calls the function of `crate::single` or `crate::two` for the gate (a `match`
//! on every variant of `Gate`). `apply_circuit` first checks every gate with `Gate::check(t.n())`
//! and changes nothing when one fails (the error of the first bad gate); then it applies the
//! gates in time order (the first gate of the slice runs first), so the result is the tableau of
//! `g_last ... g_1 C`. An empty slice changes nothing.

use crate::single::{apply_h, apply_s, apply_s_dag, apply_x, apply_y, apply_z};
use crate::two::{apply_cx, apply_cz, apply_swap};
use crate::{Error, Gate, Tableau};

/// Applies one gate after the operation already stored in the tableau.
///
/// # Usage
///
/// Use this for one gate; use [`crate::apply_circuit`] for a list checked before any changes.
/// The tableau has `1..=16384` qubits. Gate indices are zero-based in `0..t.n()`;
/// a two-qubit gate needs distinct indices (control first for `Gate::Cx`).
/// The gate runs later than that operation (time order): the tableau of `C` becomes the tableau
/// of `G C`. The call matches every variant of [`Gate`] and calls the function of
/// [`crate::single`] or [`crate::two`].
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] when a qubit index is not less than `t.n()`, or when the two
/// qubits of `CX`, `CZ` or `SWAP` are equal. The tableau does not change.
///
/// # Examples
///
/// ```
/// use ricemath_pauli::{apply_gate, Gate, Letter, Phase, Tableau};
/// let mut bits = [0u64; 4];
/// let mut signs = [0u64; 1];
/// let mut t = Tableau::identity(1, &mut bits[..], &mut signs[..]).unwrap();
/// apply_gate(&mut t, Gate::H(0)).unwrap();
/// apply_gate(&mut t, Gate::S(0)).unwrap();
/// assert_eq!(t.row(0).unwrap().letter(0), Ok(Letter::Z));
/// assert_eq!(t.row(0).unwrap().phase(), Phase::ONE);
/// assert_eq!(t.row(1).unwrap().letter(0), Ok(Letter::Y));
/// assert_eq!(t.row(1).unwrap().phase(), Phase::ONE);
/// ```
///
/// # See also
///
/// - [`crate::apply_circuit`] applies a list in time order.
/// - [`crate::apply_h`] applies a Hadamard directly.
/// - [`crate::compose()`] combines two tableaux.
pub fn apply_gate<S: AsRef<[u64]> + AsMut<[u64]>>(
    t: &mut Tableau<S>,
    gate: Gate,
) -> Result<(), Error> {
    match gate {
        Gate::H(q) => apply_h(t, q),
        Gate::S(q) => apply_s(t, q),
        Gate::SDag(q) => apply_s_dag(t, q),
        Gate::X(q) => apply_x(t, q),
        Gate::Y(q) => apply_y(t, q),
        Gate::Z(q) => apply_z(t, q),
        Gate::Cx(control, target) => apply_cx(t, control, target),
        Gate::Cz(a, b) => apply_cz(t, a, b),
        Gate::Swap(a, b) => apply_swap(t, a, b),
    }
}

/// Applies a gate list in time order after the operation already stored in the tableau.
///
/// # Usage
///
/// Use this for a gate list; use [`crate::apply_gate`] for one gate or [`crate::compose()`]
/// when both operations are already tableaux. The tableau has `1..=16384` qubits;
/// indices are zero-based in `0..t.n()` and two-qubit gates need distinct indices.
/// The first gate of `gates` runs first, so the tableau of `C` becomes the tableau of
/// `g_last ... g_1 C`. An empty slice changes nothing. Every gate is checked with
/// [`Gate::check`]`(t.n())` before any gate is applied, and the error is that of the first bad
/// gate.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] (name `"gate"`) when any index is not less than `t.n()`, or
/// when the two qubits of a two-qubit gate are equal. The tableau does not change.
///
/// # Examples
///
/// ```
/// use ricemath_pauli::{apply_circuit, Gate, Letter, Phase, Tableau};
/// let mut bits = [0u64; 4];
/// let mut signs = [0u64; 1];
/// let mut t = Tableau::identity(1, &mut bits[..], &mut signs[..]).unwrap();
/// apply_circuit(&mut t, &[Gate::H(0), Gate::S(0)]).unwrap();
/// assert_eq!(t.row(0).unwrap().letter(0), Ok(Letter::Z));
/// assert_eq!(t.row(0).unwrap().phase(), Phase::ONE);
/// assert_eq!(t.row(1).unwrap().letter(0), Ok(Letter::Y));
/// assert_eq!(t.row(1).unwrap().phase(), Phase::ONE);
/// ```
///
/// # See also
///
/// - [`crate::apply_gate`] applies one gate.
/// - [`crate::compose()`] combines two tableaux.
/// - [`crate::synthesize`] produces a gate list from a tableau.
pub fn apply_circuit<S: AsRef<[u64]> + AsMut<[u64]>>(
    t: &mut Tableau<S>,
    gates: &[Gate],
) -> Result<(), Error> {
    let n = t.n();
    for &gate in gates {
        gate.check(n)?;
    }
    for &gate in gates {
        apply_gate(t, gate)?;
    }
    Ok(())
}
