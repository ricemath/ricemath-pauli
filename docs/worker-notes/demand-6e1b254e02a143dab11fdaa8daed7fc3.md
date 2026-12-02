I will reduce the existing Go text and two-qubit row to the required 400-line budget.
I will preserve public behavior and fixture coverage through shared helpers and table-driven tests.
I will first inspect repository rules and current code, then run focused tests and the declared gate.
Only the four task Go files and this required worker note will be edited.
Inspected the 781-line implementation and existing replay helpers; consolidating repeated paths while retaining fixture replays and error checks.
Baseline race tests passed. Shared parsing and writing now replace duplicate paths; focused replay tests are running after consolidation.
The reduced tests exposed an overly broad text.tsv selector; restored the Pauli-only filter and reran focused race tests. All fixture families remain represented.
- 2026-12-02T22:10:57Z launcher: no commit for 60 s; 308 s elapsed. Files changed so far: docs/worker-notes/demand-6e1b254e02a143dab11fdaa8daed7fc3.md, go/text.go, go/text_test.go, go/two.go, go/two_test.go.
- 2026-12-02T22:13:11Z launcher: no commit for 60 s; 442 s elapsed. Files changed so far: docs/worker-notes/demand-6e1b254e02a143dab11fdaa8daed7fc3.md, go/text.go, go/text_test.go, go/two.go, go/two_test.go.
Focused race tests pass. The gate passed Rust checks but staticcheck could not write its default cache; rerunning with a writable cache directory.
The four Go files now total 396 lines. Fixture replays remain; extended Rust property ports were omitted to meet the explicit 400-line correction.
All focused fixture replays pass with the race detector. Lint flagged an int-to-uint conversion; masking the validated letter bit removes the warning without a lint exception.
The 396-line Go change passes focused race tests and golangci-lint with zero issues. Running the full declared gate after the lint fix.
The full gate is progressing through the unchanged Rust no_std suite; the final Go checks remain. No fixtures, dependencies, or protected source files changed.
Finished: four Go files total 396 lines; all fixture families replay successfully; race tests, lint, cross builds, and tools/gate.sh pass with final GATE GREEN.
