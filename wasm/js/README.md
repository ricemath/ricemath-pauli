# @ricemath/pauli, for JavaScript and TypeScript

**Languages:** [Rust](https://github.com/ricemath/ricemath-pauli/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-pauli/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-pauli/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-pauli/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-pauli/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-pauli/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-pauli/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-pauli/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-pauli/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-pauli/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-pauli/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-pauli/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-pauli/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-pauli/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-pauli/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-pauli/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-pauli/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-pauli/blob/main/docs/pages/under-construction.md#vb)

This package gives you exact Pauli strings and Clifford operations for quantum computers. It is the library `ricemath-pauli`, compiled to WebAssembly (a small program format that runs in Node and in browsers), with a JavaScript wrapper and TypeScript types.

A quantum computer has parts called qubits. A qubit is the quantum version of a bit. Engineers must often check what a circuit of simple steps does to a qubit. This library gives the exact answer for a large family of such circuits. It uses only whole numbers and bits, so the answers have no rounding errors. Researchers and software teams use it to test quantum error correction and to build simulators.

Example: you write a circuit of 3 qubits with 10 steps. You ask what the circuit does to the string `XZI`. The library gives the new string, for example `-YZZ`, at once.

## Install

```sh
npm install @ricemath/pauli
```

- Release: `@ricemath/pauli` 0.1.2 on npm.
- Node: use version 22 or later.
- Browsers: any browser that runs WebAssembly and ES modules.
- Platforms: all. The package has no native code and no dependencies.
- The package is an ES module only. Use `import`, not `require`.
- The package has TypeScript types in `pauli.d.ts`. You need no other install.

Import line:

```js
import { load, PauliError } from '@ricemath/pauli';
```

## Quick start

### Node

This program gets a result. With no argument, `load()` reads the file `pauli.wasm` that is packaged next to `pauli.js`. Each `// ` line after a `console.log` line shows what it prints.

```js
import { load } from '@ricemath/pauli';

// With no argument, load() reads the pauli.wasm file packaged next to pauli.js.
const m = await load();
const a = m.f64.parsePauli('XYZ', 1);
const b = m.f64.parsePauli('ZZZ', 1);
console.log(m.version);
// 0.1.2
console.log(m.f64.commutes(a, b));
// true
console.log(m.f64.writePauli(m.f64.product(a, b)));
// +YXI
```

### Browser

With no argument, `load()` fetches `pauli.wasm` from the URL next to `pauli.js`. Keep the two files in the same folder. A bundler can move the `.wasm` file. Then get the bytes yourself and pass them to `load()`. You can also pass a compiled `WebAssembly.Module`.

```js
import { load } from '@ricemath/pauli';

const bytes = await (await fetch('/assets/pauli.wasm')).arrayBuffer();
const m = await load(bytes);
```

### An error

This program shows an error. The call is wrong on purpose: a tableau needs at least 1 qubit.

```js
import { load, PauliError } from '@ricemath/pauli';

const m = await load();
try {
  m.f64.tableauBitsLen(0);
} catch (e) {
  if (!(e instanceof PauliError)) throw e;
  console.log(e.status, e.code, e.input);
}
```

Printed result:

```text
257 invalid_input n
```

## Words to know

- **Pauli string:** one letter for each qubit. The letters are `I` (do nothing), `X`, `Y` and `Z`. Example: `XZI`.
- **Phase:** a sign that goes with a Pauli string. It is `+1`, `+i`, `-1` or `-i`. In text it is `+`, `+i`, `-` or `-i`.
- **Clifford operation:** a quantum step that turns each Pauli string into another Pauli string. Gates such as H, S and CX are Clifford operations.
- **Gate:** one simple step on one or two qubits.
- **Circuit:** a list of gates, in time order.
- **Tableau:** a table that stores a Clifford operation. It holds the result of the operation for each single-qubit `X` and `Z`.
- **Weight:** the number of qubits where a Pauli string is not `I`.
- **Support:** the list of qubits where a Pauli string is not `I`.
- **Commute:** two Pauli strings commute when the order of their product does not matter. Otherwise they anticommute.
- **Symplectic:** a rule for the bits of a tableau. A tableau from a real Clifford operation obeys it.
- **Word:** a block of 64 bits. In this package a word is a `bigint`.

In every function, a qubit count `n` is from 1 to 16384 unless a line says more. Qubits count from 0.

## Functions

All functions are in the object `m.f64` that `load()` returns. The examples below start with these two lines, which are not repeated:

```js
const m = await load();
const f = m.f64;
```

Each function returns a new value. No function changes its inputs. A function that gives an error throws a `PauliError` (see [Errors](#errors)).

| Function | Short description |
|---|---|
| [`words`](#words) | Tells you how many 64-bit blocks you need to hold one bit for each of `n` qubits. |
| [`tableauBitsLen`](#tableaubitslen) | Tells you how long the `bits` storage of a tableau must be. |
| [`tableauSignsLen`](#tableausignslen) | Tells you how long the `signs` storage of a tableau must be. |
| [`isSymplectic`](#issymplectic) | Tells you if the bits of a table can come from a real Clifford operation. |
| [`weight`](#weight) | Tells you how many qubits a Pauli string changes. |
| [`support`](#support) | Gives you the list of qubits that a Pauli string changes. |
| [`product`](#product) | Multiplies two Pauli strings and gives the exact phase of the result. |
| [`commutes`](#commutes) | Tells you if two Pauli strings can swap places without a sign change. |
| [`symplecticInnerProduct`](#symplecticinnerproduct) | Gives 0 when two Pauli strings commute and 1 when they anticommute. |
| [`parsePauli`](#parsepauli) | Reads a Pauli string from text such as `-XZI`. |
| [`writePauli`](#writepauli) | Writes a Pauli string as text, such as `+iXYZI`. |
| [`parseTableau`](#parsetableau) | Reads a Clifford operation from text such as `+Z,+X`. |
| [`writeTableau`](#writetableau) | Writes a tableau as text. |
| [`applyH`](#applyh) | Adds the Hadamard gate to a tableau. |
| [`applyS`](#applys) | Adds the phase gate S to a tableau. |
| [`applySDag`](#applysdag) | Adds the gate that undoes S. |
| [`applyX`](#applyx) | Adds the Pauli `X` gate, the bit flip, to a tableau. |
| [`applyY`](#applyy) | Adds the Pauli `Y` gate to a tableau. |
| [`applyZ`](#applyz) | Adds the Pauli `Z` gate, the phase flip, to a tableau. |
| [`applyCx`](#applycx) | Adds the controlled-NOT gate. |
| [`applyCz`](#applycz) | Adds the controlled-Z gate. |
| [`applySwap`](#applyswap) | Adds a swap of two qubits. |
| [`applyGate`](#applygate) | Adds one gate of any kind to a tableau. |
| [`applyCircuit`](#applycircuit) | Adds a whole list of gates to a tableau. |
| [`conjugate`](#conjugate) | Tells you what a Clifford operation does to a Pauli string. |
| [`compose`](#compose) | Joins two Clifford operations into one. |
| [`inverse`](#inverse) | Gives the operation that undoes a Clifford operation. |
| [`synthesisBound`](#synthesisbound) | Tells you how many gates you must make room for before you ask for a circuit. |
| [`synthesize`](#synthesize) | Builds a circuit of gates for a Clifford operation that you have as a tableau. |
| [`randomClifford`](#randomclifford) | Makes a random Clifford operation, where each possible operation is equally likely. |

### `words`

**In plain words:** Tells you how many 64-bit blocks you need to hold one bit for each of `n` qubits. Use it before you make storage for a Pauli string.

**Call:** `f.words(n)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | number | qubits | The number of qubits. | Whole number from 0. |

**Result:** number (words). The count of 64-bit words, `n` divided by 64 and rounded up.

**Errors:** none. This function does not throw.

**Example:**

```js
console.log(f.words(70));
```

Printed result:

```text
2
```

**Method:** It divides `n` by 64 and rounds up.

### `tableauBitsLen`

**In plain words:** Tells you how long the `bits` storage of a tableau must be. Use it before you make a tableau.

**Call:** `f.tableauBitsLen(n)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | number | qubits | The number of qubits. | Whole number, 1 to 16384. |

**Result:** number (words). The length of the `bits` list of a tableau.

**Errors:** 
  - `invalid_input` (input `n`): `n` is 0 or more than 16384. Give `n` from 1 to 16384.

**Example:**

```js
console.log(f.tableauBitsLen(3));
```

Printed result:

```text
12
```

**Method:** It checks `n` and then multiplies.

### `tableauSignsLen`

**In plain words:** Tells you how long the `signs` storage of a tableau must be. There is one sign for each of the `2n` rows.

**Call:** `f.tableauSignsLen(n)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | number | qubits | The number of qubits. | Whole number, 1 to 16384. |

**Result:** number (words). The length of the `signs` list of a tableau.

**Errors:** 
  - `invalid_input` (input `n`): `n` is 0 or more than 16384. Give `n` from 1 to 16384.

**Example:**

```js
console.log(f.tableauSignsLen(3));
```

Printed result:

```text
1
```

**Method:** It checks `n` and then rounds `2n` bits up to words.

### `isSymplectic`

**In plain words:** Tells you if the bits of a table can come from a real Clifford operation. Use it to check data that you read from a file or from a user.

**Call:** `f.isSymplectic(n, bits)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | number | qubits | The number of qubits. | Whole number, 1 to 16384. |
| `bits` | array of `bigint` | bits in 64-bit words | The bits of a tableau. | Exactly `tableauBitsLen(n)` values; no bit set at or above `n`. |

**Result:** boolean. `true` if the rows obey the symplectic rule.

**Errors:** 
  - `invalid_input` (input `n`): `n` is 0 or more than 16384. Give `n` from 1 to 16384.
  - `size_mismatch` or `invalid_input` (input `bits`): `bits` has the wrong length, or a bit at or above `n` is set. Give the `bits` of a tableau of `n` qubits.

**Example:**

```js
const t = f.parseTableau('+X,+Z', f.tableauBitsLen(1), f.tableauSignsLen(1));
console.log(f.isSymplectic(1, t.bits));
```

Printed result:

```text
true
```

**Method:** It checks the commutation of each pair of rows with bit operations.

### `weight`

**In plain words:** Tells you how many qubits a Pauli string changes. Use it to measure how large an error is.

**Call:** `f.weight(p)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `Pauli` | none | The Pauli string. | From `parsePauli`. |

**Result:** number (qubits). A count from 0 to `n`.

**Errors:** none. This function does not throw.

**Example:**

```js
const x = f.parsePauli('XZI', 1);
console.log(f.weight(x));
```

Printed result:

```text
2
```

**Method:** It counts the qubits where the `x` bit or the `z` bit is set.

### `support`

**In plain words:** Gives you the list of qubits that a Pauli string changes. Use it to find where an error sits.

**Call:** `f.support(p)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `Pauli` | none | The Pauli string. | From `parsePauli`. |

**Result:** array of number (qubit numbers), from low to high.

**Errors:** none. This function does not throw.

**Example:**

```js
const x = f.parsePauli('XZI', 1);
console.log(f.support(x));
```

Printed result:

```text
[ 0, 1 ]
```

**Method:** It scans the combined `x` and `z` bits for set bits.

### `product`

**In plain words:** Multiplies two Pauli strings and gives the exact phase of the result. Use it when you join two errors or two checks.

**Call:** `f.product(a, b)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `Pauli` | none | The first Pauli string. | From `parsePauli`. |
| `b` | `Pauli` | none | The second Pauli string. | Same `n` as `a`. |

**Result:** `Pauli`. The product `a` times `b`, with its exact phase.

**Errors:** 
  - `size_mismatch` (input `b`): The two Pauli strings have a different number of qubits. Give strings with the same `n`.

**Example:**

```js
const a = f.parsePauli('XYZ', 1);
const b = f.parsePauli('ZZZ', 1);
console.log(f.writePauli(f.product(a, b)));
```

Printed result:

```text
+YXI
```

**Method:** It combines the bits with exclusive or and counts the phase turns from the letters.

### `commutes`

**In plain words:** Tells you if two Pauli strings can swap places without a sign change. Use it to test if two checks can be measured together.

**Call:** `f.commutes(a, b)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `Pauli` | none | The first Pauli string. | From `parsePauli`. |
| `b` | `Pauli` | none | The second Pauli string. | Same `n` as `a`. |

**Result:** boolean. `true` if the strings commute, `false` if they anticommute.

**Errors:** 
  - `size_mismatch` (input `b`): The two Pauli strings have a different number of qubits. Give strings with the same `n`.

**Example:**

```js
const a = f.parsePauli('XYZ', 1);
const b = f.parsePauli('ZZZ', 1);
console.log(f.commutes(a, b));
```

Printed result:

```text
true
```

**Method:** It computes the symplectic inner product and tests whether it is 0.

### `symplecticInnerProduct`

**In plain words:** Gives 0 when two Pauli strings commute and 1 when they anticommute. Use it when you want a number, for example to fill a matrix.

**Call:** `f.symplecticInnerProduct(a, b)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `Pauli` | none | The first Pauli string. | From `parsePauli`. |
| `b` | `Pauli` | none | The second Pauli string. | Same `n` as `a`. |

**Result:** number. 0 if the strings commute, 1 if they anticommute.

**Errors:** 
  - `size_mismatch` (input `b`): The two Pauli strings have a different number of qubits. Give strings with the same `n`.

**Example:**

```js
const a = f.parsePauli('XYZ', 1);
const b = f.parsePauli('ZZZ', 1);
console.log(f.symplecticInnerProduct(a, b));
```

Printed result:

```text
0
```

**Method:** It takes the parity of the bits of `x_a` with `z_b` and of `z_a` with `x_b`.

### `parsePauli`

**In plain words:** Reads a Pauli string from text such as `-XZI`. Use it to take input from a file or a person.

**Call:** `f.parsePauli(text, wordsLen)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `text` | string | none | The Pauli string as text. | An optional sign (`+`, `-`, `+i`, `-i` or `i`), then 1 to 16384 letters `I`, `X`, `Y`, `Z`. Upper case, no spaces. |
| `wordsLen` | number | words | The size of the result lists. | Whole number, at least `words(n)` for the `n` letters of `text`. |

**Result:** `Pauli`. The fields are `n`, `phase`, `x` and `z`.

**Errors:** 
  - `parse` (input `text`): The text has a wrong character or no letter. Use only the letters `I`, `X`, `Y`, `Z` after the sign.
  - `invalid_input` (input `n`): The text has more than 16384 letters. Use at most 16384 letters.
  - `buffer_too_small`: `wordsLen` is too small. Give `wordsLen` of at least `words(n)`.

**Example:**

```js
console.log(f.parsePauli('-XYZ', 1));
```

Printed result:

```text
{ n: 3, phase: 2, x: [ 3n ], z: [ 6n ] }
```

**Method:** It reads the sign and then sets the `x` and `z` bits for each letter.

### `writePauli`

**In plain words:** Writes a Pauli string as text, such as `+iXYZI`. Use it to show a result or to save it.

**Call:** `f.writePauli(p)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `Pauli` | none | The Pauli string. | From `parsePauli`. |

**Result:** string. The sign (`+`, `+i`, `-` or `-i`) and one letter for each qubit.

**Errors:** none. This function does not throw.

**Example:**

```js
console.log(f.writePauli(f.parsePauli('-XYZ', 1)));
```

Printed result:

```text
-XYZ
```

**Method:** It writes the sign from the phase and then one letter for each qubit.

### `parseTableau`

**In plain words:** Reads a Clifford operation from text such as `+Z,+X`. Use it to load a saved operation.

**Call:** `f.parseTableau(text, bitsLen, signsLen)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `text` | string | none | The tableau as text. | `2n` rows with commas between them. Each row is a sign and `n` letters. At most 16384 qubits. |
| `bitsLen` | number | words | The size of the `bits` list. | At least `tableauBitsLen(n)`. |
| `signsLen` | number | words | The size of the `signs` list. | At least `tableauSignsLen(n)`. |

**Result:** `Tableau`. The fields are `n`, `bits` and `signs`.

**Errors:** 
  - `parse`: The text is not a valid tableau. Write `2n` rows, each with a sign and `n` letters.
  - `invalid_input`: `n` is more than 16384. Use at most 16384 qubits.
  - `buffer_too_small`: `bitsLen` or `signsLen` is too small. Use `tableauBitsLen(n)` and `tableauSignsLen(n)`.
  - `not_symplectic`: The rows are not symplectic. Give rows that come from a real Clifford operation.

**Example:**

```js
const t = f.parseTableau('+Z,+X', f.tableauBitsLen(1), f.tableauSignsLen(1));
console.log(t.n, t.bits, t.signs);
```

Printed result:

```text
1 [ 0n, 1n, 1n, 0n ] [ 0n ]
```

**Method:** It checks the whole text first, then sets the bits and signs, then checks the symplectic rule.

### `writeTableau`

**In plain words:** Writes a tableau as text. Use it to save or to show a Clifford operation.

**Call:** `f.writeTableau(t)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | `Tableau` | none | The tableau. | From `parseTableau` or a gate function. |

**Result:** string. The rows, with commas between them. Each row is a sign and one letter for each qubit.

**Errors:** none. This function does not throw.

**Example:**

```js
const t = f.parseTableau('+X,+Z', f.tableauBitsLen(1), f.tableauSignsLen(1));
console.log(f.writeTableau(t));
```

Printed result:

```text
+X,+Z
```

**Method:** It writes each row as a sign and letters.

### `applyH`

**In plain words:** Adds the Hadamard gate to a tableau. The Hadamard gate swaps the roles of `X` and `Z` on one qubit.

**Call:** `f.applyH(t, q)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | `Tableau` | none | The tableau. | From `parseTableau` or a gate function. |
| `q` | number | qubit number | The qubit that the gate acts on. | Whole number, 0 to `n - 1`. |

**Result:** `Tableau`. A new tableau that holds the old operation followed by the gate. The old tableau does not change.

**Errors:** 
  - `invalid_input` (input `q`): `q` is not less than the number of qubits. Give a qubit number from 0 to `n - 1`.

**Example:**

```js
const t = f.parseTableau('+X,+Z', f.tableauBitsLen(1), f.tableauSignsLen(1));
console.log(f.writeTableau(f.applyH(t, 0)));
```

Printed result:

```text
+Z,+X
```

**Method:** It swaps the `x` and `z` bits of qubit `q` in each row and flips the sign when both are set.

### `applyS`

**In plain words:** Adds the phase gate S to a tableau. It turns `X` into `Y` on one qubit.

**Call:** `f.applyS(t, q)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | `Tableau` | none | The tableau. | From `parseTableau` or a gate function. |
| `q` | number | qubit number | The qubit that the gate acts on. | Whole number, 0 to `n - 1`. |

**Result:** `Tableau`. A new tableau that holds the old operation followed by the gate. The old tableau does not change.

**Errors:** 
  - `invalid_input` (input `q`): `q` is not less than the number of qubits. Give a qubit number from 0 to `n - 1`.

**Example:**

```js
const t = f.parseTableau('+X,+Z', f.tableauBitsLen(1), f.tableauSignsLen(1));
console.log(f.writeTableau(f.applyS(t, 0)));
```

Printed result:

```text
+Y,+Z
```

**Method:** It adds the `x` bit to the `z` bit of qubit `q` in each row and flips the sign when both are set.

### `applySDag`

**In plain words:** Adds the gate that undoes S. Use it to take back an S gate.

**Call:** `f.applySDag(t, q)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | `Tableau` | none | The tableau. | From `parseTableau` or a gate function. |
| `q` | number | qubit number | The qubit that the gate acts on. | Whole number, 0 to `n - 1`. |

**Result:** `Tableau`. A new tableau that holds the old operation followed by the gate. The old tableau does not change.

**Errors:** 
  - `invalid_input` (input `q`): `q` is not less than the number of qubits. Give a qubit number from 0 to `n - 1`.

**Example:**

```js
const t = f.parseTableau('+X,+Z', f.tableauBitsLen(1), f.tableauSignsLen(1));
console.log(f.writeTableau(f.applySDag(t, 0)));
```

Printed result:

```text
-Y,+Z
```

**Method:** It uses the same bit change as S with the sign rule for the inverse.

### `applyX`

**In plain words:** Adds the Pauli `X` gate, the bit flip, to a tableau.

**Call:** `f.applyX(t, q)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | `Tableau` | none | The tableau. | From `parseTableau` or a gate function. |
| `q` | number | qubit number | The qubit that the gate acts on. | Whole number, 0 to `n - 1`. |

**Result:** `Tableau`. A new tableau that holds the old operation followed by the gate. The old tableau does not change.

**Errors:** 
  - `invalid_input` (input `q`): `q` is not less than the number of qubits. Give a qubit number from 0 to `n - 1`.

**Example:**

```js
const t = f.parseTableau('+X,+Z', f.tableauBitsLen(1), f.tableauSignsLen(1));
console.log(f.writeTableau(f.applyX(t, 0)));
```

Printed result:

```text
+X,-Z
```

**Method:** It flips the sign of each row that has `Z` or `Y` on qubit `q`.

### `applyY`

**In plain words:** Adds the Pauli `Y` gate to a tableau.

**Call:** `f.applyY(t, q)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | `Tableau` | none | The tableau. | From `parseTableau` or a gate function. |
| `q` | number | qubit number | The qubit that the gate acts on. | Whole number, 0 to `n - 1`. |

**Result:** `Tableau`. A new tableau that holds the old operation followed by the gate. The old tableau does not change.

**Errors:** 
  - `invalid_input` (input `q`): `q` is not less than the number of qubits. Give a qubit number from 0 to `n - 1`.

**Example:**

```js
const t = f.parseTableau('+X,+Z', f.tableauBitsLen(1), f.tableauSignsLen(1));
console.log(f.writeTableau(f.applyY(t, 0)));
```

Printed result:

```text
-X,-Z
```

**Method:** It flips the sign of each row that has `X` or `Z` on qubit `q`.

### `applyZ`

**In plain words:** Adds the Pauli `Z` gate, the phase flip, to a tableau.

**Call:** `f.applyZ(t, q)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | `Tableau` | none | The tableau. | From `parseTableau` or a gate function. |
| `q` | number | qubit number | The qubit that the gate acts on. | Whole number, 0 to `n - 1`. |

**Result:** `Tableau`. A new tableau that holds the old operation followed by the gate. The old tableau does not change.

**Errors:** 
  - `invalid_input` (input `q`): `q` is not less than the number of qubits. Give a qubit number from 0 to `n - 1`.

**Example:**

```js
const t = f.parseTableau('+X,+Z', f.tableauBitsLen(1), f.tableauSignsLen(1));
console.log(f.writeTableau(f.applyZ(t, 0)));
```

Printed result:

```text
-X,+Z
```

**Method:** It flips the sign of each row that has `X` or `Y` on qubit `q`.

### `applyCx`

**In plain words:** Adds the controlled-NOT gate. It flips the target qubit when the control qubit is set.

**Call:** `f.applyCx(t, a, b)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | `Tableau` | none | The tableau. | From `parseTableau` or a gate function. |
| `a` | number | qubit number | The first qubit. | Whole number, 0 to `n - 1`. Must differ from `b`. |
| `b` | number | qubit number | The second qubit. | Whole number, 0 to `n - 1`. Must differ from `a`. |

**Result:** `Tableau`. A new tableau that holds the old operation followed by the gate. The old tableau does not change.

**Errors:** 
  - `invalid_input`: A qubit number is too large, or `a` equals `b`. Give two different qubit numbers from 0 to `n - 1`.

**Example:**

```js
const t = f.parseTableau('+XI,+IX,+ZI,+IZ', f.tableauBitsLen(2), f.tableauSignsLen(2));
console.log(f.writeTableau(f.applyCx(t, 0, 1)));
```

Printed result:

```text
+XX,+IX,+ZI,+ZZ
```

**Method:** It updates the bits of both qubits in each row and flips the sign by the gate rule.

### `applyCz`

**In plain words:** Adds the controlled-Z gate. It flips the phase when both qubits are set. The order of the two qubits does not matter.

**Call:** `f.applyCz(t, a, b)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | `Tableau` | none | The tableau. | From `parseTableau` or a gate function. |
| `a` | number | qubit number | The first qubit. | Whole number, 0 to `n - 1`. Must differ from `b`. |
| `b` | number | qubit number | The second qubit. | Whole number, 0 to `n - 1`. Must differ from `a`. |

**Result:** `Tableau`. A new tableau that holds the old operation followed by the gate. The old tableau does not change.

**Errors:** 
  - `invalid_input`: A qubit number is too large, or `a` equals `b`. Give two different qubit numbers from 0 to `n - 1`.

**Example:**

```js
const t = f.parseTableau('+XI,+IX,+ZI,+IZ', f.tableauBitsLen(2), f.tableauSignsLen(2));
console.log(f.writeTableau(f.applyCz(t, 0, 1)));
```

Printed result:

```text
+XZ,+ZX,+ZI,+IZ
```

**Method:** It updates the bits of both qubits in each row and flips the sign by the gate rule.

### `applySwap`

**In plain words:** Adds a swap of two qubits. Use it to move the contents of two qubits.

**Call:** `f.applySwap(t, a, b)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | `Tableau` | none | The tableau. | From `parseTableau` or a gate function. |
| `a` | number | qubit number | The first qubit. | Whole number, 0 to `n - 1`. Must differ from `b`. |
| `b` | number | qubit number | The second qubit. | Whole number, 0 to `n - 1`. Must differ from `a`. |

**Result:** `Tableau`. A new tableau that holds the old operation followed by the gate. The old tableau does not change.

**Errors:** 
  - `invalid_input`: A qubit number is too large, or `a` equals `b`. Give two different qubit numbers from 0 to `n - 1`.

**Example:**

```js
const t = f.parseTableau('+XI,+IX,+ZI,+IZ', f.tableauBitsLen(2), f.tableauSignsLen(2));
console.log(f.writeTableau(f.applySwap(t, 0, 1)));
```

Printed result:

```text
+IX,+XI,+IZ,+ZI
```

**Method:** It swaps the bits of the two qubits in each row.

### `applyGate`

**In plain words:** Adds one gate of any kind to a tableau. Use it when the gate comes from data.

**Call:** `f.applyGate(t, gate)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | `Tableau` | none | The tableau. | From `parseTableau` or a gate function. |
| `gate` | `Gate` | none | One gate: `{ kind, a, b }`. | `kind` 0 to 8: H, S, S dagger, X, Y, Z, CX, CZ, SWAP. `a` and `b` from 0 to `n - 1`; `b` is 0 for a one-qubit gate. |

**Result:** `Tableau`. A new tableau with the gate added.

**Errors:** 
  - `invalid_input` (input `gate`): A qubit number is too large, or the two qubits of a two-qubit gate are equal. Give qubit numbers from 0 to `n - 1`, and two different qubits for a two-qubit gate.

**Example:**

```js
const t = f.parseTableau('+XI,+IX,+ZI,+IZ', f.tableauBitsLen(2), f.tableauSignsLen(2));
console.log(f.writeTableau(f.applyGate(t, { kind: 6, a: 0, b: 1 })));
```

Printed result:

```text
+XX,+IX,+ZI,+ZZ
```

**Method:** It checks the gate and calls the function for that gate.

### `applyCircuit`

**In plain words:** Adds a whole list of gates to a tableau. It checks all gates first, so a bad list changes nothing.

**Call:** `f.applyCircuit(t, gates)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | `Tableau` | none | The tableau. | From `parseTableau` or a gate function. |
| `gates` | array of `Gate` | none | The gates, in time order. | Each gate as for `applyGate`. At most 16777216 values in the list. |

**Result:** `Tableau`. A new tableau with all gates added, in order.

**Errors:** 
  - `invalid_input` (input `gate`): One gate has a qubit number that is too large, or two equal qubits. No gate is applied. Correct the bad gate in the list.

**Example:**

```js
const t = f.parseTableau('+XI,+IX,+ZI,+IZ', f.tableauBitsLen(2), f.tableauSignsLen(2));
console.log(f.writeTableau(f.applyCircuit(t, [{ kind: 0, a: 0, b: 0 }, { kind: 6, a: 0, b: 1 }])));
```

Printed result:

```text
+ZI,+IX,+XX,+ZZ
```

**Method:** It checks each gate and then applies them in order.

### `conjugate`

**In plain words:** Tells you what a Clifford operation does to a Pauli string. Use it to follow an error through a circuit.

**Call:** `f.conjugate(t, p)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | `Tableau` | none | The tableau. | From `parseTableau` or a gate function. |
| `p` | `Pauli` | none | The Pauli string. | From `parsePauli`. |

**Result:** `Pauli`. The changed string, with its exact phase.

**Errors:** 
  - `size_mismatch`: `p` has a different number of qubits than `t`. Give a string with the same `n` as the tableau.

**Example:**

```js
const t = f.parseTableau('+XI,+IX,+ZI,+IZ', f.tableauBitsLen(2), f.tableauSignsLen(2));
const u = f.applyCx(f.applyH(t, 0), 0, 1);
console.log(f.writePauli(f.conjugate(u, f.parsePauli('XI', 1))));
```

Printed result:

```text
+ZI
```

**Method:** It multiplies the rows of the tableau that match the letters of `p`.

### `compose`

**In plain words:** Joins two Clifford operations into one. The first runs before the second. Use it to merge two circuits into one tableau.

**Call:** `f.compose(first, second)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `first` | `Tableau` | none | The operation that runs first. | From `parseTableau` or a gate function. |
| `second` | `Tableau` | none | The operation that runs second. | Same `n` as `first`. |

**Result:** `Tableau`. The operation "first, then second".

**Errors:** 
  - `size_mismatch`: The tableaux have a different number of qubits. Give tableaux with the same `n`.

**Example:**

```js
const t = f.parseTableau('+XI,+IX,+ZI,+IZ', f.tableauBitsLen(2), f.tableauSignsLen(2));
const u = f.applyH(t, 0);
console.log(f.writeTableau(f.compose(u, u)));
```

Printed result:

```text
+XI,+IX,+ZI,+IZ
```

**Method:** It conjugates each row of `first` by `second`.

### `inverse`

**In plain words:** Gives the operation that undoes a Clifford operation. Use it to run a circuit backward.

**Call:** `f.inverse(t)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | `Tableau` | none | The tableau. | From `parseTableau` or a gate function. |

**Result:** `Tableau`. The operation that undoes `t`.

**Errors:** none. This function does not throw.

**Example:**

```js
const t = f.parseTableau('+XI,+IX,+ZI,+IZ', f.tableauBitsLen(2), f.tableauSignsLen(2));
const u = f.applyS(t, 0);
console.log(f.writeTableau(f.inverse(u)));
```

Printed result:

```text
-YI,+IX,+ZI,+IZ
```

**Method:** It transposes the symplectic bit matrix and fixes the signs.

### `synthesisBound`

**In plain words:** Tells you how many gates you must make room for before you ask for a circuit. It is an upper limit.

**Call:** `f.synthesisBound(n)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | number | qubits | The number of qubits. | Whole number, 1 to 16384. |

**Result:** number (gates). The upper limit `(5 n^2 + 7 n) / 2` for the gates of `synthesize`.

**Errors:** 
  - `invalid_input` (input `n`): `n` is 0 or more than 16384. Give `n` from 1 to 16384.

**Example:**

```js
console.log(f.synthesisBound(3));
```

Printed result:

```text
33
```

**Method:** It checks `n` and evaluates the formula with whole numbers.

### `synthesize`

**In plain words:** Builds a circuit of gates for a Clifford operation that you have as a tableau. Use it to turn a table into steps that a machine can run.

**Call:** `f.synthesize(t)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | `Tableau` | none | The tableau. | From `parseTableau` or a gate function. |

**Result:** `Synthesis`. The field `count` is the number of gates. The field `gates` is the list of `Gate` records. Applied in order to the identity, they give `t`.

**Errors:** none. This function does not throw.

**Example:**

```js
const t = f.parseTableau('+X,+Z', f.tableauBitsLen(1), f.tableauSignsLen(1));
console.log(f.synthesize(f.applyH(t, 0)));
```

Printed result:

```text
{ count: 1, gates: [ { kind: 0, a: 0, b: 0 } ] }
```

**Method:** It clears the rows one qubit at a time with Hadamard, S, CX and swap gates, and it records each gate.

### `randomClifford`

**In plain words:** Makes a random Clifford operation, where each possible operation is equally likely. Use it to test a program with random circuits.

**Call:** `f.randomClifford(n, slot)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | number | qubits | The number of qubits. | Whole number, 1 to 16384. |
| `slot` | number | none | A scratch slot number for the module. | Use 0. |

**Result:** `Tableau`. A random Clifford operation. The values come from `crypto.getRandomValues`, so each call can differ.

**Errors:** 
  - `invalid_input` (input `n`): `n` is 0 or more than 16384. Give `n` from 1 to 16384.

**Example:**

```js
const t = f.randomClifford(2, 0);
console.log(t.n, f.isSymplectic(t.n, t.bits));
```

Printed result:

```text
2 true
```

**Method:** It draws each row at random until it has the correct commutation with the rows before it.

### Stabilizer states and measurement

**In plain words:** A state is a `Tableau` read as a state: rows 0 to n-1 are destabilizers and rows n to 2n-1 are stabilizers. `zeroState` makes the state of all qubits in 0. `stateApplyGate` and `stateApplyCircuit` run gates on it. `measureZ`, `measurePauli` and `resetZ` measure it. `expectation`, `stabilizerCanonicalForm` and `statesEqual` read it. No function changes its input: each one returns a new value.

**Call:** call the plain functions first: `f.zeroState(n)`, then `f.measureZ(state, qubit, randomBit)`.

| Function | What it does |
|---|---|
| `zeroState(n)` | The state of `n` qubits in 0, `n` from 1 to 16384. Returns a `Tableau`. |
| `stateWorkLen(n)`, `canonicalRowsLen(n)` | Work words `4 words(n)` and canonical row words `2 n words(n)`, for callers of the raw ABI. |
| `stateApplyGate(t, gate)`, `stateApplyCircuit(t, gates)` | Run one gate or a gate list. Return the new `Tableau`. |
| `measureZ(t, q, randomBit)`, `resetZ(t, q, randomBit)` | Measure qubit `q`; `randomBit` (0 or 1) is the outcome when it is random. Return `{ outcome, random, state }`. `outcome` true is the eigenvalue -1. |
| `measurePauli(t, p, randomBit)` | The same for a Pauli string with phase 0 or 2. |
| `expectation(t, p)` | 1, -1, or 0 when the outcome is random. |
| `stabilizerCanonicalForm(t)` | Returns `{ n, rows, signs }`, one fixed form of the stabilizers. |
| `statesEqual(a, b)` | true when both states are the same. |

**Errors:** a qubit number not less than `n` is `invalid_input`; a Pauli string with another `n` is `size_mismatch`; `randomBit` above 1 is `bad_call`. An error leaves the input unchanged.

**Example:**

```js
const bell = f.stateApplyCircuit(f.zeroState(2), [{ kind: 0, a: 0, b: 0 }, { kind: 6, a: 0, b: 1 }]);
const first = f.measureZ(bell, 0, 1);
console.log(first.outcome, first.random, f.measureZ(first.state, 1, 0).random);
```

Printed result:

```text
true true false
```

**Method:** It uses the rules of the Rust module `ricemath_pauli::state` on the rows of the tableau.

### More functions

These functions are in the package too. They work like the ones above. They have the same errors: a wrong qubit number is `invalid_input`, and strings with a different `n` are `size_mismatch`.

| Function | What it does |
|---|---|
| `applySqrtX`, `applySqrtXDag`, `applySqrtY`, `applySqrtYDag` `(t, q)` | Add a square-root gate on one qubit. The `Dag` form undoes the other one. |
| `applyCy`, `applyIswap`, `applyIswapDag`, `applySqrtXx`, `applySqrtXxDag`, `applySqrtYy`, `applySqrtYyDag`, `applySqrtZz`, `applySqrtZzDag` `(t, a, b)` | Add a two-qubit gate. |
| `conjugateInverse(t, p)` | Like `conjugate`, but with the inverse operation. |
| `randomPauli(n, slot)`, `randomPauliNonidentity(n, slot)` | A random Pauli string. The second one is never all `I`. |
| `parsePauliSparse(text, n, wordsLen)`, `writePauliSparse(p)` | Text form with a letter and a qubit number for each non-`I` qubit. |
| `parsePauliReversed(text, wordsLen)`, `writePauliReversed(p)` | Text form with qubit 0 at the right end. |
| `pauliToZBound(n)`, `pauliToZCircuit(p)` | A gate list that turns a Pauli string into a single `Z`, and its upper limit. |
| `invertCircuit(n, gates)`, `cancelInversePairs(n, gates)` | Reverse a gate list, or remove gates that undo each other. |
| `propagatePauli(gates, p)`, `propagatePauliBack(gates, p)` | Carry a Pauli string through a gate list, forward or backward. |
| `call(name, args)` | A raw call by function name. |
| `identity`, `letter`, `setLetter`, `tableauIdentity`, `tableauRow` | Declared, but not available yet. They throw status 100. |

## Errors

An error from the module is a `PauliError`. It extends `Error`. It has these fields:

- `status`: the full status number. A non-zero status is `kind + 256 * (position + 1)`, where `position` is the argument position.
- `code`: the status name.
- `input`: the name of the input that is wrong. It can be empty.
- `reason`: a short text that says what is wrong. It can be empty.

`STATUS` holds the constants. The codes are:

| Code | When it is thrown |
|---|---|
| `invalid_input` | A value is out of range, for example a qubit number that is too large. |
| `size_mismatch` | Two values have different sizes, for example Pauli strings with different `n`. |
| `not_symplectic` | The rows of a tableau do not obey the symplectic rule. |
| `parse` | The text cannot be read. |
| `buffer_too_small` | A size that you gave is too small. |
| `null_pointer` | An internal pointer is null. You should not see it. |
| `panic` | The module stopped on an internal fault. |
| `unknown_error` | A status that this package does not know. |
| `bad_call` | Status 100: a wrong argument count, an unknown name or a list that is too long. |

A Rust panic in the module is a `WebAssembly.RuntimeError`, not a `PauliError`. Do not use that module instance again.

## Number types

- A Pauli string is `{ n, phase, x, z }`. A tableau is `{ n, bits, signs }`. A gate is `{ kind, a, b }`.
- The words `x`, `z`, `bits` and `signs` are lists of unsigned `bigint` values, with all 64 bits.
- Other numbers are JavaScript numbers. They are whole numbers.
- Returned records are frozen copies. You cannot change them.
- A list holds at most 16777216 values.
- One module instance serves one thread.

## Accuracy

The results use bits and whole numbers. The phases are exact. There is no tolerance and no rounding. The tests compare each result with values from numpy matrices, exact sympy values and a bit-level model. They compare the text of each value. The largest difference is 0.

## Release notes

Newest first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-pauli/blob/main/CHANGELOG.md).

### 0.1.1 (2026-12-11)

- First release of the npm package `@ricemath/pauli`.
- WebAssembly module and JavaScript wrapper, with all functions of the library.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-pauli/issues).

## Technical notes

This part is for maintainers.

- The JavaScript code computes nothing. Every number comes from the packaged `.wasm` file. The Rust crate `ricemath-pauli` is the source of the module.
- The file `pauli.d.ts` declares every function.
- The full API, the error codes and the module layout are in the [documentation](https://github.com/ricemath/ricemath-pauli/blob/main/docs/wasm.md).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-pauli/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-pauli/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
