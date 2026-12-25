# Pauli add-ins, for Excel

**Languages:** [Rust](https://github.com/ricemath/ricemath-pauli/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-pauli/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-pauli/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-pauli/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-pauli/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-pauli/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-pauli/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-pauli/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-pauli/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-pauli/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-pauli/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-pauli/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-pauli/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-pauli/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-pauli/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-pauli/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-pauli/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-pauli/blob/main/docs/pages/under-construction.md#vb)

This library helps you work with the building blocks of quantum computers.
A quantum computer has parts called qubits. A qubit is the quantum version of a bit.
Engineers must often check what a circuit of simple steps does to a qubit.
This library gives the exact answer for a large family of such circuits.
It uses only whole numbers and bits, so the answers have no rounding errors.
Researchers and software teams use it to test quantum error correction and to build simulators.

In Excel, each function is a worksheet function in the `PAULI` namespace, for example `=PAULI.WEIGHT({3,0,3,6})`.
There are two add-ins. Both give the same 53 functions with the same names. The Office add-in also has the 11 functions of stabilizer states and measurement (`ZERO_STATE` to `STATES_EQUAL`); the XLL does not have them yet:

- **Office add-in** (this page, folder `excel/`): runs in Excel for the web, for Mac and for Windows. It is made of Office.js custom functions over a WebAssembly module.
- **XLL add-in** (page [Excel XLL add-in](https://github.com/ricemath/ricemath-pauli/blob/main/docs/excel-xll.md), folder `excel-xll/`): runs in 64-bit Excel for Windows only. It needs no web server and is faster on large sheets.

Choose the Office add-in if you use Excel for the web or for Mac. Choose the XLL if you use 64-bit Excel for Windows and want speed. Load only one of them, because the names collide when both are loaded.

## Install

Neither add-in is in a package registry or in AppSource. Build and load them from a checkout of the repository. Excel itself needs a version that supports custom functions with a shared runtime (Office add-in) or 64-bit Excel for Windows (XLL).

**Office add-in** (the steps are for the owner of the checkout; the gate does not run them):

1. Install Node 22, Rust and the wasm target. Install the target once with `rustup target add wasm32-unknown-unknown`.
2. From the repository root, build the module and the add-in:

   ```sh
   cargo build --offline --locked --release -p ricemath-pauli-wasm --target wasm32-unknown-unknown
   mkdir -p target/wasm
   cp target/wasm32-unknown-unknown/release/ricemath_pauli_wasm.wasm target/wasm/pauli.wasm
   node excel/tools/addin.mjs build target/excel/dist
   ```

3. Serve `target/excel/dist` over HTTPS on `localhost:3000`, with a locally trusted certificate. Keep its folder structure.
4. In Excel, choose **Insert > Add-ins > Upload My Add-in** and select `target/excel/dist/excel/manifest.xml`.
5. Type `=PAULI.WORDS(70)` in a cell. The result is 2. This shows that the add-in loaded.

**XLL add-in:** build `target/xll/ricemath_pauli.xll` with mingw-w64 (steps in the [XLL page](https://github.com/ricemath/ricemath-pauli/blob/main/docs/excel-xll.md)). Copy it to a trusted folder. In Excel choose **File > Options > Add-ins > Manage Excel Add-ins > Go > Browse** and pick the file. The XLL is not signed, so Excel may show a warning.

There is no import line. Excel finds the functions by their names `PAULI.<NAME>`.

## Quick start

Type these formulas in cells. The block shows what Excel shows. Numbers have 12 significant digits. The last two cells show errors, with the message that you see when you hover over the cell. These formulas use English Excel separators; other locales may use other separators.

<!-- expected output of excel/examples/example.ts -->
```text
Formula | Result
=PAULI.WORDS(70) | 2.00000000000
=PAULI.WEIGHT({3,0,3,6}) | 3.00000000000
=PAULI.TABLEAU_BITS_LEN(3) | 12.0000000000
=PAULI.SYNTHESIS_BOUND(3) | 33.0000000000
=PAULI.WRITE_PAULI(PAULI.PARSE_PAULI("-XYZ",{0},{0}),"") | -XYZ
=PAULI.WORDS(-1) | #NUM!: invalid_input (n): invalid integer or Pauli range
=PAULI.PARSE_PAULI("?",{0},{0}) | #VALUE!: parse: a Pauli string starts with a sign or a letter I, X, Y or Z
```

## Functions

Every name below starts with `PAULI.`. The index links to the section of each function.

| Function | What it does |
|---|---|
| [`WORDS`](#words) | Tells you how many 64-bit blocks you need to hold one bit for each of `n` qubits. |
| [`WEIGHT`](#weight) | Tells you how many qubits a Pauli string changes. |
| [`SUPPORT`](#support) | Gives you the list of qubits that a Pauli string changes. |
| [`PRODUCT`](#product) | Multiplies two Pauli strings and gives the exact phase of the result. |
| [`SYMPLECTIC_INNER_PRODUCT`](#symplectic_inner_product) | Gives 0 when two Pauli strings commute and 1 when they anticommute. |
| [`COMMUTES`](#commutes) | Tells you if two Pauli strings can swap places without a sign change. |
| [`TABLEAU_BITS_LEN`](#tableau_bits_len) | Tells you how long the `bits` storage of a tableau must be. |
| [`TABLEAU_SIGNS_LEN`](#tableau_signs_len) | Tells you how long the `signs` storage of a tableau must be. |
| [`IS_SYMPLECTIC`](#is_symplectic) | Tells you if the bits of a table can come from a real Clifford operation. |
| [`APPLY_H`](#apply_h) | Adds the Hadamard gate to a tableau. |
| [`APPLY_S`](#apply_s) | Adds the phase gate S to a tableau. |
| [`APPLY_S_DAG`](#apply_s_dag) | Adds the gate that undoes S. |
| [`APPLY_X`](#apply_x) | Adds the Pauli `X` gate, the bit flip, to a tableau. |
| [`APPLY_Y`](#apply_y) | Adds the Pauli `Y` gate to a tableau. |
| [`APPLY_Z`](#apply_z) | Adds the Pauli `Z` gate, the phase flip, to a tableau. |
| [`APPLY_SQRT_X`](#apply_sqrt_x) | Adds the square root of the Pauli `X` gate to a tableau. |
| [`APPLY_SQRT_X_DAG`](#apply_sqrt_x_dag) | Adds the gate that undoes the square root of `X`. |
| [`APPLY_SQRT_Y`](#apply_sqrt_y) | Adds the square root of the Pauli `Y` gate to a tableau. |
| [`APPLY_SQRT_Y_DAG`](#apply_sqrt_y_dag) | Adds the gate that undoes the square root of `Y`. |
| [`CONJUGATE`](#conjugate) | Tells you what a Clifford operation does to a Pauli string. |
| [`CONJUGATE_INVERSE`](#conjugate_inverse) | Tells you what the inverse of a Clifford operation does to a Pauli string. |
| [`COMPOSE`](#compose) | Joins two Clifford operations into one. |
| [`INVERSE`](#inverse) | Gives the operation that undoes a Clifford operation. |
| [`PARSE_TABLEAU`](#parse_tableau) | Reads a Clifford operation from text such as `+Z,+X`. |
| [`PARSE_PAULI`](#parse_pauli) | Reads a Pauli string from text such as `-XZI`. |
| [`PARSE_PAULI_SPARSE`](#parse_pauli_sparse) | Reads a Pauli string from sparse text such as `+X0*Z2`. |
| [`WRITE_TABLEAU`](#write_tableau) | Writes a tableau as text. |
| [`WRITE_PAULI`](#write_pauli) | Writes a Pauli string as text, such as `+iXYZI`. |
| [`WRITE_PAULI_SPARSE`](#write_pauli_sparse) | Writes a Pauli string as sparse text such as `+X0*Z2`. |
| [`APPLY_CX`](#apply_cx) | Adds the controlled-NOT gate. |
| [`APPLY_CZ`](#apply_cz) | Adds the controlled-Z gate. |
| [`APPLY_SWAP`](#apply_swap) | Adds a swap of two qubits. |
| [`APPLY_CY`](#apply_cy) | Adds the controlled-Y gate. |
| [`APPLY_ISWAP`](#apply_iswap) | Adds the iSWAP gate. |
| [`APPLY_ISWAP_DAG`](#apply_iswap_dag) | Adds the gate that undoes iSWAP. |
| [`APPLY_SQRT_XX`](#apply_sqrt_xx) | Adds the square root of the two-qubit `XX` gate to a tableau. |
| [`APPLY_SQRT_XX_DAG`](#apply_sqrt_xx_dag) | Adds the gate that undoes the square root of `XX`. |
| [`APPLY_SQRT_YY`](#apply_sqrt_yy) | Adds the square root of the two-qubit `YY` gate to a tableau. |
| [`APPLY_SQRT_YY_DAG`](#apply_sqrt_yy_dag) | Adds the gate that undoes the square root of `YY`. |
| [`APPLY_SQRT_ZZ`](#apply_sqrt_zz) | Adds the square root of the two-qubit `ZZ` gate to a tableau. |
| [`APPLY_SQRT_ZZ_DAG`](#apply_sqrt_zz_dag) | Adds the gate that undoes the square root of `ZZ`. |
| [`PARSE_PAULI_REVERSED`](#parse_pauli_reversed) | Reads a Pauli string from text in which qubit 0 is the last letter, such as `+ZYX`. |
| [`WRITE_PAULI_REVERSED`](#write_pauli_reversed) | Writes a Pauli string as text in which qubit 0 is the last letter. |
| [`APPLY_GATE`](#apply_gate) | Adds one gate of any kind to a tableau. |
| [`APPLY_CIRCUIT`](#apply_circuit) | Adds a whole list of gates to a tableau. |
| [`INVERT_CIRCUIT`](#invert_circuit) | Gives the circuit that undoes a list of gates. |
| [`CANCEL_INVERSE_PAIRS`](#cancel_inverse_pairs) | Removes pairs of gates that undo each other, such as two `H` gates in a row on the same qubit. |
| [`PROPAGATE_PAULI`](#propagate_pauli) | Tells you what a circuit of gates does to a Pauli string. |
| [`PROPAGATE_PAULI_BACK`](#propagate_pauli_back) | Tells you what the inverse of a circuit does to a Pauli string. |
| [`SYNTHESIS_BOUND`](#synthesis_bound) | Tells you how many gates you must make room for before you ask for a circuit. |
| [`PAULI_TO_Z_BOUND`](#pauli_to_z_bound) | Tells you how many gates you must make room for before you ask for a circuit that maps a Pauli string to `Z`. |
| [`SYNTHESIZE`](#synthesize) | Builds a circuit of gates for a Clifford operation that you have as a tableau. |
| [`PAULI_TO_Z_CIRCUIT`](#pauli_to_z_circuit) | Builds a circuit of gates that turns a Pauli string with weight 1 or more into `Z` on one qubit. |
<<<<<<< HEAD
| [`STATE_WORK_LEN`](#state_work_len) | Tells how many words of work memory the measurement functions need (`4 words(n)`). |
| [`CANONICAL_ROWS_LEN`](#canonical_rows_len) | Gives the row words of the canonical form. |
| [`ZERO_STATE`](#zero_state) | Makes the state of `n` qubits that are all `|0>`. |
| [`STATE_APPLY_GATE`](#state_apply_gate) | Runs one gate on a state. |
| [`STATE_APPLY_CIRCUIT`](#state_apply_circuit) | Runs a list of gates on a state, in time order. |
| [`EXPECTATION`](#expectation) | Gives the mean value of a Hermitian Pauli string on the state: -1, 0 or 1. The state does not change. |
| [`MEASURE_Z`](#measure_z) | Measures one qubit in the Z basis. If the result is not certain, it is the bit that you give, and the state collapses to match. |
| [`MEASURE_PAULI`](#measure_pauli) | Measures any Hermitian Pauli string (phase +1 or -1). |
| [`RESET_Z`](#reset_z) | Sets a qubit to `|0>`: it measures Z and flips the qubit if the result was -1. |
| [`STABILIZER_CANONICAL_FORM`](#stabilizer_canonical_form) | Writes a unique form of the stabilizer rows, so that equal states give equal cells. |
| [`STATES_EQUAL`](#states_equal) | Tells if two states of the same size are the same state. |
=======
| [`RANDOM_CLIFFORD`](#random_clifford) | Draws a random Clifford operation as a tableau. |
| [`RANDOM_PAULI`](#random_pauli) | Draws a random Pauli string with a sign of plus or minus. |
| [`RANDOM_PAULI_NONIDENTITY`](#random_pauli_nonidentity) | Draws a random Pauli string that is not the identity. |
>>>>>>> 2037173f5e16a775f741bad329d3bb5d56fe05f8

The three random functions draw from the random source of the browser (`crypto.getRandomValues`). They give a new result each time Excel recalculates them. Copy the result and paste it as values to keep it.

How to read the sections:

- A range is written as a block of cells or as an array constant such as `{3,0,3,6}`. Cells are read in row order.
- A Pauli range has the cells `n, phase, x words, z words`. `n` is the number of qubits (1 to 16384). `phase` is 0 to 3 and means `i` to the power `phase`. `x` and `z` have `ceil(n/64)` words each. Qubit 0 is the lowest bit. A qubit with `x` and `z` both set is `Y`.
- A tableau range has the cells `n, bit words, sign words`. It has `4*n*ceil(n/64)` bit words and `ceil(2*n/64)` sign words. The rows describe the X generators first, then the Z generators. Padding bits must be 0. Use `PARSE_TABLEAU` to build one from text.
- A gate range has triples `kind, a, b` in time order. The kinds are 0 H, 1 S, 2 SDag, 3 X, 4 Y, 5 Z, 6 CX, 7 CZ, 8 SWAP. `a` and `b` are qubit numbers from 0 to n-1. For a one-qubit gate, `b` is 0. The two qubits of a two-qubit gate differ.
- A word above 9007199254740991 (2^53 - 1) does not fit in an Excel number. Give it as digit text, up to 18446744073709551615. Results show such words as digit text.
- A storage argument (for example `out`, `work`, `bits`) is a block of cells that only gives the size. The function does not change it. The result spills into new cells. Keep the spill area empty.
- A writer argument `w` is the start of the output text. Use `""`.
- Excel uses double precision numbers only. There is no single precision version. The core library works with exact bits and whole numbers.

### `WORDS`

**In plain words:** Tells you how many 64-bit blocks you need to hold one bit for each of `n` qubits. Use it before you make storage for a Pauli string.

- **Call:** `=PAULI.WORDS(n)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | number (whole) | bits | Bit count, integer 0 to 16777216 (wrapper limit); zero is accepted. | 0 to 16777216 |

- **Result:** Word count, ceil(n / 64), in words.
- **Errors:**
  - `#NUM!`: `n` is below 0, above 16777216 or not a whole number. Give a whole number from 0 to 16777216.
- **Example:**

  ```text
  =PAULI.WORDS(70) | 2
  ```

- **Method:** It divides `n` by 64 and rounds up.

### `WEIGHT`

**In plain words:** Tells you how many qubits a Pauli string changes. Use it to measure how large an error is.

- **Call:** `=PAULI.WEIGHT(p)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | range of cells | words (no unit) | Pauli range: n (1 to 16384 qubits), phase (0 to 3), x words, z words; wide words as digit text. | n 1 to 16384; phase 0 to 3; each word 0 to 18446744073709551615 |

- **Result:** Nonidentity qubit count, from 0 to n qubits.
- **Errors:**
  - `#NUM!`: a range has the wrong shape: a count that is out of range, a phase above 3, a word that is not a whole number from 0 to 18446744073709551615, or a gate kind above 8. Correct the cells of the range.
- **Example:**

  ```text
  =PAULI.WEIGHT({3,0,3,6}) | 3
  ```

- **Method:** It counts the qubits where the `x` bit or the `z` bit is set.

### `SUPPORT`

**In plain words:** Gives you the list of qubits that a Pauli string changes. Use it to find where an error sits.

- **Call:** `=PAULI.SUPPORT(p)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | range of cells | words (no unit) | Pauli range: n (1 to 16384 qubits), phase (0 to 3), x words, z words; wide words as digit text. | n 1 to 16384; phase 0 to 3; each word 0 to 18446744073709551615 |

- **Result:** Column of zero-based qubit indices, 0 to n-1; empty for identity.
- **Errors:**
  - `#NUM!`: a range has the wrong shape: a count that is out of range, a phase above 3, a word that is not a whole number from 0 to 18446744073709551615, or a gate kind above 8. Correct the cells of the range.
- **Example:**

  ```text
  =PAULI.SUPPORT({3,0,3,6}) | [[0],[1],[2]]
  ```

- **Method:** It scans the combined `x` and `z` bits for set bits.

### `PRODUCT`

**In plain words:** Multiplies two Pauli strings and gives the exact phase of the result. Use it when you join two errors or two checks.

- **Call:** `=PAULI.PRODUCT(a, b, out)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | range of cells | words (no unit) | Pauli range: n (1 to 16384 qubits), phase (0 to 3), x words, z words; wide words as digit text. | n 1 to 16384; phase 0 to 3; each word 0 to 18446744073709551615 |
  | `b` | range of cells | words (no unit) | Pauli range with the same qubit count as a. | same qubit count as the first Pauli range |
  | `out` | range of cells | words (no unit) | Pauli range with the same qubit count as a; previous contents are replaced in the result. | same qubit count as the first Pauli range |

- **Result:** One row: n in qubits, phase modulo 4, x words, z words; integers above 2^53 as digit text.
- **Errors:**
  - `#NUM!`: a range has the wrong shape: a count that is out of range, a phase above 3, a word that is not a whole number from 0 to 18446744073709551615, or a gate kind above 8. Correct the cells of the range.
  - `#VALUE!`: two ranges have different qubit counts. Give ranges with the same `n`.
- **Example:**

  ```text
  =PAULI.WRITE_PAULI(PAULI.PRODUCT(PAULI.PARSE_PAULI("XZ",{0},{0}),PAULI.PARSE_PAULI("ZX",{0},{0}),PAULI.PARSE_PAULI("II",{0},{0})),"") | "+YY"
  ```

- **Method:** It combines the bits with exclusive or and counts the phase turns from the letters.

### `SYMPLECTIC_INNER_PRODUCT`

**In plain words:** Gives 0 when two Pauli strings commute and 1 when they anticommute. Use it when you want a number, for example to fill a matrix.

- **Call:** `=PAULI.SYMPLECTIC_INNER_PRODUCT(a, b)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | range of cells | words (no unit) | Pauli range: n in 1 to 16384 qubits, phase 0 to 3, x words, z words; wide words as digit text. | n 1 to 16384; phase 0 to 3; each word 0 to 18446744073709551615 |
  | `b` | range of cells | words (no unit) | Pauli range with the same qubit count as a. | same qubit count as the first Pauli range |

- **Result:** Binary parity, 0 or 1.
- **Errors:**
  - `#NUM!`: a range has the wrong shape: a count that is out of range, a phase above 3, a word that is not a whole number from 0 to 18446744073709551615, or a gate kind above 8. Correct the cells of the range.
  - `#VALUE!`: two ranges have different qubit counts. Give ranges with the same `n`.
- **Example:**

  ```text
  =PAULI.SYMPLECTIC_INNER_PRODUCT(PAULI.PARSE_PAULI("X",{0},{0}),PAULI.PARSE_PAULI("Z",{0},{0})) | 1
  ```

- **Method:** It takes the parity of the bits of `x_a` with `z_b` and of `z_a` with `x_b`.

### `COMMUTES`

**In plain words:** Tells you if two Pauli strings can swap places without a sign change. Use it to test if two checks can be measured together.

- **Call:** `=PAULI.COMMUTES(a, b)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | range of cells | words (no unit) | Pauli range: n in 1 to 16384 qubits, phase 0 to 3, x words, z words; wide words as digit text. | n 1 to 16384; phase 0 to 3; each word 0 to 18446744073709551615 |
  | `b` | range of cells | words (no unit) | Pauli range with the same qubit count as a. | same qubit count as the first Pauli range |

- **Result:** TRUE when the strings commute.
- **Errors:**
  - `#NUM!`: a range has the wrong shape: a count that is out of range, a phase above 3, a word that is not a whole number from 0 to 18446744073709551615, or a gate kind above 8. Correct the cells of the range.
  - `#VALUE!`: two ranges have different qubit counts. Give ranges with the same `n`.
- **Example:**

  ```text
  =PAULI.COMMUTES(PAULI.PARSE_PAULI("XX",{0},{0}),PAULI.PARSE_PAULI("ZZ",{0},{0})) | true
  ```

- **Method:** It computes the symplectic inner product and tests whether it is 0.

### `TABLEAU_BITS_LEN`

**In plain words:** Tells you how long the `bits` storage of a tableau must be. Use it before you make a tableau.

- **Call:** `=PAULI.TABLEAU_BITS_LEN(n)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | number (whole) | qubits | Qubit count, integer 1 to 16384. | 1 to 16384 |

- **Result:** Storage length in 64-bit words.
- **Errors:**
  - `#NUM!`: `n` is not a whole number from 1 to 16384. Give a whole number in that range.
- **Example:**

  ```text
  =PAULI.TABLEAU_BITS_LEN(3) | 12
  ```

- **Method:** It checks `n` and then multiplies.

### `TABLEAU_SIGNS_LEN`

**In plain words:** Tells you how long the `signs` storage of a tableau must be. There is one sign for each of the `2n` rows.

- **Call:** `=PAULI.TABLEAU_SIGNS_LEN(n)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | number (whole) | qubits | Qubit count, integer 1 to 16384. | 1 to 16384 |

- **Result:** Storage length in 64-bit words.
- **Errors:**
  - `#NUM!`: `n` is not a whole number from 1 to 16384. Give a whole number in that range.
- **Example:**

  ```text
  =PAULI.TABLEAU_SIGNS_LEN(3) | 1
  ```

- **Method:** It checks `n` and then rounds `2n` bits up to words.

### `IS_SYMPLECTIC`

**In plain words:** Tells you if the bits of a table can come from a real Clifford operation. Use it to check data that you read from a file or from a user.

- **Call:** `=PAULI.IS_SYMPLECTIC(n, bits)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | number (whole) | qubits | Qubit count, integer 1 to 16384. | 1 to 16384 |
  | `bits` | range of cells | words (no unit) | Exactly 4*n*ceil(n/64) unsigned 64-bit words, row by row. | exactly 4*n*ceil(n/64) words |

- **Result:** TRUE for symplectic rows, FALSE otherwise.
- **Errors:**
  - `#NUM!`: `n` is not a whole number from 1 to 16384. Give a whole number in that range. Or a range has the wrong shape: a count that is out of range, a phase above 3, a word that is not a whole number from 0 to 18446744073709551615, or a gate kind above 8. Correct the cells of the range.
  - `#VALUE!`: the tableau is not symplectic (it cannot come from a real Clifford operation). Check the source of the tableau.
- **Example:**

  ```text
  =PAULI.IS_SYMPLECTIC(1,{1,0,0,1}) | true
  ```

- **Method:** It checks the commutation of each pair of rows with bit operations.

### `APPLY_H`

**In plain words:** Adds the Hadamard gate to a tableau. The Hadamard gate swaps the roles of `X` and `Z` on one qubit.

- **Call:** `=PAULI.APPLY_H(t, q)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t` | range of cells | words (no unit) | Tableau range: n in 1 to 16384 qubits, bits (4*n*ceil(n/64) words), signs (ceil(2*n/64) words); wide words as digit text. | n 1 to 16384; 4*n*ceil(n/64) bit words; ceil(2*n/64) sign words; padding bits 0 |
  | `q` | number (whole) | qubit number, from 0 | Zero-based qubit index, integer 0 to n-1. | 0 to n-1 |

- **Result:** One row: n in qubits, bit words, sign words; wide words as digit text.
- **Errors:**
  - `#NUM!`: a qubit number is not a whole number, or it is not less than `n`, or the two qubit numbers are equal. Give qubit numbers from 0 to n-1 and, for two qubits, two different numbers. Or a range has the wrong shape: a count that is out of range, a phase above 3, a word that is not a whole number from 0 to 18446744073709551615, or a gate kind above 8. Correct the cells of the range.
  - `#VALUE!`: the tableau is not symplectic (it cannot come from a real Clifford operation). Check the source of the tableau.
- **Example:**

  ```text
  =PAULI.WRITE_TABLEAU(PAULI.APPLY_H(PAULI.PARSE_TABLEAU("+X,+Z",{0,0,0,0},{0}),0),"") | "+Z,+X"
  ```

- **Method:** It swaps the `x` and `z` bits of qubit `q` in each row and flips the sign when both are set.

### `APPLY_S`

**In plain words:** Adds the phase gate S to a tableau. It turns `X` into `Y` on one qubit.

- **Call:** `=PAULI.APPLY_S(t, q)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t` | range of cells | words (no unit) | Tableau range: n in 1 to 16384 qubits, bits (4*n*ceil(n/64) words), signs (ceil(2*n/64) words); wide words as digit text. | n 1 to 16384; 4*n*ceil(n/64) bit words; ceil(2*n/64) sign words; padding bits 0 |
  | `q` | number (whole) | qubit number, from 0 | Zero-based qubit index, integer 0 to n-1. | 0 to n-1 |

- **Result:** One row: n in qubits, bit words, sign words; wide words as digit text.
- **Errors:**
  - `#NUM!`: a qubit number is not a whole number, or it is not less than `n`, or the two qubit numbers are equal. Give qubit numbers from 0 to n-1 and, for two qubits, two different numbers. Or a range has the wrong shape: a count that is out of range, a phase above 3, a word that is not a whole number from 0 to 18446744073709551615, or a gate kind above 8. Correct the cells of the range.
  - `#VALUE!`: the tableau is not symplectic (it cannot come from a real Clifford operation). Check the source of the tableau.
- **Example:**

  ```text
  =PAULI.WRITE_TABLEAU(PAULI.APPLY_S(PAULI.PARSE_TABLEAU("+X,+Z",{0,0,0,0},{0}),0),"") | "+Y,+Z"
  ```

- **Method:** It adds the `x` bit to the `z` bit of qubit `q` in each row and flips the sign when both are set.

### `APPLY_S_DAG`

**In plain words:** Adds the gate that undoes S. Use it to take back an S gate.

- **Call:** `=PAULI.APPLY_S_DAG(t, q)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t` | range of cells | words (no unit) | Tableau range: n in 1 to 16384 qubits, bits (4*n*ceil(n/64) words), signs (ceil(2*n/64) words); wide words as digit text. | n 1 to 16384; 4*n*ceil(n/64) bit words; ceil(2*n/64) sign words; padding bits 0 |
  | `q` | number (whole) | qubit number, from 0 | Zero-based qubit index, integer 0 to n-1. | 0 to n-1 |

- **Result:** One row: n in qubits, bit words, sign words; wide words as digit text.
- **Errors:**
  - `#NUM!`: a qubit number is not a whole number, or it is not less than `n`, or the two qubit numbers are equal. Give qubit numbers from 0 to n-1 and, for two qubits, two different numbers. Or a range has the wrong shape: a count that is out of range, a phase above 3, a word that is not a whole number from 0 to 18446744073709551615, or a gate kind above 8. Correct the cells of the range.
  - `#VALUE!`: the tableau is not symplectic (it cannot come from a real Clifford operation). Check the source of the tableau.
- **Example:**

  ```text
  =PAULI.WRITE_TABLEAU(PAULI.APPLY_S_DAG(PAULI.PARSE_TABLEAU("+X,+Z",{0,0,0,0},{0}),0),"") | "-Y,+Z"
  ```

- **Method:** It uses the same bit change as S with the sign rule for the inverse.

### `APPLY_X`

**In plain words:** Adds the Pauli `X` gate, the bit flip, to a tableau.

- **Call:** `=PAULI.APPLY_X(t, q)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t` | range of cells | words (no unit) | Tableau range: n in 1 to 16384 qubits, bits (4*n*ceil(n/64) words), signs (ceil(2*n/64) words); wide words as digit text. | n 1 to 16384; 4*n*ceil(n/64) bit words; ceil(2*n/64) sign words; padding bits 0 |
  | `q` | number (whole) | qubit number, from 0 | Zero-based qubit index, integer 0 to n-1. | 0 to n-1 |

- **Result:** One row: n in qubits, bit words, sign words; wide words as digit text.
- **Errors:**
  - `#NUM!`: a qubit number is not a whole number, or it is not less than `n`, or the two qubit numbers are equal. Give qubit numbers from 0 to n-1 and, for two qubits, two different numbers. Or a range has the wrong shape: a count that is out of range, a phase above 3, a word that is not a whole number from 0 to 18446744073709551615, or a gate kind above 8. Correct the cells of the range.
  - `#VALUE!`: the tableau is not symplectic (it cannot come from a real Clifford operation). Check the source of the tableau.
- **Example:**

  ```text
  =PAULI.WRITE_TABLEAU(PAULI.APPLY_X(PAULI.PARSE_TABLEAU("+X,+Z",{0,0,0,0},{0}),0),"") | "+X,-Z"
  ```

- **Method:** It flips the sign of each row that has `Z` or `Y` on qubit `q`.

### `APPLY_Y`

**In plain words:** Adds the Pauli `Y` gate to a tableau.

- **Call:** `=PAULI.APPLY_Y(t, q)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t` | range of cells | words (no unit) | Tableau range: n in 1 to 16384 qubits, bits (4*n*ceil(n/64) words), signs (ceil(2*n/64) words); wide words as digit text. | n 1 to 16384; 4*n*ceil(n/64) bit words; ceil(2*n/64) sign words; padding bits 0 |
  | `q` | number (whole) | qubit number, from 0 | Zero-based qubit index, integer 0 to n-1. | 0 to n-1 |

- **Result:** One row: n in qubits, bit words, sign words; wide words as digit text.
- **Errors:**
  - `#NUM!`: a qubit number is not a whole number, or it is not less than `n`, or the two qubit numbers are equal. Give qubit numbers from 0 to n-1 and, for two qubits, two different numbers. Or a range has the wrong shape: a count that is out of range, a phase above 3, a word that is not a whole number from 0 to 18446744073709551615, or a gate kind above 8. Correct the cells of the range.
  - `#VALUE!`: the tableau is not symplectic (it cannot come from a real Clifford operation). Check the source of the tableau.
- **Example:**

  ```text
  =PAULI.WRITE_TABLEAU(PAULI.APPLY_Y(PAULI.PARSE_TABLEAU("+X,+Z",{0,0,0,0},{0}),0),"") | "-X,-Z"
  ```

- **Method:** It flips the sign of each row that has `X` or `Z` on qubit `q`.

### `APPLY_Z`

**In plain words:** Adds the Pauli `Z` gate, the phase flip, to a tableau.

- **Call:** `=PAULI.APPLY_Z(t, q)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t` | range of cells | words (no unit) | Tableau range: n in 1 to 16384 qubits, bits (4*n*ceil(n/64) words), signs (ceil(2*n/64) words); wide words as digit text. | n 1 to 16384; 4*n*ceil(n/64) bit words; ceil(2*n/64) sign words; padding bits 0 |
  | `q` | number (whole) | qubit number, from 0 | Zero-based qubit index, integer 0 to n-1. | 0 to n-1 |

- **Result:** One row: n in qubits, bit words, sign words; wide words as digit text.
- **Errors:**
  - `#NUM!`: a qubit number is not a whole number, or it is not less than `n`, or the two qubit numbers are equal. Give qubit numbers from 0 to n-1 and, for two qubits, two different numbers. Or a range has the wrong shape: a count that is out of range, a phase above 3, a word that is not a whole number from 0 to 18446744073709551615, or a gate kind above 8. Correct the cells of the range.
  - `#VALUE!`: the tableau is not symplectic (it cannot come from a real Clifford operation). Check the source of the tableau.
- **Example:**

  ```text
  =PAULI.WRITE_TABLEAU(PAULI.APPLY_Z(PAULI.PARSE_TABLEAU("+X,+Z",{0,0,0,0},{0}),0),"") | "-X,+Z"
  ```

- **Method:** It flips the sign of each row that has `X` or `Y` on qubit `q`.

### `APPLY_SQRT_X`

**In plain words:** Adds the square root of the Pauli `X` gate to a tableau. Two of these gates in a row make one `X` gate.

- **Call:** `=PAULI.APPLY_SQRT_X(t, q)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t` | range of cells | words (no unit) | Tableau range: n in 1 to 16384 qubits, bits (4*n*ceil(n/64) words), signs (ceil(2*n/64) words); wide words as digit text. | n 1 to 16384; 4*n*ceil(n/64) bit words; ceil(2*n/64) sign words; padding bits 0 |
  | `q` | number (whole) | qubit number, from 0 | Zero-based qubit index, integer 0 to n-1. | 0 to n-1 |

- **Result:** One row: n in qubits, bit words, sign words; wide words as digit text.
- **Errors:**
  - `#NUM!`: a qubit number is not a whole number, or it is not less than `n`, or the two qubit numbers are equal. Give qubit numbers from 0 to n-1 and, for two qubits, two different numbers. Or a range has the wrong shape: a count that is out of range, a phase above 3, a word that is not a whole number from 0 to 18446744073709551615, or a gate kind above 8. Correct the cells of the range.
  - `#VALUE!`: the tableau is not symplectic (it cannot come from a real Clifford operation). Check the source of the tableau.
- **Example:**

  ```text
  =PAULI.WRITE_TABLEAU(PAULI.APPLY_SQRT_X(PAULI.PARSE_TABLEAU("+X,+Z",{0,0,0,0},{0}),0),"") | "+X,-Y"
  ```

- **Method:** It uses the bit and sign rules of the square root of `X` on qubit `q` in each row.

### `APPLY_SQRT_X_DAG`

**In plain words:** Adds the gate that undoes the square root of `X`. Use it to take back that gate.

- **Call:** `=PAULI.APPLY_SQRT_X_DAG(t, q)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t` | range of cells | words (no unit) | Tableau range: n in 1 to 16384 qubits, bits (4*n*ceil(n/64) words), signs (ceil(2*n/64) words); wide words as digit text. | n 1 to 16384; 4*n*ceil(n/64) bit words; ceil(2*n/64) sign words; padding bits 0 |
  | `q` | number (whole) | qubit number, from 0 | Zero-based qubit index, integer 0 to n-1. | 0 to n-1 |

- **Result:** One row: n in qubits, bit words, sign words; wide words as digit text.
- **Errors:**
  - `#NUM!`: a qubit number is not a whole number, or it is not less than `n`, or the two qubit numbers are equal. Give qubit numbers from 0 to n-1 and, for two qubits, two different numbers. Or a range has the wrong shape: a count that is out of range, a phase above 3, a word that is not a whole number from 0 to 18446744073709551615, or a gate kind above 8. Correct the cells of the range.
  - `#VALUE!`: the tableau is not symplectic (it cannot come from a real Clifford operation). Check the source of the tableau.
- **Example:**

  ```text
  =PAULI.WRITE_TABLEAU(PAULI.APPLY_SQRT_X_DAG(PAULI.PARSE_TABLEAU("+X,+Z",{0,0,0,0},{0}),0),"") | "+X,+Y"
  ```

- **Method:** It uses the bit and sign rules of the inverse square root of `X` on qubit `q` in each row.

### `APPLY_SQRT_Y`

**In plain words:** Adds the square root of the Pauli `Y` gate to a tableau. Two of these gates in a row make one `Y` gate.

- **Call:** `=PAULI.APPLY_SQRT_Y(t, q)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t` | range of cells | words (no unit) | Tableau range: n in 1 to 16384 qubits, bits (4*n*ceil(n/64) words), signs (ceil(2*n/64) words); wide words as digit text. | n 1 to 16384; 4*n*ceil(n/64) bit words; ceil(2*n/64) sign words; padding bits 0 |
  | `q` | number (whole) | qubit number, from 0 | Zero-based qubit index, integer 0 to n-1. | 0 to n-1 |

- **Result:** One row: n in qubits, bit words, sign words; wide words as digit text.
- **Errors:**
  - `#NUM!`: a qubit number is not a whole number, or it is not less than `n`, or the two qubit numbers are equal. Give qubit numbers from 0 to n-1 and, for two qubits, two different numbers. Or a range has the wrong shape: a count that is out of range, a phase above 3, a word that is not a whole number from 0 to 18446744073709551615, or a gate kind above 8. Correct the cells of the range.
  - `#VALUE!`: the tableau is not symplectic (it cannot come from a real Clifford operation). Check the source of the tableau.
- **Example:**

  ```text
  =PAULI.WRITE_TABLEAU(PAULI.APPLY_SQRT_Y(PAULI.PARSE_TABLEAU("+X,+Z",{0,0,0,0},{0}),0),"") | "-Z,+X"
  ```

- **Method:** It uses the bit and sign rules of the square root of `Y` on qubit `q` in each row.

### `APPLY_SQRT_Y_DAG`

**In plain words:** Adds the gate that undoes the square root of `Y`. Use it to take back that gate.

- **Call:** `=PAULI.APPLY_SQRT_Y_DAG(t, q)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t` | range of cells | words (no unit) | Tableau range: n in 1 to 16384 qubits, bits (4*n*ceil(n/64) words), signs (ceil(2*n/64) words); wide words as digit text. | n 1 to 16384; 4*n*ceil(n/64) bit words; ceil(2*n/64) sign words; padding bits 0 |
  | `q` | number (whole) | qubit number, from 0 | Zero-based qubit index, integer 0 to n-1. | 0 to n-1 |

- **Result:** One row: n in qubits, bit words, sign words; wide words as digit text.
- **Errors:**
  - `#NUM!`: a qubit number is not a whole number, or it is not less than `n`, or the two qubit numbers are equal. Give qubit numbers from 0 to n-1 and, for two qubits, two different numbers. Or a range has the wrong shape: a count that is out of range, a phase above 3, a word that is not a whole number from 0 to 18446744073709551615, or a gate kind above 8. Correct the cells of the range.
  - `#VALUE!`: the tableau is not symplectic (it cannot come from a real Clifford operation). Check the source of the tableau.
- **Example:**

  ```text
  =PAULI.WRITE_TABLEAU(PAULI.APPLY_SQRT_Y_DAG(PAULI.PARSE_TABLEAU("+X,+Z",{0,0,0,0},{0}),0),"") | "+Z,-X"
  ```

- **Method:** It uses the bit and sign rules of the inverse square root of `Y` on qubit `q` in each row.

### `CONJUGATE`

**In plain words:** Tells you what a Clifford operation does to a Pauli string. Use it to follow an error through a circuit.

- **Call:** `=PAULI.CONJUGATE(t, p, out)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t` | range of cells | words (no unit) | Tableau range: n in 1 to 16384 qubits, bits (4*n*ceil(n/64) words), signs (ceil(2*n/64) words); wide words as digit text. | n 1 to 16384; 4*n*ceil(n/64) bit words; ceil(2*n/64) sign words; padding bits 0 |
  | `p` | range of cells | words (no unit) | Pauli range: n in 1 to 16384 qubits, phase 0 to 3, x words, z words; wide words as digit text. | n 1 to 16384; phase 0 to 3; each word 0 to 18446744073709551615 |
  | `out` | range of cells | words (no unit) | Pauli range with the same qubit count as t; replaced in the result. | same qubit count as the first Pauli range |

- **Result:** One row: n in qubits, phase modulo 4, x words, z words; wide words as digit text.
- **Errors:**
  - `#NUM!`: a range has the wrong shape: a count that is out of range, a phase above 3, a word that is not a whole number from 0 to 18446744073709551615, or a gate kind above 8. Correct the cells of the range.
  - `#VALUE!`: two ranges have different qubit counts. Give ranges with the same `n`. Or the tableau is not symplectic (it cannot come from a real Clifford operation). Check the source of the tableau.
- **Example:**

  ```text
  =PAULI.WRITE_PAULI(PAULI.CONJUGATE(PAULI.APPLY_H(PAULI.PARSE_TABLEAU("+X,+Z",{0,0,0,0},{0}),0),PAULI.PARSE_PAULI("X",{0},{0}),PAULI.PARSE_PAULI("I",{0},{0})),"") | "+Z"
  ```

- **Method:** It multiplies the rows of the tableau that match the letters of `p`.

### `CONJUGATE_INVERSE`

**In plain words:** Tells you how a Pauli string changes when you undo a Clifford operation.

- **Call:** `=PAULI.CONJUGATE_INVERSE(t, p, out, work)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t` | range of cells | words (no unit) | Tableau range: n in 1 to 16384 qubits, bits (4*n*ceil(n/64) words), signs (ceil(2*n/64) words); wide words as digit text. | n 1 to 16384; 4*n*ceil(n/64) bit words; ceil(2*n/64) sign words; padding bits 0 |
  | `p` | range of cells | words (no unit) | Pauli range: n in 1 to 16384 qubits, phase 0 to 3, x words, z words; wide words as digit text. | n 1 to 16384; phase 0 to 3; each word 0 to 18446744073709551615 |
  | `out` | range of cells | words (no unit) | Pauli range with the same qubit count as t; replaced in the result. | same qubit count as the first Pauli range |
  | `work` | range of cells | words (no unit) | Scratch range of at least 2*ceil(n/64) unsigned 64-bit words. | at least 2*ceil(n/64) unsigned 64-bit words |

- **Result:** One row: n in qubits, phase modulo 4, x words, z words; wide words as digit text.
- **Errors:**
  - `#NUM!`: a range has the wrong shape: a count that is out of range, a phase above 3, a word that is not a whole number from 0 to 18446744073709551615, or a gate kind above 8. Correct the cells of the range.
  - `#VALUE!`: two ranges have different qubit counts. Give ranges with the same `n`. Or a storage range is too small. Give at least the size that the Inputs table names. Or the tableau is not symplectic (it cannot come from a real Clifford operation). Check the source of the tableau.
- **Example:**

  ```text
  =PAULI.WRITE_PAULI(PAULI.CONJUGATE_INVERSE(PAULI.APPLY_S(PAULI.PARSE_TABLEAU("+X,+Z",{0,0,0,0},{0}),0),PAULI.PARSE_PAULI("X",{0},{0}),PAULI.PARSE_PAULI("I",{0},{0}),{0,0}),"") | "-Y"
  ```

- **Method:** It applies the inverse of the tableau to the Pauli string, with the exact phase.

### `COMPOSE`

**In plain words:** Joins two Clifford operations into one. The first runs before the second. Use it to merge two circuits into one tableau.

- **Call:** `=PAULI.COMPOSE(first, second, out)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `first` | range of cells | words (no unit) | Tableau range: n in 1 to 16384 qubits, bits (4*n*ceil(n/64) words), signs (ceil(2*n/64) words); wide words as digit text. | n 1 to 16384; 4*n*ceil(n/64) bit words; ceil(2*n/64) sign words; padding bits 0 |
  | `second` | range of cells | words (no unit) | Tableau range with the same qubit count as first. | same qubit count as the first tableau; n 1 to 16384 |
  | `out` | range of cells | words (no unit) | Tableau range with the same qubit count as first; replaced in the result. | same qubit count as the first tableau; replaced in the result |

- **Result:** One row: n in qubits, bit words, sign words; wide words as digit text.
- **Errors:**
  - `#NUM!`: a range has the wrong shape: a count that is out of range, a phase above 3, a word that is not a whole number from 0 to 18446744073709551615, or a gate kind above 8. Correct the cells of the range.
  - `#VALUE!`: two ranges have different qubit counts. Give ranges with the same `n`. Or the tableau is not symplectic (it cannot come from a real Clifford operation). Check the source of the tableau.
- **Example:**

  ```text
  =PAULI.WRITE_TABLEAU(PAULI.COMPOSE(PAULI.APPLY_H(PAULI.PARSE_TABLEAU("+X,+Z",{0,0,0,0},{0}),0),PAULI.APPLY_S(PAULI.PARSE_TABLEAU("+X,+Z",{0,0,0,0},{0}),0),PAULI.PARSE_TABLEAU("+X,+Z",{0,0,0,0},{0})),"") | "+Z,+Y"
  ```

- **Method:** It conjugates each row of `first` by `second`.

### `INVERSE`

**In plain words:** Gives the operation that undoes a Clifford operation. Use it to run a circuit backward.

- **Call:** `=PAULI.INVERSE(t, out)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t` | range of cells | words (no unit) | Tableau range: n in 1 to 16384 qubits, bits (4*n*ceil(n/64) words), signs (ceil(2*n/64) words); wide words as digit text. | n 1 to 16384; 4*n*ceil(n/64) bit words; ceil(2*n/64) sign words; padding bits 0 |
  | `out` | range of cells | words (no unit) | Tableau range with the same qubit count as t; replaced in the result. | same qubit count as the first tableau; replaced in the result |

- **Result:** One row: n in qubits, bit words, sign words; wide words as digit text.
- **Errors:**
  - `#NUM!`: a range has the wrong shape: a count that is out of range, a phase above 3, a word that is not a whole number from 0 to 18446744073709551615, or a gate kind above 8. Correct the cells of the range.
  - `#VALUE!`: two ranges have different qubit counts. Give ranges with the same `n`. Or the tableau is not symplectic (it cannot come from a real Clifford operation). Check the source of the tableau.
- **Example:**

  ```text
  =PAULI.WRITE_TABLEAU(PAULI.INVERSE(PAULI.APPLY_S(PAULI.PARSE_TABLEAU("+X,+Z",{0,0,0,0},{0}),0),PAULI.PARSE_TABLEAU("+X,+Z",{0,0,0,0},{0})),"") | "-Y,+Z"
  ```

- **Method:** It transposes the symplectic bit matrix and fixes the signs.

### `PARSE_TABLEAU`

**In plain words:** Reads a Clifford operation from text such as `+Z,+X`. Use it to load a saved operation.

- **Call:** `=PAULI.PARSE_TABLEAU(s, bits, signs)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `s` | text | none | Text with 2*n rows of n letters I, X, Y, Z; n in 1 to 16384 qubits. | 2*n rows of n letters; n 1 to 16384 |
  | `bits` | range of cells | words (no unit) | Bit-storage range of at least 4*n*ceil(n/64) unsigned 64-bit words. | at least 4*n*ceil(n/64) unsigned 64-bit words |
  | `signs` | range of cells | words (no unit) | Sign-storage range of at least ceil(2*n/64) unsigned 64-bit words. | at least ceil(2*n/64) unsigned 64-bit words |

- **Result:** One row: n in qubits, bit words, sign words; wide words as digit text.
- **Errors:**
  - `#NUM!`: the text has no letters or too many (more than 16384 qubits).
  - `#VALUE!`: a storage range is too small. Give at least the size that the Inputs table names. Or the text does not follow the format (sign, then letters I, X, Y or Z). Correct the text.
- **Example:**

  ```text
  =PAULI.WRITE_TABLEAU(PAULI.PARSE_TABLEAU("+Z,+X",{0,0,0,0},{0}),"") | "+Z,+X"
  ```

- **Method:** It checks the whole text first, then sets the bits and signs, then checks the symplectic rule.

### `PARSE_PAULI`

**In plain words:** Reads a Pauli string from text such as `-XZI`. Use it to take input from a file or a person.

- **Call:** `=PAULI.PARSE_PAULI(s, x, z)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `s` | text | none | Signed letters I, X, Y, Z, qubit 0 first; 1 to 16384 qubits. | 1 to 16384 qubits |
  | `x` | range of cells | words (no unit) | X-storage range of at least ceil(n/64) unsigned 64-bit words. | at least ceil(n/64) unsigned 64-bit words |
  | `z` | range of cells | words (no unit) | Z-storage range of at least ceil(n/64) unsigned 64-bit words. | at least ceil(n/64) unsigned 64-bit words |

- **Result:** One row: n in qubits, phase modulo 4, x words, z words; wide words as digit text.
- **Errors:**
  - `#NUM!`: the text has no letters or too many (more than 16384 qubits).
  - `#VALUE!`: a storage range is too small. Give at least the size that the Inputs table names. Or the text does not follow the format (sign, then letters I, X, Y or Z). Correct the text.
- **Example:**

  ```text
  =PAULI.WRITE_PAULI(PAULI.PARSE_PAULI("-XYZ",{0},{0}),"") | "-XYZ"
  ```

- **Method:** It reads the sign and then sets the `x` and `z` bits for each letter.

### `PARSE_PAULI_SPARSE`

**In plain words:** Reads a Pauli string from sparse text such as `+X0*Z2`. Each letter has its qubit number. All other qubits are `I`.

- **Call:** `=PAULI.PARSE_PAULI_SPARSE(s, n, x, z)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `s` | text | none | Signed sparse indexed letters, for example +X0*Z2. | 1 to 16384 qubits |
  | `n` | number (whole) | qubits | Qubit count, integer 1 to 16384. | 1 to 16384 |
  | `x` | range of cells | words (no unit) | X-storage range of at least ceil(n/64) unsigned 64-bit words. | at least ceil(n/64) unsigned 64-bit words |
  | `z` | range of cells | words (no unit) | Z-storage range of at least ceil(n/64) unsigned 64-bit words. | at least ceil(n/64) unsigned 64-bit words |

- **Result:** One row: n in qubits, phase modulo 4, x words, z words; wide words as digit text.
- **Errors:**
  - `#NUM!`: `n` is not a whole number from 1 to 16384. Give a whole number in that range. Or the text has no letters or too many (more than 16384 qubits).
  - `#VALUE!`: a storage range is too small. Give at least the size that the Inputs table names. Or the text does not follow the format (sign, then letters I, X, Y or Z). Correct the text.
- **Example:**

  ```text
  =PAULI.WRITE_PAULI(PAULI.PARSE_PAULI_SPARSE("+X0*Z2",3,{0},{0}),"") | "+XIZ"
  ```

- **Method:** It reads the sign, then each letter with its qubit number, and sets the bits of that qubit.

### `WRITE_TABLEAU`

**In plain words:** Writes a tableau as text. Use it to save or to show a Clifford operation.

- **Call:** `=PAULI.WRITE_TABLEAU(t, w)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t` | range of cells | words (no unit) | Tableau range: n in 1 to 16384 qubits, bits (4*n*ceil(n/64) words), signs (ceil(2*n/64) words); wide words as digit text. | n 1 to 16384; 4*n*ceil(n/64) bit words; ceil(2*n/64) sign words; padding bits 0 |
  | `w` | text | none | Initial text of the writer; empty text starts a new result. | empty text starts a new result |

- **Result:** Text appended to w, in characters.
- **Errors:**
  - `#NUM!`: a range has the wrong shape: a count that is out of range, a phase above 3, a word that is not a whole number from 0 to 18446744073709551615, or a gate kind above 8. Correct the cells of the range.
  - `#VALUE!`: the tableau is not symplectic (it cannot come from a real Clifford operation). Check the source of the tableau.
- **Example:**

  ```text
  =PAULI.WRITE_TABLEAU(PAULI.PARSE_TABLEAU("+X,+Z",{0,0,0,0},{0}),"") | "+X,+Z"
  ```

- **Method:** It writes each row as a sign and letters.

### `WRITE_PAULI`

**In plain words:** Writes a Pauli string as text, such as `+iXYZI`. Use it to show a result or to save it.

- **Call:** `=PAULI.WRITE_PAULI(p, w)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | range of cells | words (no unit) | Pauli range: n in 1 to 16384 qubits, phase 0 to 3, x words, z words; wide words as digit text. | n 1 to 16384; phase 0 to 3; each word 0 to 18446744073709551615 |
  | `w` | text | none | Initial text of the writer; empty text starts a new result. | empty text starts a new result |

- **Result:** Text appended to w, in characters.
- **Errors:**
  - `#NUM!`: a range has the wrong shape: a count that is out of range, a phase above 3, a word that is not a whole number from 0 to 18446744073709551615, or a gate kind above 8. Correct the cells of the range.
- **Example:**

  ```text
  =PAULI.WRITE_PAULI(PAULI.PARSE_PAULI("+iXYZ",{0},{0}),"") | "+iXYZ"
  ```

- **Method:** It writes the sign from the phase and then one letter for each qubit.

### `WRITE_PAULI_SPARSE`

**In plain words:** Writes a Pauli string as sparse text such as `+X0*Z2`. Qubits with `I` do not appear.

- **Call:** `=PAULI.WRITE_PAULI_SPARSE(p, w)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | range of cells | words (no unit) | Pauli range: n in 1 to 16384 qubits, phase 0 to 3, x words, z words; wide words as digit text. | n 1 to 16384; phase 0 to 3; each word 0 to 18446744073709551615 |
  | `w` | text | none | Initial text of the writer; empty text starts a new result. | empty text starts a new result |

- **Result:** Text appended to w, in characters.
- **Errors:**
  - `#NUM!`: a range has the wrong shape: a count that is out of range, a phase above 3, a word that is not a whole number from 0 to 18446744073709551615, or a gate kind above 8. Correct the cells of the range.
- **Example:**

  ```text
  =PAULI.WRITE_PAULI_SPARSE(PAULI.PARSE_PAULI("+XIZ",{0},{0}),"") | "+X0*Z2"
  ```

- **Method:** It writes the sign, then each letter that is not `I` with its qubit number.

### `APPLY_CX`

**In plain words:** Adds the controlled-NOT gate. It flips the target qubit when the control qubit is set.

- **Call:** `=PAULI.APPLY_CX(t, control, target)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t` | range of cells | words (no unit) | Tableau range: n (1 to 16384 qubits), bit words, sign words; wide words as digit text. | n 1 to 16384; 4*n*ceil(n/64) bit words; ceil(2*n/64) sign words; padding bits 0 |
  | `control` | number (whole) | qubit number, from 0 | Qubit index, integer 0 to n-1. | 0 to n-1 |
  | `target` | number (whole) | qubit number, from 0 | Qubit index, integer 0 to n-1, different from control. | 0 to n-1; not equal to the other qubit number |

- **Result:** One row: n qubits, bit words, sign words; wide words as digit text.
- **Errors:**
  - `#NUM!`: a qubit number is not a whole number, or it is not less than `n`, or the two qubit numbers are equal. Give qubit numbers from 0 to n-1 and, for two qubits, two different numbers. Or a range has the wrong shape: a count that is out of range, a phase above 3, a word that is not a whole number from 0 to 18446744073709551615, or a gate kind above 8. Correct the cells of the range.
  - `#VALUE!`: the tableau is not symplectic (it cannot come from a real Clifford operation). Check the source of the tableau.
- **Example:**

  ```text
  =PAULI.WRITE_TABLEAU(PAULI.APPLY_CX(PAULI.PARSE_TABLEAU("+XI,+IX,+ZI,+IZ",{0,0,0,0,0,0,0,0},{0}),0,1),"") | "+XX,+IX,+ZI,+ZZ"
  ```

- **Method:** It updates the bits of both qubits in each row and flips the sign by the gate rule.

### `APPLY_CZ`

**In plain words:** Adds the controlled-Z gate. It flips the phase when both qubits are set. The order of the two qubits does not matter.

- **Call:** `=PAULI.APPLY_CZ(t, a, b)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t` | range of cells | words (no unit) | Tableau range: n (1 to 16384 qubits), bit words, sign words; wide words as digit text. | n 1 to 16384; 4*n*ceil(n/64) bit words; ceil(2*n/64) sign words; padding bits 0 |
  | `a` | number (whole) | qubit number, from 0 | Qubit index, integer 0 to n-1. | 0 to n-1 |
  | `b` | number (whole) | qubit number, from 0 | Qubit index, integer 0 to n-1, different from a. | 0 to n-1; not equal to the other qubit number |

- **Result:** One row: n qubits, bit words, sign words; wide words as digit text.
- **Errors:**
  - `#NUM!`: a qubit number is not a whole number, or it is not less than `n`, or the two qubit numbers are equal. Give qubit numbers from 0 to n-1 and, for two qubits, two different numbers. Or a range has the wrong shape: a count that is out of range, a phase above 3, a word that is not a whole number from 0 to 18446744073709551615, or a gate kind above 8. Correct the cells of the range.
  - `#VALUE!`: the tableau is not symplectic (it cannot come from a real Clifford operation). Check the source of the tableau.
- **Example:**

  ```text
  =PAULI.WRITE_TABLEAU(PAULI.APPLY_CZ(PAULI.PARSE_TABLEAU("+XI,+IX,+ZI,+IZ",{0,0,0,0,0,0,0,0},{0}),0,1),"") | "+XZ,+ZX,+ZI,+IZ"
  ```

- **Method:** It updates the bits of both qubits in each row and flips the sign by the gate rule.

### `APPLY_SWAP`

**In plain words:** Adds a swap of two qubits. Use it to move the contents of two qubits.

- **Call:** `=PAULI.APPLY_SWAP(t, a, b)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t` | range of cells | words (no unit) | Tableau range: n (1 to 16384 qubits), bit words, sign words; wide words as digit text. | n 1 to 16384; 4*n*ceil(n/64) bit words; ceil(2*n/64) sign words; padding bits 0 |
  | `a` | number (whole) | qubit number, from 0 | Qubit index, integer 0 to n-1. | 0 to n-1 |
  | `b` | number (whole) | qubit number, from 0 | Qubit index, integer 0 to n-1, different from a. | 0 to n-1; not equal to the other qubit number |

- **Result:** One row: n qubits, bit words, sign words; wide words as digit text.
- **Errors:**
  - `#NUM!`: a qubit number is not a whole number, or it is not less than `n`, or the two qubit numbers are equal. Give qubit numbers from 0 to n-1 and, for two qubits, two different numbers. Or a range has the wrong shape: a count that is out of range, a phase above 3, a word that is not a whole number from 0 to 18446744073709551615, or a gate kind above 8. Correct the cells of the range.
  - `#VALUE!`: the tableau is not symplectic (it cannot come from a real Clifford operation). Check the source of the tableau.
- **Example:**

  ```text
  =PAULI.WRITE_TABLEAU(PAULI.APPLY_SWAP(PAULI.PARSE_TABLEAU("+XI,+IX,+ZI,+IZ",{0,0,0,0,0,0,0,0},{0}),0,1),"") | "+IX,+XI,+IZ,+ZI"
  ```

- **Method:** It swaps the bits of the two qubits in each row.

### `APPLY_CY`

**In plain words:** Adds the controlled-Y gate. It applies `Y` to the target qubit when the control qubit is set.

- **Call:** `=PAULI.APPLY_CY(t, control, target)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t` | range of cells | words (no unit) | Tableau range: n (1 to 16384 qubits), bit words, sign words; wide words as digit text. | n 1 to 16384; 4*n*ceil(n/64) bit words; ceil(2*n/64) sign words; padding bits 0 |
  | `control` | number (whole) | qubit number, from 0 | Qubit index, integer 0 to n-1. | 0 to n-1 |
  | `target` | number (whole) | qubit number, from 0 | Qubit index, integer 0 to n-1, different from control. | 0 to n-1; not equal to the other qubit number |

- **Result:** One row: n qubits, bit words, sign words; wide words as digit text.
- **Errors:**
  - `#NUM!`: a qubit number is not a whole number, or it is not less than `n`, or the two qubit numbers are equal. Give qubit numbers from 0 to n-1 and, for two qubits, two different numbers. Or a range has the wrong shape: a count that is out of range, a phase above 3, a word that is not a whole number from 0 to 18446744073709551615, or a gate kind above 8. Correct the cells of the range.
  - `#VALUE!`: the tableau is not symplectic (it cannot come from a real Clifford operation). Check the source of the tableau.
- **Example:**

  ```text
  =PAULI.WRITE_TABLEAU(PAULI.APPLY_CY(PAULI.PARSE_TABLEAU("+XI,+IX,+ZI,+IZ",{0,0,0,0,0,0,0,0},{0}),0,1),"") | "+XY,+ZX,+ZI,+ZZ"
  ```

- **Method:** It uses the bit and sign rules of the controlled-Y gate on the two qubits in each row.

### `APPLY_ISWAP`

**In plain words:** Adds the iSWAP gate. It swaps two qubits and gives a phase `i` to the swapped parts.

- **Call:** `=PAULI.APPLY_ISWAP(t, a, b)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t` | range of cells | words (no unit) | Tableau range: n (1 to 16384 qubits), bit words, sign words; wide words as digit text. | n 1 to 16384; 4*n*ceil(n/64) bit words; ceil(2*n/64) sign words; padding bits 0 |
  | `a` | number (whole) | qubit number, from 0 | Qubit index, integer 0 to n-1. | 0 to n-1 |
  | `b` | number (whole) | qubit number, from 0 | Qubit index, integer 0 to n-1, different from a. | 0 to n-1; not equal to the other qubit number |

- **Result:** One row: n qubits, bit words, sign words; wide words as digit text.
- **Errors:**
  - `#NUM!`: a qubit number is not a whole number, or it is not less than `n`, or the two qubit numbers are equal. Give qubit numbers from 0 to n-1 and, for two qubits, two different numbers. Or a range has the wrong shape: a count that is out of range, a phase above 3, a word that is not a whole number from 0 to 18446744073709551615, or a gate kind above 8. Correct the cells of the range.
  - `#VALUE!`: the tableau is not symplectic (it cannot come from a real Clifford operation). Check the source of the tableau.
- **Example:**

  ```text
  =PAULI.WRITE_TABLEAU(PAULI.APPLY_ISWAP(PAULI.PARSE_TABLEAU("+XI,+IX,+ZI,+IZ",{0,0,0,0,0,0,0,0},{0}),0,1),"") | "+ZY,+YZ,+IZ,+ZI"
  ```

- **Method:** It uses the bit and sign rules of the iSWAP gate on the two qubits in each row.

### `APPLY_ISWAP_DAG`

**In plain words:** Adds the gate that undoes iSWAP. Use it to take back an iSWAP gate.

- **Call:** `=PAULI.APPLY_ISWAP_DAG(t, a, b)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t` | range of cells | words (no unit) | Tableau range: n (1 to 16384 qubits), bit words, sign words; wide words as digit text. | n 1 to 16384; 4*n*ceil(n/64) bit words; ceil(2*n/64) sign words; padding bits 0 |
  | `a` | number (whole) | qubit number, from 0 | Qubit index, integer 0 to n-1. | 0 to n-1 |
  | `b` | number (whole) | qubit number, from 0 | Qubit index, integer 0 to n-1, different from a. | 0 to n-1; not equal to the other qubit number |

- **Result:** One row: n qubits, bit words, sign words; wide words as digit text.
- **Errors:**
  - `#NUM!`: a qubit number is not a whole number, or it is not less than `n`, or the two qubit numbers are equal. Give qubit numbers from 0 to n-1 and, for two qubits, two different numbers. Or a range has the wrong shape: a count that is out of range, a phase above 3, a word that is not a whole number from 0 to 18446744073709551615, or a gate kind above 8. Correct the cells of the range.
  - `#VALUE!`: the tableau is not symplectic (it cannot come from a real Clifford operation). Check the source of the tableau.
- **Example:**

  ```text
  =PAULI.WRITE_TABLEAU(PAULI.APPLY_ISWAP_DAG(PAULI.PARSE_TABLEAU("+XI,+IX,+ZI,+IZ",{0,0,0,0,0,0,0,0},{0}),0,1),"") | "-ZY,-YZ,+IZ,+ZI"
  ```

- **Method:** It uses the bit and sign rules of the inverse iSWAP gate on the two qubits in each row.

### `APPLY_SQRT_XX`

**In plain words:** Adds the square root of the two-qubit `XX` gate to a tableau. The order of the two qubits does not matter.

- **Call:** `=PAULI.APPLY_SQRT_XX(t, a, b)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t` | range of cells | words (no unit) | Tableau range: n (1 to 16384 qubits), bit words, sign words; wide words as digit text. | n 1 to 16384; 4*n*ceil(n/64) bit words; ceil(2*n/64) sign words; padding bits 0 |
  | `a` | number (whole) | qubit number, from 0 | Qubit index, integer 0 to n-1. | 0 to n-1 |
  | `b` | number (whole) | qubit number, from 0 | Qubit index, integer 0 to n-1, different from a. | 0 to n-1; not equal to the other qubit number |

- **Result:** One row: n qubits, bit words, sign words; wide words as digit text.
- **Errors:**
  - `#NUM!`: a qubit number is not a whole number, or it is not less than `n`, or the two qubit numbers are equal. Give qubit numbers from 0 to n-1 and, for two qubits, two different numbers. Or a range has the wrong shape: a count that is out of range, a phase above 3, a word that is not a whole number from 0 to 18446744073709551615, or a gate kind above 8. Correct the cells of the range.
  - `#VALUE!`: the tableau is not symplectic (it cannot come from a real Clifford operation). Check the source of the tableau.
- **Example:**

  ```text
  =PAULI.WRITE_TABLEAU(PAULI.APPLY_SQRT_XX(PAULI.PARSE_TABLEAU("+XI,+IX,+ZI,+IZ",{0,0,0,0,0,0,0,0},{0}),0,1),"") | "+XI,+IX,-YX,-XY"
  ```

- **Method:** It uses the bit and sign rules of the XX gate on the two qubits in each row.

### `APPLY_SQRT_XX_DAG`

**In plain words:** Adds the gate that undoes the square root of `XX`.

- **Call:** `=PAULI.APPLY_SQRT_XX_DAG(t, a, b)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t` | range of cells | words (no unit) | Tableau range: n (1 to 16384 qubits), bit words, sign words; wide words as digit text. | n 1 to 16384; 4*n*ceil(n/64) bit words; ceil(2*n/64) sign words; padding bits 0 |
  | `a` | number (whole) | qubit number, from 0 | Qubit index, integer 0 to n-1. | 0 to n-1 |
  | `b` | number (whole) | qubit number, from 0 | Qubit index, integer 0 to n-1, different from a. | 0 to n-1; not equal to the other qubit number |

- **Result:** One row: n qubits, bit words, sign words; wide words as digit text.
- **Errors:**
  - `#NUM!`: a qubit number is not a whole number, or it is not less than `n`, or the two qubit numbers are equal. Give qubit numbers from 0 to n-1 and, for two qubits, two different numbers. Or a range has the wrong shape: a count that is out of range, a phase above 3, a word that is not a whole number from 0 to 18446744073709551615, or a gate kind above 8. Correct the cells of the range.
  - `#VALUE!`: the tableau is not symplectic (it cannot come from a real Clifford operation). Check the source of the tableau.
- **Example:**

  ```text
  =PAULI.WRITE_TABLEAU(PAULI.APPLY_SQRT_XX_DAG(PAULI.PARSE_TABLEAU("+XI,+IX,+ZI,+IZ",{0,0,0,0,0,0,0,0},{0}),0,1),"") | "+XI,+IX,+YX,+XY"
  ```

- **Method:** It uses the bit and sign rules of the inverse XX gate on the two qubits in each row.

### `APPLY_SQRT_YY`

**In plain words:** Adds the square root of the two-qubit `YY` gate to a tableau. The order of the two qubits does not matter.

- **Call:** `=PAULI.APPLY_SQRT_YY(t, a, b)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t` | range of cells | words (no unit) | Tableau range: n (1 to 16384 qubits), bit words, sign words; wide words as digit text. | n 1 to 16384; 4*n*ceil(n/64) bit words; ceil(2*n/64) sign words; padding bits 0 |
  | `a` | number (whole) | qubit number, from 0 | Qubit index, integer 0 to n-1. | 0 to n-1 |
  | `b` | number (whole) | qubit number, from 0 | Qubit index, integer 0 to n-1, different from a. | 0 to n-1; not equal to the other qubit number |

- **Result:** One row: n qubits, bit words, sign words; wide words as digit text.
- **Errors:**
  - `#NUM!`: a qubit number is not a whole number, or it is not less than `n`, or the two qubit numbers are equal. Give qubit numbers from 0 to n-1 and, for two qubits, two different numbers. Or a range has the wrong shape: a count that is out of range, a phase above 3, a word that is not a whole number from 0 to 18446744073709551615, or a gate kind above 8. Correct the cells of the range.
  - `#VALUE!`: the tableau is not symplectic (it cannot come from a real Clifford operation). Check the source of the tableau.
- **Example:**

  ```text
  =PAULI.WRITE_TABLEAU(PAULI.APPLY_SQRT_YY(PAULI.PARSE_TABLEAU("+XI,+IX,+ZI,+IZ",{0,0,0,0,0,0,0,0},{0}),0,1),"") | "-ZY,-YZ,+XY,+YX"
  ```

- **Method:** It uses the bit and sign rules of the YY gate on the two qubits in each row.

### `APPLY_SQRT_YY_DAG`

**In plain words:** Adds the gate that undoes the square root of `YY`.

- **Call:** `=PAULI.APPLY_SQRT_YY_DAG(t, a, b)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t` | range of cells | words (no unit) | Tableau range: n (1 to 16384 qubits), bit words, sign words; wide words as digit text. | n 1 to 16384; 4*n*ceil(n/64) bit words; ceil(2*n/64) sign words; padding bits 0 |
  | `a` | number (whole) | qubit number, from 0 | Qubit index, integer 0 to n-1. | 0 to n-1 |
  | `b` | number (whole) | qubit number, from 0 | Qubit index, integer 0 to n-1, different from a. | 0 to n-1; not equal to the other qubit number |

- **Result:** One row: n qubits, bit words, sign words; wide words as digit text.
- **Errors:**
  - `#NUM!`: a qubit number is not a whole number, or it is not less than `n`, or the two qubit numbers are equal. Give qubit numbers from 0 to n-1 and, for two qubits, two different numbers. Or a range has the wrong shape: a count that is out of range, a phase above 3, a word that is not a whole number from 0 to 18446744073709551615, or a gate kind above 8. Correct the cells of the range.
  - `#VALUE!`: the tableau is not symplectic (it cannot come from a real Clifford operation). Check the source of the tableau.
- **Example:**

  ```text
  =PAULI.WRITE_TABLEAU(PAULI.APPLY_SQRT_YY_DAG(PAULI.PARSE_TABLEAU("+XI,+IX,+ZI,+IZ",{0,0,0,0,0,0,0,0},{0}),0,1),"") | "+ZY,+YZ,-XY,-YX"
  ```

- **Method:** It uses the bit and sign rules of the inverse YY gate on the two qubits in each row.

### `APPLY_SQRT_ZZ`

**In plain words:** Adds the square root of the two-qubit `ZZ` gate to a tableau. The order of the two qubits does not matter.

- **Call:** `=PAULI.APPLY_SQRT_ZZ(t, a, b)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t` | range of cells | words (no unit) | Tableau range: n (1 to 16384 qubits), bit words, sign words; wide words as digit text. | n 1 to 16384; 4*n*ceil(n/64) bit words; ceil(2*n/64) sign words; padding bits 0 |
  | `a` | number (whole) | qubit number, from 0 | Qubit index, integer 0 to n-1. | 0 to n-1 |
  | `b` | number (whole) | qubit number, from 0 | Qubit index, integer 0 to n-1, different from a. | 0 to n-1; not equal to the other qubit number |

- **Result:** One row: n qubits, bit words, sign words; wide words as digit text.
- **Errors:**
  - `#NUM!`: a qubit number is not a whole number, or it is not less than `n`, or the two qubit numbers are equal. Give qubit numbers from 0 to n-1 and, for two qubits, two different numbers. Or a range has the wrong shape: a count that is out of range, a phase above 3, a word that is not a whole number from 0 to 18446744073709551615, or a gate kind above 8. Correct the cells of the range.
  - `#VALUE!`: the tableau is not symplectic (it cannot come from a real Clifford operation). Check the source of the tableau.
- **Example:**

  ```text
  =PAULI.WRITE_TABLEAU(PAULI.APPLY_SQRT_ZZ(PAULI.PARSE_TABLEAU("+XI,+IX,+ZI,+IZ",{0,0,0,0,0,0,0,0},{0}),0,1),"") | "+YZ,+ZY,+ZI,+IZ"
  ```

- **Method:** It uses the bit and sign rules of the ZZ gate on the two qubits in each row.

### `APPLY_SQRT_ZZ_DAG`

**In plain words:** Adds the gate that undoes the square root of `ZZ`.

- **Call:** `=PAULI.APPLY_SQRT_ZZ_DAG(t, a, b)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t` | range of cells | words (no unit) | Tableau range: n (1 to 16384 qubits), bit words, sign words; wide words as digit text. | n 1 to 16384; 4*n*ceil(n/64) bit words; ceil(2*n/64) sign words; padding bits 0 |
  | `a` | number (whole) | qubit number, from 0 | Qubit index, integer 0 to n-1. | 0 to n-1 |
  | `b` | number (whole) | qubit number, from 0 | Qubit index, integer 0 to n-1, different from a. | 0 to n-1; not equal to the other qubit number |

- **Result:** One row: n qubits, bit words, sign words; wide words as digit text.
- **Errors:**
  - `#NUM!`: a qubit number is not a whole number, or it is not less than `n`, or the two qubit numbers are equal. Give qubit numbers from 0 to n-1 and, for two qubits, two different numbers. Or a range has the wrong shape: a count that is out of range, a phase above 3, a word that is not a whole number from 0 to 18446744073709551615, or a gate kind above 8. Correct the cells of the range.
  - `#VALUE!`: the tableau is not symplectic (it cannot come from a real Clifford operation). Check the source of the tableau.
- **Example:**

  ```text
  =PAULI.WRITE_TABLEAU(PAULI.APPLY_SQRT_ZZ_DAG(PAULI.PARSE_TABLEAU("+XI,+IX,+ZI,+IZ",{0,0,0,0,0,0,0,0},{0}),0,1),"") | "-YZ,-ZY,+ZI,+IZ"
  ```

- **Method:** It uses the bit and sign rules of the inverse ZZ gate on the two qubits in each row.

### `PARSE_PAULI_REVERSED`

**In plain words:** Reads a Pauli string from text in which qubit 0 is the last letter, such as `+ZYX`.

- **Call:** `=PAULI.PARSE_PAULI_REVERSED(s, x, z)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `s` | text | none | Signed IXYZ letters for 1 to 16384 qubits, qubit zero last. | 1 to 16384 qubits |
  | `x` | range of cells | words (no unit) | X-storage range, at least ceil(n/64) unsigned 64-bit words. | at least ceil(n/64) unsigned 64-bit words |
  | `z` | range of cells | words (no unit) | Z-storage range, at least ceil(n/64) unsigned 64-bit words. | at least ceil(n/64) unsigned 64-bit words |

- **Result:** One row: n qubits, phase modulo 4, x words, z words; wide words as digit text.
- **Errors:**
  - `#NUM!`: the text has no letters or too many (more than 16384 qubits).
  - `#VALUE!`: a storage range is too small. Give at least the size that the Inputs table names. Or the text does not follow the format (sign, then letters I, X, Y or Z). Correct the text.
- **Example:**

  ```text
  =PAULI.WRITE_PAULI(PAULI.PARSE_PAULI_REVERSED("+XYZ",{0},{0}),"") | "+ZYX"
  ```

- **Method:** It reads the letters in reverse order and then follows the rules of `PARSE_PAULI`.

### `WRITE_PAULI_REVERSED`

**In plain words:** Writes a Pauli string as text in which qubit 0 is the last letter.

- **Call:** `=PAULI.WRITE_PAULI_REVERSED(p, w)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | range of cells | words (no unit) | Pauli range: n (1 to 16384 qubits), phase (0 to 3), x words, z words; wide words as digit text. | n 1 to 16384; phase 0 to 3; each word 0 to 18446744073709551615 |
  | `w` | text | none | Initial writer text, empty to start a new result. | empty text starts a new result |

- **Result:** Text appended to w, in characters.
- **Errors:**
  - `#NUM!`: a range has the wrong shape: a count that is out of range, a phase above 3, a word that is not a whole number from 0 to 18446744073709551615, or a gate kind above 8. Correct the cells of the range.
- **Example:**

  ```text
  =PAULI.WRITE_PAULI_REVERSED(PAULI.PARSE_PAULI("+XYZ",{0},{0}),"") | "+ZYX"
  ```

- **Method:** It writes the letters in reverse order, so that qubit 0 is last.

### `APPLY_GATE`

**In plain words:** Adds one gate of any kind to a tableau. Use it when the gate comes from data.

- **Call:** `=PAULI.APPLY_GATE(t, gate)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t` | range of cells | words (no unit) | Tableau range: n (1 to 16384 qubits), bit words, sign words; wide words as digit text. | n 1 to 16384; 4*n*ceil(n/64) bit words; ceil(2*n/64) sign words; padding bits 0 |
  | `gate` | range of cells | gate codes and qubit numbers | Gate triples row by row: kind 0 H, 1 S, 2 SDag, 3 X, 4 Y, 5 Z, 6 CX, 7 CZ, 8 SWAP; indices 0 to n-1, distinct for two-qubit gates; b=0 for single-qubit gates. Exactly one triple. | kind 0 to 8; qubit numbers 0 to n-1; exactly one triple |

- **Result:** One row: n qubits, bit words, sign words; wide words as digit text.
- **Errors:**
  - `#NUM!`: a range has the wrong shape: a count that is out of range, a phase above 3, a word that is not a whole number from 0 to 18446744073709551615, or a gate kind above 8. Correct the cells of the range.
  - `#VALUE!`: the tableau is not symplectic (it cannot come from a real Clifford operation). Check the source of the tableau.
- **Example:**

  ```text
  =PAULI.WRITE_TABLEAU(PAULI.APPLY_GATE(PAULI.PARSE_TABLEAU("+XI,+IX,+ZI,+IZ",{0,0,0,0,0,0,0,0},{0}),{6,0,1}),"") | "+XX,+IX,+ZI,+ZZ"
  ```

- **Method:** It checks the gate and calls the function for that gate.

### `APPLY_CIRCUIT`

**In plain words:** Adds a whole list of gates to a tableau. It checks all gates first, so a bad list changes nothing.

- **Call:** `=PAULI.APPLY_CIRCUIT(t, gates)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t` | range of cells | words (no unit) | Tableau range: n (1 to 16384 qubits), bit words, sign words; wide words as digit text. | n 1 to 16384; 4*n*ceil(n/64) bit words; ceil(2*n/64) sign words; padding bits 0 |
  | `gates` | range of cells | gate codes and qubit numbers | Gate triples row by row: kind 0 H, 1 S, 2 SDag, 3 X, 4 Y, 5 Z, 6 CX, 7 CZ, 8 SWAP; indices 0 to n-1, distinct for two-qubit gates; b=0 for single-qubit gates. | kind 0 to 8; qubit numbers 0 to n-1 |

- **Result:** One row: n qubits, bit words, sign words; wide words as digit text.
- **Errors:**
  - `#NUM!`: a range has the wrong shape: a count that is out of range, a phase above 3, a word that is not a whole number from 0 to 18446744073709551615, or a gate kind above 8. Correct the cells of the range.
  - `#VALUE!`: the tableau is not symplectic (it cannot come from a real Clifford operation). Check the source of the tableau.
- **Example:**

  ```text
  =PAULI.WRITE_TABLEAU(PAULI.APPLY_CIRCUIT(PAULI.PARSE_TABLEAU("+XI,+IX,+ZI,+IZ",{0,0,0,0,0,0,0,0},{0}),{0,0,0;6,0,1}),"") | "+ZI,+IX,+XX,+ZZ"
  ```

- **Method:** It checks each gate and then applies them in order.

### `INVERT_CIRCUIT`

**In plain words:** Gives you the circuit that undoes a list of gates.

- **Call:** `=PAULI.INVERT_CIRCUIT(n, gates, out)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | number (whole) | qubits | Qubit count, integer 1 to 16384. | 1 to 16384 |
  | `gates` | range of cells | gate codes and qubit numbers | Gate triples row by row: kind 0 H, 1 S, 2 SDag, 3 X, 4 Y, 5 Z, 6 CX, 7 CZ, 8 SWAP; indices 0 to n-1, distinct for two-qubit gates; b=0 for single-qubit gates. | kind 0 to 8; qubit numbers 0 to n-1 |
  | `out` | range of cells | gate codes and qubit numbers | Output gate triples, exactly as many as gates. | kind 0 to 8; qubit numbers 0 to n-1; output gate triples, exactly as many as gates |

- **Result:** Gate triples as rows, in inverse time order.
- **Errors:**
  - `#NUM!`: `n` is not a whole number from 1 to 16384. Give a whole number in that range. Or a range has the wrong shape: a count that is out of range, a phase above 3, a word that is not a whole number from 0 to 18446744073709551615, or a gate kind above 8. Correct the cells of the range.
  - `#VALUE!`: a storage range is too small. Give at least the size that the Inputs table names.
- **Example:**

  ```text
  =PAULI.INVERT_CIRCUIT(2,{1,0,0;6,0,1},{0,0,0;0,0,0}) | [[6,0,1],[2,0,0]]
  ```

- **Method:** It reverses the order of the gates and replaces each gate by its inverse.

### `CANCEL_INVERSE_PAIRS`

**In plain words:** Removes adjacent gates that undo each other. It can find more pairs after a removal.

- **Call:** `=PAULI.CANCEL_INVERSE_PAIRS(n, gates)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | number (whole) | qubits | Qubit count, integer 1 to 16384. | 1 to 16384 |
  | `gates` | range of cells | gate codes and qubit numbers | Gate triples row by row: kind 0 H, 1 S, 2 SDag, 3 X, 4 Y, 5 Z, 6 CX, 7 CZ, 8 SWAP; indices 0 to n-1, distinct for two-qubit gates; b=0 for single-qubit gates. | kind 0 to 8; qubit numbers 0 to n-1 |

- **Result:** One row: retained count in gates, then retained kind,a,b triples.
- **Errors:**
  - `#NUM!`: `n` is not a whole number from 1 to 16384. Give a whole number in that range. Or a range has the wrong shape: a count that is out of range, a phase above 3, a word that is not a whole number from 0 to 18446744073709551615, or a gate kind above 8. Correct the cells of the range.
- **Example:**

  ```text
  =PAULI.CANCEL_INVERSE_PAIRS(2,{0,0,0;0,0,0;6,0,1}) | [[1,6,0,1]]
  ```

- **Method:** It scans the gates and removes each pair of inverse gates that nothing separates.

### `PROPAGATE_PAULI`

**In plain words:** Follows a Pauli string forward through a circuit.

- **Call:** `=PAULI.PROPAGATE_PAULI(gates, p)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gates` | range of cells | gate codes and qubit numbers | Gate triples row by row: kind 0 H, 1 S, 2 SDag, 3 X, 4 Y, 5 Z, 6 CX, 7 CZ, 8 SWAP; indices 0 to n-1, distinct for two-qubit gates; b=0 for single-qubit gates. | kind 0 to 8; qubit numbers 0 to n-1 |
  | `p` | range of cells | words (no unit) | Pauli range: n (1 to 16384 qubits), phase (0 to 3), x words, z words; wide words as digit text. | n 1 to 16384; phase 0 to 3; each word 0 to 18446744073709551615 |

- **Result:** One row: n qubits, phase modulo 4, x words, z words; wide words as digit text.
- **Errors:**
  - `#NUM!`: a range has the wrong shape: a count that is out of range, a phase above 3, a word that is not a whole number from 0 to 18446744073709551615, or a gate kind above 8. Correct the cells of the range.
- **Example:**

  ```text
  =PAULI.WRITE_PAULI(PAULI.PROPAGATE_PAULI({0,0,0;6,0,1},PAULI.PARSE_PAULI("XI",{0},{0})),"") | "+ZI"
  ```

- **Method:** It applies the gates one by one to the Pauli string, with the exact phase.

### `PROPAGATE_PAULI_BACK`

**In plain words:** Follows a Pauli string backward through a circuit.

- **Call:** `=PAULI.PROPAGATE_PAULI_BACK(gates, p)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gates` | range of cells | gate codes and qubit numbers | Gate triples row by row: kind 0 H, 1 S, 2 SDag, 3 X, 4 Y, 5 Z, 6 CX, 7 CZ, 8 SWAP; indices 0 to n-1, distinct for two-qubit gates; b=0 for single-qubit gates. | kind 0 to 8; qubit numbers 0 to n-1 |
  | `p` | range of cells | words (no unit) | Pauli range: n (1 to 16384 qubits), phase (0 to 3), x words, z words; wide words as digit text. | n 1 to 16384; phase 0 to 3; each word 0 to 18446744073709551615 |

- **Result:** One row: n qubits, phase modulo 4, x words, z words; wide words as digit text.
- **Errors:**
  - `#NUM!`: a range has the wrong shape: a count that is out of range, a phase above 3, a word that is not a whole number from 0 to 18446744073709551615, or a gate kind above 8. Correct the cells of the range.
- **Example:**

  ```text
  =PAULI.WRITE_PAULI(PAULI.PROPAGATE_PAULI_BACK({0,0,0;6,0,1},PAULI.PARSE_PAULI("XX",{0},{0})),"") | "+ZI"
  ```

- **Method:** It applies the inverse gates, last gate first, to the Pauli string.

### `SYNTHESIS_BOUND`

**In plain words:** Tells you how many gates you must make room for before you ask for a circuit. It is an upper limit.

- **Call:** `=PAULI.SYNTHESIS_BOUND(n)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | number (whole) | qubits | Qubit count, integer 1 to 16384. | 1 to 16384 |

- **Result:** Gate-storage upper bound, in gates.
- **Errors:**
  - `#NUM!`: `n` is not a whole number from 1 to 16384. Give a whole number in that range.
- **Example:**

  ```text
  =PAULI.SYNTHESIS_BOUND(3) | 33
  ```

- **Method:** It checks `n` and evaluates the formula with whole numbers.

### `PAULI_TO_Z_BOUND`

**In plain words:** Tells you the largest number of gates needed to turn a nonidentity Pauli string into one Z letter.

- **Call:** `=PAULI.PAULI_TO_Z_BOUND(n)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | number (whole) | qubits | Qubit count, integer 1 to 16384. | 1 to 16384 |

- **Result:** Gate-storage upper bound, in gates.
- **Errors:**
  - `#NUM!`: `n` is not a whole number from 1 to 16384. Give a whole number in that range.
- **Example:**

  ```text
  =PAULI.PAULI_TO_Z_BOUND(3) | 9
  ```

- **Method:** It checks `n` and evaluates a closed formula for the largest number of gates.

### `SYNTHESIZE`

**In plain words:** Builds a circuit of gates for a Clifford operation that you have as a tableau. Use it to turn a table into steps that a machine can run.

- **Call:** `=PAULI.SYNTHESIZE(t, work, gates)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t` | range of cells | words (no unit) | Tableau range: n (1 to 16384 qubits), bit words, sign words; wide words as digit text. | n 1 to 16384; 4*n*ceil(n/64) bit words; ceil(2*n/64) sign words; padding bits 0 |
  | `work` | range of cells | words (no unit) | Scratch tableau range with the same qubit count as t. | same qubit count as the first tableau; n 1 to 16384 |
  | `gates` | range of cells | gate codes and qubit numbers | Gate triples row by row: kind 0 H, 1 S, 2 SDag, 3 X, 4 Y, 5 Z, 6 CX, 7 CZ, 8 SWAP; indices 0 to n-1, distinct for two-qubit gates; b=0 for single-qubit gates. Storage for at least synthesis_bound(n) triples. | kind 0 to 8; qubit numbers 0 to n-1; storage for at least synthesis_bound(n) triples |

- **Result:** One row: gate count, then kind,a,b triples in time order.
- **Errors:**
  - `#NUM!`: a range has the wrong shape: a count that is out of range, a phase above 3, a word that is not a whole number from 0 to 18446744073709551615, or a gate kind above 8. Correct the cells of the range.
  - `#VALUE!`: two ranges have different qubit counts. Give ranges with the same `n`. Or a storage range is too small. Give at least the size that the Inputs table names. Or the tableau is not symplectic (it cannot come from a real Clifford operation). Check the source of the tableau.
- **Example:**

  ```text
  =PAULI.SYNTHESIZE(PAULI.APPLY_H(PAULI.PARSE_TABLEAU("+X,+Z",{0,0,0,0},{0}),0),PAULI.PARSE_TABLEAU("+X,+Z",{0,0,0,0},{0}),{0,0,0;0,0,0;0,0,0;0,0,0;0,0,0;0,0,0}) | [[1,0,0,0]]
  ```

- **Method:** It clears the rows one qubit at a time with Hadamard, S, CX and swap gates, and it records each gate.

### `PAULI_TO_Z_CIRCUIT`

**In plain words:** Builds gates that turn a nonidentity Pauli string into one positive Z letter.

- **Call:** `=PAULI.PAULI_TO_Z_CIRCUIT(p, gates)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | range of cells | words (no unit) | Pauli range: n (1 to 16384 qubits), phase (0 to 3), x words, z words; wide words as digit text. Phase must be 0 or 2, weight positive. | n 1 to 16384; phase 0 to 3; each word 0 to 18446744073709551615; phase 0 or 2, weight 1 or more |
  | `gates` | range of cells | gate codes and qubit numbers | Gate triples row by row: kind 0 H, 1 S, 2 SDag, 3 X, 4 Y, 5 Z, 6 CX, 7 CZ, 8 SWAP; indices 0 to n-1, distinct for two-qubit gates; b=0 for single-qubit gates. Storage for at least 3*weight(p) triples. | kind 0 to 8; qubit numbers 0 to n-1; storage for at least 3*weight(p) triples |

- **Result:** One row: gate count, target qubit index, then kind,a,b triples.
- **Errors:**
  - `#NUM!`: a range has the wrong shape: a count that is out of range, a phase above 3, a word that is not a whole number from 0 to 18446744073709551615, or a gate kind above 8. Correct the cells of the range.
  - `#VALUE!`: a storage range is too small. Give at least the size that the Inputs table names.
- **Example:**

  ```text
  =PAULI.PAULI_TO_Z_CIRCUIT(PAULI.PARSE_PAULI("+X",{0},{0}),{0,0,0;0,0,0;0,0,0}) | [[1,0,0,0,0]]
  ```

- **Method:** It uses H, S and CX gates to move the Pauli letters onto one qubit and to turn them into `Z`.

<<<<<<< HEAD
### `STATE_WORK_LEN`

**In plain words:** Tells how many words of work memory the measurement functions need (`4 words(n)`).

- **Call:** `=PAULI.STATE_WORK_LEN(n)`
=======
### `RANDOM_CLIFFORD`

**In plain words:** Makes a random Clifford operation, where each possible operation is equally likely. Use it to test a program with random circuits.

- **Call:** `=PAULI.RANDOM_CLIFFORD(n)`
>>>>>>> 2037173f5e16a775f741bad329d3bb5d56fe05f8
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
<<<<<<< HEAD
  | `n` | number (whole) | count or bit | Qubit count, integer 1 to 16384. | see meaning |

- **Result:** Work words, a whole number.
- **Errors:**
  - `#NUM!`: a number is not a whole number in its range (a qubit number not less than `n`, `random_bit` not 0 or 1, `n` not 1 to 16384), or a range has the wrong shape, or a Pauli range has a phase that is not 0 or 2. Correct the input.
  - `#VALUE!`: the tableau is not symplectic, or the two states have different qubit counts. Check the source of the tableau.
- **Example:**

  ```text
  =PAULI.STATE_WORK_LEN(70) | 8
  ```

- **Method:** It returns 4*ceil(n/64).

### `CANONICAL_ROWS_LEN`

**In plain words:** Gives the row words of the canonical form.

- **Call:** `=PAULI.CANONICAL_ROWS_LEN(n)`
=======
  | `n` | number | qubits | Qubit count, integer 1 to 16384. | 1 to 16384, a whole number |

- **Result:** One row: n qubits, bit words, sign words; wide words as digit text. The result changes at each recalculation.
- **Errors:**
  - `#NUM!`: `n` is not a whole number from 1 to 16384. Give a valid qubit count.
- **Example:**

  ```text
  =LEN(PAULI.WRITE_TABLEAU(PAULI.RANDOM_CLIFFORD(1),"")) | 5
  ```

- **Method:** It draws random 64-bit words from the host and builds the tableau from them, as the Rust function `random_clifford` does.

### `RANDOM_PAULI`

**In plain words:** Makes a random Pauli string with a real sign. Each string, including the identity, is equally likely.

- **Call:** `=PAULI.RANDOM_PAULI(n)`
>>>>>>> 2037173f5e16a775f741bad329d3bb5d56fe05f8
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
<<<<<<< HEAD
  | `n` | number (whole) | count or bit | Qubit count, integer 1 to 16384. | see meaning |

- **Result:** Row words, a whole number.
- **Errors:**
  - `#NUM!`: a number is not a whole number in its range (a qubit number not less than `n`, `random_bit` not 0 or 1, `n` not 1 to 16384), or a range has the wrong shape, or a Pauli range has a phase that is not 0 or 2. Correct the input.
  - `#VALUE!`: the tableau is not symplectic, or the two states have different qubit counts. Check the source of the tableau.
- **Example:**

  ```text
  =PAULI.CANONICAL_ROWS_LEN(2) | 4
  ```

- **Method:** It returns 2*n*ceil(n/64).

### `ZERO_STATE`

**In plain words:** Makes the state of `n` qubits that are all `|0>`.

- **Call:** `=PAULI.ZERO_STATE(n)`
=======
  | `n` | number | qubits | Qubit count, integer 1 to 16384. | 1 to 16384, a whole number |

- **Result:** One row: n qubits, phase 0 or 2, x words, z words; wide words as digit text. The result changes at each recalculation.
- **Errors:**
  - `#NUM!`: `n` is not a whole number from 1 to 16384. Give a valid qubit count.
- **Example:**

  ```text
  =PAULI.WEIGHT(PAULI.RANDOM_PAULI(3))<=3 | true
  ```

- **Method:** It draws random 64-bit words from the host for the x bits, the z bits and the sign, as the Rust function `random_pauli` does.

### `RANDOM_PAULI_NONIDENTITY`

**In plain words:** Makes a random Pauli string with a real sign and at least one letter other than I.

- **Call:** `=PAULI.RANDOM_PAULI_NONIDENTITY(n)`
>>>>>>> 2037173f5e16a775f741bad329d3bb5d56fe05f8
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
<<<<<<< HEAD
  | `n` | number (whole) | count or bit | Qubit count, integer 1 to 16384. | see meaning |

- **Result:** One row: n qubits, bit words, sign words.
- **Errors:**
  - `#NUM!`: a number is not a whole number in its range (a qubit number not less than `n`, `random_bit` not 0 or 1, `n` not 1 to 16384), or a range has the wrong shape, or a Pauli range has a phase that is not 0 or 2. Correct the input.
  - `#VALUE!`: the tableau is not symplectic, or the two states have different qubit counts. Check the source of the tableau.
- **Example:**

  ```text
  =PAULI.ZERO_STATE(1) | [[1,1,0,0,1,0]]
  ```

- **Method:** It writes the identity tableau: destabilizers X and stabilizers Z.

### `STATE_APPLY_GATE`

**In plain words:** Runs one gate on a state.

- **Call:** `=PAULI.STATE_APPLY_GATE(t, gate)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t` | range of cells | words (no unit) | State range: n (1 to 16384 qubits), bit words, sign words; wide words as digit text. | see meaning |
  | `gate` | range of cells | words (no unit) | Gate triples row by row: kind 0 H, 1 S, 2 SDag, 3 X, 4 Y, 5 Z, 6 CX, 7 CZ, 8 SWAP; indices 0 to n-1, distinct for two-qubit gates; b=0 for single-qubit gates. Exactly one triple. | see meaning |

- **Result:** One row: outcome (1 is eigenvalue -1), random (1 when random), n qubits, bit words, sign words.
- **Errors:**
  - `#NUM!`: a number is not a whole number in its range (a qubit number not less than `n`, `random_bit` not 0 or 1, `n` not 1 to 16384), or a range has the wrong shape, or a Pauli range has a phase that is not 0 or 2. Correct the input.
  - `#VALUE!`: the tableau is not symplectic, or the two states have different qubit counts. Check the source of the tableau.
- **Example:**

  ```text
  =PAULI.STATE_APPLY_GATE(PAULI.ZERO_STATE(1),{0,0,0}) | [[1,0,1,1,0,0]]
  ```

- **Method:** It applies the gate rules of the tableau to its rows.

### `STATE_APPLY_CIRCUIT`

**In plain words:** Runs a list of gates on a state, in time order.

- **Call:** `=PAULI.STATE_APPLY_CIRCUIT(t, gates)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t` | range of cells | words (no unit) | State range: n (1 to 16384 qubits), bit words, sign words; wide words as digit text. | see meaning |
  | `gates` | range of cells | words (no unit) | Gate triples row by row: kind 0 H, 1 S, 2 SDag, 3 X, 4 Y, 5 Z, 6 CX, 7 CZ, 8 SWAP; indices 0 to n-1, distinct for two-qubit gates; b=0 for single-qubit gates. | see meaning |

- **Result:** One row: outcome (1 is eigenvalue -1), random (1 when random), n qubits, bit words, sign words.
- **Errors:**
  - `#NUM!`: a number is not a whole number in its range (a qubit number not less than `n`, `random_bit` not 0 or 1, `n` not 1 to 16384), or a range has the wrong shape, or a Pauli range has a phase that is not 0 or 2. Correct the input.
  - `#VALUE!`: the tableau is not symplectic, or the two states have different qubit counts. Check the source of the tableau.
- **Example:**

  ```text
  =PAULI.STATE_APPLY_CIRCUIT(PAULI.ZERO_STATE(2),{0,0,0;6,0,1}) | [[2,0,1,2,0,3,0,0,3,0]]
  ```

- **Method:** It checks all gates, then applies them in order.

### `EXPECTATION`

**In plain words:** Gives the mean value of a Hermitian Pauli string on the state: -1, 0 or 1. The state does not change.

- **Call:** `=PAULI.EXPECTATION(t, p)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t` | range of cells | words (no unit) | State range: n (1 to 16384 qubits), bit words, sign words; wide words as digit text. | see meaning |
  | `p` | range of cells | words (no unit) | Pauli range: n in 1 to 16384 qubits, phase 0 or 2 (a sign), x words, z words; wide words as digit text. | see meaning |

- **Result:** 1, -1 or 0.
- **Errors:**
  - `#NUM!`: a number is not a whole number in its range (a qubit number not less than `n`, `random_bit` not 0 or 1, `n` not 1 to 16384), or a range has the wrong shape, or a Pauli range has a phase that is not 0 or 2. Correct the input.
  - `#VALUE!`: the tableau is not symplectic, or the two states have different qubit counts. Check the source of the tableau.
- **Example:**

  ```text
  =PAULI.EXPECTATION(PAULI.ZERO_STATE(1),PAULI.PARSE_PAULI("+Z",{0},{0})) | 1
  ```

- **Method:** It reads the sign of the string when it is in the stabilizer group, else 0.

### `MEASURE_Z`

**In plain words:** Measures one qubit in the Z basis. If the result is not certain, it is the bit that you give, and the state collapses to match.

- **Call:** `=PAULI.MEASURE_Z(t, q, random_bit)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t` | range of cells | words (no unit) | State range: n (1 to 16384 qubits), bit words, sign words; wide words as digit text. | see meaning |
  | `q` | number (whole) | qubit number, from 0 | Qubit index, integer 0 to n-1. | see meaning |
  | `random_bit` | number (whole) | count or bit | Outcome for a random result, 0 for the eigenvalue +1 or 1 for -1. | see meaning |

- **Result:** One row: outcome (1 is eigenvalue -1), random (1 when random), n qubits, bit words, sign words.
- **Errors:**
  - `#NUM!`: a number is not a whole number in its range (a qubit number not less than `n`, `random_bit` not 0 or 1, `n` not 1 to 16384), or a range has the wrong shape, or a Pauli range has a phase that is not 0 or 2. Correct the input.
  - `#VALUE!`: the tableau is not symplectic, or the two states have different qubit counts. Check the source of the tableau.
- **Example:**

  ```text
  =PAULI.MEASURE_Z(PAULI.STATE_APPLY_GATE(PAULI.ZERO_STATE(1),{0,0,0}),0,1) | [[1,1,1,1,0,0,1,2]]
  ```

- **Method:** It finds a stabilizer that anticommutes with Z; if there is none the outcome is fixed and is read from the sign.

### `MEASURE_PAULI`

**In plain words:** Measures any Hermitian Pauli string (phase +1 or -1).

- **Call:** `=PAULI.MEASURE_PAULI(t, p, random_bit)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t` | range of cells | words (no unit) | State range: n (1 to 16384 qubits), bit words, sign words; wide words as digit text. | see meaning |
  | `p` | range of cells | words (no unit) | Pauli range: n in 1 to 16384 qubits, phase 0 or 2 (a sign), x words, z words; wide words as digit text. | see meaning |
  | `random_bit` | number (whole) | count or bit | Outcome for a random result, 0 for the eigenvalue +1 or 1 for -1. | see meaning |

- **Result:** One row: outcome (1 is eigenvalue -1), random (1 when random), n qubits, bit words, sign words.
- **Errors:**
  - `#NUM!`: a number is not a whole number in its range (a qubit number not less than `n`, `random_bit` not 0 or 1, `n` not 1 to 16384), or a range has the wrong shape, or a Pauli range has a phase that is not 0 or 2. Correct the input.
  - `#VALUE!`: the tableau is not symplectic, or the two states have different qubit counts. Check the source of the tableau.
- **Example:**

  ```text
  =PAULI.MEASURE_PAULI(PAULI.STATE_APPLY_GATE(PAULI.ZERO_STATE(1),{0,0,0}),PAULI.PARSE_PAULI("+X",{0},{0}),1) | [[0,0,1,0,1,1,0,0]]
  ```

- **Method:** It uses the same rule as MEASURE_Z on the Pauli string.

### `RESET_Z`

**In plain words:** Sets a qubit to `|0>`: it measures Z and flips the qubit if the result was -1.

- **Call:** `=PAULI.RESET_Z(t, q, random_bit)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t` | range of cells | words (no unit) | State range: n (1 to 16384 qubits), bit words, sign words; wide words as digit text. | see meaning |
  | `q` | number (whole) | qubit number, from 0 | Qubit index, integer 0 to n-1. | see meaning |
  | `random_bit` | number (whole) | count or bit | Outcome for a random result, 0 for the eigenvalue +1 or 1 for -1. | see meaning |

- **Result:** One row: outcome (1 is eigenvalue -1), random (1 when random), n qubits, bit words, sign words.
- **Errors:**
  - `#NUM!`: a number is not a whole number in its range (a qubit number not less than `n`, `random_bit` not 0 or 1, `n` not 1 to 16384), or a range has the wrong shape, or a Pauli range has a phase that is not 0 or 2. Correct the input.
  - `#VALUE!`: the tableau is not symplectic, or the two states have different qubit counts. Check the source of the tableau.
- **Example:**

  ```text
  =PAULI.RESET_Z(PAULI.STATE_APPLY_GATE(PAULI.ZERO_STATE(1),{3,0,0}),0,0) | [[1,0,1,1,0,0,1,0]]
  ```

- **Method:** It measures, then flips the qubit with X when the outcome is -1.

### `STABILIZER_CANONICAL_FORM`

**In plain words:** Writes a unique form of the stabilizer rows, so that equal states give equal cells.

- **Call:** `=PAULI.STABILIZER_CANONICAL_FORM(t)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t` | range of cells | words (no unit) | State range: n (1 to 16384 qubits), bit words, sign words; wide words as digit text. | see meaning |

- **Result:** One row: n qubits, row words, sign words.
- **Errors:**
  - `#NUM!`: a number is not a whole number in its range (a qubit number not less than `n`, `random_bit` not 0 or 1, `n` not 1 to 16384), or a range has the wrong shape, or a Pauli range has a phase that is not 0 or 2. Correct the input.
  - `#VALUE!`: the tableau is not symplectic, or the two states have different qubit counts. Check the source of the tableau.
- **Example:**

  ```text
  =PAULI.STABILIZER_CANONICAL_FORM(PAULI.STATE_APPLY_GATE(PAULI.ZERO_STATE(1),{0,0,0})) | [[1,1,0,0]]
  ```

- **Method:** It reduces the stabilizer rows by Gaussian elimination to one fixed form.

### `STATES_EQUAL`

**In plain words:** Tells if two states of the same size are the same state.

- **Call:** `=PAULI.STATES_EQUAL(a, b)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | range of cells | words (no unit) | State range: n (1 to 16384 qubits), bit words, sign words; wide words as digit text. | see meaning |
  | `b` | range of cells | words (no unit) | State range with the same qubit count as a. | see meaning |

- **Result:** TRUE or FALSE.
- **Errors:**
  - `#NUM!`: a number is not a whole number in its range (a qubit number not less than `n`, `random_bit` not 0 or 1, `n` not 1 to 16384), or a range has the wrong shape, or a Pauli range has a phase that is not 0 or 2. Correct the input.
  - `#VALUE!`: the tableau is not symplectic, or the two states have different qubit counts. Check the source of the tableau.
- **Example:**

  ```text
  =PAULI.STATES_EQUAL(PAULI.ZERO_STATE(2),PAULI.STATE_APPLY_GATE(PAULI.ZERO_STATE(2),{0,0,0})) | false
  ```

- **Method:** It tests that each stabilizer of a has value +1 on b, with the same qubit count.
=======
  | `n` | number | qubits | Qubit count, integer 1 to 16384. | 1 to 16384, a whole number |

- **Result:** One row: n qubits, phase 0 or 2, x words, z words; wide words as digit text. The weight is 1 or more. The result changes at each recalculation.
- **Errors:**
  - `#NUM!`: `n` is not a whole number from 1 to 16384. Give a valid qubit count.
- **Example:**

  ```text
  =PAULI.WEIGHT(PAULI.RANDOM_PAULI_NONIDENTITY(1)) | 1
  ```

- **Method:** It draws as `RANDOM_PAULI` does and draws again when the string is the identity, as the Rust function `random_pauli_nonidentity` does.
>>>>>>> 2037173f5e16a775f741bad329d3bb5d56fe05f8

## Errors

A function that fails shows a cell error. Hover over the cell to read the message. The message gives the failed input and the reason.

| Cell | Cause |
|---|---|
| `#NUM!` | An input is not valid: a count or index is out of range, a number is not a whole number, or a word is not an exact integer. |
| `#VALUE!` | Any other failure: ranges of different size, a parse failure, a storage range that is too small, a tableau that is not symplectic. |

`#N/A` is in the error factory, but no Pauli error gives it. An unexpected JavaScript error is not mapped; Excel shows its own error.

## Number types

Excel gives the functions double precision numbers only. A number is exact for whole values up to 9007199254740991 (2^53 - 1). Larger 64-bit words go in as digit text, and results give them back as digit text. All algebraic values have no unit. Counts are in bits, words, qubits or gates, as each function names. The Rust core computes with exact bits and whole numbers and uses no floating point, so the results have no rounding error. There is no single precision form in Excel.

## Accuracy

The results are exact, with no rounding. The test suite replays the results of the reference values (from numpy matrices, exact sympy values and a bit-level model) through the add-in code and compares them as text. The largest error is 0: every compared value is equal. The examples on this page are run again by a test, and the test compares each result with this page.

## Release notes

Newest first. There is no Excel release yet: both add-ins are in this repository only.

- Unreleased: the Office add-in (`PAULI.*`, 53 functions) and the XLL add-in (the same 53 functions, for 64-bit Excel for Windows). This guide lists the five error kinds of the core library and says which functions each binding has.
- Unreleased: the C library `capi/`, which the XLL uses, is in this repository and in no package registry.
- JavaScript 0.1.1 (2026-12-11): first release of the npm package `@ricemath/pauli`, the WebAssembly module and wrapper that the Office add-in uses.

The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-pauli/blob/main/CHANGELOG.md).

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-pauli/issues).

## Technical notes

The rest of this page is for maintainers.

### How it works

`excel/src/functions.html` is the shared runtime page. It loads Office.js and
`register.js`. After `Office.onReady`, the runtime fetches `pauli.wasm`, calls
`load`, installs the module with `setEngine`, sets the Office error factory, and
associates each id with its TypeScript function through `CustomFunctions.associate`.
The manifest uses a long-lived shared runtime and namespace `PAULI`.

`excel/tools/addin.mjs` generates `excel/generated/functions.json` from the JSDoc
in `excel/src/`. The metadata gives Excel names, parameter descriptions, and
result shapes. Reserved ABI members are excluded. `functions-json --check`
compares the checked-in JSON with the generated content without changing it.

The adapters call `wasm/js/pauli.js`, which marshals records into the wasm ABI.
Rust supplies the exact integer and bit operations through the wasm and C
wrappers. The add-in has no runtime package dependency; Office.js is loaded by
the host page. The build rewrites TypeScript imports to JavaScript and copies the
wrapper, metadata, manifest, runtime page, and available wasm module into the
output tree, preserving relative paths.

### Build and sideload

Owner steps (not run by the gate):

1. Install Node 22 with type stripping support, Rust, the wasm target, and the
   host JavaScript tools listed below. Install the target once with
   `rustup target add wasm32-unknown-unknown`.
2. From the repository root, build the module and stage it at the path the
   add-in builder expects:

   ```sh
   nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-pauli-wasm --target wasm32-unknown-unknown
   mkdir -p target/wasm
   cp target/wasm32-unknown-unknown/release/ricemath_pauli_wasm.wasm target/wasm/pauli.wasm
   node excel/tools/addin.mjs build target/excel/dist
   ```

3. Serve `target/excel/dist` over HTTPS on `localhost:3000`, using a locally
   trusted certificate. Keep its directory structure. The manifest URLs are
   sideload placeholders, not a deployed service. They point to
   `https://localhost:3000/excel/src/functions.html`,
   `https://localhost:3000/excel/src/register.js`, and
   `https://localhost:3000/excel/generated/functions.json`. The wasm file is
   beside the runtime page at `excel/src/pauli.wasm`.
4. In an Excel host that supports custom functions and SharedRuntime, use
   **Insert > Add-ins > Upload My Add-in** and select
   `target/excel/dist/excel/manifest.xml`. Availability depends on the host and
   its sideload policy. Enter `=PAULI.WORDS(70)` to check loading.
5. The online `office-addin-manifest validate target/excel/dist/excel/manifest.xml`
   command is an owner check, using the separately installed manifest validator.
   The gate performs only the repository offline manifest check. No gate step
   serves HTTPS, opens Excel, uploads an add-in, or publishes anything.

### Lint and tests

The owner installs host tools outside the repository:

```sh
npm install --prefix ~/.local/share/ricemath-js-tools typescript eslint typescript-eslint prettier @types/node
export PATH="$HOME/.local/share/ricemath-js-tools/node_modules/.bin:$PATH"
```

`RICEMATH_JS_TOOLS` may select a different host tool prefix. No `npm install`
runs in the gate. TypeScript stays erasable; the Excel package is private.
Any lint exception must use `// eslint-disable-next-line <rule> -- <reason>`.
The new example and tests need no exceptions.

Run `nice -n 10 tools/gate.sh` from the repository root. The Excel steps check:

- `node excel/tools/addin.mjs functions-json --check` for JSDoc/JSON parity.
- `tsc -p excel/tsconfig.json --noEmit`, then strict, erasable Node test types.
- ESLint with `excel/eslint.config.mjs` and zero warnings on src and tests;
  `prettier --config excel/package.json --check excel` on the whole add-in tree.
- `node excel/tools/addin.mjs check-manifest` for offline manifest structure,
  namespace, version, resource references, and local asset paths.
- Every `excel/tests/*.test.ts` under Node against the built wasm module and
  native fixture results, without Excel. Coverage includes fixture replay,
  dispatch and errors, runtime association, build output, and this document.
- `node excel/tools/addin.mjs build target/excel/dist` for the staged add-in.

Missing host tools or wasm target produce explicit `SKIPPED:` lines. A successful
full gate exits 0 and ends with `GATE GREEN`. The gate also checks the Rust core
and the other language bindings.

After the gate builds `target/wasm/pauli.wasm`, run only the document tests with:

```sh
RICEMATH_PAULI_WASM="$PWD/target/wasm/pauli.wasm" node --experimental-strip-types --test excel/tests/docs.test.ts
```

The tests compare the example output line by line, report the first changed line,
compare the source block byte for byte, and check every metadata id and section.
Each new test has a ten-second timeout; no Excel instance or network is required.

### Example source

`excel/examples/example.ts` loads its first argument with `load`, then calls
`setEngine`. Run it from the repository root:

```sh
node --experimental-strip-types excel/examples/example.ts target/wasm/pauli.wasm
```

The first five formulas of the Quick start cover storage, Pauli weight, tableau storage, synthesis,
and text conversion. The last two show error cells with their hover messages.
Numeric results print 12 significant digits. These formulas use English Excel
separators and array constants; other locales may use different separators.

```ts
import { readFile } from "node:fs/promises";
import { load } from "../../wasm/js/pauli.js";
import { setEngine } from "../src/engine.ts";
import * as f from "../src/functions.ts";

const modulePath = process.argv[2];
if (!modulePath) throw new Error("Usage: node excel/examples/example.ts <module.wasm>");
setEngine(await load(await readFile(modulePath)));

function show(formula: string, calculate: () => number | string): void {
  try {
    const value = calculate();
    console.log(`${formula} | ${typeof value === "number" ? value.toPrecision(12) : value}`);
  } catch (error: unknown) {
    if (!(error instanceof Error)) throw error;
    console.log(`${formula} | ${error.message}`);
  }
}

console.log("Formula | Result");
show("=PAULI.WORDS(70)", (): number => f.words(70));
show("=PAULI.WEIGHT({3,0,3,6})", (): number => f.weight([[3, 0, 3, 6]]));
show("=PAULI.TABLEAU_BITS_LEN(3)", (): number => f.tableau_bits_len(3));
show("=PAULI.SYNTHESIS_BOUND(3)", (): number => f.synthesis_bound(3));
show('=PAULI.WRITE_PAULI(PAULI.PARSE_PAULI("-XYZ",{0},{0}),"")', (): string =>
  f.write_pauli(f.parse_pauli("-XYZ", [[0]], [[0]]), ""),
);
show("=PAULI.WORDS(-1)", (): number => f.words(-1));
show('=PAULI.PARSE_PAULI("?",{0},{0})', (): string =>
  JSON.stringify(f.parse_pauli("?", [[0]], [[0]])),
);
```

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-pauli/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-pauli/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
