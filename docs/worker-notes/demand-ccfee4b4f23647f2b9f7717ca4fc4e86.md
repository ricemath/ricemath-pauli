Plan: add the calls of 28 functions (text, two, circuit, synthesis) to wasm/src/lib.rs, tests, docs/wasm.md table.
- Done: wasm calls 3,18-20,24,25,30-32,42-60 (5 new numbers 56-60 for the sqrt_xx_dag/yy/zz calls); wasm tests pass (8).
- Done: C exports for 9 two-qubit gates and pauli_to_z_bound (capi, header, docs/c-api.md, smoke.c); capi tests pass.
- Not done: C exports for invert_circuit, cancel_inverse_pairs, propagate_pauli(_back), pauli_to_z_circuit, parse/write sparse and reversed (need no_std slice handling).
- tools/gate.sh and the node import check were refused by the permission layer; not run.
- Release wasm build OK, 225.3K.
