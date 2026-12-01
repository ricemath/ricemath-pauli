Implement conjugation and tableau composition within the assigned module, test, and spec.
Read repository design and existing helpers before writing independent Rust tests.
Confirm the new tests fail against the stub, then implement the documented ordered-product method.
Run focused tests in both feature modes and the repository gate; preserve protected files.
The new integration tests fail with unresolved imports for both stub functions, confirming the red baseline; implement the shared ordered-product helper next.
Implemented ordered row products and phase handling without allocation; all six focused tests pass, including 2790 fixture rows and error-output preservation. Run the full gate next.
The first gate passed lint and integration tests but found mismatched array types in the two documentation examples; changed tableau example storage to named arrays borrowed as slices and rerun the gate.
Completed: gate exited 0 with GATE GREEN; all tests pass in default and no_std host modes, including doctests. The optional microcontroller target is unavailable. Compared against seed e42ba8d: protected paths are unchanged; only module, spec, tests, and required notes changed.
