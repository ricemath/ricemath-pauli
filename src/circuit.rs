//! A gate or a gate list applied to a tableau.
//!
//! Status: planned. Row `CIRCUIT` writes this module and its test file `tests/circuit.rs`, and
//! sets `status: implemented` in `spec/circuit.yaml`. Nothing else is in this file yet.
//!
//! Functions to write (keep each signature exactly):
//!
//! ```text
//! pub fn apply_gate<S: AsRef<[u64]> + AsMut<[u64]>>(t: &mut Tableau<S>, gate: Gate) -> Result<(), Error>
//! pub fn apply_circuit<S: AsRef<[u64]> + AsMut<[u64]>>(t: &mut Tableau<S>, gates: &[Gate]) -> Result<(), Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/circuit.yaml` | `apply_gate`, `apply_circuit` | `gates.tsv` (all rows), `tableaux.tsv` (column `circuit`) |
//!
//! `apply_gate` calls the function of `crate::single` or `crate::two` for the gate (a `match`
//! on every variant of `Gate`). `apply_circuit` first checks every gate with `Gate::check(t.n())`
//! and changes nothing when one fails (the error of the first bad gate); then it applies the
//! gates in time order (the first gate of the slice runs first), so the result is the tableau of
//! `g_last ... g_1 C`. An empty slice changes nothing.
