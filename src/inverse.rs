//! The inverse of a Clifford tableau.
//!
//! Status: planned. Row `INVERSE` writes this module and its test file `tests/inverse.rs`, and
//! sets `status: implemented` in `spec/inverse.yaml`. Nothing else is in this file yet.
//!
//! Function to write (keep the signature exactly):
//!
//! ```text
//! pub fn inverse<A: AsRef<[u64]>, S: AsRef<[u64]> + AsMut<[u64]>>(t: &Tableau<A>, out: &mut Tableau<S>) -> Result<(), Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/inverse.yaml` | `inverse` | `ops.tsv` rows `inverse` |
//!
//! Method (design point D5 of `PLAN.md`). The bits: the rows of `t` form the symplectic matrix
//! `M` (row `r` = the x bits, then the z bits), and `M^-1 = Omega M^T Omega` with
//! `Omega = [[0, I], [I, 0]]`. So for `i, q` in `0..n`:
//!
//! ```text
//! out row i      (image of X_i): x bit q = z bit i of t row n+q;  z bit q = z bit i of t row q
//! out row n + i  (image of Z_i): x bit q = x bit i of t row n+q;  z bit q = x bit i of t row q
//! ```
//!
//! The signs, with no scratch storage (row `r` of `out` is the accumulator): for each row `r`,
//! let `v` be its bits by the rule above (read from `t`). (1) Set row `r` of `out` to 0 and
//! `k = |v_x & v_z|`. (2) For `j` in `0..n` in rising order: when `v_x[j] = 1`, multiply row `r`
//! on the right by row `j` of `t` with `crate::pauli::mul_words_assign` and add its increment
//! and 2 when row `j` of `t` has sign `-1` to `k`; then the same for `v_z[j]` and row `n + j`.
//! (3) Row `r` now holds the bits of `X_r` (`r < n`) or `Z_(r - n)`, and `k mod 4` is 0 or 2: the
//! sign bit of row `r` is 1 when it is 2. (Reason: `t` maps `v` to `i^k` times that generator,
//! so the inverse maps the generator to `i^(-k) v`.) (4) Write the bits `v` into row `r`.
//! `Error::SizeMismatch` when `out` has another `n` (checked first). Cost: O(n^2 words(n)).
//! This row does not need `crate::compose`.
