Review the repository rules and the reported generator lint finding.
Replace the unnecessary list membership expression with tuple membership.
Run focused generator and lint checks; the full gate is reserved for merge tests.
Replaced the generator's list iteration with a tuple; header check, Ruff and Refurb pass. mw-test failed before execution because its Cargo command contained an unrelated Python test argument; run the focused Rust test targets directly next.
C number-form tests passed (3/3); formatting, workspace Clippy with warnings denied, project lint checks and self-test, Ruff, Refurb, and header generation checks passed. Existing C fixture replay is progressing; full gate remains reserved for merge tests.
Finished: all 8 selected Rust tests passed, including C fixture replay and state replay. The FURB109 fix preserves generated output. No further source changes needed; full gate is deferred to factory merge tests as instructed.
