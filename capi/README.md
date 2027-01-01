# C library

The C99 interface is declared in `include/ricemath_pauli.h`. See
[the C API page](../docs/c-api.md) for building, storage, errors and examples.
The library uses caller storage and performs exact integer and bit operations.

## Number types

The shared index, [`docs/number-forms.tsv`](../docs/number-forms.tsv), marks
every function with `no real number` and `-` for every numeric form.
Consequently all indexed functions have no `_f32`, `_ratio` or `_i64` form;
there is no `rm_ratio` type. This also covers lists, structures and arrays.
There is no floating-point or ratio example to call in this library.

Counts use `size_t`, bit words use `uint64_t`, and phases use `uint32_t`.
For example, `rm_pauli_words(65, &out, NULL)` returns status 0 and `out = 2`.
The bit word `UINT64_C(9007199254740993)` (`2^53 + 1`) stays exact.
A zero denominator and a result outside the range of `float` do not apply:
no function takes a ratio or a real number.

C silently converts an `int64_t` to `double`, which can lose bits above
`2^53`. Existing calls keep integers as integers. If real-number functions
are added, an `_i64` form is needed to preserve such inputs or return an
error; an `int32_t` fits that input without loss. The header generator reads
the shared index and fails if a listed form is missing.
