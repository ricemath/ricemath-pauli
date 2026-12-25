# ricemath-pauli for Fortran

**Languages:** [Rust](https://github.com/ricemath/ricemath-pauli/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-pauli/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-pauli/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-pauli/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-pauli/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-pauli/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-pauli/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-pauli/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-pauli/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-pauli/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-pauli/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-pauli/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-pauli/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-pauli/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-pauli/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-pauli/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-pauli/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-pauli/blob/main/docs/pages/under-construction.md#vb)

## What the library does

This library helps you work with Pauli strings and Clifford operations, the building blocks of quantum error correction.
It gives exact answers with whole numbers and bits, so there are no rounding errors.
You use it from Fortran 2008 through the module `ricemath_pauli`. Each function has the C name, for example `rm_pauli_conjugate_inverse`.

A Pauli string is a record `rm_pauli_string` with the number of qubits `n`, two pointers `x` and `z` to arrays of `integer(c_int64_t)`, and a `phase`.
A tableau is a record `rm_pauli_tableau`. You own the arrays: ask `rm_pauli_words`, `rm_pauli_tableau_bits_len` and `rm_pauli_tableau_signs_len` how long they must be.
Qubits are counted from 0. Each function returns a status code: 0 is success.

## How to install

You need gfortran, the Fortran package manager `fpm`, and Rust with Cargo. Run these commands in a shell:

```sh
git clone https://github.com/ricemath/ricemath-pauli
cd ricemath-pauli
cargo build --release -p ricemath-pauli-capi
cd fortran
LIBRARY_PATH=../target/release LD_LIBRARY_PATH=../target/release fpm test --profile release
```

The folder `fortran/` is an fpm package. Link your program with `-lricemath_pauli_capi`.

## Example

```fortran
! Example: pull the Pauli string +Y back through the tableau of the Hadamard gate with conjugate_inverse.
program example
  use, intrinsic :: iso_c_binding
  use ricemath_pauli
  implicit none
  type(rm_pauli_tableau) :: t
  type(rm_pauli_string) :: p, o
  integer(c_int64_t), target :: bits(4), signs(1), x(1), z(1), ox(1), oz(1), work(2)
  character(kind=c_char) :: src(5), buf(32)
  character(len=5) :: txt = '+Z,+X'
  character(len=1) :: ptxt = 'Y'
  integer(c_size_t) :: bl, sl, w, l
  integer :: i
  character(kind=c_char) :: ps(2)
  bits = 0; signs = 0; x = 0; z = 0; ox = 0; oz = 0; work = 0
  do i = 1, 5
    src(i) = txt(i:i)
  end do
  if (rm_pauli_tableau_bits_len(1_c_size_t, bl) /= 0) stop 1
  if (rm_pauli_tableau_signs_len(1_c_size_t, sl) /= 0) stop 1
  t%bits = c_loc(bits); t%signs = c_loc(signs)
  if (rm_pauli_parse_tableau(src, 5_c_size_t, t, bl, sl) /= 0) stop 1
  if (rm_pauli_words(1_c_size_t, w) /= 0) stop 1
  p%x = c_loc(x); p%z = c_loc(z)
  ps = ['+', ptxt]
  if (rm_pauli_parse_pauli(ps, 2_c_size_t, p, w) /= 0) stop 1
  o%n = p%n; o%x = c_loc(ox); o%z = c_loc(oz)
  if (rm_pauli_conjugate_inverse(t, p, o, work, 2_c_size_t) /= 0) stop 1
  if (rm_pauli_write_pauli(o, buf, 32_c_size_t, l) /= 0) stop 1
  print '(A,32A)', 'conjugate_inverse(H, +Y) = ', (buf(i), i = 1, int(l))
end program example
```

Output:

```text
conjugate_inverse(H, +Y) = -Y
```

## How to read an error

A function that the library rejects returns a status that is not 0 and writes no result. Your program goes on. Pass an `rm_pauli_error_detail` record as the last argument to learn more. `rm_pauli_error_kind(status)` gives the kind: 1 invalid_input, 2 size_mismatch, 3 not_symplectic, 4 parse, 5 buffer_too_small, 6 null_pointer, 7 panic, 8 unknown_error.

```fortran
program err
  use, intrinsic :: iso_c_binding
  use ricemath_pauli
  implicit none
  type(rm_pauli_string) :: p
  type(rm_pauli_error_detail) :: det
  integer(c_int64_t), target :: x(1), z(1)
  character(kind=c_char) :: ps(2)
  integer(c_int32_t) :: rc
  x = 0; z = 0
  p%x = c_loc(x); p%z = c_loc(z)
  ps = ['+', 'Q']
  rc = rm_pauli_parse_pauli(ps, 2_c_size_t, p, 1_c_size_t, det)
  print '(A,I0)', 'status is not 0: kind = ', rm_pauli_error_kind(rc)
end program err
```

Output:

```text
status is not 0: kind = 4
```

## Types

Sizes use `integer(c_size_t)`. Gate and qubit numbers are `integer(c_size_t)` from 0. A random function takes a callback with the C interface; it must not stop the program.

## Functions

### words

**In plain words:** Tells you how many 64-bit blocks you need to hold one bit for each of `n` qubits. Use it before you make storage for a Pauli string.
**Call:** `rc = rm_pauli_words(n, out, detail)`. **Inputs:** `n`, `out`; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `size_t n, size_t *out`.

### tableau_bits_len

**In plain words:** Tells you how long the `bits` storage of a tableau must be. Use it before you make a tableau.
**Call:** `rc = rm_pauli_tableau_bits_len(n, out, detail)`. **Inputs:** `n`, `out`; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `size_t n, size_t *out`.

### tableau_signs_len

**In plain words:** Tells you how long the `signs` storage of a tableau must be. There is one sign for each of the `2n` rows.
**Call:** `rc = rm_pauli_tableau_signs_len(n, out, detail)`. **Inputs:** `n`, `out`; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `size_t n, size_t *out`.

### synthesis_bound

**In plain words:** Tells you how many gates you must make room for before you ask for a circuit. It is an upper limit.
**Call:** `rc = rm_pauli_synthesis_bound(n, out, detail)`. **Inputs:** `n`, `out`; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `size_t n, size_t *out`.

### identity

**In plain words:** Calls the C function `rm_pauli_identity`. See the [C page](https://github.com/ricemath/ricemath-pauli/blob/main/docs/c-api.md).
**Call:** `rc = rm_pauli_identity(out, detail)`. **Inputs:** `out`; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `rm_pauli_string *out`.

### letter

**In plain words:** Gives the letter of one qubit.
**Call:** `rc = rm_pauli_letter(p, q, out, detail)`. **Inputs:** `p`, `q`, `out`; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `const rm_pauli_string *p, size_t q, int32_t *out`.

### set_letter

**In plain words:** Changes the letter of one qubit.
**Call:** `rc = rm_pauli_set_letter(p, q, letter, detail)`. **Inputs:** `p`, `q`, `letter`; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `rm_pauli_string *p, size_t q, int32_t letter`.

### weight

**In plain words:** Tells you how many qubits a Pauli string changes. Use it to measure how large an error is.
**Call:** `rc = rm_pauli_weight(p, out, detail)`. **Inputs:** `p`, `out`; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `const rm_pauli_string *p, size_t *out`.

### support

**In plain words:** Gives you the list of qubits that a Pauli string changes. Use it to find where an error sits.
**Call:** `rc = rm_pauli_support(p, out, out_len, count, detail)`. **Inputs:** `p`, `out`, `out_len`, `count`; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `const rm_pauli_string *p, size_t *out, size_t out_len, size_t *count`.

### product

**In plain words:** Multiplies two Pauli strings and gives the exact phase of the result. Use it when you join two errors or two checks.
**Call:** `rc = rm_pauli_product(a, b, out, detail)`. **Inputs:** `a`, `b`, `out`; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `const rm_pauli_string *a, const rm_pauli_string *b, rm_pauli_string *out`.

### symplectic_inner_product

**In plain words:** Gives 0 when two Pauli strings commute and 1 when they anticommute. Use it when you want a number, for example to fill a matrix.
**Call:** `rc = rm_pauli_symplectic_inner_product(a, b, out, detail)`. **Inputs:** `a`, `b`, `out`; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `const rm_pauli_string *a, const rm_pauli_string *b, uint8_t *out`.

### commutes

**In plain words:** Tells you if two Pauli strings can swap places without a sign change. Use it to test if two checks can be measured together.
**Call:** `rc = rm_pauli_commutes(a, b, out, detail)`. **Inputs:** `a`, `b`, `out`; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `const rm_pauli_string *a, const rm_pauli_string *b, int32_t *out`.

### apply_h

**In plain words:** Adds the Hadamard gate to a tableau. The Hadamard gate swaps the roles of `X` and `Z` on one qubit.
**Call:** `rc = rm_pauli_apply_h(t, q, detail)`. **Inputs:** `t`, `q`; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `rm_pauli_tableau *t, size_t q`.

### apply_s

**In plain words:** Adds the phase gate S to a tableau. It turns `X` into `Y` on one qubit.
**Call:** `rc = rm_pauli_apply_s(t, q, detail)`. **Inputs:** `t`, `q`; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `rm_pauli_tableau *t, size_t q`.

### apply_s_dag

**In plain words:** Adds the gate that undoes S. Use it to take back an S gate.
**Call:** `rc = rm_pauli_apply_s_dag(t, q, detail)`. **Inputs:** `t`, `q`; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `rm_pauli_tableau *t, size_t q`.

### apply_x

**In plain words:** Adds the Pauli `X` gate, the bit flip, to a tableau.
**Call:** `rc = rm_pauli_apply_x(t, q, detail)`. **Inputs:** `t`, `q`; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `rm_pauli_tableau *t, size_t q`.

### apply_y

**In plain words:** Adds the Pauli `Y` gate to a tableau.
**Call:** `rc = rm_pauli_apply_y(t, q, detail)`. **Inputs:** `t`, `q`; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `rm_pauli_tableau *t, size_t q`.

### apply_z

**In plain words:** Adds the Pauli `Z` gate, the phase flip, to a tableau.
**Call:** `rc = rm_pauli_apply_z(t, q, detail)`. **Inputs:** `t`, `q`; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `rm_pauli_tableau *t, size_t q`.

### apply_cx

**In plain words:** Adds the controlled-NOT gate. It flips the target qubit when the control qubit is set.
**Call:** `rc = rm_pauli_apply_cx(t, control, target, detail)`. **Inputs:** `t`, `control`, `target`; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `rm_pauli_tableau *t, size_t control, size_t target`.

### apply_cz

**In plain words:** Adds the controlled-Z gate. It flips the phase when both qubits are set. The order of the two qubits does not matter.
**Call:** `rc = rm_pauli_apply_cz(t, a, b, detail)`. **Inputs:** `t`, `a`, `b`; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `rm_pauli_tableau *t, size_t a, size_t b`.

### apply_swap

**In plain words:** Adds a swap of two qubits. Use it to move the contents of two qubits.
**Call:** `rc = rm_pauli_apply_swap(t, a, b, detail)`. **Inputs:** `t`, `a`, `b`; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `rm_pauli_tableau *t, size_t a, size_t b`.

### tableau_identity

**In plain words:** Makes the tableau that changes nothing.
**Call:** `rc = rm_pauli_tableau_identity(out, detail)`. **Inputs:** `out`; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `rm_pauli_tableau *out`.

### is_symplectic

**In plain words:** Tells you if the bits of a table can come from a real Clifford operation. Use it to check data that you read from a file or from a user.
**Call:** `rc = rm_pauli_is_symplectic(n, bits, bits_len, out, detail)`. **Inputs:** `n`, `bits`, `bits_len`, `out`; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `size_t n, const uint64_t *bits, size_t bits_len, int32_t *out`.

### tableau_row

**In plain words:** Gives one row of a tableau.
**Call:** `rc = rm_pauli_tableau_row(t, r, out, detail)`. **Inputs:** `t`, `r`, `out`; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `const rm_pauli_tableau *t, size_t r, rm_pauli_string *out`.

### apply_gate

**In plain words:** Adds one gate of any kind to a tableau. Use it when the gate comes from data.
**Call:** `rc = rm_pauli_apply_gate(t, gate, detail)`. **Inputs:** `t`, `gate`; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `rm_pauli_tableau *t, const rm_pauli_gate *gate`.

### apply_circuit

**In plain words:** Adds a whole list of gates to a tableau. It checks all gates first, so a bad list changes nothing.
**Call:** `rc = rm_pauli_apply_circuit(t, gates, gates_len, detail)`. **Inputs:** `t`, `gates`, `gates_len`; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `rm_pauli_tableau *t, const rm_pauli_gate *gates, size_t gates_len`.

### conjugate

**In plain words:** Tells you what a Clifford operation does to a Pauli string. Use it to follow an error through a circuit.
**Call:** `rc = rm_pauli_conjugate(t, p, out, detail)`. **Inputs:** `t`, `p`, `out`; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `const rm_pauli_tableau *t, const rm_pauli_string *p, rm_pauli_string *out`.

### compose

**In plain words:** Joins two Clifford operations into one. The first runs before the second. Use it to merge two circuits into one tableau.
**Call:** `rc = rm_pauli_compose(first, second, out, detail)`. **Inputs:** `first`, `second`, `out`; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `const rm_pauli_tableau *first, const rm_pauli_tableau *second, rm_pauli_tableau *out`.

### inverse

**In plain words:** Gives the operation that undoes a Clifford operation. Use it to run a circuit backward.
**Call:** `rc = rm_pauli_inverse(t, out, detail)`. **Inputs:** `t`, `out`; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `const rm_pauli_tableau *t, rm_pauli_tableau *out`.

### random_clifford

**In plain words:** Makes a random Clifford operation, where each possible operation is equally likely. Use it to test a program with random circuits.
**Call:** `rc = rm_pauli_random_clifford(out, rng, ctx, detail)`. **Inputs:** `out`, `rng`, `ctx`; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `rm_pauli_tableau *out, rm_pauli_rng rng, void *ctx`.

### synthesize

**In plain words:** Builds a circuit of gates for a Clifford operation that you have as a tableau. Use it to turn a table into steps that a machine can run.
**Call:** `rc = rm_pauli_synthesize(t, work, gates, gates_len, count, detail)`. **Inputs:** `t`, `work`, `gates`, `gates_len`, `count`; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `const rm_pauli_tableau *t, rm_pauli_tableau *work, rm_pauli_gate *gates, size_t gates_len, size_t *count`.

### parse_pauli

**In plain words:** Reads a Pauli string from text such as `-XZI`. Use it to take input from a file or a person.
**Call:** `rc = rm_pauli_parse_pauli(s, s_len, out, words_len, detail)`. **Inputs:** `s`, `s_len`, `out`, `words_len`; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `const char *s, size_t s_len, rm_pauli_string *out, size_t words_len`.

### write_pauli

**In plain words:** Writes a Pauli string as text, such as `+iXYZI`. Use it to show a result or to save it.
**Call:** `rc = rm_pauli_write_pauli(p, buf, buf_len, len, detail)`. **Inputs:** `p`, `buf`, `buf_len`, `len`; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `const rm_pauli_string *p, char *buf, size_t buf_len, size_t *len`.

### parse_tableau

**In plain words:** Reads a Clifford operation from text such as `+Z,+X`. Use it to load a saved operation.
**Call:** `rc = rm_pauli_parse_tableau(s, s_len, out, bits_len, signs_len, detail)`. **Inputs:** `s`, `s_len`, `out`, `bits_len`, `signs_len`; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `const char *s, size_t s_len, rm_pauli_tableau *out, size_t bits_len, size_t signs_len`.

### write_tableau

**In plain words:** Writes a tableau as text. Use it to save or to show a Clifford operation.
**Call:** `rc = rm_pauli_write_tableau(t, buf, buf_len, len, detail)`. **Inputs:** `t`, `buf`, `buf_len`, `len`; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `const rm_pauli_tableau *t, char *buf, size_t buf_len, size_t *len`.

### error_kind

**In plain words:** Gives the error category number from an encoded C status code.
**Call:** `rc = rm_pauli_error_kind(code, detail)`. **Inputs:** `code`; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `int32_t code`.

### error_kind_name

**In plain words:** Gives the error category as text from an encoded C status code.
**Call:** `rc = rm_pauli_error_kind_name(code, detail)`. **Inputs:** `code`; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `int32_t code`.

### version

**In plain words:** Gives the version of the C library that the gateway uses.
**Call:** `rc = rm_pauli_version(detail)`. **Inputs:** none; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `void`.

### apply_sqrt_x

**In plain words:** Adds the SQRT X gate to a tableau.
**Call:** `rc = rm_pauli_apply_sqrt_x(t, q, detail)`. **Inputs:** `t`, `q`; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `rm_pauli_tableau *t, size_t q`.

### apply_sqrt_x_dag

**In plain words:** Adds the SQRT X DAG gate to a tableau.
**Call:** `rc = rm_pauli_apply_sqrt_x_dag(t, q, detail)`. **Inputs:** `t`, `q`; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `rm_pauli_tableau *t, size_t q`.

### apply_sqrt_y

**In plain words:** Adds the SQRT Y gate to a tableau.
**Call:** `rc = rm_pauli_apply_sqrt_y(t, q, detail)`. **Inputs:** `t`, `q`; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `rm_pauli_tableau *t, size_t q`.

### apply_sqrt_y_dag

**In plain words:** Adds the SQRT Y DAG gate to a tableau.
**Call:** `rc = rm_pauli_apply_sqrt_y_dag(t, q, detail)`. **Inputs:** `t`, `q`; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `rm_pauli_tableau *t, size_t q`.

### conjugate_inverse

**In plain words:** Tells you how a Pauli string changes when you undo a Clifford operation.
**Call:** `rc = rm_pauli_conjugate_inverse(t, p, out, work, work_len, detail)`. **Inputs:** `t`, `p`, `out`, `work`, `work_len`; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `const rm_pauli_tableau *t, const rm_pauli_string *p, rm_pauli_string *out, uint64_t *work, size_t work_len`.

### random_pauli

**In plain words:** Makes a random Pauli string with a real sign. Each string, including the identity, is equally likely.
**Call:** `rc = rm_pauli_random_pauli(out, rng, ctx, detail)`. **Inputs:** `out`, `rng`, `ctx`; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `rm_pauli_string *out, rm_pauli_rng rng, void *ctx`.

### random_pauli_nonidentity

**In plain words:** Makes a random Pauli string with a real sign and at least one letter other than I.
**Call:** `rc = rm_pauli_random_pauli_nonidentity(out, rng, ctx, detail)`. **Inputs:** `out`, `rng`, `ctx`; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `rm_pauli_string *out, rm_pauli_rng rng, void *ctx`.

### apply_cy

**In plain words:** Adds the controlled-Y gate to a tableau.
**Call:** `rc = rm_pauli_apply_cy(t, control, target, detail)`. **Inputs:** `t`, `control`, `target`; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `rm_pauli_tableau *t, size_t control, size_t target`.

### apply_iswap

**In plain words:** Adds the ISWAP gate to a tableau.
**Call:** `rc = rm_pauli_apply_iswap(t, a, b, detail)`. **Inputs:** `t`, `a`, `b`; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `rm_pauli_tableau *t, size_t a, size_t b`.

### apply_iswap_dag

**In plain words:** Adds the ISWAP DAG gate to a tableau.
**Call:** `rc = rm_pauli_apply_iswap_dag(t, a, b, detail)`. **Inputs:** `t`, `a`, `b`; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `rm_pauli_tableau *t, size_t a, size_t b`.

### apply_sqrt_xx

**In plain words:** Adds the SQRT XX gate to a tableau.
**Call:** `rc = rm_pauli_apply_sqrt_xx(t, a, b, detail)`. **Inputs:** `t`, `a`, `b`; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `rm_pauli_tableau *t, size_t a, size_t b`.

### apply_sqrt_xx_dag

**In plain words:** Adds the SQRT XX DAG gate to a tableau.
**Call:** `rc = rm_pauli_apply_sqrt_xx_dag(t, a, b, detail)`. **Inputs:** `t`, `a`, `b`; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `rm_pauli_tableau *t, size_t a, size_t b`.

### apply_sqrt_yy

**In plain words:** Adds the SQRT YY gate to a tableau.
**Call:** `rc = rm_pauli_apply_sqrt_yy(t, a, b, detail)`. **Inputs:** `t`, `a`, `b`; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `rm_pauli_tableau *t, size_t a, size_t b`.

### apply_sqrt_yy_dag

**In plain words:** Adds the SQRT YY DAG gate to a tableau.
**Call:** `rc = rm_pauli_apply_sqrt_yy_dag(t, a, b, detail)`. **Inputs:** `t`, `a`, `b`; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `rm_pauli_tableau *t, size_t a, size_t b`.

### apply_sqrt_zz

**In plain words:** Adds the SQRT ZZ gate to a tableau.
**Call:** `rc = rm_pauli_apply_sqrt_zz(t, a, b, detail)`. **Inputs:** `t`, `a`, `b`; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `rm_pauli_tableau *t, size_t a, size_t b`.

### apply_sqrt_zz_dag

**In plain words:** Adds the SQRT ZZ DAG gate to a tableau.
**Call:** `rc = rm_pauli_apply_sqrt_zz_dag(t, a, b, detail)`. **Inputs:** `t`, `a`, `b`; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `rm_pauli_tableau *t, size_t a, size_t b`.

### pauli_to_z_bound

**In plain words:** Tells you the largest number of gates needed to turn a nonidentity Pauli string into one Z letter.
**Call:** `rc = rm_pauli_pauli_to_z_bound(n, out, detail)`. **Inputs:** `n`, `out`; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `size_t n, size_t *out`.

### parse_pauli_sparse

**In plain words:** Reads text that names only the qubits that change, such as `+X0*Z2`.
**Call:** `rc = rm_pauli_parse_pauli_sparse(s, s_len, n, out, words_len, detail)`. **Inputs:** `s`, `s_len`, `n`, `out`, `words_len`; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `const char *s, size_t s_len, size_t n, rm_pauli_string *out, size_t words_len`.

### parse_pauli_reversed

**In plain words:** Reads text where qubit 0 is the last letter.
**Call:** `rc = rm_pauli_parse_pauli_reversed(s, s_len, out, words_len, detail)`. **Inputs:** `s`, `s_len`, `out`, `words_len`; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `const char *s, size_t s_len, rm_pauli_string *out, size_t words_len`.

### write_pauli_sparse

**In plain words:** Writes a Pauli string as a list of the qubits that change.
**Call:** `rc = rm_pauli_write_pauli_sparse(p, buf, buf_len, len, detail)`. **Inputs:** `p`, `buf`, `buf_len`, `len`; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `const rm_pauli_string *p, char *buf, size_t buf_len, size_t *len`.

### write_pauli_reversed

**In plain words:** Writes a Pauli string with qubit 0 as the last letter.
**Call:** `rc = rm_pauli_write_pauli_reversed(p, buf, buf_len, len, detail)`. **Inputs:** `p`, `buf`, `buf_len`, `len`; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `const rm_pauli_string *p, char *buf, size_t buf_len, size_t *len`.

### invert_circuit

**In plain words:** Gives you the circuit that undoes a list of gates.
**Call:** `rc = rm_pauli_invert_circuit(n, gates, gates_len, out, out_len, detail)`. **Inputs:** `n`, `gates`, `gates_len`, `out`, `out_len`; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `size_t n, const rm_pauli_gate *gates, size_t gates_len, rm_pauli_gate *out, size_t out_len`.

### cancel_inverse_pairs

**In plain words:** Removes adjacent gates that undo each other. It can find more pairs after a removal.
**Call:** `rc = rm_pauli_cancel_inverse_pairs(n, gates, gates_len, count, detail)`. **Inputs:** `n`, `gates`, `gates_len`, `count`; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `size_t n, rm_pauli_gate *gates, size_t gates_len, size_t *count`.

### propagate_pauli

**In plain words:** Follows a Pauli string forward through a circuit.
**Call:** `rc = rm_pauli_propagate_pauli(gates, gates_len, p, detail)`. **Inputs:** `gates`, `gates_len`, `p`; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `const rm_pauli_gate *gates, size_t gates_len, rm_pauli_string *p`.

### propagate_pauli_back

**In plain words:** Follows a Pauli string backward through a circuit.
**Call:** `rc = rm_pauli_propagate_pauli_back(gates, gates_len, p, detail)`. **Inputs:** `gates`, `gates_len`, `p`; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `const rm_pauli_gate *gates, size_t gates_len, rm_pauli_string *p`.

### pauli_to_z_circuit

**In plain words:** Builds gates that turn a nonidentity Pauli string into one positive Z letter.
**Call:** `rc = rm_pauli_pauli_to_z_circuit(p, gates, gates_len, count, target, detail)`. **Inputs:** `p`, `gates`, `gates_len`, `count`, `target`; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `const rm_pauli_string *p, rm_pauli_gate *gates, size_t gates_len, size_t *count, size_t *target`.

## Stabilizer states and measurement

Outcome 0 is the eigenvalue +1; outcome 1 is -1. All values are exact, so the tests (`fortran/test/test_state.f90`) replay `tests/data/state_measure.tsv` with no tolerance and test one invalid input (qubit 2 of a 2-qubit state). The plain call comes first in each entry. The module has no `_u`, `_propagate` or `_f32` versions of these functions: the crate has no floating point here.

### state_work_len

**In plain words:** Tells how many words of work memory the measurement functions need (`4 words(n)`).
**Call:** `rc = rm_pauli_state_work_len(n, out, detail)`. **Inputs:** `n` (qubits); the last argument is the error detail. **Units:** qubit counts and indices, 64-bit words. **Result:** a count of 64-bit words in `out`. **Errors:** a nonzero status code; for example n outside 1 to 16384. **Example:** the test `fortran/test/test_state.f90` calls it and the gate checks the output `FORTRAN STATE OK`.

### canonical_rows_len

**In plain words:** Gives the number of row words of the canonical form of `n` qubits.
**Call:** `rc = rm_pauli_canonical_rows_len(n, out, detail)`. **Inputs:** `n` (qubits); the last argument is the error detail. **Units:** qubit counts and indices, 64-bit words. **Result:** a count of 64-bit words in `out`. **Errors:** a nonzero status code; for example n outside 1 to 16384. **Example:** the test `fortran/test/test_state.f90` calls it and the gate checks the output `FORTRAN STATE OK`.

### zero_state

**In plain words:** Makes the state of `n` qubits that are all `|0>`.
**Call:** `rc = rm_pauli_zero_state(out, detail)`. **Inputs:** `out` (tableau with storage); the last argument is the error detail. **Units:** qubit counts and indices, 64-bit words. **Result:** the state in `out`. **Errors:** a nonzero status code; for example wrong storage length. **Example:** the test `fortran/test/test_state.f90` calls it and the gate checks the output `FORTRAN STATE OK`.

### state_apply_gate

**In plain words:** Applies one gate to a state; it keeps the state rows in order.
**Call:** `rc = rm_pauli_state_apply_gate(t, gate, detail)`. **Inputs:** `t`, `gate`; the last argument is the error detail. **Units:** qubit counts and indices, 64-bit words. **Result:** the state `t` changed. **Errors:** a nonzero status code; for example qubit outside the state. **Example:** the test `fortran/test/test_state.f90` calls it and the gate checks the output `FORTRAN STATE OK`.

### state_apply_circuit

**In plain words:** Applies a list of gates in time order to a state. A bad list changes nothing.
**Call:** `rc = rm_pauli_state_apply_circuit(t, gates, gates_len, detail)`. **Inputs:** `t`, `gates`, `gates_len`; the last argument is the error detail. **Units:** qubit counts and indices, 64-bit words. **Result:** the state `t` changed. **Errors:** a nonzero status code; for example qubit outside the state. **Example:** the test `fortran/test/test_state.f90` calls it and the gate checks the output `FORTRAN STATE OK`.

### measure_z

**In plain words:** Measures one qubit in the Z basis. If the result is not certain, it is the bit that you give, and the state collapses to match.
**Call:** `rc = rm_pauli_measure_z(t, qubit, random_bit, work, work_len, outcome, random, detail)`. **Inputs:** `t`, `qubit`, `random_bit`, `work`, `work_len`; the last argument is the error detail. **Units:** qubit counts and indices, 64-bit words. **Result:** `outcome` (1 is -1), `random` (1 when the result was random); the state collapses. **Errors:** a nonzero status code; for example qubit outside the state; short work. **Example:** the test `fortran/test/test_state.f90` calls it and the gate checks the output `FORTRAN STATE OK`.

### measure_pauli

**In plain words:** Measures any Hermitian Pauli string (phase +1 or -1).
**Call:** `rc = rm_pauli_measure_pauli(t, p, random_bit, work, work_len, outcome, random, detail)`. **Inputs:** `t`, `p`, `random_bit`, `work`, `work_len`; the last argument is the error detail. **Units:** qubit counts and indices, 64-bit words. **Result:** `outcome`, `random`; the state collapses. **Errors:** a nonzero status code; for example string length differs from the state; phase 1 or 3. **Example:** the test `fortran/test/test_state.f90` calls it and the gate checks the output `FORTRAN STATE OK`.

### expectation

**In plain words:** Gives the mean value of a Hermitian Pauli string on the state: -1, 0 or 1. The state does not change.
**Call:** `rc = rm_pauli_expectation(t, p, work, work_len, out, detail)`. **Inputs:** `t`, `p`, `work`, `work_len`; the last argument is the error detail. **Units:** qubit counts and indices, 64-bit words. **Result:** `out`: 1, -1, or 0 when the outcome would be random. **Errors:** a nonzero status code; for example string length differs from the state. **Example:** the test `fortran/test/test_state.f90` calls it and the gate checks the output `FORTRAN STATE OK`.

### reset_z

**In plain words:** Sets a qubit to `|0>`: it measures Z and flips the qubit if the result was -1.
**Call:** `rc = rm_pauli_reset_z(t, qubit, random_bit, work, work_len, outcome, random, detail)`. **Inputs:** `t`, `qubit`, `random_bit`, `work`, `work_len`; the last argument is the error detail. **Units:** qubit counts and indices, 64-bit words. **Result:** `outcome`, `random`; the qubit is `|0>`. **Errors:** a nonzero status code; for example qubit outside the state. **Example:** the test `fortran/test/test_state.f90` calls it and the gate checks the output `FORTRAN STATE OK`.

### stabilizer_canonical_form

**In plain words:** Writes the stabilizer rows in one fixed reduced form, so two equal states give equal output.
**Call:** `rc = rm_pauli_stabilizer_canonical_form(t, rows, rows_len, signs, signs_len, detail)`. **Inputs:** `t`, `rows`, `rows_len`, `signs`, `signs_len`; the last argument is the error detail. **Units:** qubit counts and indices, 64-bit words. **Result:** the rows and sign words. **Errors:** a nonzero status code; for example short buffers. **Example:** the test `fortran/test/test_state.f90` calls it and the gate checks the output `FORTRAN STATE OK`.

### states_equal

**In plain words:** Tells if two states of the same size are the same state.
**Call:** `rc = rm_pauli_states_equal(a, b, work, work_len, out, detail)`. **Inputs:** `a`, `b`, `work`, `work_len`; the last argument is the error detail. **Units:** qubit counts and indices, 64-bit words. **Result:** `out`: 1 when equal. **Errors:** a nonzero status code; for example different qubit counts. **Example:** the test `fortran/test/test_state.f90` calls it and the gate checks the output `FORTRAN STATE OK`.

## Release notes

### 0.1.2

First Fortran page. The binding calls the C library and has tests that replay the reference data.

## Source

[The source folder](https://github.com/ricemath/ricemath-pauli/tree/main/fortran).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-pauli/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-pauli/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
