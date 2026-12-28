# ricemath-pauli for C# and .NET

**Languages:** [Rust](https://github.com/ricemath/ricemath-pauli/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-pauli/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-pauli/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-pauli/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-pauli/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-pauli/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-pauli/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-pauli/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-pauli/blob/main/docs/pages/under-construction.md#ada) | [Kotlin](https://github.com/ricemath/ricemath-pauli/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-pauli/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-pauli/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-pauli/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-pauli/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-pauli/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-pauli/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-pauli/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-pauli/blob/main/vb/README.md)

## In plain words

This library helps you work with Pauli strings and Clifford tableaux from C#, F# and Visual Basic.
A Pauli string is a row of the letters I, X, Y and Z, one for each qubit, with a sign.
A tableau stores a Clifford operation, the kind of quantum step that turns a Pauli string into another one.
The answers are exact: the library uses whole numbers and bits only, so there is no rounding.
There are no `float` or `double` forms, because no function of the library uses real numbers.

## Install

Until then, build it from the source. You need the .NET SDK 10 or later and a Rust toolchain. From the repository root:

```
cargo build --release -p ricemath-pauli-capi
dotnet build csharp/src/RiceMath.Pauli.csproj
dotnet add reference csharp/src/RiceMath.Pauli.csproj
export RICEMATH_PAULI_LIB=$PWD/target/release/libricemath_pauli_capi.so
```

The last line names the C library. On macOS the file is `libricemath_pauli_capi.dylib`. On Windows it is `ricemath_pauli_capi.dll`.

When the package is on NuGet, this command installs it:

```
dotnet add package RiceMath.Pauli
```

The package holds the C library in `runtimes/<rid>/native/` for these platforms: linux-x64, linux-arm64, osx-x64, osx-arm64 and win-x64.
The platform win-arm64 is not built, because no workflow of this repository builds the C library for it; there you set `RICEMATH_PAULI_LIB` (see below).
The package has no package dependency.

The assembly is `RiceMath.Pauli` (target `net10.0`). It needs no other package.
Add a reference to the assembly, for example `dotnet add reference csharp/src/RiceMath.Pauli.csproj`, and put the C library next to your program or name it as shown below.
The assembly calls the C library `ricemath_pauli_capi` (the file is `libricemath_pauli_capi.so` on Linux, `libricemath_pauli_capi.dylib` on macOS and `ricemath_pauli_capi.dll` on Windows).
The assembly looks for the library in this order:
1. the file named by the environment variable `RICEMATH_PAULI_LIB`;
2. the library that is packed with the assembly, in the folder of the assembly;
3. the system library path.

If none works, the error names the variable `RICEMATH_PAULI_LIB` and the expected file name.

## Example

```csharp
using RiceMath.Pauli;

PauliString a = PauliLibrary.ParsePauli("XYZ");
PauliString b = PauliLibrary.ParsePauli("ZZI");
Console.WriteLine(PauliLibrary.Product(a, b));
Console.WriteLine(PauliLibrary.Commutes(a, b));
```

Output:

```text
+YXZ
True
```

A `PauliString` or a `Tableau` is an object. A method such as `ApplyH` changes the tableau that you give it.
Each call keeps nothing after it returns. The methods are safe to call from more than one thread, when each thread uses its own objects.
A slice is a `ReadOnlySpan<ulong>` or a `ReadOnlySpan<Gate>`. A circuit is an array of `Gate`.
A random source that you give is a `Func<ulong>`. When it throws, the call stops and the same exception is thrown again in C#.

### F#

```fsharp
open RiceMath.Pauli

let a = PauliLibrary.ParsePauli "XYZ"
let b = PauliLibrary.ParsePauli "ZZI"
printfn "%O" (PauliLibrary.Product(a, b))
```

Output: `+YXZ`

### Visual Basic

```vb
Imports RiceMath.Pauli

Module Example
    Sub Main()
        Dim a As PauliString = PauliLibrary.ParsePauli("XYZ")
        Dim b As PauliString = PauliLibrary.ParsePauli("ZZI")
        Console.WriteLine(PauliLibrary.Product(a, b))
    End Sub
End Module
```

Output: `+YXZ`

## Errors

When the library rejects an input, the method throws `PauliException`.
`e.Kind` is one of `InvalidInput`, `SizeMismatch`, `NotSymplectic`, `Parse`, `BufferTooSmall`, `NullPointer`, `Panic` and `UnknownError`.
The other fields are `ArgumentPosition`, `Field`, `Reason`, `Expected`, `Found`, `Index`, `ExpectedValue` and `FoundValue`.
The program goes on after the exception.

```csharp
try
{
    PauliLibrary.ParsePauli("XQZ");
}
catch (PauliException e)
{
    Console.WriteLine(e.Kind);
}
```

Output:

```text
Parse
```

## Functions

Values: `PauliString` (with `N` and `Phase`), `Tableau` (with `N`, `Bits` and `Signs`), `Gate` (a `readonly record struct` with `Kind`, `A` and `B`) and `ZCircuit` (a `readonly record struct`). A qubit number is an `int`.

Not in this language: error_kind, error_kind_name

- `rm_pauli_error_kind`: the exception class `PauliException` holds the kind as the enum `ErrorKind`, so a status code never goes back to the caller as a number.
- `rm_pauli_error_kind_name`: the name of the kind is the name of the enum value (`ErrorKind.ToString()`).

### words

**In plain words:** Tells you how many 64-bit blocks you need to hold one bit for each of `n` qubits. Use it before you make storage for a Pauli string.
**Inputs:** `n`, the number of qubits (any whole number from 0). **Result:** the number of words, `n` divided by 64, rounded up. **It fails when:** never. **Method:** It divides `n` by 64 and rounds up.

**C#:** `PauliLibrary.Words(...)`

### tableau_bits_len

**In plain words:** Tells you how long the `bits` storage of a tableau must be. Use it before you make a tableau.
**Inputs:** `n`, the number of qubits (1 to 16384). **Result:** the number of words, 4 times `n` times `words(n)`. **It fails when:** `n` is 0 or more than 16384 (invalid input `n`). **Method:** It checks `n` and then multiplies.

**C#:** `PauliLibrary.TableauBitsLen(...)`

### tableau_signs_len

**In plain words:** Tells you how long the `signs` storage of a tableau must be. There is one sign for each of the `2n` rows.
**Inputs:** `n`, the number of qubits (1 to 16384). **Result:** the number of words, `words(2n)`. **It fails when:** `n` is 0 or more than 16384 (invalid input `n`). **Method:** It checks `n` and then rounds `2n` bits up to words.

**C#:** `PauliLibrary.TableauSignsLen(...)`

### is_symplectic

**In plain words:** Tells you if the bits of a table can come from a real Clifford operation. Use it to check data that you read from a file or from a user.
**Inputs:** `n`, the number of qubits (1 to 16384); `bits`, exactly `tableau_bits_len(n)` words, with no bit set at or above `n`. **Result:** `true` if the rows obey the symplectic rule, else `false`. **It fails when:** `n` is out of range, a bit at or above `n` is set, or `bits` has the wrong length. **Method:** It checks the commutation of each pair of rows with bit operations.

**C#:** `PauliLibrary.IsSymplectic(...)`

### weight

**In plain words:** Tells you how many qubits a Pauli string changes. Use it to measure how large an error is.
**Inputs:** `p`, a Pauli string. **Result:** a count from 0 to the number of qubits; the phase does not matter and a `Y` counts once. **It fails when:** never. **Method:** It counts the qubits where the `x` bit or the `z` bit is set.

**C#:** `PauliLibrary.Weight(...)`

### support

**In plain words:** Gives you the list of qubits that a Pauli string changes. Use it to find where an error sits.
**Inputs:** `p`, a Pauli string. **Result:** the qubit numbers, from low to high, one at a time. **It fails when:** never. **Method:** It scans the combined `x` and `z` bits for set bits.

**C#:** `PauliLibrary.Support(...)`

### product

**In plain words:** Multiplies two Pauli strings and gives the exact phase of the result. Use it when you join two errors or two checks.
**Inputs:** `a` and `b`, Pauli strings with the same number of qubits; `out`, a Pauli string for the result with that same number. **Result:** `out` holds `a` times `b`, with the correct phase. **It fails when:** `b` or `out` has a different number of qubits than `a` (size mismatch). **Method:** It combines the bits with exclusive or and counts the phase turns from the letters.

**C#:** `PauliLibrary.Product(...)`

### commutes

**In plain words:** Tells you if two Pauli strings can swap places without a sign change. Use it to test if two checks can be measured together.
**Inputs:** `a` and `b`, Pauli strings with the same number of qubits. **Result:** `true` if they commute, `false` if they anticommute. **It fails when:** `b` has a different number of qubits than `a` (size mismatch). **Method:** It computes the symplectic inner product and tests whether it is 0.

**C#:** `PauliLibrary.Commutes(...)`

### symplectic_inner_product

**In plain words:** Gives 0 when two Pauli strings commute and 1 when they anticommute. Use it when you want a number, for example to fill a matrix.
**Inputs:** `a` and `b`, Pauli strings with the same number of qubits. **Result:** 0 or 1. **It fails when:** `b` has a different number of qubits than `a` (size mismatch). **Method:** It takes the parity of the bits of `x_a` with `z_b` and of `z_a` with `x_b`.

**C#:** `PauliLibrary.SymplecticInnerProduct(...)`

### parse_pauli

**In plain words:** Reads a Pauli string from text such as `-XZI`. Use it to take input from a file or a person.
**Inputs:** `s`, the text: an optional sign (`+`, `-`, `+i`, `-i` or `i`) and then 1 to 16384 letters from `I`, `X`, `Y`, `Z` (upper case, no spaces); `x` and `z`, storage of `words(n)` words each, where `n` is the letter count. **Result:** a Pauli string in your storage. **It fails when:** the text has a bad byte or no letter (parse error with the position), it has more than 16384 letters (invalid input `n`), or the storage is too short (buffer too small); nothing is written. **Method:** It reads the sign and then sets the `x` and `z` bits for each letter.

**C#:** `PauliLibrary.ParsePauli(...)`

### write_pauli

**In plain words:** Writes a Pauli string as text, such as `+iXYZI`. Use it to show a result or to save it.
**Inputs:** `p`, a Pauli string; `w`, a text writer that takes the output. **Result:** the sign (`+`, `+i`, `-` or `-i`) and one letter for each qubit, sent to `w`. **It fails when:** the writer `w` cannot take the next character. **Method:** It writes the sign from the phase and then one letter for each qubit.

**C#:** `PauliLibrary.WritePauli(...)`

### parse_tableau

**In plain words:** Reads a Clifford operation from text such as `+Z,+X`. Use it to load a saved operation.
**Inputs:** `s`, the text: `2n` rows with commas between them, each a sign and `n` letters (at most 16384); `bits` and `signs`, storage of `tableau_bits_len(n)` and `tableau_signs_len(n)` words. **Result:** a tableau that uses your storage. **It fails when:** the text is bad (parse error with the position), `n` is above 16384 (invalid input), the storage is too short (buffer too small), or the rows are not symplectic. **Method:** It checks the whole text first, then sets the bits and signs, then checks the symplectic rule.

**C#:** `PauliLibrary.ParseTableau(...)`

### write_tableau

**In plain words:** Writes a tableau as text. Use it to save or to show a Clifford operation.
**Inputs:** `t`, a tableau; `w`, a text writer. **Result:** the rows as text, separated by commas, each with a sign and one letter for each qubit. **It fails when:** the writer `w` cannot take the next character. **Method:** It writes each row as a sign and letters.

**C#:** `PauliLibrary.WriteTableau(...)`

### apply_h

**In plain words:** Adds the Hadamard gate to a tableau. The Hadamard gate swaps the roles of `X` and `Z` on one qubit.
**Inputs:** `t`, the tableau; `q`, the qubit number. **Result:** the tableau is updated. **It fails when:** `q` is not less than the number of qubits. **Method:** It swaps the `x` and `z` bits of qubit `q` in each row and flips the sign when both are set.

**C#:** `PauliLibrary.ApplyH(...)`

### apply_s

**In plain words:** Adds the phase gate S to a tableau. It turns `X` into `Y` on one qubit.
**Inputs:** `t`, the tableau; `q`, the qubit number. **Result:** the tableau is updated. **It fails when:** `q` is not less than the number of qubits. **Method:** It adds the `x` bit to the `z` bit of qubit `q` in each row and flips the sign when both are set.

**C#:** `PauliLibrary.ApplyS(...)`

### apply_s_dag

**In plain words:** Adds the gate that undoes S. Use it to take back an S gate.
**Inputs:** `t`, the tableau; `q`, the qubit number. **Result:** the tableau is updated. **It fails when:** `q` is not less than the number of qubits. **Method:** It uses the same bit change as S with the sign rule for the inverse.

**C#:** `PauliLibrary.ApplySDag(...)`

### apply_x

**In plain words:** Adds the Pauli `X` gate, the bit flip, to a tableau.
**Inputs:** `t`, the tableau; `q`, the qubit number. **Result:** the tableau is updated. **It fails when:** `q` is not less than the number of qubits. **Method:** It flips the sign of each row that has `Z` or `Y` on qubit `q`.

**C#:** `PauliLibrary.ApplyX(...)`

### apply_y

**In plain words:** Adds the Pauli `Y` gate to a tableau.
**Inputs:** `t`, the tableau; `q`, the qubit number. **Result:** the tableau is updated. **It fails when:** `q` is not less than the number of qubits. **Method:** It flips the sign of each row that has `X` or `Z` on qubit `q`.

**C#:** `PauliLibrary.ApplyY(...)`

### apply_z

**In plain words:** Adds the Pauli `Z` gate, the phase flip, to a tableau.
**Inputs:** `t`, the tableau; `q`, the qubit number. **Result:** the tableau is updated. **It fails when:** `q` is not less than the number of qubits. **Method:** It flips the sign of each row that has `X` or `Y` on qubit `q`.

**C#:** `PauliLibrary.ApplyZ(...)`

### apply_cx

**In plain words:** Adds the controlled-NOT gate. It flips the target qubit when the control qubit is set.
**Inputs:** `t`, the tableau; `control` and `target`, two different qubit numbers. **Result:** the tableau is updated. **It fails when:** a qubit number is too large, or `control` equals `target`. **Method:** It updates the bits of both qubits in each row and flips the sign by the gate rule.

**C#:** `PauliLibrary.ApplyCx(...)`

### apply_cz

**In plain words:** Adds the controlled-Z gate. It flips the phase when both qubits are set. The order of the two qubits does not matter.
**Inputs:** `t`, the tableau; `a` and `b`, two different qubit numbers. **Result:** the tableau is updated. **It fails when:** a qubit number is too large, or `a` equals `b`. **Method:** It updates the bits of both qubits in each row and flips the sign by the gate rule.

**C#:** `PauliLibrary.ApplyCz(...)`

### apply_swap

**In plain words:** Adds a swap of two qubits. Use it to move the contents of two qubits.
**Inputs:** `t`, the tableau; `a` and `b`, two different qubit numbers. **Result:** the tableau is updated. **It fails when:** a qubit number is too large, or `a` equals `b`. **Method:** It swaps the bits of the two qubits in each row.

**C#:** `PauliLibrary.ApplySwap(...)`

### apply_gate

**In plain words:** Adds one gate of any kind to a tableau. Use it when the gate comes from data.
**Inputs:** `t`, the tableau; `gate`, one value of `Gate` (`H`, `S`, `SDag`, `X`, `Y`, `Z`, `Cx`, `Cz` or `Swap`) with qubit numbers from 0 to `n - 1`. **Result:** the tableau is updated. **It fails when:** a qubit number is too large, or the two qubits of a two-qubit gate are equal (invalid input `gate`). **Method:** It checks the gate and calls the function for that gate.

**C#:** `PauliLibrary.ApplyGate(...)`

### apply_circuit

**In plain words:** Adds a whole list of gates to a tableau. It checks all gates first, so a bad list changes nothing.
**Inputs:** `t`, the tableau; `gates`, a list of `Gate` values with qubit numbers from 0 to `n - 1`. **Result:** the tableau is updated by all gates, in order. **It fails when:** any gate has a qubit number that is too large or two equal qubits (invalid input `gate`); the tableau does not change. **Method:** It checks each gate and then applies them in order.

**C#:** `PauliLibrary.ApplyCircuit(...)`

### conjugate

**In plain words:** Tells you what a Clifford operation does to a Pauli string. Use it to follow an error through a circuit.
**Inputs:** `t`, a tableau; `p`, a Pauli string with the same number of qubits; `out`, a Pauli string for the result with that same number. **Result:** `out` holds the changed string, with its exact phase. **It fails when:** `p` or `out` has a different number of qubits than `t` (size mismatch); `out` does not change. **Method:** It multiplies the rows of the tableau that match the letters of `p`.

**C#:** `PauliLibrary.Conjugate(...)`

### compose

**In plain words:** Joins two Clifford operations into one. The first runs before the second. Use it to merge two circuits into one tableau.
**Inputs:** `first` and `second`, tableaux with the same number of qubits; `out`, a tableau for the result with that same number. **Result:** `out` holds the operation "first, then second". **It fails when:** `second` or `out` has a different number of qubits than `first` (size mismatch); `out` does not change. **Method:** It conjugates each row of `first` by `second`.

**C#:** `PauliLibrary.Compose(...)`

### inverse

**In plain words:** Gives the operation that undoes a Clifford operation. Use it to run a circuit backward.
**Inputs:** `t`, a tableau; `out`, a tableau for the result with the same number of qubits. **Result:** `out` holds the inverse operation. **It fails when:** `out` has a different number of qubits than `t` (size mismatch); `out` does not change. **Method:** It transposes the symplectic bit matrix and fixes the signs.

**C#:** `PauliLibrary.Inverse(...)`

### synthesis_bound

**In plain words:** Tells you how many gates you must make room for before you ask for a circuit. It is an upper limit.
**Inputs:** `n`, the number of qubits (1 to 16384). **Result:** the largest number of gates that `synthesize` can write, `(5 n^2 + 7 n) / 2`. **It fails when:** `n` is 0 or more than 16384 (invalid input `n`). **Method:** It checks `n` and evaluates the formula with whole numbers.

**C#:** `PauliLibrary.SynthesisBound(...)`

### synthesize

**In plain words:** Builds a circuit of gates for a Clifford operation that you have as a tableau. Use it to turn a table into steps that a machine can run.
**Inputs:** `t`, the tableau to build. **Result:** the array of gates; applied in order to the identity they give `t`. **It fails when:** never for a valid tableau. **Method:** It clears the rows one qubit at a time with Hadamard, S, CX and swap gates, and it records each gate.

**C#:** `PauliLibrary.Synthesize(...)`

### random_clifford

**In plain words:** Makes a random Clifford operation, where each possible operation is equally likely. Use it to test a program with random circuits.
**Inputs:** `out`, a tableau of 1 to 16384 qubits that takes the result; `rng`, a function that gives a random 64-bit word each time that you call it. **Result:** `out` holds a random operation. **It fails when:** a row is still not allowed after 1000 draws (invalid input `rng`); then `out` is the identity. A good random source almost never does this. **Method:** It draws each row at random until it has the correct commutation with the rows before it.

**C#:** `PauliLibrary.RandomClifford(...)`

### pauli_to_z_bound

**In plain words:** Tells you the largest number of gates needed to turn a nonidentity Pauli string into one Z letter.

**C#:** `PauliLibrary.PauliToZBound(...)`

### conjugate_inverse

**In plain words:** Tells you how a Pauli string changes when you undo a Clifford operation.

**C#:** `PauliLibrary.ConjugateInverse(...)`

### invert_circuit

**In plain words:** Gives you the circuit that undoes a list of gates.

**C#:** `PauliLibrary.InvertCircuit(...)`

### cancel_inverse_pairs

**In plain words:** Removes adjacent gates that undo each other. It can find more pairs after a removal.

**C#:** `PauliLibrary.CancelInversePairs(...)`

### propagate_pauli

**In plain words:** Follows a Pauli string forward through a circuit.

**C#:** `PauliLibrary.PropagatePauli(...)`

### propagate_pauli_back

**In plain words:** Follows a Pauli string backward through a circuit.

**C#:** `PauliLibrary.PropagatePauliBack(...)`

### pauli_to_z_circuit

**In plain words:** Builds gates that turn a nonidentity Pauli string into one positive Z letter.

**C#:** `PauliLibrary.PauliToZCircuit(...)`

### random_pauli

**In plain words:** Makes a random Pauli string with a real sign. Each string, including the identity, is equally likely.

**C#:** `PauliLibrary.RandomPauli(...)`

### random_pauli_nonidentity

**In plain words:** Makes a random Pauli string with a real sign and at least one letter other than I.

**C#:** `PauliLibrary.RandomPauliNonidentity(...)`

### identity

**In plain words:** Gives the Pauli string with the letter `I` on every qubit.
**Inputs:** `n` for the number of qubits. **Result:** the tableau or Pauli string is changed in place. **It fails when:** an argument is out of range (a `PauliException` with kind `InvalidInput`).

**C#:** `PauliLibrary.Identity(...)`

### letter

**In plain words:** Tells you which letter a Pauli string has on one qubit. The result is `Pauli.LETTER_I`, `LETTER_X`, `LETTER_Y` or `LETTER_Z`.
**Inputs:** the Pauli string or tableau and the qubit numbers. **Result:** the tableau or Pauli string is changed in place. **It fails when:** an argument is out of range (a `PauliException` with kind `InvalidInput`).

**C#:** `PauliLibrary.Letter(...)`

### set_letter

**In plain words:** Gives a copy of a Pauli string with one letter changed.
**Inputs:** the Pauli string or tableau and the qubit numbers. **Result:** the tableau or Pauli string is changed in place. **It fails when:** an argument is out of range (a `PauliException` with kind `InvalidInput`).

**C#:** `PauliLibrary.SetLetter(...)`

### tableau_identity

**In plain words:** Gives the tableau of the operation that does nothing.
**Inputs:** `n` for the number of qubits. **Result:** the tableau or Pauli string is changed in place. **It fails when:** an argument is out of range (a `PauliException` with kind `InvalidInput`).

**C#:** `PauliLibrary.TableauIdentity(...)`

### tableau_row

**In plain words:** Gives one row of a tableau as a Pauli string. Rows 0 to n - 1 are the images of X, rows n to 2n - 1 the images of Z.
**Inputs:** the Pauli string or tableau and the qubit numbers. **Result:** the tableau or Pauli string is changed in place. **It fails when:** an argument is out of range (a `PauliException` with kind `InvalidInput`).

**C#:** `PauliLibrary.TableauRow(...)`

### apply_sqrt_x

**In plain words:** Applies the gate `sqrt x` and gives the new tableau. The old tableau does not change.
**Inputs:** the Pauli string or tableau and the qubit numbers. **Result:** the tableau or Pauli string is changed in place. **It fails when:** an argument is out of range (a `PauliException` with kind `InvalidInput`).

**C#:** `PauliLibrary.ApplySqrtX(...)`

### apply_sqrt_x_dag

**In plain words:** Applies the gate `sqrt x dag` and gives the new tableau. The old tableau does not change.
**Inputs:** the Pauli string or tableau and the qubit numbers. **Result:** the tableau or Pauli string is changed in place. **It fails when:** an argument is out of range (a `PauliException` with kind `InvalidInput`).

**C#:** `PauliLibrary.ApplySqrtXDag(...)`

### apply_sqrt_y

**In plain words:** Applies the gate `sqrt y` and gives the new tableau. The old tableau does not change.
**Inputs:** the Pauli string or tableau and the qubit numbers. **Result:** the tableau or Pauli string is changed in place. **It fails when:** an argument is out of range (a `PauliException` with kind `InvalidInput`).

**C#:** `PauliLibrary.ApplySqrtY(...)`

### apply_sqrt_y_dag

**In plain words:** Applies the gate `sqrt y dag` and gives the new tableau. The old tableau does not change.
**Inputs:** the Pauli string or tableau and the qubit numbers. **Result:** the tableau or Pauli string is changed in place. **It fails when:** an argument is out of range (a `PauliException` with kind `InvalidInput`).

**C#:** `PauliLibrary.ApplySqrtYDag(...)`

### apply_cy

**In plain words:** Applies the gate `cy` and gives the new tableau. The old tableau does not change.
**Inputs:** the Pauli string or tableau and the qubit numbers. **Result:** the tableau or Pauli string is changed in place. **It fails when:** an argument is out of range (a `PauliException` with kind `InvalidInput`).

**C#:** `PauliLibrary.ApplyCy(...)`

### apply_iswap

**In plain words:** Applies the gate `iswap` and gives the new tableau. The old tableau does not change.
**Inputs:** the Pauli string or tableau and the qubit numbers. **Result:** the tableau or Pauli string is changed in place. **It fails when:** an argument is out of range (a `PauliException` with kind `InvalidInput`).

**C#:** `PauliLibrary.ApplyIswap(...)`

### apply_iswap_dag

**In plain words:** Applies the gate `iswap dag` and gives the new tableau. The old tableau does not change.
**Inputs:** the Pauli string or tableau and the qubit numbers. **Result:** the tableau or Pauli string is changed in place. **It fails when:** an argument is out of range (a `PauliException` with kind `InvalidInput`).

**C#:** `PauliLibrary.ApplyIswapDag(...)`

### apply_sqrt_xx

**In plain words:** Applies the gate `sqrt xx` and gives the new tableau. The old tableau does not change.
**Inputs:** the Pauli string or tableau and the qubit numbers. **Result:** the tableau or Pauli string is changed in place. **It fails when:** an argument is out of range (a `PauliException` with kind `InvalidInput`).

**C#:** `PauliLibrary.ApplySqrtXx(...)`

### apply_sqrt_xx_dag

**In plain words:** Applies the gate `sqrt xx dag` and gives the new tableau. The old tableau does not change.
**Inputs:** the Pauli string or tableau and the qubit numbers. **Result:** the tableau or Pauli string is changed in place. **It fails when:** an argument is out of range (a `PauliException` with kind `InvalidInput`).

**C#:** `PauliLibrary.ApplySqrtXxDag(...)`

### apply_sqrt_yy

**In plain words:** Applies the gate `sqrt yy` and gives the new tableau. The old tableau does not change.
**Inputs:** the Pauli string or tableau and the qubit numbers. **Result:** the tableau or Pauli string is changed in place. **It fails when:** an argument is out of range (a `PauliException` with kind `InvalidInput`).

**C#:** `PauliLibrary.ApplySqrtYy(...)`

### apply_sqrt_yy_dag

**In plain words:** Applies the gate `sqrt yy dag` and gives the new tableau. The old tableau does not change.
**Inputs:** the Pauli string or tableau and the qubit numbers. **Result:** the tableau or Pauli string is changed in place. **It fails when:** an argument is out of range (a `PauliException` with kind `InvalidInput`).

**C#:** `PauliLibrary.ApplySqrtYyDag(...)`

### apply_sqrt_zz

**In plain words:** Applies the gate `sqrt zz` and gives the new tableau. The old tableau does not change.
**Inputs:** the Pauli string or tableau and the qubit numbers. **Result:** the tableau or Pauli string is changed in place. **It fails when:** an argument is out of range (a `PauliException` with kind `InvalidInput`).

**C#:** `PauliLibrary.ApplySqrtZz(...)`

### apply_sqrt_zz_dag

**In plain words:** Applies the gate `sqrt zz dag` and gives the new tableau. The old tableau does not change.
**Inputs:** the Pauli string or tableau and the qubit numbers. **Result:** the tableau or Pauli string is changed in place. **It fails when:** an argument is out of range (a `PauliException` with kind `InvalidInput`).

**C#:** `PauliLibrary.ApplySqrtZzDag(...)`

### parse_pauli_sparse

**In plain words:** Reads a Pauli string in the sparse text form.
**Inputs:** the Pauli string or tableau and the qubit numbers. **Result:** the tableau or Pauli string is changed in place. **It fails when:** an argument is out of range (a `PauliException` with kind `InvalidInput`).

**C#:** `PauliLibrary.ParsePauliSparse(...)`

### parse_pauli_reversed

**In plain words:** Reads a Pauli string in the reversed text form.
**Inputs:** the Pauli string or tableau and the qubit numbers. **Result:** the tableau or Pauli string is changed in place. **It fails when:** an argument is out of range (a `PauliException` with kind `InvalidInput`).

**C#:** `PauliLibrary.ParsePauliReversed(...)`

### write_pauli_sparse

**In plain words:** Writes a Pauli string in the sparse text form.
**Inputs:** the Pauli string or tableau and the qubit numbers. **Result:** the tableau or Pauli string is changed in place. **It fails when:** an argument is out of range (a `PauliException` with kind `InvalidInput`).

**C#:** `PauliLibrary.WritePauliSparse(...)`

### write_pauli_reversed

**In plain words:** Writes a Pauli string in the reversed text form.
**Inputs:** the Pauli string or tableau and the qubit numbers. **Result:** the tableau or Pauli string is changed in place. **It fails when:** an argument is out of range (a `PauliException` with kind `InvalidInput`).

**C#:** `PauliLibrary.WritePauliReversed(...)`

## Release notes

- 0.1.2: first release of the C# package.

## Help

Questions and bug reports: https://github.com/ricemath/ricemath-pauli/issues

Source: https://github.com/ricemath/ricemath-pauli/tree/main/csharp

## Stabilizer states and measurement

All functions below work on a state kept as a `Tableau`. They fail with a `PauliException` of kind `InvalidInput`, `SizeMismatch` or `BufferTooSmall` when an input is wrong (for example a qubit number that is too large). The measurement functions use only exact integers, so there is no float version and no tolerance. Example (checked by the test run): the state `|00>` after `H` on qubit 0 and `CX` 0 to 1 is a Bell state. `ZeroState(2)` then `StateApplyCircuit` with those gates, then `Expectation(t, ParsePauli("XX"))` gives `1`, and `MeasureZ(t, 0, false)` gives `Outcome = false, Random = true`.

### state_work_len

**In plain words:** Gives the number of work words that the measurement functions need for `n` qubits.

**C#:** `PauliLibrary.StateWorkLen(...)`

### canonical_rows_len

**In plain words:** Gives the number of row words that `stabilizer_canonical_form` writes for `n` qubits.

**C#:** `PauliLibrary.CanonicalRowsLen(...)`

### zero_state

**In plain words:** Makes the state `|0...0>` of `n` qubits as a tableau.

**C#:** `PauliLibrary.ZeroState(...)`

### state_apply_gate

**In plain words:** Applies one gate to a state.

**C#:** `PauliLibrary.StateApplyGate(...)`

### state_apply_circuit

**In plain words:** Applies a list of gates to a state, in order.

**C#:** `PauliLibrary.StateApplyCircuit(...)`

### measure_z

**In plain words:** Measures one qubit in the Z basis. Result: a `Measurement` with `Outcome` (true is eigenvalue -1) and `Random`. The state changes. `randomBit` is the outcome when it is random.

**C#:** `PauliLibrary.MeasureZ(...)`

### measure_pauli

**In plain words:** Measures a Pauli string. Result as for `measure_z`.

**C#:** `PauliLibrary.MeasurePauli(...)`

### expectation

**In plain words:** Gives the expectation of a Pauli string: -1, 0 or 1. The state does not change.

**C#:** `PauliLibrary.Expectation(...)`

### reset_z

**In plain words:** Measures one qubit in the Z basis and sets it to `|0>`.

**C#:** `PauliLibrary.ResetZ(...)`

### stabilizer_canonical_form

**In plain words:** Gives the unique canonical stabilizer rows and signs of a state.

**C#:** `PauliLibrary.StabilizerCanonicalForm(...)`

### states_equal

**In plain words:** Tells whether two states have the same stabilizer group.

**C#:** `PauliLibrary.StatesEqual(...)`

## Technical notes

The workflow `.github/workflows/nuget.yml` builds the package and tests it on each platform. It runs on a `v*` tag and on a push to `nuget/**`, and uploads the tested `.nupkg` as the artifact `nuget-package`. It publishes nothing: the upload is done by `ricemath/ricemath-publish`. The package is not on nuget.org yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-pauli/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-pauli/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
