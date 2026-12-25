# ricemath-pauli for COBOL

**Languages:** [Rust](https://github.com/ricemath/ricemath-pauli/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-pauli/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-pauli/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-pauli/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-pauli/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-pauli/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-pauli/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-pauli/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-pauli/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-pauli/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-pauli/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-pauli/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-pauli/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-pauli/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-pauli/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-pauli/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-pauli/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-pauli/blob/main/docs/pages/under-construction.md#vb)

## What the library does

This library helps you work with Pauli strings and Clifford operations, the building blocks of quantum error correction.
It gives exact answers with whole numbers and bits, so there are no rounding errors.
You use it from GnuCOBOL 3 or later. You call the C functions with `CALL "rm_pauli_..."` and use the copybooks of `cobol/copy`.

A Pauli string is the group item of `RMPAULI.cpy`. A tableau is the group item of `RMTABLE.cpy`. You own the tables: ask `rm_pauli_words`, `rm_pauli_tableau_bits_len` and `rm_pauli_tableau_signs_len` how long they must be.
Qubits are counted from 0. Each function returns a status in `RETURNING`: 0 is success.

## How to install

You need GnuCOBOL 3 or later (`cobc`) and Rust with Cargo. Run these commands in a shell:

```sh
git clone https://github.com/ricemath/ricemath-pauli
cd ricemath-pauli
cargo build --release -p ricemath-pauli-capi
cobc -x -static -I cobol/copy -o example cobol/example/example.cob \
  target/release/libricemath_pauli_capi.a -ldl -lpthread -lm
./example
```

## Example

```cobol
>>SOURCE FREE
*> Example: pull the Pauli string +Y back through the tableau of the Hadamard gate with conjugate_inverse.
IDENTIFICATION DIVISION.
PROGRAM-ID. EXAMPLE.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 TAB-SRC PIC X(5) VALUE "+Z,+X".
01 PAU-SRC PIC X(2) VALUE "+Y".
01 TAB-LEN BINARY-C-LONG UNSIGNED VALUE 5.
01 PAU-LEN BINARY-C-LONG UNSIGNED VALUE 2.
01 N BINARY-C-LONG UNSIGNED VALUE 1.
01 BL BINARY-C-LONG UNSIGNED.
01 SL BINARY-C-LONG UNSIGNED.
01 W BINARY-C-LONG UNSIGNED.
01 T.
   COPY RMTABLE.
01 P.
   COPY RMPAULI.
01 O.
   COPY RMPAULI.
01 BITS BINARY-C-LONG UNSIGNED OCCURS 4.
01 SIGNS BINARY-C-LONG UNSIGNED OCCURS 1.
01 PX BINARY-C-LONG UNSIGNED OCCURS 1.
01 PZ BINARY-C-LONG UNSIGNED OCCURS 1.
01 OX BINARY-C-LONG UNSIGNED OCCURS 1.
01 OZ BINARY-C-LONG UNSIGNED OCCURS 1.
01 WRK BINARY-C-LONG UNSIGNED OCCURS 2.
01 WRK-LEN BINARY-C-LONG UNSIGNED VALUE 2.
01 OUTBUF PIC X(32).
01 OUTCAP BINARY-C-LONG UNSIGNED VALUE 32.
01 RL BINARY-C-LONG UNSIGNED.
01 RC BINARY-LONG.
01 NULLPTR USAGE POINTER VALUE NULL.
PROCEDURE DIVISION.
MAIN.
    CALL "rm_pauli_tableau_bits_len" USING BY VALUE N BY REFERENCE BL BY VALUE NULLPTR RETURNING RC
    CALL "rm_pauli_tableau_signs_len" USING BY VALUE N BY REFERENCE SL BY VALUE NULLPTR RETURNING RC
    CALL "rm_pauli_words" USING BY VALUE N BY REFERENCE W BY VALUE NULLPTR RETURNING RC
    MOVE 0 TO BITS(1) BITS(2) BITS(3) BITS(4) SIGNS(1) PX(1) PZ(1) OX(1) OZ(1) WRK(1) WRK(2)
    SET RM-TB-BITS OF T TO ADDRESS OF BITS(1)
    SET RM-TB-SIGNS OF T TO ADDRESS OF SIGNS(1)
    CALL "rm_pauli_parse_tableau" USING BY REFERENCE TAB-SRC BY VALUE TAB-LEN
        BY REFERENCE T BY VALUE BL BY VALUE SL BY VALUE NULLPTR RETURNING RC
    IF RC NOT = 0 DISPLAY "tableau error " RC STOP RUN RETURNING 1 END-IF
    SET RM-PS-X OF P TO ADDRESS OF PX(1)
    SET RM-PS-Z OF P TO ADDRESS OF PZ(1)
    CALL "rm_pauli_parse_pauli" USING BY REFERENCE PAU-SRC BY VALUE PAU-LEN
        BY REFERENCE P BY VALUE W BY VALUE NULLPTR RETURNING RC
    IF RC NOT = 0 DISPLAY "pauli error " RC STOP RUN RETURNING 1 END-IF
    MOVE RM-PS-N OF P TO RM-PS-N OF O
    SET RM-PS-X OF O TO ADDRESS OF OX(1)
    SET RM-PS-Z OF O TO ADDRESS OF OZ(1)
    CALL "rm_pauli_conjugate_inverse" USING BY REFERENCE T BY REFERENCE P
        BY REFERENCE O BY REFERENCE WRK(1) BY VALUE WRK-LEN BY VALUE NULLPTR RETURNING RC
    IF RC NOT = 0 DISPLAY "conjugate_inverse error " RC STOP RUN RETURNING 1 END-IF
    CALL "rm_pauli_write_pauli" USING BY REFERENCE O BY REFERENCE OUTBUF
        BY VALUE OUTCAP BY REFERENCE RL BY VALUE NULLPTR RETURNING RC
    IF RC NOT = 0 DISPLAY "write error " RC STOP RUN RETURNING 1 END-IF
    DISPLAY "conjugate_inverse(H, +Y) = " OUTBUF(1:RL)
    STOP RUN RETURNING 0.
```

Output:

```text
conjugate_inverse(H, +Y) = -Y
```

## How to read an error

A function that the library rejects returns a status that is not 0 and writes no result. Your program goes on. Pass a `RMDETAIL.cpy` group by reference as the last argument to learn more, or `BY VALUE NULLPTR` when you need no detail. `rm_pauli_error_kind` gives the kind: 1 invalid_input, 2 size_mismatch, 3 not_symplectic, 4 parse, 5 buffer_too_small, 6 null_pointer, 7 panic, 8 unknown_error.

```cobol
>>SOURCE FREE
IDENTIFICATION DIVISION.
PROGRAM-ID. ERR.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 SRC PIC X(2) VALUE "+Q".
01 SRC-LEN BINARY-C-LONG UNSIGNED VALUE 2.
01 W BINARY-C-LONG UNSIGNED VALUE 1.
01 P.
   COPY RMPAULI.
01 PX BINARY-C-LONG UNSIGNED OCCURS 1.
01 PZ BINARY-C-LONG UNSIGNED OCCURS 1.
01 RC BINARY-LONG.
01 KIND BINARY-LONG.
01 KSHOW PIC 9.
01 NULLPTR USAGE POINTER VALUE NULL.
PROCEDURE DIVISION.
MAIN.
    MOVE 0 TO PX(1) PZ(1)
    SET RM-PS-X OF P TO ADDRESS OF PX(1)
    SET RM-PS-Z OF P TO ADDRESS OF PZ(1)
    CALL "rm_pauli_parse_pauli" USING BY REFERENCE SRC BY VALUE SRC-LEN
        BY REFERENCE P BY VALUE W BY VALUE NULLPTR RETURNING RC
    CALL "rm_pauli_error_kind" USING BY VALUE RC RETURNING KIND
    MOVE KIND TO KSHOW
    DISPLAY "status is not 0: kind = " KSHOW
    STOP RUN RETURNING 0.
```

Output:

```text
status is not 0: kind = 4
```

## Types

Use `BINARY-C-LONG UNSIGNED` for sizes and words, `BINARY-LONG` for status codes. A callback for a random function is a COBOL program entry that does not stop the run.

## Functions

### words

**In plain words:** Tells you how many 64-bit blocks you need to hold one bit for each of `n` qubits. Use it before you make storage for a Pauli string.
**Call:** `CALL "rm_pauli_words" USING n out NULLPTR RETURNING RC`; pass sizes BY VALUE and groups or tables BY REFERENCE. **Inputs:** `n`, `out`; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `size_t n, size_t *out`.

### tableau_bits_len

**In plain words:** Tells you how long the `bits` storage of a tableau must be. Use it before you make a tableau.
**Call:** `CALL "rm_pauli_tableau_bits_len" USING n out NULLPTR RETURNING RC`; pass sizes BY VALUE and groups or tables BY REFERENCE. **Inputs:** `n`, `out`; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `size_t n, size_t *out`.

### tableau_signs_len

**In plain words:** Tells you how long the `signs` storage of a tableau must be. There is one sign for each of the `2n` rows.
**Call:** `CALL "rm_pauli_tableau_signs_len" USING n out NULLPTR RETURNING RC`; pass sizes BY VALUE and groups or tables BY REFERENCE. **Inputs:** `n`, `out`; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `size_t n, size_t *out`.

### synthesis_bound

**In plain words:** Tells you how many gates you must make room for before you ask for a circuit. It is an upper limit.
**Call:** `CALL "rm_pauli_synthesis_bound" USING n out NULLPTR RETURNING RC`; pass sizes BY VALUE and groups or tables BY REFERENCE. **Inputs:** `n`, `out`; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `size_t n, size_t *out`.

### identity

**In plain words:** Calls the C function `rm_pauli_identity`. See the [C page](https://github.com/ricemath/ricemath-pauli/blob/main/docs/c-api.md).
**Call:** `CALL "rm_pauli_identity" USING out NULLPTR RETURNING RC`; pass sizes BY VALUE and groups or tables BY REFERENCE. **Inputs:** `out`; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `rm_pauli_string *out`.

### letter

**In plain words:** Gives the letter of one qubit.
**Call:** `CALL "rm_pauli_letter" USING p q out NULLPTR RETURNING RC`; pass sizes BY VALUE and groups or tables BY REFERENCE. **Inputs:** `p`, `q`, `out`; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `const rm_pauli_string *p, size_t q, int32_t *out`.

### set_letter

**In plain words:** Changes the letter of one qubit.
**Call:** `CALL "rm_pauli_set_letter" USING p q letter NULLPTR RETURNING RC`; pass sizes BY VALUE and groups or tables BY REFERENCE. **Inputs:** `p`, `q`, `letter`; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `rm_pauli_string *p, size_t q, int32_t letter`.

### weight

**In plain words:** Tells you how many qubits a Pauli string changes. Use it to measure how large an error is.
**Call:** `CALL "rm_pauli_weight" USING p out NULLPTR RETURNING RC`; pass sizes BY VALUE and groups or tables BY REFERENCE. **Inputs:** `p`, `out`; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `const rm_pauli_string *p, size_t *out`.

### support

**In plain words:** Gives you the list of qubits that a Pauli string changes. Use it to find where an error sits.
**Call:** `CALL "rm_pauli_support" USING p out out_len count NULLPTR RETURNING RC`; pass sizes BY VALUE and groups or tables BY REFERENCE. **Inputs:** `p`, `out`, `out_len`, `count`; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `const rm_pauli_string *p, size_t *out, size_t out_len, size_t *count`.

### product

**In plain words:** Multiplies two Pauli strings and gives the exact phase of the result. Use it when you join two errors or two checks.
**Call:** `CALL "rm_pauli_product" USING a b out NULLPTR RETURNING RC`; pass sizes BY VALUE and groups or tables BY REFERENCE. **Inputs:** `a`, `b`, `out`; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `const rm_pauli_string *a, const rm_pauli_string *b, rm_pauli_string *out`.

### symplectic_inner_product

**In plain words:** Gives 0 when two Pauli strings commute and 1 when they anticommute. Use it when you want a number, for example to fill a matrix.
**Call:** `CALL "rm_pauli_symplectic_inner_product" USING a b out NULLPTR RETURNING RC`; pass sizes BY VALUE and groups or tables BY REFERENCE. **Inputs:** `a`, `b`, `out`; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `const rm_pauli_string *a, const rm_pauli_string *b, uint8_t *out`.

### commutes

**In plain words:** Tells you if two Pauli strings can swap places without a sign change. Use it to test if two checks can be measured together.
**Call:** `CALL "rm_pauli_commutes" USING a b out NULLPTR RETURNING RC`; pass sizes BY VALUE and groups or tables BY REFERENCE. **Inputs:** `a`, `b`, `out`; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `const rm_pauli_string *a, const rm_pauli_string *b, int32_t *out`.

### apply_h

**In plain words:** Adds the Hadamard gate to a tableau. The Hadamard gate swaps the roles of `X` and `Z` on one qubit.
**Call:** `CALL "rm_pauli_apply_h" USING t q NULLPTR RETURNING RC`; pass sizes BY VALUE and groups or tables BY REFERENCE. **Inputs:** `t`, `q`; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `rm_pauli_tableau *t, size_t q`.

### apply_s

**In plain words:** Adds the phase gate S to a tableau. It turns `X` into `Y` on one qubit.
**Call:** `CALL "rm_pauli_apply_s" USING t q NULLPTR RETURNING RC`; pass sizes BY VALUE and groups or tables BY REFERENCE. **Inputs:** `t`, `q`; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `rm_pauli_tableau *t, size_t q`.

### apply_s_dag

**In plain words:** Adds the gate that undoes S. Use it to take back an S gate.
**Call:** `CALL "rm_pauli_apply_s_dag" USING t q NULLPTR RETURNING RC`; pass sizes BY VALUE and groups or tables BY REFERENCE. **Inputs:** `t`, `q`; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `rm_pauli_tableau *t, size_t q`.

### apply_x

**In plain words:** Adds the Pauli `X` gate, the bit flip, to a tableau.
**Call:** `CALL "rm_pauli_apply_x" USING t q NULLPTR RETURNING RC`; pass sizes BY VALUE and groups or tables BY REFERENCE. **Inputs:** `t`, `q`; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `rm_pauli_tableau *t, size_t q`.

### apply_y

**In plain words:** Adds the Pauli `Y` gate to a tableau.
**Call:** `CALL "rm_pauli_apply_y" USING t q NULLPTR RETURNING RC`; pass sizes BY VALUE and groups or tables BY REFERENCE. **Inputs:** `t`, `q`; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `rm_pauli_tableau *t, size_t q`.

### apply_z

**In plain words:** Adds the Pauli `Z` gate, the phase flip, to a tableau.
**Call:** `CALL "rm_pauli_apply_z" USING t q NULLPTR RETURNING RC`; pass sizes BY VALUE and groups or tables BY REFERENCE. **Inputs:** `t`, `q`; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `rm_pauli_tableau *t, size_t q`.

### apply_cx

**In plain words:** Adds the controlled-NOT gate. It flips the target qubit when the control qubit is set.
**Call:** `CALL "rm_pauli_apply_cx" USING t control target NULLPTR RETURNING RC`; pass sizes BY VALUE and groups or tables BY REFERENCE. **Inputs:** `t`, `control`, `target`; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `rm_pauli_tableau *t, size_t control, size_t target`.

### apply_cz

**In plain words:** Adds the controlled-Z gate. It flips the phase when both qubits are set. The order of the two qubits does not matter.
**Call:** `CALL "rm_pauli_apply_cz" USING t a b NULLPTR RETURNING RC`; pass sizes BY VALUE and groups or tables BY REFERENCE. **Inputs:** `t`, `a`, `b`; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `rm_pauli_tableau *t, size_t a, size_t b`.

### apply_swap

**In plain words:** Adds a swap of two qubits. Use it to move the contents of two qubits.
**Call:** `CALL "rm_pauli_apply_swap" USING t a b NULLPTR RETURNING RC`; pass sizes BY VALUE and groups or tables BY REFERENCE. **Inputs:** `t`, `a`, `b`; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `rm_pauli_tableau *t, size_t a, size_t b`.

### tableau_identity

**In plain words:** Makes the tableau that changes nothing.
**Call:** `CALL "rm_pauli_tableau_identity" USING out NULLPTR RETURNING RC`; pass sizes BY VALUE and groups or tables BY REFERENCE. **Inputs:** `out`; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `rm_pauli_tableau *out`.

### is_symplectic

**In plain words:** Tells you if the bits of a table can come from a real Clifford operation. Use it to check data that you read from a file or from a user.
**Call:** `CALL "rm_pauli_is_symplectic" USING n bits bits_len out NULLPTR RETURNING RC`; pass sizes BY VALUE and groups or tables BY REFERENCE. **Inputs:** `n`, `bits`, `bits_len`, `out`; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `size_t n, const uint64_t *bits, size_t bits_len, int32_t *out`.

### tableau_row

**In plain words:** Gives one row of a tableau.
**Call:** `CALL "rm_pauli_tableau_row" USING t r out NULLPTR RETURNING RC`; pass sizes BY VALUE and groups or tables BY REFERENCE. **Inputs:** `t`, `r`, `out`; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `const rm_pauli_tableau *t, size_t r, rm_pauli_string *out`.

### apply_gate

**In plain words:** Adds one gate of any kind to a tableau. Use it when the gate comes from data.
**Call:** `CALL "rm_pauli_apply_gate" USING t gate NULLPTR RETURNING RC`; pass sizes BY VALUE and groups or tables BY REFERENCE. **Inputs:** `t`, `gate`; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `rm_pauli_tableau *t, const rm_pauli_gate *gate`.

### apply_circuit

**In plain words:** Adds a whole list of gates to a tableau. It checks all gates first, so a bad list changes nothing.
**Call:** `CALL "rm_pauli_apply_circuit" USING t gates gates_len NULLPTR RETURNING RC`; pass sizes BY VALUE and groups or tables BY REFERENCE. **Inputs:** `t`, `gates`, `gates_len`; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `rm_pauli_tableau *t, const rm_pauli_gate *gates, size_t gates_len`.

### conjugate

**In plain words:** Tells you what a Clifford operation does to a Pauli string. Use it to follow an error through a circuit.
**Call:** `CALL "rm_pauli_conjugate" USING t p out NULLPTR RETURNING RC`; pass sizes BY VALUE and groups or tables BY REFERENCE. **Inputs:** `t`, `p`, `out`; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `const rm_pauli_tableau *t, const rm_pauli_string *p, rm_pauli_string *out`.

### compose

**In plain words:** Joins two Clifford operations into one. The first runs before the second. Use it to merge two circuits into one tableau.
**Call:** `CALL "rm_pauli_compose" USING first second out NULLPTR RETURNING RC`; pass sizes BY VALUE and groups or tables BY REFERENCE. **Inputs:** `first`, `second`, `out`; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `const rm_pauli_tableau *first, const rm_pauli_tableau *second, rm_pauli_tableau *out`.

### inverse

**In plain words:** Gives the operation that undoes a Clifford operation. Use it to run a circuit backward.
**Call:** `CALL "rm_pauli_inverse" USING t out NULLPTR RETURNING RC`; pass sizes BY VALUE and groups or tables BY REFERENCE. **Inputs:** `t`, `out`; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `const rm_pauli_tableau *t, rm_pauli_tableau *out`.

### random_clifford

**In plain words:** Makes a random Clifford operation, where each possible operation is equally likely. Use it to test a program with random circuits.
**Call:** `CALL "rm_pauli_random_clifford" USING out rng ctx NULLPTR RETURNING RC`; pass sizes BY VALUE and groups or tables BY REFERENCE. **Inputs:** `out`, `rng`, `ctx`; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `rm_pauli_tableau *out, rm_pauli_rng rng, void *ctx`.

### synthesize

**In plain words:** Builds a circuit of gates for a Clifford operation that you have as a tableau. Use it to turn a table into steps that a machine can run.
**Call:** `CALL "rm_pauli_synthesize" USING t work gates gates_len count NULLPTR RETURNING RC`; pass sizes BY VALUE and groups or tables BY REFERENCE. **Inputs:** `t`, `work`, `gates`, `gates_len`, `count`; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `const rm_pauli_tableau *t, rm_pauli_tableau *work, rm_pauli_gate *gates, size_t gates_len, size_t *count`.

### parse_pauli

**In plain words:** Reads a Pauli string from text such as `-XZI`. Use it to take input from a file or a person.
**Call:** `CALL "rm_pauli_parse_pauli" USING s s_len out words_len NULLPTR RETURNING RC`; pass sizes BY VALUE and groups or tables BY REFERENCE. **Inputs:** `s`, `s_len`, `out`, `words_len`; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `const char *s, size_t s_len, rm_pauli_string *out, size_t words_len`.

### write_pauli

**In plain words:** Writes a Pauli string as text, such as `+iXYZI`. Use it to show a result or to save it.
**Call:** `CALL "rm_pauli_write_pauli" USING p buf buf_len len NULLPTR RETURNING RC`; pass sizes BY VALUE and groups or tables BY REFERENCE. **Inputs:** `p`, `buf`, `buf_len`, `len`; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `const rm_pauli_string *p, char *buf, size_t buf_len, size_t *len`.

### parse_tableau

**In plain words:** Reads a Clifford operation from text such as `+Z,+X`. Use it to load a saved operation.
**Call:** `CALL "rm_pauli_parse_tableau" USING s s_len out bits_len signs_len NULLPTR RETURNING RC`; pass sizes BY VALUE and groups or tables BY REFERENCE. **Inputs:** `s`, `s_len`, `out`, `bits_len`, `signs_len`; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `const char *s, size_t s_len, rm_pauli_tableau *out, size_t bits_len, size_t signs_len`.

### write_tableau

**In plain words:** Writes a tableau as text. Use it to save or to show a Clifford operation.
**Call:** `CALL "rm_pauli_write_tableau" USING t buf buf_len len NULLPTR RETURNING RC`; pass sizes BY VALUE and groups or tables BY REFERENCE. **Inputs:** `t`, `buf`, `buf_len`, `len`; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `const rm_pauli_tableau *t, char *buf, size_t buf_len, size_t *len`.

### error_kind

**In plain words:** Gives the error category number from an encoded C status code.
**Call:** `CALL "rm_pauli_error_kind" USING code NULLPTR RETURNING RC`; pass sizes BY VALUE and groups or tables BY REFERENCE. **Inputs:** `code`; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `int32_t code`.

### error_kind_name

**In plain words:** Gives the error category as text from an encoded C status code.
**Call:** `CALL "rm_pauli_error_kind_name" USING code NULLPTR RETURNING RC`; pass sizes BY VALUE and groups or tables BY REFERENCE. **Inputs:** `code`; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `int32_t code`.

### version

**In plain words:** Gives the version of the C library that the gateway uses.
**Call:** `CALL "rm_pauli_version" USING NULLPTR RETURNING RC`; pass sizes BY VALUE and groups or tables BY REFERENCE. **Inputs:** none; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `void`.

### apply_sqrt_x

**In plain words:** Adds the SQRT X gate to a tableau.
**Call:** `CALL "rm_pauli_apply_sqrt_x" USING t q NULLPTR RETURNING RC`; pass sizes BY VALUE and groups or tables BY REFERENCE. **Inputs:** `t`, `q`; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `rm_pauli_tableau *t, size_t q`.

### apply_sqrt_x_dag

**In plain words:** Adds the SQRT X DAG gate to a tableau.
**Call:** `CALL "rm_pauli_apply_sqrt_x_dag" USING t q NULLPTR RETURNING RC`; pass sizes BY VALUE and groups or tables BY REFERENCE. **Inputs:** `t`, `q`; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `rm_pauli_tableau *t, size_t q`.

### apply_sqrt_y

**In plain words:** Adds the SQRT Y gate to a tableau.
**Call:** `CALL "rm_pauli_apply_sqrt_y" USING t q NULLPTR RETURNING RC`; pass sizes BY VALUE and groups or tables BY REFERENCE. **Inputs:** `t`, `q`; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `rm_pauli_tableau *t, size_t q`.

### apply_sqrt_y_dag

**In plain words:** Adds the SQRT Y DAG gate to a tableau.
**Call:** `CALL "rm_pauli_apply_sqrt_y_dag" USING t q NULLPTR RETURNING RC`; pass sizes BY VALUE and groups or tables BY REFERENCE. **Inputs:** `t`, `q`; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `rm_pauli_tableau *t, size_t q`.

### conjugate_inverse

**In plain words:** Tells you how a Pauli string changes when you undo a Clifford operation.
**Call:** `CALL "rm_pauli_conjugate_inverse" USING t p out work work_len NULLPTR RETURNING RC`; pass sizes BY VALUE and groups or tables BY REFERENCE. **Inputs:** `t`, `p`, `out`, `work`, `work_len`; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `const rm_pauli_tableau *t, const rm_pauli_string *p, rm_pauli_string *out, uint64_t *work, size_t work_len`.

### random_pauli

**In plain words:** Makes a random Pauli string with a real sign. Each string, including the identity, is equally likely.
**Call:** `CALL "rm_pauli_random_pauli" USING out rng ctx NULLPTR RETURNING RC`; pass sizes BY VALUE and groups or tables BY REFERENCE. **Inputs:** `out`, `rng`, `ctx`; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `rm_pauli_string *out, rm_pauli_rng rng, void *ctx`.

### random_pauli_nonidentity

**In plain words:** Makes a random Pauli string with a real sign and at least one letter other than I.
**Call:** `CALL "rm_pauli_random_pauli_nonidentity" USING out rng ctx NULLPTR RETURNING RC`; pass sizes BY VALUE and groups or tables BY REFERENCE. **Inputs:** `out`, `rng`, `ctx`; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `rm_pauli_string *out, rm_pauli_rng rng, void *ctx`.

### apply_cy

**In plain words:** Adds the controlled-Y gate to a tableau.
**Call:** `CALL "rm_pauli_apply_cy" USING t control target NULLPTR RETURNING RC`; pass sizes BY VALUE and groups or tables BY REFERENCE. **Inputs:** `t`, `control`, `target`; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `rm_pauli_tableau *t, size_t control, size_t target`.

### apply_iswap

**In plain words:** Adds the ISWAP gate to a tableau.
**Call:** `CALL "rm_pauli_apply_iswap" USING t a b NULLPTR RETURNING RC`; pass sizes BY VALUE and groups or tables BY REFERENCE. **Inputs:** `t`, `a`, `b`; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `rm_pauli_tableau *t, size_t a, size_t b`.

### apply_iswap_dag

**In plain words:** Adds the ISWAP DAG gate to a tableau.
**Call:** `CALL "rm_pauli_apply_iswap_dag" USING t a b NULLPTR RETURNING RC`; pass sizes BY VALUE and groups or tables BY REFERENCE. **Inputs:** `t`, `a`, `b`; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `rm_pauli_tableau *t, size_t a, size_t b`.

### apply_sqrt_xx

**In plain words:** Adds the SQRT XX gate to a tableau.
**Call:** `CALL "rm_pauli_apply_sqrt_xx" USING t a b NULLPTR RETURNING RC`; pass sizes BY VALUE and groups or tables BY REFERENCE. **Inputs:** `t`, `a`, `b`; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `rm_pauli_tableau *t, size_t a, size_t b`.

### apply_sqrt_xx_dag

**In plain words:** Adds the SQRT XX DAG gate to a tableau.
**Call:** `CALL "rm_pauli_apply_sqrt_xx_dag" USING t a b NULLPTR RETURNING RC`; pass sizes BY VALUE and groups or tables BY REFERENCE. **Inputs:** `t`, `a`, `b`; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `rm_pauli_tableau *t, size_t a, size_t b`.

### apply_sqrt_yy

**In plain words:** Adds the SQRT YY gate to a tableau.
**Call:** `CALL "rm_pauli_apply_sqrt_yy" USING t a b NULLPTR RETURNING RC`; pass sizes BY VALUE and groups or tables BY REFERENCE. **Inputs:** `t`, `a`, `b`; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `rm_pauli_tableau *t, size_t a, size_t b`.

### apply_sqrt_yy_dag

**In plain words:** Adds the SQRT YY DAG gate to a tableau.
**Call:** `CALL "rm_pauli_apply_sqrt_yy_dag" USING t a b NULLPTR RETURNING RC`; pass sizes BY VALUE and groups or tables BY REFERENCE. **Inputs:** `t`, `a`, `b`; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `rm_pauli_tableau *t, size_t a, size_t b`.

### apply_sqrt_zz

**In plain words:** Adds the SQRT ZZ gate to a tableau.
**Call:** `CALL "rm_pauli_apply_sqrt_zz" USING t a b NULLPTR RETURNING RC`; pass sizes BY VALUE and groups or tables BY REFERENCE. **Inputs:** `t`, `a`, `b`; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `rm_pauli_tableau *t, size_t a, size_t b`.

### apply_sqrt_zz_dag

**In plain words:** Adds the SQRT ZZ DAG gate to a tableau.
**Call:** `CALL "rm_pauli_apply_sqrt_zz_dag" USING t a b NULLPTR RETURNING RC`; pass sizes BY VALUE and groups or tables BY REFERENCE. **Inputs:** `t`, `a`, `b`; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `rm_pauli_tableau *t, size_t a, size_t b`.

### pauli_to_z_bound

**In plain words:** Tells you the largest number of gates needed to turn a nonidentity Pauli string into one Z letter.
**Call:** `CALL "rm_pauli_pauli_to_z_bound" USING n out NULLPTR RETURNING RC`; pass sizes BY VALUE and groups or tables BY REFERENCE. **Inputs:** `n`, `out`; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `size_t n, size_t *out`.

### parse_pauli_sparse

**In plain words:** Reads text that names only the qubits that change, such as `+X0*Z2`.
**Call:** `CALL "rm_pauli_parse_pauli_sparse" USING s s_len n out words_len NULLPTR RETURNING RC`; pass sizes BY VALUE and groups or tables BY REFERENCE. **Inputs:** `s`, `s_len`, `n`, `out`, `words_len`; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `const char *s, size_t s_len, size_t n, rm_pauli_string *out, size_t words_len`.

### parse_pauli_reversed

**In plain words:** Reads text where qubit 0 is the last letter.
**Call:** `CALL "rm_pauli_parse_pauli_reversed" USING s s_len out words_len NULLPTR RETURNING RC`; pass sizes BY VALUE and groups or tables BY REFERENCE. **Inputs:** `s`, `s_len`, `out`, `words_len`; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `const char *s, size_t s_len, rm_pauli_string *out, size_t words_len`.

### write_pauli_sparse

**In plain words:** Writes a Pauli string as a list of the qubits that change.
**Call:** `CALL "rm_pauli_write_pauli_sparse" USING p buf buf_len len NULLPTR RETURNING RC`; pass sizes BY VALUE and groups or tables BY REFERENCE. **Inputs:** `p`, `buf`, `buf_len`, `len`; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `const rm_pauli_string *p, char *buf, size_t buf_len, size_t *len`.

### write_pauli_reversed

**In plain words:** Writes a Pauli string with qubit 0 as the last letter.
**Call:** `CALL "rm_pauli_write_pauli_reversed" USING p buf buf_len len NULLPTR RETURNING RC`; pass sizes BY VALUE and groups or tables BY REFERENCE. **Inputs:** `p`, `buf`, `buf_len`, `len`; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `const rm_pauli_string *p, char *buf, size_t buf_len, size_t *len`.

### invert_circuit

**In plain words:** Gives you the circuit that undoes a list of gates.
**Call:** `CALL "rm_pauli_invert_circuit" USING n gates gates_len out out_len NULLPTR RETURNING RC`; pass sizes BY VALUE and groups or tables BY REFERENCE. **Inputs:** `n`, `gates`, `gates_len`, `out`, `out_len`; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `size_t n, const rm_pauli_gate *gates, size_t gates_len, rm_pauli_gate *out, size_t out_len`.

### cancel_inverse_pairs

**In plain words:** Removes adjacent gates that undo each other. It can find more pairs after a removal.
**Call:** `CALL "rm_pauli_cancel_inverse_pairs" USING n gates gates_len count NULLPTR RETURNING RC`; pass sizes BY VALUE and groups or tables BY REFERENCE. **Inputs:** `n`, `gates`, `gates_len`, `count`; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `size_t n, rm_pauli_gate *gates, size_t gates_len, size_t *count`.

### propagate_pauli

**In plain words:** Follows a Pauli string forward through a circuit.
**Call:** `CALL "rm_pauli_propagate_pauli" USING gates gates_len p NULLPTR RETURNING RC`; pass sizes BY VALUE and groups or tables BY REFERENCE. **Inputs:** `gates`, `gates_len`, `p`; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `const rm_pauli_gate *gates, size_t gates_len, rm_pauli_string *p`.

### propagate_pauli_back

**In plain words:** Follows a Pauli string backward through a circuit.
**Call:** `CALL "rm_pauli_propagate_pauli_back" USING gates gates_len p NULLPTR RETURNING RC`; pass sizes BY VALUE and groups or tables BY REFERENCE. **Inputs:** `gates`, `gates_len`, `p`; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `const rm_pauli_gate *gates, size_t gates_len, rm_pauli_string *p`.

### pauli_to_z_circuit

**In plain words:** Builds gates that turn a nonidentity Pauli string into one positive Z letter.
**Call:** `CALL "rm_pauli_pauli_to_z_circuit" USING p gates gates_len count target NULLPTR RETURNING RC`; pass sizes BY VALUE and groups or tables BY REFERENCE. **Inputs:** `p`, `gates`, `gates_len`, `count`, `target`; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `const rm_pauli_string *p, rm_pauli_gate *gates, size_t gates_len, size_t *count, size_t *target`.

### zero_state

**In plain words:** Makes the state of `n` qubits that are all 0. Set `n` and the two storage pointers in the table first.
**Call:** `CALL "rm_pauli_zero_state" USING out NULLPTR RETURNING RC`; pass sizes BY VALUE and groups or tables BY REFERENCE. **Inputs:** `out`; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `rm_pauli_tableau *out`. The test `cobol/tests/state.cob` calls it.

### state_work_len

**In plain words:** Tells how many work words the state functions need for `n` qubits.
**Call:** `CALL "rm_pauli_state_work_len" USING n out NULLPTR RETURNING RC`; pass sizes BY VALUE and groups or tables BY REFERENCE. **Inputs:** `n`, `out`; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `size_t n, size_t *out`. The test `cobol/tests/state.cob` calls it.

### canonical_rows_len

**In plain words:** Tells how many row words `stabilizer_canonical_form` writes for `n` qubits (`2 n words(n)`). The sign words are `words(n)`.
**Call:** `CALL "rm_pauli_canonical_rows_len" USING n out NULLPTR RETURNING RC`; pass sizes BY VALUE and groups or tables BY REFERENCE. **Inputs:** `n`, `out`; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `size_t n, size_t *out`. The test `cobol/tests/state.cob` calls it.

### state_apply_gate

**In plain words:** Applies one gate to a stabilizer state.
**Call:** `CALL "rm_pauli_state_apply_gate" USING t gate NULLPTR RETURNING RC`; pass sizes BY VALUE and groups or tables BY REFERENCE. **Inputs:** `t`, `gate`; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `rm_pauli_tableau *t, const rm_pauli_gate *gate`. The test `cobol/tests/state.cob` calls it.

### state_apply_circuit

**In plain words:** Applies a list of gates in time order to a stabilizer state.
**Call:** `CALL "rm_pauli_state_apply_circuit" USING t gates gates_len NULLPTR RETURNING RC`; pass sizes BY VALUE and groups or tables BY REFERENCE. **Inputs:** `t`, `gates`, `gates_len`; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `rm_pauli_tableau *t, const rm_pauli_gate *gates, size_t gates_len`. The test `cobol/tests/state.cob` calls it.

### measure_z

**In plain words:** Measures one qubit of a state in the Z basis and changes the state. `random_bit` (0 or 1) is the outcome when the result is random. `random` is 1 when the outcome was random, else 0.
**Call:** `CALL "rm_pauli_measure_z" USING t qubit random_bit work work_len outcome random NULLPTR RETURNING RC`; pass sizes BY VALUE and groups or tables BY REFERENCE. **Inputs:** `t`, `qubit`, `random_bit`, `work`, `work_len`, `outcome`, `random`; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `rm_pauli_tableau *t, size_t qubit, int32_t random_bit, uint64_t *work, size_t work_len, int32_t *outcome, int32_t *random`. The test `cobol/tests/state.cob` calls it.

### measure_pauli

**In plain words:** Measures a Pauli string (with a real sign) on a state and changes the state. `random_bit` is the outcome when the result is random. `random` is 1 when it was random.
**Call:** `CALL "rm_pauli_measure_pauli" USING t p random_bit work work_len outcome random NULLPTR RETURNING RC`; pass sizes BY VALUE and groups or tables BY REFERENCE. **Inputs:** `t`, `p`, `random_bit`, `work`, `work_len`, `outcome`, `random`; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `rm_pauli_tableau *t, const rm_pauli_string *p, int32_t random_bit, uint64_t *work, size_t work_len, int32_t *outcome, int32_t *random`. The test `cobol/tests/state.cob` calls it.

### reset_z

**In plain words:** Measures one qubit in Z and then sets it to 0. `outcome` is the result of the measurement.
**Call:** `CALL "rm_pauli_reset_z" USING t qubit random_bit work work_len outcome random NULLPTR RETURNING RC`; pass sizes BY VALUE and groups or tables BY REFERENCE. **Inputs:** `t`, `qubit`, `random_bit`, `work`, `work_len`, `outcome`, `random`; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `rm_pauli_tableau *t, size_t qubit, int32_t random_bit, uint64_t *work, size_t work_len, int32_t *outcome, int32_t *random`. The test `cobol/tests/state.cob` calls it.

### expectation

**In plain words:** Tells the expectation of a Pauli string on a state: 1, -1 or 0 (0 when the result of a measurement would be random).
**Call:** `CALL "rm_pauli_expectation" USING t p work work_len out NULLPTR RETURNING RC`; pass sizes BY VALUE and groups or tables BY REFERENCE. **Inputs:** `t`, `p`, `work`, `work_len`, `out`; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `const rm_pauli_tableau *t, const rm_pauli_string *p, uint64_t *work, size_t work_len, int32_t *out`. The test `cobol/tests/state.cob` calls it.

### stabilizer_canonical_form

**In plain words:** Writes the unique reduced stabilizer rows and signs of a state. Two states are equal when their canonical forms are equal.
**Call:** `CALL "rm_pauli_stabilizer_canonical_form" USING t rows rows_len signs signs_len NULLPTR RETURNING RC`; pass sizes BY VALUE and groups or tables BY REFERENCE. **Inputs:** `t`, `rows`, `rows_len`, `signs`, `signs_len`; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `const rm_pauli_tableau *t, uint64_t *rows, size_t rows_len, uint64_t *signs, size_t signs_len`. The test `cobol/tests/state.cob` calls it.

### states_equal

**In plain words:** Tells if two states are the same state: `out` is 1 when equal, else 0.
**Call:** `CALL "rm_pauli_states_equal" USING a b work work_len out NULLPTR RETURNING RC`; pass sizes BY VALUE and groups or tables BY REFERENCE. **Inputs:** `a`, `b`, `work`, `work_len`, `out`; the last argument is the error detail (see the error section). **Result:** the status code; a result value is written to the output argument. Its C signature is `const rm_pauli_tableau *a, const rm_pauli_tableau *b, uint64_t *work, size_t work_len, int32_t *out`. The test `cobol/tests/state.cob` calls it.

## Release notes

### 0.1.2

First COBOL page. The binding calls the C library and has tests that replay the reference data.

## Source

[The source folder](https://github.com/ricemath/ricemath-pauli/tree/main/cobol).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-pauli/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-pauli/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
