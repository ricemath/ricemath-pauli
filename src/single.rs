//! The one-qubit gates applied to a tableau: H, S, S^dagger, X, Y, Z.
//!
//! Status: planned. Row `SINGLE-QUBIT-GATES` writes this module and its test file
//! `tests/single.rs`, and sets `status: implemented` in `spec/single_qubit_gates.yaml`. Nothing
//! else is in this file yet.
//!
//! Functions to write (keep each signature exactly):
//!
//! ```text
//! pub fn apply_h<S: AsRef<[u64]> + AsMut<[u64]>>(t: &mut Tableau<S>, q: usize) -> Result<(), Error>
//! pub fn apply_s<S: AsRef<[u64]> + AsMut<[u64]>>(t: &mut Tableau<S>, q: usize) -> Result<(), Error>
//! pub fn apply_s_dag<S: AsRef<[u64]> + AsMut<[u64]>>(t: &mut Tableau<S>, q: usize) -> Result<(), Error>
//! pub fn apply_x<S: AsRef<[u64]> + AsMut<[u64]>>(t: &mut Tableau<S>, q: usize) -> Result<(), Error>
//! pub fn apply_y<S: AsRef<[u64]> + AsMut<[u64]>>(t: &mut Tableau<S>, q: usize) -> Result<(), Error>
//! pub fn apply_z<S: AsRef<[u64]> + AsMut<[u64]>>(t: &mut Tableau<S>, q: usize) -> Result<(), Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/single_qubit_gates.yaml` | the six functions | `gates.tsv` rows `H`, `S`, `SDG`, `X`, `Y`, `Z` |
//!
//! Each function makes the tableau of `G C` from the tableau of `C` (design point D6): it
//! conjugates every row by the gate. First `crate::error::check_qubit("q", q, t.n())`; on an
//! error the tableau does not change. Then for each row `r` in `0..2n`, with `a` the x bit and
//! `b` the z bit of qubit `q` in row `r` and `s` its sign bit (`t.row_mut(r)`, `t.sign(r)`,
//! `t.set_sign(r, ..)` of `src/tableau.rs`), the update is (`^` exclusive or, `&` and, `!b` = 1 - b):
//!
//! ```text
//! H:     s ^= a & b;   swap a and b
//! S:     s ^= a & b;   b ^= a
//! S_dag: s ^= a & !b;  b ^= a
//! X:     s ^= b
//! Y:     s ^= a ^ b
//! Z:     s ^= a
//! ```
//!
//! These rules were checked against dense matrices for every row of `tests/fixtures/gates.tsv`
//! with at most 4 qubits (`tools/oracle/model.py`, `apply_gate`). Cost: `2n` rows, O(1) each.
