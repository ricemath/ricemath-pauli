# ricemath-pauli for Swift

**Languages:** [Rust](https://github.com/ricemath/ricemath-pauli/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-pauli/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-pauli/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-pauli/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-pauli/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-pauli/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-pauli/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-pauli/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-pauli/blob/main/docs/pages/under-construction.md#ada) | [Kotlin](https://github.com/ricemath/ricemath-pauli/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-pauli/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-pauli/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-pauli/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-pauli/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-pauli/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-pauli/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-pauli/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-pauli/blob/main/vb/README.md)

## In plain words

This library helps you work with Pauli strings and Clifford tableaux from Swift.
A Pauli string is a row of the letters I, X, Y and Z, one for each qubit, with a sign.
A tableau stores a Clifford operation, the kind of quantum step that turns a Pauli string into another one.
The answers are exact: the library uses whole numbers and bits only, so there is no rounding.
There are no `Float` or `Double` forms and no result with a standard deviation, because no function of the library uses real numbers. All values are exact and have no unit.

This release is for Swift 6 on Linux. The parts for iPhone and Mac are not in this release.

## Install

You need Swift 6.0 or later on Linux and a Rust toolchain. The Swift package calls the C library `ricemath_pauli_capi`. Build the C library first. From the repository root:

```
cargo build --release -p ricemath-pauli-capi
```

This makes `target/release/libricemath_pauli_capi.so`. Then use the `swift/` folder as a path dependency in the `Package.swift` of your program:

```swift
dependencies: [
    .package(path: "/path/to/ricemath-pauli/swift"),
],
targets: [
    .executableTarget(
        name: "YourProgram",
        dependencies: [.product(name: "RiceMathPauli", package: "swift")]
    ),
]
```

Give the place of the C library to the linker when you build and run. For example:

```
swift build -Xlinker -L/path/to/ricemath-pauli/target/release -Xlinker -rpath -Xlinker /path/to/ricemath-pauli/target/release
```

The package has no other dependency. The package is not on a package index: use the path dependency.

## Example

```swift
import RiceMathPauli

do {
    var t = try Pauli.tableauIdentity(2)
    t = try Pauli.applyH(t, 0)
    t = try Pauli.applyCx(t, 0, 1)
    let z0 = try Pauli.parsePauli("+ZI")
    print(try Pauli.conjugate(t, z0))
    do {
        _ = try Pauli.parsePauli("QQ")
    } catch let e as PauliError {
        print(e.kind)
    }
} catch {
    print("error: \(error)")
}
```

Output:

```text
+XX
parse
```

The values are structs. A function that changes a tableau gives a new tableau.
Each call uses its own memory and keeps nothing after it returns. The functions are safe to call from more than one thread.

## Errors

When the library rejects an input, the function throws `PauliError`.
`e.kind` is one of `invalidInput`, `sizeMismatch`, `notSymplectic`, `parse`, `bufferTooSmall`, `nullPointer`, `panic` and `unknownError` (the enum `PauliErrorKind`).
The other fields are `argumentPosition`, `field`, `reason`, `expected`, `found`, `index`, `expectedValue` and `foundValue`.
The program goes on after the error. The example above catches a `parse` error.

## Results

No function of this library gives a result with a standard deviation and a note. Each result is exact.

## Functions

Values: `PauliString` (a struct with `n`, `x`, `z` and `phase`), `Tableau` (a struct with `n`, `bits` and `signs`), `Gate` (a struct with `kind`, `a` and `b`), `Measurement`, `ZCircuit` and `CanonicalForm`. All are `Sendable`. A list of words is `[UInt64]`; a list of gates is `[Gate]`. A qubit number and a count of qubits are `Int`. A random source is a closure `() -> UInt64`.

The table has one line for each function. No function has a `Float` form, an uncertain form or a `bulk` or `batch` form. No input or result has a unit: the numbers are counts, qubit numbers and words.

| Function | Swift call | Inputs | Result |
|---|---|---|---|
| words | `Pauli.words` | `n`, the number of qubits (any whole number from 0) | the number of words, `n` divided by 64, rounded up |
| tableau_bits_len | `Pauli.tableauBitsLen` | `n`, the number of qubits (1 to 16384) | the number of words, 4 times `n` times `words(n)` |
| tableau_signs_len | `Pauli.tableauSignsLen` | `n`, the number of qubits (1 to 16384) | the number of words, `words(2n)` |
| is_symplectic | `Pauli.isSymplectic` | `n`, the number of qubits (1 to 16384); `bits`, exactly `tableau_bits_len(n)` words, with no bit set at or above `n` | `true` if the rows obey the symplectic rule, else `false` |
| weight | `Pauli.weight` | `p`, a Pauli string | a count from 0 to the number of qubits; the phase does not matter and a `Y` counts once |
| support | `Pauli.support` | `p`, a Pauli string | the qubit numbers, from low to high, one at a time |
| product | `Pauli.product` | `a` and `b`, Pauli strings with the same number of qubits; `out`, a Pauli string for the result with that same number | `out` holds `a` times `b`, with the correct phase |
| commutes | `Pauli.commutes` | `a` and `b`, Pauli strings with the same number of qubits | `true` if they commute, `false` if they anticommute |
| symplectic_inner_product | `Pauli.symplecticInnerProduct` | `a` and `b`, Pauli strings with the same number of qubits | 0 or 1 |
| parse_pauli | `Pauli.parsePauli` | `s`, the text: an optional sign (`+`, `-`, `+i`, `-i` or `i`) and then 1 to 16384 letters from `I`, `X`, `Y`, `Z` (upper case, no spaces); `x` and `z`, storage of `words(n)` words each, where `n` is the letter count | a Pauli string in your storage |
| write_pauli | `Pauli.writePauli` | `p`, a Pauli string; `w`, a text writer that takes the output | the sign (`+`, `+i`, `-` or `-i`) and one letter for each qubit, sent to `w` |
| parse_tableau | `Pauli.parseTableau` | `s`, the text: `2n` rows with commas between them, each a sign and `n` letters (at most 16384); `bits` and `signs`, storage of `tableau_bits_len(n)` and `tableau_signs_len(n)` words | a tableau that uses your storage |
| write_tableau | `Pauli.writeTableau` | `t`, a tableau; `w`, a text writer | the rows as text, separated by commas, each with a sign and one letter for each qubit |
| apply_h | `Pauli.applyH` | `t`, the tableau; `q`, the qubit number | the tableau is updated |
| apply_s | `Pauli.applyS` | `t`, the tableau; `q`, the qubit number | the tableau is updated |
| apply_s_dag | `Pauli.applySDag` | `t`, the tableau; `q`, the qubit number | the tableau is updated |
| apply_x | `Pauli.applyX` | `t`, the tableau; `q`, the qubit number | the tableau is updated |
| apply_y | `Pauli.applyY` | `t`, the tableau; `q`, the qubit number | the tableau is updated |
| apply_z | `Pauli.applyZ` | `t`, the tableau; `q`, the qubit number | the tableau is updated |
| apply_cx | `Pauli.applyCx` | `t`, the tableau; `control` and `target`, two different qubit numbers | the tableau is updated |
| apply_cz | `Pauli.applyCz` | `t`, the tableau; `a` and `b`, two different qubit numbers | the tableau is updated |
| apply_swap | `Pauli.applySwap` | `t`, the tableau; `a` and `b`, two different qubit numbers | the tableau is updated |
| apply_gate | `Pauli.applyGate` | `t`, the tableau; `gate`, one value of `Gate` (`H`, `S`, `SDag`, `X`, `Y`, `Z`, `Cx`, `Cz` or `Swap`) with qubit numbers from 0 to `n - 1` | the tableau is updated |
| apply_circuit | `Pauli.applyCircuit` | `t`, the tableau; `gates`, a list of `Gate` values with qubit numbers from 0 to `n - 1` | the tableau is updated by all gates, in order |
| conjugate | `Pauli.conjugate` | `t`, a tableau; `p`, a Pauli string with the same number of qubits; `out`, a Pauli string for the result with that same number | `out` holds the changed string, with its exact phase |
| compose | `Pauli.compose` | `first` and `second`, tableaux with the same number of qubits; `out`, a tableau for the result with that same number | `out` holds the operation "first, then second" |
| inverse | `Pauli.inverse` | `t`, a tableau; `out`, a tableau for the result with the same number of qubits | `out` holds the inverse operation |
| synthesis_bound | `Pauli.synthesisBound` | `n`, the number of qubits (1 to 16384) | the largest number of gates that `synthesize` can write, `(5 n^2 + 7 n) / 2` |
| synthesize | `Pauli.synthesize` | `t`, the tableau to build; `work`, scratch storage for a tableau with the same number of qubits; `gates`, an output list of at least `synthesis_bound(n)` entries | the number `m` of gates written to `gates[..m]`; applied in order to the identity they give `t`; `work` ends as the identity |
| random_clifford | `Pauli.randomClifford` | `out`, a tableau of 1 to 16384 qubits that takes the result; `rng`, a function that gives a random 64-bit word each time that you call it | `out` holds a random operation |
| pauli_to_z_bound | `Pauli.pauliToZBound` | `_ n: Int` | `Int` |
| conjugate_inverse | `Pauli.conjugateInverse` | `_ t: Tableau, _ p: PauliString` | `PauliString` |
| invert_circuit | `Pauli.invertCircuit` | `_ n: Int, _ gates: [Gate]` | `[Gate]` |
| cancel_inverse_pairs | `Pauli.cancelInversePairs` | `_ n: Int, _ gates: [Gate]` | `[Gate]` |
| propagate_pauli | `Pauli.propagatePauli` | `_ gates: [Gate], _ p: PauliString` | `PauliString` |
| propagate_pauli_back | `Pauli.propagatePauliBack` | `_ gates: [Gate], _ p: PauliString` | `PauliString` |
| pauli_to_z_circuit | `Pauli.pauliToZCircuit` | `_ p: PauliString` | `ZCircuit` |
| random_pauli | `Pauli.randomPauli` | `_ n: Int, source: () -> UInt64` | `PauliString` |
| random_pauli_nonidentity | `Pauli.randomPauliNonidentity` | `_ n: Int, source: () -> UInt64` | `PauliString` |
| identity | `Pauli.identity` | `n` for the number of qubits | a new value |
| letter | `Pauli.letter` | the Pauli string or tableau and the qubit numbers | a new value |
| set_letter | `Pauli.setLetter` | the Pauli string or tableau and the qubit numbers | a new value |
| tableau_identity | `Pauli.tableauIdentity` | `n` for the number of qubits | a new value |
| tableau_row | `Pauli.tableauRow` | the Pauli string or tableau and the qubit numbers | a new value |
| apply_sqrt_x | `Pauli.applySqrtX` | the Pauli string or tableau and the qubit numbers | a new value |
| apply_sqrt_x_dag | `Pauli.applySqrtXDag` | the Pauli string or tableau and the qubit numbers | a new value |
| apply_sqrt_y | `Pauli.applySqrtY` | the Pauli string or tableau and the qubit numbers | a new value |
| apply_sqrt_y_dag | `Pauli.applySqrtYDag` | the Pauli string or tableau and the qubit numbers | a new value |
| apply_cy | `Pauli.applyCy` | the Pauli string or tableau and the qubit numbers | a new value |
| apply_iswap | `Pauli.applyIswap` | the Pauli string or tableau and the qubit numbers | a new value |
| apply_iswap_dag | `Pauli.applyIswapDag` | the Pauli string or tableau and the qubit numbers | a new value |
| apply_sqrt_xx | `Pauli.applySqrtXx` | the Pauli string or tableau and the qubit numbers | a new value |
| apply_sqrt_xx_dag | `Pauli.applySqrtXxDag` | the Pauli string or tableau and the qubit numbers | a new value |
| apply_sqrt_yy | `Pauli.applySqrtYy` | the Pauli string or tableau and the qubit numbers | a new value |
| apply_sqrt_yy_dag | `Pauli.applySqrtYyDag` | the Pauli string or tableau and the qubit numbers | a new value |
| apply_sqrt_zz | `Pauli.applySqrtZz` | the Pauli string or tableau and the qubit numbers | a new value |
| apply_sqrt_zz_dag | `Pauli.applySqrtZzDag` | the Pauli string or tableau and the qubit numbers | a new value |
| parse_pauli_sparse | `Pauli.parsePauliSparse` | the Pauli string or tableau and the qubit numbers | a new value |
| parse_pauli_reversed | `Pauli.parsePauliReversed` | the Pauli string or tableau and the qubit numbers | a new value |
| write_pauli_sparse | `Pauli.writePauliSparse` | the Pauli string or tableau and the qubit numbers | a new value |
| write_pauli_reversed | `Pauli.writePauliReversed` | the Pauli string or tableau and the qubit numbers | a new value |
| state_work_len | `Pauli.stateWorkLen` | `_ n: Int` | `Int` |
| canonical_rows_len | `Pauli.canonicalRowsLen` | `_ n: Int` | `Int` |
| zero_state | `Pauli.zeroState` | `_ n: Int` | `Tableau` |
| state_apply_gate | `Pauli.stateApplyGate` | `_ t: Tableau, _ gate: Gate` | `Tableau` |
| state_apply_circuit | `Pauli.stateApplyCircuit` | `_ t: Tableau, _ gates: [Gate]` | `Tableau` |
| measure_z | `Pauli.measureZ` | `_ t: Tableau, _ qubit: Int, randomBit: Bool` | `Measurement` |
| measure_pauli | `Pauli.measurePauli` | `_ t: Tableau, _ p: PauliString, randomBit: Bool` | `Measurement` |
| expectation | `Pauli.expectation` | `_ t: Tableau, _ p: PauliString` | `Int32` |
| reset_z | `Pauli.resetZ` | `_ t: Tableau, _ qubit: Int, randomBit: Bool` | `Measurement` |
| stabilizer_canonical_form | `Pauli.stabilizerCanonicalForm` | `_ t: Tableau` | `CanonicalForm` |
| states_equal | `Pauli.statesEqual` | `_ a: Tableau, _ b: Tableau` | `Bool` |

Not in this language: error_kind, error_kind_name

- `error_kind`: the error `PauliError` holds the kind as the enum `PauliErrorKind`, so a status code never goes back to the caller as a number.
- `error_kind_name`: the name of the kind is the name of the enum case (`String(describing: kind)`).

### words

**In plain words:** Tells you how many 64-bit blocks you need to hold one bit for each of `n` qubits. Use it before you make storage for a Pauli string.
**Inputs:** `n`, the number of qubits (any whole number from 0). **Result:** the number of words, `n` divided by 64, rounded up. **It fails when:** never.

**Swift:** `Pauli.words(_ n: Int) throws -> Int`

### tableau_bits_len

**In plain words:** Tells you how long the `bits` storage of a tableau must be. Use it before you make a tableau.
**Inputs:** `n`, the number of qubits (1 to 16384). **Result:** the number of words, 4 times `n` times `words(n)`. **It fails when:** `n` is 0 or more than 16384 (invalid input `n`).

**Swift:** `Pauli.tableauBitsLen(_ n: Int) throws -> Int`

### tableau_signs_len

**In plain words:** Tells you how long the `signs` storage of a tableau must be. There is one sign for each of the `2n` rows.
**Inputs:** `n`, the number of qubits (1 to 16384). **Result:** the number of words, `words(2n)`. **It fails when:** `n` is 0 or more than 16384 (invalid input `n`).

**Swift:** `Pauli.tableauSignsLen(_ n: Int) throws -> Int`

### is_symplectic

**In plain words:** Tells you if the bits of a table can come from a real Clifford operation. Use it to check data that you read from a file or from a user.
**Inputs:** `n`, the number of qubits (1 to 16384); `bits`, exactly `tableau_bits_len(n)` words, with no bit set at or above `n`. **Result:** `true` if the rows obey the symplectic rule, else `false`. **It fails when:** `n` is out of range, a bit at or above `n` is set, or `bits` has the wrong length.

**Swift:** `Pauli.isSymplectic(_ n: Int, _ bits: [UInt64]) throws -> Bool`

### weight

**In plain words:** Tells you how many qubits a Pauli string changes. Use it to measure how large an error is.
**Inputs:** `p`, a Pauli string. **Result:** a count from 0 to the number of qubits; the phase does not matter and a `Y` counts once. **It fails when:** never.

**Swift:** `Pauli.weight(_ p: PauliString) throws -> Int`

### support

**In plain words:** Gives you the list of qubits that a Pauli string changes. Use it to find where an error sits.
**Inputs:** `p`, a Pauli string. **Result:** the qubit numbers, from low to high, one at a time. **It fails when:** never.

**Swift:** `Pauli.support(_ p: PauliString) throws -> [Int]`

### product

**In plain words:** Multiplies two Pauli strings and gives the exact phase of the result. Use it when you join two errors or two checks.
**Inputs:** `a` and `b`, Pauli strings with the same number of qubits; `out`, a Pauli string for the result with that same number. **Result:** `out` holds `a` times `b`, with the correct phase. **It fails when:** `b` or `out` has a different number of qubits than `a` (size mismatch).

**Swift:** `Pauli.product(_ a: PauliString, _ b: PauliString) throws -> PauliString`

### commutes

**In plain words:** Tells you if two Pauli strings can swap places without a sign change. Use it to test if two checks can be measured together.
**Inputs:** `a` and `b`, Pauli strings with the same number of qubits. **Result:** `true` if they commute, `false` if they anticommute. **It fails when:** `b` has a different number of qubits than `a` (size mismatch).

**Swift:** `Pauli.commutes(_ a: PauliString, _ b: PauliString) throws -> Bool`

### symplectic_inner_product

**In plain words:** Gives 0 when two Pauli strings commute and 1 when they anticommute. Use it when you want a number, for example to fill a matrix.
**Inputs:** `a` and `b`, Pauli strings with the same number of qubits. **Result:** 0 or 1. **It fails when:** `b` has a different number of qubits than `a` (size mismatch).

**Swift:** `Pauli.symplecticInnerProduct(_ a: PauliString, _ b: PauliString) throws -> UInt8`

### parse_pauli

**In plain words:** Reads a Pauli string from text such as `-XZI`. Use it to take input from a file or a person.
**Inputs:** `s`, the text: an optional sign (`+`, `-`, `+i`, `-i` or `i`) and then 1 to 16384 letters from `I`, `X`, `Y`, `Z` (upper case, no spaces); `x` and `z`, storage of `words(n)` words each, where `n` is the letter count. **Result:** a Pauli string in your storage. **It fails when:** the text has a bad byte or no letter (parse error with the position), it has more than 16384 letters (invalid input `n`), or the storage is too short (buffer too small); nothing is written.

**Swift:** `Pauli.parsePauli(_ s: String) throws -> PauliString`

### write_pauli

**In plain words:** Writes a Pauli string as text, such as `+iXYZI`. Use it to show a result or to save it.
**Inputs:** `p`, a Pauli string; `w`, a text writer that takes the output. **Result:** the sign (`+`, `+i`, `-` or `-i`) and one letter for each qubit, sent to `w`. **It fails when:** the writer `w` cannot take the next character.

**Swift:** `Pauli.writePauli(_ p: PauliString) throws -> String`

### parse_tableau

**In plain words:** Reads a Clifford operation from text such as `+Z,+X`. Use it to load a saved operation.
**Inputs:** `s`, the text: `2n` rows with commas between them, each a sign and `n` letters (at most 16384); `bits` and `signs`, storage of `tableau_bits_len(n)` and `tableau_signs_len(n)` words. **Result:** a tableau that uses your storage. **It fails when:** the text is bad (parse error with the position), `n` is above 16384 (invalid input), the storage is too short (buffer too small), or the rows are not symplectic.

**Swift:** `Pauli.parseTableau(_ s: String) throws -> Tableau`

### write_tableau

**In plain words:** Writes a tableau as text. Use it to save or to show a Clifford operation.
**Inputs:** `t`, a tableau; `w`, a text writer. **Result:** the rows as text, separated by commas, each with a sign and one letter for each qubit. **It fails when:** the writer `w` cannot take the next character.

**Swift:** `Pauli.writeTableau(_ t: Tableau) throws -> String`

### apply_h

**In plain words:** Adds the Hadamard gate to a tableau. The Hadamard gate swaps the roles of `X` and `Z` on one qubit.
**Inputs:** `t`, the tableau; `q`, the qubit number. **Result:** the tableau is updated. **It fails when:** `q` is not less than the number of qubits.

**Swift:** `Pauli.applyH(_ t: Tableau, _ q: Int) throws -> Tableau`

### apply_s

**In plain words:** Adds the phase gate S to a tableau. It turns `X` into `Y` on one qubit.
**Inputs:** `t`, the tableau; `q`, the qubit number. **Result:** the tableau is updated. **It fails when:** `q` is not less than the number of qubits.

**Swift:** `Pauli.applyS(_ t: Tableau, _ q: Int) throws -> Tableau`

### apply_s_dag

**In plain words:** Adds the gate that undoes S. Use it to take back an S gate.
**Inputs:** `t`, the tableau; `q`, the qubit number. **Result:** the tableau is updated. **It fails when:** `q` is not less than the number of qubits.

**Swift:** `Pauli.applySDag(_ t: Tableau, _ q: Int) throws -> Tableau`

### apply_x

**In plain words:** Adds the Pauli `X` gate, the bit flip, to a tableau.
**Inputs:** `t`, the tableau; `q`, the qubit number. **Result:** the tableau is updated. **It fails when:** `q` is not less than the number of qubits.

**Swift:** `Pauli.applyX(_ t: Tableau, _ q: Int) throws -> Tableau`

### apply_y

**In plain words:** Adds the Pauli `Y` gate to a tableau.
**Inputs:** `t`, the tableau; `q`, the qubit number. **Result:** the tableau is updated. **It fails when:** `q` is not less than the number of qubits.

**Swift:** `Pauli.applyY(_ t: Tableau, _ q: Int) throws -> Tableau`

### apply_z

**In plain words:** Adds the Pauli `Z` gate, the phase flip, to a tableau.
**Inputs:** `t`, the tableau; `q`, the qubit number. **Result:** the tableau is updated. **It fails when:** `q` is not less than the number of qubits.

**Swift:** `Pauli.applyZ(_ t: Tableau, _ q: Int) throws -> Tableau`

### apply_cx

**In plain words:** Adds the controlled-NOT gate. It flips the target qubit when the control qubit is set.
**Inputs:** `t`, the tableau; `control` and `target`, two different qubit numbers. **Result:** the tableau is updated. **It fails when:** a qubit number is too large, or `control` equals `target`.

**Swift:** `Pauli.applyCx(_ t: Tableau, _ control: Int, _ target: Int) throws -> Tableau`

### apply_cz

**In plain words:** Adds the controlled-Z gate. It flips the phase when both qubits are set. The order of the two qubits does not matter.
**Inputs:** `t`, the tableau; `a` and `b`, two different qubit numbers. **Result:** the tableau is updated. **It fails when:** a qubit number is too large, or `a` equals `b`.

**Swift:** `Pauli.applyCz(_ t: Tableau, _ a: Int, _ b: Int) throws -> Tableau`

### apply_swap

**In plain words:** Adds a swap of two qubits. Use it to move the contents of two qubits.
**Inputs:** `t`, the tableau; `a` and `b`, two different qubit numbers. **Result:** the tableau is updated. **It fails when:** a qubit number is too large, or `a` equals `b`.

**Swift:** `Pauli.applySwap(_ t: Tableau, _ a: Int, _ b: Int) throws -> Tableau`

### apply_gate

**In plain words:** Adds one gate of any kind to a tableau. Use it when the gate comes from data.
**Inputs:** `t`, the tableau; `gate`, one value of `Gate` (`H`, `S`, `SDag`, `X`, `Y`, `Z`, `Cx`, `Cz` or `Swap`) with qubit numbers from 0 to `n - 1`. **Result:** the tableau is updated. **It fails when:** a qubit number is too large, or the two qubits of a two-qubit gate are equal (invalid input `gate`).

**Swift:** `Pauli.applyGate(_ t: Tableau, _ gate: Gate) throws -> Tableau`

### apply_circuit

**In plain words:** Adds a whole list of gates to a tableau. It checks all gates first, so a bad list changes nothing.
**Inputs:** `t`, the tableau; `gates`, a list of `Gate` values with qubit numbers from 0 to `n - 1`. **Result:** the tableau is updated by all gates, in order. **It fails when:** any gate has a qubit number that is too large or two equal qubits (invalid input `gate`); the tableau does not change.

**Swift:** `Pauli.applyCircuit(_ t: Tableau, _ gates: [Gate]) throws -> Tableau`

### conjugate

**In plain words:** Tells you what a Clifford operation does to a Pauli string. Use it to follow an error through a circuit.
**Inputs:** `t`, a tableau; `p`, a Pauli string with the same number of qubits; `out`, a Pauli string for the result with that same number. **Result:** `out` holds the changed string, with its exact phase. **It fails when:** `p` or `out` has a different number of qubits than `t` (size mismatch); `out` does not change.

**Swift:** `Pauli.conjugate(_ t: Tableau, _ p: PauliString) throws -> PauliString`

### compose

**In plain words:** Joins two Clifford operations into one. The first runs before the second. Use it to merge two circuits into one tableau.
**Inputs:** `first` and `second`, tableaux with the same number of qubits; `out`, a tableau for the result with that same number. **Result:** `out` holds the operation "first, then second". **It fails when:** `second` or `out` has a different number of qubits than `first` (size mismatch); `out` does not change.

**Swift:** `Pauli.compose(_ first: Tableau, _ second: Tableau) throws -> Tableau`

### inverse

**In plain words:** Gives the operation that undoes a Clifford operation. Use it to run a circuit backward.
**Inputs:** `t`, a tableau; `out`, a tableau for the result with the same number of qubits. **Result:** `out` holds the inverse operation. **It fails when:** `out` has a different number of qubits than `t` (size mismatch); `out` does not change.

**Swift:** `Pauli.inverse(_ t: Tableau) throws -> Tableau`

### synthesis_bound

**In plain words:** Tells you how many gates you must make room for before you ask for a circuit. It is an upper limit.
**Inputs:** `n`, the number of qubits (1 to 16384). **Result:** the largest number of gates that `synthesize` can write, `(5 n^2 + 7 n) / 2`. **It fails when:** `n` is 0 or more than 16384 (invalid input `n`).

**Swift:** `Pauli.synthesisBound(_ n: Int) throws -> Int`

### synthesize

**In plain words:** Builds a circuit of gates for a Clifford operation that you have as a tableau. Use it to turn a table into steps that a machine can run.
**Inputs:** `t`, the tableau to build; `work`, scratch storage for a tableau with the same number of qubits; `gates`, an output list of at least `synthesis_bound(n)` entries. **Result:** the number `m` of gates written to `gates[..m]`; applied in order to the identity they give `t`; `work` ends as the identity. **It fails when:** `work` has a different number of qubits than `t` (size mismatch), or `gates` is too short (buffer too small); nothing is written.

**Swift:** `Pauli.synthesize(_ t: Tableau) throws -> [Gate]`

### random_clifford

**In plain words:** Makes a random Clifford operation, where each possible operation is equally likely. Use it to test a program with random circuits.
**Inputs:** `out`, a tableau of 1 to 16384 qubits that takes the result; `rng`, a function that gives a random 64-bit word each time that you call it. **Result:** `out` holds a random operation. **It fails when:** a row is still not allowed after 1000 draws (invalid input `rng`); then `out` is the identity. A good random source almost never does this.

**Swift:** `Pauli.randomClifford(_ n: Int, source: () -> UInt64) throws -> Tableau`

### pauli_to_z_bound

**In plain words:** Tells you the largest number of gates needed to turn a nonidentity Pauli string into one Z letter.

**Swift:** `Pauli.pauliToZBound(_ n: Int) throws -> Int`

### conjugate_inverse

**In plain words:** Tells you how a Pauli string changes when you undo a Clifford operation.

**Swift:** `Pauli.conjugateInverse(_ t: Tableau, _ p: PauliString) throws -> PauliString`

### invert_circuit

**In plain words:** Gives you the circuit that undoes a list of gates.

**Swift:** `Pauli.invertCircuit(_ n: Int, _ gates: [Gate]) throws -> [Gate]`

### cancel_inverse_pairs

**In plain words:** Removes adjacent gates that undo each other. It can find more pairs after a removal.

**Swift:** `Pauli.cancelInversePairs(_ n: Int, _ gates: [Gate]) throws -> [Gate]`

### propagate_pauli

**In plain words:** Follows a Pauli string forward through a circuit.

**Swift:** `Pauli.propagatePauli(_ gates: [Gate], _ p: PauliString) throws -> PauliString`

### propagate_pauli_back

**In plain words:** Follows a Pauli string backward through a circuit.

**Swift:** `Pauli.propagatePauliBack(_ gates: [Gate], _ p: PauliString) throws -> PauliString`

### pauli_to_z_circuit

**In plain words:** Builds gates that turn a nonidentity Pauli string into one positive Z letter.

**Swift:** `Pauli.pauliToZCircuit(_ p: PauliString) throws -> ZCircuit`

### random_pauli

**In plain words:** Makes a random Pauli string with a real sign. Each string, including the identity, is equally likely.

**Swift:** `Pauli.randomPauli(_ n: Int, source: () -> UInt64) throws -> PauliString`

### random_pauli_nonidentity

**In plain words:** Makes a random Pauli string with a real sign and at least one letter other than I.

**Swift:** `Pauli.randomPauliNonidentity(_ n: Int, source: () -> UInt64) throws -> PauliString`

### error_kind

**In plain words:** Gives the error category number from an encoded C status code.

**Swift:** not in this package (see the list above).

### identity

**In plain words:** Gives the Pauli string with the letter `I` on every qubit.
**Inputs:** `n` for the number of qubits. **Result:** a new value. **It fails when:** an argument is out of range (a `PauliError` with kind `invalidInput`).

**Swift:** `Pauli.identity(_ n: Int) throws -> PauliString`

### letter

**In plain words:** Tells you which letter a Pauli string has on one qubit. The result is `Pauli.LETTER_I`, `LETTER_X`, `LETTER_Y` or `LETTER_Z`.
**Inputs:** the Pauli string or tableau and the qubit numbers. **Result:** a new value. **It fails when:** an argument is out of range (a `PauliError` with kind `invalidInput`).

**Swift:** `Pauli.letter(_ p: PauliString, _ q: Int) throws -> Int32`

### set_letter

**In plain words:** Gives a copy of a Pauli string with one letter changed.
**Inputs:** the Pauli string or tableau and the qubit numbers. **Result:** a new value. **It fails when:** an argument is out of range (a `PauliError` with kind `invalidInput`).

**Swift:** `Pauli.setLetter(_ p: PauliString, _ q: Int, _ letter: Int32) throws -> PauliString`

### tableau_identity

**In plain words:** Gives the tableau of the operation that does nothing.
**Inputs:** `n` for the number of qubits. **Result:** a new value. **It fails when:** an argument is out of range (a `PauliError` with kind `invalidInput`).

**Swift:** `Pauli.tableauIdentity(_ n: Int) throws -> Tableau`

### tableau_row

**In plain words:** Gives one row of a tableau as a Pauli string. Rows 0 to n - 1 are the images of X, rows n to 2n - 1 the images of Z.
**Inputs:** the Pauli string or tableau and the qubit numbers. **Result:** a new value. **It fails when:** an argument is out of range (a `PauliError` with kind `invalidInput`).

**Swift:** `Pauli.tableauRow(_ t: Tableau, _ r: Int) throws -> PauliString`

### apply_sqrt_x

**In plain words:** Applies the gate `sqrt x` and gives the new tableau. The old tableau does not change.
**Inputs:** the Pauli string or tableau and the qubit numbers. **Result:** a new value. **It fails when:** an argument is out of range (a `PauliError` with kind `invalidInput`).

**Swift:** `Pauli.applySqrtX(_ t: Tableau, _ q: Int) throws -> Tableau`

### apply_sqrt_x_dag

**In plain words:** Applies the gate `sqrt x dag` and gives the new tableau. The old tableau does not change.
**Inputs:** the Pauli string or tableau and the qubit numbers. **Result:** a new value. **It fails when:** an argument is out of range (a `PauliError` with kind `invalidInput`).

**Swift:** `Pauli.applySqrtXDag(_ t: Tableau, _ q: Int) throws -> Tableau`

### apply_sqrt_y

**In plain words:** Applies the gate `sqrt y` and gives the new tableau. The old tableau does not change.
**Inputs:** the Pauli string or tableau and the qubit numbers. **Result:** a new value. **It fails when:** an argument is out of range (a `PauliError` with kind `invalidInput`).

**Swift:** `Pauli.applySqrtY(_ t: Tableau, _ q: Int) throws -> Tableau`

### apply_sqrt_y_dag

**In plain words:** Applies the gate `sqrt y dag` and gives the new tableau. The old tableau does not change.
**Inputs:** the Pauli string or tableau and the qubit numbers. **Result:** a new value. **It fails when:** an argument is out of range (a `PauliError` with kind `invalidInput`).

**Swift:** `Pauli.applySqrtYDag(_ t: Tableau, _ q: Int) throws -> Tableau`

### apply_cy

**In plain words:** Applies the gate `cy` and gives the new tableau. The old tableau does not change.
**Inputs:** the Pauli string or tableau and the qubit numbers. **Result:** a new value. **It fails when:** an argument is out of range (a `PauliError` with kind `invalidInput`).

**Swift:** `Pauli.applyCy(_ t: Tableau, _ control: Int, _ target: Int) throws -> Tableau`

### apply_iswap

**In plain words:** Applies the gate `iswap` and gives the new tableau. The old tableau does not change.
**Inputs:** the Pauli string or tableau and the qubit numbers. **Result:** a new value. **It fails when:** an argument is out of range (a `PauliError` with kind `invalidInput`).

**Swift:** `Pauli.applyIswap(_ t: Tableau, _ a: Int, _ b: Int) throws -> Tableau`

### apply_iswap_dag

**In plain words:** Applies the gate `iswap dag` and gives the new tableau. The old tableau does not change.
**Inputs:** the Pauli string or tableau and the qubit numbers. **Result:** a new value. **It fails when:** an argument is out of range (a `PauliError` with kind `invalidInput`).

**Swift:** `Pauli.applyIswapDag(_ t: Tableau, _ a: Int, _ b: Int) throws -> Tableau`

### apply_sqrt_xx

**In plain words:** Applies the gate `sqrt xx` and gives the new tableau. The old tableau does not change.
**Inputs:** the Pauli string or tableau and the qubit numbers. **Result:** a new value. **It fails when:** an argument is out of range (a `PauliError` with kind `invalidInput`).

**Swift:** `Pauli.applySqrtXx(_ t: Tableau, _ a: Int, _ b: Int) throws -> Tableau`

### apply_sqrt_xx_dag

**In plain words:** Applies the gate `sqrt xx dag` and gives the new tableau. The old tableau does not change.
**Inputs:** the Pauli string or tableau and the qubit numbers. **Result:** a new value. **It fails when:** an argument is out of range (a `PauliError` with kind `invalidInput`).

**Swift:** `Pauli.applySqrtXxDag(_ t: Tableau, _ a: Int, _ b: Int) throws -> Tableau`

### apply_sqrt_yy

**In plain words:** Applies the gate `sqrt yy` and gives the new tableau. The old tableau does not change.
**Inputs:** the Pauli string or tableau and the qubit numbers. **Result:** a new value. **It fails when:** an argument is out of range (a `PauliError` with kind `invalidInput`).

**Swift:** `Pauli.applySqrtYy(_ t: Tableau, _ a: Int, _ b: Int) throws -> Tableau`

### apply_sqrt_yy_dag

**In plain words:** Applies the gate `sqrt yy dag` and gives the new tableau. The old tableau does not change.
**Inputs:** the Pauli string or tableau and the qubit numbers. **Result:** a new value. **It fails when:** an argument is out of range (a `PauliError` with kind `invalidInput`).

**Swift:** `Pauli.applySqrtYyDag(_ t: Tableau, _ a: Int, _ b: Int) throws -> Tableau`

### apply_sqrt_zz

**In plain words:** Applies the gate `sqrt zz` and gives the new tableau. The old tableau does not change.
**Inputs:** the Pauli string or tableau and the qubit numbers. **Result:** a new value. **It fails when:** an argument is out of range (a `PauliError` with kind `invalidInput`).

**Swift:** `Pauli.applySqrtZz(_ t: Tableau, _ a: Int, _ b: Int) throws -> Tableau`

### apply_sqrt_zz_dag

**In plain words:** Applies the gate `sqrt zz dag` and gives the new tableau. The old tableau does not change.
**Inputs:** the Pauli string or tableau and the qubit numbers. **Result:** a new value. **It fails when:** an argument is out of range (a `PauliError` with kind `invalidInput`).

**Swift:** `Pauli.applySqrtZzDag(_ t: Tableau, _ a: Int, _ b: Int) throws -> Tableau`

### parse_pauli_sparse

**In plain words:** Reads a Pauli string in the sparse text form.
**Inputs:** the Pauli string or tableau and the qubit numbers. **Result:** a new value. **It fails when:** an argument is out of range (a `PauliError` with kind `invalidInput`).

**Swift:** `Pauli.parsePauliSparse(_ s: String, _ n: Int) throws -> PauliString`

### parse_pauli_reversed

**In plain words:** Reads a Pauli string in the reversed text form.
**Inputs:** the Pauli string or tableau and the qubit numbers. **Result:** a new value. **It fails when:** an argument is out of range (a `PauliError` with kind `invalidInput`).

**Swift:** `Pauli.parsePauliReversed(_ s: String) throws -> PauliString`

### write_pauli_sparse

**In plain words:** Writes a Pauli string in the sparse text form.
**Inputs:** the Pauli string or tableau and the qubit numbers. **Result:** a new value. **It fails when:** an argument is out of range (a `PauliError` with kind `invalidInput`).

**Swift:** `Pauli.writePauliSparse(_ p: PauliString) throws -> String`

### write_pauli_reversed

**In plain words:** Writes a Pauli string in the reversed text form.
**Inputs:** the Pauli string or tableau and the qubit numbers. **Result:** a new value. **It fails when:** an argument is out of range (a `PauliError` with kind `invalidInput`).

**Swift:** `Pauli.writePauliReversed(_ p: PauliString) throws -> String`

### state_work_len

**In plain words:** Tells how many words of work memory the measurement functions need (`4 words(n)`).

**Swift:** `Pauli.stateWorkLen(_ n: Int) throws -> Int`

### canonical_rows_len

**In plain words:** Gives the number of row words that `stabilizer_canonical_form` writes for `n` qubits.

**Swift:** `Pauli.canonicalRowsLen(_ n: Int) throws -> Int`

### zero_state

**In plain words:** Makes the state of `n` qubits that are all `|0>`.

**Swift:** `Pauli.zeroState(_ n: Int) throws -> Tableau`

### state_apply_gate

**In plain words:** Applies one gate to a state. Gives the new state.

**Swift:** `Pauli.stateApplyGate(_ t: Tableau, _ gate: Gate) throws -> Tableau`

### state_apply_circuit

**In plain words:** Applies gates to a state, in order. Gives the new state.

**Swift:** `Pauli.stateApplyCircuit(_ t: Tableau, _ gates: [Gate]) throws -> Tableau`

### measure_z

**In plain words:** Measures one qubit in the Z basis. If the result is not certain, it is the bit that you give, and the state collapses to match.

**Swift:** `Pauli.measureZ(_ t: Tableau, _ qubit: Int, randomBit: Bool) throws -> Measurement`

### measure_pauli

**In plain words:** Measures any Hermitian Pauli string (phase +1 or -1).

**Swift:** `Pauli.measurePauli(_ t: Tableau, _ p: PauliString, randomBit: Bool) throws -> Measurement`

### expectation

**In plain words:** Gives the mean value of a Hermitian Pauli string on the state: -1, 0 or 1. The state does not change.

**Swift:** `Pauli.expectation(_ t: Tableau, _ p: PauliString) throws -> Int32`

### reset_z

**In plain words:** Sets a qubit to `|0>`: it measures Z and flips the qubit if the result was -1.

**Swift:** `Pauli.resetZ(_ t: Tableau, _ qubit: Int, randomBit: Bool) throws -> Measurement`

### stabilizer_canonical_form

**In plain words:** Gives the unique canonical stabilizer rows and signs of a state, as two `long[]`.

**Swift:** `Pauli.stabilizerCanonicalForm(_ t: Tableau) throws -> CanonicalForm`

### states_equal

**In plain words:** Tells if two states of the same size are the same state.

**Swift:** `Pauli.statesEqual(_ a: Tableau, _ b: Tableau) throws -> Bool`

## Release notes

- 0.1.2: first release of the Swift package, for Swift 6 on Linux.

## Help

Questions and bug reports: https://github.com/ricemath/ricemath-pauli/issues

Source: https://github.com/ricemath/ricemath-pauli/tree/main/swift

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-pauli/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-pauli/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
