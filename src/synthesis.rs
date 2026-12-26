//! Clifford synthesis: a gate list that makes a given tableau.
//!
//! Status: implemented. Row `SYNTHESIS` wrote this module and its test file `tests/synthesis.rs`,
//! and set `status: implemented` in `spec/synthesis.yaml`.
//!
//! Functions to write (keep each signature exactly):
//!
//! ```text
//! pub fn synthesis_bound(n: usize) -> Result<usize, Error>
//! pub fn synthesize<A: AsRef<[u64]>, S: AsRef<[u64]> + AsMut<[u64]>>(t: &Tableau<A>, work: &mut Tableau<S>, gates: &mut [Gate]) -> Result<usize, Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/synthesis.yaml` | `synthesis_bound`, `synthesize` | `tableaux.tsv` (valid rows), `sizes.tsv synthesis_bound` |
//!
//! `synthesis_bound(n) = (5 n^2 + 7 n) / 2` (`Error::InvalidInput` for `n` outside 1 to
//! `MAX_QUBITS`). `synthesize` writes `m <= synthesis_bound(n)` gates to `gates[..m]` and returns
//! `m`; applying `gates[..m]` in order to the identity tableau (`crate::circuit::apply_circuit`)
//! gives `t`. Errors, checked first: `Error::SizeMismatch` when `work.n() != t.n()`,
//! `Error::BufferTooSmall { needed: synthesis_bound(n), found: gates.len() }`. `work` is
//! scratch storage: copy `t` into it first; at the end it holds the identity.
//!
//! Method (design point D9 of `PLAN.md`; elimination, every gate applied to `work` with
//! `crate::circuit::apply_gate` and recorded). For `j = 0 .. n-1` (the rows of the qubits below
//! `j` are already `+-X_i`, `+-Z_i`, and every other row has `I` on those qubits):
//!
//! ```text
//! a. Row j (image of X_j). For each qubit k >= j: letter Z -> H(k); letter Y -> S(k).
//!    Now the row has only X letters; p = its lowest qubit (p >= j).
//!    For each k > p with an X letter: CX(p, k).  If p != j: SWAP(j, p).  Row j is +-X_j.
//! b. Row n + j (image of Z_j). For each qubit k > j: letter X -> H(k); letter Y -> S(k), H(k).
//!    For each k > j with a Z letter: CX(k, j).
//!    If its letter at j is Y: H(j), S(j), H(j).  Row n + j is +-Z_j, row j is still +-X_j.
//! c. After the loop, for each j: row j sign -1 and row n + j sign -1 -> Y(j);
//!    only row j -> Z(j); only row n + j -> X(j).  Now work is the identity.
//! ```
//!
//! With `e_1 .. e_m` the recorded gates, `e_m ... e_1 C = I`, so `C = e_1^-1 ... e_m^-1`: write
//! `gates[i] = e_(m - i)`.`inverse()` (`Gate::inverse`), so the list is in time order. Bound: step
//! `j` uses at most `5 (n - j)` gates (a: `n - j` one-qubit gates, `n - j - 1` CX, 1 SWAP; b:
//! `3 (n - j - 1) + 3`), and step c at most `n`: in all `5 n (n + 1) / 2 + n = (5 n^2 + 7 n) / 2`.
//! The generator ran this method on every valid tableau of the fixtures; the largest counts are
//! in the header of `tests/fixtures/tableaux.tsv`.

use crate::error::{check_qubits, check_size};
use crate::pauli::{Letter, words};
use crate::{Error, Gate, Pauli, Phase, Tableau};

/// Elimination in progress: each gate is applied to `work` and stored at `gates[m]`.
struct Elim<'a, S> {
    work: &'a mut Tableau<S>,
    gates: &'a mut [Gate],
    m: usize,
}

impl<S: AsRef<[u64]> + AsMut<[u64]>> Elim<'_, S> {
    /// Applies `gate` to `work` and records it. The caller stays inside the bound.
    fn push(&mut self, gate: Gate) -> Result<(), Error> {
        crate::circuit::apply_gate(self.work, gate)?;
        let found = self.gates.len();
        *self.gates.get_mut(self.m).ok_or(Error::BufferTooSmall {
            needed: self.m + 1,
            found,
        })? = gate;
        self.m += 1;
        Ok(())
    }

    /// The letter of qubit `q` on row `row`, read from the bit words.
    fn letter(&self, row: usize, q: usize) -> Letter {
        let w = words(self.work.n());
        let bits = self.work.bits();
        let base = 2 * w * row;
        let (word, bit) = (q / 64, q % 64);
        Letter::from_bits(
            bits.get(base + word)
                .is_some_and(|word| (word >> bit) & 1 == 1),
            bits.get(base + w + word)
                .is_some_and(|word| (word >> bit) & 1 == 1),
        )
    }

    /// Step a: row `j` becomes `+-X_j`.
    fn step_a(&mut self, j: usize) -> Result<(), Error> {
        let n = self.work.n();
        for k in j..n {
            match self.letter(j, k) {
                Letter::Z => self.push(Gate::H(k))?,
                Letter::Y => self.push(Gate::S(k))?,
                Letter::I | Letter::X => {}
            }
        }
        // Symplecticity makes this row nonzero; earlier qubits are already cleared.
        let p = (j..n)
            .find(|&k| self.letter(j, k) == Letter::X)
            .unwrap_or(j);
        for k in (p + 1)..n {
            if self.letter(j, k) == Letter::X {
                self.push(Gate::Cx(p, k))?;
            }
        }
        if p != j {
            self.push(Gate::Swap(j, p))?;
        }
        Ok(())
    }

    /// Step b: row `n + j` becomes `+-Z_j`, and row `j` stays `+-X_j`.
    fn step_b(&mut self, j: usize) -> Result<(), Error> {
        let n = self.work.n();
        let row = n + j;
        for k in (j + 1)..n {
            match self.letter(row, k) {
                Letter::X => self.push(Gate::H(k))?,
                Letter::Y => {
                    self.push(Gate::S(k))?;
                    self.push(Gate::H(k))?;
                }
                Letter::I | Letter::Z => {}
            }
        }
        for k in (j + 1)..n {
            if self.letter(row, k) == Letter::Z {
                self.push(Gate::Cx(k, j))?;
            }
        }
        if self.letter(row, j) == Letter::Y {
            self.push(Gate::H(j))?;
            self.push(Gate::S(j))?;
            self.push(Gate::H(j))?;
        }
        Ok(())
    }

    /// Step c: clear the signs so `work` is the identity.
    fn step_c(&mut self) -> Result<(), Error> {
        let n = self.work.n();
        for j in 0..n {
            match (self.work.sign(j), self.work.sign(n + j)) {
                (true, true) => self.push(Gate::Y(j))?,
                (true, false) => self.push(Gate::Z(j))?,
                (false, true) => self.push(Gate::X(j))?,
                (false, false) => {}
            }
        }
        Ok(())
    }

    /// `gates[i] = e_(m - i).inverse()`, in place. Returns `m`.
    fn write_time_order(&mut self) -> usize {
        let m = self.m;
        let gates = self.gates.split_at_mut(m).0;
        gates.reverse();
        for gate in gates {
            *gate = gate.inverse();
        }
        m
    }
}

/// Tells you how many gates to make room for before you call [`synthesize`].
///
/// `(5 n^2 + 7 n) / 2`, the most gates [`synthesize`] writes for `n` qubits.
///
/// Step `j` of the elimination uses at most `5 (n - j)` gates, and the final sign fix at most
/// `n`. The sum is `5 n (n + 1) / 2 + n = (5 n^2 + 7 n) / 2`.
///
/// # Usage
///
/// Use to size the `gates` buffer of [`synthesize`].
/// `n` is a number of qubits, 1 to [`MAX_QUBITS`](crate::MAX_QUBITS).
/// A common mistake: the value is an upper limit, not the number of gates written.
///
/// # Errors
///
/// [`Error::InvalidInput`] (name `"n"`) when `n` is not 1 to [`MAX_QUBITS`](crate::MAX_QUBITS).
///
/// # Examples
///
/// ```
/// use ricemath_pauli::synthesis_bound;
/// fn main() -> Result<(), ricemath_pauli::Error> {
///     assert_eq!(synthesis_bound(1)?, 6);
///     assert_eq!(synthesis_bound(2)?, 17);
///     assert!(synthesis_bound(0).is_err());
///     Ok(())
/// }
/// ```
///
/// # How it fits
///
/// Call it first to size the `gates` list. [`crate::tableau_bits_len`] sizes the `work` tableau.
///
/// # See also
///
/// - [`synthesize`]: writes the gate list that this bounds.
/// - [`crate::tableau_bits_len`]: sizes the `bits` storage of `work`.
///
/// # References
///
/// Kind: derived. Method: `docs/methods/synthesis.md#synthesis_bound`.
/// Source status: complete.
pub fn synthesis_bound(n: usize) -> Result<usize, Error> {
    check_qubits(n)?;
    Ok(usize::midpoint(5 * n * n, 7 * n))
}

/// Builds a circuit of gates for a Clifford operation that you hold as a tableau.
///
/// A gate list in time order that builds `t` from the identity, and the identity left in `work`.
///
/// Checks first, and writes nothing when a check fails. Copies `t` into `work`, then eliminates
/// qubit by qubit (design point D9). For `j` in `0..n`: (a) turn row `j` into `+-X_j` with `H`
/// or `S`, `CX` from its lowest `X`, and `SWAP`; (b) turn row `n + j` into `+-Z_j` with `H` or
/// `S` then `H`, `CX` into `j`, and `H S H` when the letter at `j` is `Y`; (c) fix both signs
/// with `Y`, the `X` row with `Z`, or the `Z` row with `X`. Each gate is applied with
/// [`crate::circuit::apply_gate`] and recorded. With `e_1 .. e_m` those gates,
/// `e_m ... e_1 C = I`, so the list is reversed and each gate replaced by [`Gate::inverse`].
///
/// Step `j` uses at most `5 (n - j)` gates and step (c) at most `n`, so
/// `m <= (5 n^2 + 7 n) / 2`.
///
/// # Usage
///
/// Use to turn a tableau into a gate list; to apply a list, use [`crate::apply_circuit`].
/// `work` is scratch with `t.n()` qubits; `gates` needs [`synthesis_bound`]`(t.n())` entries.
/// A common mistake: only `gates[..m]` is the result, where `m` is the returned count.
/// The global phase is not kept, and the list is not guaranteed to be the shortest.
///
/// # Errors
///
/// [`Error::SizeMismatch`] (name `"work"`) when `work.n() != t.n()`.
/// [`Error::BufferTooSmall`] when `gates` has fewer than [`synthesis_bound`]`(t.n())` entries
/// (`needed` is that bound, `found` is `gates.len()`).
///
/// # Examples
///
/// ```
/// use ricemath_pauli::{synthesize, Gate, Letter, Phase, Tableau};
/// fn main() -> Result<(), ricemath_pauli::Error> {
///     // The tableau of H on 1 qubit is `+Z,+X`.
///     let h = Tableau::new(1, &[0u64, 1, 1, 0][..], &[0u64][..])?;
///     let mut bits = [0u64; 4];
///     let mut signs = [0u64; 1];
///     let mut work = Tableau::identity(1, &mut bits[..], &mut signs[..])?;
///     let mut gates = [Gate::X(0); 6];
///     let m = synthesize(&h, &mut work, &mut gates[..])?;
///     assert_eq!((m, &gates[..m]), (1, &[Gate::H(0)][..]));
///     // `work` is left as the identity, `+X,+Z`.
///     assert_eq!(work.row(0)?.letter(0)?, Letter::X);
///     assert_eq!(work.row(0)?.phase(), Phase::ONE);
///     assert_eq!(work.row(1)?.letter(0)?, Letter::Z);
///     assert_eq!(work.row(1)?.phase(), Phase::ONE);
///     Ok(())
/// }
/// ```
///
/// # How it fits
///
/// Call [`synthesis_bound`] first to size `gates`. [`crate::apply_circuit`] is the reverse and
/// checks the result. The method is [Gaussian
/// elimination](https://en.wikipedia.org/wiki/Gaussian_elimination) on the rows.
///
/// # See also
///
/// - [`synthesis_bound`]: the buffer size to give.
/// - [`crate::apply_circuit`]: the reverse direction, gate list to tableau.
/// - [`crate::inverse()`]: the inverse as a tableau, not as gates.
/// - [`crate::circuit::cancel_inverse_pairs`]: removes inverse pairs from a gate list.
///
/// # References
///
/// Kind: derived. Method: `docs/methods/synthesis.md#synthesize`.
/// Source status: complete.
pub fn synthesize<A: AsRef<[u64]>, S: AsRef<[u64]> + AsMut<[u64]>>(
    t: &Tableau<A>,
    work: &mut Tableau<S>,
    gates: &mut [Gate],
) -> Result<usize, Error> {
    let n = t.n();
    check_size("work", n, work.n())?;
    let needed = synthesis_bound(n)?;
    if gates.len() < needed {
        return Err(Error::BufferTooSmall {
            needed,
            found: gates.len(),
        });
    }
    {
        let (bits, signs) = work.storage_mut();
        bits.copy_from_slice(t.bits());
        signs.copy_from_slice(t.signs());
    }
    let mut elim = Elim { work, gates, m: 0 };
    for j in 0..n {
        elim.step_a(j)?;
        elim.step_b(j)?;
    }
    elim.step_c()?;
    Ok(elim.write_time_order())
}

/// Tells you how many gates to make room for before you call [`pauli_to_z_circuit`].
///
/// `3 n`, the buffer bound for [`pauli_to_z_circuit`] on `n` qubits.
///
/// # Usage
/// Size the gate buffer for `n` qubits.
/// # Errors
/// [`Error::InvalidInput`] (name `"n"`) outside `1..=crate::MAX_QUBITS`.
/// # Examples
/// ```
/// use ricemath_pauli::synthesis::pauli_to_z_bound;
/// assert_eq!(pauli_to_z_bound(65), Ok(195));
/// ```
///
/// # How it fits
///
/// Call it first to size the gate list for [`pauli_to_z_circuit`]. [`synthesis_bound`] does the
/// same for [`synthesize`].
///
/// # See also
/// [`pauli_to_z_circuit`] writes the circuit.
///
/// # References
///
/// Kind: definition. Method: `docs/methods/synthesis.md#pauli_to_z_bound`.
/// Source status: complete.
pub fn pauli_to_z_bound(n: usize) -> Result<usize, Error> {
    check_qubits(n)?;
    Ok(3 * n)
}

/// Builds the gates that turn a nonidentity Pauli string into one positive Z letter.
///
/// Write a Clifford circuit mapping `p` to positive Z on its lowest support qubit.
///
/// Returns `(gate_count, target)`. Map X by H and Y by `SDag` then H, in support
/// order. CX into target clears other Z; X clears the sign. At most `3 weight` gates.
/// # Usage
/// Apply `gates[..gate_count]` in time order to conjugate `p` to positive Z.
/// # Errors
/// Checks phase, identity, then capacity, before writing anything.
/// [`Error::InvalidInput`] (name `"p"`) for phases `+i`, `-i`, or identity.
/// [`Error::BufferTooSmall`] for fewer than three times the weight entries,
/// # Examples
/// ```
/// use ricemath_pauli::{Gate, Pauli, Phase};
/// use ricemath_pauli::synthesis::pauli_to_z_circuit;
/// let p = Pauli::new(1, Phase::MINUS_ONE, [1], [1]).unwrap();
/// let mut gates = [Gate::H(0); 3];
/// assert_eq!(pauli_to_z_circuit(&p, &mut gates), Ok((3, 0)));
/// assert_eq!(gates, [Gate::SDag(0), Gate::H(0), Gate::X(0)]);
/// ```
///
/// # How it fits
///
/// Size the list with [`pauli_to_z_bound`]. Check the result with
/// [`crate::circuit::propagate_pauli`].
///
/// # See also
/// [`pauli_to_z_bound`] sizes storage; [`crate::conjugate`] applies a tableau.
///
/// # References
///
/// Kind: derived. Method: `docs/methods/synthesis.md#pauli_to_z_circuit`.
/// Source status: complete.
pub fn pauli_to_z_circuit<S: AsRef<[u64]>>(
    p: &Pauli<S>,
    gates: &mut [Gate],
) -> Result<(usize, usize), Error> {
    if p.phase().exponent() % 2 != 0 {
        return Err(Error::InvalidInput {
            name: "p",
            reason: "Pauli is not Hermitian",
        });
    }
    let target = crate::support(p).next().ok_or(Error::InvalidInput {
        name: "p",
        reason: "Pauli is the identity",
    })?;
    let needed = 3 * crate::weight(p);
    if gates.len() < needed {
        return Err(Error::BufferTooSmall {
            needed,
            found: gates.len(),
        });
    }
    let found = gates.len();
    let mut slots = gates.iter_mut();
    let mut m = 0;
    for q in crate::support(p) {
        match p.letter(q)? {
            Letter::Y => {
                *slots
                    .next()
                    .ok_or(Error::BufferTooSmall { needed, found })? = Gate::SDag(q);
                *slots
                    .next()
                    .ok_or(Error::BufferTooSmall { needed, found })? = Gate::H(q);
                m += 2;
            }
            Letter::X => {
                *slots
                    .next()
                    .ok_or(Error::BufferTooSmall { needed, found })? = Gate::H(q);
                m += 1;
            }
            Letter::I | Letter::Z => {}
        }
    }
    for q in crate::support(p).skip(1) {
        *slots
            .next()
            .ok_or(Error::BufferTooSmall { needed, found })? = Gate::Cx(q, target);
        m += 1;
    }
    if p.phase() == Phase::MINUS_ONE {
        *slots
            .next()
            .ok_or(Error::BufferTooSmall { needed, found })? = Gate::X(target);
        m += 1;
    }
    Ok((m, target))
}

#[cfg(test)]
mod tests {
    use super::Elim;
    use crate::{Error, Gate, Tableau};

    /// A gate past the end of the list reports the length that would hold it.
    #[test]
    fn push_past_the_list_reports_one_more_than_the_gates_stored() {
        let mut bits = [0u64; 4];
        let mut signs = [0u64; 1];
        let mut work = Tableau::identity(1, &mut bits[..], &mut signs[..]).unwrap();
        let mut gates = [Gate::H(0); 2];
        let mut elim = Elim {
            work: &mut work,
            gates: &mut gates,
            m: 0,
        };
        assert_eq!(elim.push(Gate::H(0)), Ok(()));
        assert_eq!(elim.push(Gate::S(0)), Ok(()));
        assert_eq!(
            elim.push(Gate::H(0)),
            Err(Error::BufferTooSmall {
                needed: 3,
                found: 2
            })
        );
    }
}
