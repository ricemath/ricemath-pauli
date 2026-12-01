# PAULI-TEXT

Implement `parse_pauli`, `write_pauli` and `Display` for `Pauli` in `src/text.rs`, with `tests/text.rs` and `status: implemented` in `spec/pauli_text.yaml`. No other crate file changes. Checks run in the module-doc order: `Parse`, then `n`, then `BufferTooSmall`, and a failure writes no word.

The task text says a parse of `-Z` into `[7, 7, 7]` yields z `[2, 7, 7]`. Qubit 0 is the low bit, so Z is z word 1. Word 2 would be qubit 1 and `Pauli::new` would reject it for `n = 1`. The test expects z `[1, 7, 7]` and x `[0, 7, 7]`.

Next: write `tests/text.rs`, confirm it does not compile, then fill in `src/text.rs`.
