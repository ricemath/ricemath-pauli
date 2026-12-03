Plan: add 9 C exports (conjugate, compose, inverse, random_clifford, synthesize, parse/write pauli, parse/write tableau) to capi/src/lib.rs, each with a last `detail` argument, then unit tests.
Why: part 3 of the C library; core functions are only wrapped, with no formula in capi.
- Read capi/src/lib.rs and the core signatures. Next: insert code and tests, run cargo test -p ricemath-pauli-capi, then tools/gate.sh.
- Note: the task says buf_len 7 gives code 5 for `+iXYZI`, but L = 6 so L + 1 = 7 fits; tests use buf_len 6 for code 5 and 7 for success.
