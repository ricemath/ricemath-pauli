# @ricemath/pauli

This package calculates exact Pauli string products, commutation and Clifford tableaux. It is the Rust crate `ricemath-pauli` compiled to WebAssembly. The JavaScript code computes nothing. Every number comes from the packaged `.wasm` file.

## Install

```sh
npm install @ricemath/pauli
```

Use Node 22 or later. The package is an ES module only. The package has no dependencies.

## Example (Node)

```js
import { load } from '@ricemath/pauli';

// With no argument, load() reads the pauli.wasm file packaged next to pauli.js.
const m = await load();
const a = m.f64.parsePauli('XYZ', 1);
const b = m.f64.parsePauli('ZZZ', 1);
console.log(m.version);
// 0.1.1
console.log(m.f64.commutes(a, b));
// true
console.log(m.f64.writePauli(m.f64.product(a, b)));
// +YXI
```

## Example (browser)

With no argument, `load()` fetches `pauli.wasm` from the URL next to `pauli.js`. Keep the two files in the same folder.

A bundler can move the `.wasm` file. Then get the bytes yourself and pass them to `load()`. You can also pass a compiled `WebAssembly.Module`.

```js
import { load } from '@ricemath/pauli';

const bytes = await (await fetch('/assets/pauli.wasm')).arrayBuffer();
const m = await load(bytes);
```

## Functions

All functions are in the object `m.f64` that `load()` returns. The file `pauli.d.ts` declares every one of them.

| Function or group | What it does |
|---|---|
| `words`, `tableauBitsLen`, `tableauSignsLen`, `synthesisBound`, `pauliToZBound` | Lengths and bounds for a number of qubits. |
| `weight`, `support` | Weight of a Pauli string and the qubits it acts on. |
| `product`, `symplecticInnerProduct`, `commutes` | Product of two Pauli strings, and whether they commute. |
| `parsePauli`, `writePauli`, `parsePauliSparse`, `writePauliSparse`, `parsePauliReversed`, `writePauliReversed` | Text to Pauli string and back, in three text forms. |
| `parseTableau`, `writeTableau` | Text to tableau and back. |
| `applyH`, `applyS`, `applySDag`, `applyX`, `applyY`, `applyZ`, `applySqrtX`, `applySqrtXDag`, `applySqrtY`, `applySqrtYDag` | One-qubit gates on a tableau. |
| `applyCx`, `applyCz`, `applySwap`, `applyCy`, `applyIswap`, `applyIswapDag`, `applySqrtXx`, `applySqrtXxDag`, `applySqrtYy`, `applySqrtYyDag`, `applySqrtZz`, `applySqrtZzDag` | Two-qubit gates on a tableau. |
| `applyGate`, `applyCircuit` | A gate or a list of gates on a tableau. |
| `conjugate`, `conjugateInverse` | A Pauli string through a tableau. |
| `compose`, `inverse`, `isSymplectic` | Compose, invert and check tableaux. |
| `randomClifford`, `randomPauli`, `randomPauliNonidentity` | Random values. They use `crypto.getRandomValues`. |
| `synthesize`, `pauliToZCircuit` | A gate list for a tableau, or for a Pauli string. |
| `invertCircuit`, `cancelInversePairs`, `propagatePauli`, `propagatePauliBack` | Gate list operations. |
| `call` | A raw call by function name. |
| `identity`, `letter`, `setLetter`, `tableauIdentity`, `tableauRow` | Declared, but not available yet. They throw status 100. |

## Errors

An error from the module is a `PauliError`. It extends `Error`. It has the fields `status`, `code`, `input` and `reason`.

`status` is the full status number. A non-zero status is `kind + 256 * (position + 1)`, where `position` is the argument position. `code` is the status name. `STATUS` holds the constants. The codes are `invalid_input`, `size_mismatch`, `not_symplectic`, `parse`, `buffer_too_small`, `null_pointer`, `panic` and `unknown_error`. Status 100 has the code `bad_call`: a wrong argument count, an unknown name or a list that is too long.

```js
import { load, PauliError } from '@ricemath/pauli';

const m = await load();
try {
  m.f64.tableauBitsLen(0);
} catch (e) {
  if (e instanceof PauliError) console.log(e.status, e.code, e.input);
}
```

A Rust panic in the module is a `WebAssembly.RuntimeError`, not a `PauliError`. Do not use that instance again.

## Numbers and accuracy

A Pauli string is `{ n, phase, x, z }`. A tableau is `{ n, bits, signs }`. The words `x`, `z`, `bits` and `signs` are unsigned `bigint` values, with all 64 bits. Other numbers are JavaScript numbers. Returned records are frozen copies.

The results use bits and integers. The phases are exact. There is no tolerance. A list holds at most 16777216 values. One module instance serves one thread.

## Documentation

The full API, the error codes and the module layout are in the [documentation](https://github.com/ricemath/ricemath-pauli/blob/HEAD/docs/wasm.md).

## Licence

MIT OR Apache-2.0, at your option. See `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE` in the package.
