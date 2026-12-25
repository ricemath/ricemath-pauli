# ricemath-pauli, for Go

[![Go Reference](https://pkg.go.dev/badge/ricemath.com/pauli.svg)](https://pkg.go.dev/ricemath.com/pauli)

**Languages:** [Rust](https://github.com/ricemath/ricemath-pauli/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-pauli/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-pauli/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-pauli/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-pauli/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-pauli/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-pauli/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-pauli/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-pauli/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-pauli/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-pauli/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-pauli/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-pauli/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-pauli/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-pauli/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-pauli/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-pauli/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-pauli/blob/main/docs/pages/under-construction.md#vb)

`ricemath-pauli` is a library for the building blocks of quantum computers. A quantum computer has parts called qubits. A qubit is the quantum version of a bit. Engineers must often check what a circuit of simple steps does to a qubit. This library gives the exact answer for a large family of such circuits. It uses only whole numbers and bits, so the answers have no rounding errors. Researchers and software teams use it to test quantum error correction and to build simulators.

This page is for the Go package `pauli`. It is a port of the Rust crate in this repository. It is pure Go and uses the standard library only.

Words to know:

- **Qubit:** the quantum version of a bit. The library counts qubits from 0.
- **Pauli string:** one letter for each qubit. The letters are `I` (do nothing), `X`, `Y` and `Z`. Example: `XZI`.
- **Phase:** a sign that goes with a Pauli string. It is `+1`, `+i`, `-1` or `-i`. In text it is `+`, `+i`, `-` or `-i`.
- **Clifford operation:** a step that turns each Pauli string into another Pauli string. Gates such as H, S and CX are Clifford operations.
- **Gate:** one simple step on one or two qubits.
- **Circuit:** a list of gates, in time order.
- **Tableau:** a table that stores a Clifford operation.
- **Word:** a block of 64 bits. You give the library storage made of words. The library never allocates memory for results.

## Install

Run this command in your module:

```sh
go get ricemath.com/pauli@latest
```

- **Go version:** Go 1.24 or newer.
- **Platforms:** any platform that Go supports. The checks build it for linux/arm64, darwin/arm64, windows/amd64, js/wasm and linux/s390x.
- **Dependencies:** none. No cgo and no other module are needed. The package uses the standard library only.
- **More steps:** see [INSTALL.md](INSTALL.md).

Import line:

```go
import pauli "ricemath.com/pauli"
```

The module path has the name of the Rust repository. The package name is `pauli`.

An optional package, `paulicgo` (import path `ricemath.com/pauli/cgo`), calls the Rust code itself through the C library. It needs a C compiler and a build of the Rust library. See the technical notes at the end of this page. Use the pure Go package `pauli` unless you must have results from the Rust code.

## Quick start

Storage is yours. You give slices of `uint64`. Qubit `q` is bit `q%64` of word `q/64`. The shortest program counts the words that 0 bits need.

```go
package main

import (
	"fmt"

	pauli "ricemath.com/pauli"
)

func main() {
	fmt.Printf("words for 0 bits: %d\n", pauli.Words(0))
}
```

```text
words for 0 bits: 0
```

The next program multiplies two Pauli strings and tests if they commute.

```go
package main

import (
	"fmt"
	"os"

	pauli "ricemath.com/pauli"
)

func main() {
	a, err := pauli.ParsePauli("XZ", make([]uint64, 1), make([]uint64, 1))
	if err != nil {
		panic(err)
	}
	b, err := pauli.ParsePauli("ZZ", make([]uint64, 1), make([]uint64, 1))
	if err != nil {
		panic(err)
	}
	out, err := pauli.PauliIdentity(2, make([]uint64, 1), make([]uint64, 1))
	if err != nil {
		panic(err)
	}
	if err := pauli.Product(&a, &b, &out); err != nil {
		panic(err)
	}
	if err := pauli.WritePauli(&out, os.Stdout); err != nil {
		panic(err)
	}
	fmt.Println()
	commute, err := pauli.Commutes(&a, &b)
	if err != nil {
		panic(err)
	}
	fmt.Println("commute:", commute)
}
```

```text
-iYI
commute: false
```

The second program shows an error. A qubit count of 0 is not valid.

```go
package main

import (
	"errors"
	"fmt"

	pauli "ricemath.com/pauli"
)

func main() {
	_, err := pauli.TableauBitsLen(0)
	fmt.Println("error:", err)
	fmt.Println("invalid input:", errors.Is(err, pauli.ErrInvalidInput))
	var detail *pauli.InvalidInputError
	if errors.As(err, &detail) {
		fmt.Println("name:", detail.Name)
		fmt.Println("reason:", detail.Reason)
	}
}
```

```text
error: invalid input n: the number of qubits must be 1 to MAX_QUBITS
invalid input: true
name: n
reason: the number of qubits must be 1 to MAX_QUBITS
```

## Functions

Each name in the table links to its section. All sizes count qubits, gates or 64-bit words. No function uses physical units or floating point.

| Go function | Name in the plain-words list |
|---|---|
| [`Words`](#words) | `words` |
| [`TableauBitsLen`](#tableaubitslen) | `tableau_bits_len` |
| [`TableauSignsLen`](#tableausignslen) | `tableau_signs_len` |
| [`IsSymplectic`](#issymplectic) | `is_symplectic` |
| [`NewPauli`](#newpauli) | `Pauli::new` |
| [`PauliIdentity`](#pauliidentity) | `Pauli::identity` |
| [`Weight`](#weight) | `weight` |
| [`NewSupport`](#newsupport) | `support` |
| [`Product`](#product) | `product` |
| [`Commutes`](#commutes) | `commutes` |
| [`SymplecticInnerProduct`](#symplecticinnerproduct) | `symplectic_inner_product` |
| [`ParsePauli`](#parsepauli) | `parse_pauli` |
| [`WritePauli`](#writepauli) | `write_pauli` |
| [`ParseTableau`](#parsetableau) | `parse_tableau` |
| [`WriteTableau`](#writetableau) | `write_tableau` |
| [`ApplyH`](#applyh) | `apply_h` |
| [`ApplyS`](#applys) | `apply_s` |
| [`ApplySDag`](#applysdag) | `apply_s_dag` |
| [`ApplyX`](#applyx) | `apply_x` |
| [`ApplyY`](#applyy) | `apply_y` |
| [`ApplyZ`](#applyz) | `apply_z` |
| [`ApplyCx`](#applycx) | `apply_cx` |
| [`ApplyCz`](#applycz) | `apply_cz` |
| [`ApplySwap`](#applyswap) | `apply_swap` |
| [`ApplyGate`](#applygate) | `apply_gate` |
| [`ApplyCircuit`](#applycircuit) | `apply_circuit` |
| [`Conjugate`](#conjugate) | `conjugate` |
| [`Compose`](#compose) | `compose` |
| [`Inverse`](#inverse) | `inverse` |
| [`SynthesisBound`](#synthesisbound) | `synthesis_bound` |
| [`Synthesize`](#synthesize) | `synthesize` |
| [`RandomClifford`](#randomclifford) | `random_clifford` |

The table below lists the other exported functions and types. The full API tables are in [docs/go.md](https://github.com/ricemath/ricemath-pauli/blob/HEAD/docs/go.md).

| Go function or type | Result or purpose |
|---|---|
| `Pauli` | Pauli string on caller storage |
| `Tableau` | Clifford generator images and signs |
| `Phase` | Power of i modulo 4 |
| `PhaseFromExponent` | Reduce an exponent modulo 4 |
| `Letter` | One of I, X, Y and Z |
| `Support` | Iterator of qubit indices |
| `Gate` | Gate kind and qubit indices |
| `GateKind` | Kind of Clifford gate |
| `NewTableau` | Check caller storage and symplectic rows |
| `State` | Stabilizer state on a tableau: rows 0 to n-1 destabilizers, rows n to 2n-1 stabilizers |
| `Measurement` | Result of a measurement: `Outcome` (true is eigenvalue -1) and `Random` |
| `StateFromTableau` | Wrap a tableau as a state |
| `ZeroState` | Write the state of all qubits in 0 |
| `StateWorkLen` | Words of work storage for the state functions |
| `CanonicalRowsLen` | Words of row storage for the canonical form |
| `ApplyStateGate` | Apply one gate to a state |
| `ApplyStateCircuit` | Apply a list of gates to a state |
| `MeasureZ` | Measure one qubit in the Z basis |
| `MeasurePauli` | Measure a Hermitian Pauli string |
| `Expectation` | Expectation of a Hermitian Pauli string: -1, 0 or 1 |
| `ResetZ` | Measure a qubit and set it to 0 |
| `StabilizerCanonicalForm` | Unique reduced rows and signs of the stabilizers |
| `StatesEqual` | Test that two states are the same |
| `TableauIdentity` | Write the identity tableau |
| `NewH` | Construct an H gate |
| `NewS` | Construct an S gate |
| `NewSDag` | Construct an inverse S gate |
| `NewX` | Construct an X gate |
| `NewY` | Construct a Y gate |
| `NewZ` | Construct a Z gate |
| `NewCX` | Construct a controlled X gate |
| `NewCZ` | Construct a controlled Z gate |
| `NewSwap` | Construct a SWAP gate |
| `ConjugateInverse` | Compute C^dagger P C |
| `RandomPauli` | Sample a Pauli string from random words |
| `RandomPauliNonidentity` | Sample a Pauli string other than identity |
| `ParsePauliReversed` | Parse text with the highest qubit first |
| `WritePauliReversed` | Write text with the highest qubit first |
| `ParsePauliSparse` | Parse letters with qubit indices |
| `WritePauliSparse` | Write letters with qubit indices |
| `ApplySqrtX` | Apply a square root of X |
| `ApplySqrtXDag` | Apply the inverse square root of X |
| `ApplySqrtY` | Apply a square root of Y |
| `ApplySqrtYDag` | Apply the inverse square root of Y |
| `ApplyCy` | Apply controlled Y |
| `ApplyIswap` | Apply iSWAP |
| `ApplyIswapDag` | Apply inverse iSWAP |
| `ApplySqrtXx` | Apply a square root of XX |
| `ApplySqrtXxDag` | Apply the inverse square root of XX |
| `ApplySqrtYy` | Apply a square root of YY |
| `ApplySqrtYyDag` | Apply the inverse square root of YY |
| `ApplySqrtZz` | Apply a square root of ZZ |
| `ApplySqrtZzDag` | Apply the inverse square root of ZZ |
| `InvertCircuit` | Write the gates in reverse order with each gate inverted |
| `CancelInversePairs` | Remove inverse gate pairs across disjoint gates |
| `PropagatePauli` | Apply a circuit to a Pauli string |
| `PropagatePauliBack` | Apply the inverse circuit to a Pauli string |
| `ToZBound` | Bound the gate count for conversion to Z |
| `ToZCircuit` | Write a circuit that maps a Pauli string to Z |
| `InvalidInputError` | Invalid input name and reason |
| `SizeMismatchError` | Input name, expected size and found size |
| `NotSymplecticError` | Tableau rows are not symplectic |
| `ParseError` | Invalid text byte position and reason |
| `BufferTooSmallError` | Needed and found output sizes |

### `Words`

**In plain words:** Tells you how many 64-bit blocks you need to hold one bit for each of `n` qubits. Use it before you make storage for a Pauli string.

- **Call:**

```go
func Words(n int) int
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| n | `int` | qubits | number of qubits | 0 or more |

- **Result:** `int`, in 64-bit words: `n` divided by 64, rounded up.
- **Errors:** None. This function never fails.
- **Example:**

```go
fmt.Println(pauli.Words(65))
```

```text
2
```

- **Method:** It divides `n` by 64 and rounds up.

### `TableauBitsLen`

**In plain words:** Tells you how long the `bits` storage of a tableau must be. Use it before you make a tableau.

- **Call:**

```go
func TableauBitsLen(n int) (int, error)
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| n | `int` | qubits | number of qubits | 1 to 16384 |

- **Result:** `int`, in 64-bit words: 4 times `n` times `Words(n)`.
- **Errors:** `*InvalidInputError` (name `n`) when `n` is outside 1 to 16384. Give a count in range.
- **Example:**

```go
words, err := pauli.TableauBitsLen(3)
if err != nil {
	panic(err)
}
fmt.Println(words)
```

```text
12
```

- **Method:** It checks `n` and then multiplies.

### `TableauSignsLen`

**In plain words:** Tells you how long the `signs` storage of a tableau must be. There is one sign for each of the `2n` rows.

- **Call:**

```go
func TableauSignsLen(n int) (int, error)
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| n | `int` | qubits | number of qubits | 1 to 16384 |

- **Result:** `int`, in 64-bit words: `Words(2n)`.
- **Errors:** `*InvalidInputError` (name `n`) when `n` is outside 1 to 16384. Give a count in range.
- **Example:**

```go
words, err := pauli.TableauSignsLen(3)
if err != nil {
	panic(err)
}
fmt.Println(words)
```

```text
1
```

- **Method:** It checks `n` and then rounds `2n` bits up to words.

### `IsSymplectic`

**In plain words:** Tells you if the bits of a table can come from a real Clifford operation. Use it to check data that you read from a file or from a user.

- **Call:**

```go
func IsSymplectic(n int, b []uint64) (bool, error)
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| n | `int` | qubits | number of qubits | 1 to 16384 |
| b | `[]uint64` | 64-bit words | tableau bit storage | exactly `TableauBitsLen(n)` words; no bit set at or above `n` |

- **Result:** `bool`: `true` if the rows obey the symplectic rule, else `false`. A valid matrix that is not symplectic gives `false` and a `nil` error.
- **Errors:** `*InvalidInputError` when `n` is out of range or a bit at or above `n` is set. `*SizeMismatchError` when `b` has the wrong length. Correct the arguments.
- **Example:**

```go
bits, signs := make([]uint64, 8), make([]uint64, 1)
t, err := pauli.TableauIdentity(2, bits, signs)
if err != nil {
	panic(err)
}
ok, err := pauli.IsSymplectic(2, t.Bits())
if err != nil {
	panic(err)
}
fmt.Println(ok)
```

```text
true
```

- **Method:** It checks the commutation of each pair of rows with bit operations.

### `NewPauli`

**In plain words:** Makes a Pauli string from bits that you already have. Use it when your data is in bit form.

- **Call:**

```go
func NewPauli[T ~[]uint64](n int, phase Phase, x, z T) (Pauli[T], error)
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| n | `int` | qubits | number of qubits | 1 to 16384 |
| phase | `Phase` | power of i | phase of the string | `PhaseOne`, `PhaseI`, `PhaseMinusOne` or `PhaseMinusI` |
| x, z | `T` (a `[]uint64` type) | 64-bit words | bit storage; qubit 0 is the lowest bit; `Y` sets both bits | exactly `Words(n)` words each; no bit set at or above `n` |

- **Result:** `Pauli[T]`, a string that shares your `x` and `z` slices.
- **Errors:** `*InvalidInputError` when `n` is out of range or a bit at or above `n` is set. `*SizeMismatchError` when a slice has the wrong length. Correct the arguments.
- **Example:**

```go
x, z := []uint64{1}, []uint64{1}
p, err := pauli.NewPauli(1, pauli.PhaseOne, x, z)
if err != nil {
	panic(err)
}
if err := pauli.WritePauli(&p, os.Stdout); err != nil {
	panic(err)
}
fmt.Println()
```

```text
+Y
```

- **Method:** It checks the sizes and the unused bits, then keeps the storage.

### `PauliIdentity`

**In plain words:** Makes the string of all `I` letters with phase `+1`. Use it to get a clean string to write a result into.

- **Call:**

```go
func PauliIdentity[T ~[]uint64](n int, x, z T) (Pauli[T], error)
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| n | `int` | qubits | number of qubits | 1 to 16384 |
| x, z | `T` (a `[]uint64` type) | 64-bit words | writable bit storage | exactly `Words(n)` words each |

- **Result:** `Pauli[T]`: the identity string with phase `+1`. Your storage is cleared.
- **Errors:** `*InvalidInputError` when `n` is out of range. `*SizeMismatchError` when a slice has the wrong length.
- **Example:**

```go
p, err := pauli.PauliIdentity(3, []uint64{7}, []uint64{7})
if err != nil {
	panic(err)
}
if err := pauli.WritePauli(&p, os.Stdout); err != nil {
	panic(err)
}
fmt.Println()
```

```text
+III
```

- **Method:** It checks the sizes and sets all bits to 0.

### `Weight`

**In plain words:** Tells you how many qubits a Pauli string changes. Use it to measure how large an error is.

- **Call:**

```go
func Weight[T ~[]uint64](p *Pauli[T]) int
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| p | `*Pauli[T]` | none | the string to measure | any valid string |

- **Result:** `int`, in qubits: from 0 to the number of qubits. The phase does not matter. A `Y` counts once.
- **Errors:** None. This function never fails.
- **Example:**

```go
p, err := pauli.ParsePauli("-XYIZ", make([]uint64, 1), make([]uint64, 1))
if err != nil {
	panic(err)
}
fmt.Println(pauli.Weight(&p))
```

```text
3
```

- **Method:** It counts the qubits where the `x` bit or the `z` bit is set.

### `NewSupport`

**In plain words:** Gives you the list of qubits that a Pauli string changes. Use it to find where an error sits.

- **Call:**

```go
func NewSupport[T ~[]uint64](p *Pauli[T]) Support[T]
func (s *Support[T]) Next() (q int, ok bool)
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| p | `*Pauli[T]` | none | the string to scan | any valid string |

- **Result:** `Support[T]`. Each call of `Next` gives the next qubit number (low to high) and `true`, or `0` and `false` at the end.
- **Errors:** None. This function never fails.
- **Example:**

```go
p, err := pauli.ParsePauli("XYIZ", make([]uint64, 1), make([]uint64, 1))
if err != nil {
	panic(err)
}
s := pauli.NewSupport(&p)
for q, ok := s.Next(); ok; q, ok = s.Next() {
	fmt.Println(q)
}
```

```text
0
1
3
```

- **Method:** It scans the combined `x` and `z` bits for set bits.

### `Product`

**In plain words:** Multiplies two Pauli strings and gives the exact phase of the result. Use it when you join two errors or two checks.

- **Call:**

```go
func Product[A, B, C ~[]uint64](a *Pauli[A], b *Pauli[B], out *Pauli[C]) error
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| a, b | `*Pauli[A]`, `*Pauli[B]` | none | the two strings | same number of qubits |
| out | `*Pauli[C]` | none | takes the result | same number of qubits |

- **Result:** `out` holds `a` times `b` with the exact phase.
- **Errors:** `*SizeMismatchError` when `b` or `out` has a different number of qubits than `a`. Use strings of the same size.
- **Example:**

```go
a, err := pauli.ParsePauli("XZ", make([]uint64, 1), make([]uint64, 1))
if err != nil {
	panic(err)
}
b, err := pauli.ParsePauli("ZZ", make([]uint64, 1), make([]uint64, 1))
if err != nil {
	panic(err)
}
out, err := pauli.PauliIdentity(2, make([]uint64, 1), make([]uint64, 1))
if err != nil {
	panic(err)
}
if err := pauli.Product(&a, &b, &out); err != nil {
	panic(err)
}
if err := pauli.WritePauli(&out, os.Stdout); err != nil {
	panic(err)
}
fmt.Println()
```

```text
-iYI
```

- **Method:** It combines the bits with exclusive or and counts the phase turns from the letters.

### `Commutes`

**In plain words:** Tells you if two Pauli strings can swap places without a sign change. Use it to test if two checks can be measured together.

- **Call:**

```go
func Commutes[A, B ~[]uint64](a *Pauli[A], b *Pauli[B]) (bool, error)
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| a, b | `*Pauli[A]`, `*Pauli[B]` | none | the two strings | same number of qubits |

- **Result:** `bool`: `true` if the strings commute, `false` if they anticommute.
- **Errors:** `*SizeMismatchError` when the strings have different numbers of qubits. Use strings of the same size.
- **Example:**

```go
a, err := pauli.ParsePauli("XI", make([]uint64, 1), make([]uint64, 1))
if err != nil {
	panic(err)
}
b, err := pauli.ParsePauli("ZI", make([]uint64, 1), make([]uint64, 1))
if err != nil {
	panic(err)
}
ok, err := pauli.Commutes(&a, &b)
if err != nil {
	panic(err)
}
fmt.Println(ok)
```

```text
false
```

- **Method:** It computes the symplectic inner product and tests whether it is 0.

### `SymplecticInnerProduct`

**In plain words:** Gives 0 when two Pauli strings commute and 1 when they anticommute. Use it when you want a number, for example to fill a matrix.

- **Call:**

```go
func SymplecticInnerProduct[A, B ~[]uint64](a *Pauli[A], b *Pauli[B]) (uint8, error)
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| a, b | `*Pauli[A]`, `*Pauli[B]` | none | the two strings | same number of qubits |

- **Result:** `uint8`: 0 or 1.
- **Errors:** `*SizeMismatchError` when the strings have different numbers of qubits. Use strings of the same size.
- **Example:**

```go
a, err := pauli.ParsePauli("XI", make([]uint64, 1), make([]uint64, 1))
if err != nil {
	panic(err)
}
b, err := pauli.ParsePauli("ZI", make([]uint64, 1), make([]uint64, 1))
if err != nil {
	panic(err)
}
s, err := pauli.SymplecticInnerProduct(&a, &b)
if err != nil {
	panic(err)
}
fmt.Println(s)
```

```text
1
```

- **Method:** It takes the parity of the bits of `x_a` with `z_b` and of `z_a` with `x_b`.

### `ParsePauli`

**In plain words:** Reads a Pauli string from text such as `-XZI`. Use it to take input from a file or a person.

- **Call:**

```go
func ParsePauli(s string, x, z []uint64) (Pauli[[]uint64], error)
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| s | `string` | none | sign and letters | optional sign `+`, `-`, `+i`, `-i` or `i`; then 1 to 16384 letters `I`, `X`, `Y`, `Z` (upper case, no spaces) |
| x, z | `[]uint64` | 64-bit words | storage for the result | at least `Words(n)` words each, where `n` is the letter count |

- **Result:** `Pauli[[]uint64]` that uses your `x` and `z` slices.
- **Errors:** `*ParseError` (with `Position`) for a bad byte or no letter. `*InvalidInputError` for more than 16384 letters. `*BufferTooSmallError` when the storage is too short. Nothing is written on error. Correct the text or the storage.
- **Example:**

```go
p, err := pauli.ParsePauli("-XZI", make([]uint64, 1), make([]uint64, 1))
if err != nil {
	panic(err)
}
fmt.Println(p.N(), p.Phase().Exponent(), p.X(), p.Z())
```

```text
3 2 [1] [2]
```

- **Method:** It reads the sign and then sets the `x` and `z` bits for each letter.

### `WritePauli`

**In plain words:** Writes a Pauli string as text, such as `+iXYZI`. Use it to show a result or to save it.

- **Call:**

```go
func WritePauli[T ~[]uint64](p *Pauli[T], w io.Writer) error
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| p | `*Pauli[T]` | none | the string to write | any valid string |
| w | `io.Writer` | none | takes the text | any writer |

- **Result:** The sign (`+`, `+i`, `-` or `-i`) and one letter for each qubit, written to `w`.
- **Errors:** The error of `w`, for example `io.ErrShortWrite`. Test it with `errors.Is`.
- **Example:**

```go
p, err := pauli.ParsePauli("+iXYZI", make([]uint64, 1), make([]uint64, 1))
if err != nil {
	panic(err)
}
var sb strings.Builder
if err := pauli.WritePauli(&p, &sb); err != nil {
	panic(err)
}
fmt.Println(sb.String())
```

```text
+iXYZI
```

- **Method:** It writes the sign from the phase and then one letter for each qubit.

### `ParseTableau`

**In plain words:** Reads a Clifford operation from text such as `+Z,+X`. Use it to load a saved operation.

- **Call:**

```go
func ParseTableau(s string, bits, signs []uint64) (Tableau[[]uint64], error)
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| s | `string` | none | the rows | `2n` rows with commas between them; each is a sign and `n` letters; `n` at most 16384 |
| bits, signs | `[]uint64` | 64-bit words | storage for the result | at least `TableauBitsLen(n)` and `TableauSignsLen(n)` words |

- **Result:** `Tableau[[]uint64]` that uses your slices.
- **Errors:** `*ParseError` (with `Position`) for bad text. `*InvalidInputError` when `n` is above 16384. `*BufferTooSmallError` when the storage is short. `*NotSymplecticError` when the rows are not symplectic. Correct the text or the storage.
- **Example:**

```go
t, err := pauli.ParseTableau("+Z,+X", make([]uint64, 4), make([]uint64, 1))
if err != nil {
	panic(err)
}
fmt.Println(t.N(), t.String())
```

```text
1 +Z,+X
```

- **Method:** It checks the whole text first, then sets the bits and signs, then checks the symplectic rule.

### `WriteTableau`

**In plain words:** Writes a tableau as text. Use it to save or to show a Clifford operation.

- **Call:**

```go
func WriteTableau[T ~[]uint64](t *Tableau[T], w io.Writer) error
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t | `*Tableau[T]` | none | the tableau to write | any valid tableau |
| w | `io.Writer` | none | takes the text | any writer |

- **Result:** The rows as text, separated by commas; each has a sign and one letter for each qubit.
- **Errors:** The error of `w`. Test it with `errors.Is`.
- **Example:**

```go
bits, signs := make([]uint64, 8), make([]uint64, 1)
t, err := pauli.TableauIdentity(2, bits, signs)
if err != nil {
	panic(err)
}
if err := pauli.WriteTableau(&t, os.Stdout); err != nil {
	panic(err)
}
fmt.Println()
```

```text
+XI,+IX,+ZI,+IZ
```

- **Method:** It writes each row as a sign and letters.

### `ApplyH`

**In plain words:** Adds the Hadamard gate to a tableau. The Hadamard gate swaps the roles of `X` and `Z` on one qubit.

- **Call:**

```go
func ApplyH[T ~[]uint64](t *Tableau[T], q int) error
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t | `*Tableau[T]` | none | the tableau to change | any valid tableau |
| q | `int` | qubit number | the qubit | 0 to n-1 |

- **Result:** The tableau is updated.
- **Errors:** `*InvalidInputError` when `q` is not less than the number of qubits. The tableau does not change. Use a smaller `q`.
- **Example:**

```go
bits, signs := make([]uint64, 8), make([]uint64, 1)
t, err := pauli.TableauIdentity(2, bits, signs)
if err != nil {
	panic(err)
}
if err := pauli.ApplyH(&t, 0); err != nil {
	panic(err)
}
fmt.Println(t.String())
```

```text
+ZI,+IX,+XI,+IZ
```

- **Method:** It swaps the `x` and `z` bits of qubit `q` in each row and flips the sign when both are set.

### `ApplyS`

**In plain words:** Adds the phase gate S to a tableau. It turns `X` into `Y` on one qubit.

- **Call:**

```go
func ApplyS[T ~[]uint64](t *Tableau[T], q int) error
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t | `*Tableau[T]` | none | the tableau to change | any valid tableau |
| q | `int` | qubit number | the qubit | 0 to n-1 |

- **Result:** The tableau is updated.
- **Errors:** `*InvalidInputError` when `q` is not less than the number of qubits. The tableau does not change. Use a smaller `q`.
- **Example:**

```go
bits, signs := make([]uint64, 8), make([]uint64, 1)
t, err := pauli.TableauIdentity(2, bits, signs)
if err != nil {
	panic(err)
}
if err := pauli.ApplyS(&t, 0); err != nil {
	panic(err)
}
fmt.Println(t.String())
```

```text
+YI,+IX,+ZI,+IZ
```

- **Method:** It adds the `x` bit to the `z` bit of qubit `q` in each row and flips the sign when both are set.

### `ApplySDag`

**In plain words:** Adds the gate that undoes S. Use it to take back an S gate.

- **Call:**

```go
func ApplySDag[T ~[]uint64](t *Tableau[T], q int) error
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t | `*Tableau[T]` | none | the tableau to change | any valid tableau |
| q | `int` | qubit number | the qubit | 0 to n-1 |

- **Result:** The tableau is updated.
- **Errors:** `*InvalidInputError` when `q` is not less than the number of qubits. The tableau does not change. Use a smaller `q`.
- **Example:**

```go
bits, signs := make([]uint64, 8), make([]uint64, 1)
t, err := pauli.TableauIdentity(2, bits, signs)
if err != nil {
	panic(err)
}
if err := pauli.ApplySDag(&t, 0); err != nil {
	panic(err)
}
fmt.Println(t.String())
```

```text
-YI,+IX,+ZI,+IZ
```

- **Method:** It uses the same bit change as S with the sign rule for the inverse.

### `ApplyX`

**In plain words:** Adds the Pauli `X` gate, the bit flip, to a tableau.

- **Call:**

```go
func ApplyX[T ~[]uint64](t *Tableau[T], q int) error
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t | `*Tableau[T]` | none | the tableau to change | any valid tableau |
| q | `int` | qubit number | the qubit | 0 to n-1 |

- **Result:** The tableau is updated.
- **Errors:** `*InvalidInputError` when `q` is not less than the number of qubits. The tableau does not change. Use a smaller `q`.
- **Example:**

```go
bits, signs := make([]uint64, 8), make([]uint64, 1)
t, err := pauli.TableauIdentity(2, bits, signs)
if err != nil {
	panic(err)
}
if err := pauli.ApplyX(&t, 0); err != nil {
	panic(err)
}
fmt.Println(t.String())
```

```text
+XI,+IX,-ZI,+IZ
```

- **Method:** It flips the sign of each row that has `Z` or `Y` on qubit `q`.

### `ApplyY`

**In plain words:** Adds the Pauli `Y` gate to a tableau.

- **Call:**

```go
func ApplyY[T ~[]uint64](t *Tableau[T], q int) error
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t | `*Tableau[T]` | none | the tableau to change | any valid tableau |
| q | `int` | qubit number | the qubit | 0 to n-1 |

- **Result:** The tableau is updated.
- **Errors:** `*InvalidInputError` when `q` is not less than the number of qubits. The tableau does not change. Use a smaller `q`.
- **Example:**

```go
bits, signs := make([]uint64, 8), make([]uint64, 1)
t, err := pauli.TableauIdentity(2, bits, signs)
if err != nil {
	panic(err)
}
if err := pauli.ApplyY(&t, 0); err != nil {
	panic(err)
}
fmt.Println(t.String())
```

```text
-XI,+IX,-ZI,+IZ
```

- **Method:** It flips the sign of each row that has `X` or `Z` on qubit `q`.

### `ApplyZ`

**In plain words:** Adds the Pauli `Z` gate, the phase flip, to a tableau.

- **Call:**

```go
func ApplyZ[T ~[]uint64](t *Tableau[T], q int) error
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t | `*Tableau[T]` | none | the tableau to change | any valid tableau |
| q | `int` | qubit number | the qubit | 0 to n-1 |

- **Result:** The tableau is updated.
- **Errors:** `*InvalidInputError` when `q` is not less than the number of qubits. The tableau does not change. Use a smaller `q`.
- **Example:**

```go
bits, signs := make([]uint64, 8), make([]uint64, 1)
t, err := pauli.TableauIdentity(2, bits, signs)
if err != nil {
	panic(err)
}
if err := pauli.ApplyZ(&t, 0); err != nil {
	panic(err)
}
fmt.Println(t.String())
```

```text
-XI,+IX,+ZI,+IZ
```

- **Method:** It flips the sign of each row that has `X` or `Y` on qubit `q`.

### `ApplyCx`

**In plain words:** Adds the controlled-NOT gate. It flips the target qubit when the control qubit is set.

- **Call:**

```go
func ApplyCx[T ~[]uint64](t *Tableau[T], control, target int) error
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t | `*Tableau[T]` | none | the tableau to change | any valid tableau |
| control, target | `int` | qubit numbers | the two qubits | 0 to n-1; the two numbers must differ |

- **Result:** The tableau is updated.
- **Errors:** `*InvalidInputError` when a qubit number is too large or the two numbers are equal. The tableau does not change. Use two different qubits in range.
- **Example:**

```go
bits, signs := make([]uint64, 8), make([]uint64, 1)
t, err := pauli.TableauIdentity(2, bits, signs)
if err != nil {
	panic(err)
}
if err := pauli.ApplyCx(&t, 0, 1); err != nil {
	panic(err)
}
fmt.Println(t.String())
```

```text
+XX,+IX,+ZI,+ZZ
```

- **Method:** It updates the bits of both qubits in each row and flips the sign by the gate rule.

### `ApplyCz`

**In plain words:** Adds the controlled-Z gate. It flips the phase when both qubits are set. The order of the two qubits does not matter.

- **Call:**

```go
func ApplyCz[T ~[]uint64](t *Tableau[T], a, b int) error
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t | `*Tableau[T]` | none | the tableau to change | any valid tableau |
| a, b | `int` | qubit numbers | the two qubits | 0 to n-1; the two numbers must differ |

- **Result:** The tableau is updated.
- **Errors:** `*InvalidInputError` when a qubit number is too large or the two numbers are equal. The tableau does not change. Use two different qubits in range.
- **Example:**

```go
bits, signs := make([]uint64, 8), make([]uint64, 1)
t, err := pauli.TableauIdentity(2, bits, signs)
if err != nil {
	panic(err)
}
if err := pauli.ApplyCz(&t, 0, 1); err != nil {
	panic(err)
}
fmt.Println(t.String())
```

```text
+XZ,+ZX,+ZI,+IZ
```

- **Method:** It updates the bits of both qubits in each row and flips the sign by the gate rule.

### `ApplySwap`

**In plain words:** Adds a swap of two qubits. Use it to move the contents of two qubits.

- **Call:**

```go
func ApplySwap[T ~[]uint64](t *Tableau[T], a, b int) error
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t | `*Tableau[T]` | none | the tableau to change | any valid tableau |
| a, b | `int` | qubit numbers | the two qubits | 0 to n-1; the two numbers must differ |

- **Result:** The tableau is updated.
- **Errors:** `*InvalidInputError` when a qubit number is too large or the two numbers are equal. The tableau does not change. Use two different qubits in range.
- **Example:**

```go
bits, signs := make([]uint64, 8), make([]uint64, 1)
t, err := pauli.TableauIdentity(2, bits, signs)
if err != nil {
	panic(err)
}
if err := pauli.ApplySwap(&t, 0, 1); err != nil {
	panic(err)
}
fmt.Println(t.String())
```

```text
+IX,+XI,+IZ,+ZI
```

- **Method:** It swaps the bits of the two qubits in each row.

### `ApplyGate`

**In plain words:** Adds one gate of any kind to a tableau. Use it when the gate comes from data.

- **Call:**

```go
func ApplyGate[T ~[]uint64](t *Tableau[T], gate Gate) error
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t | `*Tableau[T]` | none | the tableau to change | any valid tableau |
| gate | `Gate` | none | kind and qubits (`Kind`, `A`, `B`) | kinds `GateH`, `GateS`, `GateSDag`, `GateX`, `GateY`, `GateZ`, `GateCX`, `GateCZ`, `GateSwap`; qubits 0 to n-1 |

- **Result:** The tableau is updated.
- **Errors:** `*InvalidInputError` (name `gate`) when a qubit number is too large or the two qubits of a two-qubit gate are equal. The tableau does not change.
- **Example:**

```go
bits, signs := make([]uint64, 8), make([]uint64, 1)
t, err := pauli.TableauIdentity(2, bits, signs)
if err != nil {
	panic(err)
}
if err := pauli.ApplyGate(&t, pauli.NewCX(0, 1)); err != nil {
	panic(err)
}
fmt.Println(t.String())
```

```text
+XX,+IX,+ZI,+ZZ
```

- **Method:** It checks the gate and calls the function for that gate.

### `ApplyCircuit`

**In plain words:** Adds a whole list of gates to a tableau. It checks all gates first, so a bad list changes nothing.

- **Call:**

```go
func ApplyCircuit[T ~[]uint64](t *Tableau[T], gates []Gate) error
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t | `*Tableau[T]` | none | the tableau to change | any valid tableau |
| gates | `[]Gate` | none | gates in time order | qubits 0 to n-1 |

- **Result:** The tableau is updated by all gates, in order.
- **Errors:** `*InvalidInputError` (name `gate`) when a qubit number is too large or the two qubits of a two-qubit gate are equal. The tableau does not change.
- **Example:**

```go
bits, signs := make([]uint64, 8), make([]uint64, 1)
t, err := pauli.TableauIdentity(2, bits, signs)
if err != nil {
	panic(err)
}
gates := []pauli.Gate{pauli.NewH(0), pauli.NewCX(0, 1)}
if err := pauli.ApplyCircuit(&t, gates); err != nil {
	panic(err)
}
fmt.Println(t.String())
```

```text
+ZI,+IX,+XX,+ZZ
```

- **Method:** It checks each gate and then applies them in order.

### `Conjugate`

**In plain words:** Tells you what a Clifford operation does to a Pauli string. Use it to follow an error through a circuit.

- **Call:**

```go
func Conjugate[A, B, S ~[]uint64](t *Tableau[A], p *Pauli[B], out *Pauli[S]) error
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t | `*Tableau[A]` | none | the Clifford operation | any valid tableau |
| p | `*Pauli[B]` | none | the string to change | same number of qubits as `t` |
| out | `*Pauli[S]` | none | takes the result | same number of qubits as `t` |

- **Result:** `out` holds the changed string with its exact phase.
- **Errors:** `*SizeMismatchError` when `p` or `out` has a different number of qubits than `t`. `out` does not change. Use the same size.
- **Example:**

```go
bits, signs := make([]uint64, 8), make([]uint64, 1)
t, err := pauli.TableauIdentity(2, bits, signs)
if err != nil {
	panic(err)
}
if err := pauli.ApplyCircuit(&t, []pauli.Gate{pauli.NewH(0), pauli.NewCX(0, 1)}); err != nil {
	panic(err)
}
p, err := pauli.ParsePauli("XI", make([]uint64, 1), make([]uint64, 1))
if err != nil {
	panic(err)
}
out, err := pauli.PauliIdentity(2, make([]uint64, 1), make([]uint64, 1))
if err != nil {
	panic(err)
}
if err := pauli.Conjugate(&t, &p, &out); err != nil {
	panic(err)
}
if err := pauli.WritePauli(&out, os.Stdout); err != nil {
	panic(err)
}
fmt.Println()
```

```text
+ZI
```

- **Method:** It multiplies the rows of the tableau that match the letters of `p`.

### `Compose`

**In plain words:** Joins two Clifford operations into one. The first runs before the second. Use it to merge two circuits into one tableau.

- **Call:**

```go
func Compose[A, B, S ~[]uint64](first *Tableau[A], second *Tableau[B], out *Tableau[S]) error
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| first, second | `*Tableau[A]`, `*Tableau[B]` | none | the two operations; `first` runs first | same number of qubits |
| out | `*Tableau[S]` | none | takes the result | same number of qubits |

- **Result:** `out` holds the operation "first, then second".
- **Errors:** `*SizeMismatchError` when `second` or `out` has a different number of qubits than `first`. `out` does not change.
- **Example:**

```go
first, err := pauli.TableauIdentity(1, make([]uint64, 4), make([]uint64, 1))
if err != nil {
	panic(err)
}
second, err := pauli.TableauIdentity(1, make([]uint64, 4), make([]uint64, 1))
if err != nil {
	panic(err)
}
out, err := pauli.TableauIdentity(1, make([]uint64, 4), make([]uint64, 1))
if err != nil {
	panic(err)
}
if err := pauli.ApplyS(&first, 0); err != nil {
	panic(err)
}
if err := pauli.ApplyH(&second, 0); err != nil {
	panic(err)
}
if err := pauli.Compose(&first, &second, &out); err != nil {
	panic(err)
}
fmt.Println(out.String())
```

```text
-Y,+X
```

- **Method:** It conjugates each row of `first` by `second`.

### `Inverse`

**In plain words:** Gives the operation that undoes a Clifford operation. Use it to run a circuit backward.

- **Call:**

```go
func Inverse[A, S ~[]uint64](t *Tableau[A], out *Tableau[S]) error
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t | `*Tableau[A]` | none | the operation to undo | any valid tableau |
| out | `*Tableau[S]` | none | takes the result | same number of qubits as `t` |

- **Result:** `out` holds the inverse operation.
- **Errors:** `*SizeMismatchError` when `out` has a different number of qubits than `t`. `out` does not change.
- **Example:**

```go
t, err := pauli.TableauIdentity(1, make([]uint64, 4), make([]uint64, 1))
if err != nil {
	panic(err)
}
out, err := pauli.TableauIdentity(1, make([]uint64, 4), make([]uint64, 1))
if err != nil {
	panic(err)
}
if err := pauli.ApplyS(&t, 0); err != nil {
	panic(err)
}
if err := pauli.Inverse(&t, &out); err != nil {
	panic(err)
}
fmt.Println(out.String())
```

```text
-Y,+Z
```

- **Method:** It transposes the symplectic bit matrix and fixes the signs.

### `SynthesisBound`

**In plain words:** Tells you how many gates you must make room for before you ask for a circuit. It is an upper limit.

- **Call:**

```go
func SynthesisBound(n int) (int, error)
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| n | `int` | qubits | number of qubits | 1 to 16384 |

- **Result:** `int`, in gates: `(5 n^2 + 7 n) / 2`, the most gates that `Synthesize` writes.
- **Errors:** `*InvalidInputError` (name `n`) when `n` is outside 1 to 16384. Give a count in range.
- **Example:**

```go
bound, err := pauli.SynthesisBound(3)
if err != nil {
	panic(err)
}
fmt.Println(bound)
```

```text
33
```

- **Method:** It checks `n` and evaluates the formula with whole numbers.

### `Synthesize`

**In plain words:** Builds a circuit of gates for a Clifford operation that you have as a tableau. Use it to turn a table into steps that a machine can run.

- **Call:**

```go
func Synthesize[A, S ~[]uint64](t *Tableau[A], work *Tableau[S], gates []Gate) (int, error)
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t | `*Tableau[A]` | none | the tableau to build | any valid tableau |
| work | `*Tableau[S]` | none | scratch tableau | same number of qubits as `t`; must not overlap `t` |
| gates | `[]Gate` | none | output list | at least `SynthesisBound(n)` entries |

- **Result:** `int`, in gates: the number `m` written to `gates[:m]`. Applied in order to the identity, they give `t`. `work` ends as the identity. Kind numbers: 0 `GateH`, 1 `GateS`, 2 `GateSDag`, 3 `GateX`, 4 `GateY`, 5 `GateZ`, 6 `GateCX`, 7 `GateCZ`, 8 `GateSwap`.
- **Errors:** `*SizeMismatchError` (name `work`) when `work` has a different number of qubits. `*BufferTooSmallError` when `gates` is too short. Nothing is written on error.
- **Example:**

```go
bits, signs := make([]uint64, 8), make([]uint64, 1)
t, err := pauli.TableauIdentity(2, bits, signs)
if err != nil {
	panic(err)
}
if err := pauli.ApplyCircuit(&t, []pauli.Gate{pauli.NewH(0), pauli.NewCX(0, 1)}); err != nil {
	panic(err)
}
work, err := pauli.TableauIdentity(2, make([]uint64, 8), make([]uint64, 1))
if err != nil {
	panic(err)
}
bound, err := pauli.SynthesisBound(2)
if err != nil {
	panic(err)
}
gates := make([]pauli.Gate, bound)
m, err := pauli.Synthesize(&t, &work, gates)
if err != nil {
	panic(err)
}
for _, g := range gates[:m] {
	fmt.Printf("kind %d, qubits %d %d\n", g.Kind, g.A, g.B)
}
```

```text
kind 0, qubits 1 0
kind 6, qubits 1 0
kind 0, qubits 1 0
kind 0, qubits 0 0
```

- **Method:** It clears the rows one qubit at a time with Hadamard, S, CX and swap gates, and it records each gate.

### `RandomClifford`

**In plain words:** Makes a random Clifford operation, where each possible operation is equally likely. Use it to test a program with random circuits.

- **Call:**

```go
func RandomClifford[T ~[]uint64](out *Tableau[T], rng func() uint64) error
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| out | `*Tableau[T]` | none | takes the result | 1 to 16384 qubits |
| rng | `func() uint64` | 64-bit words | random source | independent uniform words |

- **Result:** `out` holds a random Clifford operation; each is equally likely.
- **Errors:** `*InvalidInputError` (name `rng`) when a row is still not allowed after 1000 draws. Then `out` is the identity. Give a good random source.
- **Example:**

```go
bits, signs := make([]uint64, 8), make([]uint64, 1)
t, err := pauli.TableauIdentity(2, bits, signs)
if err != nil {
	panic(err)
}
rng := rand.New(rand.NewPCG(1, 2))
if err := pauli.RandomClifford(&t, rng.Uint64); err != nil {
	panic(err)
}
fmt.Println(t.String())
```

```text
-IZ,-ZZ,-XY,+YZ
```

- **Method:** It draws each row at random until it has the correct commutation with the rows before it.

More functions of the Go package have no section above:

| Call | Meaning |
|---|---|
| `ApplySqrtX`, `ApplySqrtXDag`, `ApplySqrtY`, `ApplySqrtYDag` | square-root gates on one qubit, same call as `ApplyH` |
| `ApplyCy`, `ApplyIswap`, `ApplyIswapDag`, `ApplySqrtXx`, `ApplySqrtXxDag`, `ApplySqrtYy`, `ApplySqrtYyDag`, `ApplySqrtZz`, `ApplySqrtZzDag` | two-qubit gates, same call as `ApplyCx` |
| `ConjugateInverse(t, p, out, work)` | conjugates `p` by the inverse of `t` |
| `RandomPauli`, `RandomPauliNonidentity` | random Pauli string from a source of random words |
| `ParsePauliReversed`, `ParsePauliSparse`, `WritePauliReversed`, `WritePauliSparse` | other text forms of a Pauli string |
| `InvertCircuit`, `CancelInversePairs`, `PropagatePauli`, `PropagatePauliBack` | work on gate lists |
| `ToZBound`, `ToZCircuit` | gates that turn a Pauli string into `+Z` |

### Stabilizer states and measurement

**In plain words:** A state is a tableau read as the state that the stabilizer rows (rows n to 2n-1) fix. `ZeroState` writes the state of all qubits in 0. `ApplyStateGate` and `ApplyStateCircuit` run gates on it. `MeasureZ`, `MeasurePauli` and `ResetZ` measure it and change it. `Expectation` and `StatesEqual` do not change it. `StabilizerCanonicalForm` writes a unique form of the stabilizers.

- **Call:** call the plain functions first: `ZeroState(n, bits, signs)`, then `MeasureZ(&state, qubit, randomBit, work)`.
- **Inputs:** `n` and `qubit` count qubits. `randomBit` is the outcome used when the result is random (true is eigenvalue -1). `work` has `StateWorkLen(n)` words. The Pauli string has phase +1 or -1. Rows of the canonical form have `CanonicalRowsLen(n)` words and its signs have `Words(n)` words. No unit.
- **Result:** `Measurement{Outcome, Random}`; `Expectation` returns -1, 0 or 1; `StatesEqual` returns a bool.
- **Errors:** `*InvalidInputError` (names `n`, `qubit`, `pauli` for a phase of i or -i, `gate`), `*SizeMismatchError` (names `bits`, `signs`, `rows`, `pauli`, `b`) and `*BufferTooSmallError` (names `work`). Nothing is written when an error returns.
- **Example:** measure a Bell state. The first outcome is random and copies the bit. The second outcome is then fixed.

```go
bits, signs, work := make([]uint64, 8), make([]uint64, 1), make([]uint64, 4)
state, err := pauli.ZeroState(2, bits, signs)
if err != nil {
	panic(err)
}
if err := pauli.ApplyStateCircuit(&state, []pauli.Gate{pauli.NewH(0), pauli.NewCX(0, 1)}); err != nil {
	panic(err)
}
first, _ := pauli.MeasureZ(&state, 0, true, work)
second, _ := pauli.MeasureZ(&state, 1, false, work)
fmt.Println(first, second)
```

```text
{true true} {true false}
```

- **Method:** Translated from the Rust module `ricemath_pauli::state`. See `docs/expansion/stabilizer-states-and-measurement.md`.

## Errors

Each error has a category (a value that you test with `errors.Is`) and a type (that you read with `errors.As`).

| Category | Type and fields | Text |
|---|---|---|
| `ErrInvalidInput` | `*InvalidInputError`: `Name`, `Reason` | `invalid input {name}: {reason}` |
| `ErrSizeMismatch` | `*SizeMismatchError`: `Name`, `Expected`, `Found` | `size of {name} is {found}, expected {expected}` |
| `ErrNotSymplectic` | `*NotSymplecticError` | `the tableau is not symplectic` |
| `ErrParse` | `*ParseError`: `Position`, `Reason` | `parse error at byte {position}: {reason}` |
| `ErrBufferTooSmall` | `*BufferTooSmallError`: `Needed`, `Found` | `output slice has length {found}, needs {needed}` |

- Test a category: `errors.Is(err, pauli.ErrParse)`. It works for a wrapped error too.
- Read the fields: `var detail *pauli.ParseError`, then `errors.As(err, &detail)`.
- `Position` is a byte offset in the text.
- A writer function can also give the error of its `io.Writer`, for example `io.ErrShortWrite`.
- When a function gives an error, it does not change its output storage. `RandomClifford` is the one exception: it resets its output to the identity.

## Number types

- No function uses floating point. All results are exact whole numbers and bits.
- Sizes and qubit numbers are `int`. The qubit limit is 16384, so all sizes fit in a signed 32-bit integer.
- Storage is a slice of `uint64`. Generic parameters accept any slice type whose underlying type is `[]uint64`.
- A phase is `Phase`, a power of i modulo 4. `Phase.Exponent()` gives a `uint8` from 0 to 3.
- `SymplecticInnerProduct` gives a `uint8` (0 or 1). `Weight` and the size functions give `int`.

## Accuracy

The library uses only whole numbers and bits, so there is no rounding. The largest error is 0. The Go tests compare the results with the same checked table rows as the Rust tests. They compare the exact text of each result, with no tolerance. The table rows come from independent checks that do not call this library.

## Release notes

Newest first. This list shows only what a Go user can see. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-pauli/blob/main/CHANGELOG.md).

- **Tags:** each Go release is the git tag `go/vX.Y.Z`, for example `go/v0.1.1`. The version is the version of the Rust crate. Version 0 makes no stability promise. See [go/CHANGELOG.md](CHANGELOG.md).
- **Unreleased:** the guides list the five error kinds of the library and say which functions each language has.
- **Rust 0.1.1 and 0.1.0 (2026-12-08):** the Go package follows the functions of these releases. `pauli.Version` is `"0.1.1"`.

## Help

Questions and faults: [the issues page](https://github.com/ricemath/ricemath-pauli/issues).

Documentation: [pkg.go.dev/ricemath.com/pauli](https://pkg.go.dev/ricemath.com/pauli) and [docs/go.md](https://github.com/ricemath/ricemath-pauli/blob/HEAD/docs/go.md). Licence files: [LICENSE-MIT](LICENSE-MIT) and [LICENSE-APACHE](LICENSE-APACHE). Other files: [INSTALL.md](INSTALL.md), [CONTRIBUTING.md](CONTRIBUTING.md).

## Technical notes

These notes are for people who work on the repository.

- The package ports the Rust crate. The test `TestEveryRustFunctionHasAGoFunction` maps all 56 Rust free functions to Go functions. The full table of Rust names and Go names is in [docs/go.md](https://github.com/ricemath/ricemath-pauli/blob/main/docs/go.md).
- Names are case-sensitive: `ApplyCx` is the operation and `NewCX` makes a gate.
- Pauli and tableau sizes are 1 to 16384 qubits. A tableau has `4*n*Words(n)` bit words and `Words(2*n)` sign words. Rows are the images of the X generators, then the Z generators.
- `Compose(first, second, out)` is second times first. `Conjugate` computes C P C^dagger. `ConjugateInverse` computes C^dagger P C.
- Tests replay the shared fixture files of the repository and compare exact text. `go/readme_test.go` runs each example of this page and compares the output.
- The gate runs `go build`, `go vet`, `staticcheck`, `golangci-lint` (when installed) and `go test -race`, with `GOTOOLCHAIN=local`, `GOPROXY=off` and `GOWORK=off`. It checks that the module has no `require` line and no `go.sum`.
- The `paulicgo` package has 22 functions: `Words`, `TableauBitsLen`, `TableauSignsLen`, `IsSymplectic`, `ApplyH`, `ApplyS`, `ApplySDag`, `ApplyX`, `ApplyY`, `ApplyZ`, `ApplyCx`, `ApplyCz`, `ApplySwap`, `ApplyGate`, `ApplyCircuit`, `Conjugate`, `Compose`, `Inverse`, `Product`, `Commutes`, `SymplecticInnerProduct` and `Weight`. It uses the types and errors of `pauli`. Build the static library first with `cargo build --release -p ricemath-pauli-capi`, then build with cgo enabled. With `CGO_ENABLED=0` only the package comment is built.
- One run of the cgo benchmarks (one iteration each) gave 1884 ns for `ApplyGate` in Go, 34150 ns with cgo, 1250 ns for `Words` in Go and 13593 ns with cgo. Each cgo call copies its slices, so the pure Go package is faster for small calls.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-pauli/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-pauli/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
