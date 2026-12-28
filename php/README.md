# ricemath-pauli for PHP

**Languages:** [Rust](https://github.com/ricemath/ricemath-pauli/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-pauli/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-pauli/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-pauli/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-pauli/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-pauli/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-pauli/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-pauli/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-pauli/blob/main/docs/pages/under-construction.md#ada) | [Kotlin](https://github.com/ricemath/ricemath-pauli/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-pauli/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-pauli/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-pauli/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-pauli/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-pauli/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-pauli/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-pauli/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-pauli/blob/main/vb/README.md)

## In plain words

This package helps you work with Pauli strings and Clifford tableaux from PHP.
A Pauli string is a row of the letters I, X, Y and Z, one for each qubit, with a sign.
A tableau stores a Clifford operation, the kind of quantum step that turns a Pauli string into another one.
The answers are exact: the library uses whole numbers and bits only, so there is no rounding.
There are no `float` or `double` forms, because no function of the library uses real numbers.

The package is a thin layer over the C library `ricemath-pauli-capi`. It uses the FFI extension of PHP to call that library.

## Install

You need PHP 8.2 or later with the `ffi` extension, and a Rust toolchain to build the C library. The package has no other requirement. Use it from a clone of the repository:

1. Copy the `php/` folder into your project (or use it where it is).
2. Build the C library. From the root of the repository:

```
cargo build --release -p ricemath-pauli-capi
```

   This makes `target/release/libricemath_pauli_capi.so`. On macOS the file is `libricemath_pauli_capi.dylib`. On Windows it is `ricemath_pauli_capi.dll`.
3. Add the folder as a Composer path repository in the `composer.json` of your project, then ask for the package `ricemath/pauli`:

```json
{
    "repositories": [{ "type": "path", "url": "./php" }],
    "require": { "ricemath/pauli": "*@dev" }
}
```

Then run `composer update ricemath/pauli`. Without Composer, use `require 'php/src/autoload.php';` instead of the Composer autoloader.

The package looks for the C library in this order:

1. the file named by the environment variable `RICEMATH_PAULI_LIB`;
2. the folder `php/lib/` of the package (put a copy of the file there);
3. the system search of the operating system (the library path).

When no place works, `PauliException` has the kind `LibraryNotFound`. Its message names each place that was tried.

### The ffi.enable setting

PHP lets a script use FFI only when the setting `ffi.enable` allows it. The default value is `preload`: FFI works from the command line, but in a web server (PHP-FPM or Apache) it works only in a preloaded file.
There are two ways to use the package in a web server:

- Set `ffi.enable=true` in `php.ini`. This lets every script use FFI.
- Keep `ffi.enable=preload` and load the package in a preload script (the setting `opcache.preload`). The preload script must require `php/src/autoload.php` and then call `RiceMath\Pauli\Pauli::version()` one time, so that the library is loaded when the server starts.

From the command line, you can run `php -d ffi.enable=1 your-script.php`.

## Example

```php
<?php

declare(strict_types=1);

require __DIR__ . '/vendor/autoload.php';

use RiceMath\Pauli\Pauli;

$t = Pauli::tableauIdentity(2);
$t = Pauli::applyH($t, 0);
$t = Pauli::applyCx($t, 0, 1);
$z0 = Pauli::parsePauli('+ZI');
echo Pauli::conjugate($t, $z0), "\n";
echo Pauli::writeTableau($t), "\n";
```

Output:

```text
+XX
+ZI,+IX,+XX,+ZZ
```

The values are immutable. A function that changes a tableau gives a new tableau. The result classes `PauliString`, `Tableau`, `Gate`, `Measurement` and `ZCircuit` are `readonly`. Each call uses its own memory and keeps nothing after it returns.
A `PauliString` has `n`, `x`, `z` and `phase`. A `Tableau` has `n`, `bits` and `signs`. A `Gate` has `kind`, `a` and `b`. Use `echo` or `(string)` on a `PauliString` or a `Tableau` to get its text.

## Errors

When the library refuses an input, the function throws `RiceMath\Pauli\PauliException`.
`$e->kind` is a case of the enum `ErrorKind`: `InvalidInput`, `SizeMismatch`, `NotSymplectic`, `Parse`, `BufferTooSmall`, `NullPointer`, `Panic`, `UnknownError` or `LibraryNotFound`.
The other fields are `statusCode`, `argumentPosition`, `field`, `reason`, `expected`, `found`, `index`, `expectedValue` and `foundValue`. A field that the library did not set is `null`.
The program goes on after the exception.

```php
<?php

declare(strict_types=1);

require __DIR__ . '/vendor/autoload.php';

use RiceMath\Pauli\Pauli;
use RiceMath\Pauli\PauliException;

try {
    Pauli::parsePauli('QQ');
} catch (PauliException $e) {
    echo $e->kind->name, "\n";
}
```

Output:

```text
Parse
```

A random source that you give is a PHP callable that returns an `int`. When it throws, the call stops and the same exception is thrown again in PHP.

## Results with a standard deviation

No function of this package gives a result with a standard deviation and a note, because every result is exact. There are no `float` or uncertain forms, no `bulk` calls and no `batch` calls.

## Functions

A qubit number is an `int` from 0. A list is a PHP `list` of `int` or of `Gate`. Each name below is the name of the function in the C library, without the prefix `rm_pauli_`. The PHP call has the same name in camel case, as a static method of `RiceMath\Pauli\Pauli`.

| Function | PHP call | Inputs | Result |
| --- | --- | --- | --- |
| `words` | `Pauli::words(...)` | n: qubits (whole number) | int: 64-bit words, `n` / 64 rounded up |
| `tableau_bits_len` | `Pauli::tableauBitsLen(...)` | n: qubits (1 to 16384) | int: words of the `bits` list |
| `tableau_signs_len` | `Pauli::tableauSignsLen(...)` | n: qubits (1 to 16384) | int: words of the `signs` list |
| `synthesis_bound` | `Pauli::synthesisBound(...)` | n: qubits (1 to 16384) | int: most gates that `synthesize` gives |
| `pauli_to_z_bound` | `Pauli::pauliToZBound(...)` | n: qubits (1 to 16384) | int: most gates that `pauliToZCircuit` gives |
| `state_work_len` | `Pauli::stateWorkLen(...)` | n: qubits (1 to 16384) | int: work words of the state functions |
| `canonical_rows_len` | `Pauli::canonicalRowsLen(...)` | n: qubits (1 to 16384) | int: row words of `stabilizerCanonicalForm` |
| `identity` | `Pauli::identity(...)` | n: qubits (1 to 16384) | PauliString: `+` and `I` on each qubit |
| `letter` | `Pauli::letter(...)` | p: PauliString; q: qubit | int: LETTER_I, LETTER_X, LETTER_Y or LETTER_Z |
| `set_letter` | `Pauli::setLetter(...)` | p: PauliString; q: qubit; letter: LETTER_ constant | PauliString: `p` with one letter changed |
| `weight` | `Pauli::weight(...)` | p: PauliString | int: number of qubits where `p` is not I |
| `support` | `Pauli::support(...)` | p: PauliString | list of int: qubits where `p` is not I |
| `product` | `Pauli::product(...)` | a, b: PauliString (same qubits) | PauliString: the product, with its phase |
| `symplectic_inner_product` | `Pauli::symplecticInnerProduct(...)` | a, b: PauliString (same qubits) | int: 0 or 1 |
| `commutes` | `Pauli::commutes(...)` | a, b: PauliString (same qubits) | bool: true when they commute |
| `apply_h` | `Pauli::applyH(...)` | t: Tableau; q: qubit | Tableau: after the gate H |
| `apply_s` | `Pauli::applyS(...)` | t: Tableau; q: qubit | Tableau: after the gate S |
| `apply_s_dag` | `Pauli::applySDag(...)` | t: Tableau; q: qubit | Tableau: after the gate S dagger |
| `apply_x` | `Pauli::applyX(...)` | t: Tableau; q: qubit | Tableau: after the gate X |
| `apply_y` | `Pauli::applyY(...)` | t: Tableau; q: qubit | Tableau: after the gate Y |
| `apply_z` | `Pauli::applyZ(...)` | t: Tableau; q: qubit | Tableau: after the gate Z |
| `apply_sqrt_x` | `Pauli::applySqrtX(...)` | t: Tableau; q: qubit | Tableau: after the gate square root of X |
| `apply_sqrt_x_dag` | `Pauli::applySqrtXDag(...)` | t: Tableau; q: qubit | Tableau: after the gate square root of X, dagger |
| `apply_sqrt_y` | `Pauli::applySqrtY(...)` | t: Tableau; q: qubit | Tableau: after the gate square root of Y |
| `apply_sqrt_y_dag` | `Pauli::applySqrtYDag(...)` | t: Tableau; q: qubit | Tableau: after the gate square root of Y, dagger |
| `apply_cx` | `Pauli::applyCx(...)` | t: Tableau; two different qubits | Tableau: after the gate CX (control `control`, target `target`) |
| `apply_cy` | `Pauli::applyCy(...)` | t: Tableau; two different qubits | Tableau: after the gate CY (control `control`, target `target`) |
| `apply_cz` | `Pauli::applyCz(...)` | t: Tableau; two different qubits | Tableau: after the gate CZ |
| `apply_swap` | `Pauli::applySwap(...)` | t: Tableau; two different qubits | Tableau: after the gate SWAP |
| `apply_iswap` | `Pauli::applyIswap(...)` | t: Tableau; two different qubits | Tableau: after the gate iSWAP |
| `apply_iswap_dag` | `Pauli::applyIswapDag(...)` | t: Tableau; two different qubits | Tableau: after the gate iSWAP dagger |
| `apply_sqrt_xx` | `Pauli::applySqrtXx(...)` | t: Tableau; two different qubits | Tableau: after the gate square root of XX |
| `apply_sqrt_xx_dag` | `Pauli::applySqrtXxDag(...)` | t: Tableau; two different qubits | Tableau: after the gate square root of XX, dagger |
| `apply_sqrt_yy` | `Pauli::applySqrtYy(...)` | t: Tableau; two different qubits | Tableau: after the gate square root of YY |
| `apply_sqrt_yy_dag` | `Pauli::applySqrtYyDag(...)` | t: Tableau; two different qubits | Tableau: after the gate square root of YY, dagger |
| `apply_sqrt_zz` | `Pauli::applySqrtZz(...)` | t: Tableau; two different qubits | Tableau: after the gate square root of ZZ |
| `apply_sqrt_zz_dag` | `Pauli::applySqrtZzDag(...)` | t: Tableau; two different qubits | Tableau: after the gate square root of ZZ, dagger |
| `tableau_identity` | `Pauli::tableauIdentity(...)` | n: qubits (1 to 16384) | Tableau: the identity operation |
| `is_symplectic` | `Pauli::isSymplectic(...)` | n: qubits; bits: list of int (words) | bool: true when the bits obey the symplectic rule |
| `tableau_row` | `Pauli::tableauRow(...)` | t: Tableau; r: row (0 to 2n - 1) | PauliString: row `r` |
| `apply_gate` | `Pauli::applyGate(...)` | t: Tableau; gate: Gate | Tableau: after the gate |
| `apply_circuit` | `Pauli::applyCircuit(...)` | t: Tableau; gates: list of Gate | Tableau: after all the gates, in order |
| `conjugate` | `Pauli::conjugate(...)` | t: Tableau; p: PauliString | PauliString: the image of `p` |
| `conjugate_inverse` | `Pauli::conjugateInverse(...)` | t: Tableau; p: PauliString | PauliString: the image of `p` under the inverse of `t` |
| `compose` | `Pauli::compose(...)` | first, second: Tableau (same qubits) | Tableau: `first`, then `second` |
| `inverse` | `Pauli::inverse(...)` | t: Tableau | Tableau: the inverse operation |
| `random_clifford` | `Pauli::randomClifford(...)` | n: qubits; source: callable that gives 64-bit ints | Tableau: a random Clifford operation |
| `random_pauli` | `Pauli::randomPauli(...)` | n: qubits; source: callable that gives 64-bit ints | PauliString: a random string |
| `random_pauli_nonidentity` | `Pauli::randomPauliNonidentity(...)` | n: qubits; source: callable that gives 64-bit ints | PauliString: a random string that is not the identity |
| `synthesize` | `Pauli::synthesize(...)` | t: Tableau | list of Gate: a circuit that builds `t` from the identity |
| `parse_pauli` | `Pauli::parsePauli(...)` | s: text such as `-XZI` | PauliString |
| `write_pauli` | `Pauli::writePauli(...)` | p: PauliString | string, such as `-XZI` |
| `parse_tableau` | `Pauli::parseTableau(...)` | s: text, 2n strings separated by commas | Tableau |
| `write_tableau` | `Pauli::writeTableau(...)` | t: Tableau | string: 2n strings separated by commas |
| `error_kind` | `Pauli::errorKind(...)` | code: int, a status code of the C library | ErrorKind (an enum) |
| `error_kind_name` | `Pauli::errorKindName(...)` | code: int, a status code of the C library | string: the name of the kind |
| `version` | `Pauli::version(...)` | none | string: the version of the C library |
| `parse_pauli_sparse` | `Pauli::parsePauliSparse(...)` | s: text such as `-Y0*X1`; n: qubits | PauliString |
| `parse_pauli_reversed` | `Pauli::parsePauliReversed(...)` | s: text with the letters in reverse order | PauliString |
| `write_pauli_sparse` | `Pauli::writePauliSparse(...)` | p: PauliString | string, such as `-Y0*X1` |
| `write_pauli_reversed` | `Pauli::writePauliReversed(...)` | p: PauliString | string with the letters in reverse order |
| `invert_circuit` | `Pauli::invertCircuit(...)` | n: qubits; gates: list of Gate | list of Gate: the circuit that undoes `gates` |
| `cancel_inverse_pairs` | `Pauli::cancelInversePairs(...)` | n: qubits; gates: list of Gate | list of Gate: without the adjacent pairs that cancel |
| `propagate_pauli` | `Pauli::propagatePauli(...)` | gates: list of Gate; p: PauliString | PauliString: `p` after the circuit |
| `propagate_pauli_back` | `Pauli::propagatePauliBack(...)` | gates: list of Gate; p: PauliString | PauliString: `p` before the circuit |
| `pauli_to_z_circuit` | `Pauli::pauliToZCircuit(...)` | p: PauliString (not the identity) | ZCircuit: `gates` (list of Gate) and `target` (qubit) |
| `zero_state` | `Pauli::zeroState(...)` | n: qubits (1 to 16384) | Tableau: the state of `n` qubits that are all `|0>` |
| `state_apply_gate` | `Pauli::stateApplyGate(...)` | t: Tableau (a state); gate: Gate | Tableau: the new state |
| `state_apply_circuit` | `Pauli::stateApplyCircuit(...)` | t: Tableau (a state); gates: list of Gate | Tableau: the new state |
| `measure_z` | `Pauli::measureZ(...)` | t: Tableau (a state); qubit; randomBit: bool | Measurement: `outcome`, `random`, `state` |
| `measure_pauli` | `Pauli::measurePauli(...)` | t: Tableau (a state); p: PauliString; randomBit: bool | Measurement: `outcome`, `random`, `state` |
| `expectation` | `Pauli::expectation(...)` | t: Tableau (a state); p: PauliString | int: -1, 0 or 1 |
| `reset_z` | `Pauli::resetZ(...)` | t: Tableau (a state); qubit; randomBit: bool | Measurement: the qubit is `|0>` in `state` |
| `stabilizer_canonical_form` | `Pauli::stabilizerCanonicalForm(...)` | t: Tableau (a state) | array of two lists of int: the rows and the signs |
| `states_equal` | `Pauli::statesEqual(...)` | a, b: Tableau (states) | bool: true when the stabilizer groups are equal |

### words

**In plain words:** Tells you how many 64-bit blocks you need to hold one bit for each of `n` qubits. Use it before you make storage for a Pauli string.
**Inputs:** n: qubits (whole number). **Result:** int: 64-bit words, `n` / 64 rounded up.

**PHP:** `Pauli::words(...)`

### tableau_bits_len

**In plain words:** Tells you how long the `bits` storage of a tableau must be. Use it before you make a tableau.
**Inputs:** n: qubits (1 to 16384). **Result:** int: words of the `bits` list.

**PHP:** `Pauli::tableauBitsLen(...)`

### tableau_signs_len

**In plain words:** Tells you how long the `signs` storage of a tableau must be. There is one sign for each of the `2n` rows.
**Inputs:** n: qubits (1 to 16384). **Result:** int: words of the `signs` list.

**PHP:** `Pauli::tableauSignsLen(...)`

### synthesis_bound

**In plain words:** Tells you how many gates you must make room for before you ask for a circuit. It is an upper limit.
**Inputs:** n: qubits (1 to 16384). **Result:** int: most gates that `synthesize` gives.

**PHP:** `Pauli::synthesisBound(...)`

### pauli_to_z_bound

**In plain words:** Tells you the largest number of gates needed to turn a nonidentity Pauli string into one Z letter.
**Inputs:** n: qubits (1 to 16384). **Result:** int: most gates that `pauliToZCircuit` gives.

**PHP:** `Pauli::pauliToZBound(...)`

### state_work_len

**In plain words:** Tells how many words of work memory the measurement functions need (`4 words(n)`).
**Inputs:** n: qubits (1 to 16384). **Result:** int: work words of the state functions.

**PHP:** `Pauli::stateWorkLen(...)`

### canonical_rows_len

**In plain words:** Gives the number of row words that `stabilizer_canonical_form` writes for `n` qubits.
**Inputs:** n: qubits (1 to 16384). **Result:** int: row words of `stabilizerCanonicalForm`.

**PHP:** `Pauli::canonicalRowsLen(...)`

### identity

**In plain words:** Gives the Pauli string with the letter `I` on every qubit.
**Inputs:** n: qubits (1 to 16384). **Result:** PauliString: `+` and `I` on each qubit.

**PHP:** `Pauli::identity(...)`

### letter

**In plain words:** Tells you which letter a Pauli string has on one qubit. The result is `Pauli.LETTER_I`, `LETTER_X`, `LETTER_Y` or `LETTER_Z`.
**Inputs:** p: PauliString; q: qubit. **Result:** int: LETTER_I, LETTER_X, LETTER_Y or LETTER_Z.

**PHP:** `Pauli::letter(...)`

### set_letter

**In plain words:** Gives a copy of a Pauli string with one letter changed.
**Inputs:** p: PauliString; q: qubit; letter: LETTER_ constant. **Result:** PauliString: `p` with one letter changed.

**PHP:** `Pauli::setLetter(...)`

### weight

**In plain words:** Tells you how many qubits a Pauli string changes. Use it to measure how large an error is.
**Inputs:** p: PauliString. **Result:** int: number of qubits where `p` is not I.

**PHP:** `Pauli::weight(...)`

### support

**In plain words:** Gives you the list of qubits that a Pauli string changes. Use it to find where an error sits.
**Inputs:** p: PauliString. **Result:** list of int: qubits where `p` is not I.

**PHP:** `Pauli::support(...)`

### product

**In plain words:** Multiplies two Pauli strings and gives the exact phase of the result. Use it when you join two errors or two checks.
**Inputs:** a, b: PauliString (same qubits). **Result:** PauliString: the product, with its phase.

**PHP:** `Pauli::product(...)`

### symplectic_inner_product

**In plain words:** Gives 0 when two Pauli strings commute and 1 when they anticommute. Use it when you want a number, for example to fill a matrix.
**Inputs:** a, b: PauliString (same qubits). **Result:** int: 0 or 1.

**PHP:** `Pauli::symplecticInnerProduct(...)`

### commutes

**In plain words:** Tells you if two Pauli strings can swap places without a sign change. Use it to test if two checks can be measured together.
**Inputs:** a, b: PauliString (same qubits). **Result:** bool: true when they commute.

**PHP:** `Pauli::commutes(...)`

### apply_h

**In plain words:** Adds the Hadamard gate to a tableau. The Hadamard gate swaps the roles of `X` and `Z` on one qubit.
**Inputs:** t: Tableau; q: qubit. **Result:** Tableau: after the gate H.

**PHP:** `Pauli::applyH(...)`

### apply_s

**In plain words:** Adds the phase gate S to a tableau. It turns `X` into `Y` on one qubit.
**Inputs:** t: Tableau; q: qubit. **Result:** Tableau: after the gate S.

**PHP:** `Pauli::applyS(...)`

### apply_s_dag

**In plain words:** Adds the gate that undoes S. Use it to take back an S gate.
**Inputs:** t: Tableau; q: qubit. **Result:** Tableau: after the gate S dagger.

**PHP:** `Pauli::applySDag(...)`

### apply_x

**In plain words:** Adds the Pauli `X` gate, the bit flip, to a tableau.
**Inputs:** t: Tableau; q: qubit. **Result:** Tableau: after the gate X.

**PHP:** `Pauli::applyX(...)`

### apply_y

**In plain words:** Adds the Pauli `Y` gate to a tableau.
**Inputs:** t: Tableau; q: qubit. **Result:** Tableau: after the gate Y.

**PHP:** `Pauli::applyY(...)`

### apply_z

**In plain words:** Adds the Pauli `Z` gate, the phase flip, to a tableau.
**Inputs:** t: Tableau; q: qubit. **Result:** Tableau: after the gate Z.

**PHP:** `Pauli::applyZ(...)`

### apply_sqrt_x

**In plain words:** Applies the gate `sqrt x` and gives the new tableau. The old tableau does not change.
**Inputs:** t: Tableau; q: qubit. **Result:** Tableau: after the gate square root of X.

**PHP:** `Pauli::applySqrtX(...)`

### apply_sqrt_x_dag

**In plain words:** Applies the gate `sqrt x dag` and gives the new tableau. The old tableau does not change.
**Inputs:** t: Tableau; q: qubit. **Result:** Tableau: after the gate square root of X, dagger.

**PHP:** `Pauli::applySqrtXDag(...)`

### apply_sqrt_y

**In plain words:** Applies the gate `sqrt y` and gives the new tableau. The old tableau does not change.
**Inputs:** t: Tableau; q: qubit. **Result:** Tableau: after the gate square root of Y.

**PHP:** `Pauli::applySqrtY(...)`

### apply_sqrt_y_dag

**In plain words:** Applies the gate `sqrt y dag` and gives the new tableau. The old tableau does not change.
**Inputs:** t: Tableau; q: qubit. **Result:** Tableau: after the gate square root of Y, dagger.

**PHP:** `Pauli::applySqrtYDag(...)`

### apply_cx

**In plain words:** Adds the controlled-NOT gate. It flips the target qubit when the control qubit is set.
**Inputs:** t: Tableau; two different qubits. **Result:** Tableau: after the gate CX (control `control`, target `target`).

**PHP:** `Pauli::applyCx(...)`

### apply_cy

**In plain words:** Applies the gate `cy` and gives the new tableau. The old tableau does not change.
**Inputs:** t: Tableau; two different qubits. **Result:** Tableau: after the gate CY (control `control`, target `target`).

**PHP:** `Pauli::applyCy(...)`

### apply_cz

**In plain words:** Adds the controlled-Z gate. It flips the phase when both qubits are set. The order of the two qubits does not matter.
**Inputs:** t: Tableau; two different qubits. **Result:** Tableau: after the gate CZ.

**PHP:** `Pauli::applyCz(...)`

### apply_swap

**In plain words:** Adds a swap of two qubits. Use it to move the contents of two qubits.
**Inputs:** t: Tableau; two different qubits. **Result:** Tableau: after the gate SWAP.

**PHP:** `Pauli::applySwap(...)`

### apply_iswap

**In plain words:** Applies the gate `iswap` and gives the new tableau. The old tableau does not change.
**Inputs:** t: Tableau; two different qubits. **Result:** Tableau: after the gate iSWAP.

**PHP:** `Pauli::applyIswap(...)`

### apply_iswap_dag

**In plain words:** Applies the gate `iswap dag` and gives the new tableau. The old tableau does not change.
**Inputs:** t: Tableau; two different qubits. **Result:** Tableau: after the gate iSWAP dagger.

**PHP:** `Pauli::applyIswapDag(...)`

### apply_sqrt_xx

**In plain words:** Applies the gate `sqrt xx` and gives the new tableau. The old tableau does not change.
**Inputs:** t: Tableau; two different qubits. **Result:** Tableau: after the gate square root of XX.

**PHP:** `Pauli::applySqrtXx(...)`

### apply_sqrt_xx_dag

**In plain words:** Applies the gate `sqrt xx dag` and gives the new tableau. The old tableau does not change.
**Inputs:** t: Tableau; two different qubits. **Result:** Tableau: after the gate square root of XX, dagger.

**PHP:** `Pauli::applySqrtXxDag(...)`

### apply_sqrt_yy

**In plain words:** Applies the gate `sqrt yy` and gives the new tableau. The old tableau does not change.
**Inputs:** t: Tableau; two different qubits. **Result:** Tableau: after the gate square root of YY.

**PHP:** `Pauli::applySqrtYy(...)`

### apply_sqrt_yy_dag

**In plain words:** Applies the gate `sqrt yy dag` and gives the new tableau. The old tableau does not change.
**Inputs:** t: Tableau; two different qubits. **Result:** Tableau: after the gate square root of YY, dagger.

**PHP:** `Pauli::applySqrtYyDag(...)`

### apply_sqrt_zz

**In plain words:** Applies the gate `sqrt zz` and gives the new tableau. The old tableau does not change.
**Inputs:** t: Tableau; two different qubits. **Result:** Tableau: after the gate square root of ZZ.

**PHP:** `Pauli::applySqrtZz(...)`

### apply_sqrt_zz_dag

**In plain words:** Applies the gate `sqrt zz dag` and gives the new tableau. The old tableau does not change.
**Inputs:** t: Tableau; two different qubits. **Result:** Tableau: after the gate square root of ZZ, dagger.

**PHP:** `Pauli::applySqrtZzDag(...)`

### tableau_identity

**In plain words:** Gives the tableau of the operation that does nothing.
**Inputs:** n: qubits (1 to 16384). **Result:** Tableau: the identity operation.

**PHP:** `Pauli::tableauIdentity(...)`

### is_symplectic

**In plain words:** Tells you if the bits of a table can come from a real Clifford operation. Use it to check data that you read from a file or from a user.
**Inputs:** n: qubits; bits: list of int (words). **Result:** bool: true when the bits obey the symplectic rule.

**PHP:** `Pauli::isSymplectic(...)`

### tableau_row

**In plain words:** Gives one row of a tableau as a Pauli string. Rows 0 to n - 1 are the images of X, rows n to 2n - 1 the images of Z.
**Inputs:** t: Tableau; r: row (0 to 2n - 1). **Result:** PauliString: row `r`.

**PHP:** `Pauli::tableauRow(...)`

### apply_gate

**In plain words:** Adds one gate of any kind to a tableau. Use it when the gate comes from data.
**Inputs:** t: Tableau; gate: Gate. **Result:** Tableau: after the gate.

**PHP:** `Pauli::applyGate(...)`

### apply_circuit

**In plain words:** Adds a whole list of gates to a tableau. It checks all gates first, so a bad list changes nothing.
**Inputs:** t: Tableau; gates: list of Gate. **Result:** Tableau: after all the gates, in order.

**PHP:** `Pauli::applyCircuit(...)`

### conjugate

**In plain words:** Tells you what a Clifford operation does to a Pauli string. Use it to follow an error through a circuit.
**Inputs:** t: Tableau; p: PauliString. **Result:** PauliString: the image of `p`.

**PHP:** `Pauli::conjugate(...)`

### conjugate_inverse

**In plain words:** Tells you how a Pauli string changes when you undo a Clifford operation.
**Inputs:** t: Tableau; p: PauliString. **Result:** PauliString: the image of `p` under the inverse of `t`.

**PHP:** `Pauli::conjugateInverse(...)`

### compose

**In plain words:** Joins two Clifford operations into one. The first runs before the second. Use it to merge two circuits into one tableau.
**Inputs:** first, second: Tableau (same qubits). **Result:** Tableau: `first`, then `second`.

**PHP:** `Pauli::compose(...)`

### inverse

**In plain words:** Gives the operation that undoes a Clifford operation. Use it to run a circuit backward.
**Inputs:** t: Tableau. **Result:** Tableau: the inverse operation.

**PHP:** `Pauli::inverse(...)`

### random_clifford

**In plain words:** Makes a random Clifford operation, where each possible operation is equally likely. Use it to test a program with random circuits.
**Inputs:** n: qubits; source: callable that gives 64-bit ints. **Result:** Tableau: a random Clifford operation.

**PHP:** `Pauli::randomClifford(...)`

### random_pauli

**In plain words:** Makes a random Pauli string with a real sign. Each string, including the identity, is equally likely.
**Inputs:** n: qubits; source: callable that gives 64-bit ints. **Result:** PauliString: a random string.

**PHP:** `Pauli::randomPauli(...)`

### random_pauli_nonidentity

**In plain words:** Makes a random Pauli string with a real sign and at least one letter other than I.
**Inputs:** n: qubits; source: callable that gives 64-bit ints. **Result:** PauliString: a random string that is not the identity.

**PHP:** `Pauli::randomPauliNonidentity(...)`

### synthesize

**In plain words:** Builds a circuit of gates for a Clifford operation that you have as a tableau. Use it to turn a table into steps that a machine can run.
**Inputs:** t: Tableau. **Result:** list of Gate: a circuit that builds `t` from the identity.

**PHP:** `Pauli::synthesize(...)`

### parse_pauli

**In plain words:** Reads a Pauli string from text such as `-XZI`. Use it to take input from a file or a person.
**Inputs:** s: text such as `-XZI`. **Result:** PauliString.

**PHP:** `Pauli::parsePauli(...)`

### write_pauli

**In plain words:** Writes a Pauli string as text, such as `+iXYZI`. Use it to show a result or to save it.
**Inputs:** p: PauliString. **Result:** string, such as `-XZI`.

**PHP:** `Pauli::writePauli(...)`

### parse_tableau

**In plain words:** Reads a Clifford operation from text such as `+Z,+X`. Use it to load a saved operation.
**Inputs:** s: text, 2n strings separated by commas. **Result:** Tableau.

**PHP:** `Pauli::parseTableau(...)`

### write_tableau

**In plain words:** Writes a tableau as text. Use it to save or to show a Clifford operation.
**Inputs:** t: Tableau. **Result:** string: 2n strings separated by commas.

**PHP:** `Pauli::writeTableau(...)`

### error_kind

**In plain words:** Gives the error category number from an encoded C status code.
**Inputs:** code: int, a status code of the C library. **Result:** ErrorKind (an enum).

**PHP:** `Pauli::errorKind(...)`

### error_kind_name

**In plain words:** Gives the error category as text from an encoded C status code.
**Inputs:** code: int, a status code of the C library. **Result:** string: the name of the kind.

**PHP:** `Pauli::errorKindName(...)`

### version

**In plain words:** Gives the version of the C library that the gateway uses.
**Inputs:** none. **Result:** string: the version of the C library.

**PHP:** `Pauli::version(...)`

### parse_pauli_sparse

**In plain words:** Reads a Pauli string in the sparse text form.
**Inputs:** s: text such as `-Y0*X1`; n: qubits. **Result:** PauliString.

**PHP:** `Pauli::parsePauliSparse(...)`

### parse_pauli_reversed

**In plain words:** Reads a Pauli string in the reversed text form.
**Inputs:** s: text with the letters in reverse order. **Result:** PauliString.

**PHP:** `Pauli::parsePauliReversed(...)`

### write_pauli_sparse

**In plain words:** Writes a Pauli string in the sparse text form.
**Inputs:** p: PauliString. **Result:** string, such as `-Y0*X1`.

**PHP:** `Pauli::writePauliSparse(...)`

### write_pauli_reversed

**In plain words:** Writes a Pauli string in the reversed text form.
**Inputs:** p: PauliString. **Result:** string with the letters in reverse order.

**PHP:** `Pauli::writePauliReversed(...)`

### invert_circuit

**In plain words:** Gives you the circuit that undoes a list of gates.
**Inputs:** n: qubits; gates: list of Gate. **Result:** list of Gate: the circuit that undoes `gates`.

**PHP:** `Pauli::invertCircuit(...)`

### cancel_inverse_pairs

**In plain words:** Removes adjacent gates that undo each other. It can find more pairs after a removal.
**Inputs:** n: qubits; gates: list of Gate. **Result:** list of Gate: without the adjacent pairs that cancel.

**PHP:** `Pauli::cancelInversePairs(...)`

### propagate_pauli

**In plain words:** Follows a Pauli string forward through a circuit.
**Inputs:** gates: list of Gate; p: PauliString. **Result:** PauliString: `p` after the circuit.

**PHP:** `Pauli::propagatePauli(...)`

### propagate_pauli_back

**In plain words:** Follows a Pauli string backward through a circuit.
**Inputs:** gates: list of Gate; p: PauliString. **Result:** PauliString: `p` before the circuit.

**PHP:** `Pauli::propagatePauliBack(...)`

### pauli_to_z_circuit

**In plain words:** Builds gates that turn a nonidentity Pauli string into one positive Z letter.
**Inputs:** p: PauliString (not the identity). **Result:** ZCircuit: `gates` (list of Gate) and `target` (qubit).

**PHP:** `Pauli::pauliToZCircuit(...)`

### zero_state

**In plain words:** Makes the state of `n` qubits that are all `|0>`.
**Inputs:** n: qubits (1 to 16384). **Result:** Tableau: the state of `n` qubits that are all `|0>`.

**PHP:** `Pauli::zeroState(...)`

### state_apply_gate

**In plain words:** Applies one gate to a state. Gives the new state.
**Inputs:** t: Tableau (a state); gate: Gate. **Result:** Tableau: the new state.

**PHP:** `Pauli::stateApplyGate(...)`

### state_apply_circuit

**In plain words:** Applies gates to a state, in order. Gives the new state.
**Inputs:** t: Tableau (a state); gates: list of Gate. **Result:** Tableau: the new state.

**PHP:** `Pauli::stateApplyCircuit(...)`

### measure_z

**In plain words:** Measures one qubit in the Z basis. If the result is not certain, it is the bit that you give, and the state collapses to match.
**Inputs:** t: Tableau (a state); qubit; randomBit: bool. **Result:** Measurement: `outcome`, `random`, `state`.

**PHP:** `Pauli::measureZ(...)`

### measure_pauli

**In plain words:** Measures any Hermitian Pauli string (phase +1 or -1).
**Inputs:** t: Tableau (a state); p: PauliString; randomBit: bool. **Result:** Measurement: `outcome`, `random`, `state`.

**PHP:** `Pauli::measurePauli(...)`

### expectation

**In plain words:** Gives the mean value of a Hermitian Pauli string on the state: -1, 0 or 1. The state does not change.
**Inputs:** t: Tableau (a state); p: PauliString. **Result:** int: -1, 0 or 1.

**PHP:** `Pauli::expectation(...)`

### reset_z

**In plain words:** Sets a qubit to `|0>`: it measures Z and flips the qubit if the result was -1.
**Inputs:** t: Tableau (a state); qubit; randomBit: bool. **Result:** Measurement: the qubit is `|0>` in `state`.

**PHP:** `Pauli::resetZ(...)`

### stabilizer_canonical_form

**In plain words:** Gives the unique canonical stabilizer rows and signs of a state, as two lists of `int`.
**Inputs:** t: Tableau (a state). **Result:** array of two lists of int: the rows and the signs.

**PHP:** `Pauli::stabilizerCanonicalForm(...)`

### states_equal

**In plain words:** Tells if two states of the same size are the same state.
**Inputs:** a, b: Tableau (states). **Result:** bool: true when the stabilizer groups are equal.

**PHP:** `Pauli::statesEqual(...)`

## Release notes

- 0.1.2: first release of the PHP package. It is not on a package index: build it from the source.

## Help

Questions and bug reports: https://github.com/ricemath/ricemath-pauli/issues

Source: https://github.com/ricemath/ricemath-pauli/tree/main/php

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-pauli/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-pauli/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
