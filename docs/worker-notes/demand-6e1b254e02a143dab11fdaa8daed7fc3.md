I will reduce the existing Go text and two-qubit row to the required 400-line budget.
I will preserve public behavior and fixture coverage through shared helpers and table-driven tests.
I will first inspect repository rules and current code, then run focused tests and the declared gate.
Only the four task Go files and this required worker note will be edited.
Inspected the 781-line implementation and existing replay helpers; consolidating repeated paths while retaining fixture replays and error checks.
Baseline race tests passed. Shared parsing and writing now replace duplicate paths; focused replay tests are running after consolidation.
The reduced tests exposed an overly broad text.tsv selector; restored the Pauli-only filter and reran focused race tests. All fixture families remain represented.
