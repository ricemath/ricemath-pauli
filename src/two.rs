//! The two-qubit gates applied to a tableau: CX (CNOT), CZ, SWAP.
//!
//! Status: planned. Row `TWO-QUBIT-GATES` writes this module and its test file `tests/two.rs`,
//! and sets `status: implemented` in `spec/two_qubit_gates.yaml`. Nothing else is in this file
//! yet.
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
