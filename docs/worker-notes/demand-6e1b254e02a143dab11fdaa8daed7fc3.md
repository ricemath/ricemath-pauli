Implement the text and two-qubit Go API ports within the four assigned Go files.
Read repository rules and Rust definitions; write failing Go tests before implementation.
Replay existing reference data, preserve Rust error ordering, and run the project gate.
Keep changes on disk for the launcher; do not write Git metadata.
Read Rust text and gate rules; added text replay and error-order tests before implementation. Next add gate tests and demonstrate the missing-symbol failure.
Text and two-qubit tests are written; focused build fails on the absent APIs as required. Implement the ports next.
Implemented all 18 API functions with shared validation and row helpers; running focused replays and properties, then checking format and size.
Focused tests passed, including all selected fixture rows and word-boundary laws (0.62 seconds total). Running repository lint and adding sink-error checks before the gate.
Added sink-error tests and full square-root reference group laws; no Rust property ports omitted. Full gate is running.
Final test review added an independent reversed-bit ordering assertion; square-root fixture properties cover both forward and adjoint gates.
