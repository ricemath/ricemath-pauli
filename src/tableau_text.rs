//! The text form of a Clifford tableau: parse and write.
//!
//! Status: planned. Row `TABLEAU-TEXT` writes this module and its test file
//! `tests/tableau_text.rs`, and sets `status: implemented` in `spec/tableau_text.yaml`. Nothing
//! else is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the rules, the
//! citations and the routes):
//!
//! ```text
//! pub fn parse_tableau<'a>(s: &str, bits: &'a mut [u64], signs: &'a mut [u64]) -> Result<Tableau<&'a mut [u64]>, Error>
//! pub fn write_tableau<S: AsRef<[u64]>, W: core::fmt::Write>(t: &Tableau<S>, w: &mut W) -> core::fmt::Result
//! impl<S: AsRef<[u64]>> core::fmt::Display for Tableau<S>   (calls write_tableau)
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/tableau_text.yaml` | `parse_tableau`, `write_tableau` | `text.tsv parse_tableau` |
//!
//! The text form (design point D8 of `PLAN.md`): the `2n` rows (row `j` is the image of `X_j`,
//! row `n + j` the image of `Z_j`) separated by `,` with no space, each a sign `+` or `-` and
//! `n` letters of `IXYZ`, qubit 0 first; for example `+Z,+X` is the Hadamard gate. `write_tableau`
//! always writes the sign. `parse_tableau` accepts a row with no sign (`+`) and refuses the signs
//! `i`, `+i`, `-i` (a row of a tableau is Hermitian). `n` is the number of letters of the first
//! row; `n > MAX_QUBITS` is `Error::InvalidInput` (name `"n"`). A row with another number of
//! letters, a number of rows other than `2n`, an empty row or a bad byte is `Error::Parse` with
//! the byte position of the fault. `bits` and `signs` must have at least `tableau_bits_len(n)` and
//! `tableau_signs_len(n)` words, else `Error::BufferTooSmall`. The result uses the first words of
//! each. Rows that are not symplectic give `Error::NotSymplectic` (from `Tableau::new`).
//!
//! The checks come in this order: `Error::Parse` (the whole text), then `n`, then
//! `Error::BufferTooSmall`, then `Error::NotSymplectic`. Method: a first pass over the bytes
//! checks the shape and counts `n`; a second pass writes the letters straight into the row words
//! of the storage layout of `src/tableau.rs` (row `r` at word `2 words(n) r`: x words, then z
//! words) and the sign bits (all other words of the used part set to 0); then
//! `Tableau::new(n, &mut bits[..len], &mut signs[..slen])`. Do not call `crate::text` (another
//! row writes it): write the letter loop in this module.
