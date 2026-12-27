# ricemath-pauli for Java

**Languages:** [Rust](https://github.com/ricemath/ricemath-pauli/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-pauli/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-pauli/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-pauli/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-pauli/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-pauli/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-pauli/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-pauli/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-pauli/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-pauli/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-pauli/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-pauli/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-pauli/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-pauli/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-pauli/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-pauli/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-pauli/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-pauli/blob/main/docs/pages/under-construction.md#vb)

## In plain words

This library helps you work with Pauli strings and Clifford tableaux from Java.
A Pauli string is a row of the letters I, X, Y and Z, one for each qubit, with a sign.
A tableau stores a Clifford operation, the kind of quantum step that turns a Pauli string into another one.
The answers are exact: the library uses whole numbers and bits only, so there is no rounding.
There are no `float` or `double` forms, because no function of the library uses real numbers.

## Install

You need Java 22 or later, because the package uses the Foreign Function and Memory API.
The package is `com.ricemath.pauli`. It has no other package to install.

Until then, build it from the source. You need Java 22 or later and a Rust toolchain. From the repository root:

```
cargo build --release -p ricemath-pauli-capi
mkdir -p build/classes
javac --release 22 -d build/classes $(find java/src/main/java -name '*.java')
jar --create --file build/ricemath-pauli.jar -C build/classes .
java --enable-native-access=ALL-UNNAMED -Dricemath.pauli.lib=$PWD/target/release/libricemath_pauli_capi.so -cp build/ricemath-pauli.jar:. YourProgram
```

The property `ricemath.pauli.lib` names the C library. On macOS the file is `libricemath_pauli_capi.dylib`. On Windows it is `ricemath_pauli_capi.dll`.

When the package is on Maven Central, this command installs it:

Maven:

```xml
<dependency>
  <groupId>com.ricemath</groupId>
  <artifactId>ricemath-pauli</artifactId>
  <version>0.1.2</version>
</dependency>
```

Gradle:

```kotlin
implementation("com.ricemath:ricemath-pauli:0.1.2")
```

The jar includes Linux (x86_64 and aarch64, glibc), macOS (x86_64 and aarch64),
and Windows (x86_64). No separate C library installation is needed on these
platforms. Windows aarch64 is not bundled.
The loader extracts `native/<os>-<arch>/<file>` to a private process temporary
folder. At shutdown it unloads the library and deletes the file and folder.
An unsupported platform error names the platform and `ricemath.pauli.lib`, which
can point to a compatible library built separately.

The package calls the C library `ricemath_pauli_capi` (the file is `libricemath_pauli_capi.so` on Linux, `libricemath_pauli_capi.dylib` on macOS and `ricemath_pauli_capi.dll` on Windows).
The package looks for the library in this order:
1. the file named by the system property `ricemath.pauli.lib`;
2. the file named by the environment variable `RICEMATH_PAULI_LIB`;
3. a library packed in the jar;
4. the system library path.

If none works, the error message names the property and the file name.
Start Java with `--enable-native-access=ALL-UNNAMED` so that Java does not warn about native access.

## Example

```java
import com.ricemath.pauli.*;

public class Bell {
    public static void main(String[] args) {
        Tableau t = Pauli.tableauIdentity(2);
        t = Pauli.applyH(t, 0);
        t = Pauli.applyCx(t, 0, 1);
        PauliString z0 = Pauli.parsePauli("+ZI");
        System.out.println(Pauli.conjugate(t, z0));
    }
}
```

Output:

```text
+XX
```

The values are immutable. A method that changes a tableau gives a new tableau.
Each call uses its own memory and keeps nothing after it returns. The methods are safe to call from more than one thread.

## Errors

When the library rejects an input, the method throws `PauliException`. It is an unchecked exception.
`e.kind()` is one of `INVALID_INPUT`, `SIZE_MISMATCH`, `NOT_SYMPLECTIC`, `PARSE`, `BUFFER_TOO_SMALL`, `NULL_POINTER`, `PANIC` and `UNKNOWN_ERROR`.
The other fields are `argumentPosition()`, `field()`, `reason()`, `expected()`, `found()`, `index()`, `expectedValue()` and `foundValue()`.
The program goes on after the exception.

```java
try {
    Pauli.parsePauli("QQ");
} catch (PauliException e) {
    System.out.println(e.kind());
}
```

Output:

```text
PARSE
```

A random source that you give is a `LongSupplier`. When it throws, the call stops and the same exception is thrown again in Java.

## Functions

Values: `PauliString` (a record with `n`, `x`, `z` and `phase`), `Tableau` (a record with `n`, `bits` and `signs`), `Gate` (a record with `kind`, `a` and `b`) and `ZCircuit`. A slice is a `long[]` or a `Gate[]`. A qubit number is a `long`; a count of qubits is an `int`.

Not in this language: error_kind, error_kind_name

- `error_kind`: the exception class `PauliException` holds the kind as the enum `ErrorKind`, so a status code never goes back to the caller as a number.
- `error_kind_name`: the name of the kind is the name of the enum value (`ErrorKind.name()`).

### words

**In plain words:** Tells you how many 64-bit blocks you need to hold one bit for each of `n` qubits. Use it before you make storage for a Pauli string.
**Inputs:** `n`, the number of qubits (any whole number from 0). **Result:** the number of words, `n` divided by 64, rounded up. **It fails when:** never. **Method:** It divides `n` by 64 and rounds up.

**Java:** `Pauli.words(...)`

### tableau_bits_len

**In plain words:** Tells you how long the `bits` storage of a tableau must be. Use it before you make a tableau.
**Inputs:** `n`, the number of qubits (1 to 16384). **Result:** the number of words, 4 times `n` times `words(n)`. **It fails when:** `n` is 0 or more than 16384 (invalid input `n`). **Method:** It checks `n` and then multiplies.

**Java:** `Pauli.tableauBitsLen(...)`

### tableau_signs_len

**In plain words:** Tells you how long the `signs` storage of a tableau must be. There is one sign for each of the `2n` rows.
**Inputs:** `n`, the number of qubits (1 to 16384). **Result:** the number of words, `words(2n)`. **It fails when:** `n` is 0 or more than 16384 (invalid input `n`). **Method:** It checks `n` and then rounds `2n` bits up to words.

**Java:** `Pauli.tableauSignsLen(...)`

### is_symplectic

**In plain words:** Tells you if the bits of a table can come from a real Clifford operation. Use it to check data that you read from a file or from a user.
**Inputs:** `n`, the number of qubits (1 to 16384); `bits`, exactly `tableau_bits_len(n)` words, with no bit set at or above `n`. **Result:** `true` if the rows obey the symplectic rule, else `false`. **It fails when:** `n` is out of range, a bit at or above `n` is set, or `bits` has the wrong length. **Method:** It checks the commutation of each pair of rows with bit operations.

**Java:** `Pauli.isSymplectic(...)`

### weight

**In plain words:** Tells you how many qubits a Pauli string changes. Use it to measure how large an error is.
**Inputs:** `p`, a Pauli string. **Result:** a count from 0 to the number of qubits; the phase does not matter and a `Y` counts once. **It fails when:** never. **Method:** It counts the qubits where the `x` bit or the `z` bit is set.

**Java:** `Pauli.weight(...)`

### support

**In plain words:** Gives you the list of qubits that a Pauli string changes. Use it to find where an error sits.
**Inputs:** `p`, a Pauli string. **Result:** the qubit numbers, from low to high, one at a time. **It fails when:** never. **Method:** It scans the combined `x` and `z` bits for set bits.

**Java:** `Pauli.support(...)`

### product

**In plain words:** Multiplies two Pauli strings and gives the exact phase of the result. Use it when you join two errors or two checks.
**Inputs:** `a` and `b`, Pauli strings with the same number of qubits; `out`, a Pauli string for the result with that same number. **Result:** `out` holds `a` times `b`, with the correct phase. **It fails when:** `b` or `out` has a different number of qubits than `a` (size mismatch). **Method:** It combines the bits with exclusive or and counts the phase turns from the letters.

**Java:** `Pauli.product(...)`

### commutes

**In plain words:** Tells you if two Pauli strings can swap places without a sign change. Use it to test if two checks can be measured together.
**Inputs:** `a` and `b`, Pauli strings with the same number of qubits. **Result:** `true` if they commute, `false` if they anticommute. **It fails when:** `b` has a different number of qubits than `a` (size mismatch). **Method:** It computes the symplectic inner product and tests whether it is 0.

**Java:** `Pauli.commutes(...)`

### symplectic_inner_product

**In plain words:** Gives 0 when two Pauli strings commute and 1 when they anticommute. Use it when you want a number, for example to fill a matrix.
**Inputs:** `a` and `b`, Pauli strings with the same number of qubits. **Result:** 0 or 1. **It fails when:** `b` has a different number of qubits than `a` (size mismatch). **Method:** It takes the parity of the bits of `x_a` with `z_b` and of `z_a` with `x_b`.

**Java:** `Pauli.symplecticInnerProduct(...)`

### parse_pauli

**In plain words:** Reads a Pauli string from text such as `-XZI`. Use it to take input from a file or a person.
**Inputs:** `s`, the text: an optional sign (`+`, `-`, `+i`, `-i` or `i`) and then 1 to 16384 letters from `I`, `X`, `Y`, `Z` (upper case, no spaces); `x` and `z`, storage of `words(n)` words each, where `n` is the letter count. **Result:** a Pauli string in your storage. **It fails when:** the text has a bad byte or no letter (parse error with the position), it has more than 16384 letters (invalid input `n`), or the storage is too short (buffer too small); nothing is written. **Method:** It reads the sign and then sets the `x` and `z` bits for each letter.

**Java:** `Pauli.parsePauli(...)`

### write_pauli

**In plain words:** Writes a Pauli string as text, such as `+iXYZI`. Use it to show a result or to save it.
**Inputs:** `p`, a Pauli string; `w`, a text writer that takes the output. **Result:** the sign (`+`, `+i`, `-` or `-i`) and one letter for each qubit, sent to `w`. **It fails when:** the writer `w` cannot take the next character. **Method:** It writes the sign from the phase and then one letter for each qubit.

**Java:** `Pauli.writePauli(...)`

### parse_tableau

**In plain words:** Reads a Clifford operation from text such as `+Z,+X`. Use it to load a saved operation.
**Inputs:** `s`, the text: `2n` rows with commas between them, each a sign and `n` letters (at most 16384); `bits` and `signs`, storage of `tableau_bits_len(n)` and `tableau_signs_len(n)` words. **Result:** a tableau that uses your storage. **It fails when:** the text is bad (parse error with the position), `n` is above 16384 (invalid input), the storage is too short (buffer too small), or the rows are not symplectic. **Method:** It checks the whole text first, then sets the bits and signs, then checks the symplectic rule.

**Java:** `Pauli.parseTableau(...)`

### write_tableau

**In plain words:** Writes a tableau as text. Use it to save or to show a Clifford operation.
**Inputs:** `t`, a tableau; `w`, a text writer. **Result:** the rows as text, separated by commas, each with a sign and one letter for each qubit. **It fails when:** the writer `w` cannot take the next character. **Method:** It writes each row as a sign and letters.

**Java:** `Pauli.writeTableau(...)`

### apply_h

**In plain words:** Adds the Hadamard gate to a tableau. The Hadamard gate swaps the roles of `X` and `Z` on one qubit.
**Inputs:** `t`, the tableau; `q`, the qubit number. **Result:** the tableau is updated. **It fails when:** `q` is not less than the number of qubits. **Method:** It swaps the `x` and `z` bits of qubit `q` in each row and flips the sign when both are set.

**Java:** `Pauli.applyH(...)`

### apply_s

**In plain words:** Adds the phase gate S to a tableau. It turns `X` into `Y` on one qubit.
**Inputs:** `t`, the tableau; `q`, the qubit number. **Result:** the tableau is updated. **It fails when:** `q` is not less than the number of qubits. **Method:** It adds the `x` bit to the `z` bit of qubit `q` in each row and flips the sign when both are set.

**Java:** `Pauli.applyS(...)`

### apply_s_dag

**In plain words:** Adds the gate that undoes S. Use it to take back an S gate.
**Inputs:** `t`, the tableau; `q`, the qubit number. **Result:** the tableau is updated. **It fails when:** `q` is not less than the number of qubits. **Method:** It uses the same bit change as S with the sign rule for the inverse.

**Java:** `Pauli.applySDag(...)`

### apply_x

**In plain words:** Adds the Pauli `X` gate, the bit flip, to a tableau.
**Inputs:** `t`, the tableau; `q`, the qubit number. **Result:** the tableau is updated. **It fails when:** `q` is not less than the number of qubits. **Method:** It flips the sign of each row that has `Z` or `Y` on qubit `q`.

**Java:** `Pauli.applyX(...)`

### apply_y

**In plain words:** Adds the Pauli `Y` gate to a tableau.
**Inputs:** `t`, the tableau; `q`, the qubit number. **Result:** the tableau is updated. **It fails when:** `q` is not less than the number of qubits. **Method:** It flips the sign of each row that has `X` or `Z` on qubit `q`.

**Java:** `Pauli.applyY(...)`

### apply_z

**In plain words:** Adds the Pauli `Z` gate, the phase flip, to a tableau.
**Inputs:** `t`, the tableau; `q`, the qubit number. **Result:** the tableau is updated. **It fails when:** `q` is not less than the number of qubits. **Method:** It flips the sign of each row that has `X` or `Y` on qubit `q`.

**Java:** `Pauli.applyZ(...)`

### apply_cx

**In plain words:** Adds the controlled-NOT gate. It flips the target qubit when the control qubit is set.
**Inputs:** `t`, the tableau; `control` and `target`, two different qubit numbers. **Result:** the tableau is updated. **It fails when:** a qubit number is too large, or `control` equals `target`. **Method:** It updates the bits of both qubits in each row and flips the sign by the gate rule.

**Java:** `Pauli.applyCx(...)`

### apply_cz

**In plain words:** Adds the controlled-Z gate. It flips the phase when both qubits are set. The order of the two qubits does not matter.
**Inputs:** `t`, the tableau; `a` and `b`, two different qubit numbers. **Result:** the tableau is updated. **It fails when:** a qubit number is too large, or `a` equals `b`. **Method:** It updates the bits of both qubits in each row and flips the sign by the gate rule.

**Java:** `Pauli.applyCz(...)`

### apply_swap

**In plain words:** Adds a swap of two qubits. Use it to move the contents of two qubits.
**Inputs:** `t`, the tableau; `a` and `b`, two different qubit numbers. **Result:** the tableau is updated. **It fails when:** a qubit number is too large, or `a` equals `b`. **Method:** It swaps the bits of the two qubits in each row.

**Java:** `Pauli.applySwap(...)`

### apply_gate

**In plain words:** Adds one gate of any kind to a tableau. Use it when the gate comes from data.
**Inputs:** `t`, the tableau; `gate`, one value of `Gate` (`H`, `S`, `SDag`, `X`, `Y`, `Z`, `Cx`, `Cz` or `Swap`) with qubit numbers from 0 to `n - 1`. **Result:** the tableau is updated. **It fails when:** a qubit number is too large, or the two qubits of a two-qubit gate are equal (invalid input `gate`). **Method:** It checks the gate and calls the function for that gate.

**Java:** `Pauli.applyGate(...)`

### apply_circuit

**In plain words:** Adds a whole list of gates to a tableau. It checks all gates first, so a bad list changes nothing.
**Inputs:** `t`, the tableau; `gates`, a list of `Gate` values with qubit numbers from 0 to `n - 1`. **Result:** the tableau is updated by all gates, in order. **It fails when:** any gate has a qubit number that is too large or two equal qubits (invalid input `gate`); the tableau does not change. **Method:** It checks each gate and then applies them in order.

**Java:** `Pauli.applyCircuit(...)`

### conjugate

**In plain words:** Tells you what a Clifford operation does to a Pauli string. Use it to follow an error through a circuit.
**Inputs:** `t`, a tableau; `p`, a Pauli string with the same number of qubits; `out`, a Pauli string for the result with that same number. **Result:** `out` holds the changed string, with its exact phase. **It fails when:** `p` or `out` has a different number of qubits than `t` (size mismatch); `out` does not change. **Method:** It multiplies the rows of the tableau that match the letters of `p`.

**Java:** `Pauli.conjugate(...)`

### compose

**In plain words:** Joins two Clifford operations into one. The first runs before the second. Use it to merge two circuits into one tableau.
**Inputs:** `first` and `second`, tableaux with the same number of qubits; `out`, a tableau for the result with that same number. **Result:** `out` holds the operation "first, then second". **It fails when:** `second` or `out` has a different number of qubits than `first` (size mismatch); `out` does not change. **Method:** It conjugates each row of `first` by `second`.

**Java:** `Pauli.compose(...)`

### inverse

**In plain words:** Gives the operation that undoes a Clifford operation. Use it to run a circuit backward.
**Inputs:** `t`, a tableau; `out`, a tableau for the result with the same number of qubits. **Result:** `out` holds the inverse operation. **It fails when:** `out` has a different number of qubits than `t` (size mismatch); `out` does not change. **Method:** It transposes the symplectic bit matrix and fixes the signs.

**Java:** `Pauli.inverse(...)`

### synthesis_bound

**In plain words:** Tells you how many gates you must make room for before you ask for a circuit. It is an upper limit.
**Inputs:** `n`, the number of qubits (1 to 16384). **Result:** the largest number of gates that `synthesize` can write, `(5 n^2 + 7 n) / 2`. **It fails when:** `n` is 0 or more than 16384 (invalid input `n`). **Method:** It checks `n` and evaluates the formula with whole numbers.

**Java:** `Pauli.synthesisBound(...)`

### synthesize

**In plain words:** Builds a circuit of gates for a Clifford operation that you have as a tableau. Use it to turn a table into steps that a machine can run.
**Inputs:** `t`, the tableau to build; `work`, scratch storage for a tableau with the same number of qubits; `gates`, an output list of at least `synthesis_bound(n)` entries. **Result:** the number `m` of gates written to `gates[..m]`; applied in order to the identity they give `t`; `work` ends as the identity. **It fails when:** `work` has a different number of qubits than `t` (size mismatch), or `gates` is too short (buffer too small); nothing is written. **Method:** It clears the rows one qubit at a time with Hadamard, S, CX and swap gates, and it records each gate.

**Java:** `Pauli.synthesize(...)`

### random_clifford

**In plain words:** Makes a random Clifford operation, where each possible operation is equally likely. Use it to test a program with random circuits.
**Inputs:** `out`, a tableau of 1 to 16384 qubits that takes the result; `rng`, a function that gives a random 64-bit word each time that you call it. **Result:** `out` holds a random operation. **It fails when:** a row is still not allowed after 1000 draws (invalid input `rng`); then `out` is the identity. A good random source almost never does this. **Method:** It draws each row at random until it has the correct commutation with the rows before it.

**Java:** `Pauli.randomClifford(...)`

### pauli_to_z_bound

**In plain words:** Tells you the largest number of gates needed to turn a nonidentity Pauli string into one Z letter.

**Java:** `Pauli.pauliToZBound(...)`

### conjugate_inverse

**In plain words:** Tells you how a Pauli string changes when you undo a Clifford operation.

**Java:** `Pauli.conjugateInverse(...)`

### invert_circuit

**In plain words:** Gives you the circuit that undoes a list of gates.

**Java:** `Pauli.invertCircuit(...)`

### cancel_inverse_pairs

**In plain words:** Removes adjacent gates that undo each other. It can find more pairs after a removal.

**Java:** `Pauli.cancelInversePairs(...)`

### propagate_pauli

**In plain words:** Follows a Pauli string forward through a circuit.

**Java:** `Pauli.propagatePauli(...)`

### propagate_pauli_back

**In plain words:** Follows a Pauli string backward through a circuit.

**Java:** `Pauli.propagatePauliBack(...)`

### pauli_to_z_circuit

**In plain words:** Builds gates that turn a nonidentity Pauli string into one positive Z letter.

**Java:** `Pauli.pauliToZCircuit(...)`

### random_pauli

**In plain words:** Makes a random Pauli string with a real sign. Each string, including the identity, is equally likely.

**Java:** `Pauli.randomPauli(...)`

### random_pauli_nonidentity

**In plain words:** Makes a random Pauli string with a real sign and at least one letter other than I.

**Java:** `Pauli.randomPauliNonidentity(...)`

### error_kind

**In plain words:** Gives the error category number from an encoded C status code.

**Java:** `Pauli.errorKind(...)`

### identity

**In plain words:** Gives the Pauli string with the letter `I` on every qubit.
**Inputs:** `n` for the number of qubits. **Result:** a new value. **It fails when:** an argument is out of range (a `PauliException` with kind `INVALID_INPUT`).

**Java:** `Pauli.identity(...)`

### letter

**In plain words:** Tells you which letter a Pauli string has on one qubit. The result is `Pauli.LETTER_I`, `LETTER_X`, `LETTER_Y` or `LETTER_Z`.
**Inputs:** the Pauli string or tableau and the qubit numbers. **Result:** a new value. **It fails when:** an argument is out of range (a `PauliException` with kind `INVALID_INPUT`).

**Java:** `Pauli.letter(...)`

### set_letter

**In plain words:** Gives a copy of a Pauli string with one letter changed.
**Inputs:** the Pauli string or tableau and the qubit numbers. **Result:** a new value. **It fails when:** an argument is out of range (a `PauliException` with kind `INVALID_INPUT`).

**Java:** `Pauli.setLetter(...)`

### tableau_identity

**In plain words:** Gives the tableau of the operation that does nothing.
**Inputs:** `n` for the number of qubits. **Result:** a new value. **It fails when:** an argument is out of range (a `PauliException` with kind `INVALID_INPUT`).

**Java:** `Pauli.tableauIdentity(...)`

### tableau_row

**In plain words:** Gives one row of a tableau as a Pauli string. Rows 0 to n - 1 are the images of X, rows n to 2n - 1 the images of Z.
**Inputs:** the Pauli string or tableau and the qubit numbers. **Result:** a new value. **It fails when:** an argument is out of range (a `PauliException` with kind `INVALID_INPUT`).

**Java:** `Pauli.tableauRow(...)`

### apply_sqrt_x

**In plain words:** Applies the gate `sqrt x` and gives the new tableau. The old tableau does not change.
**Inputs:** the Pauli string or tableau and the qubit numbers. **Result:** a new value. **It fails when:** an argument is out of range (a `PauliException` with kind `INVALID_INPUT`).

**Java:** `Pauli.applySqrtX(...)`

### apply_sqrt_x_dag

**In plain words:** Applies the gate `sqrt x dag` and gives the new tableau. The old tableau does not change.
**Inputs:** the Pauli string or tableau and the qubit numbers. **Result:** a new value. **It fails when:** an argument is out of range (a `PauliException` with kind `INVALID_INPUT`).

**Java:** `Pauli.applySqrtXDag(...)`

### apply_sqrt_y

**In plain words:** Applies the gate `sqrt y` and gives the new tableau. The old tableau does not change.
**Inputs:** the Pauli string or tableau and the qubit numbers. **Result:** a new value. **It fails when:** an argument is out of range (a `PauliException` with kind `INVALID_INPUT`).

**Java:** `Pauli.applySqrtY(...)`

### apply_sqrt_y_dag

**In plain words:** Applies the gate `sqrt y dag` and gives the new tableau. The old tableau does not change.
**Inputs:** the Pauli string or tableau and the qubit numbers. **Result:** a new value. **It fails when:** an argument is out of range (a `PauliException` with kind `INVALID_INPUT`).

**Java:** `Pauli.applySqrtYDag(...)`

### apply_cy

**In plain words:** Applies the gate `cy` and gives the new tableau. The old tableau does not change.
**Inputs:** the Pauli string or tableau and the qubit numbers. **Result:** a new value. **It fails when:** an argument is out of range (a `PauliException` with kind `INVALID_INPUT`).

**Java:** `Pauli.applyCy(...)`

### apply_iswap

**In plain words:** Applies the gate `iswap` and gives the new tableau. The old tableau does not change.
**Inputs:** the Pauli string or tableau and the qubit numbers. **Result:** a new value. **It fails when:** an argument is out of range (a `PauliException` with kind `INVALID_INPUT`).

**Java:** `Pauli.applyIswap(...)`

### apply_iswap_dag

**In plain words:** Applies the gate `iswap dag` and gives the new tableau. The old tableau does not change.
**Inputs:** the Pauli string or tableau and the qubit numbers. **Result:** a new value. **It fails when:** an argument is out of range (a `PauliException` with kind `INVALID_INPUT`).

**Java:** `Pauli.applyIswapDag(...)`

### apply_sqrt_xx

**In plain words:** Applies the gate `sqrt xx` and gives the new tableau. The old tableau does not change.
**Inputs:** the Pauli string or tableau and the qubit numbers. **Result:** a new value. **It fails when:** an argument is out of range (a `PauliException` with kind `INVALID_INPUT`).

**Java:** `Pauli.applySqrtXx(...)`

### apply_sqrt_xx_dag

**In plain words:** Applies the gate `sqrt xx dag` and gives the new tableau. The old tableau does not change.
**Inputs:** the Pauli string or tableau and the qubit numbers. **Result:** a new value. **It fails when:** an argument is out of range (a `PauliException` with kind `INVALID_INPUT`).

**Java:** `Pauli.applySqrtXxDag(...)`

### apply_sqrt_yy

**In plain words:** Applies the gate `sqrt yy` and gives the new tableau. The old tableau does not change.
**Inputs:** the Pauli string or tableau and the qubit numbers. **Result:** a new value. **It fails when:** an argument is out of range (a `PauliException` with kind `INVALID_INPUT`).

**Java:** `Pauli.applySqrtYy(...)`

### apply_sqrt_yy_dag

**In plain words:** Applies the gate `sqrt yy dag` and gives the new tableau. The old tableau does not change.
**Inputs:** the Pauli string or tableau and the qubit numbers. **Result:** a new value. **It fails when:** an argument is out of range (a `PauliException` with kind `INVALID_INPUT`).

**Java:** `Pauli.applySqrtYyDag(...)`

### apply_sqrt_zz

**In plain words:** Applies the gate `sqrt zz` and gives the new tableau. The old tableau does not change.
**Inputs:** the Pauli string or tableau and the qubit numbers. **Result:** a new value. **It fails when:** an argument is out of range (a `PauliException` with kind `INVALID_INPUT`).

**Java:** `Pauli.applySqrtZz(...)`

### apply_sqrt_zz_dag

**In plain words:** Applies the gate `sqrt zz dag` and gives the new tableau. The old tableau does not change.
**Inputs:** the Pauli string or tableau and the qubit numbers. **Result:** a new value. **It fails when:** an argument is out of range (a `PauliException` with kind `INVALID_INPUT`).

**Java:** `Pauli.applySqrtZzDag(...)`

### parse_pauli_sparse

**In plain words:** Reads a Pauli string in the sparse text form.
**Inputs:** the Pauli string or tableau and the qubit numbers. **Result:** a new value. **It fails when:** an argument is out of range (a `PauliException` with kind `INVALID_INPUT`).

**Java:** `Pauli.parsePauliSparse(...)`

### parse_pauli_reversed

**In plain words:** Reads a Pauli string in the reversed text form.
**Inputs:** the Pauli string or tableau and the qubit numbers. **Result:** a new value. **It fails when:** an argument is out of range (a `PauliException` with kind `INVALID_INPUT`).

**Java:** `Pauli.parsePauliReversed(...)`

### write_pauli_sparse

**In plain words:** Writes a Pauli string in the sparse text form.
**Inputs:** the Pauli string or tableau and the qubit numbers. **Result:** a new value. **It fails when:** an argument is out of range (a `PauliException` with kind `INVALID_INPUT`).

**Java:** `Pauli.writePauliSparse(...)`

### write_pauli_reversed

**In plain words:** Writes a Pauli string in the reversed text form.
**Inputs:** the Pauli string or tableau and the qubit numbers. **Result:** a new value. **It fails when:** an argument is out of range (a `PauliException` with kind `INVALID_INPUT`).

**Java:** `Pauli.writePauliReversed(...)`

## Release notes

- 0.1.2: first release of the Java package.

## Help

Questions and bug reports: https://github.com/ricemath/ricemath-pauli/issues

Source: https://github.com/ricemath/ricemath-pauli/tree/main/java

## Stabilizer states and measurement

The functions work on a state kept as a `Tableau`. They throw a `PauliException` of kind `INVALID_INPUT`, `SIZE_MISMATCH` or `BUFFER_TOO_SMALL` when an input is wrong (for example a qubit number that is too large). They use exact integers: there is no float version and no tolerance. Example (checked by `StateTest`): `Pauli.stateApplyCircuit(Pauli.zeroState(2), ...)` with `H` on qubit 0 and `CX` 0 to 1 is a Bell state. `Pauli.expectation(bell, Pauli.parsePauli("XX"))` gives `1`. `Pauli.measureZ(bell, 0, false)` gives `outcome` false and `random` true.

### state_work_len

**In plain words:** Gives the number of work words that the measurement functions need for `n` qubits.

**Java:** `Pauli.stateWorkLen(...)`

### canonical_rows_len

**In plain words:** Gives the number of row words that `stabilizer_canonical_form` writes for `n` qubits.

**Java:** `Pauli.canonicalRowsLen(...)`

### zero_state

**In plain words:** Makes the state `|0...0>` of `n` qubits as a `Tableau`.

**Java:** `Pauli.zeroState(...)`

### state_apply_gate

**In plain words:** Applies one gate to a state. Gives the new state.

**Java:** `Pauli.stateApplyGate(...)`

### state_apply_circuit

**In plain words:** Applies gates to a state, in order. Gives the new state.

**Java:** `Pauli.stateApplyCircuit(...)`

### measure_z

**In plain words:** Measures one qubit in the Z basis. Gives a `Measurement`: `outcome` (true is eigenvalue -1), `random` and the new `state`. `randomBit` is the outcome when it is random.

**Java:** `Pauli.measureZ(...)`

### measure_pauli

**In plain words:** Measures a Pauli string. Result as for `measure_z`.

**Java:** `Pauli.measurePauli(...)`

### expectation

**In plain words:** Gives the expectation of a Pauli string: -1, 0 or 1.

**Java:** `Pauli.expectation(...)`

### reset_z

**In plain words:** Measures one qubit in the Z basis and sets it to `|0>`.

**Java:** `Pauli.resetZ(...)`

### stabilizer_canonical_form

**In plain words:** Gives the unique canonical stabilizer rows and signs of a state, as two `long[]`.

**Java:** `Pauli.stabilizerCanonicalForm(...)`

### states_equal

**In plain words:** Tells whether two states have the same stabilizer group.

**Java:** `Pauli.statesEqual(...)`

## Technical notes

### Maven Central workflow

`.github/workflows/maven.yml` builds the native libraries on their own runners,
assembles one jar, and replays that jar on all five platforms. A manual run builds
and tests only. Publishing requires a `v*` tag matching the package version and
the `maven-central` environment. The owner supplies `MAVEN_CENTRAL_USERNAME` and
`MAVEN_CENTRAL_PASSWORD` (Central user token credentials), `MAVEN_GPG_PRIVATE_KEY`
(an ASCII armored signing key), and `MAVEN_GPG_PASSPHRASE`. A missing secret stops
the job with its name; a version already in Central is skipped. No credentials
are part of the repository.

The offline project gate uses `javac`, `javadoc` and `jar`, without Maven downloads.
It checks the POM against Cargo.toml and replays a jar containing the host library.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-pauli/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-pauli/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
