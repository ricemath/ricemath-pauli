# ricemath-pauli for Kotlin

**Languages:** [Rust](https://github.com/ricemath/ricemath-pauli/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-pauli/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-pauli/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-pauli/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-pauli/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-pauli/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-pauli/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-pauli/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-pauli/blob/main/docs/pages/under-construction.md#ada) | [Kotlin](https://github.com/ricemath/ricemath-pauli/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-pauli/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-pauli/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-pauli/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-pauli/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-pauli/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-pauli/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-pauli/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-pauli/blob/main/vb/README.md)

## In plain words

This library helps you work with Pauli strings and Clifford tableaux from Kotlin.
A Pauli string is a row of the letters I, X, Y and Z, one for each qubit, with a sign.
A tableau stores a Clifford operation, the kind of quantum step that turns a Pauli string into another one.
The answers are exact: the library uses whole numbers and bits only, so there is no rounding.
There are no `float` or `double` forms, no uncertain results, no standard deviation and no `bulk` or `batch` calls, because no function of the library uses real numbers.

The Kotlin package is a thin layer over the Java classes of this library. It uses named and default arguments. It does no calculation of its own.

## Install

Use it on the desktop or on a server JVM with Java 22 or later. It does not run on Android.
You need Java 22 or later, `kotlinc` and a Rust toolchain. Build it from the source folder. From the repository root:

```
cargo build --release -p ricemath-pauli-capi
mkdir -p build/java build/kotlin
javac --release 22 -d build/java $(find java/src/main/java -name '*.java')
kotlinc -jvm-target 22 -cp build/java -d build/kotlin $(find kotlin/src/main/kotlin -name '*.kt')
kotlinc -jvm-target 22 -cp build/java:build/kotlin -d build YourProgram.kt
java --enable-native-access=ALL-UNNAMED -Dricemath.pauli.lib=$PWD/target/release/libricemath_pauli_capi.so \
  -cp build/java:build/kotlin:build:/path/to/kotlin-stdlib.jar YourProgramKt
```

The package is `com.ricemath.pauli.kotlin`. The property `ricemath.pauli.lib` names the C library. On macOS the file is `libricemath_pauli_capi.dylib`. On Windows it is `ricemath_pauli_capi.dll`.
The file `kotlin-stdlib.jar` is in the `lib` folder of your Kotlin compiler.

## Example

```kotlin
import com.ricemath.pauli.kotlin.*

fun main() {
    var t = tableauIdentity(2)
    t = applyH(t, 0)
    t = applyCx(t, 0, 1)
    println(conjugate(t, parsePauli("+ZI")))
}
```

Output:

```text
+XX
```

The values are immutable. A function that changes a tableau gives a new tableau.
The results have field names: a `PauliString` has `n`, `x`, `z` and `phase`; a `Tableau` has `n`, `bits` and `signs`; a `Gate` has `kind`, `a` and `b`; a `Measurement` has `outcome`, `random` and `state`.
Each call uses its own memory and keeps nothing after it returns. The functions are safe to call from more than one thread.

## Errors

When the library rejects an input, the function throws `PauliException`. It is an unchecked exception.
`e.kind()` is one of `INVALID_INPUT`, `SIZE_MISMATCH`, `NOT_SYMPLECTIC`, `PARSE`, `BUFFER_TOO_SMALL`, `NULL_POINTER`, `PANIC` and `UNKNOWN_ERROR`.
The other fields are `argumentPosition()`, `field()`, `reason()`, `expected()`, `found()`, `index()`, `expectedValue()` and `foundValue()`.
The program goes on after the exception.

```kotlin
try {
    parsePauli("QQ")
} catch (e: PauliException) {
    println(e.kind())
}
```

A random source that you give is a function `() -> Long`. When it throws, the call stops and the same exception is thrown again.

## Results with a standard deviation

No function of this library gives a result with a standard deviation or a note. The answers are exact.

## Functions

Values: `PauliString`, `Tableau`, `Gate` and `ZCircuit` are the Java records. A slice is a `LongArray` or an `Array<Gate>`. A qubit number is a `Long`; a count of qubits is an `Int`. The constants `GATE_H`, `GATE_S`, `GATE_CX` and the others name the gate kinds. A function has no `float` form, because it uses no real numbers.

Not in this language: error_kind, error_kind_name

- `error_kind`: the exception class `PauliException` holds the kind as the enum `ErrorKind`, so a status code never goes back to the caller as a number.
- `error_kind_name`: the name of the kind is the name of the enum value (`ErrorKind.name()`).

| Function | Kotlin call | Inputs (unit) | Result (unit) |
| --- | --- | --- | --- |
| `words` | `words(n: Long)` | whole numbers, bits, text (no unit) | `Long` (no unit) |
| `tableau_bits_len` | `tableauBitsLen(n: Long)` | whole numbers, bits, text (no unit) | `Long` (no unit) |
| `tableau_signs_len` | `tableauSignsLen(n: Long)` | whole numbers, bits, text (no unit) | `Long` (no unit) |
| `synthesis_bound` | `synthesisBound(n: Long)` | whole numbers, bits, text (no unit) | `Long` (no unit) |
| `pauli_to_z_bound` | `pauliToZBound(n: Long)` | whole numbers, bits, text (no unit) | `Long` (no unit) |
| `identity` | `identity(n: Int)` | whole numbers, bits, text (no unit) | `PauliString` (no unit) |
| `letter` | `letter(p: PauliString, q: Long)` | whole numbers, bits, text (no unit) | `Int` (no unit) |
| `set_letter` | `setLetter(p: PauliString, q: Long, letter: Int)` | whole numbers, bits, text (no unit) | `PauliString` (no unit) |
| `weight` | `weight(p: PauliString)` | whole numbers, bits, text (no unit) | `Long` (no unit) |
| `support` | `support(p: PauliString)` | whole numbers, bits, text (no unit) | `LongArray` (no unit) |
| `product` | `product(x: PauliString, y: PauliString)` | whole numbers, bits, text (no unit) | `PauliString` (no unit) |
| `symplectic_inner_product` | `symplecticInnerProduct(x: PauliString, y: PauliString)` | whole numbers, bits, text (no unit) | `Int` (no unit) |
| `commutes` | `commutes(x: PauliString, y: PauliString)` | whole numbers, bits, text (no unit) | `Boolean` (no unit) |
| `apply_h` | `applyH(t: Tableau, q: Long)` | whole numbers, bits, text (no unit) | `Tableau` (no unit) |
| `apply_s` | `applyS(t: Tableau, q: Long)` | whole numbers, bits, text (no unit) | `Tableau` (no unit) |
| `apply_s_dag` | `applySDag(t: Tableau, q: Long)` | whole numbers, bits, text (no unit) | `Tableau` (no unit) |
| `apply_x` | `applyX(t: Tableau, q: Long)` | whole numbers, bits, text (no unit) | `Tableau` (no unit) |
| `apply_y` | `applyY(t: Tableau, q: Long)` | whole numbers, bits, text (no unit) | `Tableau` (no unit) |
| `apply_z` | `applyZ(t: Tableau, q: Long)` | whole numbers, bits, text (no unit) | `Tableau` (no unit) |
| `apply_sqrt_x` | `applySqrtX(t: Tableau, q: Long)` | whole numbers, bits, text (no unit) | `Tableau` (no unit) |
| `apply_sqrt_x_dag` | `applySqrtXDag(t: Tableau, q: Long)` | whole numbers, bits, text (no unit) | `Tableau` (no unit) |
| `apply_sqrt_y` | `applySqrtY(t: Tableau, q: Long)` | whole numbers, bits, text (no unit) | `Tableau` (no unit) |
| `apply_sqrt_y_dag` | `applySqrtYDag(t: Tableau, q: Long)` | whole numbers, bits, text (no unit) | `Tableau` (no unit) |
| `apply_cx` | `applyCx(t: Tableau, control: Long, target: Long)` | whole numbers, bits, text (no unit) | `Tableau` (no unit) |
| `apply_cy` | `applyCy(t: Tableau, control: Long, target: Long)` | whole numbers, bits, text (no unit) | `Tableau` (no unit) |
| `apply_cz` | `applyCz(t: Tableau, x: Long, y: Long)` | whole numbers, bits, text (no unit) | `Tableau` (no unit) |
| `apply_swap` | `applySwap(t: Tableau, x: Long, y: Long)` | whole numbers, bits, text (no unit) | `Tableau` (no unit) |
| `apply_iswap` | `applyIswap(t: Tableau, x: Long, y: Long)` | whole numbers, bits, text (no unit) | `Tableau` (no unit) |
| `apply_iswap_dag` | `applyIswapDag(t: Tableau, x: Long, y: Long)` | whole numbers, bits, text (no unit) | `Tableau` (no unit) |
| `apply_sqrt_xx` | `applySqrtXx(t: Tableau, x: Long, y: Long)` | whole numbers, bits, text (no unit) | `Tableau` (no unit) |
| `apply_sqrt_xx_dag` | `applySqrtXxDag(t: Tableau, x: Long, y: Long)` | whole numbers, bits, text (no unit) | `Tableau` (no unit) |
| `apply_sqrt_yy` | `applySqrtYy(t: Tableau, x: Long, y: Long)` | whole numbers, bits, text (no unit) | `Tableau` (no unit) |
| `apply_sqrt_yy_dag` | `applySqrtYyDag(t: Tableau, x: Long, y: Long)` | whole numbers, bits, text (no unit) | `Tableau` (no unit) |
| `apply_sqrt_zz` | `applySqrtZz(t: Tableau, x: Long, y: Long)` | whole numbers, bits, text (no unit) | `Tableau` (no unit) |
| `apply_sqrt_zz_dag` | `applySqrtZzDag(t: Tableau, x: Long, y: Long)` | whole numbers, bits, text (no unit) | `Tableau` (no unit) |
| `tableau_identity` | `tableauIdentity(n: Int)` | whole numbers, bits, text (no unit) | `Tableau` (no unit) |
| `is_symplectic` | `isSymplectic(n: Int, bits: LongArray)` | whole numbers, bits, text (no unit) | `Boolean` (no unit) |
| `tableau_row` | `tableauRow(t: Tableau, r: Long)` | whole numbers, bits, text (no unit) | `PauliString` (no unit) |
| `apply_gate` | `applyGate(t: Tableau, gate: Gate)` | whole numbers, bits, text (no unit) | `Tableau` (no unit) |
| `apply_circuit` | `applyCircuit(t: Tableau, gates: Array<Gate>)` | whole numbers, bits, text (no unit) | `Tableau` (no unit) |
| `conjugate` | `conjugate(t: Tableau, p: PauliString)` | whole numbers, bits, text (no unit) | `PauliString` (no unit) |
| `conjugate_inverse` | `conjugateInverse(t: Tableau, p: PauliString)` | whole numbers, bits, text (no unit) | `PauliString` (no unit) |
| `compose` | `compose(first: Tableau, second: Tableau)` | whole numbers, bits, text (no unit) | `Tableau` (no unit) |
| `inverse` | `inverse(t: Tableau)` | whole numbers, bits, text (no unit) | `Tableau` (no unit) |
| `random_clifford` | `randomClifford(n: Int, source: () -> Long)` | whole numbers, bits, text (no unit) | `Tableau` (no unit) |
| `random_pauli` | `randomPauli(n: Int, source: () -> Long)` | whole numbers, bits, text (no unit) | `PauliString` (no unit) |
| `random_pauli_nonidentity` | `randomPauliNonidentity(n: Int, source: () -> Long)` | whole numbers, bits, text (no unit) | `PauliString` (no unit) |
| `synthesize` | `synthesize(t: Tableau)` | whole numbers, bits, text (no unit) | `Array<Gate>` (no unit) |
| `parse_pauli` | `parsePauli(s: String)` | whole numbers, bits, text (no unit) | `PauliString` (no unit) |
| `parse_pauli_sparse` | `parsePauliSparse(s: String, n: Int)` | whole numbers, bits, text (no unit) | `PauliString` (no unit) |
| `parse_pauli_reversed` | `parsePauliReversed(s: String)` | whole numbers, bits, text (no unit) | `PauliString` (no unit) |
| `write_pauli` | `writePauli(p: PauliString)` | whole numbers, bits, text (no unit) | `String` (no unit) |
| `write_pauli_sparse` | `writePauliSparse(p: PauliString)` | whole numbers, bits, text (no unit) | `String` (no unit) |
| `write_pauli_reversed` | `writePauliReversed(p: PauliString)` | whole numbers, bits, text (no unit) | `String` (no unit) |
| `parse_tableau` | `parseTableau(s: String)` | whole numbers, bits, text (no unit) | `Tableau` (no unit) |
| `write_tableau` | `writeTableau(t: Tableau)` | whole numbers, bits, text (no unit) | `String` (no unit) |
| `version` | `version()` | whole numbers, bits, text (no unit) | `String` (no unit) |
| `invert_circuit` | `invertCircuit(n: Int, gates: Array<Gate>)` | whole numbers, bits, text (no unit) | `Array<Gate>` (no unit) |
| `cancel_inverse_pairs` | `cancelInversePairs(n: Int, gates: Array<Gate>)` | whole numbers, bits, text (no unit) | `Array<Gate>` (no unit) |
| `propagate_pauli` | `propagatePauli(gates: Array<Gate>, p: PauliString)` | whole numbers, bits, text (no unit) | `PauliString` (no unit) |
| `propagate_pauli_back` | `propagatePauliBack(gates: Array<Gate>, p: PauliString)` | whole numbers, bits, text (no unit) | `PauliString` (no unit) |
| `pauli_to_z_circuit` | `pauliToZCircuit(p: PauliString)` | whole numbers, bits, text (no unit) | `ZCircuit` (no unit) |
| `state_work_len` | `stateWorkLen(n: Long)` | whole numbers, bits, text (no unit) | `Long` (no unit) |
| `canonical_rows_len` | `canonicalRowsLen(n: Long)` | whole numbers, bits, text (no unit) | `Long` (no unit) |
| `zero_state` | `zeroState(n: Int)` | whole numbers, bits, text (no unit) | `Tableau` (no unit) |
| `state_apply_gate` | `stateApplyGate(t: Tableau, gate: Gate)` | whole numbers, bits, text (no unit) | `Tableau` (no unit) |
| `state_apply_circuit` | `stateApplyCircuit(t: Tableau, gates: Array<Gate>)` | whole numbers, bits, text (no unit) | `Tableau` (no unit) |
| `measure_z` | `measureZ(t: Tableau, qubit: Long, randomBit: Boolean = false)` | whole numbers, bits, text (no unit) | `Measurement` (no unit) |
| `measure_pauli` | `measurePauli(t: Tableau, p: PauliString, randomBit: Boolean = false)` | whole numbers, bits, text (no unit) | `Measurement` (no unit) |
| `reset_z` | `resetZ(t: Tableau, qubit: Long, randomBit: Boolean = false)` | whole numbers, bits, text (no unit) | `Measurement` (no unit) |
| `expectation` | `expectation(t: Tableau, p: PauliString)` | whole numbers, bits, text (no unit) | `Int` (no unit) |
| `stabilizer_canonical_form` | `stabilizerCanonicalForm(t: Tableau)` | whole numbers, bits, text (no unit) | `Array<LongArray>` (no unit) |
| `states_equal` | `statesEqual(x: Tableau, y: Tableau)` | whole numbers, bits, text (no unit) | `Boolean` (no unit) |

The state functions `zero_state`, `state_apply_gate`, `state_apply_circuit`, `measure_z`, `measure_pauli`, `reset_z`, `expectation`, `stabilizer_canonical_form`, `states_equal`, `state_work_len` and `canonical_rows_len` work on a state kept as a `Tableau`. They throw `PauliException` of kind `INVALID_INPUT`, `SIZE_MISMATCH` or `BUFFER_TOO_SMALL` when an input is wrong. `measureZ(bell, 0)` has `randomBit` set to `false` by default.

### words

**In plain words:** Tells you how many 64-bit blocks you need to hold one bit for each of `n` qubits. Use it before you make storage for a Pauli string.
**Inputs:** `n`, the number of qubits (any whole number from 0). **Result:** the number of words, `n` divided by 64, rounded up. **It fails when:** never. **Method:** It divides `n` by 64 and rounds up.

**Kotlin:** `words(...)`

### tableau_bits_len

**In plain words:** Tells you how long the `bits` storage of a tableau must be. Use it before you make a tableau.
**Inputs:** `n`, the number of qubits (1 to 16384). **Result:** the number of words, 4 times `n` times `words(n)`. **It fails when:** `n` is 0 or more than 16384 (invalid input `n`). **Method:** It checks `n` and then multiplies.

**Kotlin:** `tableauBitsLen(...)`

### tableau_signs_len

**In plain words:** Tells you how long the `signs` storage of a tableau must be. There is one sign for each of the `2n` rows.
**Inputs:** `n`, the number of qubits (1 to 16384). **Result:** the number of words, `words(2n)`. **It fails when:** `n` is 0 or more than 16384 (invalid input `n`). **Method:** It checks `n` and then rounds `2n` bits up to words.

**Kotlin:** `tableauSignsLen(...)`

### is_symplectic

**In plain words:** Tells you if the bits of a table can come from a real Clifford operation. Use it to check data that you read from a file or from a user.
**Inputs:** `n`, the number of qubits (1 to 16384); `bits`, exactly `tableau_bits_len(n)` words, with no bit set at or above `n`. **Result:** `true` if the rows obey the symplectic rule, else `false`. **It fails when:** `n` is out of range, a bit at or above `n` is set, or `bits` has the wrong length. **Method:** It checks the commutation of each pair of rows with bit operations.

**Kotlin:** `isSymplectic(...)`

### weight

**In plain words:** Tells you how many qubits a Pauli string changes. Use it to measure how large an error is.
**Inputs:** `p`, a Pauli string. **Result:** a count from 0 to the number of qubits; the phase does not matter and a `Y` counts once. **It fails when:** never. **Method:** It counts the qubits where the `x` bit or the `z` bit is set.

**Kotlin:** `weight(...)`

### support

**In plain words:** Gives you the list of qubits that a Pauli string changes. Use it to find where an error sits.
**Inputs:** `p`, a Pauli string. **Result:** the qubit numbers, from low to high, one at a time. **It fails when:** never. **Method:** It scans the combined `x` and `z` bits for set bits.

**Kotlin:** `support(...)`

### product

**In plain words:** Multiplies two Pauli strings and gives the exact phase of the result. Use it when you join two errors or two checks.
**Inputs:** `a` and `b`, Pauli strings with the same number of qubits; `out`, a Pauli string for the result with that same number. **Result:** `out` holds `a` times `b`, with the correct phase. **It fails when:** `b` or `out` has a different number of qubits than `a` (size mismatch). **Method:** It combines the bits with exclusive or and counts the phase turns from the letters.

**Kotlin:** `product(...)`

### commutes

**In plain words:** Tells you if two Pauli strings can swap places without a sign change. Use it to test if two checks can be measured together.
**Inputs:** `a` and `b`, Pauli strings with the same number of qubits. **Result:** `true` if they commute, `false` if they anticommute. **It fails when:** `b` has a different number of qubits than `a` (size mismatch). **Method:** It computes the symplectic inner product and tests whether it is 0.

**Kotlin:** `commutes(...)`

### symplectic_inner_product

**In plain words:** Gives 0 when two Pauli strings commute and 1 when they anticommute. Use it when you want a number, for example to fill a matrix.
**Inputs:** `a` and `b`, Pauli strings with the same number of qubits. **Result:** 0 or 1. **It fails when:** `b` has a different number of qubits than `a` (size mismatch). **Method:** It takes the parity of the bits of `x_a` with `z_b` and of `z_a` with `x_b`.

**Kotlin:** `symplecticInnerProduct(...)`

### parse_pauli

**In plain words:** Reads a Pauli string from text such as `-XZI`. Use it to take input from a file or a person.
**Inputs:** `s`, the text: an optional sign (`+`, `-`, `+i`, `-i` or `i`) and then 1 to 16384 letters from `I`, `X`, `Y`, `Z` (upper case, no spaces); `x` and `z`, storage of `words(n)` words each, where `n` is the letter count. **Result:** a Pauli string in your storage. **It fails when:** the text has a bad byte or no letter (parse error with the position), it has more than 16384 letters (invalid input `n`), or the storage is too short (buffer too small); nothing is written. **Method:** It reads the sign and then sets the `x` and `z` bits for each letter.

**Kotlin:** `parsePauli(...)`

### write_pauli

**In plain words:** Writes a Pauli string as text, such as `+iXYZI`. Use it to show a result or to save it.
**Inputs:** `p`, a Pauli string; `w`, a text writer that takes the output. **Result:** the sign (`+`, `+i`, `-` or `-i`) and one letter for each qubit, sent to `w`. **It fails when:** the writer `w` cannot take the next character. **Method:** It writes the sign from the phase and then one letter for each qubit.

**Kotlin:** `writePauli(...)`

### parse_tableau

**In plain words:** Reads a Clifford operation from text such as `+Z,+X`. Use it to load a saved operation.
**Inputs:** `s`, the text: `2n` rows with commas between them, each a sign and `n` letters (at most 16384); `bits` and `signs`, storage of `tableau_bits_len(n)` and `tableau_signs_len(n)` words. **Result:** a tableau that uses your storage. **It fails when:** the text is bad (parse error with the position), `n` is above 16384 (invalid input), the storage is too short (buffer too small), or the rows are not symplectic. **Method:** It checks the whole text first, then sets the bits and signs, then checks the symplectic rule.

**Kotlin:** `parseTableau(...)`

### write_tableau

**In plain words:** Writes a tableau as text. Use it to save or to show a Clifford operation.
**Inputs:** `t`, a tableau; `w`, a text writer. **Result:** the rows as text, separated by commas, each with a sign and one letter for each qubit. **It fails when:** the writer `w` cannot take the next character. **Method:** It writes each row as a sign and letters.

**Kotlin:** `writeTableau(...)`

### apply_h

**In plain words:** Adds the Hadamard gate to a tableau. The Hadamard gate swaps the roles of `X` and `Z` on one qubit.
**Inputs:** `t`, the tableau; `q`, the qubit number. **Result:** the tableau is updated. **It fails when:** `q` is not less than the number of qubits. **Method:** It swaps the `x` and `z` bits of qubit `q` in each row and flips the sign when both are set.

**Kotlin:** `applyH(...)`

### apply_s

**In plain words:** Adds the phase gate S to a tableau. It turns `X` into `Y` on one qubit.
**Inputs:** `t`, the tableau; `q`, the qubit number. **Result:** the tableau is updated. **It fails when:** `q` is not less than the number of qubits. **Method:** It adds the `x` bit to the `z` bit of qubit `q` in each row and flips the sign when both are set.

**Kotlin:** `applyS(...)`

### apply_s_dag

**In plain words:** Adds the gate that undoes S. Use it to take back an S gate.
**Inputs:** `t`, the tableau; `q`, the qubit number. **Result:** the tableau is updated. **It fails when:** `q` is not less than the number of qubits. **Method:** It uses the same bit change as S with the sign rule for the inverse.

**Kotlin:** `applySDag(...)`

### apply_x

**In plain words:** Adds the Pauli `X` gate, the bit flip, to a tableau.
**Inputs:** `t`, the tableau; `q`, the qubit number. **Result:** the tableau is updated. **It fails when:** `q` is not less than the number of qubits. **Method:** It flips the sign of each row that has `Z` or `Y` on qubit `q`.

**Kotlin:** `applyX(...)`

### apply_y

**In plain words:** Adds the Pauli `Y` gate to a tableau.
**Inputs:** `t`, the tableau; `q`, the qubit number. **Result:** the tableau is updated. **It fails when:** `q` is not less than the number of qubits. **Method:** It flips the sign of each row that has `X` or `Z` on qubit `q`.

**Kotlin:** `applyY(...)`

### apply_z

**In plain words:** Adds the Pauli `Z` gate, the phase flip, to a tableau.
**Inputs:** `t`, the tableau; `q`, the qubit number. **Result:** the tableau is updated. **It fails when:** `q` is not less than the number of qubits. **Method:** It flips the sign of each row that has `X` or `Y` on qubit `q`.

**Kotlin:** `applyZ(...)`

### apply_cx

**In plain words:** Adds the controlled-NOT gate. It flips the target qubit when the control qubit is set.
**Inputs:** `t`, the tableau; `control` and `target`, two different qubit numbers. **Result:** the tableau is updated. **It fails when:** a qubit number is too large, or `control` equals `target`. **Method:** It updates the bits of both qubits in each row and flips the sign by the gate rule.

**Kotlin:** `applyCx(...)`

### apply_cz

**In plain words:** Adds the controlled-Z gate. It flips the phase when both qubits are set. The order of the two qubits does not matter.
**Inputs:** `t`, the tableau; `a` and `b`, two different qubit numbers. **Result:** the tableau is updated. **It fails when:** a qubit number is too large, or `a` equals `b`. **Method:** It updates the bits of both qubits in each row and flips the sign by the gate rule.

**Kotlin:** `applyCz(...)`

### apply_swap

**In plain words:** Adds a swap of two qubits. Use it to move the contents of two qubits.
**Inputs:** `t`, the tableau; `a` and `b`, two different qubit numbers. **Result:** the tableau is updated. **It fails when:** a qubit number is too large, or `a` equals `b`. **Method:** It swaps the bits of the two qubits in each row.

**Kotlin:** `applySwap(...)`

### apply_gate

**In plain words:** Adds one gate of any kind to a tableau. Use it when the gate comes from data.
**Inputs:** `t`, the tableau; `gate`, one value of `Gate` (`H`, `S`, `SDag`, `X`, `Y`, `Z`, `Cx`, `Cz` or `Swap`) with qubit numbers from 0 to `n - 1`. **Result:** the tableau is updated. **It fails when:** a qubit number is too large, or the two qubits of a two-qubit gate are equal (invalid input `gate`). **Method:** It checks the gate and calls the function for that gate.

**Kotlin:** `applyGate(...)`

### apply_circuit

**In plain words:** Adds a whole list of gates to a tableau. It checks all gates first, so a bad list changes nothing.
**Inputs:** `t`, the tableau; `gates`, a list of `Gate` values with qubit numbers from 0 to `n - 1`. **Result:** the tableau is updated by all gates, in order. **It fails when:** any gate has a qubit number that is too large or two equal qubits (invalid input `gate`); the tableau does not change. **Method:** It checks each gate and then applies them in order.

**Kotlin:** `applyCircuit(...)`

### conjugate

**In plain words:** Tells you what a Clifford operation does to a Pauli string. Use it to follow an error through a circuit.
**Inputs:** `t`, a tableau; `p`, a Pauli string with the same number of qubits; `out`, a Pauli string for the result with that same number. **Result:** `out` holds the changed string, with its exact phase. **It fails when:** `p` or `out` has a different number of qubits than `t` (size mismatch); `out` does not change. **Method:** It multiplies the rows of the tableau that match the letters of `p`.

**Kotlin:** `conjugate(...)`

### compose

**In plain words:** Joins two Clifford operations into one. The first runs before the second. Use it to merge two circuits into one tableau.
**Inputs:** `first` and `second`, tableaux with the same number of qubits; `out`, a tableau for the result with that same number. **Result:** `out` holds the operation "first, then second". **It fails when:** `second` or `out` has a different number of qubits than `first` (size mismatch); `out` does not change. **Method:** It conjugates each row of `first` by `second`.

**Kotlin:** `compose(...)`

### inverse

**In plain words:** Gives the operation that undoes a Clifford operation. Use it to run a circuit backward.
**Inputs:** `t`, a tableau; `out`, a tableau for the result with the same number of qubits. **Result:** `out` holds the inverse operation. **It fails when:** `out` has a different number of qubits than `t` (size mismatch); `out` does not change. **Method:** It transposes the symplectic bit matrix and fixes the signs.

**Kotlin:** `inverse(...)`

### synthesis_bound

**In plain words:** Tells you how many gates you must make room for before you ask for a circuit. It is an upper limit.
**Inputs:** `n`, the number of qubits (1 to 16384). **Result:** the largest number of gates that `synthesize` can write, `(5 n^2 + 7 n) / 2`. **It fails when:** `n` is 0 or more than 16384 (invalid input `n`). **Method:** It checks `n` and evaluates the formula with whole numbers.

**Kotlin:** `synthesisBound(...)`

### synthesize

**In plain words:** Builds a circuit of gates for a Clifford operation that you have as a tableau. Use it to turn a table into steps that a machine can run.
**Inputs:** `t`, the tableau to build; `work`, scratch storage for a tableau with the same number of qubits; `gates`, an output list of at least `synthesis_bound(n)` entries. **Result:** the number `m` of gates written to `gates[..m]`; applied in order to the identity they give `t`; `work` ends as the identity. **It fails when:** `work` has a different number of qubits than `t` (size mismatch), or `gates` is too short (buffer too small); nothing is written. **Method:** It clears the rows one qubit at a time with Hadamard, S, CX and swap gates, and it records each gate.

**Kotlin:** `synthesize(...)`

### random_clifford

**In plain words:** Makes a random Clifford operation, where each possible operation is equally likely. Use it to test a program with random circuits.
**Inputs:** `out`, a tableau of 1 to 16384 qubits that takes the result; `rng`, a function that gives a random 64-bit word each time that you call it. **Result:** `out` holds a random operation. **It fails when:** a row is still not allowed after 1000 draws (invalid input `rng`); then `out` is the identity. A good random source almost never does this. **Method:** It draws each row at random until it has the correct commutation with the rows before it.

**Kotlin:** `randomClifford(...)`

### pauli_to_z_bound

**In plain words:** Tells you the largest number of gates needed to turn a nonidentity Pauli string into one Z letter.

**Kotlin:** `pauliToZBound(...)`

### conjugate_inverse

**In plain words:** Tells you how a Pauli string changes when you undo a Clifford operation.

**Kotlin:** `conjugateInverse(...)`

### invert_circuit

**In plain words:** Gives you the circuit that undoes a list of gates.

**Kotlin:** `invertCircuit(...)`

### cancel_inverse_pairs

**In plain words:** Removes adjacent gates that undo each other. It can find more pairs after a removal.

**Kotlin:** `cancelInversePairs(...)`

### propagate_pauli

**In plain words:** Follows a Pauli string forward through a circuit.

**Kotlin:** `propagatePauli(...)`

### propagate_pauli_back

**In plain words:** Follows a Pauli string backward through a circuit.

**Kotlin:** `propagatePauliBack(...)`

### pauli_to_z_circuit

**In plain words:** Builds gates that turn a nonidentity Pauli string into one positive Z letter.

**Kotlin:** `pauliToZCircuit(...)`

### random_pauli

**In plain words:** Makes a random Pauli string with a real sign. Each string, including the identity, is equally likely.

**Kotlin:** `randomPauli(...)`

### random_pauli_nonidentity

**In plain words:** Makes a random Pauli string with a real sign and at least one letter other than I.

**Kotlin:** `randomPauliNonidentity(...)`

### error_kind

**In plain words:** Gives the error category number from an encoded C status code.

**Kotlin:** `errorKind(...)`

### identity

**In plain words:** Gives the Pauli string with the letter `I` on every qubit.
**Inputs:** `n` for the number of qubits. **Result:** a new value. **It fails when:** an argument is out of range (a `PauliException` with kind `INVALID_INPUT`).

**Kotlin:** `identity(...)`

### letter

**In plain words:** Tells you which letter a Pauli string has on one qubit. The result is `Pauli.LETTER_I`, `LETTER_X`, `LETTER_Y` or `LETTER_Z`.
**Inputs:** the Pauli string or tableau and the qubit numbers. **Result:** a new value. **It fails when:** an argument is out of range (a `PauliException` with kind `INVALID_INPUT`).

**Kotlin:** `letter(...)`

### set_letter

**In plain words:** Gives a copy of a Pauli string with one letter changed.
**Inputs:** the Pauli string or tableau and the qubit numbers. **Result:** a new value. **It fails when:** an argument is out of range (a `PauliException` with kind `INVALID_INPUT`).

**Kotlin:** `setLetter(...)`

### tableau_identity

**In plain words:** Gives the tableau of the operation that does nothing.
**Inputs:** `n` for the number of qubits. **Result:** a new value. **It fails when:** an argument is out of range (a `PauliException` with kind `INVALID_INPUT`).

**Kotlin:** `tableauIdentity(...)`

### tableau_row

**In plain words:** Gives one row of a tableau as a Pauli string. Rows 0 to n - 1 are the images of X, rows n to 2n - 1 the images of Z.
**Inputs:** the Pauli string or tableau and the qubit numbers. **Result:** a new value. **It fails when:** an argument is out of range (a `PauliException` with kind `INVALID_INPUT`).

**Kotlin:** `tableauRow(...)`

### apply_sqrt_x

**In plain words:** Applies the gate `sqrt x` and gives the new tableau. The old tableau does not change.
**Inputs:** the Pauli string or tableau and the qubit numbers. **Result:** a new value. **It fails when:** an argument is out of range (a `PauliException` with kind `INVALID_INPUT`).

**Kotlin:** `applySqrtX(...)`

### apply_sqrt_x_dag

**In plain words:** Applies the gate `sqrt x dag` and gives the new tableau. The old tableau does not change.
**Inputs:** the Pauli string or tableau and the qubit numbers. **Result:** a new value. **It fails when:** an argument is out of range (a `PauliException` with kind `INVALID_INPUT`).

**Kotlin:** `applySqrtXDag(...)`

### apply_sqrt_y

**In plain words:** Applies the gate `sqrt y` and gives the new tableau. The old tableau does not change.
**Inputs:** the Pauli string or tableau and the qubit numbers. **Result:** a new value. **It fails when:** an argument is out of range (a `PauliException` with kind `INVALID_INPUT`).

**Kotlin:** `applySqrtY(...)`

### apply_sqrt_y_dag

**In plain words:** Applies the gate `sqrt y dag` and gives the new tableau. The old tableau does not change.
**Inputs:** the Pauli string or tableau and the qubit numbers. **Result:** a new value. **It fails when:** an argument is out of range (a `PauliException` with kind `INVALID_INPUT`).

**Kotlin:** `applySqrtYDag(...)`

### apply_cy

**In plain words:** Applies the gate `cy` and gives the new tableau. The old tableau does not change.
**Inputs:** the Pauli string or tableau and the qubit numbers. **Result:** a new value. **It fails when:** an argument is out of range (a `PauliException` with kind `INVALID_INPUT`).

**Kotlin:** `applyCy(...)`

### apply_iswap

**In plain words:** Applies the gate `iswap` and gives the new tableau. The old tableau does not change.
**Inputs:** the Pauli string or tableau and the qubit numbers. **Result:** a new value. **It fails when:** an argument is out of range (a `PauliException` with kind `INVALID_INPUT`).

**Kotlin:** `applyIswap(...)`

### apply_iswap_dag

**In plain words:** Applies the gate `iswap dag` and gives the new tableau. The old tableau does not change.
**Inputs:** the Pauli string or tableau and the qubit numbers. **Result:** a new value. **It fails when:** an argument is out of range (a `PauliException` with kind `INVALID_INPUT`).

**Kotlin:** `applyIswapDag(...)`

### apply_sqrt_xx

**In plain words:** Applies the gate `sqrt xx` and gives the new tableau. The old tableau does not change.
**Inputs:** the Pauli string or tableau and the qubit numbers. **Result:** a new value. **It fails when:** an argument is out of range (a `PauliException` with kind `INVALID_INPUT`).

**Kotlin:** `applySqrtXx(...)`

### apply_sqrt_xx_dag

**In plain words:** Applies the gate `sqrt xx dag` and gives the new tableau. The old tableau does not change.
**Inputs:** the Pauli string or tableau and the qubit numbers. **Result:** a new value. **It fails when:** an argument is out of range (a `PauliException` with kind `INVALID_INPUT`).

**Kotlin:** `applySqrtXxDag(...)`

### apply_sqrt_yy

**In plain words:** Applies the gate `sqrt yy` and gives the new tableau. The old tableau does not change.
**Inputs:** the Pauli string or tableau and the qubit numbers. **Result:** a new value. **It fails when:** an argument is out of range (a `PauliException` with kind `INVALID_INPUT`).

**Kotlin:** `applySqrtYy(...)`

### apply_sqrt_yy_dag

**In plain words:** Applies the gate `sqrt yy dag` and gives the new tableau. The old tableau does not change.
**Inputs:** the Pauli string or tableau and the qubit numbers. **Result:** a new value. **It fails when:** an argument is out of range (a `PauliException` with kind `INVALID_INPUT`).

**Kotlin:** `applySqrtYyDag(...)`

### apply_sqrt_zz

**In plain words:** Applies the gate `sqrt zz` and gives the new tableau. The old tableau does not change.
**Inputs:** the Pauli string or tableau and the qubit numbers. **Result:** a new value. **It fails when:** an argument is out of range (a `PauliException` with kind `INVALID_INPUT`).

**Kotlin:** `applySqrtZz(...)`

### apply_sqrt_zz_dag

**In plain words:** Applies the gate `sqrt zz dag` and gives the new tableau. The old tableau does not change.
**Inputs:** the Pauli string or tableau and the qubit numbers. **Result:** a new value. **It fails when:** an argument is out of range (a `PauliException` with kind `INVALID_INPUT`).

**Kotlin:** `applySqrtZzDag(...)`

### parse_pauli_sparse

**In plain words:** Reads a Pauli string in the sparse text form.
**Inputs:** the Pauli string or tableau and the qubit numbers. **Result:** a new value. **It fails when:** an argument is out of range (a `PauliException` with kind `INVALID_INPUT`).

**Kotlin:** `parsePauliSparse(...)`

### parse_pauli_reversed

**In plain words:** Reads a Pauli string in the reversed text form.
**Inputs:** the Pauli string or tableau and the qubit numbers. **Result:** a new value. **It fails when:** an argument is out of range (a `PauliException` with kind `INVALID_INPUT`).

**Kotlin:** `parsePauliReversed(...)`

### write_pauli_sparse

**In plain words:** Writes a Pauli string in the sparse text form.
**Inputs:** the Pauli string or tableau and the qubit numbers. **Result:** a new value. **It fails when:** an argument is out of range (a `PauliException` with kind `INVALID_INPUT`).

**Kotlin:** `writePauliSparse(...)`

### write_pauli_reversed

**In plain words:** Writes a Pauli string in the reversed text form.
**Inputs:** the Pauli string or tableau and the qubit numbers. **Result:** a new value. **It fails when:** an argument is out of range (a `PauliException` with kind `INVALID_INPUT`).

**Kotlin:** `writePauliReversed(...)`

## Release notes

- 0.1.2: first release of the Kotlin package.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-pauli/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-pauli/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
