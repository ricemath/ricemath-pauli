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

/// Writes the inverse circuit in time order to an output slice of exactly `gates.len()`.
/// All gates are checked before the output size; neither error changes storage.
/// # Usage
/// Provide output storage with one slot per input gate.
///
/// # Errors
/// Returns the first [`Gate::check`] error, or [`Error::SizeMismatch`] with name `"out"`.
/// # Examples
/// ```
/// use ricemath_pauli::{circuit::invert_circuit, Gate};
/// let mut out = [Gate::H(0); 2];
/// invert_circuit(1, &[Gate::H(0), Gate::S(0)], &mut out).unwrap();
/// assert_eq!(out, [Gate::SDag(0), Gate::H(0)]);
/// ```
///
/// # See also
/// [`apply_circuit`], [`Gate::inverse`].
pub fn invert_circuit(n: usize, gates: &[Gate], out: &mut [Gate]) -> Result<(), Error> {
    gates.iter().try_for_each(|gate| gate.check(n))?;
    crate::error::check_size("out", gates.len(), out.len())?;
    for (slot, gate) in out.iter_mut().zip(gates.iter().rev()) {
        *slot = gate.inverse();
    }
    Ok(())
}
fn qubits(gate: Gate) -> (usize, usize) {
    match gate {
        Gate::H(q) | Gate::S(q) | Gate::SDag(q) | Gate::X(q) | Gate::Y(q) | Gate::Z(q) => (q, q),
        Gate::Cx(a, b) | Gate::Cz(a, b) | Gate::Swap(a, b) => (a, b),
    }
}
/// Cancels inverse pairs across disjoint gates and returns the retained prefix length.
/// For each input gate, find the last retained gate sharing a qubit. Remove that gate if
/// it is the inverse; otherwise append the input gate. CZ and SWAP accept either qubit order.
/// Retained gates keep their order; the suffix is unspecified. Constant storage, quadratic time.
/// # Usage
/// Apply only the returned prefix of the updated gate slice.
///
/// # Errors
/// Returns the first [`Gate::check`] error without changing any element.
/// # Examples
/// ```
/// use ricemath_pauli::{circuit::cancel_inverse_pairs, Gate};
/// let mut gates = [Gate::H(0), Gate::S(1), Gate::H(0)];
/// assert_eq!(cancel_inverse_pairs(2, &mut gates), Ok(1));
/// assert_eq!(gates[0], Gate::S(1));
/// ```
///
/// # See also
/// [`apply_circuit`], [`invert_circuit`].
pub fn cancel_inverse_pairs(n: usize, gates: &mut [Gate]) -> Result<usize, Error> {
    gates.iter().try_for_each(|gate| gate.check(n))?;
    let mut kept = 0;
    for input in 0..gates.len() {
        let Some(&gate) = gates.get(input) else { break };
        let (a, b) = qubits(gate);
        let last = gates.iter().take(kept).rposition(|&h| {
            let (c, d) = qubits(h);
            a == c || a == d || b == c || b == d
        });
        let inverse = last.and_then(|i| gates.get(i)).is_some_and(|&h| {
            h == gate.inverse()
                || matches!((gate, h), (Gate::Cz(a, b), Gate::Cz(c, d))
                    | (Gate::Swap(a, b), Gate::Swap(c, d)) if a == d && b == c)
        });
        if let Some(index) = last.filter(|_| inverse) {
            gates.copy_within(index + 1..kept, index);
            kept -= 1;
        } else {
            if let Some(slot) = gates.get_mut(kept) {
                *slot = gate;
            }
            kept += 1;
        }
    }
    Ok(kept)
}

/// Conjugates a Pauli by a gate list in time order: `C p C^dagger`.
///
/// # Usage
/// Updates one Pauli in O(gates) time without a tableau or scratch storage.
/// An empty list preserves the Pauli, including its phase.
/// # Errors
/// Returns [`Error::InvalidInput`] for an invalid gate. Every gate is checked
/// against `p.n()` before any mutation, so an error preserves all storage.
/// # Examples
/// ```
/// use ricemath_pauli::{Gate, Pauli};
/// use ricemath_pauli::circuit::propagate_pauli;
/// let mut p = Pauli::identity(1, [1u64], [1u64]).unwrap();
/// propagate_pauli(&[Gate::H(0)], &mut p).unwrap();
/// assert_eq!(p.x(), &[0]);
/// ```
/// # See also
/// [`propagate_pauli_back`], [`crate::conjugate()`].
pub fn propagate_pauli<S: AsRef<[u64]> + AsMut<[u64]>>(
    gates: &[Gate],
    p: &mut crate::Pauli<S>,
) -> Result<(), Error> {
    for &gate in gates {
        gate.check(p.n())?;
    }
    for &gate in gates {
        propagate_one(gate, p);
    }
    Ok(())
}

/// Conjugates a Pauli by the inverse circuit: `C^dagger p C`.
///
/// # Usage
/// Applies inverse gates in reverse order in O(gates) time on caller storage.
/// # Errors
/// Returns [`Error::InvalidInput`] for an invalid gate; the entire list is
/// checked before mutation, preserving the Pauli on error.
/// # Examples
/// ```
/// use ricemath_pauli::{Gate, Pauli};
/// use ricemath_pauli::circuit::{propagate_pauli, propagate_pauli_back};
/// let mut p = Pauli::identity(1, [0u64], [0u64]).unwrap();
/// propagate_pauli(&[Gate::S(0)], &mut p).unwrap();
/// propagate_pauli_back(&[Gate::S(0)], &mut p).unwrap();
/// assert_eq!(p.z(), &[0]);
/// ```
/// # See also
/// [`propagate_pauli`], [`invert_circuit`].
pub fn propagate_pauli_back<S: AsRef<[u64]> + AsMut<[u64]>>(
    gates: &[Gate],
    p: &mut crate::Pauli<S>,
) -> Result<(), Error> {
    for &gate in gates {
        gate.check(p.n())?;
    }
    for &gate in gates.iter().rev() {
        propagate_one(gate.inverse(), p);
    }
    Ok(())
}

/// Applies D6 to one Pauli; the caller has validated the gate.
fn propagate_one<S: AsRef<[u64]> + AsMut<[u64]>>(gate: Gate, p: &mut crate::Pauli<S>) {
    fn bit(w: &[u64], q: usize) -> bool {
        w[q / 64] & (1 << (q % 64)) != 0
    }
    fn set(w: &mut [u64], q: usize, value: bool) {
        let mask = 1 << (q % 64);
        w[q / 64] = (w[q / 64] & !mask) | (u64::from(value) * mask);
    }
    let (x, z) = p.words_mut();
    let flip = match gate {
        Gate::H(q) | Gate::S(q) | Gate::SDag(q) | Gate::X(q) | Gate::Y(q) | Gate::Z(q) => {
            let (a, b) = (bit(x, q), bit(z, q));
            let (xx, zz, flip) = match gate {
                Gate::H(_) => (b, a, a & b),
                Gate::S(_) => (a, b ^ a, a & b),
                Gate::SDag(_) => (a, b ^ a, a & !b),
                Gate::X(_) => (a, b, b),
                Gate::Y(_) => (a, b, a ^ b),
                _ => (a, b, a),
            };
            set(x, q, xx);
            set(z, q, zz);
            flip
        }
        Gate::Cx(a, b) | Gate::Cz(a, b) | Gate::Swap(a, b) => {
            let (xa, za, xb, zb) = (bit(x, a), bit(z, a), bit(x, b), bit(z, b));
            match gate {
                Gate::Cx(_, _) => {
                    set(x, b, xb ^ xa);
                    set(z, a, za ^ zb);
                    xa & zb & !(xb ^ za)
                }
                Gate::Cz(_, _) => {
                    set(z, a, za ^ xb);
                    set(z, b, zb ^ xa);
                    xa & xb & (za ^ zb)
                }
                _ => {
                    set(x, a, xb);
                    set(z, a, zb);
                    set(x, b, xa);
                    set(z, b, za);
                    false
                }
            }
        }
    };
    if flip {
        p.set_phase(p.phase().add(2));
    }
}
