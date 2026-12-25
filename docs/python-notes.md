# pyrmathpauli: notes for Python users

These notes show where the package acts in a way that is special to Python.
The [Python document](python.md) lists the functions.

## Numbers are integers

All sizes, qubit indices and words are `int` values. A word is an unsigned 64-bit integer.
The API takes no `float` value, and it has no `f32` forms.

## Integers outside 64 bits

A word or a size keeps only its low 64 bits. For example, the word `-1` has all 64 bits set.
Thus `words(-1)` returns a large number and raises no error.
Do not rely on a range check in Python: check your values before the call.

```python
import pyrmathpauli as rp

p = rp.PauliString(n=64, x=(-1,), z=(0,), phase=0)
assert rp.weight(p) == 64
```

## NaN and infinity

The results are exact and use no floating point.
A `float`, which includes NaN and infinity, raises an exception.
The exception is not a `PauliError`. In the ctypes layer, its class can be `ctypes.ArgumentError`.

## Sequences in and tuples out

The `x`, `z`, `bits` and `signs` inputs can be a tuple, a list or an `array.array("Q", ...)`.
A function returns words and gate lists as tuples.
A function does not change its arguments.

```python
import pyrmathpauli as rp

p = rp.PauliString(n=3, x=[1], z=[0], phase=0)
assert rp.weight(p) == 1
assert rp.support(p) == (0,)
```

## Values are frozen dataclasses

`PauliString` and `Tableau` are frozen dataclasses. You can compare them with `==`.
`Gate` and `Letter` are `IntEnum` classes. A gate is a tuple `(kind, a, b)`.

## Capacity arguments

Some arguments give the size of the output storage. Examples are `out`, `w`, `x`, `z`, `bits` and `signs`.
The meaning depends on the function. For `product`, `out` is the number of qubits of the result.

```python
import pyrmathpauli as rp

t = rp.parse_tableau("+Z,+X", rp.tableau_bits_len(1), rp.tableau_signs_len(1))
assert rp.write_tableau(t, 16) == "+Z,+X"
```

## Positional arguments and no defaults

Give all arguments by position. No public function has a default value.
Keyword arguments do not work in the ctypes layer.

## Exceptions

An error raises a subclass of `PauliError`. The table shows the Rust error and the C kind.
The low 8 bits of `status` are the C kind.

| Rust error | C kind | Python class | Also a |
|---|---|---|---|
| `InvalidInput` | 1 | `InvalidInputError` | `ValueError` |
| `SizeMismatch` | 2 | `SizeMismatchError` | `ValueError` |
| `NotSymplectic` | 3 | `NotSymplecticError` | `ArithmeticError` |
| `Parse` | 4 | `ParseError` | `ValueError` |
| `BufferTooSmall` | 5 | `BufferTooSmallError` | `ValueError` |
| none | 6 | `NullPointerError` | `ValueError` |
| none | 7 | `PanicError` | none |
| none | 8 | `UnknownError` | none |

A missing C library raises `LibraryNotFoundError`, which is an `OSError`.

```python
import pyrmathpauli as rp

try:
    rp.parse_pauli("+Q", 1, 1)
except rp.ParseError as error:
    assert error.kind == 4
    assert isinstance(error, ValueError)
else:
    raise AssertionError("no error")
```

## Random functions take your word source

`random_clifford`, `random_pauli` and `random_pauli_nonidentity` call your function for each random word.
The package keeps the low 64 bits of each value.
An exception from your function reaches your code unchanged.

## Threads and the GIL

You can call the functions from many threads. The values are immutable, and the C library keeps no state.
The ctypes layer releases the GIL during each C call.
The compiled pyo3 functions that read word data release the GIL while the Rust code calculates.

## The backend: pyo3 or ctypes

The package uses the compiled module `pyrmathpauli._native_pyo3` when it can import it.
Otherwise it uses the ctypes layer. A function that the compiled module does not have stays in ctypes.
Both layers need the C library. `pyrmathpauli.BACKEND` shows the layer.

```python
import pyrmathpauli as rp

assert rp.BACKEND in ("pyo3", "ctypes")
```

## Differences from the Rust API

- A gate function such as `apply_h` returns a new `Tableau`. It does not change the input.
- The package makes the output storage. You give its size, not a buffer.
- `write_pauli` and the other write functions return a `str`.
- `support` returns a tuple of qubit indices.
- `pauli_to_z_circuit` returns a pair: the gates and the target qubit.
- `phase` is an `int` from 0 to 3: the exponent `k` of `i^k`.

Some Rust functions have no Python function.
These are `apply_cy`, `apply_iswap`, `apply_iswap_dag`, `apply_sqrt_xx`, `apply_sqrt_xx_dag`,
`apply_sqrt_yy`, `apply_sqrt_yy_dag`, `apply_sqrt_zz`, `apply_sqrt_zz_dag` and `pauli_to_z_bound`.
The helpers `identity`, `letter`, `set_letter`, `tableau_identity` and `tableau_row` also have none.

## Version

`pyrmathpauli.__version__` is the version string of the C library.

## Source package and free-threaded Python

The source package holds the Rust sources and no built C library. The module `_native_pyo3` links the C library as a Rust library and keeps every export (`python/pyo3/src/keep.rs`, made by `tools/gen_keep.py`), so the ctypes layer loads the module file when it finds no other C library.
The workflow job `sdist` builds the package and `tools/python/sdist_install_check.sh` installs it in a new virtual environment and runs the replay test.
Free-threaded Python (3.14t) cannot use abi3 wheels, so the job `freethreaded` builds the module with `--no-default-features --features free-threaded`, which declares it with `gil_used = false`; the artifacts of both jobs start with `extra-` and the job `publish` does not take them.
