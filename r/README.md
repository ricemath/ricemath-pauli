# ricemath-pauli for R

**Languages:** [Rust](https://github.com/ricemath/ricemath-pauli/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-pauli/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-pauli/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-pauli/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-pauli/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-pauli/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-pauli/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-pauli/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-pauli/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-pauli/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-pauli/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-pauli/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-pauli/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-pauli/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-pauli/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-pauli/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-pauli/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-pauli/blob/main/docs/pages/under-construction.md#vb)

## What the library does

This library helps you work with Pauli strings and Clifford operations, the building blocks of quantum error correction.
It gives exact answers with whole numbers and bits, so there are no rounding errors.
You use it from R. The R package is called `ricemathpauli`.

In R, a Pauli string is text such as `"-XZI"`. A tableau is text such as `"+Z,+X"`: `2n` rows with commas between them.
A gate is text such as `"H 0"` or `"CX 0 1"`, and a circuit is a character vector of gates.
Qubits are counted from 0. Each call returns a new value and does not change its arguments.

## How to install

You need R 4.0 or newer, a C compiler and Rust (with Cargo). Run these commands in a shell:

```sh
git clone https://github.com/ricemath/ricemath-pauli
cd ricemath-pauli
cargo build --release -p ricemath-pauli-capi
export RICEMATH_PAULI_INCLUDE="$PWD/capi/include"
export RICEMATH_PAULI_LIB="$PWD/target/release/libricemath_pauli_capi.a"
R CMD INSTALL r
```

## Example

```r
library(ricemathpauli)

circuit <- c("H 0", "CX 0 1")
bell <- apply_circuit(tableau_identity(2), circuit)
print(bell)
print(conjugate(bell, "+ZI"))
print(commutes("XX", "ZZ"))
print(synthesize(bell))
```

Output:

```text
[1] "+ZI,+IX,+XX,+ZZ"
[1] "+XX"
[1] TRUE
[1] "H 1"    "CX 1 0" "H 1"    "H 0"   
```

## How to read an error

A call that the library rejects raises an R error of class `pauli_error`. Your R session goes on.

```r
e <- tryCatch(product("X", "XX"), pauli_error = function(e) e)
print(e$kind_name)
print(conditionMessage(e))
```

Output:

```text
[1] "size_mismatch"
[1] "ricemath-pauli: size_mismatch (b)"
```

The error holds these parts: `kind_name` (for example `invalid_input`, `size_mismatch`, `not_symplectic` or `parse`),
`kind` (its number), `code` (the C status code), `position` (the number of the bad argument of the C function, from 0,
or -1), `field` (the name of the bad value) and `reason`.
An argument of the wrong R type, such as a number where text is needed, gives a plain R error.

## Functions

### words

**In plain words:** Tells you how many 64-bit blocks you need to hold one bit for each of `n` qubits. Use it before you make storage for a Pauli string.
**Call:** `words(n)`. **Inputs:** `n`, a number of qubits (from 0). **Result:** a number of 64-bit words.

### tableau_bits_len

**In plain words:** Tells you how long the `bits` storage of a tableau must be. Use it before you make a tableau.
**Call:** `tableau_bits_len(n)`. **Inputs:** `n`, the number of qubits (1 to 16384). **Result:** a number of words.

### tableau_signs_len

**In plain words:** Tells you how long the `signs` storage of a tableau must be. There is one sign for each of the `2n` rows.
**Call:** `tableau_signs_len(n)`. **Inputs:** `n`, the number of qubits (1 to 16384). **Result:** a number of words.

### synthesis_bound

**In plain words:** Tells you how many gates you must make room for before you ask for a circuit. It is an upper limit.
**Call:** `synthesis_bound(n)`. **Inputs:** `n`, the number of qubits (1 to 16384). **Result:** a number of gates.

### pauli_to_z_bound

**In plain words:** Tells you the largest number of gates needed to turn a nonidentity Pauli string into one Z letter.
**Call:** `pauli_to_z_bound(n)`. **Inputs:** `n`, the number of qubits (1 to 16384). **Result:** a number of gates.

### pauli_identity

**In plain words:** Makes the string of all `I` letters with phase `+1`. Use it to get a clean string to write a result into.
**Call:** `pauli_identity(n)`. **Inputs:** `n`, the number of qubits (1 to 16384). **Result:** text.

### letter

**In plain words:** Gives the letter of one qubit.
**Call:** `letter(p, q)`. **Inputs:** `p`, a Pauli string; `q`, a qubit number. **Result:** `"I"`, `"X"`, `"Y"` or `"Z"`.

### set_letter

**In plain words:** Changes the letter of one qubit.
**Call:** `set_letter(p, q, letter)`. **Inputs:** `p`, a Pauli string; `q`, a qubit number; `letter`, one of I, X, Y, Z. **Result:** the new Pauli string.

### weight

**In plain words:** Tells you how many qubits a Pauli string changes. Use it to measure how large an error is.
**Call:** `weight(p)`. **Inputs:** `p`, a Pauli string. **Result:** a count.

### support

**In plain words:** Gives you the list of qubits that a Pauli string changes. Use it to find where an error sits.
**Call:** `support(p)`. **Inputs:** `p`, a Pauli string. **Result:** the qubit numbers, as integers.

### product

**In plain words:** Multiplies two Pauli strings and gives the exact phase of the result. Use it when you join two errors or two checks.
**Call:** `product(a, b)`. **Inputs:** `a` and `b`, Pauli strings with the same number of qubits. **Result:** the product as text, with its phase.

### symplectic_inner_product

**In plain words:** Gives 0 when two Pauli strings commute and 1 when they anticommute. Use it when you want a number, for example to fill a matrix.
**Call:** `symplectic_inner_product(a, b)`. **Inputs:** `a` and `b`, Pauli strings with the same number of qubits. **Result:** 0 or 1.

### commutes

**In plain words:** Tells you if two Pauli strings can swap places without a sign change. Use it to test if two checks can be measured together.
**Call:** `commutes(a, b)`. **Inputs:** `a` and `b`, Pauli strings with the same number of qubits. **Result:** `TRUE` or `FALSE`.

### random_pauli

**In plain words:** Makes a random Pauli string with a real sign. Each string, including the identity, is equally likely.
**Call:** `random_pauli(n)`. **Inputs:** `n`, the number of qubits (1 to 16384). **Result:** a Pauli string.

### random_pauli_nonidentity

**In plain words:** Makes a random Pauli string with a real sign and at least one letter other than I.
**Call:** `random_pauli_nonidentity(n)`. **Inputs:** `n`, the number of qubits (1 to 16384). **Result:** a Pauli string.

### parse_pauli

**In plain words:** Reads a Pauli string from text such as `-XZI`. Use it to take input from a file or a person.
**Call:** `parse_pauli(s)`. **Inputs:** `s`, text such as `"-XZI"`. **Result:** the Pauli string in standard form.

### write_pauli

**In plain words:** Writes a Pauli string as text, such as `+iXYZI`. Use it to show a result or to save it.
**Call:** `write_pauli(p)`. **Inputs:** `p`, a Pauli string. **Result:** the string in standard form, with its sign.

### parse_pauli_reversed

**In plain words:** Reads text where qubit 0 is the last letter.
**Call:** `parse_pauli_reversed(s)`. **Inputs:** `s`, the text. **Result:** a Pauli string in standard form.

### write_pauli_reversed

**In plain words:** Writes a Pauli string with qubit 0 as the last letter.
**Call:** `write_pauli_reversed(p)`. **Inputs:** `p`, a Pauli string. **Result:** text.

### parse_pauli_sparse

**In plain words:** Reads text that names only the qubits that change, such as `+X0*Z2`.
**Call:** `parse_pauli_sparse(s, n)`. **Inputs:** `s`, the text; `n`, the number of qubits. **Result:** a Pauli string.

### write_pauli_sparse

**In plain words:** Writes a Pauli string as a list of the qubits that change.
**Call:** `write_pauli_sparse(p)`. **Inputs:** `p`, a Pauli string. **Result:** text.

### parse_tableau

**In plain words:** Reads a Clifford operation from text such as `+Z,+X`. Use it to load a saved operation.
**Call:** `parse_tableau(s)`. **Inputs:** `s`, rows with commas between them. **Result:** the tableau in standard form.

### write_tableau

**In plain words:** Writes a tableau as text. Use it to save or to show a Clifford operation.
**Call:** `write_tableau(t)`. **Inputs:** `t`, a tableau. **Result:** the tableau in standard form.

### apply_h

**In plain words:** Adds the Hadamard gate to a tableau. The Hadamard gate swaps the roles of `X` and `Z` on one qubit.
**Call:** `apply_h(t, q)`. **Inputs:** `t`, a tableau; `q`, a qubit number from 0. **Result:** the new tableau.

### apply_s

**In plain words:** Adds the phase gate S to a tableau. It turns `X` into `Y` on one qubit.
**Call:** `apply_s(t, q)`. **Inputs:** `t`, a tableau; `q`, a qubit number from 0. **Result:** the new tableau.

### apply_s_dag

**In plain words:** Adds the gate that undoes S. Use it to take back an S gate.
**Call:** `apply_s_dag(t, q)`. **Inputs:** `t`, a tableau; `q`, a qubit number from 0. **Result:** the new tableau.

### apply_x

**In plain words:** Adds the Pauli `X` gate, the bit flip, to a tableau.
**Call:** `apply_x(t, q)`. **Inputs:** `t`, a tableau; `q`, a qubit number from 0. **Result:** the new tableau.

### apply_y

**In plain words:** Adds the Pauli `Y` gate to a tableau.
**Call:** `apply_y(t, q)`. **Inputs:** `t`, a tableau; `q`, a qubit number from 0. **Result:** the new tableau.

### apply_z

**In plain words:** Adds the Pauli `Z` gate, the phase flip, to a tableau.
**Call:** `apply_z(t, q)`. **Inputs:** `t`, a tableau; `q`, a qubit number from 0. **Result:** the new tableau.

### apply_sqrt_x

**In plain words:** Adds the SQRT X gate to a tableau.
**Call:** `apply_sqrt_x(t, q)`. **Inputs:** `t`, a tableau; `q`, a qubit number from 0. **Result:** the new tableau.

### apply_sqrt_x_dag

**In plain words:** Adds the SQRT X DAG gate to a tableau.
**Call:** `apply_sqrt_x_dag(t, q)`. **Inputs:** `t`, a tableau; `q`, a qubit number from 0. **Result:** the new tableau.

### apply_sqrt_y

**In plain words:** Adds the SQRT Y gate to a tableau.
**Call:** `apply_sqrt_y(t, q)`. **Inputs:** `t`, a tableau; `q`, a qubit number from 0. **Result:** the new tableau.

### apply_sqrt_y_dag

**In plain words:** Adds the SQRT Y DAG gate to a tableau.
**Call:** `apply_sqrt_y_dag(t, q)`. **Inputs:** `t`, a tableau; `q`, a qubit number from 0. **Result:** the new tableau.

### apply_cx

**In plain words:** Adds the controlled-NOT gate. It flips the target qubit when the control qubit is set.
**Call:** `apply_cx(t, control, target)`. **Inputs:** `t`, a tableau; `control` and `target`, two different qubit numbers. **Result:** the new tableau.

### apply_cy

**In plain words:** Adds the controlled-Y gate to a tableau.
**Call:** `apply_cy(t, control, target)`. **Inputs:** `t`, a tableau; `control` and `target`, two different qubit numbers. **Result:** the new tableau.

### apply_cz

**In plain words:** Adds the controlled-Z gate. It flips the phase when both qubits are set. The order of the two qubits does not matter.
**Call:** `apply_cz(t, a, b)`. **Inputs:** `t`, a tableau; `a` and `b`, two different qubit numbers. **Result:** the new tableau.

### apply_swap

**In plain words:** Adds a swap of two qubits. Use it to move the contents of two qubits.
**Call:** `apply_swap(t, a, b)`. **Inputs:** `t`, a tableau; `a` and `b`, two different qubit numbers. **Result:** the new tableau.

### apply_iswap

**In plain words:** Adds the ISWAP gate to a tableau.
**Call:** `apply_iswap(t, a, b)`. **Inputs:** `t`, a tableau; `a` and `b`, two different qubit numbers. **Result:** the new tableau.

### apply_iswap_dag

**In plain words:** Adds the ISWAP DAG gate to a tableau.
**Call:** `apply_iswap_dag(t, a, b)`. **Inputs:** `t`, a tableau; `a` and `b`, two different qubit numbers. **Result:** the new tableau.

### apply_sqrt_xx

**In plain words:** Adds the SQRT XX gate to a tableau.
**Call:** `apply_sqrt_xx(t, a, b)`. **Inputs:** `t`, a tableau; `a` and `b`, two different qubit numbers. **Result:** the new tableau.

### apply_sqrt_xx_dag

**In plain words:** Adds the SQRT XX DAG gate to a tableau.
**Call:** `apply_sqrt_xx_dag(t, a, b)`. **Inputs:** `t`, a tableau; `a` and `b`, two different qubit numbers. **Result:** the new tableau.

### apply_sqrt_yy

**In plain words:** Adds the SQRT YY gate to a tableau.
**Call:** `apply_sqrt_yy(t, a, b)`. **Inputs:** `t`, a tableau; `a` and `b`, two different qubit numbers. **Result:** the new tableau.

### apply_sqrt_yy_dag

**In plain words:** Adds the SQRT YY DAG gate to a tableau.
**Call:** `apply_sqrt_yy_dag(t, a, b)`. **Inputs:** `t`, a tableau; `a` and `b`, two different qubit numbers. **Result:** the new tableau.

### apply_sqrt_zz

**In plain words:** Adds the SQRT ZZ gate to a tableau.
**Call:** `apply_sqrt_zz(t, a, b)`. **Inputs:** `t`, a tableau; `a` and `b`, two different qubit numbers. **Result:** the new tableau.

### apply_sqrt_zz_dag

**In plain words:** Adds the SQRT ZZ DAG gate to a tableau.
**Call:** `apply_sqrt_zz_dag(t, a, b)`. **Inputs:** `t`, a tableau; `a` and `b`, two different qubit numbers. **Result:** the new tableau.

### tableau_identity

**In plain words:** Makes the tableau that changes nothing.
**Call:** `tableau_identity(n)`. **Inputs:** `n`, the number of qubits (1 to 16384). **Result:** text.

### tableau_row

**In plain words:** Gives one row of a tableau.
**Call:** `tableau_row(t, r)`. **Inputs:** `t`, a tableau; `r`, a row number from 0 to 2n - 1. **Result:** a Pauli string.

### conjugate

**In plain words:** Tells you what a Clifford operation does to a Pauli string. Use it to follow an error through a circuit.
**Call:** `conjugate(t, p)`. **Inputs:** `t`, a tableau; `p`, a Pauli string. **Result:** the changed Pauli string.

### conjugate_inverse

**In plain words:** Tells you how a Pauli string changes when you undo a Clifford operation.
**Call:** `conjugate_inverse(t, p)`. **Inputs:** `t`, a tableau; `p`, a Pauli string. **Result:** the changed Pauli string.

### compose

**In plain words:** Joins two Clifford operations into one. The first runs before the second. Use it to merge two circuits into one tableau.
**Call:** `compose(first, second)`. **Inputs:** `first` and `second`, tableaux of the same size. **Result:** one tableau.

### inverse

**In plain words:** Gives the operation that undoes a Clifford operation. Use it to run a circuit backward.
**Call:** `inverse(t)`. **Inputs:** `t`, a tableau. **Result:** the inverse tableau.

### random_clifford

**In plain words:** Makes a random Clifford operation, where each possible operation is equally likely. Use it to test a program with random circuits.
**Call:** `random_clifford(n)`. **Inputs:** `n`, the number of qubits (1 to 16384); `set.seed` fixes the result. **Result:** a tableau.

### is_symplectic

**In plain words:** Tells you if the bits of a table can come from a real Clifford operation. Use it to check data that you read from a file or from a user.
**Call:** `is_symplectic(bits)`. **Inputs:** `bits`, a 2n by 2n matrix of 0 and 1; row i holds the n X bits and then the n Z bits of row i of the tableau. **Result:** `TRUE` or `FALSE`.

### apply_gate

**In plain words:** Adds one gate of any kind to a tableau. Use it when the gate comes from data.
**Call:** `apply_gate(t, gate)`. **Inputs:** `t`, a tableau; `gate`, one gate such as `"CX 0 1"` (H, S, SDG, X, Y, Z, CX, CZ or SWAP). **Result:** the new tableau.

### apply_circuit

**In plain words:** Adds a whole list of gates to a tableau. It checks all gates first, so a bad list changes nothing.
**Call:** `apply_circuit(t, gates)`. **Inputs:** `t`, a tableau; `gates`, a character vector of gates. **Result:** the new tableau.

### synthesize

**In plain words:** Builds a circuit of gates for a Clifford operation that you have as a tableau. Use it to turn a table into steps that a machine can run.
**Call:** `synthesize(t)`. **Inputs:** `t`, a tableau. **Result:** a character vector of gates.

### invert_circuit

**In plain words:** Gives you the circuit that undoes a list of gates.
**Call:** `invert_circuit(n, gates)`. **Inputs:** `n`, the number of qubits; `gates`, a character vector of gates. **Result:** a character vector of gates.

### cancel_inverse_pairs

**In plain words:** Removes adjacent gates that undo each other. It can find more pairs after a removal.
**Call:** `cancel_inverse_pairs(n, gates)`. **Inputs:** `n`, the number of qubits; `gates`, a character vector of gates. **Result:** a shorter character vector of gates.

### propagate_pauli

**In plain words:** Follows a Pauli string forward through a circuit.
**Call:** `propagate_pauli(gates, p)`. **Inputs:** `gates`, a character vector of gates; `p`, a Pauli string. **Result:** a Pauli string.

### propagate_pauli_back

**In plain words:** Follows a Pauli string backward through a circuit.
**Call:** `propagate_pauli_back(gates, p)`. **Inputs:** `gates`, a character vector of gates; `p`, a Pauli string. **Result:** a Pauli string.

### pauli_to_z_circuit

**In plain words:** Builds gates that turn a nonidentity Pauli string into one positive Z letter.
**Call:** `pauli_to_z_circuit(p)`. **Inputs:** `p`, a Pauli string with a sign of `+` or `-`. **Result:** a list: `gates`, a character vector, and `target`, a qubit number.

### error_kind

**In plain words:** Gives the error category number from an encoded C status code.
**Call:** `error_kind(code)`. **Inputs:** `code`, a C status code. **Result:** a number.

### error_kind_name

**In plain words:** Gives the error category as text from an encoded C status code.
**Call:** `error_kind_name(code)`. **Inputs:** `code`, a C status code. **Result:** text.

### version

**In plain words:** Gives the version of the C library that the gateway uses.
**Call:** `version()`. **Inputs:** none. **Result:** text.

### measure_z

**In plain words:** Measures one qubit in the Z basis. If the result is not certain, it is the bit that you give, and the state collapses to match.
**Call:** `measure_z(t, qubit, random_bit = 0)`. **Inputs:** `t`, a tableau text that you use as a state (the first `n` rows are destabilizers, the last `n` rows are stabilizers); `qubit`, a qubit number; `random_bit`, 0 or 1. **Result:** a list with `outcome` (1 means the eigenvalue -1), `random` (`TRUE` when the result was not certain) and `state` (the new tableau text). An invalid input raises `pauli_error`.

### measure_pauli

**In plain words:** Measures any Hermitian Pauli string (phase +1 or -1).
**Call:** `measure_pauli(t, p, random_bit = 0)`. **Inputs:** as `measure_z`, with a Pauli string `p` such as `"+ZY"` in place of the qubit. **Result:** as `measure_z`.

### expectation

**In plain words:** Gives the mean value of a Hermitian Pauli string on the state: -1, 0 or 1. The state does not change.
**Call:** `expectation(t, p)`. **Inputs:** a state `t` and a Pauli string `p`. **Result:** `-1L`, `0L` or `1L`.

### reset_z

**In plain words:** Sets a qubit to `|0>`: it measures Z and flips the qubit if the result was -1.
**Call:** `reset_z(t, qubit, random_bit = 0)`. **Inputs:** as `measure_z`. **Result:** as `measure_z`.

### stabilizer_canonical_form

**In plain words:** Writes the stabilizer rows in one fixed reduced form, so two equal states give equal output.
**Call:** `stabilizer_canonical_form(t)`. **Inputs:** a state `t`. **Result:** a character vector of `n` signed Pauli strings. The C function `canonical_rows_len` is not needed: the package makes the buffers.

### states_equal

**In plain words:** Tells if two states of the same size are the same state.
**Call:** `states_equal(a, b)`. **Inputs:** two states of the same size. **Result:** `TRUE` or `FALSE`.

## Release notes

### 0.1.1

First R package.

## Source

[The source folder](https://github.com/ricemath/ricemath-pauli/tree/main/r).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-pauli/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-pauli/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
