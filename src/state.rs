//! Stabilizer states and the measurement of qubits (Aaronson and Gottesman, 2004).
//!
//! A [`State`] of `n` qubits is a [`Tableau`] read as a state: rows `0..n` are the destabilizers
//! (`X_j` at the start), rows `n..2n` are the stabilizers (`Z_j` at the start), each with a sign
//! bit. The state is `C |0...0>`; the gates of [`apply_gate`] and [`apply_circuit`] act on the
//! rows by conjugation, with the code of [`crate::circuit`]. Spec: `spec/state.yaml`.
//!
//! Signatures:
//!
//! ```text
//! pub fn zero_state<S: AsRef<[u64]> + AsMut<[u64]>>(n: usize, bits: S, signs: S) -> Result<State<S>, Error>
//! pub fn state_work_len(n: usize) -> Result<usize, Error>
//! pub fn apply_gate<S: AsRef<[u64]> + AsMut<[u64]>>(state: &mut State<S>, gate: Gate) -> Result<(), Error>
//! pub fn apply_circuit<S: AsRef<[u64]> + AsMut<[u64]>>(state: &mut State<S>, gates: &[Gate]) -> Result<(), Error>
//! pub fn measure_z<S: AsRef<[u64]> + AsMut<[u64]>>(state: &mut State<S>, qubit: usize, random_bit: bool, work: &mut [u64]) -> Result<Measurement, Error>
//! pub fn measure_pauli<S: AsRef<[u64]> + AsMut<[u64]>, P: AsRef<[u64]>>(state: &mut State<S>, pauli: &Pauli<P>, random_bit: bool, work: &mut [u64]) -> Result<Measurement, Error>
//! pub fn expectation<S: AsRef<[u64]>, P: AsRef<[u64]>>(state: &State<S>, pauli: &Pauli<P>, work: &mut [u64]) -> Result<i8, Error>
//! pub fn reset_z<S: AsRef<[u64]> + AsMut<[u64]>>(state: &mut State<S>, qubit: usize, random_bit: bool, work: &mut [u64]) -> Result<Measurement, Error>
//! pub fn stabilizer_canonical_form<S: AsRef<[u64]>>(state: &State<S>, rows: &mut [u64], signs: &mut [u64]) -> Result<(), Error>
//! pub fn canonical_rows_len(n: usize) -> Result<usize, Error>
//! pub fn states_equal<A: AsRef<[u64]>, B: AsRef<[u64]>>(a: &State<A>, b: &State<B>, work: &mut [u64]) -> Result<bool, Error>
//! ```
//!
//! Method, written from the equations of the row text. Write `P` for the measured Hermitian
//! Pauli string (`Z_q` for [`measure_z`]), `d_i` for row `i` and `s_i` for row `n + i`.
//!
//! - If some stabilizer `s_p` anticommutes with `P`, the outcome is random and equal to the
//!   caller's bit. Every other row that anticommutes with `P` (except `d_p`) is multiplied by
//!   `s_p`; then `d_p` becomes `s_p` and `s_p` becomes `(-1)^bit P`. The rows stay a symplectic
//!   basis: `P` anticommutes with the old `s_p`, which is now `d_p`.
//! - Else the outcome is fixed: `P = +-` the product of the `s_i` with `d_i` anticommuting with
//!   `P`. That product is built in the work memory, and its sign gives the outcome.
//!
//! Every product keeps its phase `i^k` exactly mod 4 (design point D4). The product of two
//! commuting Hermitian rows has `k` even, so the sign bit is `k / 2 mod 2`.
//!
//! Outcome convention: `outcome == false` is the eigenvalue `+1` (the bit 0), `true` is `-1`.
//! There is no floating point in this crate: the probabilities of an outcome are exact, 1, 1/2
//! or 0, and `random` says which. So there are no `_u`, `_propagate` or `_f32` versions: they
//! would have no value to carry. Memory: the caller gives `bits`, `signs` and `work`; nothing is
//! allocated.

use crate::circuit;
use crate::error::{Error, check_qubit, check_qubits, check_size};
use crate::gate::Gate;
use crate::pauli::{Pauli, mul_words_assign, symplectic_words, words};
use crate::tableau::Tableau;

/// A stabilizer state of `n` qubits: `n` destabilizer rows, then `n` stabilizer rows, with signs.
///
/// The rows are the storage of a [`Tableau`] (design point D5), so the state is the one that
/// the Clifford tableau `C` makes from `|0...0>`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct State<S> {
    t: Tableau<S>,
}

impl<S: AsRef<[u64]>> State<S> {
    /// Reads a tableau as a state.
    ///
    /// # Usage
    ///
    /// Use to run a measurement on a tableau that already holds a state. Rows `0..n` are the
    /// destabilizers and rows `n..2n` the stabilizers. No check beyond [`Tableau`] itself.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_pauli::{Tableau, state::State};
    /// let t = Tableau::new(1, [1u64, 0, 0, 1], [0u64]).unwrap();
    /// assert_eq!(State::from_tableau(t).n(), 1);
    /// ```
    ///
    /// # See also
    ///
    /// - [`crate::state::zero_state`] makes the state `|0...0>`.
    /// - [`State::tableau`] gives the tableau back.
    pub fn from_tableau(t: Tableau<S>) -> Self {
        Self { t }
    }

    /// The number of qubits.
    ///
    /// # Usage
    ///
    /// Gives `n`, 1 to [`MAX_QUBITS`](crate::MAX_QUBITS).
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_pauli::state::zero_state;
    /// let s = zero_state(2, [0u64; 8], [0u64]).unwrap();
    /// assert_eq!(s.n(), 2);
    /// ```
    ///
    /// # See also
    ///
    /// - [`State::tableau`] gives the rows.
    pub fn n(&self) -> usize {
        self.t.n()
    }

    /// The rows of the state as a tableau (destabilizers first).
    ///
    /// # Usage
    ///
    /// Read the rows with [`Tableau::row`]; row `n + j` is stabilizer `j`.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_pauli::state::zero_state;
    /// let s = zero_state(1, [0u64; 4], [0u64]).unwrap();
    /// assert_eq!(s.tableau().bits(), &[1, 0, 0, 1][..]);
    /// ```
    ///
    /// # See also
    ///
    /// - [`State::from_tableau`] is the inverse.
    pub fn tableau(&self) -> &Tableau<S> {
        &self.t
    }
}

/// The state `|0...0>`: destabilizers `X_i`, stabilizers `Z_i`, all signs plus.
///
/// # Usage
///
/// `n` is the number of qubits, 1 to [`MAX_QUBITS`](crate::MAX_QUBITS). `bits` and `signs` have
/// [`tableau_bits_len`](crate::tableau_bits_len) and
/// [`tableau_signs_len`](crate::tableau_signs_len) words; the old content is overwritten.
///
/// # Errors
///
/// [`Error::InvalidInput`] when `n` is out of range; [`Error::SizeMismatch`] for a storage
/// length.
///
/// # Examples
///
/// ```
/// use ricemath_pauli::state::zero_state;
/// let s = zero_state(1, [9u64; 4], [9u64]).unwrap();
/// assert_eq!(s.tableau().bits(), &[1, 0, 0, 1][..]); // +X destabilizer, +Z stabilizer
/// ```
///
/// # See also
///
/// - [`apply_circuit`] runs a gate list on the state.
/// - [`measure_z`] measures a qubit.
pub fn zero_state<S: AsRef<[u64]> + AsMut<[u64]>>(
    n: usize,
    bits: S,
    signs: S,
) -> Result<State<S>, Error> {
    Ok(State {
        t: Tableau::identity(n, bits, signs)?,
    })
}

/// The length of the work memory of the measurement functions: `2 words(n)` words.
///
/// # Usage
///
/// `n` is the number of qubits, 1 to [`MAX_QUBITS`](crate::MAX_QUBITS). Give a slice of at least
/// this length as `work`.
///
/// # Errors
///
/// [`Error::InvalidInput`] when `n` is out of range.
///
/// # Examples
///
/// ```
/// use ricemath_pauli::state::state_work_len;
/// assert_eq!(state_work_len(65), Ok(4));
/// ```
///
/// # See also
///
/// - [`measure_z`] uses this memory.
pub fn state_work_len(n: usize) -> Result<usize, Error> {
    check_qubits(n)?;
    Ok(2 * words(n))
}

/// The length in words of the stabilizer rows of [`stabilizer_canonical_form`]: `2 n words(n)`.
///
/// # Usage
///
/// `n` is the number of qubits, 1 to [`MAX_QUBITS`](crate::MAX_QUBITS). The sign slice needs
/// `words(n)` words (`n.div_ceil(64)`).
///
/// # Errors
///
/// [`Error::InvalidInput`] when `n` is out of range.
///
/// # Examples
///
/// ```
/// use ricemath_pauli::state::canonical_rows_len;
/// assert_eq!(canonical_rows_len(3), Ok(6));
/// ```
///
/// # See also
///
/// - [`stabilizer_canonical_form`] writes into this storage.
pub fn canonical_rows_len(n: usize) -> Result<usize, Error> {
    check_qubits(n)?;
    Ok(2 * n * words(n))
}

/// The result of a measurement.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Measurement {
    /// The outcome bit: `false` is the eigenvalue `+1`, `true` is `-1`.
    pub outcome: bool,
    /// True when the outcome was random (probability 1/2 each); false when it was fixed
    /// (probability 1).
    pub random: bool,
}

/// Applies one gate to the state (the rows are conjugated by the gate).
///
/// # Usage
///
/// Same rules as [`crate::apply_gate`]: indices in `0..n`, distinct for two-qubit gates.
///
/// # Errors
///
/// [`Error::InvalidInput`] (name `"gate"`) for a bad index; the state does not change.
///
/// # Examples
///
/// ```
/// use ricemath_pauli::{Gate, state::{apply_gate, zero_state}};
/// let mut s = zero_state(1, [0u64; 4], [0u64]).unwrap();
/// apply_gate(&mut s, Gate::H(0)).unwrap();
/// assert_eq!(s.tableau().bits(), &[0, 1, 1, 0][..]); // stabilizer +X
/// ```
///
/// # See also
///
/// - [`apply_circuit`] applies a list.
/// - [`crate::apply_gate`] is the code under it.
pub fn apply_gate<S: AsRef<[u64]> + AsMut<[u64]>>(
    state: &mut State<S>,
    gate: Gate,
) -> Result<(), Error> {
    circuit::apply_gate(&mut state.t, gate)
}

/// Applies a gate list in time order to the state.
///
/// # Usage
///
/// Same rules as [`crate::apply_circuit`]; all gates are checked before the first is applied.
///
/// # Errors
///
/// [`Error::InvalidInput`] (name `"gate"`) for a bad gate; the state does not change.
///
/// # Examples
///
/// ```
/// use ricemath_pauli::{Gate, state::{apply_circuit, zero_state}};
/// let mut s = zero_state(2, [0u64; 8], [0u64]).unwrap();
/// apply_circuit(&mut s, &[Gate::H(0), Gate::Cx(0, 1)]).unwrap(); // Bell state
/// ```
///
/// # See also
///
/// - [`apply_gate`] applies one gate.
/// - [`measure_z`] measures after the circuit.
pub fn apply_circuit<S: AsRef<[u64]> + AsMut<[u64]>>(
    state: &mut State<S>,
    gates: &[Gate],
) -> Result<(), Error> {
    circuit::apply_circuit(&mut state.t, gates)
}

/// The x and z words of row `r` of a tableau.
fn row_words<S: AsRef<[u64]>>(t: &Tableau<S>, r: usize) -> (&[u64], &[u64]) {
    let w = words(t.n());
    t.bits()
        .split_at(2 * w * r)
        .1
        .split_at(2 * w)
        .0
        .split_at(w)
}

/// Sets row `a` to row `a` times row `b` (`a != b`), with the exact phase; `work` holds a copy
/// of row `b`.
fn mul_row<S: AsRef<[u64]> + AsMut<[u64]>>(t: &mut Tableau<S>, a: usize, b: usize, work: &mut [u64]) {
    let w = words(t.n());
    let k = {
        let (bx, bz) = row_words(t, b);
        let (wx, wz) = work.split_at_mut(w);
        wx.copy_from_slice(bx);
        wz[..w].copy_from_slice(bz);
        2 * u32::from(t.sign(a)) + 2 * u32::from(t.sign(b))
    };
    let (wx, wz) = work.split_at(w);
    let (ax, az) = t.row_mut(a);
    let g = mul_words_assign(ax, az, wx, &wz[..w]);
    t.set_sign(a, (k + g) % 4 >= 2);
}

/// Checks the inputs shared by the Pauli functions; returns `(w, pauli sign)`.
fn check_pauli<P: AsRef<[u64]>>(n: usize, pauli: &Pauli<P>, work: &[u64]) -> Result<bool, Error> {
    check_size("pauli", n, pauli.n())?;
    if pauli.phase().exponent() % 2 != 0 {
        return Err(Error::InvalidInput {
            name: "pauli",
            reason: "the Pauli string must be Hermitian (phase +1 or -1)",
        });
    }
    let needed = 2 * words(n);
    if work.len() < needed {
        return Err(Error::BufferTooSmall {
            needed,
            found: work.len(),
        });
    }
    Ok(pauli.phase().exponent() == 2)
}

/// True when row `r` anticommutes with the Pauli string `(px, pz)`.
fn anticommutes<S: AsRef<[u64]>>(t: &Tableau<S>, r: usize, px: &[u64], pz: &[u64]) -> bool {
    let (rx, rz) = row_words(t, r);
    symplectic_words(rx, rz, px, pz) == 1
}

/// The fixed result of a Pauli string that commutes with every stabilizer: the sign bit of the
/// operator `P` as a product of stabilizers. `work` is the accumulator.
fn fixed_outcome<S: AsRef<[u64]>>(
    t: &Tableau<S>,
    px: &[u64],
    pz: &[u64],
    p_minus: bool,
    work: &mut [u64],
) -> bool {
    let n = t.n();
    let w = words(n);
    let (ax, az) = work.split_at_mut(w);
    let az = &mut az[..w];
    ax.fill(0);
    az.fill(0);
    let mut k: u32 = 0;
    for i in 0..n {
        if anticommutes(t, i, px, pz) {
            let (sx, sz) = row_words(t, n + i);
            k = k + 2 * u32::from(t.sign(n + i)) + mul_words_assign(ax, az, sx, sz);
        }
    }
    (k % 4 >= 2) != p_minus
}

/// Measures a Hermitian Pauli string, with the caller's bit as the random outcome.
fn measure_words<S: AsRef<[u64]> + AsMut<[u64]>>(
    t: &mut Tableau<S>,
    px: &[u64],
    pz: &[u64],
    p_minus: bool,
    random_bit: bool,
    work: &mut [u64],
) -> Measurement {
    let n = t.n();
    let pivot = (n..2 * n).find(|&r| anticommutes(t, r, px, pz));
    let Some(p) = pivot else {
        return Measurement {
            outcome: fixed_outcome(t, px, pz, p_minus, work),
            random: false,
        };
    };
    for r in 0..2 * n {
        if r != p && r != p - n && anticommutes(t, r, px, pz) {
            mul_row(t, r, p, work);
        }
    }
    let w = words(n);
    let (sx, sz) = row_words(t, p);
    let (sx, sz, s) = (sx.to_vec_in(work, 0), sz, t.sign(p));
    let _ = (sx, sz, s, w);
    unreachable_copy(t, p, px, pz, p_minus, random_bit, work)
}

/// Copies row `p` to its destabilizer and writes the measured Pauli string to row `p`.
fn unreachable_copy<S: AsRef<[u64]> + AsMut<[u64]>>(
    t: &mut Tableau<S>,
    p: usize,
    px: &[u64],
    pz: &[u64],
    p_minus: bool,
    random_bit: bool,
    work: &mut [u64],
) -> Measurement {
    let n = t.n();
    let w = words(n);
    {
        let (sx, sz) = row_words(t, p);
        let (wx, wz) = work.split_at_mut(w);
        wx.copy_from_slice(sx);
        wz[..w].copy_from_slice(sz);
    }
    let s = t.sign(p);
    let (wx, wz) = work.split_at(w);
    let (dx, dz) = t.row_mut(p - n);
    dx.copy_from_slice(wx);
    dz.copy_from_slice(&wz[..w]);
    t.set_sign(p - n, s);
    let (rx, rz) = t.row_mut(p);
    rx.copy_from_slice(px);
    rz.copy_from_slice(pz);
    t.set_sign(p, p_minus != random_bit);
    Measurement {
        outcome: random_bit,
        random: true,
    }
}
