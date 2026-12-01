//! The conjugation of a Pauli string by a tableau, and the composition of two tableaux.
//!
//! Status: planned. Row `CONJUGATE-AND-COMPOSE` writes this module and its test file
//! `tests/compose.rs`, and sets `status: implemented` in `spec/compose.yaml`. Nothing else is
//! in this file yet.
//!
//! Functions to write (keep each signature exactly):
//!
//! ```text
//! pub fn conjugate<A, B, S>(t: &Tableau<A>, p: &Pauli<B>, out: &mut Pauli<S>) -> Result<(), Error>
//! pub fn compose<A, B, S>(first: &Tableau<A>, second: &Tableau<B>, out: &mut Tableau<S>) -> Result<(), Error>
//! where A: AsRef<[u64]>, B: AsRef<[u64]>, S: AsRef<[u64]> + AsMut<[u64]>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/compose.yaml` | `conjugate`, `compose` | `ops.tsv` rows `conjugate` and `compose` |
//!
//! `conjugate` writes `C P C^dagger` to `out`, for the tableau `t` of `C`. Method (design point
//! D4): with `P = (k, x, z)`, `P = i^(k + |x & z|) prod_j X_j^(x_j) Z_j^(z_j)` (the product
//! over `j = 0 .. n-1` in rising order, the X factor before the Z factor of each qubit), so
//! `C P C^dagger = i^(k + |x & z|) prod_j row(j)^(x_j) row(n + j)^(z_j)`. Set `out` to the
//! identity with phase `i^(k + |x & z|)`; for each qubit `j` in rising order, multiply `out` on
//! the right by row `j` when `x_j = 1`, then by row `n + j` when `z_j = 1`, each with its sign
//! (`-1` adds 2 to the phase) and with the crate-internal `crate::pauli::mul_words_assign` (it
//! returns the phase increment). Cost: up to `2n` row products of `words(n)` words.
//!
//! `compose` writes to `out` the tableau of `D C`, where `first` is the tableau of `C` (it runs
//! first) and `second` the tableau of `D`: row `r` of `out` is `conjugate(second, first.row(r))`.
//! The phase of each result row is `+1` or `-1`; write it as the sign bit. Errors, checked
//! first (no output changes on an error): `Error::SizeMismatch` when `p`, `out` or `second` has
//! another `n` than `t` or `first`. `out` must not be `first` or `second` (the borrow rules
//! make this so).
