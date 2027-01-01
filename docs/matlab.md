# ricemath.pauli, for MATLAB and Octave

**Languages:** [Rust](https://github.com/ricemath/ricemath-pauli/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-pauli/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-pauli/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-pauli/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-pauli/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-pauli/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-pauli/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-pauli/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-pauli/blob/main/docs/pages/under-construction.md#ada) | [Kotlin](https://github.com/ricemath/ricemath-pauli/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-pauli/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-pauli/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-pauli/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-pauli/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-pauli/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-pauli/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-pauli/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-pauli/blob/main/vb/README.md)

This library helps you work with the building blocks of quantum computers.
A quantum computer has parts called qubits. A qubit is the quantum version of a bit.
Engineers must often check what a circuit of simple steps does to a qubit.
This library gives the exact answer for a large family of such circuits.
It uses only whole numbers and bits, so the answers have no rounding errors.
Researchers and software teams use it to test quantum error correction and to build simulators.
Example: you write a circuit of 3 qubits with 10 steps. You ask what the circuit does to the string `XZI`. The library gives the new string, for example `-YZZ`, at once.

- **Qubit:** the quantum version of a bit. The library counts qubits from 0.
- **Pauli string:** one letter for each qubit. The letters are `I` (do nothing), `X`, `Y` and `Z`. Example: `XZI`.
- **Phase:** a sign that goes with a Pauli string. It is `+1`, `+i`, `-1` or `-i`. In text it is `+`, `+i`, `-` or `-i`.
- **Clifford operation:** a quantum step that turns each Pauli string into another Pauli string. Gates such as H, S and CX are Clifford operations.
- **Gate:** one simple step on one or two qubits.
- **Circuit:** a list of gates, in time order.
- **Tableau:** a table that stores a Clifford operation. It holds the result of the operation for each single-qubit `X` and `Z`.
- **Conjugation:** the way a Clifford operation changes a Pauli string.
- **Weight:** the number of qubits where a Pauli string is not `I`.
- **Support:** the list of qubits where a Pauli string is not `I`.
- **Commute:** two Pauli strings commute when the order of their product does not matter. Otherwise they anticommute.
- **Symplectic:** a rule for the bits of a tableau. A tableau from a real Clifford operation obeys it.
- **Word:** a block of 64 bits. You give the library storage made of words.
- **Storage:** the memory that you own. The library writes its results into it. The Rust core never allocates memory. The MATLAB and Octave gateway allocates the result arrays.

In every function, a qubit count `n` is from 1 to 16384 unless a line says more. A size error means that your storage has the wrong length.

## Install

The functions are in this repository, in no package registry. Build from a checkout.
A MEX gateway is a compiled function that MATLAB or Octave can call.
Each gateway must match your platform and your MATLAB or Octave binary interface.
The checked platform is Linux with Octave. Other platforms need a local build and local checks.
No import is needed. Use the full name `ricemath.pauli.<function>`.

### Build with Octave

These commands target Linux. Use Octave 8 or later and its development tools (`mkoctfile`).
You also need Rust 1.85 or later and Python 3. From the repository
root, build the static C library and gateway with these commands (two cargo jobs):

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-pauli-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_pauli_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_pauli_mex.mex
```

In Octave, also from the repository root:

```matlab-setup
addpath(fullfile(pwd, 'matlab/src'), fullfile(pwd, 'matlab/generated'), ...
        fullfile(pwd, 'target/matlab'));
```

To build a local binary package, add the builder and select an output directory **outside** the
repository. The builder leaves `ricemath-pauli-<version>.tar.gz` in that directory.

```matlab-setup
addpath(fullfile(pwd, 'matlab/pkg'));
archive = build_pkg(tempname(), fullfile(pwd, 'target/matlab/ricemath_pauli_mex.mex'));
pkg('install', '-local', archive);
pkg('load', 'ricemath-pauli');
```

For later Octave sessions, `pkg load ricemath-pauli` supplies the installed functions without
repository paths. `pkg uninstall -local ricemath-pauli` removes the local installation.

### Build with MATLAB

Build the static C library as above. With a configured C compiler, the corresponding Linux MATLAB
command is:

```matlab-setup
mex('-R2018a', '-Icapi/include', '-Imatlab/src', '-Imatlab/generated', ...
    'matlab/src/mex_core.c', 'target/release/libricemath_pauli_capi.a', ...
    '-ldl', '-lpthread', '-lm', '-outdir', 'target/matlab', '-output', 'ricemath_pauli_mex');
addpath(fullfile(pwd, 'matlab/src'), fullfile(pwd, 'matlab/generated'), ...
        fullfile(pwd, 'target/matlab'));
```

Library suffixes and system link flags vary by platform. MATLAB execution has not been checked.
The build command selects the R2018a MEX interface. MATLAB R2018a or later is required for that command; compatibility is unverified. Run MATLAB `checkcode` and the example
on your installation before use. `build_pkg` targets Octave only.

## Quick start

After installation, run this complete program. It prints sizes, a changed tableau and a changed Pauli string.
It also shows how to request an error as a second output.

```matlab
% EXAMPLE Use sizes, circuits, propagation, synthesis and the two-output error form.
% Copyright (c) 2026 Kevin J. Rice
fprintf('words %.12g\n', ricemath.pauli.words(65));
identity = struct('n', 1, 'bits', uint64([1; 0; 0; 1]), 'signs', uint64(0));
hadamard = [0; 0; 0];
tableau = ricemath.pauli.apply_circuit(identity, hadamard);
fprintf('tableau bits %.12g %.12g %.12g %.12g\n', double(tableau.bits));
pauli = struct('n', 1, 'x', uint64(1), 'z', uint64(0), 'phase', 0);
propagated = ricemath.pauli.propagate_pauli(hadamard, pauli);
fprintf('pauli x %.12g z %.12g phase %.12g\n', ...
        double(propagated.x), double(propagated.z), propagated.phase);
gates = ricemath.pauli.synthesize(tableau);
fprintf('synthesis %.12g gates\n', numel(gates) / 3);
[unused, err] = ricemath.pauli.tableau_bits_len(0);
fprintf('error %.12g %s field %s\n', err.status, err.kind_name, err.field);
```

<!-- expected output of matlab/examples/example.m -->

```text
words 2
tableau bits 0 1 1 0
pauli x 0 z 1 phase 0
synthesis 1 gates
error 257 invalid_input field n
```

This second program catches an error.

```matlab
try
    ricemath.pauli.tableau_bits_len(0);
catch problem
    fprintf('%s\n', problem.identifier);
end
```

```text
ricemath:pauli:invalid_input
```

## Functions

The state functions have no `state_work_len` and `canonical_rows_len`: the gateway sizes its own work memory. `state_apply_circuit` is `apply_circuit`, because a state is a tableau.

Inputs are copied and stay unchanged. The gateway manages result storage.
The table lists the public functions in this binding.

| C export | MATLAB call | Arguments | Result / fields |
|---|---|---|---|
| [`rm_pauli_words`](#words) | [`ricemath.pauli.words(n)`](#words) | Bit counts | Double word counts, same shape |
| [`rm_pauli_tableau_bits_len`](#tableau_bits_len) | [`ricemath.pauli.tableau_bits_len(n)`](#tableau_bits_len) | Qubit counts | Double bit-storage word counts, same shape |
| [`rm_pauli_tableau_signs_len`](#tableau_signs_len) | [`ricemath.pauli.tableau_signs_len(n)`](#tableau_signs_len) | Qubit counts | Double sign-storage word counts, same shape |
| [`rm_pauli_synthesis_bound`](#synthesis_bound) | [`ricemath.pauli.synthesis_bound(n)`](#synthesis_bound) | Qubit counts | Double gate capacities, same shape |
| [`rm_pauli_pauli_to_z_bound`](#pauli_to_z_bound) | [`ricemath.pauli.pauli_to_z_bound(n)`](#pauli_to_z_bound) | Qubit counts | Double gate capacities, same shape |
| [`rm_pauli_is_symplectic`](#is_symplectic) | [`ricemath.pauli.is_symplectic(n, bits)`](#is_symplectic) | Scalar qubits; word vector | Double 0 or 1 |
| [`rm_pauli_apply_circuit`](#apply_circuit) | [`ricemath.pauli.apply_circuit(tableau, gates)`](#apply_circuit) | Tableau; flat gate vector | Tableau: `n`, `bits`, `signs` |
| [`rm_pauli_conjugate_inverse`](#conjugate_inverse) | [`ricemath.pauli.conjugate_inverse(tableau, pauli)`](#conjugate_inverse) | Tableau of C; Pauli P | Pauli for C adjoint P C: `n`, `x`, `z`, `phase` |
| [`rm_pauli_synthesize`](#synthesize) | [`ricemath.pauli.synthesize(tableau)`](#synthesize) | Tableau | Double column of gate triples |
| [`rm_pauli_invert_circuit`](#invert_circuit) | [`ricemath.pauli.invert_circuit(n, gates)`](#invert_circuit) | Scalar qubits; flat gate vector | Double column of inverse gate triples |
| [`rm_pauli_cancel_inverse_pairs`](#cancel_inverse_pairs) | [`ricemath.pauli.cancel_inverse_pairs(n, gates)`](#cancel_inverse_pairs) | Scalar qubits; flat gate vector | Double column of remaining gate triples |
| [`rm_pauli_propagate_pauli`](#propagate_pauli) | [`ricemath.pauli.propagate_pauli(gates, pauli)`](#propagate_pauli) | Flat gate vector; Pauli | Pauli: `n`, `x`, `z`, `phase` |
| [`rm_pauli_propagate_pauli_back`](#propagate_pauli_back) | [`ricemath.pauli.propagate_pauli_back(gates, pauli)`](#propagate_pauli_back) | Flat gate vector; Pauli | Pauli propagated through the inverse circuit |
| [`rm_pauli_pauli_to_z_circuit`](#pauli_to_z_circuit) | [`ricemath.pauli.pauli_to_z_circuit(pauli)`](#pauli_to_z_circuit) | Pauli | Struct: `gates` (double column), `target` (zero-based qubit) |
| [`rm_pauli_weight`](#weight) | [`ricemath.pauli.weight(pauli)`](#weight) | Pauli | Double scalar count |
| [`rm_pauli_product`](#product) | [`ricemath.pauli.product(a, b)`](#product) | Two Paulis | Pauli: `n`, `x`, `z`, `phase` |
| [`rm_pauli_symplectic_inner_product`](#symplectic_inner_product) | [`ricemath.pauli.symplectic_inner_product(a, b)`](#symplectic_inner_product) | Two Paulis | Double scalar, 0 or 1 |
| [`rm_pauli_commutes`](#commutes) | [`ricemath.pauli.commutes(a, b)`](#commutes) | Two Paulis | Double scalar, 1 or 0 |
| [`rm_pauli_apply_cx`](#apply_cx) | [`ricemath.pauli.apply_cx(tableau, control, target)`](#apply_cx) | State or tableau; two qubit numbers | Tableau: `n`, `bits`, `signs` |
| [`rm_pauli_apply_cz`](#apply_cz) | [`ricemath.pauli.apply_cz(tableau, a, b)`](#apply_cz) | State or tableau; two qubit numbers | Tableau: `n`, `bits`, `signs` |
| [`rm_pauli_tableau_identity`](#tableau_identity) | [`ricemath.pauli.tableau_identity(n)`](#tableau_identity) | Scalar qubits | Tableau: `n`, `bits`, `signs` |
| [`rm_pauli_inverse`](#inverse) | [`ricemath.pauli.inverse(tableau)`](#inverse) | Tableau | Tableau: `n`, `bits`, `signs` |
| [`rm_pauli_conjugate`](#conjugate) | [`ricemath.pauli.conjugate(tableau, pauli)`](#conjugate) | Tableau; Pauli | Pauli: `n`, `x`, `z`, `phase` |
| [`rm_pauli_parse_pauli`](#parse_pauli) | [`ricemath.pauli.parse_pauli(text)`](#parse_pauli) | Character row | Pauli: `n`, `x`, `z`, `phase` |
| [`rm_pauli_compose`](#compose) | [`ricemath.pauli.compose(first, second)`](#compose) | Two tableaux | Tableau: `n`, `bits`, `signs` |
| [`rm_pauli_parse_tableau`](#parse_tableau) | [`ricemath.pauli.parse_tableau(text)`](#parse_tableau) | Character row | Tableau: `n`, `bits`, `signs` |
| [`rm_pauli_write_tableau`](#write_tableau) | [`ricemath.pauli.write_tableau(tableau)`](#write_tableau) | Tableau | Character row |
| [`rm_pauli_zero_state`](#zero_state) | [`ricemath.pauli.zero_state(n)`](#zero_state) | Scalar qubits | Tableau: `n`, `bits`, `signs` |
| [`rm_pauli_state_apply_gate`](#state_apply_gate) | [`ricemath.pauli.state_apply_gate(tableau, gate)`](#state_apply_gate) | Tableau; one gate triple | Tableau: `n`, `bits`, `signs` |
| [`rm_pauli_measure_z`](#measure_z) | [`ricemath.pauli.measure_z(tableau, qubit, random_bit)`](#measure_z) | State; qubit number; bit 0 or 1 | Struct: `outcome` (1 is the eigenvalue -1), `random` (1 if not certain), `state` (tableau) |
| [`rm_pauli_measure_pauli`](#measure_pauli) | [`ricemath.pauli.measure_pauli(tableau, pauli, random_bit)`](#measure_pauli) | State; Pauli; bit 0 or 1 | Struct as `measure_z` |
| [`rm_pauli_expectation`](#expectation) | [`ricemath.pauli.expectation(tableau, pauli)`](#expectation) | State; Pauli | Double -1, 0 or 1 |
| [`rm_pauli_reset_z`](#reset_z) | [`ricemath.pauli.reset_z(tableau, qubit, random_bit)`](#reset_z) | State; qubit number; bit 0 or 1 | Struct as `measure_z` |
| [`rm_pauli_stabilizer_canonical_form`](#stabilizer_canonical_form) | [`ricemath.pauli.stabilizer_canonical_form(tableau)`](#stabilizer_canonical_form) | State | Struct: `rows` (uint64 column, x then z words for each row), `signs` (uint64 column) |
| [`rm_pauli_states_equal`](#states_equal) | [`ricemath.pauli.states_equal(a, b)`](#states_equal) | Two states | Double 1 or 0 |
| [`rm_pauli_apply_sqrt_x`](#apply_sqrt_x) | [`ricemath.pauli.apply_sqrt_x(tableau, q)`](#apply_sqrt_x) | State or tableau; qubit number | Tableau: `n`, `bits`, `signs` |
| [`rm_pauli_apply_sqrt_x_dag`](#apply_sqrt_x_dag) | [`ricemath.pauli.apply_sqrt_x_dag(tableau, q)`](#apply_sqrt_x_dag) | State or tableau; qubit number | Tableau: `n`, `bits`, `signs` |
| [`rm_pauli_apply_sqrt_y`](#apply_sqrt_y) | [`ricemath.pauli.apply_sqrt_y(tableau, q)`](#apply_sqrt_y) | State or tableau; qubit number | Tableau: `n`, `bits`, `signs` |
| [`rm_pauli_apply_sqrt_y_dag`](#apply_sqrt_y_dag) | [`ricemath.pauli.apply_sqrt_y_dag(tableau, q)`](#apply_sqrt_y_dag) | State or tableau; qubit number | Tableau: `n`, `bits`, `signs` |
| [`rm_pauli_apply_cy`](#apply_cy) | [`ricemath.pauli.apply_cy(tableau, a, b)`](#apply_cy) | State or tableau; two qubit numbers | Tableau: `n`, `bits`, `signs` |
| [`rm_pauli_apply_iswap`](#apply_iswap) | [`ricemath.pauli.apply_iswap(tableau, a, b)`](#apply_iswap) | State or tableau; two qubit numbers | Tableau: `n`, `bits`, `signs` |
| [`rm_pauli_apply_iswap_dag`](#apply_iswap_dag) | [`ricemath.pauli.apply_iswap_dag(tableau, a, b)`](#apply_iswap_dag) | State or tableau; two qubit numbers | Tableau: `n`, `bits`, `signs` |
| [`rm_pauli_apply_sqrt_xx`](#apply_sqrt_xx) | [`ricemath.pauli.apply_sqrt_xx(tableau, a, b)`](#apply_sqrt_xx) | State or tableau; two qubit numbers | Tableau: `n`, `bits`, `signs` |
| [`rm_pauli_apply_sqrt_xx_dag`](#apply_sqrt_xx_dag) | [`ricemath.pauli.apply_sqrt_xx_dag(tableau, a, b)`](#apply_sqrt_xx_dag) | State or tableau; two qubit numbers | Tableau: `n`, `bits`, `signs` |
| [`rm_pauli_apply_sqrt_yy`](#apply_sqrt_yy) | [`ricemath.pauli.apply_sqrt_yy(tableau, a, b)`](#apply_sqrt_yy) | State or tableau; two qubit numbers | Tableau: `n`, `bits`, `signs` |
| [`rm_pauli_apply_sqrt_yy_dag`](#apply_sqrt_yy_dag) | [`ricemath.pauli.apply_sqrt_yy_dag(tableau, a, b)`](#apply_sqrt_yy_dag) | State or tableau; two qubit numbers | Tableau: `n`, `bits`, `signs` |
| [`rm_pauli_apply_sqrt_zz`](#apply_sqrt_zz) | [`ricemath.pauli.apply_sqrt_zz(tableau, a, b)`](#apply_sqrt_zz) | State or tableau; two qubit numbers | Tableau: `n`, `bits`, `signs` |
| [`rm_pauli_apply_sqrt_zz_dag`](#apply_sqrt_zz_dag) | [`ricemath.pauli.apply_sqrt_zz_dag(tableau, a, b)`](#apply_sqrt_zz_dag) | State or tableau; two qubit numbers | Tableau: `n`, `bits`, `signs` |
| [`rm_pauli_letter`](#letter) | [`ricemath.pauli.letter(pauli, q)`](#letter) | Pauli; qubit number | Double 0 (I), 1 (X), 2 (Y) or 3 (Z) |
| [`rm_pauli_set_letter`](#set_letter) | [`ricemath.pauli.set_letter(pauli, q, letter)`](#set_letter) | Pauli; qubit number; letter code 0 to 3 | Pauli: `n`, `x`, `z`, `phase` |
| [`rm_pauli_parse_pauli_sparse`](#parse_pauli_sparse) | [`ricemath.pauli.parse_pauli_sparse(text, n)`](#parse_pauli_sparse) | Character row; scalar qubits | Pauli: `n`, `x`, `z`, `phase` |
| [`rm_pauli_parse_pauli_reversed`](#parse_pauli_reversed) | [`ricemath.pauli.parse_pauli_reversed(text)`](#parse_pauli_reversed) | Character row | Pauli: `n`, `x`, `z`, `phase` |
| [`rm_pauli_write_pauli_sparse`](#write_pauli_sparse) | [`ricemath.pauli.write_pauli_sparse(pauli)`](#write_pauli_sparse) | Pauli | Character row |
| [`rm_pauli_write_pauli_reversed`](#write_pauli_reversed) | [`ricemath.pauli.write_pauli_reversed(pauli)`](#write_pauli_reversed) | Pauli | Character row |
| [`rm_pauli_random_clifford`](#random_clifford) | [`ricemath.pauli.random_clifford(n, rng)`](#random_clifford) | Scalar qubits; zero-argument callback | Tableau: `n`, `bits`, `signs` |
| [`rm_pauli_random_pauli`](#random_pauli) | [`ricemath.pauli.random_pauli(n, rng)`](#random_pauli) | Scalar qubits; zero-argument callback | Pauli: `n`, `x`, `z`, `phase` |
| [`rm_pauli_random_pauli_nonidentity`](#random_pauli_nonidentity) | [`ricemath.pauli.random_pauli_nonidentity(n, rng)`](#random_pauli_nonidentity) | Scalar qubits; zero-argument callback | Nonidentity Pauli: `n`, `x`, `z`, `phase` |
| [`rm_pauli_error_kind`](#error_kind) | [`ricemath.pauli.error_kind(code)`](#error_kind) | Signed 32-bit C status codes | Double kind codes, same shape |
| [`rm_pauli_error_kind_name`](#error_kind_name) | [`ricemath.pauli.error_kind_name(code)`](#error_kind_name) | Signed 32-bit C status codes | Character vector for a scalar; cell array of text otherwise, same shape |
| [`rm_pauli_version`](#version) | [`ricemath.pauli.version()`](#version) | None | Character vector |

| [`rm_pauli_apply_h`](#apply_h) | [`ricemath.pauli.apply_h(tableau, q)`](#apply_h) | Tableau; one qubit | New tableau struct with fields n, bits, signs. The input stays unchanged. |
| [`rm_pauli_apply_s`](#apply_s) | [`ricemath.pauli.apply_s(tableau, q)`](#apply_s) | Tableau; one qubit | New tableau struct with fields n, bits, signs. The input stays unchanged. |
| [`rm_pauli_apply_s_dag`](#apply_s_dag) | [`ricemath.pauli.apply_s_dag(tableau, q)`](#apply_s_dag) | Tableau; one qubit | New tableau struct with fields n, bits, signs. The input stays unchanged. |
| [`rm_pauli_apply_x`](#apply_x) | [`ricemath.pauli.apply_x(tableau, q)`](#apply_x) | Tableau; one qubit | New tableau struct with fields n, bits, signs. The input stays unchanged. |
| [`rm_pauli_apply_y`](#apply_y) | [`ricemath.pauli.apply_y(tableau, q)`](#apply_y) | Tableau; one qubit | New tableau struct with fields n, bits, signs. The input stays unchanged. |
| [`rm_pauli_apply_z`](#apply_z) | [`ricemath.pauli.apply_z(tableau, q)`](#apply_z) | Tableau; one qubit | New tableau struct with fields n, bits, signs. The input stays unchanged. |
| [`rm_pauli_apply_swap`](#apply_swap) | [`ricemath.pauli.apply_swap(tableau, a, b)`](#apply_swap) | Tableau; two distinct qubits | New tableau struct with fields n, bits, signs. The input stays unchanged. |
| [`rm_pauli_support`](#support) | [`ricemath.pauli.support(pauli)`](#support) | Pauli struct | Double column of zero-based indices in increasing order; an empty 0-by-1 column for the identity. |
| [`rm_pauli_tableau_row`](#tableau_row) | [`ricemath.pauli.tableau_row(tableau, row)`](#tableau_row) | Tableau; zero-based row | Pauli struct with n, x, z, phase; x and z are uint64 columns and phase is 0 or 2, including the row sign. The input stays unchanged. |

Not in this language: apply_gate, identity, write_pauli

The remaining convenience operations are `apply_gate` (use `state_apply_gate`), `identity`
(build a Pauli struct with zero x, z and phase), and `write_pauli` (use
`write_pauli_reversed` or `write_pauli_sparse` for their documented text conventions).


### apply_h

**In plain words:** Adds the Hadamard gate to a tableau. The Hadamard gate swaps the roles of `X` and `Z` on one qubit.

**Call:** `result = ricemath.pauli.apply_h(tableau, q)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| tableau | scalar struct | none | Operation or state | n: 1 to 16384; bits: uint64 vector of 4*n*ceil(n/64) words; signs: uint64 vector of ceil(2*n/64) words; valid symplectic rows and zero padding |
| q | double scalars | qubit index | Gate location | Qubit index from 0 to n-1 |

**Result:** New tableau struct with fields n, bits, signs. The input stays unchanged.

**Errors:** Invalid indices, padding, types or shapes raise `ricemath:pauli:invalid_input`;
wrong storage lengths raise `ricemath:pauli:size_mismatch`; invalid tableaux raise
`ricemath:pauli:not_symplectic`. With two outputs, `[result, err]`, C errors return an
empty result and the detail struct instead of throwing. MATLAB input conversion errors throw.

**Example:**

```matlab
t = ricemath.pauli.tableau_identity(2);
t = ricemath.pauli.apply_h(t, 0);
fprintf('%s\n', ricemath.pauli.write_tableau(t));
```

```text
+ZI,+IX,+XI,+IZ
```

**Method:** Calls `rm_pauli_apply_h` of the C library with copied input storage.

### apply_s

**In plain words:** Adds the phase gate S to a tableau. It turns `X` into `Y` on one qubit.

**Call:** `result = ricemath.pauli.apply_s(tableau, q)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| tableau | scalar struct | none | Operation or state | n: 1 to 16384; bits: uint64 vector of 4*n*ceil(n/64) words; signs: uint64 vector of ceil(2*n/64) words; valid symplectic rows and zero padding |
| q | double scalars | qubit index | Gate location | Qubit index from 0 to n-1 |

**Result:** New tableau struct with fields n, bits, signs. The input stays unchanged.

**Errors:** Invalid indices, padding, types or shapes raise `ricemath:pauli:invalid_input`;
wrong storage lengths raise `ricemath:pauli:size_mismatch`; invalid tableaux raise
`ricemath:pauli:not_symplectic`. With two outputs, `[result, err]`, C errors return an
empty result and the detail struct instead of throwing. MATLAB input conversion errors throw.

**Example:**

```matlab
t = ricemath.pauli.tableau_identity(2);
t = ricemath.pauli.apply_s(t, 0);
fprintf('%s\n', ricemath.pauli.write_tableau(t));
```

```text
+YI,+IX,+ZI,+IZ
```

**Method:** Calls `rm_pauli_apply_s` of the C library with copied input storage.

### apply_s_dag

**In plain words:** Adds the gate that undoes S. Use it to take back an S gate.

**Call:** `result = ricemath.pauli.apply_s_dag(tableau, q)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| tableau | scalar struct | none | Operation or state | n: 1 to 16384; bits: uint64 vector of 4*n*ceil(n/64) words; signs: uint64 vector of ceil(2*n/64) words; valid symplectic rows and zero padding |
| q | double scalars | qubit index | Gate location | Qubit index from 0 to n-1 |

**Result:** New tableau struct with fields n, bits, signs. The input stays unchanged.

**Errors:** Invalid indices, padding, types or shapes raise `ricemath:pauli:invalid_input`;
wrong storage lengths raise `ricemath:pauli:size_mismatch`; invalid tableaux raise
`ricemath:pauli:not_symplectic`. With two outputs, `[result, err]`, C errors return an
empty result and the detail struct instead of throwing. MATLAB input conversion errors throw.

**Example:**

```matlab
t = ricemath.pauli.tableau_identity(2);
t = ricemath.pauli.apply_s_dag(t, 0);
fprintf('%s\n', ricemath.pauli.write_tableau(t));
```

```text
-YI,+IX,+ZI,+IZ
```

**Method:** Calls `rm_pauli_apply_s_dag` of the C library with copied input storage.

### apply_x

**In plain words:** Adds the Pauli `X` gate, the bit flip, to a tableau.

**Call:** `result = ricemath.pauli.apply_x(tableau, q)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| tableau | scalar struct | none | Operation or state | n: 1 to 16384; bits: uint64 vector of 4*n*ceil(n/64) words; signs: uint64 vector of ceil(2*n/64) words; valid symplectic rows and zero padding |
| q | double scalars | qubit index | Gate location | Qubit index from 0 to n-1 |

**Result:** New tableau struct with fields n, bits, signs. The input stays unchanged.

**Errors:** Invalid indices, padding, types or shapes raise `ricemath:pauli:invalid_input`;
wrong storage lengths raise `ricemath:pauli:size_mismatch`; invalid tableaux raise
`ricemath:pauli:not_symplectic`. With two outputs, `[result, err]`, C errors return an
empty result and the detail struct instead of throwing. MATLAB input conversion errors throw.

**Example:**

```matlab
t = ricemath.pauli.tableau_identity(2);
t = ricemath.pauli.apply_x(t, 0);
fprintf('%s\n', ricemath.pauli.write_tableau(t));
```

```text
+XI,+IX,-ZI,+IZ
```

**Method:** Calls `rm_pauli_apply_x` of the C library with copied input storage.

### apply_y

**In plain words:** Adds the Pauli `Y` gate to a tableau.

**Call:** `result = ricemath.pauli.apply_y(tableau, q)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| tableau | scalar struct | none | Operation or state | n: 1 to 16384; bits: uint64 vector of 4*n*ceil(n/64) words; signs: uint64 vector of ceil(2*n/64) words; valid symplectic rows and zero padding |
| q | double scalars | qubit index | Gate location | Qubit index from 0 to n-1 |

**Result:** New tableau struct with fields n, bits, signs. The input stays unchanged.

**Errors:** Invalid indices, padding, types or shapes raise `ricemath:pauli:invalid_input`;
wrong storage lengths raise `ricemath:pauli:size_mismatch`; invalid tableaux raise
`ricemath:pauli:not_symplectic`. With two outputs, `[result, err]`, C errors return an
empty result and the detail struct instead of throwing. MATLAB input conversion errors throw.

**Example:**

```matlab
t = ricemath.pauli.tableau_identity(2);
t = ricemath.pauli.apply_y(t, 0);
fprintf('%s\n', ricemath.pauli.write_tableau(t));
```

```text
-XI,+IX,-ZI,+IZ
```

**Method:** Calls `rm_pauli_apply_y` of the C library with copied input storage.

### apply_z

**In plain words:** Adds the Pauli `Z` gate, the phase flip, to a tableau.

**Call:** `result = ricemath.pauli.apply_z(tableau, q)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| tableau | scalar struct | none | Operation or state | n: 1 to 16384; bits: uint64 vector of 4*n*ceil(n/64) words; signs: uint64 vector of ceil(2*n/64) words; valid symplectic rows and zero padding |
| q | double scalars | qubit index | Gate location | Qubit index from 0 to n-1 |

**Result:** New tableau struct with fields n, bits, signs. The input stays unchanged.

**Errors:** Invalid indices, padding, types or shapes raise `ricemath:pauli:invalid_input`;
wrong storage lengths raise `ricemath:pauli:size_mismatch`; invalid tableaux raise
`ricemath:pauli:not_symplectic`. With two outputs, `[result, err]`, C errors return an
empty result and the detail struct instead of throwing. MATLAB input conversion errors throw.

**Example:**

```matlab
t = ricemath.pauli.tableau_identity(2);
t = ricemath.pauli.apply_z(t, 0);
fprintf('%s\n', ricemath.pauli.write_tableau(t));
```

```text
-XI,+IX,+ZI,+IZ
```

**Method:** Calls `rm_pauli_apply_z` of the C library with copied input storage.

### apply_swap

**In plain words:** Adds a swap of two qubits. Use it to move the contents of two qubits.

**Call:** `result = ricemath.pauli.apply_swap(tableau, a, b)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| tableau | scalar struct | none | Operation or state | n: 1 to 16384; bits: uint64 vector of 4*n*ceil(n/64) words; signs: uint64 vector of ceil(2*n/64) words; valid symplectic rows and zero padding |
| a, b | double scalars | qubit index | Gate location | Two distinct qubit indices, each from 0 to n-1 |

**Result:** New tableau struct with fields n, bits, signs. The input stays unchanged.

**Errors:** Invalid indices, padding, types or shapes raise `ricemath:pauli:invalid_input`;
wrong storage lengths raise `ricemath:pauli:size_mismatch`; invalid tableaux raise
`ricemath:pauli:not_symplectic`. With two outputs, `[result, err]`, C errors return an
empty result and the detail struct instead of throwing. MATLAB input conversion errors throw.

**Example:**

```matlab
t = ricemath.pauli.tableau_identity(2);
t = ricemath.pauli.apply_swap(t, 0, 1);
fprintf('%s\n', ricemath.pauli.write_tableau(t));
```

```text
+IX,+XI,+IZ,+ZI
```

**Method:** Calls `rm_pauli_apply_swap` of the C library with copied input storage.

### support

**In plain words:** Gives you the list of qubits that a Pauli string changes. Use it to find where an error sits.

**Call:** `result = ricemath.pauli.support(pauli)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| pauli | scalar struct | none | Pauli string | n: 1 to 16384; x and z: uint64 vectors of ceil(n/64) words; phase: integer 0 to 3; zero padding |

**Result:** Double column of zero-based indices in increasing order; an empty 0-by-1 column for the identity.

**Errors:** Invalid indices, padding, types or shapes raise `ricemath:pauli:invalid_input`;
wrong storage lengths raise `ricemath:pauli:size_mismatch`; invalid tableaux raise
`ricemath:pauli:not_symplectic`. With two outputs, `[result, err]`, C errors return an
empty result and the detail struct instead of throwing. MATLAB input conversion errors throw.

**Example:**

```matlab
p = ricemath.pauli.parse_pauli('+XIZ');
fprintf('%d\n', ricemath.pauli.support(p));
```

```text
0
2
```

**Method:** Calls `rm_pauli_support` of the C library with copied input storage.

### tableau_row

**In plain words:** Gives one row of a tableau.

**Call:** `result = ricemath.pauli.tableau_row(tableau, row)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| tableau | scalar struct | none | Clifford tableau | n: 1 to 16384; bits: uint64 vector of 4*n*ceil(n/64) words; signs: uint64 vector of ceil(2*n/64) words; valid symplectic rows and zero padding |
| row | double scalar | row index | Image to read | Integer from 0 to 2*n-1; first n rows are X images, next n rows are Z images |

**Result:** Pauli struct with n, x, z, phase; x and z are uint64 columns and phase is 0 or 2, including the row sign. The input stays unchanged.

**Errors:** Invalid indices, padding, types or shapes raise `ricemath:pauli:invalid_input`;
wrong storage lengths raise `ricemath:pauli:size_mismatch`; invalid tableaux raise
`ricemath:pauli:not_symplectic`. With two outputs, `[result, err]`, C errors return an
empty result and the detail struct instead of throwing. MATLAB input conversion errors throw.

**Example:**

```matlab
t = ricemath.pauli.apply_s(ricemath.pauli.tableau_identity(1), 0);
p = ricemath.pauli.tableau_row(t, 0);
fprintf('%s\n', ricemath.pauli.write_pauli_sparse(p));
```

```text
+Y0
```

**Method:** Calls `rm_pauli_tableau_row` of the C library with copied input storage.

### words

**In plain words:** Tells you how many 64-bit blocks you need to hold one bit for each of `n` qubits. Use it before you make storage for a Pauli string.

**Call:** `result = ricemath.pauli.words(n)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| n | double array, any size | qubits | Counts to measure | Integers, 0 to min(2^53-1, platform size_t maximum); empty arrays allowed |

Single numeric inputs are converted to double. All values must still be exact integers.

**Result:** Double array of 64-bit words, with the same size as n. Each value is the required storage count or gate capacity.

**Errors:** `ricemath:pauli:invalid_input`: wrong class, shape, noninteger value or value outside the stated limits. Supply inputs with the listed types and limits.

**Example:**

```matlab
fprintf('%g %g\n', ricemath.pauli.words([1, 65]));
```

```text
1 2
```

**Method:** It divides n by 64 and rounds up.

### tableau_bits_len

**In plain words:** Tells you how long the `bits` storage of a tableau must be. Use it before you make a tableau.

**Call:** `result = ricemath.pauli.tableau_bits_len(n)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| n | double array, any size | qubits | Counts to measure | Integers, 1 to 16384; empty arrays allowed |

Single numeric inputs are converted to double. All values must still be exact integers.

**Result:** Double array of 64-bit words, with the same size as n. Each value is the required storage count or gate capacity.

**Errors:** `ricemath:pauli:invalid_input`: wrong class, shape, noninteger value or value outside the stated limits. Supply inputs with the listed types and limits.

**Example:**

```matlab
fprintf('%g %g\n', ricemath.pauli.tableau_bits_len([1, 65]));
```

```text
4 520
```

**Method:** It computes 4*n*ceil(n/64).

### tableau_signs_len

**In plain words:** Tells you how long the `signs` storage of a tableau must be. There is one sign for each of the `2n` rows.

**Call:** `result = ricemath.pauli.tableau_signs_len(n)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| n | double array, any size | qubits | Counts to measure | Integers, 1 to 16384; empty arrays allowed |

Single numeric inputs are converted to double. All values must still be exact integers.

**Result:** Double array of 64-bit words, with the same size as n. Each value is the required storage count or gate capacity.

**Errors:** `ricemath:pauli:invalid_input`: wrong class, shape, noninteger value or value outside the stated limits. Supply inputs with the listed types and limits.

**Example:**

```matlab
fprintf('%g %g\n', ricemath.pauli.tableau_signs_len([1, 65]));
```

```text
1 3
```

**Method:** It computes ceil(2*n/64).

### synthesis_bound

**In plain words:** Tells you how many gates you must make room for before you ask for a circuit. It is an upper limit.

**Call:** `result = ricemath.pauli.synthesis_bound(n)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| n | double array, any size | qubits | Counts to measure | Integers, 1 to 16384; empty arrays allowed |

Single numeric inputs are converted to double. All values must still be exact integers.

**Result:** Double array of gates, with the same size as n. Each value is the required storage count or gate capacity.

**Errors:** `ricemath:pauli:invalid_input`: wrong class, shape, noninteger value or value outside the stated limits. Supply inputs with the listed types and limits.

**Example:**

```matlab
fprintf('%g %g\n', ricemath.pauli.synthesis_bound([1, 65]));
```

```text
6 10790
```

**Method:** It computes (5*n^2 + 7*n)/2.

### pauli_to_z_bound

**In plain words:** Tells you the largest number of gates needed to turn a nonidentity Pauli string into one Z letter.

**Call:** `result = ricemath.pauli.pauli_to_z_bound(n)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| n | double array, any size | qubits | Counts to measure | Integers, 1 to 16384; empty arrays allowed |

Single numeric inputs are converted to double. All values must still be exact integers.

**Result:** Double array of gates, with the same size as n. Each value is the required storage count or gate capacity.

**Errors:** `ricemath:pauli:invalid_input`: wrong class, shape, noninteger value or value outside the stated limits. Supply inputs with the listed types and limits.

**Example:**

```matlab
fprintf('%g %g\n', ricemath.pauli.pauli_to_z_bound([1, 65]));
```

```text
3 195
```

**Method:** It computes 3*n.

### is_symplectic

**In plain words:** Tells you if the bits of a table can come from a real Clifford operation. Use it to check data that you read from a file or from a user.

**Call:** `result = ricemath.pauli.is_symplectic(n, bits)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| n | double scalar | qubits | Number of qubits | Integer, 1 to 16384 |
| bits | uint64 row or column vector | words | Tableau row bits | Exactly 4*n*ceil(n/64) words; zero padding |

Use uint64 for word fields; single word vectors are not accepted.

**Result:** Double scalar, 1 for valid symplectic rows and 0 otherwise; no unit.

**Errors:** `ricemath:pauli:invalid_input`: wrong class, shape, noninteger value or value outside the stated limits. Supply inputs with the listed types and limits. `ricemath:pauli:size_mismatch`: wrong word-vector length. Use the lengths in the input table. `ricemath:pauli:invalid_input` also reports nonzero padding. Clear the unused high bits.

**Example:**

```matlab
t = struct('n', 1, 'bits', uint64([1; 0; 0; 1]), 'signs', uint64(0));
fprintf('%g\n', ricemath.pauli.is_symplectic(t.n, t.bits));
```

```text
1
```

**Method:** It checks the pairwise symplectic inner products of the rows.

### apply_circuit

**In plain words:** Adds a whole list of gates to a tableau. It checks all gates first, so a bad list changes nothing.

**Call:** `result = ricemath.pauli.apply_circuit(tableau, gates)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| tableau | scalar struct | none | Clifford operation | n: double scalar, 1 to 16384; bits: uint64 vector of 4*n*ceil(n/64) words; signs: uint64 vector of ceil(2*n/64) words; zero padding and valid symplectic rows |
| gates | double row or column vector, length 3*m | gates | m triples (kind, a, b), in time order | Kinds 0 to 8; indices 0 to n-1; distinct qubits for two-qubit gates; unused b is 0; [] is allowed |

Use uint64 for word fields; single word vectors are not accepted. Numeric single gate entries are converted to double.

**Result:** Scalar struct: `n` (double, qubits), `bits` (uint64 column of `4*n*ceil(n/64)` words), and `signs` (uint64 column of `ceil(2*n/64)` words). It holds the resulting Clifford operation.

**Errors:** `ricemath:pauli:invalid_input`: wrong class, shape, noninteger value or value outside the stated limits. Supply inputs with the listed types and limits. `ricemath:pauli:size_mismatch`: wrong word-vector length. Use the lengths in the input table. `ricemath:pauli:invalid_input` also reports nonzero padding. Clear the unused high bits. `ricemath:pauli:not_symplectic`: rows do not describe a Clifford operation. Supply a valid tableau. `ricemath:pauli:invalid_input` also reports an unknown gate, an out-of-range index or equal two-qubit indices. Correct the gate triple.

**Example:**

```matlab
t = struct('n', 1, 'bits', uint64([1; 0; 0; 1]), 'signs', uint64(0));
r = ricemath.pauli.apply_circuit(t, [0; 0; 0]);
fprintf('%g %g %g %g\n', double(r.bits));
```

```text
0 1 1 0
```

**Method:** It checks the full circuit and applies each gate to the tableau rows.

### conjugate_inverse

**In plain words:** Tells you how a Pauli string changes when you undo a Clifford operation.

**Call:** `result = ricemath.pauli.conjugate_inverse(tableau, pauli)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| tableau | scalar struct | none | Clifford operation | n: double scalar, 1 to 16384; bits: uint64 vector of 4*n*ceil(n/64) words; signs: uint64 vector of ceil(2*n/64) words; zero padding and valid symplectic rows |
| pauli | scalar struct | none | Pauli string | n: double scalar, 1 to 16384; x and z: uint64 vectors of ceil(n/64) words; phase: double scalar, 0 to 3; zero padding |

Use uint64 for word fields; single word vectors are not accepted.

**Result:** Scalar struct: `n` (double, qubits), `x` and `z` (uint64 word columns of length `ceil(n/64)`), and `phase` (double exponent of i, 0 to 3). It holds the resulting Pauli string.

**Errors:** `ricemath:pauli:invalid_input`: wrong class, shape, noninteger value or value outside the stated limits. Supply inputs with the listed types and limits. `ricemath:pauli:size_mismatch`: wrong word-vector length. Use the lengths in the input table. `ricemath:pauli:invalid_input` also reports nonzero padding. Clear the unused high bits. `ricemath:pauli:not_symplectic`: rows do not describe a Clifford operation. Supply a valid tableau. `ricemath:pauli:size_mismatch` also reports unequal qubit counts. Use the same n in both structs.

**Example:**

```matlab
t = struct('n', 1, 'bits', uint64([1; 0; 0; 1]), 'signs', uint64(0));
p = struct('n', 1, 'x', uint64(1), 'z', uint64(0), 'phase', 0);
t = ricemath.pauli.apply_circuit(t, [0; 0; 0]);
r = ricemath.pauli.conjugate_inverse(t, p);
fprintf('x %g z %g phase %g\n', double(r.x), double(r.z), r.phase);
```

```text
x 0 z 1 phase 0
```

**Method:** It computes C adjoint P C by inverse tableau conjugation.

### synthesize

**In plain words:** Builds a circuit of gates for a Clifford operation that you have as a tableau. Use it to turn a table into steps that a machine can run.

**Call:** `result = ricemath.pauli.synthesize(tableau)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| tableau | scalar struct | none | Clifford operation | n: double scalar, 1 to 16384; bits: uint64 vector of 4*n*ceil(n/64) words; signs: uint64 vector of ceil(2*n/64) words; zero padding and valid symplectic rows |

Use uint64 for word fields; single word vectors are not accepted.

**Result:** Double column of `3*m` entries, with `m` gate triples in execution order. Indices have no unit. An empty result has size 0 by 1.

**Errors:** `ricemath:pauli:invalid_input`: wrong class, shape, noninteger value or value outside the stated limits. Supply inputs with the listed types and limits. `ricemath:pauli:size_mismatch`: wrong word-vector length. Use the lengths in the input table. `ricemath:pauli:invalid_input` also reports nonzero padding. Clear the unused high bits. `ricemath:pauli:not_symplectic`: rows do not describe a Clifford operation. Supply a valid tableau.

**Example:**

```matlab
t = struct('n', 1, 'bits', uint64([1; 0; 0; 1]), 'signs', uint64(0));
t = ricemath.pauli.apply_circuit(t, [0; 0; 0]);
g = ricemath.pauli.synthesize(t);
fprintf('%g %g %g\n', g);
```

```text
0 0 0
```

**Method:** It eliminates tableau rows, then reverses and inverts the elimination gates.

### invert_circuit

**In plain words:** Gives you the circuit that undoes a list of gates.

**Call:** `result = ricemath.pauli.invert_circuit(n, gates)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| n | double scalar | qubits | Number of qubits | Integer, 1 to 16384 |
| gates | double row or column vector, length 3*m | gates | m triples (kind, a, b), in time order | Kinds 0 to 8; indices 0 to n-1; distinct qubits for two-qubit gates; unused b is 0; [] is allowed |

Single numeric counts and gate entries are converted to double. All values must still be exact integers.

**Result:** Double column of `3*m` entries, with `m` gate triples in execution order. Indices have no unit. An empty result has size 0 by 1.

**Errors:** `ricemath:pauli:invalid_input`: wrong class, shape, noninteger value or value outside the stated limits. Supply inputs with the listed types and limits. `ricemath:pauli:invalid_input` also reports an unknown gate, an out-of-range index or equal two-qubit indices. Correct the gate triple.

**Example:**

```matlab
g = ricemath.pauli.invert_circuit(1, [1; 0; 0]);
fprintf('%g %g %g\n', g);
```

```text
2 0 0
```

**Method:** It reverses gate order and replaces each gate with its inverse.

### cancel_inverse_pairs

**In plain words:** Removes adjacent gates that undo each other. It can find more pairs after a removal.

**Call:** `result = ricemath.pauli.cancel_inverse_pairs(n, gates)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| n | double scalar | qubits | Number of qubits | Integer, 1 to 16384 |
| gates | double row or column vector, length 3*m | gates | m triples (kind, a, b), in time order | Kinds 0 to 8; indices 0 to n-1; distinct qubits for two-qubit gates; unused b is 0; [] is allowed |

Single numeric counts and gate entries are converted to double. All values must still be exact integers.

**Result:** Double column of `3*m` entries, with `m` gate triples in execution order. Indices have no unit. An empty result has size 0 by 1.

**Errors:** `ricemath:pauli:invalid_input`: wrong class, shape, noninteger value or value outside the stated limits. Supply inputs with the listed types and limits. `ricemath:pauli:invalid_input` also reports an unknown gate, an out-of-range index or equal two-qubit indices. Correct the gate triple.

**Example:**

```matlab
g = ricemath.pauli.cancel_inverse_pairs(1, [0; 0; 0; 0; 0; 0]);
fprintf('%g gates\n', numel(g)/3);
```

```text
0 gates
```

**Method:** It scans the gate list with a stack and removes adjacent inverse pairs.

### propagate_pauli

**In plain words:** Follows a Pauli string forward through a circuit.

**Call:** `result = ricemath.pauli.propagate_pauli(gates, pauli)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| gates | double row or column vector, length 3*m | gates | m triples (kind, a, b), in time order | Kinds 0 to 8; indices 0 to n-1; distinct qubits for two-qubit gates; unused b is 0; [] is allowed |
| pauli | scalar struct | none | Pauli string | n: double scalar, 1 to 16384; x and z: uint64 vectors of ceil(n/64) words; phase: double scalar, 0 to 3; zero padding |

Use uint64 for word fields; single word vectors are not accepted. Numeric single gate entries are converted to double.

**Result:** Scalar struct: `n` (double, qubits), `x` and `z` (uint64 word columns of length `ceil(n/64)`), and `phase` (double exponent of i, 0 to 3). It holds the resulting Pauli string.

**Errors:** `ricemath:pauli:invalid_input`: wrong class, shape, noninteger value or value outside the stated limits. Supply inputs with the listed types and limits. `ricemath:pauli:size_mismatch`: wrong word-vector length. Use the lengths in the input table. `ricemath:pauli:invalid_input` also reports nonzero padding. Clear the unused high bits. `ricemath:pauli:invalid_input` also reports an unknown gate, an out-of-range index or equal two-qubit indices. Correct the gate triple.

**Example:**

```matlab
p = struct('n', 1, 'x', uint64(1), 'z', uint64(0), 'phase', 0);
r = ricemath.pauli.propagate_pauli([0; 0; 0], p);
fprintf('x %g z %g phase %g\n', double(r.x), double(r.z), r.phase);
```

```text
x 0 z 1 phase 0
```

**Method:** It conjugates the Pauli string by each gate in time order.

### propagate_pauli_back

**In plain words:** Follows a Pauli string backward through a circuit.

**Call:** `result = ricemath.pauli.propagate_pauli_back(gates, pauli)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| gates | double row or column vector, length 3*m | gates | m triples (kind, a, b), in time order | Kinds 0 to 8; indices 0 to n-1; distinct qubits for two-qubit gates; unused b is 0; [] is allowed |
| pauli | scalar struct | none | Pauli string | n: double scalar, 1 to 16384; x and z: uint64 vectors of ceil(n/64) words; phase: double scalar, 0 to 3; zero padding |

Use uint64 for word fields; single word vectors are not accepted. Numeric single gate entries are converted to double.

**Result:** Scalar struct: `n` (double, qubits), `x` and `z` (uint64 word columns of length `ceil(n/64)`), and `phase` (double exponent of i, 0 to 3). It holds the resulting Pauli string.

**Errors:** `ricemath:pauli:invalid_input`: wrong class, shape, noninteger value or value outside the stated limits. Supply inputs with the listed types and limits. `ricemath:pauli:size_mismatch`: wrong word-vector length. Use the lengths in the input table. `ricemath:pauli:invalid_input` also reports nonzero padding. Clear the unused high bits. `ricemath:pauli:invalid_input` also reports an unknown gate, an out-of-range index or equal two-qubit indices. Correct the gate triple.

**Example:**

```matlab
p = struct('n', 1, 'x', uint64(1), 'z', uint64(0), 'phase', 0);
r = ricemath.pauli.propagate_pauli_back([0; 0; 0], p);
fprintf('x %g z %g phase %g\n', double(r.x), double(r.z), r.phase);
```

```text
x 0 z 1 phase 0
```

**Method:** It applies inverse gates in reverse time order.

### pauli_to_z_circuit

**In plain words:** Builds gates that turn a nonidentity Pauli string into one positive Z letter.

**Call:** `result = ricemath.pauli.pauli_to_z_circuit(pauli)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| pauli | scalar struct | none | Pauli string | n: double scalar, 1 to 16384; x and z: uint64 vectors of ceil(n/64) words; phase: double scalar, 0 or 2; nonidentity letters; zero padding |

Use uint64 for word fields; single word vectors are not accepted.

**Result:** Scalar struct: `gates`, a double column of `3*m` gate entries; `target`, a double scalar zero-based qubit index from 0 to n-1. Applying the gates leaves only Z at target. The circuit also corrects a negative sign.

**Errors:** `ricemath:pauli:invalid_input`: wrong class, shape, noninteger value or value outside the stated limits. Supply inputs with the listed types and limits. `ricemath:pauli:size_mismatch`: wrong word-vector length. Use the lengths in the input table. `ricemath:pauli:invalid_input` also reports nonzero padding. Clear the unused high bits. `ricemath:pauli:invalid_input` also reports identity letters or an imaginary phase. Supply a nonidentity string with phase 0 or 2.

**Example:**

```matlab
p = struct('n', 1, 'x', uint64(1), 'z', uint64(0), 'phase', 0);
r = ricemath.pauli.pauli_to_z_circuit(p);
fprintf('target %g gates %g %g %g\n', r.target, r.gates);
```

```text
target 0 gates 0 0 0
```

**Method:** It converts nonidentity letters to Z, removes all but the lowest Z with controlled gates, and corrects the sign with X.

### random_clifford

**In plain words:** Makes a random Clifford operation, where each possible operation is equally likely. Use it to test a program with random circuits.

**Call:** `result = ricemath.pauli.random_clifford(n, rng)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| n | double scalar | qubits | Number of qubits | Integer, 1 to 16384 |
| rng | scalar function_handle | words | Zero-argument function, one uint64 scalar per call | Independent uniform 64-bit words; exact nonnegative numeric integer scalars up to 2^53 also accepted |

Use double for n and uint64 for callback words. A single callback result is accepted only when it is an exact nonnegative integer.

**Result:** Scalar struct: `n` (double, qubits), `bits` (uint64 column of `4*n*ceil(n/64)` words), and `signs` (uint64 column of `ceil(2*n/64)` words). It holds the resulting Clifford operation.

**Errors:** `ricemath:pauli:invalid_input`: wrong class, shape, noninteger value or value outside the stated limits. Supply inputs with the listed types and limits. `ricemath:pauli:callback`: the callback returned a fraction, negative value, complex value or nonscalar. Return one unsigned integer word. Callback exceptions keep their original identifier; correct the callback. `ricemath:pauli:invalid_input` with field rng: 1000 attempts found no allowed row or only identity letters. Supply independent uniform words.

**Example:**

```matlab
rng(7);
draw = @() bitor(bitshift(uint64(randi([0, 2^32-1])), 32), ...
                 uint64(randi([0, 2^32-1])));
r = ricemath.pauli.random_clifford(1, draw);
fprintf('valid %g\n', ricemath.pauli.is_symplectic(r.n, r.bits));
```

```text
valid 1
```

**Method:** It chooses symplectic row pairs by random sampling and assigns random signs.

### random_pauli

**In plain words:** Makes a random Pauli string with a real sign. Each string, including the identity, is equally likely.

**Call:** `result = ricemath.pauli.random_pauli(n, rng)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| n | double scalar | qubits | Number of qubits | Integer, 1 to 16384 |
| rng | scalar function_handle | words | Zero-argument function, one uint64 scalar per call | Independent uniform 64-bit words; exact nonnegative numeric integer scalars up to 2^53 also accepted |

Use double for n and uint64 for callback words. A single callback result is accepted only when it is an exact nonnegative integer.

**Result:** Scalar struct: `n` (double, qubits), `x` and `z` (uint64 word columns of length `ceil(n/64)`), and `phase` (double exponent of i, 0 to 3). It holds the resulting Pauli string.

**Errors:** `ricemath:pauli:invalid_input`: wrong class, shape, noninteger value or value outside the stated limits. Supply inputs with the listed types and limits. `ricemath:pauli:callback`: the callback returned a fraction, negative value, complex value or nonscalar. Return one unsigned integer word. Callback exceptions keep their original identifier; correct the callback.

**Example:**

```matlab
r = ricemath.pauli.random_pauli(1, @() uint64(1));
fprintf('x %g z %g phase %g\n', double(r.x), double(r.z), r.phase);
```

```text
x 1 z 1 phase 2
```

**Method:** It draws x and z words and a sign bit, then clears unused padding.

The constant callback makes this example repeatable. Use independent uniform words for sampling, as in random_clifford. The result is Hermitian: its phase is 0 or 2, so its sign is real.

### random_pauli_nonidentity

**In plain words:** Makes a random Pauli string with a real sign and at least one letter other than I.

**Call:** `result = ricemath.pauli.random_pauli_nonidentity(n, rng)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| n | double scalar | qubits | Number of qubits | Integer, 1 to 16384 |
| rng | scalar function_handle | words | Zero-argument function, one uint64 scalar per call | Independent uniform 64-bit words; exact nonnegative numeric integer scalars up to 2^53 also accepted |

Use double for n and uint64 for callback words. A single callback result is accepted only when it is an exact nonnegative integer.

**Result:** Scalar struct: `n` (double, qubits), `x` and `z` (uint64 word columns of length `ceil(n/64)`), and `phase` (double exponent of i, 0 to 3). It holds the resulting Pauli string.

**Errors:** `ricemath:pauli:invalid_input`: wrong class, shape, noninteger value or value outside the stated limits. Supply inputs with the listed types and limits. `ricemath:pauli:callback`: the callback returned a fraction, negative value, complex value or nonscalar. Return one unsigned integer word. Callback exceptions keep their original identifier; correct the callback. `ricemath:pauli:invalid_input` with field rng: 1000 attempts found no allowed row or only identity letters. Supply independent uniform words.

**Example:**

```matlab
r = ricemath.pauli.random_pauli_nonidentity(1, @() uint64(1));
fprintf('x %g z %g phase %g\n', double(r.x), double(r.z), r.phase);
```

```text
x 1 z 1 phase 2
```

**Method:** It rejects all-identity letter draws, then draws a sign bit.

The constant callback makes this example repeatable. Use independent uniform words for sampling, as in random_clifford. The result is Hermitian: its phase is 0 or 2, so its sign is real.

### error_kind

**In plain words:** Gives the error category number from an encoded C status code.

**Call:** `result = ricemath.pauli.error_kind(code)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| code | double array, any size | none | Encoded C status codes | Integers from -2^31 to 2^31-1; empty arrays allowed |

Single numeric inputs are converted to double. All values must still be exact integers.

**Result:** Double array, same size as code; no unit. Categories are 0 success, 1 invalid input, 2 size mismatch, 3 not symplectic, 4 parse, 5 buffer too small, 6 null pointer, 7 panic and 8 unknown error. Other codes return their low 8 bits (0 to 255).

**Errors:** `ricemath:pauli:invalid_input`: wrong class, shape, noninteger value or value outside the stated limits. Supply inputs with the listed types and limits.

**Example:**

```matlab
fprintf('%g %g %g\n', ricemath.pauli.error_kind([0, 257, 514]));
```

```text
0 1 2
```

**Method:** It decodes the error category in the C status code.

### error_kind_name

**In plain words:** Gives the error category as text from an encoded C status code.

**Call:** `result = ricemath.pauli.error_kind_name(code)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| code | double array, any size | none | Encoded C status codes | Integers from -2^31 to 2^31-1; empty arrays allowed |

Single numeric inputs are converted to double. All values must still be exact integers.

**Result:** Character row vector for one code. Otherwise a cell array of character vectors, with the same size as code. Names have no unit; see Errors.

**Errors:** `ricemath:pauli:invalid_input`: wrong class, shape, noninteger value or value outside the stated limits. Supply inputs with the listed types and limits.

**Example:**

```matlab
fprintf('%s\n', ricemath.pauli.error_kind_name(257));
```

```text
invalid_input
```

**Method:** It decodes the category and returns its fixed name.

### version

**In plain words:** Gives the version of the C library that the gateway uses.

**Call:** `result = ricemath.pauli.version()`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| none | none | none | No inputs | No arguments |

**Result:** Character row vector with the library version; no unit.

**Errors:** No error for a call with no inputs. Wrong argument count gives `ricemath:pauli:invalid_input`; remove the inputs.

**Example:**

```matlab
fprintf('%s\n', ricemath.pauli.version());
```

```text
0.1.2
```

**Method:** It returns the version text from the C library.

### weight

**In plain words:** Tells you how many qubits a Pauli string changes. Use it to measure how large an error is.

**Call:** `result = ricemath.pauli.weight(pauli)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| pauli | scalar struct | none | Pauli string | n: double scalar, 1 to 16384; x and z: uint64 vectors of ceil(n/64) words; phase: double scalar, 0 to 3; zero padding |

**Result:** Double scalar: the number of qubits where the Pauli string is not `I`.

**Errors:** `ricemath:pauli:invalid_input`: wrong class, shape, noninteger value or value outside the stated limits. Supply inputs with the listed types and limits. `ricemath:pauli:size_mismatch`: wrong word-vector length or unequal qubit counts. Use the lengths in the input table and the same n in both structs.

**Example:**

```matlab
a = struct('n', 2, 'x', uint64(1), 'z', uint64(2), 'phase', 0);
b = struct('n', 2, 'x', uint64(2), 'z', uint64(0), 'phase', 0);
fprintf('%d\n', ricemath.pauli.weight(a));
```

```text
2
```

**Method:** It calls `rm_pauli_weight` of the C library.


### product

**In plain words:** Multiplies two Pauli strings and gives the exact phase of the result. Use it when you join two errors or two checks.

**Call:** `result = ricemath.pauli.product(a, b)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| a | scalar struct | none | First Pauli string | n: double scalar, 1 to 16384; x and z: uint64 vectors of ceil(n/64) words; phase: double scalar, 0 to 3; zero padding |
| b | scalar struct | none | Second Pauli string | n: double scalar, 1 to 16384; x and z: uint64 vectors of ceil(n/64) words; phase: double scalar, 0 to 3; zero padding |

**Result:** Scalar struct: `n`, `x`, `z`, `phase` of the product `a b`, with the exact phase.

**Errors:** `ricemath:pauli:invalid_input`: wrong class, shape, noninteger value or value outside the stated limits. Supply inputs with the listed types and limits. `ricemath:pauli:size_mismatch`: wrong word-vector length or unequal qubit counts. Use the lengths in the input table and the same n in both structs.

**Example:**

```matlab
a = struct('n', 2, 'x', uint64(1), 'z', uint64(2), 'phase', 0);
b = struct('n', 2, 'x', uint64(2), 'z', uint64(0), 'phase', 0);
r = ricemath.pauli.product(a, b);
fprintf('x %g z %g phase %g\n', double(r.x), double(r.z), r.phase);
```

```text
x 3 z 2 phase 1
```

**Method:** It calls `rm_pauli_product` of the C library.


### symplectic_inner_product

**In plain words:** Gives 0 when two Pauli strings commute and 1 when they anticommute. Use it when you want a number, for example to fill a matrix.

**Call:** `result = ricemath.pauli.symplectic_inner_product(a, b)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| a | scalar struct | none | First Pauli string | n: double scalar, 1 to 16384; x and z: uint64 vectors of ceil(n/64) words; phase: double scalar, 0 to 3; zero padding |
| b | scalar struct | none | Second Pauli string | n: double scalar, 1 to 16384; x and z: uint64 vectors of ceil(n/64) words; phase: double scalar, 0 to 3; zero padding |

**Result:** Double scalar, 0 or 1. It is 1 when the strings do not commute.

**Errors:** `ricemath:pauli:invalid_input`: wrong class, shape, noninteger value or value outside the stated limits. Supply inputs with the listed types and limits. `ricemath:pauli:size_mismatch`: wrong word-vector length or unequal qubit counts. Use the lengths in the input table and the same n in both structs.

**Example:**

```matlab
a = struct('n', 2, 'x', uint64(1), 'z', uint64(2), 'phase', 0);
b = struct('n', 2, 'x', uint64(2), 'z', uint64(0), 'phase', 0);
fprintf('%d\n', ricemath.pauli.symplectic_inner_product(a, b));
```

```text
1
```

**Method:** It calls `rm_pauli_symplectic_inner_product` of the C library.


### commutes

**In plain words:** Tells you if two Pauli strings can swap places without a sign change. Use it to test if two checks can be measured together.

**Call:** `result = ricemath.pauli.commutes(a, b)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| a | scalar struct | none | First Pauli string | n: double scalar, 1 to 16384; x and z: uint64 vectors of ceil(n/64) words; phase: double scalar, 0 to 3; zero padding |
| b | scalar struct | none | Second Pauli string | n: double scalar, 1 to 16384; x and z: uint64 vectors of ceil(n/64) words; phase: double scalar, 0 to 3; zero padding |

**Result:** Double scalar: 1 when the strings commute, 0 when they do not.

**Errors:** `ricemath:pauli:invalid_input`: wrong class, shape, noninteger value or value outside the stated limits. Supply inputs with the listed types and limits. `ricemath:pauli:size_mismatch`: wrong word-vector length or unequal qubit counts. Use the lengths in the input table and the same n in both structs.

**Example:**

```matlab
a = struct('n', 2, 'x', uint64(1), 'z', uint64(2), 'phase', 0);
b = struct('n', 2, 'x', uint64(2), 'z', uint64(0), 'phase', 0);
fprintf('%d\n', ricemath.pauli.commutes(a, b));
```

```text
0
```

**Method:** It calls `rm_pauli_commutes` of the C library.


### apply_cx

**In plain words:** Adds the controlled-NOT gate. It flips the target qubit when the control qubit is set.

**Call:** `result = ricemath.pauli.apply_cx(tableau, control, target)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| tableau | scalar struct | none | Clifford operation or state | n: double scalar, 1 to 16384; bits: uint64 vector of 4*n*ceil(n/64) words; signs: uint64 vector of ceil(2*n/64) words; zero padding and valid symplectic rows |

**Result:** Scalar struct: `n`, `bits`, `signs`. It is a new tableau; the input does not change.

**Errors:** `ricemath:pauli:invalid_input`: wrong class, shape, noninteger value or value outside the stated limits. Supply inputs with the listed types and limits. `ricemath:pauli:size_mismatch`: wrong word-vector length or unequal qubit counts. Use the lengths in the input table and the same n in both structs. `ricemath:pauli:not_symplectic`: rows do not describe a Clifford operation. Supply a valid tableau. `control` and `target` must be different qubit numbers from 0 to n-1.

**Example:**

```matlab
t = ricemath.pauli.tableau_identity(2);
t = ricemath.pauli.apply_cx(t, 0, 1);
fprintf('%s\n', ricemath.pauli.write_tableau(t));
```

```text
+XX,+IX,+ZI,+ZZ
```

**Method:** It calls `rm_pauli_apply_cx` of the C library on a copy of the input.


### apply_cz

**In plain words:** Adds the controlled-Z gate. It flips the phase when both qubits are set. The order of the two qubits does not matter.

**Call:** `result = ricemath.pauli.apply_cz(tableau, a, b)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| tableau | scalar struct | none | Clifford operation or state | n: double scalar, 1 to 16384; bits: uint64 vector of 4*n*ceil(n/64) words; signs: uint64 vector of ceil(2*n/64) words; zero padding and valid symplectic rows |

**Result:** Scalar struct: `n`, `bits`, `signs`. It is a new tableau; the input does not change.

**Errors:** `ricemath:pauli:invalid_input`: wrong class, shape, noninteger value or value outside the stated limits. Supply inputs with the listed types and limits. `ricemath:pauli:size_mismatch`: wrong word-vector length or unequal qubit counts. Use the lengths in the input table and the same n in both structs. `ricemath:pauli:not_symplectic`: rows do not describe a Clifford operation. Supply a valid tableau. The two qubit numbers must be different and from 0 to n-1.

**Example:**

```matlab
t = ricemath.pauli.tableau_identity(2);
t = ricemath.pauli.apply_cz(t, 0, 1);
fprintf('%s\n', ricemath.pauli.write_tableau(t));
```

```text
+XZ,+ZX,+ZI,+IZ
```

**Method:** It calls `rm_pauli_apply_cz` of the C library on a copy of the input.


### tableau_identity

**In plain words:** Makes the Clifford operation that changes nothing, for `n` qubits. Use it as the start of a chain of gates.

**Call:** `result = ricemath.pauli.tableau_identity(n)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| n | double scalar | qubits | Number of qubits | 1 to 16384 |

**Result:** Scalar struct: `n`, `bits`, `signs` of the operation that changes nothing.

**Errors:** `ricemath:pauli:invalid_input`: `n` is not an integer from 1 to 16384. Give `n` in the stated limits.

**Example:**

```matlab
fprintf('%s\n', ricemath.pauli.write_tableau(ricemath.pauli.tableau_identity(2)));
```

```text
+XI,+IX,+ZI,+IZ
```

**Method:** It calls `rm_pauli_tableau_identity` of the C library.


### compose

**In plain words:** Joins two Clifford operations into one. The first runs before the second. Use it to merge two circuits into one tableau.

**Call:** `result = ricemath.pauli.compose(first, second)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| first | scalar struct | none | Operation that runs first | n: double scalar, 1 to 16384; bits: uint64 vector of 4*n*ceil(n/64) words; signs: uint64 vector of ceil(2*n/64) words; zero padding and valid symplectic rows |
| second | scalar struct | none | Operation that runs second | n: double scalar, 1 to 16384; bits: uint64 vector of 4*n*ceil(n/64) words; signs: uint64 vector of ceil(2*n/64) words; zero padding and valid symplectic rows |

**Result:** Scalar struct: `n`, `bits`, `signs` of the operation `first`, then `second`.

**Errors:** `ricemath:pauli:invalid_input`: wrong class, shape, noninteger value or value outside the stated limits. Supply inputs with the listed types and limits. `ricemath:pauli:size_mismatch`: wrong word-vector length or unequal qubit counts. Use the lengths in the input table and the same n in both structs. `ricemath:pauli:not_symplectic`: rows do not describe a Clifford operation. Supply a valid tableau.

**Example:**

```matlab
t = ricemath.pauli.parse_tableau('+Z,+X');
u = ricemath.pauli.compose(t, t);
fprintf('%s\n', ricemath.pauli.write_tableau(u));
```

```text
+X,+Z
```

**Method:** It calls `rm_pauli_compose` of the C library.


### inverse

**In plain words:** Gives the operation that undoes a Clifford operation. Use it to run a circuit backward.

**Call:** `result = ricemath.pauli.inverse(tableau)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| tableau | scalar struct | none | Operation to undo | n: double scalar, 1 to 16384; bits: uint64 vector of 4*n*ceil(n/64) words; signs: uint64 vector of ceil(2*n/64) words; zero padding and valid symplectic rows |

**Result:** Scalar struct: `n`, `bits`, `signs` of the inverse operation.

**Errors:** `ricemath:pauli:invalid_input`: wrong class, shape, noninteger value or value outside the stated limits. Supply inputs with the listed types and limits. `ricemath:pauli:size_mismatch`: wrong word-vector length or unequal qubit counts. Use the lengths in the input table and the same n in both structs. `ricemath:pauli:not_symplectic`: rows do not describe a Clifford operation. Supply a valid tableau.

**Example:**

```matlab
t = ricemath.pauli.parse_tableau('+Z,+X');
u = ricemath.pauli.inverse(t);
fprintf('%s\n', ricemath.pauli.write_tableau(u));
```

```text
+Z,+X
```

**Method:** It calls `rm_pauli_inverse` of the C library.

### conjugate

**In plain words:** Tells you what a Clifford operation does to a Pauli string. Use it to follow an error through a circuit.

**Call:** `result = ricemath.pauli.conjugate(tableau, pauli)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| tableau | scalar struct | none | Clifford operation | n: double scalar, 1 to 16384; bits: uint64 vector of 4*n*ceil(n/64) words; signs: uint64 vector of ceil(2*n/64) words; zero padding and valid symplectic rows |
| pauli | scalar struct | none | Pauli string with the same n | n: double scalar, 1 to 16384; x and z: uint64 vectors of ceil(n/64) words; phase: double scalar, 0 to 3; zero padding |

**Result:** Pauli: `n`, `x`, `z`, `phase`.

**Errors:** `ricemath:pauli:invalid_input`: wrong class, shape, noninteger value or value outside the stated limits. Supply inputs with the listed types and limits. `ricemath:pauli:size_mismatch`: wrong word-vector length or unequal qubit counts. Use the lengths in the input table and the same n in both structs. `ricemath:pauli:not_symplectic`: rows do not describe a Clifford operation. Supply a valid tableau.

**Example:**

```matlab
t = ricemath.pauli.parse_tableau('+Z,+X');
p = ricemath.pauli.conjugate(t, ricemath.pauli.parse_pauli('+X'));
fprintf('%d %d %d\n', p.x, p.z, p.phase);
```

```text
0 1 0
```

**Method:** It calls `rm_pauli_conjugate` of the C library.

### parse_pauli

**In plain words:** Reads a Pauli string from text such as `-XZI`. Use it to take input from a file or a person.

**Call:** `result = ricemath.pauli.parse_pauli(text)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| text | Character row | none | Optional sign (`+`, `-`, `+i`, `-i` or `i`) and then letters `I`, `X`, `Y`, `Z` | Qubit numbers from 0; `n` from 1 to 16384 |

**Result:** Pauli: `n`, `x`, `z`, `phase`.

**Errors:** `ricemath:pauli:invalid_input`: `text` is not a character row, or it has more than 16384 letters. Give values in the stated limits. `ricemath:pauli:parse`: the text is bad; the message gives the byte offset. Correct the text.

**Example:**

```matlab
p = ricemath.pauli.parse_pauli('-ZI');
fprintf('%d %d %d\n', p.x, p.z, p.phase);
```

```text
0 1 2
```

**Method:** It calls `rm_pauli_parse_pauli` with storage of one word for each 64 letters.

### parse_tableau

**In plain words:** Reads a Clifford operation from text such as `+Z,+X`. Use it to load a saved operation.

**Call:** `result = ricemath.pauli.parse_tableau(text)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| text | character row | none | Tableau text: `2n` Pauli rows with a sign, separated by `,` | ASCII; `n` from 1 to 16384 |

**Result:** Scalar struct: `n`, `bits`, `signs`. `n` is the number of letters of the first row.

**Errors:** `ricemath:pauli:parse`: the text has a bad byte, an empty row, a row of the wrong length or the wrong number of rows. Fix the text at the byte in the message. `ricemath:pauli:not_symplectic`: the rows do not describe a Clifford operation. `ricemath:pauli:invalid_input`: `text` is not a character row. Give a character row.

**Example:**

```matlab
t = ricemath.pauli.parse_tableau('+Z,+X');
fprintf('%d ', t.bits);
fprintf('\n');
```

```text
0 1 1 0 
```

**Method:** It sizes the storage from the first row, then calls `rm_pauli_parse_tableau` of the C library.


### write_tableau

**In plain words:** Writes a tableau as text. Use it to save or to show a Clifford operation.

**Call:** `result = ricemath.pauli.write_tableau(tableau)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| tableau | scalar struct | none | Clifford operation or state | n: double scalar, 1 to 16384; bits: uint64 vector of 4*n*ceil(n/64) words; signs: uint64 vector of ceil(2*n/64) words; zero padding and valid symplectic rows |

**Result:** Character row: `2n` Pauli rows, each with a sign, separated by `,`.

**Errors:** `ricemath:pauli:invalid_input`: wrong class, shape, noninteger value or value outside the stated limits. Supply inputs with the listed types and limits. `ricemath:pauli:size_mismatch`: wrong word-vector length or unequal qubit counts. Use the lengths in the input table and the same n in both structs. `ricemath:pauli:not_symplectic`: rows do not describe a Clifford operation. Supply a valid tableau.

**Example:**

```matlab
fprintf('%s\n', ricemath.pauli.write_tableau(ricemath.pauli.parse_tableau('Z,X')));
```

```text
+Z,+X
```

**Method:** It calls `rm_pauli_write_tableau` of the C library with a buffer of enough size.

### zero_state

**In plain words:** Makes the state of `n` qubits that are all `|0>`.

**Call:** `result = ricemath.pauli.zero_state(n)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| arguments | Scalar qubits | none | As in the call | Qubit numbers from 0; `n` from 1 to 16384 |

**Result:** Tableau: `n`, `bits`, `signs`.

**Errors:** `ricemath:pauli:invalid_input`: a qubit is out of range, two qubits are equal or a value is not an integer. Give values in the stated limits. `ricemath:pauli:size_mismatch`: the two arguments have different sizes. Give arguments of one size.

**Example:**

```matlab
state = ricemath.pauli.zero_state(2);
fprintf('%d ', state.bits);
fprintf('\n');
```

```text
1 0 2 0 0 1 0 2 
```

**Method:** It calls `rm_pauli_zero_state` of the C library on a copy of the input.


### state_apply_gate

**In plain words:** Applies one gate to a state. The gate is a (kind, a, b) triple of numbers.

**Call:** `result = ricemath.pauli.state_apply_gate(tableau, gate)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| arguments | Tableau; one gate triple | none | As in the call | Qubit numbers from 0; `n` from 1 to 16384 |

**Result:** Tableau: `n`, `bits`, `signs`.

**Errors:** `ricemath:pauli:invalid_input`: a qubit is out of range, two qubits are equal or a value is not an integer. Give values in the stated limits. `ricemath:pauli:size_mismatch`: the two arguments have different sizes. Give arguments of one size.

**Example:**

```matlab
tableau = ricemath.pauli.zero_state(2);
tableau = ricemath.pauli.state_apply_gate(tableau, [0; 0; 0]);
fprintf('%d ', tableau.bits);
fprintf('\n');
```

```text
0 1 2 0 1 0 0 2 
```

**Method:** It calls `rm_pauli_state_apply_gate` of the C library on a copy of the input.


### measure_z

**In plain words:** Measures one qubit in the Z basis. If the result is not certain, it is the bit that you give, and the state collapses to match.

**Call:** `result = ricemath.pauli.measure_z(tableau, qubit, random_bit)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| arguments | State; qubit number; bit 0 or 1 | none | As in the call | Qubit numbers from 0; `n` from 1 to 16384 |

**Result:** Struct: `outcome` (1 is the eigenvalue -1), `random` (1 if not certain), `state` (tableau).

**Errors:** `ricemath:pauli:invalid_input`: a qubit is out of range, two qubits are equal or a value is not an integer. Give values in the stated limits. `ricemath:pauli:size_mismatch`: the two arguments have different sizes. Give arguments of one size.

**Example:**

```matlab
tableau = ricemath.pauli.zero_state(2);
m = ricemath.pauli.measure_z(tableau, 0, 1);
fprintf('%d %d\n', m.outcome, m.random);
```

```text
0 0
```

**Method:** It calls `rm_pauli_measure_z` of the C library on a copy of the input.


### measure_pauli

**In plain words:** Measures any Hermitian Pauli string (phase +1 or -1).

**Call:** `result = ricemath.pauli.measure_pauli(tableau, pauli, random_bit)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| arguments | State; Pauli; bit 0 or 1 | none | As in the call | Qubit numbers from 0; `n` from 1 to 16384 |

**Result:** Struct as `measure_z`.

**Errors:** `ricemath:pauli:invalid_input`: a qubit is out of range, two qubits are equal or a value is not an integer. Give values in the stated limits. `ricemath:pauli:size_mismatch`: the two arguments have different sizes. Give arguments of one size.

**Example:**

```matlab
tableau = ricemath.pauli.zero_state(2);
p = struct('n', 2, 'x', uint64(0), 'z', uint64(1), 'phase', 0);
m = ricemath.pauli.measure_pauli(tableau, p, 0);
fprintf('%d %d\n', m.outcome, m.random);
```

```text
0 0
```

**Method:** It calls `rm_pauli_measure_pauli` of the C library on a copy of the input.


### expectation

**In plain words:** Gives the mean value of a Hermitian Pauli string on the state: -1, 0 or 1. The state does not change.

**Call:** `result = ricemath.pauli.expectation(tableau, pauli)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| arguments | State; Pauli | none | As in the call | Qubit numbers from 0; `n` from 1 to 16384 |

**Result:** Double -1, 0 or 1.

**Errors:** `ricemath:pauli:invalid_input`: a qubit is out of range, two qubits are equal or a value is not an integer. Give values in the stated limits. `ricemath:pauli:size_mismatch`: the two arguments have different sizes. Give arguments of one size.

**Example:**

```matlab
tableau = ricemath.pauli.zero_state(2);
p = struct('n', 2, 'x', uint64(0), 'z', uint64(1), 'phase', 2);
fprintf('%d\n', ricemath.pauli.expectation(tableau, p));
```

```text
-1
```

**Method:** It calls `rm_pauli_expectation` of the C library on a copy of the input.


### reset_z

**In plain words:** Sets a qubit to `|0>`: it measures Z and flips the qubit if the result was -1.

**Call:** `result = ricemath.pauli.reset_z(tableau, qubit, random_bit)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| arguments | State; qubit number; bit 0 or 1 | none | As in the call | Qubit numbers from 0; `n` from 1 to 16384 |

**Result:** Struct as `measure_z`.

**Errors:** `ricemath:pauli:invalid_input`: a qubit is out of range, two qubits are equal or a value is not an integer. Give values in the stated limits. `ricemath:pauli:size_mismatch`: the two arguments have different sizes. Give arguments of one size.

**Example:**

```matlab
tableau = ricemath.pauli.zero_state(2);
tableau = ricemath.pauli.apply_circuit(tableau, [3; 0; 0]);
m = ricemath.pauli.reset_z(tableau, 0, 0);
fprintf('%d %d\n', m.outcome, m.random);
```

```text
1 0
```

**Method:** It calls `rm_pauli_reset_z` of the C library on a copy of the input.


### stabilizer_canonical_form

**In plain words:** Writes the stabilizer rows in one fixed reduced form, so two equal states give equal output.

**Call:** `result = ricemath.pauli.stabilizer_canonical_form(tableau)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| arguments | State | none | As in the call | Qubit numbers from 0; `n` from 1 to 16384 |

**Result:** Struct: `rows` (uint64 column, x then z words for each row), `signs` (uint64 column).

**Errors:** `ricemath:pauli:invalid_input`: a qubit is out of range, two qubits are equal or a value is not an integer. Give values in the stated limits. `ricemath:pauli:size_mismatch`: the two arguments have different sizes. Give arguments of one size.

**Example:**

```matlab
tableau = ricemath.pauli.zero_state(2);
r = ricemath.pauli.stabilizer_canonical_form(tableau);
fprintf('%d ', r.rows);
fprintf('\n');
```

```text
0 1 0 2 
```

**Method:** It calls `rm_pauli_stabilizer_canonical_form` of the C library on a copy of the input.


### states_equal

**In plain words:** Tells if two states of the same size are the same state.

**Call:** `result = ricemath.pauli.states_equal(a, b)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| arguments | Two states | none | As in the call | Qubit numbers from 0; `n` from 1 to 16384 |

**Result:** Double 1 or 0.

**Errors:** `ricemath:pauli:invalid_input`: a qubit is out of range, two qubits are equal or a value is not an integer. Give values in the stated limits. `ricemath:pauli:size_mismatch`: the two arguments have different sizes. Give arguments of one size.

**Example:**

```matlab
tableau = ricemath.pauli.zero_state(2);
fprintf('%d\n', ricemath.pauli.states_equal(tableau, tableau));
```

```text
1
```

**Method:** It calls `rm_pauli_states_equal` of the C library on a copy of the input.


### apply_sqrt_x

**In plain words:** Applies the square root of X to one qubit of a tableau.

**Call:** `result = ricemath.pauli.apply_sqrt_x(tableau, q)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| arguments | State or tableau; qubit number | none | As in the call | Qubit numbers from 0; `n` from 1 to 16384 |

**Result:** Tableau: `n`, `bits`, `signs`.

**Errors:** `ricemath:pauli:invalid_input`: a qubit is out of range, two qubits are equal or a value is not an integer. Give values in the stated limits. `ricemath:pauli:size_mismatch`: the two arguments have different sizes. Give arguments of one size.

**Example:**

```matlab
tableau = ricemath.pauli.zero_state(2);
tableau = ricemath.pauli.apply_sqrt_x(tableau, 0);
fprintf('%d ', tableau.bits);
fprintf('%d ', tableau.signs);
fprintf('\n');
```

```text
1 0 2 0 1 1 0 2 4 
```

**Method:** It calls `rm_pauli_apply_sqrt_x` of the C library on a copy of the input.


### apply_sqrt_x_dag

**In plain words:** Applies the inverse of the square root of X to one qubit of a tableau.

**Call:** `result = ricemath.pauli.apply_sqrt_x_dag(tableau, q)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| arguments | State or tableau; qubit number | none | As in the call | Qubit numbers from 0; `n` from 1 to 16384 |

**Result:** Tableau: `n`, `bits`, `signs`.

**Errors:** `ricemath:pauli:invalid_input`: a qubit is out of range, two qubits are equal or a value is not an integer. Give values in the stated limits. `ricemath:pauli:size_mismatch`: the two arguments have different sizes. Give arguments of one size.

**Example:**

```matlab
tableau = ricemath.pauli.zero_state(2);
tableau = ricemath.pauli.apply_sqrt_x_dag(tableau, 0);
fprintf('%d ', tableau.bits);
fprintf('%d ', tableau.signs);
fprintf('\n');
```

```text
1 0 2 0 1 1 0 2 0 
```

**Method:** It calls `rm_pauli_apply_sqrt_x_dag` of the C library on a copy of the input.


### apply_sqrt_y

**In plain words:** Applies the square root of Y to one qubit of a tableau.

**Call:** `result = ricemath.pauli.apply_sqrt_y(tableau, q)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| arguments | State or tableau; qubit number | none | As in the call | Qubit numbers from 0; `n` from 1 to 16384 |

**Result:** Tableau: `n`, `bits`, `signs`.

**Errors:** `ricemath:pauli:invalid_input`: a qubit is out of range, two qubits are equal or a value is not an integer. Give values in the stated limits. `ricemath:pauli:size_mismatch`: the two arguments have different sizes. Give arguments of one size.

**Example:**

```matlab
tableau = ricemath.pauli.zero_state(2);
tableau = ricemath.pauli.apply_sqrt_y(tableau, 0);
fprintf('%d ', tableau.bits);
fprintf('%d ', tableau.signs);
fprintf('\n');
```

```text
0 1 2 0 1 0 0 2 1 
```

**Method:** It calls `rm_pauli_apply_sqrt_y` of the C library on a copy of the input.


### apply_sqrt_y_dag

**In plain words:** Applies the inverse of the square root of Y to one qubit of a tableau.

**Call:** `result = ricemath.pauli.apply_sqrt_y_dag(tableau, q)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| arguments | State or tableau; qubit number | none | As in the call | Qubit numbers from 0; `n` from 1 to 16384 |

**Result:** Tableau: `n`, `bits`, `signs`.

**Errors:** `ricemath:pauli:invalid_input`: a qubit is out of range, two qubits are equal or a value is not an integer. Give values in the stated limits. `ricemath:pauli:size_mismatch`: the two arguments have different sizes. Give arguments of one size.

**Example:**

```matlab
tableau = ricemath.pauli.zero_state(2);
tableau = ricemath.pauli.apply_sqrt_y_dag(tableau, 0);
fprintf('%d ', tableau.bits);
fprintf('%d ', tableau.signs);
fprintf('\n');
```

```text
0 1 2 0 1 0 0 2 4 
```

**Method:** It calls `rm_pauli_apply_sqrt_y_dag` of the C library on a copy of the input.


### apply_cy

**In plain words:** Applies a controlled-Y gate to two qubits of a tableau. The first qubit is the control.

**Call:** `result = ricemath.pauli.apply_cy(tableau, a, b)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| arguments | State or tableau; two qubit numbers | none | As in the call | Qubit numbers from 0; `n` from 1 to 16384 |

**Result:** Tableau: `n`, `bits`, `signs`.

**Errors:** `ricemath:pauli:invalid_input`: a qubit is out of range, two qubits are equal or a value is not an integer. Give values in the stated limits. `ricemath:pauli:size_mismatch`: the two arguments have different sizes. Give arguments of one size.

**Example:**

```matlab
tableau = ricemath.pauli.zero_state(2);
tableau = ricemath.pauli.apply_cy(tableau, 0, 1);
fprintf('%d ', tableau.bits);
fprintf('%d ', tableau.signs);
fprintf('\n');
```

```text
3 2 2 1 0 1 0 3 0 
```

**Method:** It calls `rm_pauli_apply_cy` of the C library on a copy of the input.


### apply_iswap

**In plain words:** Applies the iSWAP gate to two qubits of a tableau.

**Call:** `result = ricemath.pauli.apply_iswap(tableau, a, b)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| arguments | State or tableau; two qubit numbers | none | As in the call | Qubit numbers from 0; `n` from 1 to 16384 |

**Result:** Tableau: `n`, `bits`, `signs`.

**Errors:** `ricemath:pauli:invalid_input`: a qubit is out of range, two qubits are equal or a value is not an integer. Give values in the stated limits. `ricemath:pauli:size_mismatch`: the two arguments have different sizes. Give arguments of one size.

**Example:**

```matlab
tableau = ricemath.pauli.zero_state(2);
tableau = ricemath.pauli.apply_iswap(tableau, 0, 1);
fprintf('%d ', tableau.bits);
fprintf('%d ', tableau.signs);
fprintf('\n');
```

```text
2 3 1 3 0 2 0 1 0 
```

**Method:** It calls `rm_pauli_apply_iswap` of the C library on a copy of the input.


### apply_iswap_dag

**In plain words:** Applies the inverse of the iSWAP gate to two qubits of a tableau.

**Call:** `result = ricemath.pauli.apply_iswap_dag(tableau, a, b)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| arguments | State or tableau; two qubit numbers | none | As in the call | Qubit numbers from 0; `n` from 1 to 16384 |

**Result:** Tableau: `n`, `bits`, `signs`.

**Errors:** `ricemath:pauli:invalid_input`: a qubit is out of range, two qubits are equal or a value is not an integer. Give values in the stated limits. `ricemath:pauli:size_mismatch`: the two arguments have different sizes. Give arguments of one size.

**Example:**

```matlab
tableau = ricemath.pauli.zero_state(2);
tableau = ricemath.pauli.apply_iswap_dag(tableau, 0, 1);
fprintf('%d ', tableau.bits);
fprintf('%d ', tableau.signs);
fprintf('\n');
```

```text
2 3 1 3 0 2 0 1 3 
```

**Method:** It calls `rm_pauli_apply_iswap_dag` of the C library on a copy of the input.


### apply_sqrt_xx

**In plain words:** Applies the square root of X tensor X to two qubits of a tableau.

**Call:** `result = ricemath.pauli.apply_sqrt_xx(tableau, a, b)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| arguments | State or tableau; two qubit numbers | none | As in the call | Qubit numbers from 0; `n` from 1 to 16384 |

**Result:** Tableau: `n`, `bits`, `signs`.

**Errors:** `ricemath:pauli:invalid_input`: a qubit is out of range, two qubits are equal or a value is not an integer. Give values in the stated limits. `ricemath:pauli:size_mismatch`: the two arguments have different sizes. Give arguments of one size.

**Example:**

```matlab
tableau = ricemath.pauli.zero_state(2);
tableau = ricemath.pauli.apply_sqrt_xx(tableau, 0, 1);
fprintf('%d ', tableau.bits);
fprintf('%d ', tableau.signs);
fprintf('\n');
```

```text
1 0 2 0 3 1 3 2 12 
```

**Method:** It calls `rm_pauli_apply_sqrt_xx` of the C library on a copy of the input.


### apply_sqrt_xx_dag

**In plain words:** Applies the inverse of the square root of X tensor X to two qubits of a tableau.

**Call:** `result = ricemath.pauli.apply_sqrt_xx_dag(tableau, a, b)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| arguments | State or tableau; two qubit numbers | none | As in the call | Qubit numbers from 0; `n` from 1 to 16384 |

**Result:** Tableau: `n`, `bits`, `signs`.

**Errors:** `ricemath:pauli:invalid_input`: a qubit is out of range, two qubits are equal or a value is not an integer. Give values in the stated limits. `ricemath:pauli:size_mismatch`: the two arguments have different sizes. Give arguments of one size.

**Example:**

```matlab
tableau = ricemath.pauli.zero_state(2);
tableau = ricemath.pauli.apply_sqrt_xx_dag(tableau, 0, 1);
fprintf('%d ', tableau.bits);
fprintf('%d ', tableau.signs);
fprintf('\n');
```

```text
1 0 2 0 3 1 3 2 0 
```

**Method:** It calls `rm_pauli_apply_sqrt_xx_dag` of the C library on a copy of the input.


### apply_sqrt_yy

**In plain words:** Applies the square root of Y tensor Y to two qubits of a tableau.

**Call:** `result = ricemath.pauli.apply_sqrt_yy(tableau, a, b)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| arguments | State or tableau; two qubit numbers | none | As in the call | Qubit numbers from 0; `n` from 1 to 16384 |

**Result:** Tableau: `n`, `bits`, `signs`.

**Errors:** `ricemath:pauli:invalid_input`: a qubit is out of range, two qubits are equal or a value is not an integer. Give values in the stated limits. `ricemath:pauli:size_mismatch`: the two arguments have different sizes. Give arguments of one size.

**Example:**

```matlab
tableau = ricemath.pauli.zero_state(2);
tableau = ricemath.pauli.apply_sqrt_yy(tableau, 0, 1);
fprintf('%d ', tableau.bits);
fprintf('%d ', tableau.signs);
fprintf('\n');
```

```text
2 3 1 3 3 2 3 1 3 
```

**Method:** It calls `rm_pauli_apply_sqrt_yy` of the C library on a copy of the input.


### apply_sqrt_yy_dag

**In plain words:** Applies the inverse of the square root of Y tensor Y to two qubits of a tableau.

**Call:** `result = ricemath.pauli.apply_sqrt_yy_dag(tableau, a, b)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| arguments | State or tableau; two qubit numbers | none | As in the call | Qubit numbers from 0; `n` from 1 to 16384 |

**Result:** Tableau: `n`, `bits`, `signs`.

**Errors:** `ricemath:pauli:invalid_input`: a qubit is out of range, two qubits are equal or a value is not an integer. Give values in the stated limits. `ricemath:pauli:size_mismatch`: the two arguments have different sizes. Give arguments of one size.

**Example:**

```matlab
tableau = ricemath.pauli.zero_state(2);
tableau = ricemath.pauli.apply_sqrt_yy_dag(tableau, 0, 1);
fprintf('%d ', tableau.bits);
fprintf('%d ', tableau.signs);
fprintf('\n');
```

```text
2 3 1 3 3 2 3 1 12 
```

**Method:** It calls `rm_pauli_apply_sqrt_yy_dag` of the C library on a copy of the input.


### apply_sqrt_zz

**In plain words:** Applies the square root of Z tensor Z to two qubits of a tableau.

**Call:** `result = ricemath.pauli.apply_sqrt_zz(tableau, a, b)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| arguments | State or tableau; two qubit numbers | none | As in the call | Qubit numbers from 0; `n` from 1 to 16384 |

**Result:** Tableau: `n`, `bits`, `signs`.

**Errors:** `ricemath:pauli:invalid_input`: a qubit is out of range, two qubits are equal or a value is not an integer. Give values in the stated limits. `ricemath:pauli:size_mismatch`: the two arguments have different sizes. Give arguments of one size.

**Example:**

```matlab
tableau = ricemath.pauli.zero_state(2);
tableau = ricemath.pauli.apply_sqrt_zz(tableau, 0, 1);
fprintf('%d ', tableau.bits);
fprintf('%d ', tableau.signs);
fprintf('\n');
```

```text
1 3 2 3 0 1 0 2 0 
```

**Method:** It calls `rm_pauli_apply_sqrt_zz` of the C library on a copy of the input.


### apply_sqrt_zz_dag

**In plain words:** Applies the inverse of the square root of Z tensor Z to two qubits of a tableau.

**Call:** `result = ricemath.pauli.apply_sqrt_zz_dag(tableau, a, b)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| arguments | State or tableau; two qubit numbers | none | As in the call | Qubit numbers from 0; `n` from 1 to 16384 |

**Result:** Tableau: `n`, `bits`, `signs`.

**Errors:** `ricemath:pauli:invalid_input`: a qubit is out of range, two qubits are equal or a value is not an integer. Give values in the stated limits. `ricemath:pauli:size_mismatch`: the two arguments have different sizes. Give arguments of one size.

**Example:**

```matlab
tableau = ricemath.pauli.zero_state(2);
tableau = ricemath.pauli.apply_sqrt_zz_dag(tableau, 0, 1);
fprintf('%d ', tableau.bits);
fprintf('%d ', tableau.signs);
fprintf('\n');
```

```text
1 3 2 3 0 1 0 2 3 
```

**Method:** It calls `rm_pauli_apply_sqrt_zz_dag` of the C library on a copy of the input.


### letter

**In plain words:** Tells you which letter a Pauli string has on one qubit.

**Call:** `result = ricemath.pauli.letter(pauli, q)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| arguments | Pauli; qubit number | none | pauli (Pauli struct), q (qubit number from 0) | Qubit numbers from 0; `n` from 1 to 16384 |

**Result:** Double scalar: 0 is `I`, 1 is `X`, 2 is `Y`, 3 is `Z`.

**Errors:** `ricemath:pauli:invalid_input`: a field is wrong or `q` is not less than `n`. Give values in the stated limits.

**Example:**

```matlab
p = ricemath.pauli.parse_pauli_reversed('-ZYX');
fprintf('%d\n', ricemath.pauli.letter(p, 0));
```

```text
1
```

**Method:** It reads the `x` and `z` bits of the qubit with `rm_pauli_letter`.

### set_letter

**In plain words:** Gives you a copy of a Pauli string with one letter changed.

**Call:** `result = ricemath.pauli.set_letter(pauli, q, letter)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| arguments | Pauli; qubit number; letter code 0 to 3 | none | pauli (Pauli struct), q (qubit number from 0), letter (0 `I`, 1 `X`, 2 `Y`, 3 `Z`) | Qubit numbers from 0; `n` from 1 to 16384 |

**Result:** Pauli: `n`, `x`, `z`, `phase`. The input does not change.

**Errors:** `ricemath:pauli:invalid_input`: `q` is not less than `n`, or `letter` is not 0 to 3. Give values in the stated limits.

**Example:**

```matlab
p = ricemath.pauli.parse_pauli_reversed('-ZYX');
q = ricemath.pauli.set_letter(p, 1, 0);
fprintf('%s\n', ricemath.pauli.write_pauli_reversed(q));
```

```text
-ZIX
```

**Method:** It calls `rm_pauli_set_letter` on a copy of the input.

### parse_pauli_sparse

**In plain words:** Reads a Pauli string from sparse text such as `-iX0*Z2`. Sparse text lists only the qubits that are not `I`.

**Call:** `result = ricemath.pauli.parse_pauli_sparse(text, n)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| arguments | Character row; scalar qubits | none | text (character row), n (qubits, 1 to 16384) | Qubit numbers from 0; `n` from 1 to 16384 |

**Result:** Pauli: `n`, `x`, `z`, `phase`.

**Errors:** `ricemath:pauli:invalid_input`: `n` is out of range, or `text` is not a character row. Give values in the stated limits. `ricemath:pauli:parse`: the text is bad; the message gives the byte offset. Correct the text.

**Example:**

```matlab
p = ricemath.pauli.parse_pauli_sparse('-iX0*Z2', 3);
fprintf('%d %d %d\n', p.x, p.z, p.phase);
```

```text
1 4 3
```

**Method:** It calls `rm_pauli_parse_pauli_sparse` with storage of `ceil(n/64)` words.

### parse_pauli_reversed

**In plain words:** Reads a Pauli string from text with qubit 0 last, such as `-ZYX`. The number of letters sets `n`.

**Call:** `result = ricemath.pauli.parse_pauli_reversed(text)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| arguments | Character row | none | text (character row) | Qubit numbers from 0; `n` from 1 to 16384 |

**Result:** Pauli: `n`, `x`, `z`, `phase`.

**Errors:** `ricemath:pauli:invalid_input`: `text` is not a character row, or it has more than 16384 letters. Give values in the stated limits. `ricemath:pauli:parse`: the text is bad; the message gives the byte offset. Correct the text.

**Example:**

```matlab
p = ricemath.pauli.parse_pauli_reversed('-ZYX');
fprintf('%d %d %d\n', p.x, p.z, p.phase);
```

```text
3 6 2
```

**Method:** It calls `rm_pauli_parse_pauli_reversed` with storage of one word for each 64 letters.

### write_pauli_sparse

**In plain words:** Writes a Pauli string as sparse text, for example `-X0*Y1*Z2`.

**Call:** `result = ricemath.pauli.write_pauli_sparse(pauli)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| arguments | Pauli | none | pauli (Pauli struct) | Qubit numbers from 0; `n` from 1 to 16384 |

**Result:** Character row of sparse text.

**Errors:** `ricemath:pauli:invalid_input`: a field of the Pauli struct is wrong. Give values in the stated limits.

**Example:**

```matlab
p = ricemath.pauli.parse_pauli_reversed('-ZYX');
fprintf('%s\n', ricemath.pauli.write_pauli_sparse(p));
```

```text
-X0*Y1*Z2
```

**Method:** It calls `rm_pauli_write_pauli_sparse` with a buffer large enough for 16384 qubits.

### write_pauli_reversed

**In plain words:** Writes a Pauli string as text with qubit 0 last, for example `-ZYX`. A phase of `+1` has no sign and `+i` is written as `i`.

**Call:** `result = ricemath.pauli.write_pauli_reversed(pauli)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| arguments | Pauli | none | pauli (Pauli struct) | Qubit numbers from 0; `n` from 1 to 16384 |

**Result:** Character row of reversed text.

**Errors:** `ricemath:pauli:invalid_input`: a field of the Pauli struct is wrong. Give values in the stated limits.

**Example:**

```matlab
p = ricemath.pauli.parse_pauli_reversed('-ZYX');
fprintf('%s\n', ricemath.pauli.write_pauli_reversed(p));
```

```text
-ZYX
```

**Method:** It calls `rm_pauli_write_pauli_reversed` with a buffer large enough for 16384 qubits.

## Errors

Use either `result = ricemath.pauli.words(65)` or `[result, err] = ricemath.pauli.words(65)`.
With one output, a core failure throws `ricemath:pauli:<kind_name>`. With two outputs, success gives
`err = []`; a core failure gives `result = []` and an error struct with `status`, `kind_name`,
`field`, `reason`, `message`, plus `expected`, `found`, `index`, `expected_value`, `found_value`
only when the C detail marks them present. `status` is the full encoded C code; see [C codes](https://github.com/ricemath/ricemath-pauli/blob/main/docs/c-api.md#codes).

Kind names are `invalid_input`, `size_mismatch`, `not_symplectic`, `parse`, `buffer_too_small`,
`null_pointer`, `panic`, and `unknown_error`. Validation in the wrapper or MEX still throws, even
with two outputs, using `ricemath:pauli:invalid_input` or `ricemath:pauli:size_mismatch`.
An invalid random return uses `ricemath:pauli:callback`; an exception thrown by the caller's
callback is rethrown with its original identifier and message in both output forms.

The name `ok` means success. Category 8 gives `unknown_error`. Unrecognised categories give `unknown`.
Parse errors concern text parsing; this binding has no text parser. The gateway supplies buffers and pointers.
A `buffer_too_small`, `null_pointer` or `panic` error in a valid call needs a library fix. Report it with the inputs and version.

## Number types

Pauli storage is a scalar struct with `n`, `x`, `z`, `phase`; tableau storage has `n`, `bits`,
`signs`. Word fields are full, real `uint64` vectors and results are columns. Exact nonnegative
double words up to 2^53 - 1 are also accepted; use `uint64` to retain all 64 bits. Construct a high
bit with `bitshift(uint64(1), 63)`, rather than converting an already rounded double.

Qubit q occupies bit `mod(q, 64)` of word `floor(q / 64)`, so MATLAB's vector element is
`floor(q / 64) + 1`. All qubit and gate indices remain **zero based**. The pairs (x,z) are
(0,0) I, (1,0) X, (1,1) Y, (0,1) Z; `phase` is k in i^k, 0 through 3. Unused padding bits are zero.
Each x/z vector has `ceil(n / 64)` words. Tableau rows are the images of X generators followed by
Z generators: each row has x words followed by z words, flattened in row order. There are
`4*n*ceil(n/64)` bit words and `ceil(2*n/64)` sign words, one sign bit per row.

Gates are a flat vector of `(kind, a, b)` triples in execution order; results are double columns.
Use `[kind; a; b]`, concatenate vertically, and use `[]` for an empty circuit. Gate kinds are
H 0, S 1, S adjoint 2, X 3, Y 4, Z 5, CX 6, CZ 7 and SWAP 8.
For single-qubit gates, set the unused b index to zero.
The callback `rng` returns one unsigned random word per call, preferably a `uint64` scalar;
sampling requires independent uniform words. It must not be a floating-point random fraction.

Counts, indices, phases, gate triples and status codes are double integers.
Size functions preserve any input array shape, including empty arrays.
Other qubit-count arguments are scalars.
Numeric single inputs for counts, codes and gate vectors are converted to double.
There is no separate single-precision API. Word fields accept uint64 or exact double vectors; use uint64 for all 64 bits.
There are no physical units such as seconds or metres.
MATLAB and Octave use the same calls and result classes. The pkg commands work only in Octave.

## Accuracy

The calculations use bits and whole numbers. They have no rounding error.
Tests compare the exact results with dense numpy matrices, exact sympy values and an independent bit model.
The Octave binding also compares its results with the native library results.
The largest observed difference in these comparisons is zero. Each bit and each error field must match.
This is exact arithmetic for the stated operations, not a model of physical noise.
No MATLAB execution comparison has been made.

## Release notes

### Unreleased

- The guide lists core error kinds and the functions available in this binding.
- The C library used by the gateway builds as a static or shared library from this repository.

The MATLAB and Octave functions are supplied in the repository, in no package registry.
See the [full release notes](https://github.com/ricemath/ricemath-pauli/blob/main/CHANGELOG.md).

## Help

Report a problem on the [issues page](https://github.com/ricemath/ricemath-pauli/issues).
Include the library version, your MATLAB or Octave version, your platform and a short program.

## Technical notes

Python 3 supplies the package function list through `tools/matlab/gen_mex.py --list`.
Run `tools/gate.sh`. It checks `python3 -I tools/matlab/gen_mex.py --check`, then `mh_style matlab/`,
`mh_lint matlab/` and `mh_metric --ci matlab/` when installed. Generated files are excluded by their
own miss_hit configuration. An exception must use `% mh:ignore_style -- <reason>` or
`%| pragma Justify(mh_metric, "<metric>", "<reason>");` with a specific reason.
The gateway C lint uses GCC warnings and its analyzer, clang-tidy and cppcheck when available.
The gate builds the MEX and native fixture-result stream, then invokes:

```sh
RICEMATH_PAULI_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"
```

`matlab/tests/run_tests.m` runs every `test_*.m` file, including `%!test` blocks for shapes, errors,
callbacks, documentation and package installation. The replay compares exact bits, codes and detail
fields with the native fixture results; excluded exports and WASM index-limit rows are explicit.
`test_docs.m` compares source and output line by line and checks the complete `--list` API.
`test_pkg.m` builds and installs into a temporary prefix and package list, removes repository paths,
loads the installed package and calls it in a separate Octave process. `onCleanup` uninstalls
and removes temporary files; the parent process retains its package settings.

The Octave package builder copies the helpers, generated namespace, MEX, DESCRIPTION, generated INDEX and both licence files into temporary staging under the output directory. It removes staging when done. It never writes into the checkout.
The package test uses temporary prefixes and package lists, then uninstalls and removes them.
No MATLAB licence is available to the gate. MATLAB execution and checkcode remain owner steps (D54).
The generated list is the complete binding list; it does not expose every C export.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-pauli/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-pauli/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
