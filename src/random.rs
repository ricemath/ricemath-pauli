//! A uniform random Clifford tableau.
//!
//! Status: planned. Row `RANDOM-CLIFFORD` writes this module and its test file
//! `tests/random.rs`, and sets `status: implemented` in `spec/random_clifford.yaml`. Nothing
//! else is in this file yet.
//!
//! Function to write (keep the signature exactly):
//!
//! ```text
//! pub fn random_clifford<S: AsRef<[u64]> + AsMut<[u64]>, R: FnMut() -> u64>(out: &mut Tableau<S>, rng: &mut R) -> Result<(), Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/random_clifford.yaml` | `random_clifford` | `tableaux.tsv` (all 24 and 11520 tableaux of 1 and 2 qubits) |
//!
//! `rng` gives independent uniform 64-bit words (the caller's generator; the crate has none).
//! The result is uniform over the Clifford group of `n = out.n()` qubits modulo global phase
//! (all `|Sp(2n, 2)| 4^n` tableaux, 24 for 1 qubit, 11520 for 2) when `rng` is uniform.
//!
//! Method (design point D10 of `PLAN.md`: a symplectic Gram-Schmidt process, written from the
//! definition). Build the rows in the order `X_0, Z_0, X_1, Z_1, ...` (row `j` of `out`, then
//! row `n + j`). For the pair `j`, let `W` be the span of the `2j` rows made so far (a
//! symplectic basis: `<X_i, Z_i> = 1`, every other pair 0). The projection of a vector `v`
//! (2 `words(n)` words: x words, then z words) onto the symplectic complement of `W` is
//! `v' = v + sum_(i < j) (<v, Z_i> X_i + <v, X_i> Z_i)` (`+` is exclusive or; `<,>` the
//! symplectic inner product, `crate::pauli::symplectic_words`).
//!
//! ```text
//! row X_j: draw v (words(n) x words, then words(n) z words, one rng() call each, bits at or
//!          above n cleared), v' = projection of v; draw again while v' = 0.
//! row Z_j: draw v, v' = projection of v; draw again while <X_j, v'> = 0.
//! signs:   after all rows, draw words(2n) words for the sign bits (bits at or above 2n cleared).
//! ```
//!
//! `v'` is uniform on the complement (a projection maps the same number of vectors to each
//! point), so each choice is uniform over its allowed set, and the count of the choices is
//! `prod_j (4^(n-j) - 1) 4^(n-j) / 2 = |Sp(2n, 2)|`: each symplectic basis comes once. A draw
//! loop stops after 1000 draws for one row: then the function sets `out` to the identity and
//! returns `Error::InvalidInput { name: "rng", .. }` (a uniform source fails this with
//! probability below 2^-900). Cost: O(n^2 words(n)) plus the draws.
