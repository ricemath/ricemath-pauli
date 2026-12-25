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
/// # How it fits
///
/// [`crate::apply_circuit`] applies a whole list. [`invert_circuit`] and [`cancel_inverse_pairs`]
/// work on lists of the same [`Gate`] values.
///
/// # See also
///
/// - [`crate::apply_circuit`] applies a list in time order.
/// - [`crate::apply_h`] applies a Hadamard directly.
/// - [`crate::compose()`] combines two tableaux.
///
/// # References
///
/// Kind: definition. Method: `docs/methods/circuit.md#circuitapply_gate`.
/// Source status: complete.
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
/// # How it fits
///
/// It calls [`crate::apply_gate`] for each gate. [`crate::synthesize`] goes the other way, from a
/// tableau back to a list of gates. A list is a [quantum
/// circuit](https://en.wikipedia.org/wiki/Quantum_circuit).
///
/// # See also
///
/// - [`crate::apply_gate`] applies one gate.
/// - [`crate::compose()`] combines two tableaux.
/// - [`crate::synthesize`] produces a gate list from a tableau.
///
/// # References
///
/// Kind: definition. Method: `docs/methods/circuit.md#circuitapply_circuit`.
/// Source status: complete.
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

/// Gives the circuit that undoes a list of gates.
///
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
/// # How it fits
///
/// Apply the list and its inverse with [`apply_circuit`] to get the identity.
/// [`cancel_inverse_pairs`] removes adjacent gates that undo each other.
///
/// # See also
/// [`apply_circuit`], [`Gate::inverse`].
///
/// # References
///
/// Kind: derived. Method: `docs/methods/circuit.md#invert_circuit`.
/// - Aaronson, S., Gottesman, D. (2004), Improved simulation of stabilizer circuits; role: see-also; locator: missing; not read by the authors.
///
/// Source status: complete.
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
/// Removes gates that undo each other from a list of gates.
///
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
/// # How it fits
///
/// Run it on a list from [`invert_circuit`] or [`crate::synthesize`] before [`apply_circuit`].
///
/// # See also
/// [`apply_circuit`], [`invert_circuit`].
///
/// # References
///
/// Kind: derived. Method: `docs/methods/circuit.md#cancel_inverse_pairs`.
/// Source status: complete.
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

/// Follows a Pauli string forward through a circuit, without a tableau.
///
/// Conjugates one Pauli as `C p C^dagger`, without a tableau.
/// # Usage
/// Gates run in time order in O(gates) time, without allocation; an empty list preserves p.
/// # Errors
/// Returns [`Error::InvalidInput`] for an invalid gate. All checks precede mutation.
/// # Examples
/// ```
/// use ricemath_pauli::{Gate, Pauli, Phase, circuit::propagate_pauli};
/// let mut p = Pauli::new(1, Phase::ONE, [1], [0]).unwrap();
/// propagate_pauli(&[Gate::H(0)], &mut p).unwrap();
/// assert_eq!(p.z(), &[1]);
/// ```
///
/// # How it fits
///
/// [`crate::conjugate`] gives the same answer from a tableau, which is faster for many strings.
/// [`propagate_pauli_back`] goes the other way.
///
/// # See also
/// [`propagate_pauli_back`], [`crate::conjugate()`].
///
/// # References
///
/// Kind: derived. Method: `docs/methods/circuit.md#propagate_pauli`.
/// - Aaronson, S., Gottesman, D. (2004), Improved simulation of stabilizer circuits; role: see-also; locator: missing; not read by the authors.
///
/// Source status: complete.
pub fn propagate_pauli<S: AsRef<[u64]> + AsMut<[u64]>>(
    gates: &[Gate],
    p: &mut crate::Pauli<S>,
) -> Result<(), Error> {
    for &gate in gates {
        gate.check(p.n())?;
    }
    for &gate in gates {
        propagate_one(gate, p)?;
    }
    Ok(())
}
/// Follows a Pauli string backward through a circuit, without a tableau.
///
/// Conjugates one Pauli as `C^dagger p C`, without a tableau.
/// # Usage
/// Applies inverse gates in reverse order in O(gates) time, without allocation.
/// # Errors
/// Returns [`Error::InvalidInput`] for an invalid gate; errors leave p unchanged.
/// # Examples
/// ```
/// use ricemath_pauli::{Gate, Pauli, Phase, circuit::{propagate_pauli, propagate_pauli_back}};
/// let mut p = Pauli::new(1, Phase::ONE, [1], [0]).unwrap();
/// propagate_pauli(&[Gate::H(0)], &mut p).unwrap();
/// propagate_pauli_back(&[Gate::H(0)], &mut p).unwrap();
/// assert_eq!(p.x(), &[1]);
/// ```
///
/// # How it fits
///
/// [`crate::inverse::conjugate_inverse`] does the same from a tableau. [`invert_circuit`] builds
/// the reversed gate list.
///
/// # See also
/// [`propagate_pauli`], [`invert_circuit`].
///
/// # References
///
/// Kind: derived. Method: `docs/methods/circuit.md#propagate_pauli_back`.
/// - Aaronson, S., Gottesman, D. (2004), Improved simulation of stabilizer circuits; role: see-also; locator: missing; not read by the authors.
///
/// Source status: complete.
pub fn propagate_pauli_back<S: AsRef<[u64]> + AsMut<[u64]>>(
    gates: &[Gate],
    p: &mut crate::Pauli<S>,
) -> Result<(), Error> {
    for &gate in gates {
        gate.check(p.n())?;
    }
    for &gate in gates.iter().rev() {
        propagate_one(gate.inverse(), p)?;
    }
    Ok(())
}
fn propagate_one<S: AsRef<[u64]> + AsMut<[u64]>>(
    gate: Gate,
    p: &mut crate::Pauli<S>,
) -> Result<(), Error> {
    let (a, b) = match gate {
        Gate::H(q) | Gate::S(q) | Gate::SDag(q) | Gate::X(q) | Gate::Y(q) | Gate::Z(q) => (q, q),
        Gate::Cx(a, b) | Gate::Cz(a, b) | Gate::Swap(a, b) => (a, b),
    };
    let (xa, za) = p.letter(a)?.bits();
    let (xb, zb) = p.letter(b)?.bits();
    let (u, v, w, t, flip) = match gate {
        Gate::H(_) => (za, xa, za, xa, xa & za),
        Gate::S(_) => (xa, za ^ xa, xa, za ^ xa, xa & za),
        Gate::SDag(_) => (xa, za ^ xa, xa, za ^ xa, xa && !za),
        Gate::X(_) => (xa, za, xa, za, za),
        Gate::Y(_) => (xa, za, xa, za, xa ^ za),
        Gate::Z(_) => (xa, za, xa, za, xa),
        Gate::Cx(_, _) => (xa, za ^ zb, xb ^ xa, zb, xa && zb && !(xb ^ za)),
        Gate::Cz(_, _) => (xa, za ^ xb, xb, zb ^ xa, xa && xb && (za ^ zb)),
        Gate::Swap(_, _) => (xb, zb, xa, za, false),
    };
    p.set_letter(a, crate::Letter::from_bits(u, v))?;
    p.set_letter(b, crate::Letter::from_bits(w, t))?;
    p.set_phase(p.phase().add(2 * u32::from(flip)));
    Ok(())
}
