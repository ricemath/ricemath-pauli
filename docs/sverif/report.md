# SVERIF report: check of release 0.1 against docs/sverif/dod.md

Base commit: 6e1d32a (dod.md) with head of this row. Date 2026-12-06. Time limit of the run: 40 minutes; the run could not read every statement.

## Statements

| Id | Result | Evidence |
|---|---|---|
| D1.1 | yes | src/lib.rs pub use lines list all 30 root functions |
| D1.2 | yes | src/lib.rs pub use; MAX_QUBITS asserted 16384 in tests/sverif.rs qubit_range_ends |
| D1.3 | SKIPPED | not checked in this run (time limit); see F2 |
| D1.4 | SKIPPED | not checked in this run (time limit); see F2 |
| D1.5 | yes | src/lib.rs has 12 `pub mod` lines for the named modules |
| D1.6 | SKIPPED | not checked in this run (time limit); see F2 |
| D1.7 | SKIPPED | not checked in this run (time limit); see F2 |
| D1.8 | SKIPPED | not checked in this run (time limit); see F2 |
| D1.9 | SKIPPED | not checked in this run (time limit); see F2 |
| D1.10 | SKIPPED | not checked in this run (time limit); see F2 |
| D1.11 | yes | grep -rnE 'todo!|unimplemented!|panic!' src/ found no stub |
| D1.12 | SKIPPED | not checked in this run (time limit); see F2 |
| D1.13 | yes | tests/sverif.rs qubit_range_ends: tableau_bits_len, tableau_signs_len, synthesis_bound formulas |
| D1.14 | SKIPPED | not checked in this run (time limit); see F2 |
| D1.15 | SKIPPED | not checked in this run (time limit); see F2 |
| D2.1 | SKIPPED | not checked in this run (time limit); see F2 |
| D2.2 | yes | tests/sverif.rs fresh_product, 36 new points, text equal |
| D2.3 | SKIPPED | not checked in this run (time limit); see F2 |
| D2.4 | yes | fresh_commutes_symplectic_weight, 36 new points |
| D2.5 | yes | fresh_commutes_symplectic_weight (weight), 36 new points |
| D2.6 | SKIPPED | not checked in this run (time limit); see F2 |
| D2.7 | SKIPPED | not checked in this run (time limit); see F2 |
| D2.8 | SKIPPED | not checked in this run (time limit); see F2 |
| D2.9 | yes | fresh_conjugate_compose_inverse, 32 new points up to 65 qubits |
| D2.10 | SKIPPED | not checked in this run (time limit); see F2 |
| D2.11 | yes | fresh_conjugate_compose_inverse (compose), 32 new points |
| D2.12 | yes | fresh_conjugate_compose_inverse (inverse), 32 new points |
| D2.13 | SKIPPED | not checked in this run (time limit); see F2 |
| D2.14 | SKIPPED | not checked in this run (time limit); see F2 |
| D2.15 | SKIPPED | not checked in this run (time limit); see F2 |
| D2.16 | SKIPPED | not checked in this run (time limit); see F2 |
| D2.17 | SKIPPED | not checked in this run (time limit); see F2 |
| D2.18 | SKIPPED | not checked in this run (time limit); see F2 |
| D2.19 | SKIPPED | not checked in this run (time limit); see F2 |
| D2.20 | SKIPPED | not checked in this run (time limit); see F2 |
| D2.21 | SKIPPED | not checked in this run (time limit); see F2 |
| D2.22 | SKIPPED | not checked in this run (time limit); see F2 |
| D2.23 | SKIPPED | not checked in this run (time limit); see F2 |
| D2.24 | SKIPPED | not checked in this run (time limit); see F2 |
| D2.25 | SKIPPED | not checked in this run (time limit); see F2 |
| D2.26 | SKIPPED | not checked in this run (time limit); see F2 |
| D2.27 | SKIPPED | not checked in this run (time limit); see F2 |
| D2.28 | SKIPPED | not checked in this run (time limit); see F2 |
| D2.29 | SKIPPED | not checked in this run (time limit); see F2 |
| D3.1 | yes | qubit_range_ends: n 0 and 16385 give InvalidInput, 16384 works |
| D3.2 | SKIPPED | not checked in this run (time limit); see F2 |
| D3.3 | yes | pauli_bits_above_n_and_slice_sizes |
| D3.4 | yes | pauli_bits_above_n_and_slice_sizes: SizeMismatch or InvalidInput, no panic |
| D3.5 | yes | different_n_is_size_mismatch |
| D3.6 | SKIPPED | not checked in this run (time limit); see F2 |
| D3.7 | yes | bad_gate_changes_nothing: q>=n and 1<<40 give InvalidInput, table unchanged |
| D3.8 | yes | bad_gate_changes_nothing for CX, CZ, SWAP with equal or bad indices (the 9 gates only; other two-qubit gates not checked) |
| D3.9 | yes | bad_gate_changes_nothing: bad gate in the middle changes nothing |
| D3.10 | SKIPPED | not checked in this run (time limit); see F2 |
| D3.11 | SKIPPED | not checked in this run (time limit); see F2 |
| D3.12 | SKIPPED | not checked in this run (time limit); see F2 |
| D3.13 | SKIPPED | not checked in this run (time limit); see F2 |
| D3.14 | yes | bad_gate_changes_nothing, qubit_range_ends |
| D3.15 | SKIPPED | not checked in this run (time limit); see F2 |
| D3.16 | yes | parse_error_positions_and_bad_texts, tableau_new_rejects_non_symplectic |
| D3.17 | yes | parse_error_positions_and_bad_texts: positions 1, 2, 3 |
| D3.18 | SKIPPED | not checked in this run (time limit); see F2 |
| D3.19 | SKIPPED | not checked in this run (time limit); see F2 |
| D3.20 | SKIPPED | not checked in this run (time limit); see F2 |
| D3.21 | SKIPPED | not checked in this run (time limit); see F2 |
| D3.22 | SKIPPED | not checked in this run (time limit); see F2 |
| D3.23 | SKIPPED | not checked in this run (time limit); see F2 |
| D3.24 | SKIPPED | not checked in this run (time limit); see F2 |
| D3.25 | yes | bad_gate_changes_nothing: apply_circuit with an empty list |
| D3.26 | SKIPPED | not checked in this run (time limit); see F2 |
| D4.1 | SKIPPED | not checked in this run (time limit); see F2 |
| D4.2 | SKIPPED | not checked in this run (time limit); see F2 |
| D4.3 | SKIPPED | not checked in this run (time limit); see F2 |
| D4.4 | SKIPPED | not checked in this run (time limit); see F2 |
| D4.5 | SKIPPED | not checked in this run (time limit); see F2 |
| D4.6 | SKIPPED | not checked in this run (time limit); see F2 |
| D4.7 | SKIPPED | not checked in this run (time limit); see F2 |
| D4.8 | SKIPPED | not checked in this run (time limit); see F2 |
| D4.9 | SKIPPED | not checked in this run (time limit); see F2 |
| D4.10 | SKIPPED | not checked in this run (time limit); see F2 |
| D4.11 | SKIPPED | not checked in this run (time limit); see F2 |
| D4.12 | SKIPPED | not checked in this run (time limit); see F2 |
| D4.13 | SKIPPED | not checked in this run (time limit); see F2 |
| D4.14 | SKIPPED | not checked in this run (time limit); see F2 |
| D4.15 | SKIPPED | not checked in this run (time limit); see F2 |
| D4.16 | SKIPPED | not checked in this run (time limit); see F2 |
| D5.1 | SKIPPED | not checked in this run (time limit); see F2 |
| D5.2 | SKIPPED | not checked in this run (time limit); see F2 |
| D5.3 | SKIPPED | not checked in this run (time limit); see F2 |
| D5.4 | SKIPPED | not checked in this run (time limit); see F2 |
| D5.5 | SKIPPED | not checked in this run (time limit); see F2 |
| D5.6 | SKIPPED | not checked in this run (time limit); see F2 |
| D5.7 | SKIPPED | not checked in this run (time limit); see F2 |
| D5.8 | SKIPPED | not checked in this run (time limit); see F2 |
| D5.9 | SKIPPED | not checked in this run (time limit); see F2 |
| D5.10 | SKIPPED | not checked in this run (time limit); see F2 |
| D5.11 | SKIPPED | not checked in this run (time limit); see F2 |
| D5.12 | SKIPPED | not checked in this run (time limit); see F2 |
| D5.13 | SKIPPED | not checked in this run (time limit); see F2 |
| D5.14 | SKIPPED | not checked in this run (time limit); see F2 |
| D5.15 | SKIPPED | not checked in this run (time limit); see F2 |
| D5.16 | SKIPPED | not checked in this run (time limit); see F2 |
| D5.17 | SKIPPED | not checked in this run (time limit); see F2 |
| D5.18 | no | F1: python/ricemath_pauli/_functions.py has no entry for apply_circuit, apply_gate, synthesis_bound, synthesize, parse_pauli, write_pauli, apply_cx, apply_cz, apply_swap (ignored test python_surface_has_every_root_function) |
| D5.19 | SKIPPED | not checked in this run (time limit); see F2 |
| D5.20 | SKIPPED | not checked in this run (time limit); see F2 |
| D5.21 | SKIPPED | not checked in this run (time limit); see F2 |
| D5.22 | SKIPPED | not checked in this run (time limit); see F2 |
| D6.1 | yes | python3 -I tools/lint/check_fn_docs.py: public function sections complete in 15 Rust files (docs only, not each item read) |
| D6.2 | SKIPPED | not checked in this run (time limit); see F2 |
| D6.3 | SKIPPED | not checked in this run (time limit); see F2 |
| D6.4 | SKIPPED | not checked in this run (time limit); see F2 |
| D6.5 | SKIPPED | not checked in this run (time limit); see F2 |
| D6.6 | SKIPPED | not checked in this run (time limit); see F2 |
| D6.7 | SKIPPED | not checked in this run (time limit); see F2 |
| D6.8 | SKIPPED | not checked in this run (time limit); see F2 |
| D6.9 | SKIPPED | not checked in this run (time limit); see F2 |
| D6.10 | SKIPPED | not checked in this run (time limit); see F2 |
| D6.11 | SKIPPED | not checked in this run (time limit); see F2 |
| D6.12 | SKIPPED | not checked in this run (time limit); see F2 |
| D7.1 | SKIPPED | not checked in this run (time limit); see F2 |
| D7.2 | SKIPPED | not checked in this run (time limit); see F2 |
| D7.3 | SKIPPED | not checked in this run (time limit); see F2 |
| D7.4 | SKIPPED | not checked in this run (time limit); see F2 |
| D7.5 | SKIPPED | not checked in this run (time limit); see F2 |
| D7.6 | SKIPPED | not checked in this run (time limit); see F2 |
| D7.7 | SKIPPED | not checked in this run (time limit); see F2 |
| D7.8 | SKIPPED | not checked in this run (time limit); see F2 |
| D7.9 | SKIPPED | not checked in this run (time limit); see F2 |
| D7.10 | SKIPPED | not checked in this run (time limit); see F2 |
| D7.11 | SKIPPED | not checked in this run (time limit); see F2 |
| D7.12 | SKIPPED | not checked in this run (time limit); see F2 |
| D7.13 | SKIPPED | not checked in this run (time limit); see F2 |

## Findings

### F1 (grade C), statement D5.18: the Python surface lacks 9 root functions
Proof: `grep -c '"apply_circuit"' python/ricemath_pauli/_functions.py` prints 0, as for apply_gate, synthesis_bound, synthesize, parse_pauli, write_pauli, apply_cx, apply_cz, apply_swap. The C header declares them (rm_pauli_<name>).
Ignored test: `python_surface_has_every_root_function` in tests/sverif.rs. Output of `cargo test --offline --test sverif -- --ignored`:
```
missing in python: ["apply_circuit", "apply_gate", "synthesis_bound", "synthesize", "parse_pauli", "write_pauli", "apply_cx", "apply_cz", "apply_swap"]
test result: FAILED. 0 passed; 1 failed; 0 ignored
```
No open binding row was looked up in the task service; the Python ctypes surface is present on the base, so the gap is a finding.

### F2 (grade B), SKIPPED statements
Every statement marked SKIPPED in the table was not checked: time limit of this run, and these tools or sources: numpy and sympy (route O, S: not installed, no download tried), mpmath (the crate has no float), upstream sources (none held, `--upstream-src` not used), `cargo public-api` (not installed), 32-bit target (D3.24, not run), wasm and Go cgo binding replays (not read). `cargo llvm-cov` is installed but was not run (coverage is not correctness evidence).
Fresh points: tools/sverif/fresh_points.py uses route M only (tools/oracle/model.py); 240 rows, none equal to a fixture input; values are exact text, so tolerance is 0 and there is no f32 or f64 twin.

## Tools missing

numpy, sympy, mpmath, cargo public-api, upstream sources, network (not tried).

## Grade

Lowest grade of the findings: C (F1).

SVERIF: C 2026-12-06 167d7f1
