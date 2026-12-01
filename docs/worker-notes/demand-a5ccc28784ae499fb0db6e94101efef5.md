Implement PAULI-TABLEAU-TEXT within its three designated code, test, and spec paths.
Read the plan and module contract, then add replay, round-trip, and error tests first.
Verify the tests fail against the stub before implementing the allocation-free parser and writer.
Run focused tests in both feature modes and the project gate; record results here.
The new replay, round-trip, error, storage, and writer tests fail against the stub with missing function imports and Display; implementing the documented two-pass method next.
Implemented the parser, writer, and Display; all five focused tests pass, including 58 parse rows (13 errors) and 12124 symplectic write/display/round-trips in 0.50 seconds. Formatting the designated files and running the full gate next.
