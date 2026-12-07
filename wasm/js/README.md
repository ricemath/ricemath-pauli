# @ricemath/pauli

Pauli operators and Clifford tableaux from the Rust crate `ricemath-pauli`, compiled to WebAssembly. The
JavaScript wrapper computes nothing: every result comes from the packaged `pauli.wasm` module.

## Install

```sh
npm install @ricemath/pauli
```

Node 22 or later. The package has no dependencies.

## Example (Node)

```js
import { load } from '@ricemath/pauli';

// With no argument, load() reads the pauli.wasm file packaged next to pauli.js.
const m = await load();
const a = m.f64.parsePauli('XYZ', 1);
const b = m.f64.parsePauli('ZZZ', 1);
console.log(m.version);
console.log(m.f64.commutes(a, b));
console.log(m.f64.writePauli(m.f64.product(a, b)));
```

`load(bytes)` still accepts the bytes of a module (or a compiled `WebAssembly.Module`), for example in a
bundler that serves the `.wasm` file from another place. In a browser, `load()` fetches `pauli.wasm` from the
URL next to `pauli.js`.

The full API, the error codes and the browser use are in
[docs/wasm.md](https://github.com/ricemath/ricemath-pauli-rust/blob/main/docs/wasm.md).

## Licence

MIT OR Apache-2.0, at your option. See `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE`.
