# WebAssembly module and JavaScript wrapper

The workspace member `wasm/` (`ricemath-pauli-wasm`, not published) builds a WebAssembly module with a plain C ABI and
no wasm-bindgen. It calls the core crate and uses the error detail of the C library `capi/`.

## Status

| Part | Content | State |
|---|---|---|
| 1 | The crate, the call exports and 28 function calls | written |
| 2 | The other function calls | not started |
| 3 | The JavaScript wrapper | not started |
| 4 | The gate step with the types check and the fixture replay | not started |
| 5 | The document and the example | not started |

## Module ABI

All lists hold `f64`. An integer wider than 53 bits (a Pauli or tableau word) travels as its bit pattern in one slot
(`f64::from_bits`); the wrapper gives a `BigInt`. Counts and indices are plain numbers (whole, 0 to 16777216).

Exports; an address is a 32-bit number in the module memory:

| Export | Meaning |
|---|---|
| `rm_pauli_wasm_args(count) -> u32` | sets the argument list to `count` zeros and returns its address; 0 if `count` is above 16777216 |
| `rm_pauli_wasm_call(function) -> i32` | runs function number `function`; returns the status |
| `rm_pauli_wasm_result_ptr()`, `rm_pauli_wasm_result_len()` | address and length (values) of the result list |
| `rm_pauli_wasm_error_ptr()` | address of the `rm_pauli_error_detail` struct of the last call |
| `rm_pauli_wasm_function_count()`, `rm_pauli_wasm_function_name(function)` | number of functions; NUL-terminated name, 0 if unknown |
| `rm_pauli_wasm_status_name(status)` | NUL-terminated status name; `bad_call` for 100 |
| `rm_pauli_wasm_version()` | NUL-terminated version text |

Call order: `args(count)`, write the argument values at the address, `call(function)`, read the status, then read
`result_len` values at `result_ptr` (empty after an error) and, on a non-zero status, the detail at `error_ptr`. The
addresses stay valid until the next `args` or `call`.

Status: 0, the C code of a core error (see `docs/c-api.md`), or `RM_PAULI_WASM_BAD_CALL` = 100 (wrong count, unknown or
not yet added function number, list above 16777216 values, bad text). The detail field `code` equals the status.

Import: one host function, `env.rm_pauli_host_call(slot: u32, x: f64) -> f64`. A random call (`random_clifford`,
`random_pauli`, `random_pauli_nonidentity`) takes the slot number in its argument list and calls the import once per
random word with `x` = 1, 2, 3, ...; the bit pattern of the returned number is the word.

Record layout: a Pauli string is `n, phase, x words (words(n)), z words (words(n))`; a tableau is `n, bit words
(tableau_bits_len(n)), sign words (tableau_signs_len(n))`. Text is a length, then one byte value per slot.

Function numbers (the order of the export lines of `capi/`; later numbers are for part 2):

| No | Name | Arguments | Result |
|---|---|---|---|
| 0 | `words` | n | words |
| 1, 2 | `tableau_bits_len`, `tableau_signs_len` | n | length |
| 7 | `weight` | p | weight |
| 8 | `support` | p | qubit indices |
| 9 | `product` | a, b | Pauli |
| 10 | `symplectic_inner_product` | a, b | 0 or 1 |
| 11 | `commutes` | a, b | 0 or 1 |
| 12 to 17 | `apply_h`, `_s`, `_s_dag`, `_x`, `_y`, `_z` | t, q | tableau |
| 22 | `is_symplectic` | n, bit words | 0 or 1 |
| 26 | `conjugate` | t, p | Pauli |
| 27 | `compose` | first, second | tableau |
| 28 | `inverse` | t | tableau |
| 29 | `random_clifford` | n, slot | tableau |
| 33 | `parse_tableau` | text length, text, bits_len, signs_len | tableau |
| 34 | `write_tableau` | t | text bytes |
| 35 to 38 | `apply_sqrt_x`, `_sqrt_x_dag`, `_sqrt_y`, `_sqrt_y_dag` | t, q | tableau |
| 39 | `conjugate_inverse` | t, p | Pauli |
| 40, 41 | `random_pauli`, `random_pauli_nonidentity` | n, slot | Pauli |

Numbers 3 to 6, 18 to 21, 23 to 25, 30, 31, 32 and 42 to 55 give status 100 until part 2.
