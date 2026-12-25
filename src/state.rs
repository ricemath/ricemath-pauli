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
    /// let t = Tableau::new(1, &[1u64, 0, 0, 1][..], &[0u64][..]).unwrap();
    /// assert_eq!(State::from_tableau(t).n(), 1);
    /// ```
    ///
    /// # See also
    ///
    /// - [`crate::state::zero_state`] makes the state `|0...0>`.
    /// - [`State::tableau`] gives the tableau back.
    ///
    /// # References
    ///
    /// Kind: definition. Method: `docs/methods/state.md#state-accessors`.
    /// Source status: complete.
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
    /// let (s_bits, s_signs) = (&mut [0u64; 8], &mut [0u64; 1]);
    /// let s = zero_state(2, &mut s_bits[..], &mut s_signs[..]).unwrap();
    /// assert_eq!(s.n(), 2);
    /// ```
    ///
    /// # See also
    ///
    /// - [`State::tableau`] gives the rows.
    ///
    /// # References
    ///
    /// Kind: definition. Method: `docs/methods/state.md#state-accessors`.
    /// Source status: complete.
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
    /// let (s_bits, s_signs) = (&mut [0u64; 4], &mut [0u64; 1]);
    /// let s = zero_state(1, &mut s_bits[..], &mut s_signs[..]).unwrap();
    /// assert_eq!(s.tableau().bits(), &[1, 0, 0, 1][..]);
    /// ```
    ///
    /// # See also
    ///
    /// - [`State::from_tableau`] is the inverse.
    ///
    /// # References
    ///
    /// Kind: definition. Method: `docs/methods/state.md#state-accessors`.
    /// Source status: complete.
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
/// let (bits, signs) = (&mut [9u64; 4], &mut [9u64; 1]);
/// let s = zero_state(1, &mut bits[..], &mut signs[..]).unwrap();
/// assert_eq!(s.tableau().bits(), &[1, 0, 0, 1][..]); // +X destabilizer, +Z stabilizer
/// ```
///
/// # See also
///
/// - [`apply_circuit`] runs a gate list on the state.
/// - [`measure_z`] measures a qubit.
///
/// # References
///
/// Kind: definition. Method: `docs/methods/state.md#zero_state`.
/// Source status: complete.
pub fn zero_state<S: AsRef<[u64]> + AsMut<[u64]>>(
    n: usize,
    bits: S,
    signs: S,
) -> Result<State<S>, Error> {
    Ok(State {
        t: Tableau::identity(n, bits, signs)?,
    })
}

/// The length of the work memory of the measurement functions: `4 words(n)` words.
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
/// assert_eq!(state_work_len(65), Ok(8));
/// ```
///
/// # See also
///
/// - [`measure_z`] uses this memory.
///
/// # References
///
/// Kind: definition. Method: `docs/methods/state.md#state_work_len`.
/// Source status: complete.
pub fn state_work_len(n: usize) -> Result<usize, Error> {
    check_qubits(n)?;
    Ok(4 * words(n))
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
///
/// # References
///
/// Kind: definition. Method: `docs/methods/state.md#canonical_rows_len`.
/// Source status: complete.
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
/// let (s_bits, s_signs) = (&mut [0u64; 4], &mut [0u64; 1]);
/// let mut s = zero_state(1, &mut s_bits[..], &mut s_signs[..]).unwrap();
/// apply_gate(&mut s, Gate::H(0)).unwrap();
/// assert_eq!(s.tableau().bits(), &[0, 1, 1, 0][..]); // stabilizer +X
/// ```
///
/// # See also
///
/// - [`apply_circuit`] applies a list.
/// - [`crate::apply_gate`] is the code under it.
///
/// # References
///
/// Same method as `circuit::apply_gate`; see its section for the method and the sources.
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
/// let (s_bits, s_signs) = (&mut [0u64; 8], &mut [0u64; 1]);
/// let mut s = zero_state(2, &mut s_bits[..], &mut s_signs[..]).unwrap();
/// apply_circuit(&mut s, &[Gate::H(0), Gate::Cx(0, 1)]).unwrap(); // Bell state
/// ```
///
/// # See also
///
/// - [`apply_gate`] applies one gate.
/// - [`measure_z`] measures after the circuit.
///
/// # References
///
/// Same method as `circuit::apply_circuit`; see its section for the method and the sources.
pub fn apply_circuit<S: AsRef<[u64]> + AsMut<[u64]>>(
    state: &mut State<S>,
    gates: &[Gate],
) -> Result<(), Error> {
    circuit::apply_circuit(&mut state.t, gates)
}

/// The x and z words of row `r` of a tableau.
fn row_words<S: AsRef<[u64]>>(t: &Tableau<S>, r: usize) -> (&[u64], &[u64]) {
    let w = words(t.n());
    t.bits().split_at(2 * w * r).1.split_at(2 * w).0.split_at(w)
}

/// Sets row `a` to row `a` times row `b` (`a != b`), with the exact phase; `work` holds a copy
/// of row `b`.
fn mul_row<S: AsRef<[u64]> + AsMut<[u64]>>(
    t: &mut Tableau<S>,
    a: usize,
    b: usize,
    work: &mut [u64],
) {
    let w = words(t.n());
    let (wx, wz) = halves(work, w);
    {
        let (bx, bz) = row_words(t, b);
        wx.copy_from_slice(bx);
        wz.copy_from_slice(bz);
    }
    let k = 2 * u32::from(t.sign(a)) + 2 * u32::from(t.sign(b));
    let (ax, az) = t.row_mut(a);
    let g = mul_words_assign(ax, az, wx, wz);
    t.set_sign(a, (k + g) % 4 >= 2);
}

/// The first two blocks of `w` words of a slice (it must hold `2 w` words).
fn halves(work: &mut [u64], w: usize) -> (&mut [u64], &mut [u64]) {
    let (first, rest) = work.split_at_mut(w);
    (first, rest.split_at_mut(w).0)
}

/// The sign bit `i` of a sign slice.
fn sign_bit(signs: &[u64], i: usize) -> u32 {
    u32::from(
        signs
            .get(i / 64)
            .is_some_and(|word| (word >> (i % 64)) & 1 == 1),
    )
}

/// Flips the sign bit `i` of a sign slice.
fn flip_sign(signs: &mut [u64], i: usize) {
    if let Some(word) = signs.get_mut(i / 64) {
        *word ^= 1 << (i % 64);
    }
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
    let needed = 4 * words(n);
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
    let (ax, az) = halves(work, w);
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
    replace_pivot(t, p, px, pz, p_minus, random_bit, work)
}

/// Copies row `p` to its destabilizer and writes the measured Pauli string to row `p`.
fn replace_pivot<S: AsRef<[u64]> + AsMut<[u64]>>(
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
        let (wx, wz) = halves(work, w);
        wx.copy_from_slice(sx);
        wz.copy_from_slice(sz);
    }
    let s = t.sign(p);
    let (wx, wz) = halves(work, w);
    let (dx, dz) = t.row_mut(p - n);
    dx.copy_from_slice(wx);
    dz.copy_from_slice(wz);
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

/// Measures `Z` on one qubit of the state.
///
/// If a stabilizer has an X part on the qubit, the outcome is random and equal to `random_bit`;
/// the state collapses to the matching eigenstate. Else the outcome is fixed by the signs and
/// the state does not change. The result says which case it was.
///
/// # Usage
///
/// `qubit` is in `0..n`. `random_bit` is the caller's coin: `true` gives the eigenvalue `-1` when
/// the outcome is random (probability 1/2 each). `work` has at least [`state_work_len`]`(n)`
/// words; its content is destroyed. A repeated measurement gives the same outcome, not random.
///
/// # Errors
///
/// [`Error::InvalidInput`] (name `"qubit"`) when `qubit >= n`; [`Error::BufferTooSmall`] for
/// `work`. The state does not change.
///
/// # Examples
///
/// ```
/// use ricemath_pauli::{Gate, state::{apply_gate, measure_z, zero_state}};
/// let (s_bits, s_signs) = (&mut [0u64; 4], &mut [0u64; 1]);
/// let mut s = zero_state(1, &mut s_bits[..], &mut s_signs[..]).unwrap();
/// let mut work = [0u64; 4];
/// let m = measure_z(&mut s, 0, true, &mut work).unwrap();
/// assert!(!m.outcome && !m.random); // |0> gives +1 with certainty
/// apply_gate(&mut s, Gate::H(0)).unwrap();
/// let m = measure_z(&mut s, 0, true, &mut work).unwrap();
/// assert!(m.outcome && m.random);
/// ```
///
/// # See also
///
/// - [`measure_pauli`] measures any Hermitian Pauli string.
/// - [`reset_z`] measures and then sets the qubit to `|0>`.
///
/// # References
///
/// Kind: algorithm. Method: `docs/methods/state.md#measure_z`.
/// - Aaronson, S., Gottesman, D. (2004), Improved simulation of stabilizer circuits; role: algorithm; locator: missing; taken from another source that was read.
///
/// Source status: not complete yet (no complete source: locator missing; the paper was not read).
pub fn measure_z<S: AsRef<[u64]> + AsMut<[u64]>>(
    state: &mut State<S>,
    qubit: usize,
    random_bit: bool,
    work: &mut [u64],
) -> Result<Measurement, Error> {
    let n = state.n();
    check_qubit("qubit", qubit, n)?;
    let w = words(n);
    check_work(n, work)?;
    let (scratch, rest) = work.split_at_mut(2 * w);
    let (px, pz) = halves(rest, w);
    px.fill(0);
    pz.fill(0);
    if let Some(word) = pz.get_mut(qubit / 64) {
        *word = 1 << (qubit % 64);
    }
    Ok(measure_words(
        &mut state.t,
        px,
        pz,
        false,
        random_bit,
        scratch,
    ))
}

/// Measures a Hermitian Pauli string: outcome `+1` for bit 0, `-1` for bit 1.
///
/// The outcome is random (equal to `random_bit`) when some stabilizer does not commute with the
/// string, else fixed. The state after a random outcome is the eigenstate of the string.
///
/// # Usage
///
/// `pauli` has `n` qubits and phase `+1` or `-1` (Hermitian). `work` has at least
/// [`state_work_len`]`(n)` words and is destroyed. The identity string gives the fixed outcome of
/// its sign.
///
/// # Errors
///
/// [`Error::SizeMismatch`] (name `"pauli"`) for another qubit count; [`Error::InvalidInput`]
/// (name `"pauli"`) when the phase is `+i` or `-i`; [`Error::BufferTooSmall`] for `work`. The state
/// does not change.
///
/// # Examples
///
/// ```
/// use ricemath_pauli::{Gate, Pauli, Phase, state::{apply_circuit, measure_pauli, zero_state}};
/// let (s_bits, s_signs) = (&mut [0u64; 8], &mut [0u64; 1]);
/// let mut s = zero_state(2, &mut s_bits[..], &mut s_signs[..]).unwrap();
/// apply_circuit(&mut s, &[Gate::H(0), Gate::Cx(0, 1)]).unwrap();
/// let xx = Pauli::new(2, Phase::ONE, &[0b11u64][..], &[0u64][..]).unwrap();
/// let m = measure_pauli(&mut s, &xx, false, &mut [0u64; 8]).unwrap();
/// assert!(!m.outcome && !m.random); // XX stabilizes the Bell state
/// ```
///
/// # See also
///
/// - [`measure_z`] is the case `Z_q`.
/// - [`expectation`] reads the value without a change.
///
/// # References
///
/// Kind: algorithm. Method: `docs/methods/state.md#measure_pauli`.
/// - Aaronson, S., Gottesman, D. (2004), Improved simulation of stabilizer circuits; role: algorithm; locator: missing; taken from another source that was read.
///
/// Source status: not complete yet (no complete source: locator missing; the paper was not read).
pub fn measure_pauli<S: AsRef<[u64]> + AsMut<[u64]>, P: AsRef<[u64]>>(
    state: &mut State<S>,
    pauli: &Pauli<P>,
    random_bit: bool,
    work: &mut [u64],
) -> Result<Measurement, Error> {
    let minus = check_pauli(state.n(), pauli, work)?;
    Ok(measure_words(
        &mut state.t,
        pauli.x(),
        pauli.z(),
        minus,
        random_bit,
        work,
    ))
}

/// The expectation value of a Hermitian Pauli string: `-1`, `0` or `1`. The state is not changed.
///
/// # Usage
///
/// `0` when the string does not commute with some stabilizer; else `+1` or `-1`, the fixed
/// outcome. `pauli` is Hermitian with `n` qubits. `work` has at least [`state_work_len`]`(n)`
/// words.
///
/// # Errors
///
/// As [`measure_pauli`].
///
/// # Examples
///
/// ```
/// use ricemath_pauli::{Pauli, Phase, state::{expectation, zero_state}};
/// let (s_bits, s_signs) = (&mut [0u64; 4], &mut [0u64; 1]);
/// let s = zero_state(1, &mut s_bits[..], &mut s_signs[..]).unwrap();
/// let z = Pauli::new(1, Phase::MINUS_ONE, &[0u64][..], &[1u64][..]).unwrap(); // -Z
/// assert_eq!(expectation(&s, &z, &mut [0u64; 4]), Ok(-1));
/// ```
///
/// # See also
///
/// - [`measure_pauli`] collapses the state.
///
/// # References
///
/// Kind: algorithm. Method: `docs/methods/state.md#expectation`.
/// - Aaronson, S., Gottesman, D. (2004), Improved simulation of stabilizer circuits; role: algorithm; locator: missing; taken from another source that was read.
///
/// Source status: not complete yet (no complete source: locator missing; the paper was not read).
pub fn expectation<S: AsRef<[u64]>, P: AsRef<[u64]>>(
    state: &State<S>,
    pauli: &Pauli<P>,
    work: &mut [u64],
) -> Result<i8, Error> {
    let minus = check_pauli(state.n(), pauli, work)?;
    let n = state.n();
    if (n..2 * n).any(|r| anticommutes(&state.t, r, pauli.x(), pauli.z())) {
        return Ok(0);
    }
    let minus_one = fixed_outcome(&state.t, pauli.x(), pauli.z(), minus, work);
    Ok(if minus_one { -1 } else { 1 })
}

/// Sets a qubit to `|0>`: measures `Z`, then flips the qubit if the outcome was `-1`.
///
/// # Usage
///
/// As [`measure_z`]. The result is the measurement that was made. Afterwards `Z_qubit` has the
/// fixed outcome `+1`.
///
/// # Errors
///
/// As [`measure_z`].
///
/// # Examples
///
/// ```
/// use ricemath_pauli::{Gate, state::{apply_gate, measure_z, reset_z, zero_state}};
/// let (s_bits, s_signs) = (&mut [0u64; 4], &mut [0u64; 1]);
/// let mut s = zero_state(1, &mut s_bits[..], &mut s_signs[..]).unwrap();
/// apply_gate(&mut s, Gate::X(0)).unwrap();
/// let mut work = [0u64; 4];
/// reset_z(&mut s, 0, false, &mut work).unwrap();
/// assert!(!measure_z(&mut s, 0, true, &mut work).unwrap().outcome);
/// ```
///
/// # See also
///
/// - [`measure_z`] measures only.
///
/// # References
///
/// Kind: algorithm. Method: `docs/methods/state.md#reset_z`.
/// - Aaronson, S., Gottesman, D. (2004), Improved simulation of stabilizer circuits; role: algorithm; locator: missing; taken from another source that was read.
///
/// Source status: not complete yet (no complete source: locator missing; the paper was not read).
pub fn reset_z<S: AsRef<[u64]> + AsMut<[u64]>>(
    state: &mut State<S>,
    qubit: usize,
    random_bit: bool,
    work: &mut [u64],
) -> Result<Measurement, Error> {
    let m = measure_z(state, qubit, random_bit, work)?;
    if m.outcome {
        circuit::apply_gate(&mut state.t, Gate::X(qubit))?;
    }
    Ok(m)
}

/// Checks the work length.
fn check_work(n: usize, work: &[u64]) -> Result<(), Error> {
    let needed = 4 * words(n);
    if work.len() < needed {
        return Err(Error::BufferTooSmall {
            needed,
            found: work.len(),
        });
    }
    Ok(())
}

/// The bit `c` of a row, columns `0..n` are x and `n..2n` are z.
fn column_bit(rows: &[u64], w: usize, r: usize, c: usize, n: usize) -> bool {
    let (word, bit) = if c < n {
        (c / 64, c % 64)
    } else {
        (w + (c - n) / 64, (c - n) % 64)
    };
    rows.get(2 * w * r + word)
        .is_some_and(|value| (value >> bit) & 1 == 1)
}

/// Writes the stabilizer rows in the reduced row echelon form, the unique form of the group.
///
/// Columns are ordered `x_0 .. x_(n-1), z_0 .. z_(n-1)`. Row `i` of the output is a stabilizer
/// (words: x, then z, as in a tableau); `signs` holds its sign bit. Two states are equal exactly
/// when their canonical forms are equal. The destabilizers are not part of the result.
///
/// # Usage
///
/// `rows` has [`canonical_rows_len`]`(n)` words, `signs` has `n.div_ceil(64)` words; both are
/// overwritten. The state is not changed.
///
/// # Errors
///
/// [`Error::SizeMismatch`] (names `"rows"`, `"signs"`) for a length.
///
/// # Examples
///
/// ```
/// use ricemath_pauli::{Gate, state::{apply_circuit, stabilizer_canonical_form, zero_state}};
/// let (s_bits, s_signs) = (&mut [0u64; 8], &mut [0u64; 1]);
/// let mut s = zero_state(2, &mut s_bits[..], &mut s_signs[..]).unwrap();
/// apply_circuit(&mut s, &[Gate::H(0), Gate::Cx(0, 1)]).unwrap();
/// let (mut rows, mut signs) = ([0u64; 4], [0u64; 1]);
/// stabilizer_canonical_form(&s, &mut rows, &mut signs).unwrap();
/// assert_eq!(rows, [0b11, 0, 0, 0b11]); // XX, then ZZ
/// ```
///
/// # See also
///
/// - [`states_equal`] compares two states.
///
/// # References
///
/// Kind: algorithm. Method: `docs/methods/state.md#stabilizer_canonical_form`.
/// - Aaronson, S., Gottesman, D. (2004), Improved simulation of stabilizer circuits; role: algorithm; locator: missing; taken from another source that was read.
///
/// Source status: not complete yet (no complete source: locator missing; the paper was not read).
pub fn stabilizer_canonical_form<S: AsRef<[u64]>>(
    state: &State<S>,
    rows: &mut [u64],
    signs: &mut [u64],
) -> Result<(), Error> {
    let n = state.n();
    let w = words(n);
    check_size("rows", 2 * n * w, rows.len())?;
    check_size("signs", w.min(n.div_ceil(64)), signs.len())?;
    rows.copy_from_slice(state.t.bits().split_at(2 * w * n).1);
    signs.fill(0);
    for i in 0..n {
        if state.t.sign(n + i) {
            flip_sign(signs, i);
        }
    }
    let mut r = 0;
    for c in 0..2 * n {
        let Some(p) = (r..n).find(|&i| column_bit(rows, w, i, c, n)) else {
            continue;
        };
        swap_rows(rows, signs, w, r, p);
        for i in 0..n {
            if i != r && column_bit(rows, w, i, c, n) {
                mul_canonical(rows, signs, w, i, r);
            }
        }
        r += 1;
    }
    Ok(())
}

/// Swaps rows `a` and `b` of the canonical storage with their signs.
fn swap_rows(rows: &mut [u64], signs: &mut [u64], w: usize, a: usize, b: usize) {
    if a == b {
        return;
    }
    for k in 0..2 * w {
        rows.swap(2 * w * a + k, 2 * w * b + k);
    }
    if sign_bit(signs, a) != sign_bit(signs, b) {
        flip_sign(signs, a);
        flip_sign(signs, b);
    }
}

/// Row `a` times row `b` (`a != b`) in the canonical storage, with the exact phase.
fn mul_canonical(rows: &mut [u64], signs: &mut [u64], w: usize, a: usize, b: usize) {
    let (lo, hi) = (a.min(b), a.max(b));
    let (head, tail) = rows.split_at_mut(2 * w * hi);
    let low_row = head.split_at_mut(2 * w * lo).1.split_at_mut(2 * w).0;
    let high_row = tail.split_at_mut(2 * w).0;
    let (ra, rb) = if a < b {
        (low_row, &*high_row)
    } else {
        (high_row, &*low_row)
    };
    let (ax, az) = ra.split_at_mut(w);
    let (bx, bz) = rb.split_at(w);
    let (sa, sb) = (sign_bit(signs, a), sign_bit(signs, b));
    let g = mul_words_assign(ax, az, bx, bz);
    let k = 2 * (sa + sb) + g;
    if (k % 4 >= 2) != (sa == 1) {
        flip_sign(signs, a);
    }
}

/// True when two states of the same size are the same state (same stabilizer group with signs).
///
/// Each stabilizer of `a` must have the expectation `+1` in `b`; the groups then agree because
/// both have `n` independent generators.
///
/// # Usage
///
/// Both states have `n` qubits. `work` has at least [`state_work_len`]`(n)` words. The
/// destabilizers do not take part. Nothing changes.
///
/// # Errors
///
/// [`Error::SizeMismatch`] (name `"b"`) when the qubit counts differ; [`Error::BufferTooSmall`]
/// for `work`.
///
/// # Examples
///
/// ```
/// use ricemath_pauli::{Gate, state::{apply_circuit, states_equal, zero_state}};
/// let (a_bits, a_signs) = (&mut [0u64; 4], &mut [0u64; 1]);
/// let mut a = zero_state(1, &mut a_bits[..], &mut a_signs[..]).unwrap();
/// let (b_bits, b_signs) = (&mut [0u64; 4], &mut [0u64; 1]);
/// let b = zero_state(1, &mut b_bits[..], &mut b_signs[..]).unwrap();
/// let mut work = [0u64; 4];
/// assert_eq!(states_equal(&a, &b, &mut work), Ok(true));
/// apply_circuit(&mut a, &[Gate::X(0)]).unwrap();
/// assert_eq!(states_equal(&a, &b, &mut work), Ok(false));
/// ```
///
/// # See also
///
/// - [`stabilizer_canonical_form`] gives the unique form.
///
/// # References
///
/// Kind: algorithm. Method: `docs/methods/state.md#states_equal`.
/// - Aaronson, S., Gottesman, D. (2004), Improved simulation of stabilizer circuits; role: algorithm; locator: missing; taken from another source that was read.
///
/// Source status: not complete yet (no complete source: locator missing; the paper was not read).
pub fn states_equal<A: AsRef<[u64]>, B: AsRef<[u64]>>(
    a: &State<A>,
    b: &State<B>,
    work: &mut [u64],
) -> Result<bool, Error> {
    let n = a.n();
    check_size("b", n, b.n())?;
    check_work(n, work)?;
    let w = words(n);
    let (scratch, _) = work.split_at_mut(2 * w);
    for i in n..2 * n {
        let (sx, sz) = row_words(&a.t, i);
        if (n..2 * n).any(|r| anticommutes(&b.t, r, sx, sz)) {
            return Ok(false);
        }
        let minus_one = fixed_outcome(&b.t, sx, sz, a.t.sign(i), scratch);
        if minus_one {
            return Ok(false);
        }
    }
    Ok(true)
}
