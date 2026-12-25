# Python package

## Install

```sh
pip install pyrmathpauli
```

```python
import pyrmathpauli
```

The package needs CPython 3.11 or later. A wheel has no runtime dependency.
Wheels are built for Linux (x86_64, aarch64), macOS 11.0 or later (x86_64, arm64) and Windows (x86_64).

### Build from source

You need cargo and maturin. Run these commands in the root of the repository.

1. Build the C library.
2. Copy the C library into the package.
3. Build the wheel with maturin.

```sh
cargo build --release --locked -p ricemath-pauli-capi
mkdir -p python/pyrmathpauli/_lib && cp target/release/libricemath_pauli_capi.so python/pyrmathpauli/_lib/
(cd python && maturin build --release --locked --out ../target/wheels)
```

These commands are for Linux.
On macOS, the library file is `libricemath_pauli_capi.dylib`.
On Windows, it is `ricemath_pauli_capi.dll`.

## Status

The package `python/pyrmathpauli/` calls the C library of [docs/c-api.md](c-api.md). Its PyPI name is `pyrmathpauli`.
A wheel is an abi3 wheel (`cp311-abi3-<platform>`, CPython 3.11 or later) built by maturin. It holds the
compiled pyo3 module `pyrmathpauli._native_pyo3` (crate `python/pyo3`), the ctypes layer, and the C library in
`pyrmathpauli/_lib/`. The installed wheel uses the compiled module: `import pyrmathpauli` imports
`pyrmathpauli._native_pyo3` when it is present, and `pyrmathpauli.BACKEND` is then `"pyo3"`. A public function that the
pyo3 module does not have yet keeps its ctypes function. When the module cannot be imported (a source checkout
on `PYTHONPATH=python`), the package uses the ctypes layer and `pyrmathpauli.BACKEND` is `"ctypes"`. The public
names, parameters, defaults and error classes are the same for the two layers: an error of the pyo3 module is
raised as the class of `pyrmathpauli/_errors.py`, with the same attributes.
`.github/workflows/wheels.yml` builds the wheels with maturin-action.

## Why ctypes, and why pyo3

The ctypes layer uses only the Python standard library. `ctypes` loads the C library and calls its functions on
storage that the package makes for each call, so there is no compiler step in Python and no extra dependency.
The words of every result are the words of the Rust result.

Call overhead: a ctypes call makes ctypes storage for each argument and result and converts it, so a short
call (for example `weight` or `commutes` on a few words) spends most of its time in Python. The pyo3 module
converts the arguments in Rust and calls the Rust crate directly, so a short call has less overhead. For a long
input (many qubits or a large tableau) the work in Rust is the larger part of the time. To measure the two layers
on a machine, run `python/bench/call_overhead.py` with the Python of an installed wheel. The results are the same words for both layers (fixture replay of `python/tests/test_replay.py`).

## Setup

1. Build the C library: `cargo build --release -p ricemath-pauli-capi`. This makes
   `target/release/libricemath_pauli_capi.so` (`.dylib` or `.dll` on other systems).
2. Put the package on the path: `PYTHONPATH=python` (not necessary for an installed wheel).
3. To use another library file, set `RICEMATH_PAULI_LIB` to its path. Without the variable, the package loads
   `_lib/` next to `_native.py` (installed wheel), then the release build in `target/release/`. If no library is
   found, `import pyrmathpauli` raises `LibraryNotFoundError`, and the message names the three places.

## API

A function takes `PauliString` and `Tableau` values and returns new ones; it never changes its arguments.
A capacity argument (`out`, `bits`, `signs`, `w`, `work`, `gates`) is the size of the C storage that the package
makes for the call. A text function (`parse_*`) takes a `str`; a write function returns a `str`.

| Function | C function | Result |
| --- | --- | --- |
| `words` | `rm_pauli_words` | `int` |
| `tableau_bits_len` | `rm_pauli_tableau_bits_len` | `int` |
| `tableau_signs_len` | `rm_pauli_tableau_signs_len` | `int` |
| `weight` | `rm_pauli_weight` | `int` |
| `support` | `rm_pauli_support` | `tuple[int, ...]` |
| `product` | `rm_pauli_product` | `PauliString` |
| `symplectic_inner_product` | `rm_pauli_symplectic_inner_product` | `int` |
| `commutes` | `rm_pauli_commutes` | `bool` |
| `apply_h` | `rm_pauli_apply_h` | `Tableau` |
| `apply_s` | `rm_pauli_apply_s` | `Tableau` |
| `apply_s_dag` | `rm_pauli_apply_s_dag` | `Tableau` |
| `apply_x` | `rm_pauli_apply_x` | `Tableau` |
| `apply_y` | `rm_pauli_apply_y` | `Tableau` |
| `apply_z` | `rm_pauli_apply_z` | `Tableau` |
| `apply_sqrt_x` | `rm_pauli_apply_sqrt_x` | `Tableau` |
| `apply_sqrt_x_dag` | `rm_pauli_apply_sqrt_x_dag` | `Tableau` |
| `apply_sqrt_y` | `rm_pauli_apply_sqrt_y` | `Tableau` |
| `apply_sqrt_y_dag` | `rm_pauli_apply_sqrt_y_dag` | `Tableau` |
| `is_symplectic` | `rm_pauli_is_symplectic` | `bool` |
| `conjugate` | `rm_pauli_conjugate` | `PauliString` |
| `conjugate_inverse` | `rm_pauli_conjugate_inverse` | `PauliString` |
| `compose` | `rm_pauli_compose` | `Tableau` |
| `inverse` | `rm_pauli_inverse` | `Tableau` |
| `random_clifford` | `rm_pauli_random_clifford` | `Tableau` |
| `random_pauli` | `rm_pauli_random_pauli` | `PauliString` |
| `random_pauli_nonidentity` | `rm_pauli_random_pauli_nonidentity` | `PauliString` |
| `parse_tableau` | `rm_pauli_parse_tableau` | `Tableau` |
| `write_tableau` | `rm_pauli_write_tableau` | `str` |
| `parse_pauli_sparse` | `rm_pauli_parse_pauli_sparse` | `PauliString` |
| `write_pauli_sparse` | `rm_pauli_write_pauli_sparse` | `str` |
| `apply_cx` | `rm_pauli_apply_cx` | `Tableau` |
| `apply_cz` | `rm_pauli_apply_cz` | `Tableau` |
| `apply_swap` | `rm_pauli_apply_swap` | `Tableau` |
| `apply_gate` | `rm_pauli_apply_gate` | `Tableau` |
| `apply_circuit` | `rm_pauli_apply_circuit` | `Tableau` |
| `synthesis_bound` | `rm_pauli_synthesis_bound` | `int` |
| `synthesize` | `rm_pauli_synthesize` | tuple of gates |
| `parse_pauli` | `rm_pauli_parse_pauli` | `PauliString` |
| `write_pauli` | `rm_pauli_write_pauli` | `str` |
| `parse_pauli_reversed` | `rm_pauli_parse_pauli_reversed` | `PauliString` |
| `write_pauli_reversed` | `rm_pauli_write_pauli_reversed` | `str` |
| `invert_circuit` | `rm_pauli_invert_circuit` | `tuple` of `(kind, a, b)` |
| `cancel_inverse_pairs` | `rm_pauli_cancel_inverse_pairs` | `tuple` of `(kind, a, b)` |
| `propagate_pauli` | `rm_pauli_propagate_pauli` | `PauliString` |
| `propagate_pauli_back` | `rm_pauli_propagate_pauli_back` | `PauliString` |
| `pauli_to_z_circuit` | `rm_pauli_pauli_to_z_circuit` | gates and target qubit |
| `Measurement` | none (a named tuple `outcome`, `random`) | `Measurement` |
| `state_work_len` | `rm_pauli_state_work_len` | `int` |
| `canonical_rows_len` | `rm_pauli_canonical_rows_len` | `int` |
| `zero_state` | `rm_pauli_zero_state` | `Tableau` |
| `state_apply_gate` | `rm_pauli_state_apply_gate` | `Tableau` |
| `state_apply_circuit` | `rm_pauli_state_apply_circuit` | `Tableau` |
| `measure_z` | `rm_pauli_measure_z` | `Tableau` and `Measurement` |
| `measure_pauli` | `rm_pauli_measure_pauli` | `Tableau` and `Measurement` |
| `expectation` | `rm_pauli_expectation` | `int` (1, -1 or 0) |
| `reset_z` | `rm_pauli_reset_z` | `Tableau` and `Measurement` |
| `stabilizer_canonical_form` | `rm_pauli_stabilizer_canonical_form` | rows and signs, tuples of words |
| `states_equal` | `rm_pauli_states_equal` | `bool` |

The state functions (`zero_state` to `states_equal`) are in the ctypes backend only. The pyo3 module does not
have them yet: it has no Rust wrapper for the module `state`. A state is a `Tableau` that holds `n` destabilizer
rows and `n` stabilizer rows. Outcome `True` is the eigenvalue -1. `random_bit` is the outcome when the result is
random. The tests replay `tests/data/state_measure.tsv` (exact, no tolerance) in `python/tests/test_state.py`.

Result types (frozen dataclasses of Python integers; a word is an unsigned 64-bit integer):

- `PauliString`: `n`, `x`, `z` (tuples of words), `phase` (the exponent `k` of `i^k`, 0 to 3).
- `Tableau`: `n`, `bits`, `signs` (tuples of words).
- `Gate` and `Letter`: `IntEnum` values for the gate kinds and the letters. A gate is a tuple `(kind, a, b)`.
- `__version__`: the version string of the C library.

Errors: a nonzero C code raises a subclass of `PauliError`. The classes are `InvalidInputError`,
`SizeMismatchError`, `NotSymplecticError`, `ParseError`, `BufferTooSmallError`, `NullPointerError`,
`PanicError` and `UnknownError` (kinds 1 to 8), and `LibraryNotFoundError` (an `OSError`) for a missing library.
Fields of `PauliError`: `status` (the C code), `kind`, `kind_name`, `name` (the core name of the field),
`reason`, `position` (the argument, 0 for the first, or `None`), and `expected`, `found`, `index`,
`expected_value`, `found_value` (each `None` unless the C detail sets it). An exception in a random callback is
raised again unchanged.

All 30 Rust root functions have Python wrappers. The extension gaps are
`apply_cy`, `apply_iswap`, `apply_iswap_dag`, `apply_sqrt_xx`,
`apply_sqrt_xx_dag`, `apply_sqrt_yy`, `apply_sqrt_yy_dag`, `apply_sqrt_zz`,
`apply_sqrt_zz_dag` and `pauli_to_z_bound`.
The C storage helpers `identity`, `letter`, `set_letter`, `tableau_identity` and
`tableau_row` also have no Python wrapper. Construct immutable dataclasses directly
when caller-created values are needed. C error-kind utilities have no public Python
wrapper; exceptions expose their decoded information. `version()` wraps the C version
function. These omissions are distinct from the implemented root operations in the table.

## Threads

Calls on separate objects from different threads are safe. The C library has no state, each call makes its own
detail struct, and `ctypes` releases the interpreter lock during a call. The values are immutable, so one value
may be read by many threads. `python/tests/test_threads.py` runs every fixture row 4 times in 8 threads and
compares each result with the serial result.

## Equal bits

Every result has the same words, status code and detail fields as the Rust core. `python/tests/test_replay.py`
replays every row of the fixture results and compares the bits. No floating point is used for results.

## Example

The example is `python/examples/example.py`. It prints the lines of the C example in the same formats, and
`python/tests/test_example.py` compares its output with the block below and the block below with the C block.

<!-- expected output of python/examples/example.py -->

```text
lengths 8 1
tableau
+ZI,+IX,+XX,+ZZ
conjugate 0 +ZX
product 0 -iYX
commutes 1
gates 4
0 1 0
6 1 0
0 1 0
0 0 0
code 513 kind 1 position 2 name invalid_input field q
```

## Core error mapping

| Rust variant | C kind | Python exception |
|---|---|---|
| `InvalidInput` | 1 (`invalid_input`) | `InvalidInputError` |
| `SizeMismatch` | 2 (`size_mismatch`) | `SizeMismatchError` |
| `NotSymplectic` | 3 (`not_symplectic`) | `NotSymplecticError` |
| `Parse` | 4 (`parse`) | `ParseError` |
| `BufferTooSmall` | 5 (`buffer_too_small`) | `BufferTooSmallError` |
