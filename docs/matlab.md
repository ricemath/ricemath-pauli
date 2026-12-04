# MATLAB and Octave functions

## Status

`ricemath.pauli` is not published, including on MATLAB File Exchange. The functions call the
[C library](c-api.md) through one MEX gateway. The Octave package contains that prebuilt gateway
and must be rebuilt for a different platform or incompatible Octave ABI. No MATLAB licence is
available to the gate; MATLAB execution and `checkcode` remain owner steps (D54).

## Build with Octave

Use Octave 8 or later, its development tools (`mkoctfile`), Rust and Python 3. From the repository
root, the gate builds the static C library and gateway with these commands (two cargo jobs):

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-pauli-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_pauli_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_pauli_mex.mex
```

In Octave, also from the repository root:

```matlab
addpath(fullfile(pwd, 'matlab/src'), fullfile(pwd, 'matlab/generated'), ...
        fullfile(pwd, 'target/matlab'));
ricemath.pauli.words(65)
```

To build a local binary package, add the builder and select an output directory **outside** the
repository. Python 3 supplies the function list through `tools/matlab/gen_mex.py --list`.
The builder copies the helpers, generated namespace, supplied MEX, DESCRIPTION, generated INDEX
and both licence files into a temporary staging directory under the output directory. It removes
staging when done and leaves `ricemath-pauli-<version>.tar.gz`. It never writes into the checkout.

```matlab
addpath(fullfile(pwd, 'matlab/pkg'));
archive = build_pkg(tempname(), fullfile(pwd, 'target/matlab/ricemath_pauli_mex.mex'));
pkg('install', '-local', archive);
pkg('load', 'ricemath-pauli');
ricemath.pauli.words(65)
```

For later Octave sessions, `pkg load ricemath-pauli` supplies the installed functions without
repository paths. `pkg uninstall -local ricemath-pauli` removes the local installation.
The package test uses temporary prefixes and package lists, then uninstalls and removes them.

## Build with MATLAB

Build the static C library as above. With a configured C compiler, the corresponding Linux MATLAB
command is:

```matlab
mex('-R2018a', '-Icapi/include', '-Imatlab/src', '-Imatlab/generated', ...
    'matlab/src/mex_core.c', 'target/release/libricemath_pauli_capi.a', ...
    '-ldl', '-lpthread', '-lm', '-outdir', 'target/matlab', '-output', 'ricemath_pauli_mex');
addpath(fullfile(pwd, 'matlab/src'), fullfile(pwd, 'matlab/generated'), ...
        fullfile(pwd, 'target/matlab'));
```

Library suffixes and system link flags vary by platform. The gate does not run this command or
claim MATLAB compatibility testing. The owner runs MATLAB `checkcode` on the helpers, example,
and generated wrappers, and checks the example there (D54). `build_pkg` targets Octave only.

## API

The table is the complete generated binding list, rather than all exports of the C library.
Each call returns a value in `result`; inputs are copied and remain unchanged. Storage capacities,
C output pointers and error-detail pointers are managed by the gateway.

| C export | MATLAB call | Arguments | Result / fields |
|---|---|---|---|
| `rm_pauli_words` | `ricemath.pauli.words(n)` | Bit counts | Double word counts, same shape |
| `rm_pauli_tableau_bits_len` | `ricemath.pauli.tableau_bits_len(n)` | Qubit counts | Double bit-storage word counts, same shape |
| `rm_pauli_tableau_signs_len` | `ricemath.pauli.tableau_signs_len(n)` | Qubit counts | Double sign-storage word counts, same shape |
| `rm_pauli_synthesis_bound` | `ricemath.pauli.synthesis_bound(n)` | Qubit counts | Double gate capacities, same shape |
| `rm_pauli_pauli_to_z_bound` | `ricemath.pauli.pauli_to_z_bound(n)` | Qubit counts | Double gate capacities, same shape |
| `rm_pauli_is_symplectic` | `ricemath.pauli.is_symplectic(n, bits)` | Scalar qubits; word vector | Double 0 or 1 |
| `rm_pauli_apply_circuit` | `ricemath.pauli.apply_circuit(tableau, gates)` | Tableau; flat gate vector | Tableau: `n`, `bits`, `signs` |
| `rm_pauli_conjugate_inverse` | `ricemath.pauli.conjugate_inverse(tableau, pauli)` | Tableau of C; Pauli P | Pauli for C adjoint P C: `n`, `x`, `z`, `phase` |
| `rm_pauli_synthesize` | `ricemath.pauli.synthesize(tableau)` | Tableau | Double column of gate triples |
| `rm_pauli_invert_circuit` | `ricemath.pauli.invert_circuit(n, gates)` | Scalar qubits; flat gate vector | Double column of inverse gate triples |
| `rm_pauli_cancel_inverse_pairs` | `ricemath.pauli.cancel_inverse_pairs(n, gates)` | Scalar qubits; flat gate vector | Double column of remaining gate triples |
| `rm_pauli_propagate_pauli` | `ricemath.pauli.propagate_pauli(gates, pauli)` | Flat gate vector; Pauli | Pauli: `n`, `x`, `z`, `phase` |
| `rm_pauli_propagate_pauli_back` | `ricemath.pauli.propagate_pauli_back(gates, pauli)` | Flat gate vector; Pauli | Pauli propagated through the inverse circuit |
| `rm_pauli_pauli_to_z_circuit` | `ricemath.pauli.pauli_to_z_circuit(pauli)` | Pauli | Struct: `gates` (double column), `target` (zero-based qubit) |
| `rm_pauli_random_clifford` | `ricemath.pauli.random_clifford(n, rng)` | Scalar qubits; zero-argument callback | Tableau: `n`, `bits`, `signs` |
| `rm_pauli_random_pauli` | `ricemath.pauli.random_pauli(n, rng)` | Scalar qubits; zero-argument callback | Pauli: `n`, `x`, `z`, `phase` |
| `rm_pauli_random_pauli_nonidentity` | `ricemath.pauli.random_pauli_nonidentity(n, rng)` | Scalar qubits; zero-argument callback | Nonidentity Pauli: `n`, `x`, `z`, `phase` |
| `rm_pauli_error_kind` | `ricemath.pauli.error_kind(code)` | Signed 32-bit C status codes | Double kind codes, same shape |
| `rm_pauli_error_kind_name` | `ricemath.pauli.error_kind_name(code)` | Signed 32-bit C status codes | Character vector for a scalar; cell array of text otherwise, same shape |
| `rm_pauli_version` | `ricemath.pauli.version()` | None | Character vector |

Counts, indices, phases, gate triples and status codes use `double`. They must be finite, real,
full integers in range. Size functions accept arrays and preserve shape, including empty arrays;
other qubit-count arguments are scalars in 1 through 16384. `words` also accepts zero and larger
bit counts within the supported integer range. Size inputs are limited to the smaller of the
platform `size_t` range and 2^53 - 1.

Use either `result = ricemath.pauli.words(65)` or `[result, err] = ricemath.pauli.words(65)`.
With one output, a core failure throws `ricemath:pauli:<kind_name>`. With two outputs, success gives
`err = []`; a core failure gives `result = []` and an error struct with `status`, `kind_name`,
`field`, `reason`, `message`, plus `expected`, `found`, `index`, `expected_value`, `found_value`
only when the C detail marks them present. `status` is the full encoded C code; see [C codes](c-api.md#codes).

Kind names are `invalid_input`, `size_mismatch`, `not_symplectic`, `parse`, `buffer_too_small`,
`null_pointer`, `panic`, and `unknown_error`. Validation in the wrapper or MEX still throws, even
with two outputs, using `ricemath:pauli:invalid_input` or `ricemath:pauli:size_mismatch`.
An invalid random return uses `ricemath:pauli:callback`; an exception thrown by the caller's
callback is rethrown with its original identifier and message in both output forms.

## Bits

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
H 0, S 1, S adjoint 2, X 3, Y 4, Z 5, CX 6, CZ 7, SWAP 8, square-root X 9, its adjoint 10,
square-root Y 11, its adjoint 12, CY 13, iSWAP 14, its adjoint 15, square-root XX 16,
its adjoint 17, square-root YY 18, its adjoint 19, square-root ZZ 20, its adjoint 21.
The callback `rng` returns one unsigned random word per call, preferably a `uint64` scalar;
sampling requires independent uniform words. It must not be a floating-point random fraction.

## Lint and tests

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
loads the installed package, calls it, and uses `onCleanup` to restore settings and remove files.

## Example

Run `matlab/examples/example.m` after adding the source, generated and MEX directories to the path.
The test keeps this script block and its output equal to the executable example.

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
