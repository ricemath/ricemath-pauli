# Excel XLL add-in

The XLL `ricemath_pauli.xll` gives the functions of the Pauli library to Excel as user defined functions (UDFs).
It is C code over the static library of `capi/` (see [c-api.md](c-api.md)). It has its own declarations of the
Excel C API in `excel-xll/src/xll_abi.h`.

## Install

It runs in 64-bit Excel for Windows only. The 32-bit Excel and Excel for the web or for Mac cannot load an XLL.
The XLL is not signed. It is not published: no release, no download page.

Do these steps by hand on your computer.

1. Copy `ricemath_pauli.xll` to a trusted folder (a folder in File > Options > Trust Center > Trust Center
   Settings > Trusted Locations).
2. The XLL is never signed.
   A file that came from a download has the mark of the web. Right-click the file, choose Properties, tick
   **Unblock** at the bottom of the General tab, and choose OK.
3. In Excel choose File > Options > Add-ins. Under Manage choose Excel Add-ins, choose Go, then Browse, and pick
   the file.
4. Windows SmartScreen or Excel may warn that the publisher is not known, because the add-in is unsigned. Read
   the warning and continue only for a file that you built yourself or got from the maker of this library.

## Which route

Two routes give the same function names `PAULI.<ID>`:

- The Office.js add-in (`excel/`, see [excel.md](excel.md)) where it exists: Excel for the web, Mac and Windows.
- The XLL: Windows desktop only. It needs no web server and is faster on large sheets.

Load only one of them. With both loaded, the names collide.

## Functions

The XLL registers 70 UDFs. Each Excel name is `PAULI.<ID>`. The C function is the `rm_pauli_` function of
the table, in `capi/include/ricemath_pauli.h`.

Argument rules:

- `n` counts qubits (bits for `WORDS`); `q`, `a` and `b` of a gate are zero-based qubit indices. `bytes` counts
  characters. `words` counts 64-bit words.
- A Pauli string is a range with `n` and the phase (modulo 4) in the first row, then the x words and the z words.
  A tableau is a range of `n`, then `4*n*ceil(n/64)` bit words, then `ceil(2*n/64)` sign words. A word above 2^53 is written as an unsigned decimal text, because an
  Excel number holds 53 bits exactly.
- Letter numbers: `I` 0, `X` 1, `Y` 2, `Z` 3. Gate numbers: `H` 0, `S` 1, `S_DAG` 2, `X` 3, `Y` 4, `Z` 5,
  `CX` 6, `CZ` 7, `SWAP` 8 (the other gates have dedicated functions). The maximum is 16384 qubits.
- The argument names are the names of the registration: `p` Pauli string, `t` tableau, `a`, `b` operands,
  `out` and `work` storage ranges, `s` text, `x` and `z` word ranges, `gates` a range of gate triples
  (number, a, b). Storage ranges supply capacity; results spill into new cells. `bytes` includes the terminating
  zero byte; writer results contain at most 32767 characters. Gate outputs flatten triples; synthesis prefixes
  the count, and `PAULI_TO_Z_CIRCUIT` prefixes count and target qubit.

| Excel name | Arguments | C function |
| --- | --- | --- |
| `PAULI.VERSION` | none | `rm_pauli_version` |
| `PAULI.WORDS` | n | `rm_pauli_words` |
| `PAULI.WEIGHT` | p | `rm_pauli_weight` |
| `PAULI.SUPPORT` | p | `rm_pauli_support` |
| `PAULI.PRODUCT` | a, b, out | `rm_pauli_product` |
| `PAULI.TABLEAU_BITS_LEN` | n | `rm_pauli_tableau_bits_len` |
| `PAULI.TABLEAU_SIGNS_LEN` | n | `rm_pauli_tableau_signs_len` |
| `PAULI.SYNTHESIS_BOUND` | n | `rm_pauli_synthesis_bound` |
| `PAULI.PAULI_TO_Z_BOUND` | n | `rm_pauli_pauli_to_z_bound` |
| `PAULI.SYMPLECTIC_INNER_PRODUCT` | a, b | `rm_pauli_symplectic_inner_product` |
| `PAULI.COMMUTES` | a, b | `rm_pauli_commutes` |
| `PAULI.IS_SYMPLECTIC` | n, bits | `rm_pauli_is_symplectic` |
| `PAULI.CONJUGATE` | a, b, out | `rm_pauli_conjugate` |
| `PAULI.COMPOSE` | a, b, out | `rm_pauli_compose` |
| `PAULI.INVERSE` | t, out | `rm_pauli_inverse` |
| `PAULI.CONJUGATE_INVERSE` | t, p, out, work | `rm_pauli_conjugate_inverse` |
| `PAULI.APPLY_H` | t, q | `rm_pauli_apply_h` |
| `PAULI.APPLY_S` | t, q | `rm_pauli_apply_s` |
| `PAULI.APPLY_S_DAG` | t, q | `rm_pauli_apply_s_dag` |
| `PAULI.APPLY_X` | t, q | `rm_pauli_apply_x` |
| `PAULI.APPLY_Y` | t, q | `rm_pauli_apply_y` |
| `PAULI.APPLY_Z` | t, q | `rm_pauli_apply_z` |
| `PAULI.APPLY_SQRT_X` | t, q | `rm_pauli_apply_sqrt_x` |
| `PAULI.APPLY_SQRT_X_DAG` | t, q | `rm_pauli_apply_sqrt_x_dag` |
| `PAULI.APPLY_SQRT_Y` | t, q | `rm_pauli_apply_sqrt_y` |
| `PAULI.APPLY_SQRT_Y_DAG` | t, q | `rm_pauli_apply_sqrt_y_dag` |
| `PAULI.APPLY_CX` | t, a, b | `rm_pauli_apply_cx` |
| `PAULI.APPLY_CZ` | t, a, b | `rm_pauli_apply_cz` |
| `PAULI.APPLY_SWAP` | t, a, b | `rm_pauli_apply_swap` |
| `PAULI.APPLY_CY` | t, a, b | `rm_pauli_apply_cy` |
| `PAULI.APPLY_ISWAP` | t, a, b | `rm_pauli_apply_iswap` |
| `PAULI.APPLY_ISWAP_DAG` | t, a, b | `rm_pauli_apply_iswap_dag` |
| `PAULI.APPLY_SQRT_XX` | t, a, b | `rm_pauli_apply_sqrt_xx` |
| `PAULI.APPLY_SQRT_XX_DAG` | t, a, b | `rm_pauli_apply_sqrt_xx_dag` |
| `PAULI.APPLY_SQRT_YY` | t, a, b | `rm_pauli_apply_sqrt_yy` |
| `PAULI.APPLY_SQRT_YY_DAG` | t, a, b | `rm_pauli_apply_sqrt_yy_dag` |
| `PAULI.APPLY_SQRT_ZZ` | t, a, b | `rm_pauli_apply_sqrt_zz` |
| `PAULI.APPLY_SQRT_ZZ_DAG` | t, a, b | `rm_pauli_apply_sqrt_zz_dag` |
| `PAULI.PARSE_PAULI` | s, x, z | `rm_pauli_parse_pauli` |
| `PAULI.PARSE_PAULI_REVERSED` | s, x, z | `rm_pauli_parse_pauli_reversed` |
| `PAULI.PARSE_PAULI_SPARSE` | s, n, x, z | `rm_pauli_parse_pauli_sparse` |
| `PAULI.PARSE_TABLEAU` | s, bits, signs | `rm_pauli_parse_tableau` |
| `PAULI.WRITE_PAULI` | p, bytes | `rm_pauli_write_pauli` |
| `PAULI.WRITE_PAULI_SPARSE` | p, bytes | `rm_pauli_write_pauli_sparse` |
| `PAULI.WRITE_PAULI_REVERSED` | p, bytes | `rm_pauli_write_pauli_reversed` |
| `PAULI.WRITE_TABLEAU` | p, bytes | `rm_pauli_write_tableau` |
| `PAULI.APPLY_GATE` | a, b | `rm_pauli_apply_gate` |
| `PAULI.APPLY_CIRCUIT` | a, b | `rm_pauli_apply_circuit` |
| `PAULI.PROPAGATE_PAULI` | a, b | `rm_pauli_propagate_pauli` |
| `PAULI.PROPAGATE_PAULI_BACK` | a, b | `rm_pauli_propagate_pauli_back` |
| `PAULI.INVERT_CIRCUIT` | n, gates, out | `rm_pauli_invert_circuit` |
| `PAULI.CANCEL_INVERSE_PAIRS` | n, gates | `rm_pauli_cancel_inverse_pairs` |
| `PAULI.SYNTHESIZE` | t, work, gates | `rm_pauli_synthesize` |
| `PAULI.PAULI_TO_Z_CIRCUIT` | p, gates | `rm_pauli_pauli_to_z_circuit` |
| `PAULI.TABLEAU_IDENTITY` | n | `rm_pauli_tableau_identity` |
| `PAULI.TABLEAU_ROW` | t, r | `rm_pauli_tableau_row` |
| `PAULI.SET_LETTER` | p, q, letter | `rm_pauli_set_letter` |
| `PAULI.MEASURE_Z` | t, q, bit | `rm_pauli_measure_z` |
| `PAULI.RESET_Z` | t, q, bit | `rm_pauli_reset_z` |
| `PAULI.MEASURE_PAULI` | t, p, bit | `rm_pauli_measure_pauli` |
| `PAULI.EXPECTATION` | t, p | `rm_pauli_expectation` |
| `PAULI.STABILIZER_CANONICAL_FORM` | t | `rm_pauli_stabilizer_canonical_form` |
| `PAULI.STATES_EQUAL` | a, b | `rm_pauli_states_equal` |
| `PAULI.IDENTITY` | n | `rm_pauli_identity` |
| `PAULI.LETTER` | p, q | `rm_pauli_letter` |
| `PAULI.ZERO_STATE` | n | `rm_pauli_zero_state` |
| `PAULI.STATE_WORK_LEN` | n | `rm_pauli_state_work_len` |
| `PAULI.CANONICAL_ROWS_LEN` | n | `rm_pauli_canonical_rows_len` |
| `PAULI.STATE_APPLY_GATE` | a, b | `rm_pauli_state_apply_gate` |
| `PAULI.STATE_APPLY_CIRCUIT` | a, b | `rm_pauli_state_apply_circuit` |

### State and element functions

These nine functions use the same range layout as the other functions: a Pauli string is `n, phase, x words, z words`, and a tableau or a stabilizer state is `n, bit words, sign words`.

- `PAULI.TABLEAU_IDENTITY(n)` gives the identity tableau of `n` qubits.
- `PAULI.TABLEAU_ROW(t, r)` gives row `r` (zero-based) as a Pauli range.
- `PAULI.SET_LETTER(p, q, letter)` gives the Pauli range with the letter at qubit `q` set. Letters are 0 for I, 1 for X, 2 for Y and 3 for Z.
- `PAULI.MEASURE_Z(t, q, bit)`, `PAULI.RESET_Z(t, q, bit)` and `PAULI.MEASURE_PAULI(t, p, bit)` give one row: the outcome, the random flag, then the new state as a tableau range. `bit` (0 or 1) is the choice for a random outcome. The function makes its own work memory, so you pass no work range.
- `PAULI.EXPECTATION(t, p)` gives 1, -1 or 0.
- `PAULI.STABILIZER_CANONICAL_FORM(t)` gives the row words of the unique stabilizer form, then its sign words.
- `PAULI.STATES_EQUAL(a, b)` gives 1 when the two states are equal, else 0.

`PAULI.IDENTITY(n)` gives the identity Pauli string, `PAULI.LETTER(p, q)` gives the letter at qubit `q` (0 to 3), `PAULI.ZERO_STATE(n)` gives the all-0 state, `PAULI.STATE_WORK_LEN(n)` and `PAULI.CANONICAL_ROWS_LEN(n)` give word counts, and `PAULI.STATE_APPLY_GATE(a, b)` and `PAULI.STATE_APPLY_CIRCUIT(a, b)` apply gates to a state (a gate is `kind, a, b`).

`PAULI.VERSION()` returns the version of the C library loaded by the XLL as text. It takes no arguments.

These functions are not in the add-in, each with its reason: `error_kind` and `error_kind_name` are represented by Excel errors `#NUM!` or `#VALUE!`; `random_clifford`, `random_pauli` and `random_pauli_nonidentity` take a random source callback, and a worksheet function cannot pass one.

An invalid input gives `#NUM!`, as for the other functions. The C library has no form with an uncertainty for these functions, so no `_U` form exists: all results are exact.

## Errors

- `#NUM!`: the input is invalid (the C error `invalid_input`): for example a negative size, a count above the
  maximum, a word that is not an exact integer, or an identity string for a function that needs a letter.
- `#VALUE!`: every other C error (size mismatch, not symplectic, parse error, buffer too small).

## Example

A range is written `{n,phase;x,z}`, with rows split by `;`.

<!-- expected output of the XLL harness example -->
```text
PAULI.TABLEAU_BITS_LEN(2) = 8
PAULI.WEIGHT({2,0;1,2}) = 2
PAULI.APPLY_H({1,1,0,0,1,0},0) = 1,0,1,1,0,0
PAULI.WORDS(-1) = #NUM!
```

## Technical notes

The build runs on Linux with mingw-w64 and tests the XLL under wine. Tests did not run in a real Excel.

`xll_replay` cannot replay these nine functions from the fixture results, because that file has no row for them; the harness (`excel-xll/tests/states.c`) compares each one with the C library instead.

### The declarations

`xll_abi.h` holds our own text for the facts of the public Excel C API reference: the value type, the type
and error numbers, the callback and the registration call. No Microsoft SDK file is in the tree or fetched, and
the `XLCALL.H` of the SDK is never copied. The reason is the licence of that file: the own text keeps the tree
free of it. Static size checks pin the layout: the value has 32 bytes, the type field is at byte 24, and a
pointer has 8 bytes.

### Build

The gate builds the XLL with `-Werror` and the gcc flags of `tools/gate.sh` (step "XLL: cross build"):

```text
cargo build --offline --locked --release --target x86_64-pc-windows-gnu -p ricemath-pauli-capi
x86_64-w64-mingw32-gcc <flags> -shared excel-xll/src/xll.c <static library> -o target/xll/ricemath_pauli.xll
```

The output is `target/xll/ricemath_pauli.xll`. Run `tools/gate.sh` to build and test it. Needs mingw-w64 and the
Rust target `x86_64-pc-windows-gnu`; without them the XLL steps print `SKIPPED`.

### Lint and tests

- gcc flags: `-std=c11 -O2 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow
  -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference
  -Wdouble-promotion -Wvla`.
- `clang-tidy` with `excel-xll/.clang-tidy`, and `cppcheck --platform=win64`. A lint exception is written as
  `// NOLINT(<check>): <reason>` or `// cppcheck-suppress <id> ; <reason>`.
- The harness `excel-xll/tests/harness.c` loads the XLL under wine, checks the registration of each UDF,
  replays every fixture row (`excel-xll/tests/replay.c`) and checks this document (`excel-xll/tests/docs.c`):
  every Excel id is named, and the example output below equals the output of the XLL. It prints the first
  differing line.
- The wine prefix is `target/xll/wine`. The gate sets `WINEDEBUG=-all` and
  `WINEDLLOVERRIDES="mscoree,mshtml="`, so wine does not ask for the .NET or the browser components.
- The exception syntax: the C code does not use exceptions. The harness is a plain C program; Windows structured
  exception handling is not used.

The harness prints three UDF results of different modules and one `#NUM!` case, numbers with 12 significant
digits.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-pauli/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-pauli/blob/main/LICENSE-APACHE), at your option.
