Review the repository rules and the reported generator lint finding.
Replace the unnecessary list membership expression with tuple membership.
Run focused generator and lint checks; the full gate is reserved for merge tests.
Replaced the generator's list iteration with a tuple; header check, Ruff and Refurb pass. mw-test failed before execution because its Cargo command contained an unrelated Python test argument; run the focused Rust test targets directly next.
