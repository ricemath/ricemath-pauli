Plan: add 9 C exports (conjugate, compose, inverse, random_clifford, synthesize, parse/write pauli, parse/write tableau) to capi/src/lib.rs, each with a last `detail` argument, then unit tests.
Why: part 3 of the C library; core functions are only wrapped, with no formula in capi.
- Read capi/src/lib.rs and the core signatures. Next: insert code and tests, run cargo test -p ricemath-pauli-capi, then tools/gate.sh.
- Note: the task says buf_len 7 gives code 5 for `+iXYZI`, but L = 6 so L + 1 = 7 fits; tests use buf_len 6 for code 5 and 7 for success.
- 2026-12-03T11:04:20Z launcher: no commit for 60 s; 300 s elapsed. Files changed so far: capi/src/lib.rs, docs/worker-notes/demand-e86a453282d44e7db3cd74e44d3bd6ef.md.
- 2026-12-03T11:05:20Z launcher: no commit for 60 s; 361 s elapsed. Files changed so far: capi/src/lib.rs, docs/worker-notes/demand-e86a453282d44e7db3cd74e44d3bd6ef.md.
- 2026-12-03T11:06:20Z launcher: no commit for 60 s; 421 s elapsed. Files changed so far: capi/src/lib.rs, docs/worker-notes/demand-e86a453282d44e7db3cd74e44d3bd6ef.md.
- Done: 9 exports and tests written; capi tests pass (26) and tools/gate.sh ends with GATE GREEN. Committing.
