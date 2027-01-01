# ricemath-pauli, for C

**Languages:** [Rust](https://github.com/ricemath/ricemath-pauli/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-pauli/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-pauli/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-pauli/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-pauli/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-pauli/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-pauli/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-pauli/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-pauli/blob/main/docs/pages/under-construction.md#ada) | [Kotlin](https://github.com/ricemath/ricemath-pauli/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-pauli/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-pauli/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-pauli/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-pauli/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-pauli/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-pauli/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-pauli/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-pauli/blob/main/vb/README.md)

This library helps you work with the building blocks of quantum computers.
A quantum computer has parts called qubits. A qubit is the quantum version of a bit.
Engineers must often check what a circuit of simple steps does to a qubit.
This library gives the exact answer for a large family of such circuits.
It uses only whole numbers and bits, so the answers have no rounding errors.
Researchers and software teams use it to test quantum error correction and to build simulators.
Example: you write a circuit of 3 qubits with 10 steps. You ask what the circuit does to the string `XZI`. The library gives the new string, for example `-YZZ`, at once.

### Words to know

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
- **Storage:** the memory that you own. The library writes its results into it. The library never allocates memory.

In every function, a qubit count `n` is from 1 to 16384 unless a line says more. A size error means that your storage has the wrong length.

## Install

The C library is in this repository. It is in no package registry. You build it from a checkout. The commands below need a Rust toolchain (version 1.85 or newer) and a C compiler for C99 or newer.

- **Supported platforms:** the project gate builds and tests the library on Linux. It also builds a `no_std` static library for the ARM Cortex-M4F target `thumbv7em-none-eabihf`. Other platforms that Rust and a C99 compiler support can work. The project does not test them.
- **Import line:** `#include "ricemath_pauli.h"`. The header is `capi/include/ricemath_pauli.h`. Give its folder to the compiler with `-I capi/include`.
- **C++:** the header also works in C++. It wraps its declarations in `extern "C"`.

Build the library from the root of the checkout:

```sh
cargo build --release -p ricemath-pauli-capi
```

This makes two files in `target/release/`: the static library `libricemath_pauli_capi.a` and the shared library `libricemath_pauli_capi.so` (the shared library has another name and ending on macOS and Windows).

Link the static library:

```sh
cc -std=c99 -I capi/include prog.c target/release/libricemath_pauli_capi.a -ldl -lpthread -lm
```

Or link the shared library. Set `LD_LIBRARY_PATH` to run the program:

```sh
cc -std=c99 -I capi/include prog.c -L target/release -lricemath_pauli_capi -lm
LD_LIBRARY_PATH=target/release ./a.out
```

For a microcontroller, build the `no_std` static library. It holds a panic handler, so link one Rust static library only:

```sh
cargo rustc --release -p ricemath-pauli-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf
```

## Quick start

The library never allocates memory. You own all storage: you declare arrays, and the library fills them. A call returns a status code. The code 0 means success.

**Program 1: get a result.** The program builds the Bell circuit on 2 qubits (a Hadamard gate on qubit 0, then a controlled-NOT from qubit 0 to qubit 1). It then asks what the circuit does to the Pauli string `XX`. The calls that cannot fail for these inputs ignore their status code to keep the program short.

```c
#include <stdio.h>
#include <stdint.h>
#include "ricemath_pauli.h"

int main(void) {
    uint64_t bits[8], signs[1];
    uint64_t x[1], z[1], rx[1], rz[1];
    rm_pauli_tableau t = {2, bits, signs};
    rm_pauli_string p = {2, x, z, 0};
    rm_pauli_string r = {2, rx, rz, 0};
    char text[16];
    size_t len = 0;
    int32_t c;

    (void)rm_pauli_tableau_identity(&t, NULL);
    (void)rm_pauli_apply_h(&t, 0, NULL);
    (void)rm_pauli_apply_cx(&t, 0, 1, NULL);
    (void)rm_pauli_parse_pauli("+XX", 3, &p, 1, NULL);
    c = rm_pauli_conjugate(&t, &p, &r, NULL);
    if (c != 0) {
        printf("error code %d\n", (int)c);
        return 1;
    }
    (void)rm_pauli_write_pauli(&r, text, sizeof text, &len, NULL);
    printf("XX becomes %s\n", text);
    return 0;
}
```

Printed result:

```text
XX becomes +ZX
```

**Program 2: show an error.** The program asks for qubit 2 on a tableau of 2 qubits. Qubits count from 0, so this is an error. The program reads the status code and the error detail.

```c
#include <stdio.h>
#include <stdint.h>
#include "ricemath_pauli.h"

int main(void) {
    uint64_t bits[8], signs[1];
    rm_pauli_tableau t = {2, bits, signs};
    rm_pauli_error_detail d;
    int32_t c;

    (void)rm_pauli_tableau_identity(&t, NULL);
    c = rm_pauli_apply_h(&t, 2, &d);
    if (c != 0) {
        printf("code %d\n", (int)c);
        printf("kind %d (%s)\n", (int)rm_pauli_error_kind(c), rm_pauli_error_kind_name(c));
        printf("argument position %d\n", (int)(c >> 8) - 1);
        printf("field %s\n", d.field);
        printf("reason %s\n", d.reason);
        return 1;
    }
    return 0;
}
```

Printed result:

```text
code 513
kind 1 (invalid_input)
argument position 1
field q
reason the qubit index must be less than the number of qubits
```

**A longer program.** The file `capi/examples/example.c` builds the same circuit, reads and writes text, makes a product, finds a circuit and shows an error. The project gate compiles it and compares its output with the block below.

<!-- expected output of capi/examples/example.c -->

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

## Functions

Every function returns an `int32_t` status code, except `rm_pauli_error_kind`, `rm_pauli_error_kind_name` and `rm_pauli_version`. The last argument of each function that returns a status code is `detail`. It is a pointer to `rm_pauli_error_detail`. It may be `NULL`. The tables below list `detail` in each call.

Scalar results go to the output pointer that you give. They are written only when the code is 0. Output words and the gate buffer are storage and can change when the call fails. Output storage must not overlap input storage. If it does, the code is 1 (`invalid_input`) at the output position.

The functions in the list that have a Rust name are the functions of the library. The C name is the Rust name with the prefix `rm_pauli_`. For example, the section `words` describes `rm_pauli_words`. The other sections describe functions that only the C library has, or functions that the library has as methods. Their title is the full C name.

Each example is the body of `main`, after this setup. The setup holds the includes and three helper functions. `show` and `show_tableau` print a Pauli string and a tableau as text. `next_word` is a simple random generator for the two examples that need one.

<!-- example setup -->

```c
#include <stdio.h>
#include <stdint.h>
#include "ricemath_pauli.h"

static void show(const rm_pauli_string *p) {
    char text[64];
    size_t len = 0;
    (void)rm_pauli_write_pauli(p, text, sizeof text, &len, NULL);
    puts(text);
}

static void show_tableau(const rm_pauli_tableau *t) {
    char text[256];
    size_t len = 0;
    (void)rm_pauli_write_tableau(t, text, sizeof text, &len, NULL);
    puts(text);
}

static uint64_t next_word(void *ctx) {
    uint64_t *s = (uint64_t *)ctx;
    *s = *s * 6364136223846793005ULL + 1442695040888963407ULL;
    return (*s >> 7) ^ (*s << 13);
}
```

Each example below is one block of statements. It uses the setup and keeps its own storage. The result of each example is shown after it. The project tests run each example and compare its output with this page.

- [`words`](#words)
- [`tableau_bits_len`](#tableau_bits_len)
- [`tableau_signs_len`](#tableau_signs_len)
- [`synthesis_bound`](#synthesis_bound)
- [`rm_pauli_identity`](#rm_pauli_identity)
- [`rm_pauli_letter`](#rm_pauli_letter)
- [`rm_pauli_set_letter`](#rm_pauli_set_letter)
- [`weight`](#weight)
- [`support`](#support)
- [`product`](#product)
- [`symplectic_inner_product`](#symplectic_inner_product)
- [`commutes`](#commutes)
- [`apply_h`](#apply_h)
- [`apply_s`](#apply_s)
- [`apply_s_dag`](#apply_s_dag)
- [`apply_x`](#apply_x)
- [`apply_y`](#apply_y)
- [`apply_z`](#apply_z)
- [`apply_cx`](#apply_cx)
- [`apply_cz`](#apply_cz)
- [`apply_swap`](#apply_swap)
- [`rm_pauli_tableau_identity`](#rm_pauli_tableau_identity)
- [`is_symplectic`](#is_symplectic)
- [`rm_pauli_tableau_row`](#rm_pauli_tableau_row)
- [`apply_gate`](#apply_gate)
- [`apply_circuit`](#apply_circuit)
- [`conjugate`](#conjugate)
- [`compose`](#compose)
- [`inverse`](#inverse)
- [`random_clifford`](#random_clifford)
- [`synthesize`](#synthesize)
- [`parse_pauli`](#parse_pauli)
- [`write_pauli`](#write_pauli)
- [`parse_tableau`](#parse_tableau)
- [`write_tableau`](#write_tableau)
- [`rm_pauli_error_kind`](#rm_pauli_error_kind)
- [`rm_pauli_error_kind_name`](#rm_pauli_error_kind_name)
- [`rm_pauli_version`](#rm_pauli_version)
- [`rm_pauli_apply_sqrt_x`](#rm_pauli_apply_sqrt_x)
- [`rm_pauli_apply_sqrt_x_dag`](#rm_pauli_apply_sqrt_x_dag)
- [`rm_pauli_apply_sqrt_y`](#rm_pauli_apply_sqrt_y)
- [`rm_pauli_apply_sqrt_y_dag`](#rm_pauli_apply_sqrt_y_dag)
- [`rm_pauli_conjugate_inverse`](#rm_pauli_conjugate_inverse)
- [`rm_pauli_random_pauli`](#rm_pauli_random_pauli)
- [`rm_pauli_random_pauli_nonidentity`](#rm_pauli_random_pauli_nonidentity)
- [`rm_pauli_apply_cy`](#rm_pauli_apply_cy)
- [`rm_pauli_apply_iswap`](#rm_pauli_apply_iswap)
- [`rm_pauli_apply_iswap_dag`](#rm_pauli_apply_iswap_dag)
- [`rm_pauli_apply_sqrt_xx`](#rm_pauli_apply_sqrt_xx)
- [`rm_pauli_apply_sqrt_xx_dag`](#rm_pauli_apply_sqrt_xx_dag)
- [`rm_pauli_apply_sqrt_yy`](#rm_pauli_apply_sqrt_yy)
- [`rm_pauli_apply_sqrt_yy_dag`](#rm_pauli_apply_sqrt_yy_dag)
- [`rm_pauli_apply_sqrt_zz`](#rm_pauli_apply_sqrt_zz)
- [`rm_pauli_apply_sqrt_zz_dag`](#rm_pauli_apply_sqrt_zz_dag)
- [`rm_pauli_pauli_to_z_bound`](#rm_pauli_pauli_to_z_bound)
- [`rm_pauli_parse_pauli_sparse`](#rm_pauli_parse_pauli_sparse)
- [`rm_pauli_parse_pauli_reversed`](#rm_pauli_parse_pauli_reversed)
- [`rm_pauli_write_pauli_sparse`](#rm_pauli_write_pauli_sparse)
- [`rm_pauli_write_pauli_reversed`](#rm_pauli_write_pauli_reversed)
- [`rm_pauli_invert_circuit`](#rm_pauli_invert_circuit)
- [`rm_pauli_cancel_inverse_pairs`](#rm_pauli_cancel_inverse_pairs)
- [`rm_pauli_propagate_pauli`](#rm_pauli_propagate_pauli)
- [`rm_pauli_propagate_pauli_back`](#rm_pauli_propagate_pauli_back)
- [`rm_pauli_pauli_to_z_circuit`](#rm_pauli_pauli_to_z_circuit)


### `words`

**In plain words:** Tells you how many 64-bit blocks you need to hold one bit for each of `n` qubits. Use it before you make storage for a Pauli string.
- **Call:**

```c
int32_t rm_pauli_words(size_t n, size_t *out, rm_pauli_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `size_t` | qubits | Number of qubits. | 0 to 16384 |
| `out` | `size_t *` | words | Receives `n` divided by 64, rounded up. | not NULL |
| `detail` | `rm_pauli_error_detail *` | none | Where to store error details. May be NULL. | NULL, or one exclusive and aligned struct |

- **Result:** `int32_t` status code. 0 is success. For any other value see [Errors](#errors). It writes the word count to `*out` (unit: words).
- **Errors:**

- `null_pointer` (6): a pointer that must not be NULL is NULL. The position names the argument. Give a valid pointer.
- `invalid_input` (1): a number is out of range, or output storage overlaps input storage. Check the limits in the table above.

- **Example:**

```c
size_t out = 0;
int32_t c = rm_pauli_words(70, &out, NULL);
printf("%d %zu\n", (int)c, out);
```

Printed result:

```text
0 2
```

- **Method:** It divides `n` by 64 and rounds up.

### `tableau_bits_len`

**In plain words:** Tells you how long the `bits` storage of a tableau must be. Use it before you make a tableau.
- **Call:**

```c
int32_t rm_pauli_tableau_bits_len(size_t n, size_t *out, rm_pauli_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `size_t` | qubits | Number of qubits. | 1 to 16384 |
| `out` | `size_t *` | words | Receives the words of `bits`. | not NULL |
| `detail` | `rm_pauli_error_detail *` | none | Where to store error details. May be NULL. | NULL, or one exclusive and aligned struct |

- **Result:** `int32_t` status code. 0 is success. For any other value see [Errors](#errors). It writes the word count to `*out` (unit: words).
- **Errors:**

- Cause, from the rules of the library: `n` is 0 or more than 16384 (invalid input `n`). Correct the argument that the status position names.
- `null_pointer` (6): a pointer that must not be NULL is NULL. The position names the argument. Give a valid pointer.
- `invalid_input` (1): a number is out of range, or output storage overlaps input storage. Check the limits in the table above.

- **Example:**

```c
size_t out = 0;
int32_t c = rm_pauli_tableau_bits_len(70, &out, NULL);
printf("%d %zu\n", (int)c, out);
```

Printed result:

```text
0 560
```

- **Method:** It checks `n` and then multiplies.

### `tableau_signs_len`

**In plain words:** Tells you how long the `signs` storage of a tableau must be. There is one sign for each of the `2n` rows.
- **Call:**

```c
int32_t rm_pauli_tableau_signs_len(size_t n, size_t *out, rm_pauli_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `size_t` | qubits | Number of qubits. | 1 to 16384 |
| `out` | `size_t *` | words | Receives the words of `signs`. | not NULL |
| `detail` | `rm_pauli_error_detail *` | none | Where to store error details. May be NULL. | NULL, or one exclusive and aligned struct |

- **Result:** `int32_t` status code. 0 is success. For any other value see [Errors](#errors). It writes the word count to `*out` (unit: words).
- **Errors:**

- Cause, from the rules of the library: `n` is 0 or more than 16384 (invalid input `n`). Correct the argument that the status position names.
- `null_pointer` (6): a pointer that must not be NULL is NULL. The position names the argument. Give a valid pointer.
- `invalid_input` (1): a number is out of range, or output storage overlaps input storage. Check the limits in the table above.

- **Example:**

```c
size_t out = 0;
int32_t c = rm_pauli_tableau_signs_len(70, &out, NULL);
printf("%d %zu\n", (int)c, out);
```

Printed result:

```text
0 3
```

- **Method:** It checks `n` and then rounds `2n` bits up to words.

### `synthesis_bound`

**In plain words:** Tells you how many gates you must make room for before you ask for a circuit. It is an upper limit.
- **Call:**

```c
int32_t rm_pauli_synthesis_bound(size_t n, size_t *out, rm_pauli_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `size_t` | qubits | Number of qubits. | 1 to 16384 |
| `out` | `size_t *` | gates | Receives the largest gate count. | not NULL |
| `detail` | `rm_pauli_error_detail *` | none | Where to store error details. May be NULL. | NULL, or one exclusive and aligned struct |

- **Result:** `int32_t` status code. 0 is success. For any other value see [Errors](#errors). It writes the largest gate count to `*out` (unit: gates).
- **Errors:**

- Cause, from the rules of the library: `n` is 0 or more than 16384 (invalid input `n`). Correct the argument that the status position names.
- `null_pointer` (6): a pointer that must not be NULL is NULL. The position names the argument. Give a valid pointer.
- `invalid_input` (1): a number is out of range, or output storage overlaps input storage. Check the limits in the table above.

- **Example:**

```c
size_t out = 0;
int32_t c = rm_pauli_synthesis_bound(70, &out, NULL);
printf("%d %zu\n", (int)c, out);
```

Printed result:

```text
0 12495
```

- **Method:** It checks `n` and evaluates the formula with whole numbers.

### `rm_pauli_identity`

**In plain words:** Makes the string of all `I` letters with phase `+1`. Use it to get a clean string to write a result into.
- **Call:**

```c
int32_t rm_pauli_identity(rm_pauli_string *out, rm_pauli_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `out` | `rm_pauli_string *` | none | The Pauli string that receives the result. The call writes it. | A Pauli string that you own. Its field `n` is 1 to 16384; `x` and `z` point to `rm_pauli_words(n)` words each. |
| `detail` | `rm_pauli_error_detail *` | none | Where to store error details. May be NULL. | NULL, or one exclusive and aligned struct |

- **Result:** `int32_t` status code. 0 is success. For any other value see [Errors](#errors). It sets `out` to the identity string: all letters `I` and phase 0. It clears `x` and `z`. It does not change `n`.
- **Errors:**

- Cause, from the rules of the library: `n` is out of range or the storage has the wrong length. Correct the argument that the status position names.
- `null_pointer` (6): a pointer that must not be NULL is NULL. The position names the argument. Give a valid pointer.
- `invalid_input` (1): a number is out of range, or output storage overlaps input storage. Check the limits in the table above.

- **Example:**

```c
uint64_t x[1], z[1];
rm_pauli_string p = {3, x, z, 0};
int32_t c = rm_pauli_identity(&p, NULL);
printf("%d ", (int)c);
show(&p);
```

Printed result:

```text
0 +III
```

- **Method:** It checks the sizes and sets all bits to 0.

### `rm_pauli_letter`

**In plain words:** Tells you which letter a Pauli string has on one qubit. Use it to read a string letter by letter.
- **Call:**

```c
int32_t rm_pauli_letter(const rm_pauli_string *p, size_t q, int32_t *out, rm_pauli_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `const rm_pauli_string *` | none | The Pauli string. Not changed. | A Pauli string that you own. Its field `n` is 1 to 16384; `x` and `z` point to `rm_pauli_words(n)` words each. |
| `q` | `size_t` | qubit index | The qubit, counted from 0. | less than `t->n` |
| `out` | `int32_t *` | none | Receives the value. | not NULL |
| `detail` | `rm_pauli_error_detail *` | none | Where to store error details. May be NULL. | NULL, or one exclusive and aligned struct |

- **Result:** `int32_t` status code. 0 is success. For any other value see [Errors](#errors). It writes the letter code (0 `I`, 1 `X`, 2 `Y`, 3 `Z`) to `*out`.
- **Errors:**

- `null_pointer` (6): a pointer that must not be NULL is NULL. The position names the argument. Give a valid pointer.
- `invalid_input` (1): a number is out of range, or output storage overlaps input storage. Check the limits in the table above.

- **Example:**

```c
uint64_t px[1], pz[1];
rm_pauli_string p = {3, px, pz, 0};
(void)rm_pauli_parse_pauli("-XZI", 4, &p, 1, NULL);
int32_t letter = -1;
int32_t c = rm_pauli_letter(&p, 1, &letter, NULL);
printf("%d %d\n", (int)c, (int)letter);
```

Printed result:

```text
0 3
```

- **Method:** It reads the `x` bit and the `z` bit of the qubit and maps the pair to `I`, `X`, `Y` or `Z`.

### `rm_pauli_set_letter`

**In plain words:** Changes the letter of a Pauli string on one qubit. The phase stays as it was.
- **Call:**

```c
int32_t rm_pauli_set_letter(rm_pauli_string *p, size_t q, int32_t letter, rm_pauli_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `rm_pauli_string *` | none | The Pauli string. The call writes it. | A Pauli string that you own. Its field `n` is 1 to 16384; `x` and `z` point to `rm_pauli_words(n)` words each. |
| `q` | `size_t` | qubit index | The qubit, counted from 0. | less than `t->n` |
| `letter` | `int32_t` | none | Letter code: `RM_PAULI_LETTER_I` 0, `_X` 1, `_Y` 2, `_Z` 3. | 0 to 3 |
| `detail` | `rm_pauli_error_detail *` | none | Where to store error details. May be NULL. | NULL, or one exclusive and aligned struct |

- **Result:** `int32_t` status code. 0 is success. For any other value see [Errors](#errors). It updates `p` in place.
- **Errors:**

- `null_pointer` (6): a pointer that must not be NULL is NULL. The position names the argument. Give a valid pointer.
- `invalid_input` (1): a number is out of range, or output storage overlaps input storage. Check the limits in the table above.

- **Example:**

```c
uint64_t px[1], pz[1];
rm_pauli_string p = {3, px, pz, 0};
(void)rm_pauli_parse_pauli("-XZI", 4, &p, 1, NULL);
int32_t c = rm_pauli_set_letter(&p, 1, RM_PAULI_LETTER_Y, NULL);
printf("%d ", (int)c);
show(&p);
```

Printed result:

```text
0 -XYI
```

- **Method:** It sets the `x` bit and the `z` bit of the qubit from the letter code.

### `weight`

**In plain words:** Tells you how many qubits a Pauli string changes. Use it to measure how large an error is.
- **Call:**

```c
int32_t rm_pauli_weight(const rm_pauli_string *p, size_t *out, rm_pauli_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `const rm_pauli_string *` | none | The Pauli string. Not changed. | A Pauli string that you own. Its field `n` is 1 to 16384; `x` and `z` point to `rm_pauli_words(n)` words each. |
| `out` | `size_t *` | qubits | Receives the weight. | not NULL |
| `detail` | `rm_pauli_error_detail *` | none | Where to store error details. May be NULL. | NULL, or one exclusive and aligned struct |

- **Result:** `int32_t` status code. 0 is success. For any other value see [Errors](#errors). It writes the weight to `*out` (unit: qubits).
- **Errors:**

- `null_pointer` (6): a pointer that must not be NULL is NULL. The position names the argument. Give a valid pointer.
- `invalid_input` (1): a number is out of range, or output storage overlaps input storage. Check the limits in the table above.

- **Example:**

```c
uint64_t px[1], pz[1];
rm_pauli_string p = {3, px, pz, 0};
(void)rm_pauli_parse_pauli("-XZI", 4, &p, 1, NULL);
size_t w = 0;
int32_t c = rm_pauli_weight(&p, &w, NULL);
printf("%d %zu\n", (int)c, w);
```

Printed result:

```text
0 2
```

- **Method:** It counts the qubits where the `x` bit or the `z` bit is set.

### `support`

**In plain words:** Gives you the list of qubits that a Pauli string changes. Use it to find where an error sits.
- **Call:**

```c
int32_t rm_pauli_support(const rm_pauli_string *p, size_t *out, size_t out_len, size_t *count, rm_pauli_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `const rm_pauli_string *` | none | The Pauli string. Not changed. | A Pauli string that you own. Its field `n` is 1 to 16384; `x` and `z` point to `rm_pauli_words(n)` words each. |
| `out` | `size_t *` | qubits | Receives the value. | not NULL |
| `out_len` | `size_t` | items | Size of `out`. | at least the weight of `p` |
| `count` | `size_t *` | items | Receives the number of items written. | not NULL |
| `detail` | `rm_pauli_error_detail *` | none | Where to store error details. May be NULL. | NULL, or one exclusive and aligned struct |

- **Result:** `int32_t` status code. 0 is success. For any other value see [Errors](#errors). It writes the qubit numbers to `out` and their count to `*count`. The count is the weight of `p`.
- **Errors:**

- `null_pointer` (6): a pointer that must not be NULL is NULL. The position names the argument. Give a valid pointer.
- `invalid_input` (1): a number is out of range, or output storage overlaps input storage. Check the limits in the table above.

- **Example:**

```c
uint64_t px[1], pz[1];
rm_pauli_string p = {3, px, pz, 0};
(void)rm_pauli_parse_pauli("-XZI", 4, &p, 1, NULL);
size_t q[3], count = 0;
int32_t c = rm_pauli_support(&p, q, 3, &count, NULL);
printf("%d %zu: %zu %zu\n", (int)c, count, q[0], q[1]);
```

Printed result:

```text
0 2: 0 1
```

- **Method:** It scans the combined `x` and `z` bits for set bits.

### `product`

**In plain words:** Multiplies two Pauli strings and gives the exact phase of the result. Use it when you join two errors or two checks.
- **Call:**

```c
int32_t rm_pauli_product(const rm_pauli_string *a, const rm_pauli_string *b, rm_pauli_string *out, rm_pauli_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `const rm_pauli_string *` | none | First Pauli string. Not changed. | A Pauli string that you own. Its field `n` is 1 to 16384; `x` and `z` point to `rm_pauli_words(n)` words each. `a`, `b` and `out` have the same `n`. |
| `b` | `const rm_pauli_string *` | none | Second Pauli string. Not changed. | A Pauli string that you own. Its field `n` is 1 to 16384; `x` and `z` point to `rm_pauli_words(n)` words each. `a`, `b` and `out` have the same `n`. |
| `out` | `rm_pauli_string *` | none | The Pauli string that receives the result. The call writes it. | A Pauli string that you own. Its field `n` is 1 to 16384; `x` and `z` point to `rm_pauli_words(n)` words each. `a`, `b` and `out` have the same `n`. |
| `detail` | `rm_pauli_error_detail *` | none | Where to store error details. May be NULL. | NULL, or one exclusive and aligned struct |

- **Result:** `int32_t` status code. 0 is success. For any other value see [Errors](#errors). It sets `out` to `a` times `b`. The field `phase` of `out` is the exponent of `i` (0 to 3).
- **Errors:**

- Cause, from the rules of the library: `b` or `out` has a different number of qubits than `a` (size mismatch). Correct the argument that the status position names.
- `null_pointer` (6): a pointer that must not be NULL is NULL. The position names the argument. Give a valid pointer.
- `invalid_input` (1): a number is out of range, or output storage overlaps input storage. Check the limits in the table above.

- **Example:**

```c
uint64_t ax[1], az[1];
rm_pauli_string a = {2, ax, az, 0};
(void)rm_pauli_parse_pauli("+XY", 3, &a, 1, NULL);
uint64_t bx[1], bz[1];
rm_pauli_string b = {2, bx, bz, 0};
(void)rm_pauli_parse_pauli("-iZZ", 4, &b, 1, NULL);
uint64_t rx[1], rz[1];
rm_pauli_string r = {2, rx, rz, 0};
int32_t c = rm_pauli_product(&a, &b, &r, NULL);
printf("%d ", (int)c);
show(&r);
```

Printed result:

```text
0 -iYX
```

- **Method:** It combines the bits with exclusive or and counts the phase turns from the letters.

### `symplectic_inner_product`

**In plain words:** Gives 0 when two Pauli strings commute and 1 when they anticommute. Use it when you want a number, for example to fill a matrix.
- **Call:**

```c
int32_t rm_pauli_symplectic_inner_product(const rm_pauli_string *a, const rm_pauli_string *b, uint8_t *out, rm_pauli_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `const rm_pauli_string *` | none | First Pauli string. Not changed. | A Pauli string that you own. Its field `n` is 1 to 16384; `x` and `z` point to `rm_pauli_words(n)` words each. |
| `b` | `const rm_pauli_string *` | none | Second Pauli string. Not changed. | A Pauli string that you own. Its field `n` is 1 to 16384; `x` and `z` point to `rm_pauli_words(n)` words each. |
| `out` | `uint8_t *` | none | Receives 0 or 1. | not NULL |
| `detail` | `rm_pauli_error_detail *` | none | Where to store error details. May be NULL. | NULL, or one exclusive and aligned struct |

- **Result:** `int32_t` status code. 0 is success. For any other value see [Errors](#errors). It writes 0 to `*out` when the strings commute and 1 when they anticommute.
- **Errors:**

- Cause, from the rules of the library: `b` has a different number of qubits than `a` (size mismatch). Correct the argument that the status position names.
- `null_pointer` (6): a pointer that must not be NULL is NULL. The position names the argument. Give a valid pointer.
- `invalid_input` (1): a number is out of range, or output storage overlaps input storage. Check the limits in the table above.

- **Example:**

```c
uint64_t ax[1], az[1];
rm_pauli_string a = {2, ax, az, 0};
(void)rm_pauli_parse_pauli("+XY", 3, &a, 1, NULL);
uint64_t bx[1], bz[1];
rm_pauli_string b = {2, bx, bz, 0};
(void)rm_pauli_parse_pauli("+ZZ", 3, &b, 1, NULL);
uint8_t out = 9;
int32_t c = rm_pauli_symplectic_inner_product(&a, &b, &out, NULL);
printf("%d %d\n", (int)c, (int)out);
```

Printed result:

```text
0 0
```

- **Method:** It takes the parity of the bits of `x_a` with `z_b` and of `z_a` with `x_b`.

### `commutes`

**In plain words:** Tells you if two Pauli strings can swap places without a sign change. Use it to test if two checks can be measured together.
- **Call:**

```c
int32_t rm_pauli_commutes(const rm_pauli_string *a, const rm_pauli_string *b, int32_t *out, rm_pauli_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `const rm_pauli_string *` | none | First Pauli string. Not changed. | A Pauli string that you own. Its field `n` is 1 to 16384; `x` and `z` point to `rm_pauli_words(n)` words each. |
| `b` | `const rm_pauli_string *` | none | Second Pauli string. Not changed. | A Pauli string that you own. Its field `n` is 1 to 16384; `x` and `z` point to `rm_pauli_words(n)` words each. |
| `out` | `int32_t *` | none | Receives the value. | not NULL |
| `detail` | `rm_pauli_error_detail *` | none | Where to store error details. May be NULL. | NULL, or one exclusive and aligned struct |

- **Result:** `int32_t` status code. 0 is success. For any other value see [Errors](#errors). It writes 1 to `*out` when the strings commute and 0 when they anticommute.
- **Errors:**

- Cause, from the rules of the library: `b` has a different number of qubits than `a` (size mismatch). Correct the argument that the status position names.
- `null_pointer` (6): a pointer that must not be NULL is NULL. The position names the argument. Give a valid pointer.
- `invalid_input` (1): a number is out of range, or output storage overlaps input storage. Check the limits in the table above.

- **Example:**

```c
uint64_t ax[1], az[1];
rm_pauli_string a = {2, ax, az, 0};
(void)rm_pauli_parse_pauli("+XY", 3, &a, 1, NULL);
uint64_t bx[1], bz[1];
rm_pauli_string b = {2, bx, bz, 0};
(void)rm_pauli_parse_pauli("+ZZ", 3, &b, 1, NULL);
int32_t out = 9;
int32_t c = rm_pauli_commutes(&a, &b, &out, NULL);
printf("%d %d\n", (int)c, (int)out);
```

Printed result:

```text
0 1
```

- **Method:** It computes the symplectic inner product and tests whether it is 0.

### `apply_h`

**In plain words:** Adds the Hadamard gate to a tableau. The Hadamard gate swaps the roles of `X` and `Z` on one qubit.
- **Call:**

```c
int32_t rm_pauli_apply_h(rm_pauli_tableau *t, size_t q, rm_pauli_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | `rm_pauli_tableau *` | none | The tableau. The call writes it. | A tableau that you own. Its field `n` is 1 to 16384; `bits` and `signs` point to storage of `rm_pauli_tableau_bits_len(n)` and `rm_pauli_tableau_signs_len(n)` words. |
| `q` | `size_t` | qubit index | The qubit, counted from 0. | less than `t->n` |
| `detail` | `rm_pauli_error_detail *` | none | Where to store error details. May be NULL. | NULL, or one exclusive and aligned struct |

- **Result:** `int32_t` status code. 0 is success. For any other value see [Errors](#errors). It updates the tableau `t` in place.
- **Errors:**

- Cause, from the rules of the library: `q` is not less than the number of qubits. Correct the argument that the status position names.
- `null_pointer` (6): a pointer that must not be NULL is NULL. The position names the argument. Give a valid pointer.
- `invalid_input` (1): a number is out of range, or output storage overlaps input storage. Check the limits in the table above.
- `invalid_input` (1) at the qubit argument: a qubit number is not less than `t->n`, or two qubit numbers are equal. Correct the number.

- **Example:**

```c
uint64_t tbits[4], tsigns[1];
rm_pauli_tableau t = {1, tbits, tsigns};
(void)rm_pauli_tableau_identity(&t, NULL);
int32_t c = rm_pauli_apply_h(&t, 0, NULL);
printf("%d ", (int)c);
show_tableau(&t);
```

Printed result:

```text
0 +Z,+X
```

- **Method:** It swaps the `x` and `z` bits of qubit `q` in each row and flips the sign when both are set.

### `apply_s`

**In plain words:** Adds the phase gate S to a tableau. It turns `X` into `Y` on one qubit.
- **Call:**

```c
int32_t rm_pauli_apply_s(rm_pauli_tableau *t, size_t q, rm_pauli_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | `rm_pauli_tableau *` | none | The tableau. The call writes it. | A tableau that you own. Its field `n` is 1 to 16384; `bits` and `signs` point to storage of `rm_pauli_tableau_bits_len(n)` and `rm_pauli_tableau_signs_len(n)` words. |
| `q` | `size_t` | qubit index | The qubit, counted from 0. | less than `t->n` |
| `detail` | `rm_pauli_error_detail *` | none | Where to store error details. May be NULL. | NULL, or one exclusive and aligned struct |

- **Result:** `int32_t` status code. 0 is success. For any other value see [Errors](#errors). It updates the tableau `t` in place.
- **Errors:**

- Cause, from the rules of the library: `q` is not less than the number of qubits. Correct the argument that the status position names.
- `null_pointer` (6): a pointer that must not be NULL is NULL. The position names the argument. Give a valid pointer.
- `invalid_input` (1): a number is out of range, or output storage overlaps input storage. Check the limits in the table above.
- `invalid_input` (1) at the qubit argument: a qubit number is not less than `t->n`, or two qubit numbers are equal. Correct the number.

- **Example:**

```c
uint64_t tbits[4], tsigns[1];
rm_pauli_tableau t = {1, tbits, tsigns};
(void)rm_pauli_tableau_identity(&t, NULL);
int32_t c = rm_pauli_apply_s(&t, 0, NULL);
printf("%d ", (int)c);
show_tableau(&t);
```

Printed result:

```text
0 +Y,+Z
```

- **Method:** It adds the `x` bit to the `z` bit of qubit `q` in each row and flips the sign when both are set.

### `apply_s_dag`

**In plain words:** Adds the gate that undoes S. Use it to take back an S gate.
- **Call:**

```c
int32_t rm_pauli_apply_s_dag(rm_pauli_tableau *t, size_t q, rm_pauli_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | `rm_pauli_tableau *` | none | The tableau. The call writes it. | A tableau that you own. Its field `n` is 1 to 16384; `bits` and `signs` point to storage of `rm_pauli_tableau_bits_len(n)` and `rm_pauli_tableau_signs_len(n)` words. |
| `q` | `size_t` | qubit index | The qubit, counted from 0. | less than `t->n` |
| `detail` | `rm_pauli_error_detail *` | none | Where to store error details. May be NULL. | NULL, or one exclusive and aligned struct |

- **Result:** `int32_t` status code. 0 is success. For any other value see [Errors](#errors). It updates the tableau `t` in place.
- **Errors:**

- Cause, from the rules of the library: `q` is not less than the number of qubits. Correct the argument that the status position names.
- `null_pointer` (6): a pointer that must not be NULL is NULL. The position names the argument. Give a valid pointer.
- `invalid_input` (1): a number is out of range, or output storage overlaps input storage. Check the limits in the table above.
- `invalid_input` (1) at the qubit argument: a qubit number is not less than `t->n`, or two qubit numbers are equal. Correct the number.

- **Example:**

```c
uint64_t tbits[4], tsigns[1];
rm_pauli_tableau t = {1, tbits, tsigns};
(void)rm_pauli_tableau_identity(&t, NULL);
int32_t c = rm_pauli_apply_s_dag(&t, 0, NULL);
printf("%d ", (int)c);
show_tableau(&t);
```

Printed result:

```text
0 -Y,+Z
```

- **Method:** It uses the same bit change as S with the sign rule for the inverse.

### `apply_x`

**In plain words:** Adds the Pauli `X` gate, the bit flip, to a tableau.
- **Call:**

```c
int32_t rm_pauli_apply_x(rm_pauli_tableau *t, size_t q, rm_pauli_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | `rm_pauli_tableau *` | none | The tableau. The call writes it. | A tableau that you own. Its field `n` is 1 to 16384; `bits` and `signs` point to storage of `rm_pauli_tableau_bits_len(n)` and `rm_pauli_tableau_signs_len(n)` words. |
| `q` | `size_t` | qubit index | The qubit, counted from 0. | less than `t->n` |
| `detail` | `rm_pauli_error_detail *` | none | Where to store error details. May be NULL. | NULL, or one exclusive and aligned struct |

- **Result:** `int32_t` status code. 0 is success. For any other value see [Errors](#errors). It updates the tableau `t` in place.
- **Errors:**

- Cause, from the rules of the library: `q` is not less than the number of qubits. Correct the argument that the status position names.
- `null_pointer` (6): a pointer that must not be NULL is NULL. The position names the argument. Give a valid pointer.
- `invalid_input` (1): a number is out of range, or output storage overlaps input storage. Check the limits in the table above.
- `invalid_input` (1) at the qubit argument: a qubit number is not less than `t->n`, or two qubit numbers are equal. Correct the number.

- **Example:**

```c
uint64_t tbits[4], tsigns[1];
rm_pauli_tableau t = {1, tbits, tsigns};
(void)rm_pauli_tableau_identity(&t, NULL);
int32_t c = rm_pauli_apply_x(&t, 0, NULL);
printf("%d ", (int)c);
show_tableau(&t);
```

Printed result:

```text
0 +X,-Z
```

- **Method:** It flips the sign of each row that has `Z` or `Y` on qubit `q`.

### `apply_y`

**In plain words:** Adds the Pauli `Y` gate to a tableau.
- **Call:**

```c
int32_t rm_pauli_apply_y(rm_pauli_tableau *t, size_t q, rm_pauli_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | `rm_pauli_tableau *` | none | The tableau. The call writes it. | A tableau that you own. Its field `n` is 1 to 16384; `bits` and `signs` point to storage of `rm_pauli_tableau_bits_len(n)` and `rm_pauli_tableau_signs_len(n)` words. |
| `q` | `size_t` | qubit index | The qubit, counted from 0. | less than `t->n` |
| `detail` | `rm_pauli_error_detail *` | none | Where to store error details. May be NULL. | NULL, or one exclusive and aligned struct |

- **Result:** `int32_t` status code. 0 is success. For any other value see [Errors](#errors). It updates the tableau `t` in place.
- **Errors:**

- Cause, from the rules of the library: `q` is not less than the number of qubits. Correct the argument that the status position names.
- `null_pointer` (6): a pointer that must not be NULL is NULL. The position names the argument. Give a valid pointer.
- `invalid_input` (1): a number is out of range, or output storage overlaps input storage. Check the limits in the table above.
- `invalid_input` (1) at the qubit argument: a qubit number is not less than `t->n`, or two qubit numbers are equal. Correct the number.

- **Example:**

```c
uint64_t tbits[4], tsigns[1];
rm_pauli_tableau t = {1, tbits, tsigns};
(void)rm_pauli_tableau_identity(&t, NULL);
int32_t c = rm_pauli_apply_y(&t, 0, NULL);
printf("%d ", (int)c);
show_tableau(&t);
```

Printed result:

```text
0 -X,-Z
```

- **Method:** It flips the sign of each row that has `X` or `Z` on qubit `q`.

### `apply_z`

**In plain words:** Adds the Pauli `Z` gate, the phase flip, to a tableau.
- **Call:**

```c
int32_t rm_pauli_apply_z(rm_pauli_tableau *t, size_t q, rm_pauli_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | `rm_pauli_tableau *` | none | The tableau. The call writes it. | A tableau that you own. Its field `n` is 1 to 16384; `bits` and `signs` point to storage of `rm_pauli_tableau_bits_len(n)` and `rm_pauli_tableau_signs_len(n)` words. |
| `q` | `size_t` | qubit index | The qubit, counted from 0. | less than `t->n` |
| `detail` | `rm_pauli_error_detail *` | none | Where to store error details. May be NULL. | NULL, or one exclusive and aligned struct |

- **Result:** `int32_t` status code. 0 is success. For any other value see [Errors](#errors). It updates the tableau `t` in place.
- **Errors:**

- Cause, from the rules of the library: `q` is not less than the number of qubits. Correct the argument that the status position names.
- `null_pointer` (6): a pointer that must not be NULL is NULL. The position names the argument. Give a valid pointer.
- `invalid_input` (1): a number is out of range, or output storage overlaps input storage. Check the limits in the table above.
- `invalid_input` (1) at the qubit argument: a qubit number is not less than `t->n`, or two qubit numbers are equal. Correct the number.

- **Example:**

```c
uint64_t tbits[4], tsigns[1];
rm_pauli_tableau t = {1, tbits, tsigns};
(void)rm_pauli_tableau_identity(&t, NULL);
int32_t c = rm_pauli_apply_z(&t, 0, NULL);
printf("%d ", (int)c);
show_tableau(&t);
```

Printed result:

```text
0 -X,+Z
```

- **Method:** It flips the sign of each row that has `X` or `Y` on qubit `q`.

### `apply_cx`

**In plain words:** Adds the controlled-NOT gate. It flips the target qubit when the control qubit is set.
- **Call:**

```c
int32_t rm_pauli_apply_cx(rm_pauli_tableau *t, size_t control, size_t target, rm_pauli_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | `rm_pauli_tableau *` | none | The tableau. The call writes it. | A tableau that you own. Its field `n` is 1 to 16384; `bits` and `signs` point to storage of `rm_pauli_tableau_bits_len(n)` and `rm_pauli_tableau_signs_len(n)` words. |
| `control` | `size_t` | qubit index | The control qubit, counted from 0. | less than `t->n`; not equal to the other qubit |
| `target` | `size_t` | qubit index | The target qubit, counted from 0. | less than `t->n`; not equal to the other qubit |
| `detail` | `rm_pauli_error_detail *` | none | Where to store error details. May be NULL. | NULL, or one exclusive and aligned struct |

- **Result:** `int32_t` status code. 0 is success. For any other value see [Errors](#errors). It updates the tableau `t` in place.
- **Errors:**

- Cause, from the rules of the library: a qubit number is too large, or `control` equals `target`. Correct the argument that the status position names.
- `null_pointer` (6): a pointer that must not be NULL is NULL. The position names the argument. Give a valid pointer.
- `invalid_input` (1): a number is out of range, or output storage overlaps input storage. Check the limits in the table above.
- `invalid_input` (1) at the qubit argument: a qubit number is not less than `t->n`, or two qubit numbers are equal. Correct the number.

- **Example:**

```c
uint64_t tbits[8], tsigns[1];
rm_pauli_tableau t = {2, tbits, tsigns};
(void)rm_pauli_tableau_identity(&t, NULL);
(void)rm_pauli_apply_h(&t, 0, NULL);
int32_t c = rm_pauli_apply_cx(&t, 0, 1, NULL);
printf("%d ", (int)c);
show_tableau(&t);
```

Printed result:

```text
0 +ZI,+IX,+XX,+ZZ
```

- **Method:** It updates the bits of both qubits in each row and flips the sign by the gate rule.

### `apply_cz`

**In plain words:** Adds the controlled-Z gate. It flips the phase when both qubits are set. The order of the two qubits does not matter.
- **Call:**

```c
int32_t rm_pauli_apply_cz(rm_pauli_tableau *t, size_t a, size_t b, rm_pauli_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | `rm_pauli_tableau *` | none | The tableau. The call writes it. | A tableau that you own. Its field `n` is 1 to 16384; `bits` and `signs` point to storage of `rm_pauli_tableau_bits_len(n)` and `rm_pauli_tableau_signs_len(n)` words. |
| `a` | `size_t` | qubit index | One of two qubits, counted from 0. | less than `t->n`; `a` is not equal to `b` |
| `b` | `size_t` | qubit index | One of two qubits, counted from 0. | less than `t->n`; `a` is not equal to `b` |
| `detail` | `rm_pauli_error_detail *` | none | Where to store error details. May be NULL. | NULL, or one exclusive and aligned struct |

- **Result:** `int32_t` status code. 0 is success. For any other value see [Errors](#errors). It updates the tableau `t` in place.
- **Errors:**

- Cause, from the rules of the library: a qubit number is too large, or `a` equals `b`. Correct the argument that the status position names.
- `null_pointer` (6): a pointer that must not be NULL is NULL. The position names the argument. Give a valid pointer.
- `invalid_input` (1): a number is out of range, or output storage overlaps input storage. Check the limits in the table above.
- `invalid_input` (1) at the qubit argument: a qubit number is not less than `t->n`, or two qubit numbers are equal. Correct the number.

- **Example:**

```c
uint64_t tbits[8], tsigns[1];
rm_pauli_tableau t = {2, tbits, tsigns};
(void)rm_pauli_tableau_identity(&t, NULL);
(void)rm_pauli_apply_h(&t, 0, NULL);
int32_t c = rm_pauli_apply_cz(&t, 0, 1, NULL);
printf("%d ", (int)c);
show_tableau(&t);
```

Printed result:

```text
0 +ZI,+ZX,+XZ,+IZ
```

- **Method:** It updates the bits of both qubits in each row and flips the sign by the gate rule.

### `apply_swap`

**In plain words:** Adds a swap of two qubits. Use it to move the contents of two qubits.
- **Call:**

```c
int32_t rm_pauli_apply_swap(rm_pauli_tableau *t, size_t a, size_t b, rm_pauli_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | `rm_pauli_tableau *` | none | The tableau. The call writes it. | A tableau that you own. Its field `n` is 1 to 16384; `bits` and `signs` point to storage of `rm_pauli_tableau_bits_len(n)` and `rm_pauli_tableau_signs_len(n)` words. |
| `a` | `size_t` | qubit index | One of two qubits, counted from 0. | less than `t->n`; `a` is not equal to `b` |
| `b` | `size_t` | qubit index | One of two qubits, counted from 0. | less than `t->n`; `a` is not equal to `b` |
| `detail` | `rm_pauli_error_detail *` | none | Where to store error details. May be NULL. | NULL, or one exclusive and aligned struct |

- **Result:** `int32_t` status code. 0 is success. For any other value see [Errors](#errors). It updates the tableau `t` in place.
- **Errors:**

- Cause, from the rules of the library: a qubit number is too large, or `a` equals `b`. Correct the argument that the status position names.
- `null_pointer` (6): a pointer that must not be NULL is NULL. The position names the argument. Give a valid pointer.
- `invalid_input` (1): a number is out of range, or output storage overlaps input storage. Check the limits in the table above.
- `invalid_input` (1) at the qubit argument: a qubit number is not less than `t->n`, or two qubit numbers are equal. Correct the number.

- **Example:**

```c
uint64_t tbits[8], tsigns[1];
rm_pauli_tableau t = {2, tbits, tsigns};
(void)rm_pauli_tableau_identity(&t, NULL);
(void)rm_pauli_apply_h(&t, 0, NULL);
int32_t c = rm_pauli_apply_swap(&t, 0, 1, NULL);
printf("%d ", (int)c);
show_tableau(&t);
```

Printed result:

```text
0 +IZ,+XI,+IX,+ZI
```

- **Method:** It swaps the bits of the two qubits in each row.

### `rm_pauli_tableau_identity`

**In plain words:** Fills a tableau with the identity operation, which changes no Pauli string. Use it as the start of a circuit.
- **Call:**

```c
int32_t rm_pauli_tableau_identity(rm_pauli_tableau *out, rm_pauli_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `out` | `rm_pauli_tableau *` | none | The tableau that receives the result. The call writes it. | A tableau that you own. Its field `n` is 1 to 16384; `bits` and `signs` point to storage of `rm_pauli_tableau_bits_len(n)` and `rm_pauli_tableau_signs_len(n)` words. |
| `detail` | `rm_pauli_error_detail *` | none | Where to store error details. May be NULL. | NULL, or one exclusive and aligned struct |

- **Result:** `int32_t` status code. 0 is success. For any other value see [Errors](#errors). It sets `out` to the identity operation.
- **Errors:**

- `null_pointer` (6): a pointer that must not be NULL is NULL. The position names the argument. Give a valid pointer.
- `invalid_input` (1): a number is out of range, or output storage overlaps input storage. Check the limits in the table above.

- **Example:**

```c
uint64_t bits[8], signs[1];
rm_pauli_tableau t = {2, bits, signs};
int32_t c = rm_pauli_tableau_identity(&t, NULL);
printf("%d ", (int)c);
show_tableau(&t);
```

Printed result:

```text
0 +XI,+IX,+ZI,+IZ
```

- **Method:** It sets row `j` to `X` on qubit `j` and row `n + j` to `Z` on qubit `j`, with all signs `+`.

### `is_symplectic`

**In plain words:** Tells you if the bits of a table can come from a real Clifford operation. Use it to check data that you read from a file or from a user.
- **Call:**

```c
int32_t rm_pauli_is_symplectic(size_t n, const uint64_t *bits, size_t bits_len, int32_t *out, rm_pauli_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `size_t` | qubits | Number of qubits. | 1 to 16384 |
| `bits` | `const uint64_t *` | words | The `bits` words of a tableau. | not NULL |
| `bits_len` | `size_t` | words | Number of words of the storage that you give. | at least the words that the text needs |
| `out` | `int32_t *` | none | Receives the value. | not NULL |
| `detail` | `rm_pauli_error_detail *` | none | Where to store error details. May be NULL. | NULL, or one exclusive and aligned struct |

- **Result:** `int32_t` status code. 0 is success. For any other value see [Errors](#errors). It writes 1 to `*out` when the bits are symplectic and 0 when they are not.
- **Errors:**

- Cause, from the rules of the library: `n` is out of range, a bit at or above `n` is set, or `bits` has the wrong length. Correct the argument that the status position names.
- `null_pointer` (6): a pointer that must not be NULL is NULL. The position names the argument. Give a valid pointer.
- `invalid_input` (1): a number is out of range, or output storage overlaps input storage. Check the limits in the table above.

- **Example:**

```c
uint64_t tbits[8], tsigns[1];
rm_pauli_tableau t = {2, tbits, tsigns};
(void)rm_pauli_tableau_identity(&t, NULL);
int32_t out = -1;
int32_t c = rm_pauli_is_symplectic(2, tbits, 8, &out, NULL);
printf("%d %d\n", (int)c, (int)out);
```

Printed result:

```text
0 1
```

- **Method:** It checks the commutation of each pair of rows with bit operations.

### `rm_pauli_tableau_row`

**In plain words:** Gives you one row of a tableau as a Pauli string. Row `j` is the image of `X` on qubit `j`; row `n + j` is the image of `Z` on qubit `j`.
- **Call:**

```c
int32_t rm_pauli_tableau_row(const rm_pauli_tableau *t, size_t r, rm_pauli_string *out, rm_pauli_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | `const rm_pauli_tableau *` | none | The tableau. Not changed. | A tableau that you own. Its field `n` is 1 to 16384; `bits` and `signs` point to storage of `rm_pauli_tableau_bits_len(n)` and `rm_pauli_tableau_signs_len(n)` words. |
| `r` | `size_t` | row index | Row number. | less than `2 * t->n` |
| `out` | `rm_pauli_string *` | none | The Pauli string that receives the result. The call writes it. | A Pauli string that you own. Its field `n` is 1 to 16384; `x` and `z` point to `rm_pauli_words(n)` words each. |
| `detail` | `rm_pauli_error_detail *` | none | Where to store error details. May be NULL. | NULL, or one exclusive and aligned struct |

- **Result:** `int32_t` status code. 0 is success. For any other value see [Errors](#errors). It sets `out` to row `r`.
- **Errors:**

- `null_pointer` (6): a pointer that must not be NULL is NULL. The position names the argument. Give a valid pointer.
- `invalid_input` (1): a number is out of range, or output storage overlaps input storage. Check the limits in the table above.

- **Example:**

```c
uint64_t tbits[8], tsigns[1];
rm_pauli_tableau t = {2, tbits, tsigns};
(void)rm_pauli_tableau_identity(&t, NULL);
(void)rm_pauli_apply_h(&t, 0, NULL);
(void)rm_pauli_apply_cx(&t, 0, 1, NULL);
uint64_t x[1], z[1];
rm_pauli_string row = {2, x, z, 0};
int32_t c = rm_pauli_tableau_row(&t, 1, &row, NULL);
printf("%d ", (int)c);
show(&row);
```

Printed result:

```text
0 +IX
```

- **Method:** It copies the `x` words, the `z` words and the sign of the row.

### `apply_gate`

**In plain words:** Adds one gate of any kind to a tableau. Use it when the gate comes from data.
- **Call:**

```c
int32_t rm_pauli_apply_gate(rm_pauli_tableau *t, const rm_pauli_gate *gate, rm_pauli_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | `rm_pauli_tableau *` | none | The tableau. The call writes it. | A tableau that you own. Its field `n` is 1 to 16384; `bits` and `signs` point to storage of `rm_pauli_tableau_bits_len(n)` and `rm_pauli_tableau_signs_len(n)` words. |
| `gate` | `const rm_pauli_gate *` | none | One gate: `kind` (code) and qubits `a` and `b`. | `kind` 0 to 8; qubits less than `t->n` |
| `detail` | `rm_pauli_error_detail *` | none | Where to store error details. May be NULL. | NULL, or one exclusive and aligned struct |

- **Result:** `int32_t` status code. 0 is success. For any other value see [Errors](#errors). It updates `t` with the gate.
- **Errors:**

- Cause, from the rules of the library: a qubit number is too large, or the two qubits of a two-qubit gate are equal (invalid input `gate`). Correct the argument that the status position names.
- `null_pointer` (6): a pointer that must not be NULL is NULL. The position names the argument. Give a valid pointer.
- `invalid_input` (1): a number is out of range, or output storage overlaps input storage. Check the limits in the table above.
- `invalid_input` (1) at the qubit argument: a qubit number is not less than `t->n`, or two qubit numbers are equal. Correct the number.

- **Example:**

```c
uint64_t tbits[8], tsigns[1];
rm_pauli_tableau t = {2, tbits, tsigns};
(void)rm_pauli_tableau_identity(&t, NULL);
rm_pauli_gate g = {RM_PAULI_GATE_H, 0, 0};
int32_t c = rm_pauli_apply_gate(&t, &g, NULL);
printf("%d ", (int)c);
show_tableau(&t);
```

Printed result:

```text
0 +ZI,+IX,+XI,+IZ
```

- **Method:** It checks the gate and calls the function for that gate.

### `apply_circuit`

**In plain words:** Adds a whole list of gates to a tableau. It checks all gates first, so a bad list changes nothing.
- **Call:**

```c
int32_t rm_pauli_apply_circuit(rm_pauli_tableau *t, const rm_pauli_gate *gates, size_t gates_len, rm_pauli_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | `rm_pauli_tableau *` | none | The tableau. The call writes it. | A tableau that you own. Its field `n` is 1 to 16384; `bits` and `signs` point to storage of `rm_pauli_tableau_bits_len(n)` and `rm_pauli_tableau_signs_len(n)` words. |
| `gates` | `const rm_pauli_gate *` | none | Array of gates (`rm_pauli_gate`). | not NULL when `gates_len` is above 0 |
| `gates_len` | `size_t` | gates | Number of gates in `gates`. | the size of `gates`; for an output, at least the count that the function needs |
| `detail` | `rm_pauli_error_detail *` | none | Where to store error details. May be NULL. | NULL, or one exclusive and aligned struct |

- **Result:** `int32_t` status code. 0 is success. For any other value see [Errors](#errors). It updates `t` with every gate in order. A bad gate stops the call. The gates before it stay applied.
- **Errors:**

- Cause, from the rules of the library: any gate has a qubit number that is too large or two equal qubits (invalid input `gate`); the tableau does not change. Correct the argument that the status position names.
- `null_pointer` (6): a pointer that must not be NULL is NULL. The position names the argument. Give a valid pointer.
- `invalid_input` (1): a number is out of range, or output storage overlaps input storage. Check the limits in the table above.
- `invalid_input` (1) at the qubit argument: a qubit number is not less than `t->n`, or two qubit numbers are equal. Correct the number.

- **Example:**

```c
uint64_t tbits[8], tsigns[1];
rm_pauli_tableau t = {2, tbits, tsigns};
(void)rm_pauli_tableau_identity(&t, NULL);
rm_pauli_gate g[2] = {{RM_PAULI_GATE_H, 0, 0}, {RM_PAULI_GATE_CX, 0, 1}};
int32_t c = rm_pauli_apply_circuit(&t, g, 2, NULL);
printf("%d ", (int)c);
show_tableau(&t);
```

Printed result:

```text
0 +ZI,+IX,+XX,+ZZ
```

- **Method:** It checks each gate and then applies them in order.

### `conjugate`

**In plain words:** Tells you what a Clifford operation does to a Pauli string. Use it to follow an error through a circuit.
- **Call:**

```c
int32_t rm_pauli_conjugate(const rm_pauli_tableau *t, const rm_pauli_string *p, rm_pauli_string *out, rm_pauli_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | `const rm_pauli_tableau *` | none | The tableau. Not changed. | A tableau that you own. Its field `n` is 1 to 16384; `bits` and `signs` point to storage of `rm_pauli_tableau_bits_len(n)` and `rm_pauli_tableau_signs_len(n)` words. |
| `p` | `const rm_pauli_string *` | none | The Pauli string. Not changed. | A Pauli string that you own. Its field `n` is 1 to 16384; `x` and `z` point to `rm_pauli_words(n)` words each. |
| `out` | `rm_pauli_string *` | none | The Pauli string that receives the result. The call writes it. | A Pauli string that you own. Its field `n` is 1 to 16384; `x` and `z` point to `rm_pauli_words(n)` words each. |
| `detail` | `rm_pauli_error_detail *` | none | Where to store error details. May be NULL. | NULL, or one exclusive and aligned struct |

- **Result:** `int32_t` status code. 0 is success. For any other value see [Errors](#errors). It sets `out` to the image of `p` under `t`.
- **Errors:**

- Cause, from the rules of the library: `p` or `out` has a different number of qubits than `t` (size mismatch); `out` does not change. Correct the argument that the status position names.
- `null_pointer` (6): a pointer that must not be NULL is NULL. The position names the argument. Give a valid pointer.
- `invalid_input` (1): a number is out of range, or output storage overlaps input storage. Check the limits in the table above.

- **Example:**

```c
uint64_t tbits[8], tsigns[1];
rm_pauli_tableau t = {2, tbits, tsigns};
(void)rm_pauli_tableau_identity(&t, NULL);
(void)rm_pauli_apply_h(&t, 0, NULL);
(void)rm_pauli_apply_cx(&t, 0, 1, NULL);
uint64_t px[1], pz[1];
rm_pauli_string p = {2, px, pz, 0};
(void)rm_pauli_parse_pauli("+XX", 3, &p, 1, NULL);
uint64_t rx[1], rz[1];
rm_pauli_string r = {2, rx, rz, 0};
int32_t c = rm_pauli_conjugate(&t, &p, &r, NULL);
printf("%d ", (int)c);
show(&r);
```

Printed result:

```text
0 +ZX
```

- **Method:** It multiplies the rows of the tableau that match the letters of `p`.

### `compose`

**In plain words:** Joins two Clifford operations into one. The first runs before the second. Use it to merge two circuits into one tableau.
- **Call:**

```c
int32_t rm_pauli_compose(const rm_pauli_tableau *first, const rm_pauli_tableau *second, rm_pauli_tableau *out, rm_pauli_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `first` | `const rm_pauli_tableau *` | none | The operation that runs first. Not changed. | A tableau that you own. Its field `n` is 1 to 16384; `bits` and `signs` point to storage of `rm_pauli_tableau_bits_len(n)` and `rm_pauli_tableau_signs_len(n)` words. |
| `second` | `const rm_pauli_tableau *` | none | The operation that runs second. Not changed. | A tableau that you own. Its field `n` is 1 to 16384; `bits` and `signs` point to storage of `rm_pauli_tableau_bits_len(n)` and `rm_pauli_tableau_signs_len(n)` words. |
| `out` | `rm_pauli_tableau *` | none | The tableau that receives the result. The call writes it. | A tableau that you own. Its field `n` is 1 to 16384; `bits` and `signs` point to storage of `rm_pauli_tableau_bits_len(n)` and `rm_pauli_tableau_signs_len(n)` words. |
| `detail` | `rm_pauli_error_detail *` | none | Where to store error details. May be NULL. | NULL, or one exclusive and aligned struct |

- **Result:** `int32_t` status code. 0 is success. For any other value see [Errors](#errors). It sets `out` to the operation "first, then second".
- **Errors:**

- Cause, from the rules of the library: `second` or `out` has a different number of qubits than `first` (size mismatch); `out` does not change. Correct the argument that the status position names.
- `null_pointer` (6): a pointer that must not be NULL is NULL. The position names the argument. Give a valid pointer.
- `invalid_input` (1): a number is out of range, or output storage overlaps input storage. Check the limits in the table above.

- **Example:**

```c
uint64_t tbits[8], tsigns[1];
rm_pauli_tableau t = {2, tbits, tsigns};
(void)rm_pauli_tableau_identity(&t, NULL);
(void)rm_pauli_apply_h(&t, 0, NULL);
(void)rm_pauli_apply_cx(&t, 0, 1, NULL);
uint64_t ubits[8], usigns[1];
rm_pauli_tableau u = {2, ubits, usigns};
(void)rm_pauli_tableau_identity(&u, NULL);
(void)rm_pauli_apply_s(&u, 1, NULL);
uint64_t obits[8], osigns[1];
rm_pauli_tableau o = {2, obits, osigns};
int32_t c = rm_pauli_compose(&t, &u, &o, NULL);
printf("%d ", (int)c);
show_tableau(&o);
```

Printed result:

```text
0 +ZI,+IY,+XY,+ZZ
```

- **Method:** It conjugates each row of `first` by `second`.

### `inverse`

**In plain words:** Gives the operation that undoes a Clifford operation. Use it to run a circuit backward.
- **Call:**

```c
int32_t rm_pauli_inverse(const rm_pauli_tableau *t, rm_pauli_tableau *out, rm_pauli_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | `const rm_pauli_tableau *` | none | The tableau. Not changed. | A tableau that you own. Its field `n` is 1 to 16384; `bits` and `signs` point to storage of `rm_pauli_tableau_bits_len(n)` and `rm_pauli_tableau_signs_len(n)` words. |
| `out` | `rm_pauli_tableau *` | none | The tableau that receives the result. The call writes it. | A tableau that you own. Its field `n` is 1 to 16384; `bits` and `signs` point to storage of `rm_pauli_tableau_bits_len(n)` and `rm_pauli_tableau_signs_len(n)` words. |
| `detail` | `rm_pauli_error_detail *` | none | Where to store error details. May be NULL. | NULL, or one exclusive and aligned struct |

- **Result:** `int32_t` status code. 0 is success. For any other value see [Errors](#errors). It sets `out` to the inverse operation.
- **Errors:**

- Cause, from the rules of the library: `out` has a different number of qubits than `t` (size mismatch); `out` does not change. Correct the argument that the status position names.
- `null_pointer` (6): a pointer that must not be NULL is NULL. The position names the argument. Give a valid pointer.
- `invalid_input` (1): a number is out of range, or output storage overlaps input storage. Check the limits in the table above.

- **Example:**

```c
uint64_t tbits[8], tsigns[1];
rm_pauli_tableau t = {2, tbits, tsigns};
(void)rm_pauli_tableau_identity(&t, NULL);
(void)rm_pauli_apply_h(&t, 0, NULL);
(void)rm_pauli_apply_cx(&t, 0, 1, NULL);
uint64_t obits[8], osigns[1];
rm_pauli_tableau o = {2, obits, osigns};
int32_t c = rm_pauli_inverse(&t, &o, NULL);
printf("%d ", (int)c);
show_tableau(&o);
```

Printed result:

```text
0 +ZX,+IX,+XI,+XZ
```

- **Method:** It transposes the symplectic bit matrix and fixes the signs.

### `random_clifford`

**In plain words:** Makes a random Clifford operation, where each possible operation is equally likely. Use it to test a program with random circuits.
- **Call:**

```c
int32_t rm_pauli_random_clifford(rm_pauli_tableau *out, rm_pauli_rng rng, void *ctx, rm_pauli_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `out` | `rm_pauli_tableau *` | none | The tableau that receives the result. The call writes it. | A tableau that you own. Its field `n` is 1 to 16384; `bits` and `signs` point to storage of `rm_pauli_tableau_bits_len(n)` and `rm_pauli_tableau_signs_len(n)` words. |
| `rng` | `rm_pauli_rng` | none | Callback `uint64_t (*)(void *ctx)` that gives a random word each call. | not NULL; must not unwind |
| `ctx` | `void *` | none | Pointer that goes to `rng` unchanged. | any pointer; may be NULL |
| `detail` | `rm_pauli_error_detail *` | none | Where to store error details. May be NULL. | NULL, or one exclusive and aligned struct |

- **Result:** `int32_t` status code. 0 is success. For any other value see [Errors](#errors). It sets `out` to a random Clifford operation.
- **Errors:**

- Cause, from the rules of the library: a row is still not allowed after 1000 draws (invalid input `rng`); then `out` is the identity. A good random source almost never does this. Correct the argument that the status position names.
- `null_pointer` (6): a pointer that must not be NULL is NULL. The position names the argument. Give a valid pointer.
- `invalid_input` (1): a number is out of range, or output storage overlaps input storage. Check the limits in the table above.

- **Example:**

```c
uint64_t bits[8], signs[1];
rm_pauli_tableau t = {2, bits, signs};
uint64_t seed = 12345;
int32_t c = rm_pauli_random_clifford(&t, next_word, &seed, NULL);
int32_t ok = -1;
(void)rm_pauli_is_symplectic(2, bits, 8, &ok, NULL);
printf("%d symplectic %d\n", (int)c, (int)ok);
```

Printed result:

```text
0 symplectic 1
```

- **Method:** It draws each row at random until it has the correct commutation with the rows before it.

### `synthesize`

**In plain words:** Builds a circuit of gates for a Clifford operation that you have as a tableau. Use it to turn a table into steps that a machine can run.
- **Call:**

```c
int32_t rm_pauli_synthesize(const rm_pauli_tableau *t, rm_pauli_tableau *work, rm_pauli_gate *gates, size_t gates_len, size_t *count, rm_pauli_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | `const rm_pauli_tableau *` | none | The tableau. Not changed. | A tableau that you own. Its field `n` is 1 to 16384; `bits` and `signs` point to storage of `rm_pauli_tableau_bits_len(n)` and `rm_pauli_tableau_signs_len(n)` words. |
| `work` | `rm_pauli_tableau *` | none | Scratch tableau that the call overwrites. The call writes it. | A tableau that you own. Its field `n` is 1 to 16384; `bits` and `signs` point to storage of `rm_pauli_tableau_bits_len(n)` and `rm_pauli_tableau_signs_len(n)` words. |
| `gates` | `rm_pauli_gate *` | none | Array of gates (`rm_pauli_gate`). | not NULL when `gates_len` is above 0 |
| `gates_len` | `size_t` | gates | Number of gates in `gates`. | the size of `gates`; for an output, at least the count that the function needs |
| `count` | `size_t *` | items | Receives the number of items written. | not NULL |
| `detail` | `rm_pauli_error_detail *` | none | Where to store error details. May be NULL. | NULL, or one exclusive and aligned struct |

- **Result:** `int32_t` status code. 0 is success. For any other value see [Errors](#errors). It writes the circuit to `gates` and the gate count to `*count`.
- **Errors:**

- Cause, from the rules of the library: `work` has a different number of qubits than `t` (size mismatch), or `gates` is too short (buffer too small); nothing is written. Correct the argument that the status position names.
- `null_pointer` (6): a pointer that must not be NULL is NULL. The position names the argument. Give a valid pointer.
- `invalid_input` (1): a number is out of range, or output storage overlaps input storage. Check the limits in the table above.

- **Example:**

```c
uint64_t tbits[8], tsigns[1];
rm_pauli_tableau t = {2, tbits, tsigns};
(void)rm_pauli_tableau_identity(&t, NULL);
(void)rm_pauli_apply_h(&t, 0, NULL);
(void)rm_pauli_apply_cx(&t, 0, 1, NULL);
uint64_t wbits[8], wsigns[1];
rm_pauli_tableau w = {2, wbits, wsigns};
rm_pauli_gate g[17];
size_t count = 0;
int32_t c = rm_pauli_synthesize(&t, &w, g, 17, &count, NULL);
printf("%d %zu gates, first kind %d\n", (int)c, count, (int)g[0].kind);
```

Printed result:

```text
0 4 gates, first kind 0
```

- **Method:** It clears the rows one qubit at a time with Hadamard, S, CX and swap gates, and it records each gate.

### `parse_pauli`

**In plain words:** Reads a Pauli string from text such as `-XZI`. Use it to take input from a file or a person.
- **Call:**

```c
int32_t rm_pauli_parse_pauli(const char *s, size_t s_len, rm_pauli_string *out, size_t words_len, rm_pauli_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `s` | `const char *` | text | The text to read. It needs no 0 byte; `s_len` gives its length. | not NULL |
| `s_len` | `size_t` | bytes | Length of `s`. | at most the real length of `s` |
| `out` | `rm_pauli_string *` | none | The Pauli string that receives the result. The call writes it. | A Pauli string that you own. Its field `n` is 1 to 16384; `x` and `z` point to `rm_pauli_words(n)` words each. |
| `words_len` | `size_t` | words | Number of words of the storage that you give. | at least the words that the text needs |
| `detail` | `rm_pauli_error_detail *` | none | Where to store error details. May be NULL. | NULL, or one exclusive and aligned struct |

- **Result:** `int32_t` status code. 0 is success. For any other value see [Errors](#errors). It sets `out` (fields `n`, `x`, `z`, `phase`) from the text.
- **Errors:**

- Cause, from the rules of the library: the text has a bad byte or no letter (parse error with the position), it has more than 16384 letters (invalid input `n`), or the storage is too short (buffer too small); nothing is written. Correct the argument that the status position names.
- `null_pointer` (6): a pointer that must not be NULL is NULL. The position names the argument. Give a valid pointer.
- `invalid_input` (1): a number is out of range, or output storage overlaps input storage. Check the limits in the table above.

- **Example:**

```c
uint64_t x[1], z[1];
rm_pauli_string p = {0, x, z, 0};
int32_t c = rm_pauli_parse_pauli("-iXZI", 5, &p, 1, NULL);
printf("%d n=%zu phase=%u\n", (int)c, p.n, (unsigned)p.phase);
```

Printed result:

```text
0 n=3 phase=3
```

- **Method:** It reads the sign and then sets the `x` and `z` bits for each letter.

### `write_pauli`

**In plain words:** Writes a Pauli string as text, such as `+iXYZI`. Use it to show a result or to save it.
- **Call:**

```c
int32_t rm_pauli_write_pauli(const rm_pauli_string *p, char *buf, size_t buf_len, size_t *len, rm_pauli_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `const rm_pauli_string *` | none | The Pauli string. Not changed. | A Pauli string that you own. Its field `n` is 1 to 16384; `x` and `z` point to `rm_pauli_words(n)` words each. |
| `buf` | `char *` | text | Buffer that receives the text and a final 0 byte. | not NULL; see `buf_len` |
| `buf_len` | `size_t` | bytes | Size of `buf`. | string: at least `n + 3`; tableau: at least `2 n (n + 2)` |
| `len` | `size_t *` | bytes | Receives the text length, without the 0 byte. | not NULL |
| `detail` | `rm_pauli_error_detail *` | none | Where to store error details. May be NULL. | NULL, or one exclusive and aligned struct |

- **Result:** `int32_t` status code. 0 is success. For any other value see [Errors](#errors). It writes the text and a 0 byte to `buf`. It writes the text length to `*len` (unit: bytes).
- **Errors:**

- `buffer_too_small` (5) at `buf_len`: `buf_len` is less than `n + 3`. Give a larger buffer.
- `null_pointer` (6): a pointer that must not be NULL is NULL. The position names the argument. Give a valid pointer.
- `invalid_input` (1): a number is out of range, or output storage overlaps input storage. Check the limits in the table above.

- **Example:**

```c
uint64_t px[1], pz[1];
rm_pauli_string p = {3, px, pz, 0};
(void)rm_pauli_parse_pauli("-iXZI", 5, &p, 1, NULL);
char text[16];
size_t len = 0;
int32_t c = rm_pauli_write_pauli(&p, text, sizeof text, &len, NULL);
printf("%d %zu %s\n", (int)c, len, text);
```

Printed result:

```text
0 5 -iXZI
```

- **Method:** It writes the sign from the phase and then one letter for each qubit.

### `parse_tableau`

**In plain words:** Reads a Clifford operation from text such as `+Z,+X`. Use it to load a saved operation.
- **Call:**

```c
int32_t rm_pauli_parse_tableau(const char *s, size_t s_len, rm_pauli_tableau *out, size_t bits_len, size_t signs_len, rm_pauli_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `s` | `const char *` | text | The text to read. It needs no 0 byte; `s_len` gives its length. | not NULL |
| `s_len` | `size_t` | bytes | Length of `s`. | at most the real length of `s` |
| `out` | `rm_pauli_tableau *` | none | The tableau that receives the result. The call writes it. | A tableau that you own. Its field `n` is 1 to 16384; `bits` and `signs` point to storage of `rm_pauli_tableau_bits_len(n)` and `rm_pauli_tableau_signs_len(n)` words. |
| `bits_len` | `size_t` | words | Number of words of the storage that you give. | at least the words that the text needs |
| `signs_len` | `size_t` | words | Number of words of the storage that you give. | at least the words that the text needs |
| `detail` | `rm_pauli_error_detail *` | none | Where to store error details. May be NULL. | NULL, or one exclusive and aligned struct |

- **Result:** `int32_t` status code. 0 is success. For any other value see [Errors](#errors). It sets `out` (fields `n`, `bits`, `signs`) from the text.
- **Errors:**

- Cause, from the rules of the library: the text is bad (parse error with the position), `n` is above 16384 (invalid input), the storage is too short (buffer too small), or the rows are not symplectic. Correct the argument that the status position names.
- `null_pointer` (6): a pointer that must not be NULL is NULL. The position names the argument. Give a valid pointer.
- `invalid_input` (1): a number is out of range, or output storage overlaps input storage. Check the limits in the table above.

- **Example:**

```c
uint64_t bits[8], signs[1];
rm_pauli_tableau t = {0, bits, signs};
int32_t c = rm_pauli_parse_tableau("+ZI,+IX,+XX,+ZZ", 15, &t, 8, 1, NULL);
printf("%d n=%zu\n", (int)c, t.n);
```

Printed result:

```text
0 n=2
```

- **Method:** It checks the whole text first, then sets the bits and signs, then checks the symplectic rule.

### `write_tableau`

**In plain words:** Writes a tableau as text. Use it to save or to show a Clifford operation.
- **Call:**

```c
int32_t rm_pauli_write_tableau(const rm_pauli_tableau *t, char *buf, size_t buf_len, size_t *len, rm_pauli_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | `const rm_pauli_tableau *` | none | The tableau. Not changed. | A tableau that you own. Its field `n` is 1 to 16384; `bits` and `signs` point to storage of `rm_pauli_tableau_bits_len(n)` and `rm_pauli_tableau_signs_len(n)` words. |
| `buf` | `char *` | text | Buffer that receives the text and a final 0 byte. | not NULL; see `buf_len` |
| `buf_len` | `size_t` | bytes | Size of `buf`. | string: at least `n + 3`; tableau: at least `2 n (n + 2)` |
| `len` | `size_t *` | bytes | Receives the text length, without the 0 byte. | not NULL |
| `detail` | `rm_pauli_error_detail *` | none | Where to store error details. May be NULL. | NULL, or one exclusive and aligned struct |

- **Result:** `int32_t` status code. 0 is success. For any other value see [Errors](#errors). It writes the rows, separated by commas, and a 0 byte to `buf`. It writes the text length to `*len` (unit: bytes).
- **Errors:**

- `buffer_too_small` (5) at `buf_len`: `buf_len` is less than `2 n (n + 2)`. Give a larger buffer.
- `null_pointer` (6): a pointer that must not be NULL is NULL. The position names the argument. Give a valid pointer.
- `invalid_input` (1): a number is out of range, or output storage overlaps input storage. Check the limits in the table above.

- **Example:**

```c
uint64_t tbits[8], tsigns[1];
rm_pauli_tableau t = {2, tbits, tsigns};
(void)rm_pauli_tableau_identity(&t, NULL);
(void)rm_pauli_apply_h(&t, 0, NULL);
(void)rm_pauli_apply_cx(&t, 0, 1, NULL);
char text[64];
size_t len = 0;
int32_t c = rm_pauli_write_tableau(&t, text, sizeof text, &len, NULL);
printf("%d %zu %s\n", (int)c, len, text);
```

Printed result:

```text
0 15 +ZI,+IX,+XX,+ZZ
```

- **Method:** It writes each row as a sign and letters.

### `rm_pauli_error_kind`

**In plain words:** Gives the error kind of a status code. The kind is the low byte of the code.
- **Call:**

```c
int32_t rm_pauli_error_kind(int32_t code);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `code` | `int32_t` | none | A status code from another call. | any `int32_t` |

- **Result:** `int32_t`: the kind (1 to 8), or 0 for code 0. It is no status code.
- **Errors:**

- None. This function cannot fail.

- **Example:**

```c
int32_t code = 513;
printf("%d\n", (int)rm_pauli_error_kind(code));
```

Printed result:

```text
1
```

- **Method:** It computes `code & 255`.

### `rm_pauli_error_kind_name`

**In plain words:** Gives the name of the error kind of a status code, as a fixed text such as `invalid_input`. Use it in a message.
- **Call:**

```c
const char *rm_pauli_error_kind_name(int32_t code);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `code` | `int32_t` | none | A status code from another call. | any `int32_t` |

- **Result:** `const char *`: a fixed text such as `invalid_input`. Do not free it.
- **Errors:**

- None. This function cannot fail.

- **Example:**

```c
int32_t code = 513;
puts(rm_pauli_error_kind_name(code));
```

Printed result:

```text
invalid_input
```

- **Method:** It looks up the kind in a fixed list of names.

### `rm_pauli_version`

**In plain words:** Gives the version of the library as a fixed text. Use it to check which build you use.
- **Call:**

```c
const char *rm_pauli_version(void);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| none | | | This function takes no argument. | |

- **Result:** `const char *`: the version, such as `0.1.2`. Do not free it.
- **Errors:**

- None. This function cannot fail.

- **Example:**

```c
puts(rm_pauli_version());
```

Printed result:

```text
0.1.2
```

- **Method:** It returns the version text of the package at build time.

### `rm_pauli_apply_sqrt_x`

**In plain words:** Adds the square root of the Pauli `X` gate to a tableau. Two of them make one `X` gate.
- **Call:**

```c
int32_t rm_pauli_apply_sqrt_x(rm_pauli_tableau *t, size_t q, rm_pauli_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | `rm_pauli_tableau *` | none | The tableau. The call writes it. | A tableau that you own. Its field `n` is 1 to 16384; `bits` and `signs` point to storage of `rm_pauli_tableau_bits_len(n)` and `rm_pauli_tableau_signs_len(n)` words. |
| `q` | `size_t` | qubit index | The qubit, counted from 0. | less than `t->n` |
| `detail` | `rm_pauli_error_detail *` | none | Where to store error details. May be NULL. | NULL, or one exclusive and aligned struct |

- **Result:** `int32_t` status code. 0 is success. For any other value see [Errors](#errors). It updates the tableau `t` in place.
- **Errors:**

- `null_pointer` (6): a pointer that must not be NULL is NULL. The position names the argument. Give a valid pointer.
- `invalid_input` (1): a number is out of range, or output storage overlaps input storage. Check the limits in the table above.
- `invalid_input` (1) at the qubit argument: a qubit number is not less than `t->n`, or two qubit numbers are equal. Correct the number.

- **Example:**

```c
uint64_t tbits[4], tsigns[1];
rm_pauli_tableau t = {1, tbits, tsigns};
(void)rm_pauli_tableau_identity(&t, NULL);
int32_t c = rm_pauli_apply_sqrt_x(&t, 0, NULL);
printf("%d ", (int)c);
show_tableau(&t);
```

Printed result:

```text
0 +X,-Y
```

- **Method:** It updates the bits and the sign of each row by the rule of the gate.

### `rm_pauli_apply_sqrt_x_dag`

**In plain words:** Adds the gate that undoes the square root of the Pauli `X` gate. Use it to take back the gate.
- **Call:**

```c
int32_t rm_pauli_apply_sqrt_x_dag(rm_pauli_tableau *t, size_t q, rm_pauli_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | `rm_pauli_tableau *` | none | The tableau. The call writes it. | A tableau that you own. Its field `n` is 1 to 16384; `bits` and `signs` point to storage of `rm_pauli_tableau_bits_len(n)` and `rm_pauli_tableau_signs_len(n)` words. |
| `q` | `size_t` | qubit index | The qubit, counted from 0. | less than `t->n` |
| `detail` | `rm_pauli_error_detail *` | none | Where to store error details. May be NULL. | NULL, or one exclusive and aligned struct |

- **Result:** `int32_t` status code. 0 is success. For any other value see [Errors](#errors). It updates the tableau `t` in place.
- **Errors:**

- `null_pointer` (6): a pointer that must not be NULL is NULL. The position names the argument. Give a valid pointer.
- `invalid_input` (1): a number is out of range, or output storage overlaps input storage. Check the limits in the table above.
- `invalid_input` (1) at the qubit argument: a qubit number is not less than `t->n`, or two qubit numbers are equal. Correct the number.

- **Example:**

```c
uint64_t tbits[4], tsigns[1];
rm_pauli_tableau t = {1, tbits, tsigns};
(void)rm_pauli_tableau_identity(&t, NULL);
int32_t c = rm_pauli_apply_sqrt_x_dag(&t, 0, NULL);
printf("%d ", (int)c);
show_tableau(&t);
```

Printed result:

```text
0 +X,+Y
```

- **Method:** It updates the bits and the sign of each row by the rule of the inverse gate.

### `rm_pauli_apply_sqrt_y`

**In plain words:** Adds the square root of the Pauli `Y` gate to a tableau. Two of them make one `Y` gate.
- **Call:**

```c
int32_t rm_pauli_apply_sqrt_y(rm_pauli_tableau *t, size_t q, rm_pauli_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | `rm_pauli_tableau *` | none | The tableau. The call writes it. | A tableau that you own. Its field `n` is 1 to 16384; `bits` and `signs` point to storage of `rm_pauli_tableau_bits_len(n)` and `rm_pauli_tableau_signs_len(n)` words. |
| `q` | `size_t` | qubit index | The qubit, counted from 0. | less than `t->n` |
| `detail` | `rm_pauli_error_detail *` | none | Where to store error details. May be NULL. | NULL, or one exclusive and aligned struct |

- **Result:** `int32_t` status code. 0 is success. For any other value see [Errors](#errors). It updates the tableau `t` in place.
- **Errors:**

- `null_pointer` (6): a pointer that must not be NULL is NULL. The position names the argument. Give a valid pointer.
- `invalid_input` (1): a number is out of range, or output storage overlaps input storage. Check the limits in the table above.
- `invalid_input` (1) at the qubit argument: a qubit number is not less than `t->n`, or two qubit numbers are equal. Correct the number.

- **Example:**

```c
uint64_t tbits[4], tsigns[1];
rm_pauli_tableau t = {1, tbits, tsigns};
(void)rm_pauli_tableau_identity(&t, NULL);
int32_t c = rm_pauli_apply_sqrt_y(&t, 0, NULL);
printf("%d ", (int)c);
show_tableau(&t);
```

Printed result:

```text
0 -Z,+X
```

- **Method:** It updates the bits and the sign of each row by the rule of the gate.

### `rm_pauli_apply_sqrt_y_dag`

**In plain words:** Adds the gate that undoes the square root of the Pauli `Y` gate. Use it to take back the gate.
- **Call:**

```c
int32_t rm_pauli_apply_sqrt_y_dag(rm_pauli_tableau *t, size_t q, rm_pauli_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | `rm_pauli_tableau *` | none | The tableau. The call writes it. | A tableau that you own. Its field `n` is 1 to 16384; `bits` and `signs` point to storage of `rm_pauli_tableau_bits_len(n)` and `rm_pauli_tableau_signs_len(n)` words. |
| `q` | `size_t` | qubit index | The qubit, counted from 0. | less than `t->n` |
| `detail` | `rm_pauli_error_detail *` | none | Where to store error details. May be NULL. | NULL, or one exclusive and aligned struct |

- **Result:** `int32_t` status code. 0 is success. For any other value see [Errors](#errors). It updates the tableau `t` in place.
- **Errors:**

- `null_pointer` (6): a pointer that must not be NULL is NULL. The position names the argument. Give a valid pointer.
- `invalid_input` (1): a number is out of range, or output storage overlaps input storage. Check the limits in the table above.
- `invalid_input` (1) at the qubit argument: a qubit number is not less than `t->n`, or two qubit numbers are equal. Correct the number.

- **Example:**

```c
uint64_t tbits[4], tsigns[1];
rm_pauli_tableau t = {1, tbits, tsigns};
(void)rm_pauli_tableau_identity(&t, NULL);
int32_t c = rm_pauli_apply_sqrt_y_dag(&t, 0, NULL);
printf("%d ", (int)c);
show_tableau(&t);
```

Printed result:

```text
0 +Z,-X
```

- **Method:** It updates the bits and the sign of each row by the rule of the inverse gate.

### `rm_pauli_conjugate_inverse`

**In plain words:** Gives the Pauli string that a Clifford operation turns into your string. It is the reverse of `conjugate`.
- **Call:**

```c
int32_t rm_pauli_conjugate_inverse(const rm_pauli_tableau *t, const rm_pauli_string *p, rm_pauli_string *out, uint64_t *work, size_t work_len, rm_pauli_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | `const rm_pauli_tableau *` | none | The tableau. Not changed. | A tableau that you own. Its field `n` is 1 to 16384; `bits` and `signs` point to storage of `rm_pauli_tableau_bits_len(n)` and `rm_pauli_tableau_signs_len(n)` words. |
| `p` | `const rm_pauli_string *` | none | The Pauli string. Not changed. | A Pauli string that you own. Its field `n` is 1 to 16384; `x` and `z` point to `rm_pauli_words(n)` words each. |
| `out` | `rm_pauli_string *` | none | The Pauli string that receives the result. The call writes it. | A Pauli string that you own. Its field `n` is 1 to 16384; `x` and `z` point to `rm_pauli_words(n)` words each. |
| `work` | `uint64_t *` | words | Scratch words. | at least `2 * rm_pauli_words(n)` |
| `work_len` | `size_t` | words | Size of `work`. | at least `2 * rm_pauli_words(n)` |
| `detail` | `rm_pauli_error_detail *` | none | Where to store error details. May be NULL. | NULL, or one exclusive and aligned struct |

- **Result:** `int32_t` status code. 0 is success. For any other value see [Errors](#errors). It sets `out` to the string that `t` maps to `p`.
- **Errors:**

- `null_pointer` (6): a pointer that must not be NULL is NULL. The position names the argument. Give a valid pointer.
- `invalid_input` (1): a number is out of range, or output storage overlaps input storage. Check the limits in the table above.

- **Example:**

```c
uint64_t tbits[8], tsigns[1];
rm_pauli_tableau t = {2, tbits, tsigns};
(void)rm_pauli_tableau_identity(&t, NULL);
(void)rm_pauli_apply_h(&t, 0, NULL);
(void)rm_pauli_apply_cx(&t, 0, 1, NULL);
uint64_t px[1], pz[1];
rm_pauli_string p = {2, px, pz, 0};
(void)rm_pauli_parse_pauli("+ZZ", 3, &p, 1, NULL);
uint64_t rx[1], rz[1];
rm_pauli_string r = {2, rx, rz, 0};
uint64_t work[2];
int32_t c = rm_pauli_conjugate_inverse(&t, &p, &r, work, 2, NULL);
printf("%d ", (int)c);
show(&r);
```

Printed result:

```text
0 +IZ
```

- **Method:** It applies the inverse of the operation to the string, with the `work` storage.

### `rm_pauli_random_pauli`

**In plain words:** Makes a random Pauli string, where each string and each phase is equally likely. Use it to test a program.
- **Call:**

```c
int32_t rm_pauli_random_pauli(rm_pauli_string *out, rm_pauli_rng rng, void *ctx, rm_pauli_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `out` | `rm_pauli_string *` | none | The Pauli string that receives the result. The call writes it. | A Pauli string that you own. Its field `n` is 1 to 16384; `x` and `z` point to `rm_pauli_words(n)` words each. |
| `rng` | `rm_pauli_rng` | none | Callback `uint64_t (*)(void *ctx)` that gives a random word each call. | not NULL; must not unwind |
| `ctx` | `void *` | none | Pointer that goes to `rng` unchanged. | any pointer; may be NULL |
| `detail` | `rm_pauli_error_detail *` | none | Where to store error details. May be NULL. | NULL, or one exclusive and aligned struct |

- **Result:** `int32_t` status code. 0 is success. For any other value see [Errors](#errors). It sets `out` to a random string.
- **Errors:**

- `null_pointer` (6): a pointer that must not be NULL is NULL. The position names the argument. Give a valid pointer.
- `invalid_input` (1): a number is out of range, or output storage overlaps input storage. Check the limits in the table above.

- **Example:**

```c
uint64_t x[1], z[1];
rm_pauli_string p = {3, x, z, 0};
uint64_t seed = 99;
int32_t c = rm_pauli_random_pauli(&p, next_word, &seed, NULL);
printf("%d phase %u ", (int)c, (unsigned)p.phase);
show(&p);
```

Printed result:

```text
0 phase 2 -XXY
```

- **Method:** It draws random words from `rng` and clears the unused bits.

### `rm_pauli_random_pauli_nonidentity`

**In plain words:** Makes a random Pauli string that is not the identity. Use it to test a program with random errors.
- **Call:**

```c
int32_t rm_pauli_random_pauli_nonidentity(rm_pauli_string *out, rm_pauli_rng rng, void *ctx, rm_pauli_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `out` | `rm_pauli_string *` | none | The Pauli string that receives the result. The call writes it. | A Pauli string that you own. Its field `n` is 1 to 16384; `x` and `z` point to `rm_pauli_words(n)` words each. |
| `rng` | `rm_pauli_rng` | none | Callback `uint64_t (*)(void *ctx)` that gives a random word each call. | not NULL; must not unwind |
| `ctx` | `void *` | none | Pointer that goes to `rng` unchanged. | any pointer; may be NULL |
| `detail` | `rm_pauli_error_detail *` | none | Where to store error details. May be NULL. | NULL, or one exclusive and aligned struct |

- **Result:** `int32_t` status code. 0 is success. For any other value see [Errors](#errors). It sets `out` to a random string that is not the identity.
- **Errors:**

- `null_pointer` (6): a pointer that must not be NULL is NULL. The position names the argument. Give a valid pointer.
- `invalid_input` (1): a number is out of range, or output storage overlaps input storage. Check the limits in the table above.

- **Example:**

```c
uint64_t x[1], z[1];
rm_pauli_string p = {3, x, z, 0};
uint64_t seed = 99;
int32_t c = rm_pauli_random_pauli_nonidentity(&p, next_word, &seed, NULL);
size_t w = 0;
(void)rm_pauli_weight(&p, &w, NULL);
printf("%d weight above 0: %d\n", (int)c, (int)(w > 0));
```

Printed result:

```text
0 weight above 0: 1
```

- **Method:** It draws a random string and draws again when the string is the identity.

### `rm_pauli_apply_cy`

**In plain words:** Adds the controlled-`Y` gate. It applies `Y` to the target qubit when the control qubit is set.
- **Call:**

```c
int32_t rm_pauli_apply_cy(rm_pauli_tableau *t, size_t control, size_t target, rm_pauli_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | `rm_pauli_tableau *` | none | The tableau. The call writes it. | A tableau that you own. Its field `n` is 1 to 16384; `bits` and `signs` point to storage of `rm_pauli_tableau_bits_len(n)` and `rm_pauli_tableau_signs_len(n)` words. |
| `control` | `size_t` | qubit index | The control qubit, counted from 0. | less than `t->n`; not equal to the other qubit |
| `target` | `size_t` | qubit index | The target qubit, counted from 0. | less than `t->n`; not equal to the other qubit |
| `detail` | `rm_pauli_error_detail *` | none | Where to store error details. May be NULL. | NULL, or one exclusive and aligned struct |

- **Result:** `int32_t` status code. 0 is success. For any other value see [Errors](#errors). It updates the tableau `t` in place.
- **Errors:**

- `null_pointer` (6): a pointer that must not be NULL is NULL. The position names the argument. Give a valid pointer.
- `invalid_input` (1): a number is out of range, or output storage overlaps input storage. Check the limits in the table above.
- `invalid_input` (1) at the qubit argument: a qubit number is not less than `t->n`, or two qubit numbers are equal. Correct the number.

- **Example:**

```c
uint64_t tbits[8], tsigns[1];
rm_pauli_tableau t = {2, tbits, tsigns};
(void)rm_pauli_tableau_identity(&t, NULL);
(void)rm_pauli_apply_h(&t, 0, NULL);
int32_t c = rm_pauli_apply_cy(&t, 0, 1, NULL);
printf("%d ", (int)c);
show_tableau(&t);
```

Printed result:

```text
0 +ZI,+ZX,+XY,+ZZ
```

- **Method:** It updates the bits of both qubits in each row and flips the sign by the gate rule.

### `rm_pauli_apply_iswap`

**In plain words:** Adds the iSWAP gate. It swaps two qubits and adds a phase of `i` when the qubits differ.
- **Call:**

```c
int32_t rm_pauli_apply_iswap(rm_pauli_tableau *t, size_t a, size_t b, rm_pauli_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | `rm_pauli_tableau *` | none | The tableau. The call writes it. | A tableau that you own. Its field `n` is 1 to 16384; `bits` and `signs` point to storage of `rm_pauli_tableau_bits_len(n)` and `rm_pauli_tableau_signs_len(n)` words. |
| `a` | `size_t` | qubit index | One of two qubits, counted from 0. | less than `t->n`; `a` is not equal to `b` |
| `b` | `size_t` | qubit index | One of two qubits, counted from 0. | less than `t->n`; `a` is not equal to `b` |
| `detail` | `rm_pauli_error_detail *` | none | Where to store error details. May be NULL. | NULL, or one exclusive and aligned struct |

- **Result:** `int32_t` status code. 0 is success. For any other value see [Errors](#errors). It updates the tableau `t` in place.
- **Errors:**

- `null_pointer` (6): a pointer that must not be NULL is NULL. The position names the argument. Give a valid pointer.
- `invalid_input` (1): a number is out of range, or output storage overlaps input storage. Check the limits in the table above.
- `invalid_input` (1) at the qubit argument: a qubit number is not less than `t->n`, or two qubit numbers are equal. Correct the number.

- **Example:**

```c
uint64_t tbits[8], tsigns[1];
rm_pauli_tableau t = {2, tbits, tsigns};
(void)rm_pauli_tableau_identity(&t, NULL);
(void)rm_pauli_apply_h(&t, 0, NULL);
int32_t c = rm_pauli_apply_iswap(&t, 0, 1, NULL);
printf("%d ", (int)c);
show_tableau(&t);
```

Printed result:

```text
0 +IZ,+YZ,+ZY,+ZI
```

- **Method:** It updates the bits of both qubits in each row and flips the sign by the gate rule.

### `rm_pauli_apply_iswap_dag`

**In plain words:** Adds the gate that undoes iSWAP.
- **Call:**

```c
int32_t rm_pauli_apply_iswap_dag(rm_pauli_tableau *t, size_t a, size_t b, rm_pauli_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | `rm_pauli_tableau *` | none | The tableau. The call writes it. | A tableau that you own. Its field `n` is 1 to 16384; `bits` and `signs` point to storage of `rm_pauli_tableau_bits_len(n)` and `rm_pauli_tableau_signs_len(n)` words. |
| `a` | `size_t` | qubit index | One of two qubits, counted from 0. | less than `t->n`; `a` is not equal to `b` |
| `b` | `size_t` | qubit index | One of two qubits, counted from 0. | less than `t->n`; `a` is not equal to `b` |
| `detail` | `rm_pauli_error_detail *` | none | Where to store error details. May be NULL. | NULL, or one exclusive and aligned struct |

- **Result:** `int32_t` status code. 0 is success. For any other value see [Errors](#errors). It updates the tableau `t` in place.
- **Errors:**

- `null_pointer` (6): a pointer that must not be NULL is NULL. The position names the argument. Give a valid pointer.
- `invalid_input` (1): a number is out of range, or output storage overlaps input storage. Check the limits in the table above.
- `invalid_input` (1) at the qubit argument: a qubit number is not less than `t->n`, or two qubit numbers are equal. Correct the number.

- **Example:**

```c
uint64_t tbits[8], tsigns[1];
rm_pauli_tableau t = {2, tbits, tsigns};
(void)rm_pauli_tableau_identity(&t, NULL);
(void)rm_pauli_apply_h(&t, 0, NULL);
int32_t c = rm_pauli_apply_iswap_dag(&t, 0, 1, NULL);
printf("%d ", (int)c);
show_tableau(&t);
```

Printed result:

```text
0 +IZ,-YZ,-ZY,+ZI
```

- **Method:** It updates the bits of both qubits in each row and flips the sign by the rule of the inverse gate.

### `rm_pauli_apply_sqrt_xx`

**In plain words:** Adds the two-qubit gate that is the square root of `XX`. The order of the two qubits does not matter.
- **Call:**

```c
int32_t rm_pauli_apply_sqrt_xx(rm_pauli_tableau *t, size_t a, size_t b, rm_pauli_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | `rm_pauli_tableau *` | none | The tableau. The call writes it. | A tableau that you own. Its field `n` is 1 to 16384; `bits` and `signs` point to storage of `rm_pauli_tableau_bits_len(n)` and `rm_pauli_tableau_signs_len(n)` words. |
| `a` | `size_t` | qubit index | One of two qubits, counted from 0. | less than `t->n`; `a` is not equal to `b` |
| `b` | `size_t` | qubit index | One of two qubits, counted from 0. | less than `t->n`; `a` is not equal to `b` |
| `detail` | `rm_pauli_error_detail *` | none | Where to store error details. May be NULL. | NULL, or one exclusive and aligned struct |

- **Result:** `int32_t` status code. 0 is success. For any other value see [Errors](#errors). It updates the tableau `t` in place.
- **Errors:**

- `null_pointer` (6): a pointer that must not be NULL is NULL. The position names the argument. Give a valid pointer.
- `invalid_input` (1): a number is out of range, or output storage overlaps input storage. Check the limits in the table above.
- `invalid_input` (1) at the qubit argument: a qubit number is not less than `t->n`, or two qubit numbers are equal. Correct the number.

- **Example:**

```c
uint64_t tbits[8], tsigns[1];
rm_pauli_tableau t = {2, tbits, tsigns};
(void)rm_pauli_tableau_identity(&t, NULL);
(void)rm_pauli_apply_h(&t, 0, NULL);
int32_t c = rm_pauli_apply_sqrt_xx(&t, 0, 1, NULL);
printf("%d ", (int)c);
show_tableau(&t);
```

Printed result:

```text
0 -YX,+IX,+XI,-XY
```

- **Method:** It updates the bits of both qubits in each row and flips the sign by the gate rule.

### `rm_pauli_apply_sqrt_xx_dag`

**In plain words:** Adds the gate that undoes the square root of `XX`. The order of the two qubits does not matter.
- **Call:**

```c
int32_t rm_pauli_apply_sqrt_xx_dag(rm_pauli_tableau *t, size_t a, size_t b, rm_pauli_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | `rm_pauli_tableau *` | none | The tableau. The call writes it. | A tableau that you own. Its field `n` is 1 to 16384; `bits` and `signs` point to storage of `rm_pauli_tableau_bits_len(n)` and `rm_pauli_tableau_signs_len(n)` words. |
| `a` | `size_t` | qubit index | One of two qubits, counted from 0. | less than `t->n`; `a` is not equal to `b` |
| `b` | `size_t` | qubit index | One of two qubits, counted from 0. | less than `t->n`; `a` is not equal to `b` |
| `detail` | `rm_pauli_error_detail *` | none | Where to store error details. May be NULL. | NULL, or one exclusive and aligned struct |

- **Result:** `int32_t` status code. 0 is success. For any other value see [Errors](#errors). It updates the tableau `t` in place.
- **Errors:**

- `null_pointer` (6): a pointer that must not be NULL is NULL. The position names the argument. Give a valid pointer.
- `invalid_input` (1): a number is out of range, or output storage overlaps input storage. Check the limits in the table above.
- `invalid_input` (1) at the qubit argument: a qubit number is not less than `t->n`, or two qubit numbers are equal. Correct the number.

- **Example:**

```c
uint64_t tbits[8], tsigns[1];
rm_pauli_tableau t = {2, tbits, tsigns};
(void)rm_pauli_tableau_identity(&t, NULL);
(void)rm_pauli_apply_h(&t, 0, NULL);
int32_t c = rm_pauli_apply_sqrt_xx_dag(&t, 0, 1, NULL);
printf("%d ", (int)c);
show_tableau(&t);
```

Printed result:

```text
0 +YX,+IX,+XI,+XY
```

- **Method:** It updates the bits of both qubits in each row and flips the sign by the rule of the inverse gate.

### `rm_pauli_apply_sqrt_yy`

**In plain words:** Adds the two-qubit gate that is the square root of `YY`. The order of the two qubits does not matter.
- **Call:**

```c
int32_t rm_pauli_apply_sqrt_yy(rm_pauli_tableau *t, size_t a, size_t b, rm_pauli_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | `rm_pauli_tableau *` | none | The tableau. The call writes it. | A tableau that you own. Its field `n` is 1 to 16384; `bits` and `signs` point to storage of `rm_pauli_tableau_bits_len(n)` and `rm_pauli_tableau_signs_len(n)` words. |
| `a` | `size_t` | qubit index | One of two qubits, counted from 0. | less than `t->n`; `a` is not equal to `b` |
| `b` | `size_t` | qubit index | One of two qubits, counted from 0. | less than `t->n`; `a` is not equal to `b` |
| `detail` | `rm_pauli_error_detail *` | none | Where to store error details. May be NULL. | NULL, or one exclusive and aligned struct |

- **Result:** `int32_t` status code. 0 is success. For any other value see [Errors](#errors). It updates the tableau `t` in place.
- **Errors:**

- `null_pointer` (6): a pointer that must not be NULL is NULL. The position names the argument. Give a valid pointer.
- `invalid_input` (1): a number is out of range, or output storage overlaps input storage. Check the limits in the table above.
- `invalid_input` (1) at the qubit argument: a qubit number is not less than `t->n`, or two qubit numbers are equal. Correct the number.

- **Example:**

```c
uint64_t tbits[8], tsigns[1];
rm_pauli_tableau t = {2, tbits, tsigns};
(void)rm_pauli_tableau_identity(&t, NULL);
(void)rm_pauli_apply_h(&t, 0, NULL);
int32_t c = rm_pauli_apply_sqrt_yy(&t, 0, 1, NULL);
printf("%d ", (int)c);
show_tableau(&t);
```

Printed result:

```text
0 +XY,-YZ,-ZY,+YX
```

- **Method:** It updates the bits of both qubits in each row and flips the sign by the gate rule.

### `rm_pauli_apply_sqrt_yy_dag`

**In plain words:** Adds the gate that undoes the square root of `YY`. The order of the two qubits does not matter.
- **Call:**

```c
int32_t rm_pauli_apply_sqrt_yy_dag(rm_pauli_tableau *t, size_t a, size_t b, rm_pauli_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | `rm_pauli_tableau *` | none | The tableau. The call writes it. | A tableau that you own. Its field `n` is 1 to 16384; `bits` and `signs` point to storage of `rm_pauli_tableau_bits_len(n)` and `rm_pauli_tableau_signs_len(n)` words. |
| `a` | `size_t` | qubit index | One of two qubits, counted from 0. | less than `t->n`; `a` is not equal to `b` |
| `b` | `size_t` | qubit index | One of two qubits, counted from 0. | less than `t->n`; `a` is not equal to `b` |
| `detail` | `rm_pauli_error_detail *` | none | Where to store error details. May be NULL. | NULL, or one exclusive and aligned struct |

- **Result:** `int32_t` status code. 0 is success. For any other value see [Errors](#errors). It updates the tableau `t` in place.
- **Errors:**

- `null_pointer` (6): a pointer that must not be NULL is NULL. The position names the argument. Give a valid pointer.
- `invalid_input` (1): a number is out of range, or output storage overlaps input storage. Check the limits in the table above.
- `invalid_input` (1) at the qubit argument: a qubit number is not less than `t->n`, or two qubit numbers are equal. Correct the number.

- **Example:**

```c
uint64_t tbits[8], tsigns[1];
rm_pauli_tableau t = {2, tbits, tsigns};
(void)rm_pauli_tableau_identity(&t, NULL);
(void)rm_pauli_apply_h(&t, 0, NULL);
int32_t c = rm_pauli_apply_sqrt_yy_dag(&t, 0, 1, NULL);
printf("%d ", (int)c);
show_tableau(&t);
```

Printed result:

```text
0 -XY,+YZ,+ZY,-YX
```

- **Method:** It updates the bits of both qubits in each row and flips the sign by the rule of the inverse gate.

### `rm_pauli_apply_sqrt_zz`

**In plain words:** Adds the two-qubit gate that is the square root of `ZZ`. The order of the two qubits does not matter.
- **Call:**

```c
int32_t rm_pauli_apply_sqrt_zz(rm_pauli_tableau *t, size_t a, size_t b, rm_pauli_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | `rm_pauli_tableau *` | none | The tableau. The call writes it. | A tableau that you own. Its field `n` is 1 to 16384; `bits` and `signs` point to storage of `rm_pauli_tableau_bits_len(n)` and `rm_pauli_tableau_signs_len(n)` words. |
| `a` | `size_t` | qubit index | One of two qubits, counted from 0. | less than `t->n`; `a` is not equal to `b` |
| `b` | `size_t` | qubit index | One of two qubits, counted from 0. | less than `t->n`; `a` is not equal to `b` |
| `detail` | `rm_pauli_error_detail *` | none | Where to store error details. May be NULL. | NULL, or one exclusive and aligned struct |

- **Result:** `int32_t` status code. 0 is success. For any other value see [Errors](#errors). It updates the tableau `t` in place.
- **Errors:**

- `null_pointer` (6): a pointer that must not be NULL is NULL. The position names the argument. Give a valid pointer.
- `invalid_input` (1): a number is out of range, or output storage overlaps input storage. Check the limits in the table above.
- `invalid_input` (1) at the qubit argument: a qubit number is not less than `t->n`, or two qubit numbers are equal. Correct the number.

- **Example:**

```c
uint64_t tbits[8], tsigns[1];
rm_pauli_tableau t = {2, tbits, tsigns};
(void)rm_pauli_tableau_identity(&t, NULL);
(void)rm_pauli_apply_h(&t, 0, NULL);
int32_t c = rm_pauli_apply_sqrt_zz(&t, 0, 1, NULL);
printf("%d ", (int)c);
show_tableau(&t);
```

Printed result:

```text
0 +ZI,+ZY,+YZ,+IZ
```

- **Method:** It updates the bits of both qubits in each row and flips the sign by the gate rule.

### `rm_pauli_apply_sqrt_zz_dag`

**In plain words:** Adds the gate that undoes the square root of `ZZ`. The order of the two qubits does not matter.
- **Call:**

```c
int32_t rm_pauli_apply_sqrt_zz_dag(rm_pauli_tableau *t, size_t a, size_t b, rm_pauli_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | `rm_pauli_tableau *` | none | The tableau. The call writes it. | A tableau that you own. Its field `n` is 1 to 16384; `bits` and `signs` point to storage of `rm_pauli_tableau_bits_len(n)` and `rm_pauli_tableau_signs_len(n)` words. |
| `a` | `size_t` | qubit index | One of two qubits, counted from 0. | less than `t->n`; `a` is not equal to `b` |
| `b` | `size_t` | qubit index | One of two qubits, counted from 0. | less than `t->n`; `a` is not equal to `b` |
| `detail` | `rm_pauli_error_detail *` | none | Where to store error details. May be NULL. | NULL, or one exclusive and aligned struct |

- **Result:** `int32_t` status code. 0 is success. For any other value see [Errors](#errors). It updates the tableau `t` in place.
- **Errors:**

- `null_pointer` (6): a pointer that must not be NULL is NULL. The position names the argument. Give a valid pointer.
- `invalid_input` (1): a number is out of range, or output storage overlaps input storage. Check the limits in the table above.
- `invalid_input` (1) at the qubit argument: a qubit number is not less than `t->n`, or two qubit numbers are equal. Correct the number.

- **Example:**

```c
uint64_t tbits[8], tsigns[1];
rm_pauli_tableau t = {2, tbits, tsigns};
(void)rm_pauli_tableau_identity(&t, NULL);
(void)rm_pauli_apply_h(&t, 0, NULL);
int32_t c = rm_pauli_apply_sqrt_zz_dag(&t, 0, 1, NULL);
printf("%d ", (int)c);
show_tableau(&t);
```

Printed result:

```text
0 +ZI,-ZY,-YZ,+IZ
```

- **Method:** It updates the bits of both qubits in each row and flips the sign by the rule of the inverse gate.

### `rm_pauli_pauli_to_z_bound`

**In plain words:** Tells you how many gates `rm_pauli_pauli_to_z_circuit` needs at most. Use it to size the gate buffer.
- **Call:**

```c
int32_t rm_pauli_pauli_to_z_bound(size_t n, size_t *out, rm_pauli_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `size_t` | qubits | Number of qubits. | 1 to 16384 |
| `out` | `size_t *` | gates | Receives the largest gate count. | not NULL |
| `detail` | `rm_pauli_error_detail *` | none | Where to store error details. May be NULL. | NULL, or one exclusive and aligned struct |

- **Result:** `int32_t` status code. 0 is success. For any other value see [Errors](#errors). It writes the largest gate count to `*out` (unit: gates).
- **Errors:**

- `null_pointer` (6): a pointer that must not be NULL is NULL. The position names the argument. Give a valid pointer.
- `invalid_input` (1): a number is out of range, or output storage overlaps input storage. Check the limits in the table above.

- **Example:**

```c
size_t out = 0;
int32_t c = rm_pauli_pauli_to_z_bound(70, &out, NULL);
printf("%d %zu\n", (int)c, out);
```

Printed result:

```text
0 210
```

- **Method:** It checks `n` and returns 3 times `n`.

### `rm_pauli_parse_pauli_sparse`

**In plain words:** Reads a Pauli string from text such as `-iX0*Y64`. Each term is a letter and a qubit number. Use it for strings with many `I` letters.
- **Call:**

```c
int32_t rm_pauli_parse_pauli_sparse(const char *s, size_t s_len, size_t n, rm_pauli_string *out, size_t words_len, rm_pauli_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `s` | `const char *` | text | The text to read. It needs no 0 byte; `s_len` gives its length. | not NULL |
| `s_len` | `size_t` | bytes | Length of `s`. | at most the real length of `s` |
| `n` | `size_t` | qubits | Number of qubits. | 1 to 16384 |
| `out` | `rm_pauli_string *` | none | The Pauli string that receives the result. The call writes it. | A Pauli string that you own. Its field `n` is 1 to 16384; `x` and `z` point to `rm_pauli_words(n)` words each. |
| `words_len` | `size_t` | words | Number of words of the storage that you give. | at least the words that the text needs |
| `detail` | `rm_pauli_error_detail *` | none | Where to store error details. May be NULL. | NULL, or one exclusive and aligned struct |

- **Result:** `int32_t` status code. 0 is success. For any other value see [Errors](#errors). It sets `out` from the text.
- **Errors:**

- `null_pointer` (6): a pointer that must not be NULL is NULL. The position names the argument. Give a valid pointer.
- `invalid_input` (1): a number is out of range, or output storage overlaps input storage. Check the limits in the table above.

- **Example:**

```c
uint64_t x[2], z[2];
rm_pauli_string p = {0, x, z, 0};
int32_t c = rm_pauli_parse_pauli_sparse("-iX0*Y64", 8, 65, &p, 2, NULL);
printf("%d n=%zu phase=%u x0=%llu\n", (int)c, p.n, (unsigned)p.phase, (unsigned long long)x[0]);
```

Printed result:

```text
0 n=65 phase=3 x0=1
```

- **Method:** It reads the sign, then sets the bits for each term, and it checks each qubit number against `n`.

### `rm_pauli_parse_pauli_reversed`

**In plain words:** Reads a Pauli string from text where the last letter is qubit 0, such as `iIZYX`. Use it for text from tools that write qubit 0 last.
- **Call:**

```c
int32_t rm_pauli_parse_pauli_reversed(const char *s, size_t s_len, rm_pauli_string *out, size_t words_len, rm_pauli_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `s` | `const char *` | text | The text to read. It needs no 0 byte; `s_len` gives its length. | not NULL |
| `s_len` | `size_t` | bytes | Length of `s`. | at most the real length of `s` |
| `out` | `rm_pauli_string *` | none | The Pauli string that receives the result. The call writes it. | A Pauli string that you own. Its field `n` is 1 to 16384; `x` and `z` point to `rm_pauli_words(n)` words each. |
| `words_len` | `size_t` | words | Number of words of the storage that you give. | at least the words that the text needs |
| `detail` | `rm_pauli_error_detail *` | none | Where to store error details. May be NULL. | NULL, or one exclusive and aligned struct |

- **Result:** `int32_t` status code. 0 is success. For any other value see [Errors](#errors). It sets `out` from the text.
- **Errors:**

- `null_pointer` (6): a pointer that must not be NULL is NULL. The position names the argument. Give a valid pointer.
- `invalid_input` (1): a number is out of range, or output storage overlaps input storage. Check the limits in the table above.

- **Example:**

```c
uint64_t x[1], z[1];
rm_pauli_string p = {0, x, z, 0};
int32_t c = rm_pauli_parse_pauli_reversed("iIZYX", 5, &p, 1, NULL);
printf("%d n=%zu ", (int)c, p.n);
show(&p);
```

Printed result:

```text
0 n=4 +iXYZI
```

- **Method:** It reads the sign and then the letters from the end of the text to the start.

### `rm_pauli_write_pauli_sparse`

**In plain words:** Writes a Pauli string as text such as `+iX0*Y2`. Only the letters that are not `I` appear.
- **Call:**

```c
int32_t rm_pauli_write_pauli_sparse(const rm_pauli_string *p, char *buf, size_t buf_len, size_t *len, rm_pauli_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `const rm_pauli_string *` | none | The Pauli string. Not changed. | A Pauli string that you own. Its field `n` is 1 to 16384; `x` and `z` point to `rm_pauli_words(n)` words each. |
| `buf` | `char *` | text | Buffer that receives the text and a final 0 byte. | not NULL; see `buf_len` |
| `buf_len` | `size_t` | bytes | Size of `buf`. | string: at least `n + 3`; tableau: at least `2 n (n + 2)` |
| `len` | `size_t *` | bytes | Receives the text length, without the 0 byte. | not NULL |
| `detail` | `rm_pauli_error_detail *` | none | Where to store error details. May be NULL. | NULL, or one exclusive and aligned struct |

- **Result:** `int32_t` status code. 0 is success. For any other value see [Errors](#errors). It writes the text and a 0 byte to `buf`. It writes the text length to `*len` (unit: bytes).
- **Errors:**

- `buffer_too_small` (5) at `buf_len`: the buffer is too small for the text and the 0 byte. Give a larger buffer.
- `null_pointer` (6): a pointer that must not be NULL is NULL. The position names the argument. Give a valid pointer.
- `invalid_input` (1): a number is out of range, or output storage overlaps input storage. Check the limits in the table above.

- **Example:**

```c
uint64_t px[1], pz[1];
rm_pauli_string p = {3, px, pz, 0};
(void)rm_pauli_parse_pauli("+iXIY", 5, &p, 1, NULL);
char text[32];
size_t len = 0;
int32_t c = rm_pauli_write_pauli_sparse(&p, text, sizeof text, &len, NULL);
printf("%d %s\n", (int)c, text);
```

Printed result:

```text
0 +iX0*Y2
```

- **Method:** It writes the sign and then one term for each qubit where the string is not `I`.

### `rm_pauli_write_pauli_reversed`

**In plain words:** Writes a Pauli string as text where the last letter is qubit 0. It is the reverse order of `rm_pauli_write_pauli`.
- **Call:**

```c
int32_t rm_pauli_write_pauli_reversed(const rm_pauli_string *p, char *buf, size_t buf_len, size_t *len, rm_pauli_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `const rm_pauli_string *` | none | The Pauli string. Not changed. | A Pauli string that you own. Its field `n` is 1 to 16384; `x` and `z` point to `rm_pauli_words(n)` words each. |
| `buf` | `char *` | text | Buffer that receives the text and a final 0 byte. | not NULL; see `buf_len` |
| `buf_len` | `size_t` | bytes | Size of `buf`. | string: at least `n + 3`; tableau: at least `2 n (n + 2)` |
| `len` | `size_t *` | bytes | Receives the text length, without the 0 byte. | not NULL |
| `detail` | `rm_pauli_error_detail *` | none | Where to store error details. May be NULL. | NULL, or one exclusive and aligned struct |

- **Result:** `int32_t` status code. 0 is success. For any other value see [Errors](#errors). It writes the text and a 0 byte to `buf`. It writes the text length to `*len` (unit: bytes).
- **Errors:**

- `buffer_too_small` (5) at `buf_len`: the buffer is too small for the text and the 0 byte. Give a larger buffer.
- `null_pointer` (6): a pointer that must not be NULL is NULL. The position names the argument. Give a valid pointer.
- `invalid_input` (1): a number is out of range, or output storage overlaps input storage. Check the limits in the table above.

- **Example:**

```c
uint64_t px[1], pz[1];
rm_pauli_string p = {3, px, pz, 0};
(void)rm_pauli_parse_pauli("+XYZ", 4, &p, 1, NULL);
char text[32];
size_t len = 0;
int32_t c = rm_pauli_write_pauli_reversed(&p, text, sizeof text, &len, NULL);
printf("%d %s\n", (int)c, text);
```

Printed result:

```text
0 +ZYX
```

- **Method:** It writes the sign and then the letters from the last qubit to qubit 0.

### `rm_pauli_invert_circuit`

**In plain words:** Writes the inverse of a circuit: the gates in reverse order, each one undone. Use it to undo a circuit.
- **Call:**

```c
int32_t rm_pauli_invert_circuit(size_t n, const rm_pauli_gate *gates, size_t gates_len, rm_pauli_gate *out, size_t out_len, rm_pauli_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `size_t` | qubits | Number of qubits. | 1 to 16384 |
| `gates` | `const rm_pauli_gate *` | none | Array of gates (`rm_pauli_gate`). | not NULL when `gates_len` is above 0 |
| `gates_len` | `size_t` | gates | Number of gates in `gates`. | the size of `gates`; for an output, at least the count that the function needs |
| `out` | `rm_pauli_gate *` | none | see the header | none |
| `out_len` | `size_t` | items | Size of `out`. | at least the weight of `p` |
| `detail` | `rm_pauli_error_detail *` | none | Where to store error details. May be NULL. | NULL, or one exclusive and aligned struct |

- **Result:** `int32_t` status code. 0 is success. For any other value see [Errors](#errors). It writes the inverse circuit to `out`.
- **Errors:**

- `null_pointer` (6): a pointer that must not be NULL is NULL. The position names the argument. Give a valid pointer.
- `invalid_input` (1): a number is out of range, or output storage overlaps input storage. Check the limits in the table above.

- **Example:**

```c
rm_pauli_gate g[2] = {{RM_PAULI_GATE_H, 0, 0}, {RM_PAULI_GATE_S, 0, 0}};
rm_pauli_gate out[2];
int32_t c = rm_pauli_invert_circuit(1, g, 2, out, 2, NULL);
printf("%d kinds %d %d\n", (int)c, (int)out[0].kind, (int)out[1].kind);
```

Printed result:

```text
0 kinds 2 0
```

- **Method:** It reads the gates from the end, replaces each gate with its inverse and writes them in order.

### `rm_pauli_cancel_inverse_pairs`

**In plain words:** Removes pairs of gates that undo each other, in place. Use it to make a circuit shorter.
- **Call:**

```c
int32_t rm_pauli_cancel_inverse_pairs(size_t n, rm_pauli_gate *gates, size_t gates_len, size_t *count, rm_pauli_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `size_t` | qubits | Number of qubits. | 1 to 16384 |
| `gates` | `rm_pauli_gate *` | none | Array of gates (`rm_pauli_gate`). | not NULL when `gates_len` is above 0 |
| `gates_len` | `size_t` | gates | Number of gates in `gates`. | the size of `gates`; for an output, at least the count that the function needs |
| `count` | `size_t *` | items | Receives the number of items written. | not NULL |
| `detail` | `rm_pauli_error_detail *` | none | Where to store error details. May be NULL. | NULL, or one exclusive and aligned struct |

- **Result:** `int32_t` status code. 0 is success. For any other value see [Errors](#errors). It rewrites `gates` in place and writes the new gate count to `*count`.
- **Errors:**

- `null_pointer` (6): a pointer that must not be NULL is NULL. The position names the argument. Give a valid pointer.
- `invalid_input` (1): a number is out of range, or output storage overlaps input storage. Check the limits in the table above.

- **Example:**

```c
rm_pauli_gate g[3] = {{RM_PAULI_GATE_H, 0, 0}, {RM_PAULI_GATE_S, 1, 0}, {RM_PAULI_GATE_H, 0, 0}};
size_t count = 0;
int32_t c = rm_pauli_cancel_inverse_pairs(2, g, 3, &count, NULL);
printf("%d count %zu kind %d\n", (int)c, count, (int)g[0].kind);
```

Printed result:

```text
0 count 1 kind 1
```

- **Method:** It scans the gates in order and drops two gates that undo each other when no gate between them touches the same qubit.

### `rm_pauli_propagate_pauli`

**In plain words:** Runs a Pauli string through a circuit, gate by gate. The string changes in place.
- **Call:**

```c
int32_t rm_pauli_propagate_pauli(const rm_pauli_gate *gates, size_t gates_len, rm_pauli_string *p, rm_pauli_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `gates` | `const rm_pauli_gate *` | none | Array of gates (`rm_pauli_gate`). | not NULL when `gates_len` is above 0 |
| `gates_len` | `size_t` | gates | Number of gates in `gates`. | the size of `gates`; for an output, at least the count that the function needs |
| `p` | `rm_pauli_string *` | none | The Pauli string. The call writes it. | A Pauli string that you own. Its field `n` is 1 to 16384; `x` and `z` point to `rm_pauli_words(n)` words each. |
| `detail` | `rm_pauli_error_detail *` | none | Where to store error details. May be NULL. | NULL, or one exclusive and aligned struct |

- **Result:** `int32_t` status code. 0 is success. For any other value see [Errors](#errors). It updates `p` in place.
- **Errors:**

- `null_pointer` (6): a pointer that must not be NULL is NULL. The position names the argument. Give a valid pointer.
- `invalid_input` (1): a number is out of range, or output storage overlaps input storage. Check the limits in the table above.

- **Example:**

```c
uint64_t px[1], pz[1];
rm_pauli_string p = {1, px, pz, 0};
(void)rm_pauli_parse_pauli("+X", 2, &p, 1, NULL);
rm_pauli_gate g = {RM_PAULI_GATE_H, 0, 0};
int32_t c = rm_pauli_propagate_pauli(&g, 1, &p, NULL);
printf("%d ", (int)c);
show(&p);
```

Printed result:

```text
0 +Z
```

- **Method:** It conjugates the string by each gate in time order.

### `rm_pauli_propagate_pauli_back`

**In plain words:** Runs a Pauli string backward through a circuit, from the last gate to the first. The string changes in place.
- **Call:**

```c
int32_t rm_pauli_propagate_pauli_back(const rm_pauli_gate *gates, size_t gates_len, rm_pauli_string *p, rm_pauli_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `gates` | `const rm_pauli_gate *` | none | Array of gates (`rm_pauli_gate`). | not NULL when `gates_len` is above 0 |
| `gates_len` | `size_t` | gates | Number of gates in `gates`. | the size of `gates`; for an output, at least the count that the function needs |
| `p` | `rm_pauli_string *` | none | The Pauli string. The call writes it. | A Pauli string that you own. Its field `n` is 1 to 16384; `x` and `z` point to `rm_pauli_words(n)` words each. |
| `detail` | `rm_pauli_error_detail *` | none | Where to store error details. May be NULL. | NULL, or one exclusive and aligned struct |

- **Result:** `int32_t` status code. 0 is success. For any other value see [Errors](#errors). It updates `p` in place.
- **Errors:**

- `null_pointer` (6): a pointer that must not be NULL is NULL. The position names the argument. Give a valid pointer.
- `invalid_input` (1): a number is out of range, or output storage overlaps input storage. Check the limits in the table above.

- **Example:**

```c
uint64_t px[1], pz[1];
rm_pauli_string p = {1, px, pz, 0};
(void)rm_pauli_parse_pauli("+Z", 2, &p, 1, NULL);
rm_pauli_gate g = {RM_PAULI_GATE_H, 0, 0};
int32_t c = rm_pauli_propagate_pauli_back(&g, 1, &p, NULL);
printf("%d ", (int)c);
show(&p);
```

Printed result:

```text
0 +X
```

- **Method:** It conjugates the string by the inverse of each gate, from the last gate to the first.

### `rm_pauli_pauli_to_z_circuit`

**In plain words:** Writes a circuit that turns a Pauli string into a single `Z` on one qubit. It also tells you which qubit that is.
- **Call:**

```c
int32_t rm_pauli_pauli_to_z_circuit(const rm_pauli_string *p, rm_pauli_gate *gates, size_t gates_len, size_t *count, size_t *target, rm_pauli_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `const rm_pauli_string *` | none | The Pauli string. Not changed. | A Pauli string that you own. Its field `n` is 1 to 16384; `x` and `z` point to `rm_pauli_words(n)` words each. |
| `gates` | `rm_pauli_gate *` | none | Array of gates (`rm_pauli_gate`). | not NULL when `gates_len` is above 0 |
| `gates_len` | `size_t` | gates | Number of gates in `gates`. | the size of `gates`; for an output, at least the count that the function needs |
| `count` | `size_t *` | items | Receives the number of items written. | not NULL |
| `target` | `size_t *` | qubit index | Receives the qubit that holds the `Z`. | not NULL |
| `detail` | `rm_pauli_error_detail *` | none | Where to store error details. May be NULL. | NULL, or one exclusive and aligned struct |

- **Result:** `int32_t` status code. 0 is success. For any other value see [Errors](#errors). It writes the circuit to `gates`, the gate count to `*count` and the qubit to `*target`.
- **Errors:**

- `null_pointer` (6): a pointer that must not be NULL is NULL. The position names the argument. Give a valid pointer.
- `invalid_input` (1): a number is out of range, or output storage overlaps input storage. Check the limits in the table above.

- **Example:**

```c
uint64_t px[1], pz[1];
rm_pauli_string p = {1, px, pz, 0};
(void)rm_pauli_parse_pauli("-Y", 2, &p, 1, NULL);
rm_pauli_gate g[3];
size_t count = 0, target = 9;
int32_t c = rm_pauli_pauli_to_z_circuit(&p, g, 3, &count, &target, NULL);
printf("%d gates %zu target %zu\n", (int)c, count, target);
```

Printed result:

```text
0 gates 3 target 0
```

- **Method:** It picks a qubit where the string is not `I` and adds gates that clear the other qubits onto it.

## Errors

A status code of 0 means success. Any other code is `kind + 256 * (position + 1)`:

- The **kind** is the low byte (`code & 255`). `rm_pauli_error_kind(code)` gives it. `rm_pauli_error_kind_name(code)` gives its name as a fixed text.
- The **position** is `(code >> 8) - 1`. Position 0 is the first argument of the call. A code that has only a kind (the high part is 0) means that no argument position applies. This happens when the cause is a name of the core library that is not a C argument, for example `gate` in `rm_pauli_apply_cx`, or the field `n` of a struct.

| Kind | Name | Macro | Meaning |
|---|---|---|---|
| 1 | `invalid_input` | `RM_PAULI_INVALID_INPUT` | A number is out of range, or the output storage overlaps the input storage. |
| 2 | `size_mismatch` | `RM_PAULI_SIZE_MISMATCH` | Your storage has the wrong length, or two objects have different numbers of qubits. |
| 3 | `not_symplectic` | `RM_PAULI_NOT_SYMPLECTIC` | The bits of a tableau do not obey the symplectic rule. |
| 4 | `parse` | `RM_PAULI_PARSE` | The text is not valid. The byte position is in `detail->index`. |
| 5 | `buffer_too_small` | `RM_PAULI_BUFFER_TOO_SMALL` | Your output buffer is too small. |
| 6 | `null_pointer` | `RM_PAULI_NULL_POINTER` | A pointer that must not be `NULL` is `NULL`, or a struct has a `NULL` array. |
| 7 | `panic` | `RM_PAULI_PANIC` | The library caught a panic. It happens only with the feature `std`. |
| 8 | `unknown_error` | `RM_PAULI_UNKNOWN_ERROR` | An error that the library cannot name. |

**How to read the error detail.** Give a pointer to a `rm_pauli_error_detail` struct as the last argument. Use one struct for each call in progress. It must not overlap another argument. The library writes the whole struct on each call: all zero on success. The struct has size 208. These are its fields:

| Field | Type | Offset | Meaning |
|---|---|---|---|
| `code` | `int32_t` | 0 | The same status code that the call returns. |
| `set` | `uint32_t` | 4 | A bit set that tells which fields below hold a value: `RM_PAULI_DETAIL_EXPECTED` (1), `_FOUND` (2), `_INDEX` (4), `_EXPECTED_VALUE` (8), `_FOUND_VALUE` (16). |
| `expected` | `uint64_t` | 8 | The size that the library needed. `size_mismatch` and `buffer_too_small` fill it. |
| `found` | `uint64_t` | 16 | The size that you gave. `size_mismatch` and `buffer_too_small` fill it. |
| `index` | `uint64_t` | 24 | The byte position of a `parse` error. |
| `expected_value` | `double` | 32 | Stays 0 in this library. |
| `found_value` | `double` | 40 | Stays 0 in this library. |
| `field` | `char[32]` | 48 | The name of the core input that failed, for example `q`. The code tells you the C argument. |
| `reason` | `char[128]` | 80 | A fixed text that tells the cause. |

A null array inside a struct gives the position of the struct and the name of the array in `field`.

**Panics and threads.** A panic is caught and gives kind 7 only with the feature `std`. The library has no state. Calls on separate storage from different threads are safe. Do not use one storage object from two threads at the same time. `rm_pauli_version()` returns the version as a static string.

## Number types

Every function in [the number-form index](number-forms.tsv)
(`docs/number-forms.tsv`) has the reason `no real number`. All form columns
are `-`. The C library therefore has no `_f32`, `_ratio` or `_i64` forms,
and no `rm_ratio` type. This applies to every indexed function, including
functions that take lists, structures or arrays. Those inputs already use
caller storage and exact bits or whole numbers.

There is no rounded ratio function to receive `2^53 + 1`, no denominator
parameter to set to zero, and no floating-point input or result to exceed the
range of `float`. These cases do not apply to this API. For a bit word,
`UINT64_C(9007199254740993)` keeps both set bits exactly. For example,
`rm_pauli_words(65, &out, NULL)` returns status 0 and sets `out` to 2.

C can silently convert an `int64_t` to `double` and lose bits above `2^53`.
The existing C calls take integer counts and bit words directly, so they need
no such conversion. If a future indexed function takes real numbers, its
`_i64` form must preserve the integer or return an error; `int32_t` inputs
fit in `int64_t` without loss. The header generator checks the index and
rejects a missing form instead of silently leaving it out.

| C type | Use |
|---|---|
| `size_t` | Qubit counts and indexes, lengths, word counts. |
| `uint64_t` | A word of bits. 64 qubits fit in one word. Qubit `q` is bit `q % 64` of word `q / 64`. Bits above the used range are 0. |
| `uint32_t` | The field `phase` of `rm_pauli_string`: the exponent of `i`, from 0 to 3. Phase 0 is `+`, 1 is `+i`, 2 is `-`, 3 is `-i`. |
| `int32_t` | Status codes, letter codes, gate codes and flag results. |
| `uint8_t` | The 0 or 1 result of `rm_pauli_symplectic_inner_product`. |
| `char` | Text. Write functions add a 0 byte. Read functions take a pointer and a length and need no 0 byte. |
| `double` | Only the two unused value fields of the error detail. The library does no floating point arithmetic. |

The structs hold your storage:

- `rm_pauli_string { size_t n; uint64_t *x; uint64_t *z; uint32_t phase; }`: `n` qubits. `x` and `z` hold `rm_pauli_words(n)` words each.
- `rm_pauli_tableau { size_t n; uint64_t *bits; uint64_t *signs; }`: `bits` holds `rm_pauli_tableau_bits_len(n)` words and `signs` holds `rm_pauli_tableau_signs_len(n)` words.
- `rm_pauli_gate { int32_t kind; size_t a; size_t b; }`: a gate kind and its qubits. Gates with one qubit use `a`. Gates with two qubits use `a` and `b`.

Letter codes: `RM_PAULI_LETTER_I` 0, `_X` 1, `_Y` 2, `_Z` 3. Gate codes: `RM_PAULI_GATE_H` 0, `_S` 1, `_S_DAG` 2, `_X` 3, `_Y` 4, `_Z` 5, `_CX` 6, `_CZ` 7, `_SWAP` 8. The largest number of qubits is `RM_PAULI_MAX_QUBITS` (16384).

Random sources have the type `uint64_t (*rm_pauli_rng)(void *ctx)`. The callback returns a random word. It must not unwind.

## Accuracy

The library uses only whole numbers and bits. It does no rounding. Each result is exact, and the largest error is 0.

The results were compared with three other methods: numpy matrices, exact sympy values and a bit-level model of the same operations. The comparisons are exact text comparisons with no tolerance. The C library has no formula of its own: a test checks that each C result has the same text as the result of the Rust library for the same input.

## Prebuilt archives

Prebuilt archives are on the releases page: <https://github.com/ricemath/ricemath-pauli/releases>.

Each archive is named `ricemath-pauli-capi-<version>-<target>.tar.gz`. On Windows, the name ends in `.zip`.

These targets are supported:

- `x86_64-unknown-linux-gnu`
- `aarch64-unknown-linux-gnu`
- `x86_64-apple-darwin`
- `aarch64-apple-darwin`
- `x86_64-pc-windows-msvc`
- `aarch64-pc-windows-msvc`

There are 10 archives. The normal archive for each target is built for the baseline processor. Use it unless you know that your processors have a higher level. The other archives are built for x86-64-v3 or x86-64-v4. They use no fused multiply-add, and a replay checked that they give the same bits as the normal archive.

| Archive | Processor | Use |
|---|---|---|
| `ricemath-pauli-capi-<version>-<target>` | baseline | Normal, recommended |
| `ricemath-pauli-capi-<version>-x86_64-unknown-linux-gnu-x86-64-v3` | x86-64-v3 | Linux, Haswell or newer |
| `ricemath-pauli-capi-<version>-x86_64-unknown-linux-gnu-x86-64-v4` | x86-64-v4 | Linux, with AVX-512 |
| `ricemath-pauli-capi-<version>-x86_64-pc-windows-msvc-x86-64-v3` | x86-64-v3 | Windows, Haswell or newer |
| `ricemath-pauli-capi-<version>-x86_64-pc-windows-msvc-x86-64-v4` | x86-64-v4 | Windows, with AVX-512 |

To see the level of a Linux processor, run `/lib64/ld-linux-x86-64.so.2 --help`. The list at the end names the levels that your processor supports. A program stops on a processor below the level of its archive. If a release text says that a level was "built and not run", the release runner had no such processor, and that archive was not tested.

Each archive holds `include/ricemath_pauli.h`, the shared and static libraries in `lib/`, and the license files.

The shared library does not name its build folder. On Linux its SONAME is `libricemath_pauli_capi.so`; on macOS its install name is `@rpath/libricemath_pauli_capi.dylib`. A program finds the library through the rpath it was linked with, or through a standard folder of the system.

Each release has a file named `SHA256SUMS.txt`. Download it with the archives. Then verify the archives:

```sh
sha256sum -c SHA256SUMS.txt
```

## Release notes

Newest first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-pauli/blob/main/CHANGELOG.md).

### Unreleased

- C library `capi/`: a static and a shared library with a generated header, `capi/include/ricemath_pauli.h`. Every function works on storage that you own. It is in this repository and in no package registry. Build it from a checkout.
- The page lists the five error kinds of the core library and the kinds that only the C library adds.

## Help

If something does not work, or the text is not clear, open an issue: [github.com/ricemath/ricemath-pauli/issues](https://github.com/ricemath/ricemath-pauli/issues).

## Technical notes

These notes are for people who work on the library.

The C library `capi/` is a thin layer over the Rust crate. It has no formula of its own: each result has the words of the Rust result. It holds no state and does no allocation. The header is generated by `python3 -I tools/gen_capi.py` and the gate checks it.

**Layout of the tableau.** The tableau has `2 n` rows. Row `j` is the image of `X_j`. Row `n + j` is the image of `Z_j`. Each row has `2 W` words (`W = words(n)`): first the `x` words, then the `z` words. Row `r` starts at word `2 W r`. `signs` has one bit for each row: bit `r % 64` of word `r / 64`. `rm_pauli_synthesis_bound(n)` gives the number of gates for `rm_pauli_synthesize`.

**Text and buffers.** A buffer needs `n + 3` bytes for a Pauli string and `2 n (n + 2)` bytes for a tableau, including the 0 byte. A smaller buffer gives `buffer_too_small`.

**Work storage.** `rm_pauli_conjugate_inverse` needs a `work` array of at least `2 * words(n)` words.

**Core error mapping.**

| Rust variant | Kind | Status name |
|---|---|---|
| `InvalidInput` | 1 | `invalid_input` |
| `SizeMismatch` | 2 | `size_mismatch` |
| `NotSymplectic` | 3 | `not_symplectic` |
| `Parse` | 4 | `parse` |
| `BufferTooSmall` | 5 | `buffer_too_small` |

The kinds 6, 7 and 8 exist only in the C library.

**Checks.** The gate builds `capi/examples/example.c` with the static and the shared library and compares its output with the block in Quick start. The test `capi/tests/doc_examples.rs` compiles each example of this page, runs it and compares its output with the block after it.

## Stabilizer states and measurement

A state is a tableau (`rm_pauli_tableau`): rows `0..n` are destabilizers and rows `n..2n` stabilizers. The caller
gives all memory. A measurement writes `outcome` (1 is the eigenvalue -1) and `random` (1 when the outcome was
random) as `int32_t`. `random_bit` is the outcome when it is random. `work` needs `rm_pauli_state_work_len(n)`
words. The library has no floating point here, so there is no `float` version and the tests compare exactly.
The tests `capi/tests/state_replay.rs` replay `tests/data/state_measure.tsv`.

| Function | What it does |
| --- | --- |
| `rm_pauli_state_work_len`, `rm_pauli_canonical_rows_len` | Storage sizes in words. |
| `rm_pauli_zero_state` | Set the state to `\|0...0>`. |
| `rm_pauli_state_apply_gate`, `rm_pauli_state_apply_circuit` | Run gates on the state. |
| `rm_pauli_measure_z`, `rm_pauli_measure_pauli` | Measure qubit `q` in Z, or a Pauli string with phase 0 or 2. |
| `rm_pauli_expectation` | 1, -1, or 0 when the outcome is random; the state does not change. |
| `rm_pauli_reset_z` | Measure, then flip to `\|0>` when the outcome is -1. |
| `rm_pauli_stabilizer_canonical_form` | Write the unique canonical rows and signs. |
| `rm_pauli_states_equal` | `out` is 1 when two states are equal. |

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-pauli/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-pauli/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
