Implement conjugation and tableau composition within the assigned module, test, and spec.
Read repository design and existing helpers before writing independent Rust tests.
Confirm the new tests fail against the stub, then implement the documented ordered-product method.
Run focused tests in both feature modes and the repository gate; preserve protected files.
The new integration tests fail with unresolved imports for both stub functions, confirming the red baseline; implement the shared ordered-product helper next.
Implemented ordered row products and phase handling without allocation; all six focused tests pass, including 2790 fixture rows and error-output preservation. Run the full gate next.
