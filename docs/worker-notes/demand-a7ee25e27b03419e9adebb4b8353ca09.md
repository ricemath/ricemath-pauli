# PAULI-TEXT

Implement `parse_pauli`, `write_pauli` and `Display` for `Pauli` in `src/text.rs`, with `tests/text.rs` and `status: implemented` in `spec/pauli_text.yaml`. No other crate file changes. Checks run in the module-doc order: `Parse`, then `n`, then `BufferTooSmall`, and a failure writes no word.

The task text says a parse of `-Z` into `[7, 7, 7]` yields z `[2, 7, 7]`. Qubit 0 is the low bit, so Z is z word 1. Word 2 would be qubit 1 and `Pauli::new` would reject it for `n = 1`. The test expects z `[1, 7, 7]` and x `[0, 7, 7]`.

Next: write `tests/text.rs`, confirm it does not compile, then fill in `src/text.rs`.
- 2026-12-01T05:34:03Z launcher: no commit for 60 s; 631 s elapsed. Files changed so far: docs/worker-notes/demand-a7ee25e27b03419e9adebb4b8353ca09.md, tests/text.rs.
Tests failed to compile before the functions existed (missing parse_pauli, write_pauli, Display). Implemented both functions and Display. Next: rustfmt and cargo test --test text.
text tests passed (4) in 0.07s, including replay 51/18. Next: clippy, doc, no-default-features, then tools/gate.sh.
Clippy is clean. Spec status is implemented. Diff vs seed is src/text.rs, tests/text.rs, spec/pauli_text.yaml, and the notes file. Next: tools/gate.sh.
tools/gate.sh exited 0. Last line GATE GREEN. parse_pauli replays 51 rows (18 errors); write and error tests pass with and without default features. Done.
