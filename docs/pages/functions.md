# ricemath-pauli

**Languages:** [Rust](https://github.com/ricemath/ricemath-pauli/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-pauli/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-pauli/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-pauli/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-pauli/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-pauli/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-pauli/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-pauli/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-pauli/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-pauli/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-pauli/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-pauli/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-pauli/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-pauli/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-pauli/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-pauli/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-pauli/blob/main/docs/pages/under-construction.md#vb)

## In plain words

This library helps you work with the building blocks of quantum computers.
A quantum computer has parts called qubits. A qubit is the quantum version of a bit.
Engineers must often check what a circuit of simple steps does to a qubit.
This library gives the exact answer for a large family of such circuits.
It uses only whole numbers and bits, so the answers have no rounding errors.
Researchers and software teams use it to test quantum error correction and to build simulators.
Example: you write a circuit of 3 qubits with 10 steps. You ask what the circuit does to the string `XZI`. The library gives the new string, for example `-YZZ`, at once.

## Words to know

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

## Sizes and storage

A string or tableau needs storage that you give. These functions tell you how much.

### words

**In plain words:** Tells you how many 64-bit blocks you need to hold one bit for each of `n` qubits. Use it before you make storage for a Pauli string.

**Inputs:** `n`, the number of qubits (a count; any whole number from 0).

**Result:** the number of words, which is `n` divided by 64, rounded up.

**It fails when:** never.

**Method:** It divides `n` by 64 and rounds up.

### tableau_bits_len

**In plain words:** Tells you how long the `bits` storage of a tableau must be. Use it before you make a tableau.

**Inputs:** `n`, the number of qubits (a count; 1 to 16384).

**Result:** the number of words for the `bits` storage, which is 4 times `n` times `words(n)`.

**It fails when:** `n` is 0 or more than 16384 (invalid input `n`).

**Method:** It checks `n` and then multiplies.

### tableau_signs_len

**In plain words:** Tells you how long the `signs` storage of a tableau must be. There is one sign for each of the `2n` rows.

**Inputs:** `n`, the number of qubits (a count; 1 to 16384).

**Result:** the number of words for the `signs` storage, which is `words(2n)`.

**It fails when:** `n` is 0 or more than 16384 (invalid input `n`).

**Method:** It checks `n` and then rounds `2n` bits up to words.

### is_symplectic

**In plain words:** Tells you if the bits of a table can come from a real Clifford operation. Use it to check data that you read from a file or from a user.

**Inputs:** `n`, the number of qubits (1 to 16384); `bits`, the table bits, exactly `tableau_bits_len(n)` words, with no bit set at or above `n`.

**Result:** `true` if the rows obey the symplectic rule, else `false`.

**It fails when:** `n` is 0 or more than 16384, a bit at or above `n` is set, or `bits` has the wrong length.

**Method:** It checks that each pair of rows has the correct commutation, with bit operations.

## Pauli strings

A Pauli string is a phase and one letter for each qubit. The type `Pauli` holds one.

### Pauli::new

**In plain words:** Makes a Pauli string from bits that you already have. Use it when your data is in bit form.

**Inputs:** `n`, the number of qubits (1 to 16384); `phase`; `x` and `z`, the bit storage, each exactly `words(n)` words. Qubit 0 is the lowest bit. A letter `Y` sets both bits.

**Result:** a Pauli string that uses your storage.

**It fails when:** `n` is out of range, a bit at or above `n` is set (invalid input), or `x` or `z` has the wrong length (size mismatch).

**Method:** It checks the sizes and the unused bits, then keeps the storage.

### Pauli::identity

**In plain words:** Makes the string of all `I` letters with phase `+1`. Use it to get a clean string to write a result into.

**Inputs:** `n`, the number of qubits (1 to 16384); `x` and `z`, writable storage of `words(n)` words each.

**Result:** the identity string. It clears your storage.

**It fails when:** `n` is out of range or the storage has the wrong length.

**Method:** It checks the sizes and sets all bits to 0.

### weight

**In plain words:** Tells you how many qubits a Pauli string changes. Use it to measure how large an error is.

**Inputs:** `p`, a Pauli string of 1 to 16384 qubits.

**Result:** a count from 0 to the number of qubits. The phase does not matter. A `Y` counts once.

**It fails when:** never.

**Method:** It counts the qubits where the `x` bit or the `z` bit is set.

### support

**In plain words:** Gives you the list of qubits that a Pauli string changes. Use it to find where an error sits.

**Inputs:** `p`, a Pauli string of 1 to 16384 qubits.

**Result:** the qubit numbers, from low to high, one at a time.

**It fails when:** never.

**Method:** It scans the combined `x` and `z` bits for set bits.

### product

**In plain words:** Multiplies two Pauli strings and gives the exact phase of the result. Use it when you join two errors or two checks.

**Inputs:** `a` and `b`, Pauli strings with the same number of qubits; `out`, a Pauli string for the result with that same number.

**Result:** `out` holds `a` times `b`, with the correct phase.

**It fails when:** `b` or `out` has a different number of qubits than `a` (size mismatch).

**Method:** It combines the bits with exclusive or and counts the phase turns from the letters.

### commutes

**In plain words:** Tells you if two Pauli strings can swap places without a sign change. Use it to test if two checks can be measured together.

**Inputs:** `a` and `b`, Pauli strings with the same number of qubits.

**Result:** `true` if they commute, `false` if they anticommute.

**It fails when:** `b` has a different number of qubits than `a` (size mismatch).

**Method:** It computes the symplectic inner product and tests whether it is 0.

### symplectic_inner_product

**In plain words:** Gives 0 when two Pauli strings commute and 1 when they anticommute. Use it when you want a number, for example to fill a matrix.

**Inputs:** `a` and `b`, Pauli strings with the same number of qubits.

**Result:** 0 or 1.

**It fails when:** `b` has a different number of qubits than `a` (size mismatch).

**Method:** It takes the parity of the bits of `x_a` and `z_b` and of `z_a` and `x_b`.

## Text

Strings and tableaux have a short text form. Qubit 0 comes first.

### parse_pauli

**In plain words:** Reads a Pauli string from text such as `-XZI`. Use it to take input from a file or a person.

**Inputs:** `s`, the text: an optional sign (`+`, `-`, `+i`, `-i` or `i`) and then at least 1 letter from `I`, `X`, `Y`, `Z` (upper case, no spaces; at most 16384 letters); `x` and `z`, storage of `words(n)` words each, where `n` is the letter count.

**Result:** a Pauli string in your storage.

**It fails when:** the text has a bad byte or no letter (parse error with the position), it has more than 16384 letters (invalid input `n`), or the storage is too short (buffer too small). It writes nothing on failure.

**Method:** It reads the sign and then sets the `x` and `z` bits for each letter.

### write_pauli

**In plain words:** Writes a Pauli string as text, such as `+iXYZI`. Use it to show a result or to save it.

**Inputs:** `p`, a Pauli string; `w`, a text writer that takes the output.

**Result:** the text is sent to `w`: the sign (`+`, `+i`, `-` or `-i`) and one letter for each qubit.

**It fails when:** the writer `w` cannot take the next character.

**Method:** It writes the sign from the phase and then one letter for each qubit.

### parse_tableau

**In plain words:** Reads a Clifford operation from text such as `+Z,+X`. Use it to load a saved operation.

**Inputs:** `s`, the text: `2n` rows with commas between them, each a sign and `n` letters (at most 16384 letters); `bits` and `signs`, storage of `tableau_bits_len(n)` and `tableau_signs_len(n)` words.

**Result:** a tableau that uses your storage.

**It fails when:** the text is bad (parse error with the position), `n` is above 16384 (invalid input), the storage is too short (buffer too small), or the rows are not symplectic.

**Method:** It checks the whole text first, then it sets the bits and signs, then it checks the symplectic rule.

### write_tableau

**In plain words:** Writes a tableau as text. Use it to save or to show a Clifford operation.

**Inputs:** `t`, a tableau; `w`, a text writer.

**Result:** the rows as text, separated by commas, each with a sign and one letter for each qubit.

**It fails when:** the writer `w` cannot take the next character.

**Method:** It writes each row as a sign and letters.

## Gates

Each gate function changes a tableau. After the call, the tableau describes the old operation followed by the new gate. A qubit number is from 0 to one less than the number of qubits of the tableau. A tableau has 1 to 16384 qubits. On failure the tableau does not change.

### apply_h

**In plain words:** Adds the Hadamard gate to a tableau. The Hadamard gate swaps the roles of `X` and `Z` on one qubit.

**Inputs:** `t`, the tableau; `q`, the qubit number (0 to `n - 1`).

**Result:** the tableau is updated.

**It fails when:** `q` is not less than the number of qubits (invalid input `q`).

**Method:** It swaps the `x` and `z` bits of qubit `q` in each row and flips the sign when both are set.

### apply_s

**In plain words:** Adds the phase gate S to a tableau. It turns `X` into `Y` on one qubit.

**Inputs:** `t`, the tableau; `q`, the qubit number (0 to `n - 1`).

**Result:** the tableau is updated.

**It fails when:** `q` is not less than the number of qubits (invalid input `q`).

**Method:** It adds the `x` bit to the `z` bit of qubit `q` in each row and flips the sign when both are set.

### apply_s_dag

**In plain words:** Adds the gate that undoes S. Use it to take back an S gate.

**Inputs:** `t`, the tableau; `q`, the qubit number (0 to `n - 1`).

**Result:** the tableau is updated.

**It fails when:** `q` is not less than the number of qubits (invalid input `q`).

**Method:** It uses the same bit change as S with the sign rule for the inverse.

### apply_x

**In plain words:** Adds the Pauli `X` gate, the bit flip, to a tableau.

**Inputs:** `t`, the tableau; `q`, the qubit number (0 to `n - 1`).

**Result:** the tableau is updated.

**It fails when:** `q` is not less than the number of qubits (invalid input `q`).

**Method:** It flips the sign of each row that has `Z` or `Y` on qubit `q`.

### apply_y

**In plain words:** Adds the Pauli `Y` gate to a tableau.

**Inputs:** `t`, the tableau; `q`, the qubit number (0 to `n - 1`).

**Result:** the tableau is updated.

**It fails when:** `q` is not less than the number of qubits (invalid input `q`).

**Method:** It flips the sign of each row that has `X` or `Z` on qubit `q`.

### apply_z

**In plain words:** Adds the Pauli `Z` gate, the phase flip, to a tableau.

**Inputs:** `t`, the tableau; `q`, the qubit number (0 to `n - 1`).

**Result:** the tableau is updated.

**It fails when:** `q` is not less than the number of qubits (invalid input `q`).

**Method:** It flips the sign of each row that has `X` or `Y` on qubit `q`.

### apply_cx

**In plain words:** Adds the controlled-NOT gate. It flips the target qubit when the control qubit is set.

**Inputs:** `t`, the tableau; `control` and `target`, two different qubit numbers (0 to `n - 1`).

**Result:** the tableau is updated.

**It fails when:** a qubit number is too large, or `control` equals `target` (invalid input).

**Method:** It updates the bits of both qubits in each row and flips the sign by the gate rule.

### apply_cz

**In plain words:** Adds the controlled-Z gate. It flips the phase when both qubits are set. The order of the two qubits does not matter.

**Inputs:** `t`, the tableau; `a` and `b`, two different qubit numbers (0 to `n - 1`).

**Result:** the tableau is updated.

**It fails when:** a qubit number is too large, or `a` equals `b` (invalid input).

**Method:** It updates the bits of both qubits in each row and flips the sign by the gate rule.

### apply_swap

**In plain words:** Adds a swap of two qubits. Use it to move the contents of two qubits.

**Inputs:** `t`, the tableau; `a` and `b`, two different qubit numbers (0 to `n - 1`).

**Result:** the tableau is updated.

**It fails when:** a qubit number is too large, or `a` equals `b` (invalid input).

**Method:** It swaps the bits of the two qubits in each row.

## Circuits

A circuit is a list of gates of the type `Gate`, in time order.

### apply_gate

**In plain words:** Adds one gate of any kind to a tableau. Use it when the gate comes from data.

**Inputs:** `t`, the tableau (1 to 16384 qubits); `gate`, one value of `Gate` (`H`, `S`, `SDag`, `X`, `Y`, `Z`, `Cx`, `Cz` or `Swap`) with qubit numbers from 0 to `n - 1`.

**Result:** the tableau is updated.

**It fails when:** a qubit number is too large, or the two qubits of a two-qubit gate are equal (invalid input `gate`).

**Method:** It checks the gate and calls the function for that gate.

### apply_circuit

**In plain words:** Adds a whole list of gates to a tableau. It checks all gates first, so a bad list changes nothing.

**Inputs:** `t`, the tableau (1 to 16384 qubits); `gates`, a list of `Gate` values with qubit numbers from 0 to `n - 1`.

**Result:** the tableau is updated by all gates, in order.

**It fails when:** any gate has a qubit number that is too large or two equal qubits (invalid input `gate`). The tableau does not change.

**Method:** It checks each gate and then applies them in order.

## Conjugation and composition

### conjugate

**In plain words:** Tells you what a Clifford operation does to a Pauli string. Use it to follow an error through a circuit.

**Inputs:** `t`, a tableau; `p`, a Pauli string with the same number of qubits; `out`, a Pauli string for the result with that same number.

**Result:** `out` holds the changed string, with its exact phase.

**It fails when:** `p` or `out` has a different number of qubits than `t` (size mismatch). `out` does not change.

**Method:** It multiplies the rows of the tableau that match the letters of `p`.

### compose

**In plain words:** Joins two Clifford operations into one. The first runs before the second. Use it to merge two circuits into one tableau.

**Inputs:** `first` and `second`, tableaux with the same number of qubits (1 to 16384); `out`, a tableau for the result with that same number.

**Result:** `out` holds the operation "first, then second".

**It fails when:** `second` or `out` has a different number of qubits than `first` (size mismatch). `out` does not change.

**Method:** It conjugates each row of `first` by `second`.

### inverse

**In plain words:** Gives the operation that undoes a Clifford operation. Use it to run a circuit backward.

**Inputs:** `t`, a tableau; `out`, a tableau for the result with the same number of qubits.

**Result:** `out` holds the inverse operation.

**It fails when:** `out` has a different number of qubits than `t` (size mismatch). `out` does not change.

**Method:** It transposes the symplectic bit matrix and fixes the signs.

## Synthesis and random operations

### synthesis_bound

**In plain words:** Tells you how many gates you must make room for before you ask for a circuit. It is an upper limit.

**Inputs:** `n`, the number of qubits (a count; 1 to 16384).

**Result:** the largest number of gates that `synthesize` can write, which is `(5 n^2 + 7 n) / 2`.

**It fails when:** `n` is 0 or more than 16384 (invalid input `n`).

**Method:** It checks `n` and evaluates the formula with whole numbers.

### synthesize

**In plain words:** Builds a circuit of gates for a Clifford operation that you have as a tableau. Use it to turn a table into steps that a machine can run.

**Inputs:** `t`, the tableau to build; `work`, scratch storage for a tableau with the same number of qubits; `gates`, an output list of at least `synthesis_bound(n)` entries.

**Result:** the number `m` of gates written to `gates[..m]`. Applying them in order to the identity gives `t`. `work` ends as the identity.

**It fails when:** `work` has a different number of qubits than `t` (size mismatch), or `gates` is shorter than `synthesis_bound(n)` (buffer too small). Nothing is written then.

**Method:** It clears the rows one qubit at a time with Hadamard, S, CX and swap gates, and it records each gate.

### random_clifford

**In plain words:** Makes a random Clifford operation, where each possible operation is equally likely. Use it to test a program with random circuits.

**Inputs:** `out`, a tableau of 1 to 16384 qubits that takes the result; `rng`, a function that gives a random 64-bit word each time that you call it. You choose the source of randomness.

**Result:** `out` holds a random operation.

**It fails when:** a row is still not allowed after 1000 draws (invalid input `rng`). Then `out` is the identity. A good random source almost never does this.

**Method:** It draws each row at random until it has the correct commutation with the rows before it.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-pauli/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-pauli/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
