Implement Pauli propagation through gate lists using exact bit and phase updates.
Read the plan and existing APIs, then generate independent reference cases.
Add failing integration tests before implementation; verify both feature modes and the gate.
Keep changes within the packet file set plus this required progress record.
- 2026-12-02T01:54:24Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-aefd25ea5ec84c57b91482c6d554ab49.md.
Added tests first; focused test fails because propagation functions do not exist. Generator caught an H letter-map typo, now corrected; independent routes agree.
Both feature modes pass; implementing row-limit cleanup and strict Python lint before the complete gate.
Strict Clippy and both focused runs pass. Gate running; compact references cover each local letter and phase, while generation checks all 159 valid candidates.
Gate has passed standard-mode tests, rustdoc examples, fixture checks and validation-report comparison; no_std checks continue. Protected paths match the original base.
- 2026-12-02T02:01:02Z launcher: no commit for 60 s; 488 s elapsed. Files changed so far: docs/worker-notes/demand-aefd25ea5ec84c57b91482c6d554ab49.md, spec/propagate.yaml, src/circuit.rs, tests/data/propagate.tsv, tests/propagate.rs, tools/oracle/gen_propagate.py.
Completed propagation, generated references and Rust properties; both focused feature modes pass, full gate ends GATE GREEN, protected paths unchanged; final diff is 400 added lines.
