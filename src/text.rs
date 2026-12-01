//! The text form of a Pauli string: parse and write.
//!
//! Status: planned. Row `PAULI-TEXT` writes this module and its test file `tests/text.rs`,
//! and sets `status: implemented` in `spec/pauli_text.yaml`. Nothing else is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the rules, the
//! citations and the routes):
//!
//! ```text
//! pub fn parse_pauli<'a>(s: &str, x: &'a mut [u64], z: &'a mut [u64]) -> Result<Pauli<&'a mut [u64]>, Error>
//! pub fn write_pauli<S: AsRef<[u64]>, W: core::fmt::Write>(p: &Pauli<S>, w: &mut W) -> core::fmt::Result
//! impl<S: AsRef<[u64]>> core::fmt::Display for Pauli<S>   (calls write_pauli)
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/pauli_text.yaml` | `parse_pauli`, `write_pauli` | `text.tsv parse_pauli` |
//!
//! The text form (design point D8 of `PLAN.md`): a sign, then one letter for each qubit,
//! qubit 0 first. `write_pauli` writes the sign `+`, `-`, `+i` or `-i` (phase `k` = 0, 2, 1,
//! 3) and the letters `I`, `X`, `Y`, `Z` (upper case), for example `+iXYZI`. `parse_pauli`
//! accepts the sign `+`, `-`, `+i`, `-i`, `i` or no sign (`+`), then at least one letter of
//! `IXYZ` and nothing else: no space, no lower-case letter, no `_`. The number of letters is
//! `n`; `n > MAX_QUBITS` is `Error::InvalidInput` (name `"n"`). Any other fault is
//! `Error::Parse` with the byte position of the first bad byte (the end of the text when no
//! letter follows the sign). `x` and `z` must have at least `words(n)` words, else
//! `Error::BufferTooSmall { needed: words(n), found }` (the shorter of the two). The result uses
//! the first `words(n)` words of each; the parse writes them (every bit at or above `n` is 0)
//! and changes no other word. The checks come in this order: `Error::Parse`, then `n`, then
//! `Error::BufferTooSmall`; on an error no word is written. Method: a first pass over the bytes
//! checks the text and counts `n`; a second pass writes the bits; then `Pauli::new`.
