//! Clifford synthesis: a gate list that makes a given tableau.
//!
//! Status: planned. Row `SYNTHESIS` writes this module and its test file `tests/synthesis.rs`,
//! and sets `status: implemented` in `spec/synthesis.yaml`. Nothing else is in this file yet.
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
//! `gates[i] = e_(m - i)`.inverse() (`Gate::inverse`), so the list is in time order. Bound: step
//! `j` uses at most `5 (n - j)` gates (a: `n - j` one-qubit gates, `n - j - 1` CX, 1 SWAP; b:
//! `3 (n - j - 1) + 3`), and step c at most `n`: in all `5 n (n + 1) / 2 + n = (5 n^2 + 7 n) / 2`.
//! The generator ran this method on every valid tableau of the fixtures; the largest counts are
//! in the header of `tests/fixtures/tableaux.tsv`.
