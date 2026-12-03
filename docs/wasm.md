# WebAssembly module and JavaScript wrapper

The workspace member `wasm/` (`ricemath-pauli-wasm`, not published) is a WebAssembly module with a plain C ABI, no wasm-bindgen.

## Status

| Part | Content | State |
|---|---|---|
| 1 | The crate, the call exports and 28 function calls | written |
| 2 | The other function calls | written (C exports: see notes) |
| 3 | The JavaScript wrapper | not started |
| 4 | The gate step with the types check and the fixture replay | not started |
| 5 | The document and the example | not started |

## Module ABI

All lists hold `f64`. A word wider than 53 bits travels as its bit pattern in one slot (`f64::from_bits`); counts are whole numbers, 0 to 16777216.
Exports (an address is a 32-bit number): `rm_pauli_wasm_args(count)` sets the argument list to `count` zeros and returns its address (0 if too large);
`rm_pauli_wasm_call(function) -> i32` returns the status; `rm_pauli_wasm_result_ptr()`, `rm_pauli_wasm_result_len()` give the result list;
`rm_pauli_wasm_error_ptr()` gives the `rm_pauli_error_detail` of the last call; `rm_pauli_wasm_function_count()`, `rm_pauli_wasm_function_name(function)`,
`rm_pauli_wasm_status_name(status)` (`bad_call` for 100) and `rm_pauli_wasm_version()` give counts and NUL-terminated text.

Call order: `args`, write the values, `call`, read the status, then the result (empty after an error) and, on a non-zero status, the detail.
Addresses stay valid until the next `args` or `call`. Status: 0, the C code of a core error (`docs/c-api.md`), or 100 (`RM_PAULI_WASM_BAD_CALL`: wrong count,
unknown or not yet added function number, list above 16777216 values, bad text).
Import: `env.rm_pauli_host_call(slot: u32, x: f64) -> f64`; a random call takes the slot in its list and calls it once per random word with `x` = 1, 2, 3, ...
Records: a Pauli string is `n, phase, x words, z words`; a tableau is `n, bit words, sign words`; text is a length, then one byte value per slot.

| No | Name | Arguments | Result |
|---|---|---|---|
| 0, 1, 2 | `words`, `tableau_bits_len`, `tableau_signs_len` | n | length |
| 7, 8 | `weight`, `support` | p | weight, qubit indices |
| 9 | `product` | a, b | Pauli |
| 10, 11 | `symplectic_inner_product`, `commutes` | a, b | 0 or 1 |
| 12 to 17, 35 to 38 | `apply_h`, `_s`, `_s_dag`, `_x`, `_y`, `_z`, `apply_sqrt_x`, `_sqrt_x_dag`, `_sqrt_y`, `_sqrt_y_dag` | t, q | tableau |
| 22 | `is_symplectic` | n, bit words | 0 or 1 |
| 26, 39 | `conjugate`, `conjugate_inverse` | t, p | Pauli |
| 27, 28 | `compose`, `inverse` | first, second / t | tableau |
| 29 | `random_clifford` | n, slot | tableau |
| 40, 41 | `random_pauli`, `random_pauli_nonidentity` | n, slot | Pauli |
| 33, 34 | `parse_tableau`, `write_tableau` | text, bits_len, signs_len / t | tableau, text bytes |
| 3, 50 | `synthesis_bound`, `pauli_to_z_bound` | n | bound |
| 18, 19, 20, 42 to 45, 56 to 60 | `apply_cx`, `_cz`, `_swap`, `_cy`, `_iswap`, `_iswap_dag`, `apply_sqrt_xx`, `_sqrt_xx_dag`, `_sqrt_yy`, `_sqrt_yy_dag`, `_sqrt_zz`, `_sqrt_zz_dag` | t, a, b | tableau |
| 24, 25 | `apply_gate`, `apply_circuit` | t, gate / t, gates | tableau |
| 30 | `synthesize` | t | gate count, gates |
| 31, 52, 54 | `parse_pauli`, `parse_pauli_sparse`, `parse_pauli_reversed` | text, (n for 52), words_len | Pauli |
| 32, 53, 55 | `write_pauli`, `write_pauli_sparse`, `write_pauli_reversed` | p | text bytes |
| 46 | `invert_circuit` | n, gates | gates |
| 47 | `cancel_inverse_pairs` | n, gates | kept count, kept gates |
| 48, 49 | `propagate_pauli`, `propagate_pauli_back` | gates, p | Pauli |
| 51 | `pauli_to_z_circuit` | p | gate count, target, gates |

A gate is three slots `kind, a, b` (kind 0 to 8: H, S, S_dag, X, Y, Z, CX, CZ, SWAP, as in `docs/c-api.md`; `b` is 0 for one-qubit gates); a gate list is a count, then the gates.
The numbers 56 to 60 are the five two-qubit calls that had no number in part 1. Other numbers give status 100.
