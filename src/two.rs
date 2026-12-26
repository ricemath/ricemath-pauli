//! The two-qubit gates applied to a tableau: CX (CNOT), CZ, SWAP, CY, ISWAP, `ISWAP_DAG`.
//!
//! Row `TWO-QUBIT-GATES`; implemented with replay and property tests in `tests/two.rs`.
//!
//! Functions to write (keep each signature exactly):
//!
//! ```text
//! pub fn apply_cx<S: AsRef<[u64]> + AsMut<[u64]>>(t: &mut Tableau<S>, control: usize, target: usize) -> Result<(), Error>
//! pub fn apply_cz<S: AsRef<[u64]> + AsMut<[u64]>>(t: &mut Tableau<S>, a: usize, b: usize) -> Result<(), Error>
//! pub fn apply_swap<S: AsRef<[u64]> + AsMut<[u64]>>(t: &mut Tableau<S>, a: usize, b: usize) -> Result<(), Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/two_qubit_gates.yaml` | the three functions | `gates.tsv` rows `CX`, `CZ`, `SWAP` |
//!
//! Each function makes the tableau of `G C` from the tableau of `C` (design point D6): it
//! conjugates every row by the gate. First check with `crate::Gate::Cx(control, target).check(t.n())`
//! (and `Cz`, `Swap`): each index less than `n`, the two indices differ; on an error the tableau
//! does not change. Then for each row `r` in `0..2n`, with `xc, zc` the bits of the first qubit,
//! `xt, zt` the bits of the second qubit and `s` the sign bit of row `r`:
//!
//! ```text
//! CX(c, t): s ^= xc & zt & (xt ^ zc ^ 1);  xt ^= xc;  zc ^= zt
//! CZ(a, b): s ^= xa & xb & (za ^ zb);      za ^= xb;  zb ^= xa
//! SWAP:     exchange (xa, za) and (xb, zb); s does not change
//! ```
//!
//! These rules were checked against dense matrices for every row of `tests/fixtures/gates.tsv`
//! with at most 4 qubits (`tools/oracle/model.py`, `apply_gate`). Use `t.row_mut(r)`, `t.sign(r)`
//! and `t.set_sign(r, ..)` of `src/tableau.rs`. Cost: `2n` rows, O(1) each.
//!
//! # CY, ISWAP, `ISWAP_DAG`
//!
//! ```text
//! pub fn apply_cy<S: AsRef<[u64]> + AsMut<[u64]>>(t: &mut Tableau<S>, control: usize, target: usize) -> Result<(), Error>
//! pub fn apply_iswap<S: AsRef<[u64]> + AsMut<[u64]>>(t: &mut Tableau<S>, a: usize, b: usize) -> Result<(), Error>
//! pub fn apply_iswap_dag<S: AsRef<[u64]> + AsMut<[u64]>>(t: &mut Tableau<S>, a: usize, b: usize) -> Result<(), Error>
//! ```
//!
//! Spec `spec/two_more_gates.yaml`, data `tests/data/two_more.tsv`. The checks and the error
//! behaviour are those above (the check of `Gate::Cx`). The rules give the conjugation tables of
//! the generator `tools/oracle/gen_two_more.py`; all bits on the right are the old ones:
//!
//! ```text
//! CY(c, t):  s ^= xc & (xt ^ zt) & (xt ^ zc);  xt ^= xc;  zt ^= xc;  zc ^= xt ^ zt
//! ISWAP:     p = xa ^ xb;  s ^= p & ((xa & za) ^ (xb & zb));  za ^= p;  zb ^= p;
//!            then exchange (xa, za) and (xb, zb)
//! ISWAP_DAG: as ISWAP with s ^= p & ((xa & !za) ^ (xb & !zb))
//! ```

use crate::{Error, Gate, Tableau};

fn bit(words: &[u64], q: usize) -> u64 {
    u64::from(
        words
            .get(q / 64)
            .is_some_and(|word| (word >> (q % 64)) & 1 != 0),
    )
}

fn set_bit(words: &mut [u64], q: usize, value: u64) {
    let mask = 1u64 << (q % 64);
    if let Some(word) = words.get_mut(q / 64) {
        *word = (*word & !mask) | (value << (q % 64));
    }
}

/// Adds the controlled-NOT gate to a tableau: it flips the target qubit when the control qubit is
/// set.
///
/// Conjugates every row by CX: `X_c -> X_c X_t`, `Z_t -> Z_c Z_t`;
/// `Z_c` and `X_t` stay fixed. Makes the tableau of `G C` from that of `C`.
///
/// # Usage
///
/// Use it to append a controlled-X to the operation of `t`; for a controlled-Z use
/// [`apply_cz`], to exchange qubits [`apply_swap`].
/// `control` and `target` are qubit indices from 0, each below `t.n()`, and different.
/// Common mistake: passing the target first; the order matters.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] if either index is at least `t.n()` or they
/// are equal. The tableau is unchanged on error.
///
/// # Examples
///
/// ```
/// use ricemath_pauli::{Tableau, apply_cx};
/// let mut bits = [0u64; 8];
/// let mut signs = [0u64; 1];
/// let mut t = Tableau::identity(2, &mut bits[..], &mut signs[..]).unwrap();
/// apply_cx(&mut t, 0, 1).unwrap();
/// assert_eq!(t.row(0).unwrap().x(), &[3]);
/// ```
///
/// # How it fits
///
/// [`crate::apply_cz`] and [`crate::apply_swap`] are the other two-qubit gates.
/// [`crate::synthesize`] uses CX to clear rows. See the [controlled-NOT
/// gate](https://en.wikipedia.org/wiki/Controlled_NOT_gate).
///
/// # See also
///
/// - [`apply_cz`]: controlled-Z, symmetric in its two qubits.
/// - [`apply_cy`]: the controlled-Y gate.
/// - [`apply_gate`](crate::apply_gate): the same gate chosen by a [`Gate`] value.
///
/// # References
///
/// Kind: derived. Method: `docs/methods/two.md#apply_cx`.
/// - Aaronson, S., Gottesman, D. (2004), Improved simulation of stabilizer circuits; role: see-also; locator: missing; not read by the authors.
///
/// Source status: complete.
pub fn apply_cx<S: AsRef<[u64]> + AsMut<[u64]>>(
    t: &mut Tableau<S>,
    control: usize,
    target: usize,
) -> Result<(), Error> {
    Gate::Cx(control, target).check(t.n())?;
    for r in 0..2 * t.n() {
        let sign = t.sign(r);
        let (x, z) = t.row_mut(r);
        let (xc, zc) = (bit(x, control), bit(z, control));
        let (xt, zt) = (bit(x, target), bit(z, target));
        let flip = xc & zt & (xt ^ zc ^ 1);
        set_bit(x, target, xt ^ xc);
        set_bit(z, control, zc ^ zt);
        t.set_sign(r, sign ^ (flip != 0));
    }
    Ok(())
}

/// Adds the controlled-Z gate to a tableau. The order of the two qubits does not matter.
///
/// Conjugates every row by CZ: `X_a -> X_a Z_b`, `X_b -> Z_a X_b`;
/// the Z generators stay fixed. Makes the tableau of `G C` from that of `C`.
///
/// # Usage
///
/// Use it to append a controlled-Z; it is symmetric, so `(a, b)` and `(b, a)` agree. For a
/// controlled-X use [`apply_cx`]. `a` and `b` are qubit indices from 0,
/// each below `t.n()`, and different. Common mistake: passing the same qubit twice.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] if either index is at least `t.n()` or they
/// are equal. The tableau is unchanged on error.
///
/// # Examples
///
/// ```
/// use ricemath_pauli::{Tableau, apply_cz};
/// let mut bits = [0u64; 8];
/// let mut signs = [0u64; 1];
/// let mut t = Tableau::identity(2, &mut bits[..], &mut signs[..]).unwrap();
/// apply_cz(&mut t, 0, 1).unwrap();
/// assert_eq!(t.row(0).unwrap().z(), &[2]);
/// ```
///
/// # How it fits
///
/// [`crate::apply_cx`] is the controlled-NOT gate. [`crate::apply_gate`] applies either from a
/// [`crate::Gate`] value.
///
/// # See also
///
/// - [`apply_cx`]: controlled-X, where the order of qubits matters.
/// - [`apply_cy`]: the controlled-Y gate.
/// - [`apply_gate`](crate::apply_gate): the same gate chosen by a [`Gate`] value.
///
/// # References
///
/// Kind: derived. Method: `docs/methods/two.md#apply_cz`.
/// - Aaronson, S., Gottesman, D. (2004), Improved simulation of stabilizer circuits; role: see-also; locator: missing; not read by the authors.
///
/// Source status: complete.
pub fn apply_cz<S: AsRef<[u64]> + AsMut<[u64]>>(
    t: &mut Tableau<S>,
    a: usize,
    b: usize,
) -> Result<(), Error> {
    Gate::Cz(a, b).check(t.n())?;
    for r in 0..2 * t.n() {
        let sign = t.sign(r);
        let (x, z) = t.row_mut(r);
        let (xa, za) = (bit(x, a), bit(z, a));
        let (xb, zb) = (bit(x, b), bit(z, b));
        let flip = xa & xb & (za ^ zb);
        set_bit(z, a, za ^ xb);
        set_bit(z, b, zb ^ xa);
        t.set_sign(r, sign ^ (flip != 0));
    }
    Ok(())
}

/// Adds a swap of two qubits to a tableau.
///
/// Conjugates every row by SWAP, exchanging the X and Z bits of qubits `a`
/// and `b` with no sign change. Makes the tableau of `G C` from that of `C`.
///
/// # Usage
///
/// Use it to exchange two qubits in one pass instead of three [`apply_cx`]
/// calls; [`apply_iswap`] also adds phases. `a` and `b` are qubit indices from 0, each below
/// `t.n()`, and different. Common mistake: `a == b` is an error, not a no-op.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] if either index is at least `t.n()` or they
/// are equal. The tableau is unchanged on error.
///
/// # Examples
///
/// ```
/// use ricemath_pauli::{Tableau, apply_swap};
/// let mut bits = [0u64; 8];
/// let mut signs = [0u64; 1];
/// let mut t = Tableau::identity(2, &mut bits[..], &mut signs[..]).unwrap();
/// apply_swap(&mut t, 0, 1).unwrap();
/// assert_eq!(t.row(0).unwrap().x(), &[2]);
/// ```
///
/// # How it fits
///
/// [`crate::synthesize`] uses swap to move a letter into place. The two qubits must differ, as for
/// [`crate::apply_cx`].
///
/// # See also
///
/// - [`apply_iswap`]: exchanges the qubits with extra phases.
/// - [`apply_cx`]: three alternating calls make a SWAP.
/// - [`apply_gate`](crate::apply_gate): the same gate chosen by a [`Gate`] value.
///
/// # References
///
/// Kind: derived. Method: `docs/methods/two.md#apply_swap`.
/// - Aaronson, S., Gottesman, D. (2004), Improved simulation of stabilizer circuits; role: see-also; locator: missing; not read by the authors.
///
/// Source status: complete.
pub fn apply_swap<S: AsRef<[u64]> + AsMut<[u64]>>(
    t: &mut Tableau<S>,
    a: usize,
    b: usize,
) -> Result<(), Error> {
    Gate::Swap(a, b).check(t.n())?;
    for r in 0..2 * t.n() {
        let (x, z) = t.row_mut(r);
        let (xa, za) = (bit(x, a), bit(z, a));
        let (xb, zb) = (bit(x, b), bit(z, b));
        set_bit(x, a, xb);
        set_bit(x, b, xa);
        set_bit(z, a, zb);
        set_bit(z, b, za);
    }
    Ok(())
}

/// Conjugates every row by CY: `X_c -> X_c Y_t`, `X_t -> Z_c X_t`,
/// `Z_t -> Z_c Z_t`; `Z_c` stays fixed. Makes the tableau of `G C` from that of `C`.
///
/// # Usage
/// Apply controlled Y to two distinct qubits of an existing tableau.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] if either index is at least `t.n()` or they
/// are equal. The tableau is unchanged on error.
///
/// # Examples
///
/// ```
/// use ricemath_pauli::Tableau;
/// let mut bits = [0u64; 8];
/// let mut signs = [0u64; 1];
/// let mut t = Tableau::identity(2, &mut bits[..], &mut signs[..]).unwrap();
/// ricemath_pauli::two::apply_cy(&mut t, 0, 1).unwrap();
/// assert_eq!(t.row(0).unwrap().x(), &[3]);
/// assert_eq!(t.row(0).unwrap().z(), &[2]);
/// ```
///
/// # See also
/// [`apply_cx`], [`apply_cz`].
///
/// # References
///
/// Kind: derived. Method: `docs/methods/two.md#apply_cy`.
/// - Aaronson, S., Gottesman, D. (2004), Improved simulation of stabilizer circuits; role: see-also; locator: missing; not read by the authors.
///
/// Source status: complete.
pub fn apply_cy<S: AsRef<[u64]> + AsMut<[u64]>>(
    t: &mut Tableau<S>,
    control: usize,
    target: usize,
) -> Result<(), Error> {
    Gate::Cx(control, target).check(t.n())?;
    for r in 0..2 * t.n() {
        let sign = t.sign(r);
        let (x, z) = t.row_mut(r);
        let (xc, zc) = (bit(x, control), bit(z, control));
        let (xt, zt) = (bit(x, target), bit(z, target));
        let flip = xc & (xt ^ zt) & (xt ^ zc);
        set_bit(x, target, xt ^ xc);
        set_bit(z, target, zt ^ xc);
        set_bit(z, control, zc ^ xt ^ zt);
        t.set_sign(r, sign ^ (flip != 0));
    }
    Ok(())
}

/// ISWAP (`dag = 0`) or its adjoint (`dag = 1`).
fn iswap_rows<S: AsRef<[u64]> + AsMut<[u64]>>(
    t: &mut Tableau<S>,
    a: usize,
    b: usize,
    dag: u64,
) -> Result<(), Error> {
    Gate::Cx(a, b).check(t.n())?;
    for r in 0..2 * t.n() {
        let sign = t.sign(r);
        let (x, z) = t.row_mut(r);
        let (xa, za) = (bit(x, a), bit(z, a));
        let (xb, zb) = (bit(x, b), bit(z, b));
        let p = xa ^ xb;
        let flip = p & ((xa & (za ^ dag)) ^ (xb & (zb ^ dag)));
        set_bit(x, a, xb);
        set_bit(x, b, xa);
        set_bit(z, a, zb ^ p);
        set_bit(z, b, za ^ p);
        t.set_sign(r, sign ^ (flip != 0));
    }
    Ok(())
}

/// Conjugates every row by ISWAP: `X_a -> Z_a Y_b`, `X_b -> Y_a Z_b`,
/// `Z_a` and `Z_b` are exchanged. Makes the tableau of `G C` from that of `C`.
///
/// # Usage
/// Apply ISWAP to two distinct qubits of an existing tableau.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] if either index is at least `t.n()` or they
/// are equal. The tableau is unchanged on error.
///
/// # Examples
///
/// ```
/// use ricemath_pauli::Tableau;
/// let mut bits = [0u64; 8];
/// let mut signs = [0u64; 1];
/// let mut t = Tableau::identity(2, &mut bits[..], &mut signs[..]).unwrap();
/// ricemath_pauli::two::apply_iswap(&mut t, 0, 1).unwrap();
/// assert_eq!(t.row(0).unwrap().x(), &[2]);
/// assert_eq!(t.row(0).unwrap().z(), &[3]);
/// ```
///
/// # See also
/// [`apply_iswap_dag`], [`apply_swap`].
///
/// # References
///
/// Kind: derived. Method: `docs/methods/two.md#apply_iswap`.
/// - Aaronson, S., Gottesman, D. (2004), Improved simulation of stabilizer circuits; role: see-also; locator: missing; not read by the authors.
///
/// Source status: complete.
pub fn apply_iswap<S: AsRef<[u64]> + AsMut<[u64]>>(
    t: &mut Tableau<S>,
    a: usize,
    b: usize,
) -> Result<(), Error> {
    iswap_rows(t, a, b, 0)
}

/// Conjugates every row by the adjoint of ISWAP: the inverse of [`apply_iswap`].
/// Makes the tableau of `G C` from that of `C`.
///
/// # Usage
/// Undo ISWAP on two distinct qubits of an existing tableau.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] if either index is at least `t.n()` or they
/// are equal. The tableau is unchanged on error.
///
/// # Examples
///
/// ```
/// use ricemath_pauli::Tableau;
/// let mut bits = [0u64; 8];
/// let mut signs = [0u64; 1];
/// let mut t = Tableau::identity(2, &mut bits[..], &mut signs[..]).unwrap();
/// ricemath_pauli::two::apply_iswap(&mut t, 0, 1).unwrap();
/// ricemath_pauli::two::apply_iswap_dag(&mut t, 0, 1).unwrap();
/// assert_eq!(t.row(0).unwrap().x(), &[1]);
/// ```
///
/// # See also
/// [`apply_iswap`], [`apply_swap`].
///
/// # References
///
/// Kind: derived. Method: `docs/methods/two.md#apply_iswap_dag`.
/// - Aaronson, S., Gottesman, D. (2004), Improved simulation of stabilizer circuits; role: see-also; locator: missing; not read by the authors.
///
/// Source status: complete.
pub fn apply_iswap_dag<S: AsRef<[u64]> + AsMut<[u64]>>(
    t: &mut Tableau<S>,
    a: usize,
    b: usize,
) -> Result<(), Error> {
    iswap_rows(t, a, b, 1)
}
/// Conjugates each row by `SQRT_XX`: `U = ((1+i) I + (1-i) XX) / 2`.
/// # Usage
/// Append this gate on distinct qubits `a` and `b`; their order does not matter.
/// # Errors
/// Returns [`Error::InvalidInput`] for equal or out-of-range indices, leaving `t` unchanged.
/// # Examples
/// ```
/// use ricemath_pauli::{Tableau, two::apply_sqrt_xx};
/// let (mut bits, mut signs) = ([0; 8], [0; 1]);
/// let mut t = Tableau::identity(2, &mut bits[..], &mut signs[..]).unwrap();
/// apply_sqrt_xx(&mut t, 0, 1).unwrap();
/// assert_eq!(t.row(2).unwrap().x(), &[3]);
/// ```
/// # See also
/// [`apply_sqrt_xx_dag`]: the inverse operation.
///
/// # References
///
/// Kind: derived. Method: `docs/methods/two.md#apply_sqrt_xx`.
/// - Aaronson, S., Gottesman, D. (2004), Improved simulation of stabilizer circuits; role: see-also; locator: missing; not read by the authors.
///
/// Source status: complete.
pub fn apply_sqrt_xx<S: AsRef<[u64]> + AsMut<[u64]>>(
    t: &mut Tableau<S>,
    a: usize,
    b: usize,
) -> Result<(), Error> {
    let (px, pz, dag) = (1, 0, 0);
    Gate::Cx(a, b).check(t.n())?;
    for r in 0..2 * t.n() {
        let sign = t.sign(r);
        let (x, z) = t.row_mut(r);
        let (xa, za, xb, zb) = (bit(x, a), bit(z, a), bit(x, b), bit(z, b));
        if ((xa ^ xb) & pz) ^ ((za ^ zb) & px) == 0 {
            continue;
        }
        let (na, ma, nb, mb) = (xa ^ px, za ^ pz, xb ^ px, zb ^ pz);
        // Product phase: i^(1 + 2 dag) R A, using Y = i X Z at each qubit.
        let phase =
            9 + 2 * dag + xa * za + xb * zb + 2 * px * pz + 2 * px * (za + zb) - na * ma - nb * mb;
        set_bit(x, a, na);
        set_bit(z, a, ma);
        set_bit(x, b, nb);
        set_bit(z, b, mb);
        t.set_sign(r, sign ^ (phase & 2 != 0));
    }
    Ok(())
}
/// Conjugates each row by the adjoint of `SQRT_XX`: `U = ((1+i) I + (1-i) XX) / 2`.
/// # Usage
/// Append this gate on distinct qubits `a` and `b`; their order does not matter.
/// # Errors
/// Returns [`Error::InvalidInput`] for equal or out-of-range indices, leaving `t` unchanged.
/// # Examples
/// ```
/// use ricemath_pauli::{Tableau, two::apply_sqrt_xx_dag};
/// let (mut bits, mut signs) = ([0; 8], [0; 1]);
/// let mut t = Tableau::identity(2, &mut bits[..], &mut signs[..]).unwrap();
/// apply_sqrt_xx_dag(&mut t, 0, 1).unwrap();
/// assert!(apply_sqrt_xx_dag(&mut t, 0, 0).is_err());
/// ```
/// # See also
/// [`apply_sqrt_xx`]: the inverse operation.
///
/// # References
///
/// Kind: derived. Method: `docs/methods/two.md#apply_sqrt_xx_dag`.
/// - Aaronson, S., Gottesman, D. (2004), Improved simulation of stabilizer circuits; role: see-also; locator: missing; not read by the authors.
///
/// Source status: complete.
pub fn apply_sqrt_xx_dag<S: AsRef<[u64]> + AsMut<[u64]>>(
    t: &mut Tableau<S>,
    a: usize,
    b: usize,
) -> Result<(), Error> {
    apply_sqrt_xx(t, a, b)?;
    crate::single::apply_x(t, a)?;
    crate::single::apply_x(t, b)
}
/// Conjugates each row by `SQRT_YY`: `U = ((1+i) I + (1-i) YY) / 2`.
/// # Usage
/// Append this gate on distinct qubits `a` and `b`; their order does not matter.
/// # Errors
/// Returns [`Error::InvalidInput`] for equal or out-of-range indices, leaving `t` unchanged.
/// # Examples
/// ```
/// use ricemath_pauli::{Tableau, two::apply_sqrt_yy};
/// let (mut bits, mut signs) = ([0; 8], [0; 1]);
/// let mut t = Tableau::identity(2, &mut bits[..], &mut signs[..]).unwrap();
/// apply_sqrt_yy(&mut t, 0, 1).unwrap();
/// assert!(apply_sqrt_yy(&mut t, 0, 0).is_err());
/// ```
/// # See also
/// [`apply_sqrt_yy_dag`]: the inverse operation.
///
/// # References
///
/// Kind: derived. Method: `docs/methods/two.md#apply_sqrt_yy`.
/// - Aaronson, S., Gottesman, D. (2004), Improved simulation of stabilizer circuits; role: see-also; locator: missing; not read by the authors.
///
/// Source status: complete.
pub fn apply_sqrt_yy<S: AsRef<[u64]> + AsMut<[u64]>>(
    t: &mut Tableau<S>,
    a: usize,
    b: usize,
) -> Result<(), Error> {
    Gate::Cx(a, b).check(t.n())?;
    // S X S^dagger = Y on each qubit, so conjugate SQRT_XX by S on both.
    crate::single::apply_s_dag(t, a)?;
    crate::single::apply_s_dag(t, b)?;
    apply_sqrt_xx(t, a, b)?;
    crate::single::apply_s(t, a)?;
    crate::single::apply_s(t, b)
}
/// Conjugates each row by the adjoint of `SQRT_YY`: `U = ((1+i) I + (1-i) YY) / 2`.
/// # Usage
/// Append this gate on distinct qubits `a` and `b`; their order does not matter.
/// # Errors
/// Returns [`Error::InvalidInput`] for equal or out-of-range indices, leaving `t` unchanged.
/// # Examples
/// ```
/// use ricemath_pauli::{Tableau, two::apply_sqrt_yy_dag};
/// let (mut bits, mut signs) = ([0; 8], [0; 1]);
/// let mut t = Tableau::identity(2, &mut bits[..], &mut signs[..]).unwrap();
/// apply_sqrt_yy_dag(&mut t, 0, 1).unwrap();
/// assert!(apply_sqrt_yy_dag(&mut t, 0, 0).is_err());
/// ```
/// # See also
/// [`apply_sqrt_yy`]: the inverse operation.
///
/// # References
///
/// Kind: derived. Method: `docs/methods/two.md#apply_sqrt_yy_dag`.
/// - Aaronson, S., Gottesman, D. (2004), Improved simulation of stabilizer circuits; role: see-also; locator: missing; not read by the authors.
///
/// Source status: complete.
pub fn apply_sqrt_yy_dag<S: AsRef<[u64]> + AsMut<[u64]>>(
    t: &mut Tableau<S>,
    a: usize,
    b: usize,
) -> Result<(), Error> {
    apply_sqrt_yy(t, a, b)?;
    crate::single::apply_y(t, a)?;
    crate::single::apply_y(t, b)
}
/// Conjugates each row by `SQRT_ZZ`: `U = ((1+i) I + (1-i) ZZ) / 2`.
/// # Usage
/// Append this gate on distinct qubits `a` and `b`; their order does not matter.
/// # Errors
/// Returns [`Error::InvalidInput`] for equal or out-of-range indices, leaving `t` unchanged.
/// # Examples
/// ```
/// use ricemath_pauli::{Tableau, two::apply_sqrt_zz};
/// let (mut bits, mut signs) = ([0; 8], [0; 1]);
/// let mut t = Tableau::identity(2, &mut bits[..], &mut signs[..]).unwrap();
/// apply_sqrt_zz(&mut t, 0, 1).unwrap();
/// assert!(apply_sqrt_zz(&mut t, 0, 0).is_err());
/// ```
/// # See also
/// [`apply_sqrt_zz_dag`]: the inverse operation.
///
/// # References
///
/// Kind: derived. Method: `docs/methods/two.md#apply_sqrt_zz`.
/// - Aaronson, S., Gottesman, D. (2004), Improved simulation of stabilizer circuits; role: see-also; locator: missing; not read by the authors.
///
/// Source status: complete.
pub fn apply_sqrt_zz<S: AsRef<[u64]> + AsMut<[u64]>>(
    t: &mut Tableau<S>,
    a: usize,
    b: usize,
) -> Result<(), Error> {
    Gate::Cx(a, b).check(t.n())?;
    // H X H = Z on each qubit.
    crate::single::apply_h(t, a)?;
    crate::single::apply_h(t, b)?;
    apply_sqrt_xx(t, a, b)?;
    crate::single::apply_h(t, a)?;
    crate::single::apply_h(t, b)
}
/// Conjugates each row by the adjoint of `SQRT_ZZ`: `U = ((1+i) I + (1-i) ZZ) / 2`.
/// # Usage
/// Append this gate on distinct qubits `a` and `b`; their order does not matter.
/// # Errors
/// Returns [`Error::InvalidInput`] for equal or out-of-range indices, leaving `t` unchanged.
/// # Examples
/// ```
/// use ricemath_pauli::{Tableau, two::apply_sqrt_zz_dag};
/// let (mut bits, mut signs) = ([0; 8], [0; 1]);
/// let mut t = Tableau::identity(2, &mut bits[..], &mut signs[..]).unwrap();
/// apply_sqrt_zz_dag(&mut t, 0, 1).unwrap();
/// assert!(apply_sqrt_zz_dag(&mut t, 0, 0).is_err());
/// ```
/// # See also
/// [`apply_sqrt_zz`]: the inverse operation.
///
/// # References
///
/// Kind: derived. Method: `docs/methods/two.md#apply_sqrt_zz_dag`.
/// - Aaronson, S., Gottesman, D. (2004), Improved simulation of stabilizer circuits; role: see-also; locator: missing; not read by the authors.
///
/// Source status: complete.
pub fn apply_sqrt_zz_dag<S: AsRef<[u64]> + AsMut<[u64]>>(
    t: &mut Tableau<S>,
    a: usize,
    b: usize,
) -> Result<(), Error> {
    apply_sqrt_zz(t, a, b)?;
    crate::single::apply_z(t, a)?;
    crate::single::apply_z(t, b)
}
