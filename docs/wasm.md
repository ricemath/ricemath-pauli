# WebAssembly module and JavaScript wrapper

The workspace member `wasm/` (`ricemath-pauli-wasm`) is a WebAssembly module with a plain C ABI, no wasm-bindgen.

## Install from npm

```sh
npm install @ricemath/pauli@0.1.2
```

If the registry does not have this version, build it from the source:

```sh
bash wasm/build-npm.sh
npm install ./wasm/js
```

Use Node 22 or later. The package is an ES module only. The npm page is <https://www.npmjs.com/package/@ricemath/pauli>. The source repository is <https://github.com/ricemath/ricemath-pauli>.

## Status

| Part | Content | State |
|---|---|---|
| 1 | The crate, the call exports and 28 function calls | done |
| 2 | The other function calls | done |
| 3 | The JavaScript wrapper | done |
| 4 | The gate step with the types check and the fixture replay | done |
| 5 | The document and the example | done |

## Module ABI

All lists hold `f64`. A word wider than 53 bits travels as its bit pattern in one slot (`f64::from_bits`); counts are whole numbers, 0 to 16777216.
Exports (an address is a 32-bit number): `rm_pauli_wasm_args(count)` sets the argument list to `count` zeros and returns its address (0 if too large);
`rm_pauli_wasm_call(function) -> i32` returns the status; `rm_pauli_wasm_result_ptr()`, `rm_pauli_wasm_result_len()` give the result list;
`rm_pauli_wasm_error_ptr()` gives the `rm_pauli_error_detail` of the last call; `rm_pauli_wasm_function_count()`, `rm_pauli_wasm_function_name(function)`,
`rm_pauli_wasm_status_name(status)` (`bad_call` for 100) and `rm_pauli_wasm_version()` give counts and NUL-terminated text.

Call order: `args`, write the values, `call`, read the status, then the result (empty after an error) and, on a non-zero status, the detail.
Addresses stay valid until the next `args` or `call`. Status: 0, the C code of a core error (`docs/c-api.md`), or 100 (`RM_PAULI_WASM_BAD_CALL`: wrong count,
unknown or not yet added function number, list above 16777216 values, bad text).
Import: `env.rm_pauli_host_call(slot: u32, x: f64) -> f64`; a random call takes the slot in its list and calls it once per random word with `x` = 1, 2, 3, ...
Records: a Pauli string is `n, phase, x words, z words`; a tableau is `n, bit words, sign words`; text is a length, then one byte value per slot.

| No | Name | Arguments | Result |
|---|---|---|---|
| 0, 1, 2 | `words`, `tableau_bits_len`, `tableau_signs_len` | n | length |
| 7, 8 | `weight`, `support` | p | weight, qubit indices |
| 9 | `product` | a, b | Pauli |
| 10, 11 | `symplectic_inner_product`, `commutes` | a, b | 0 or 1 |
| 12 to 17, 35 to 38 | `apply_h`, `_s`, `_s_dag`, `_x`, `_y`, `_z`, `apply_sqrt_x`, `_sqrt_x_dag`, `_sqrt_y`, `_sqrt_y_dag` | t, q | tableau |
| 22 | `is_symplectic` | n, bit words | 0 or 1 |
| 26, 39 | `conjugate`, `conjugate_inverse` | t, p | Pauli |
| 27, 28 | `compose`, `inverse` | first, second / t | tableau |
| 29 | `random_clifford` | n, slot | tableau |
| 40, 41 | `random_pauli`, `random_pauli_nonidentity` | n, slot | Pauli |
| 33, 34 | `parse_tableau`, `write_tableau` | text, bits_len, signs_len / t | tableau, text bytes |
| 3, 50 | `synthesis_bound`, `pauli_to_z_bound` | n | bound |
| 18, 19, 20, 42 to 45, 56 to 60 | `apply_cx`, `_cz`, `_swap`, `_cy`, `_iswap`, `_iswap_dag`, `apply_sqrt_xx`, `_sqrt_xx_dag`, `_sqrt_yy`, `_sqrt_yy_dag`, `_sqrt_zz`, `_sqrt_zz_dag` | t, a, b | tableau |
| 24, 25 | `apply_gate`, `apply_circuit` | t, gate / t, gates | tableau |
| 30 | `synthesize` | t | gate count, gates |
| 31, 52, 54 | `parse_pauli`, `parse_pauli_sparse`, `parse_pauli_reversed` | text, (n for 52), words_len | Pauli |
| 32, 53, 55 | `write_pauli`, `write_pauli_sparse`, `write_pauli_reversed` | p | text bytes |
| 46 | `invert_circuit` | n, gates | gates |
| 47 | `cancel_inverse_pairs` | n, gates | kept count, kept gates |
| 48, 49 | `propagate_pauli`, `propagate_pauli_back` | gates, p | Pauli |
| 51 | `pauli_to_z_circuit` | p | gate count, target, gates |

A gate is three slots `kind, a, b` (kind 0 to 8: H, S, S_dag, X, Y, Z, CX, CZ, SWAP, as in `docs/c-api.md`; `b` is 0 for one-qubit gates); a gate list is a count, then the gates.
The numbers 56 to 60 are the five two-qubit calls that had no number in part 1. Other numbers give status 100.

## JavaScript wrapper

`wasm/js/pauli.js` is an ES module for Node 22 and browsers. It exports frozen
`STATUS` constants, `PauliError` and asynchronous `load(source)`. The source is an
`ArrayBuffer`, a typed array (only its visible bytes are used), or a compiled
`WebAssembly.Module`. Loading returns exactly `version`, `exports` (the raw wasm
exports), `functionNames` and frozen `f64`. No package installation or network is
needed. Random calls use the host's `crypto.getRandomValues`; the ABI slot is
accepted but does not select a seed or a repeatable stream.

The member table below groups positional signatures. Each camelCase member maps
to the corresponding snake_case module name; the shared table in `pauli.js` gives
every exact spelling. Function numbers are looked up in `functionNames`.

| Members | Arguments | Result |
|---|---|---|
| `words`, `tableauBitsLen`, `tableauSignsLen`, `synthesisBound`, `pauliToZBound` | n | number |
| `weight`, `support` | p | number / frozen indices |
| `product`, `symplecticInnerProduct`, `commutes` | a, b | Pauli / number / boolean |
| `applyH`, `applyS`, `applySDag`, `applyX`, `applyY`, `applyZ`, `applySqrtX`, `applySqrtXDag`, `applySqrtY`, `applySqrtYDag` | t, q | Tableau |
| `applyCx`, `applyCz`, `applySwap`, `applyCy`, `applyIswap`, `applyIswapDag`, `applySqrtXx`, `applySqrtXxDag`, `applySqrtYy`, `applySqrtYyDag`, `applySqrtZz`, `applySqrtZzDag` | t, a, b | Tableau |
| `isSymplectic` | n, bits | boolean |
| `conjugate`, `conjugateInverse`; `compose`; `inverse` | t, p; first, second; t | Pauli; Tableau; Tableau |
| `randomClifford`, `randomPauli`, `randomPauliNonidentity` | n, slot | Tableau / Pauli |
| `parsePauli`, `parsePauliReversed`; `parsePauliSparse` | text, wordsLen; text, n, wordsLen | Pauli |
| `writePauli`, `writePauliSparse`, `writePauliReversed`; `writeTableau` | p; t | string |
| `parseTableau` | text, bitsLen, signsLen | Tableau |
| `applyGate`, `applyCircuit` | t, gate / gates | Tableau |
| `invertCircuit`, `cancelInversePairs` | n, gates | gates / {count, gates} |
| `propagatePauli`, `propagatePauliBack` | gates, p | Pauli |
| `synthesize`; `pauliToZCircuit` | t; p | {count, gates}; {count, target, gates} |

Pauli records have `n, phase, x, z`; Tableau records have `n, bits, signs`, matching
the Rust fields. Words are unsigned `bigint` values, preserving all 64 bits even
when their ABI representation is NaN. Gate records have `kind, a, b` as above.
Returned records, arrays and nested gate objects are frozen copies. Parse storage
lengths are explicit and validated by the module. `identity(n)`, `letter(p,q)`,
`setLetter(p,q,letter)`, `tableauIdentity(n)` and `tableauRow(t,row)` are reserved
members in the current ABI and throw status 100.

`f64.call(name, args)` takes a raw list of numbers and bigint word patterns, or a
`Float64Array`, and returns a copied `Float64Array` in the documented ABI layout.
It rejects unknown names before any module call. Memory views are made again after
exports, so memory growth does not invalidate later calls or returned copies.
`PauliError extends Error` exposes `status` (the full C status), `code` (the status
name), `input` (the detail field), and `reason`. Status 100 has code `bad_call`.
Handwritten `pauli.d.ts` declares every member and exports result types.

```js
import { load } from './wasm/js/pauli.js';
// bytes is a Uint8Array supplied by the application.
const m = await load(bytes);
console.log(m.f64.words(70), m.f64.tableauBitsLen(3)); // 2 12
const p = m.f64.parsePauli('-XYZ', 1);
console.log(m.f64.writePauli(p)); // -XYZ
```

Build: `nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-pauli-wasm --target wasm32-unknown-unknown`.
From the repository root, the following Node check proves the successful-call,
error-detail and declaration-parity criteria (each assertion is observable):

```sh
node --input-type=module <<'JS'
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {load, PauliError} from './wasm/js/pauli.js';
const m = await load(readFileSync('target/wasm32-unknown-unknown/release/ricemath_pauli_wasm.wasm'));
assert.equal(m.f64.words(70), 2);
assert.equal(m.f64.tableauBitsLen(3), 12);
console.log('core values:', m.f64.words(70), m.f64.tableauBitsLen(3));
assert.throws(() => m.f64.tableauBitsLen(0), e => e instanceof PauliError && e.status === 257 && e.code === 'invalid_input' && e.input === 'n');
assert.throws(() => m.f64.call('unknown', []), e => e instanceof PauliError && e.status === 100);
console.log('errors: invalid_input n 257; bad_call 100');
const d = readFileSync('wasm/js/pauli.d.ts', 'utf8').split('export interface Functions {')[1].split('\n}')[0];
assert.deepEqual([...d.matchAll(/^  (\w+)\(/gm)].map(x => x[1]).sort(), Object.keys(m.f64).sort());
console.log('Functions parity:', Object.keys(m.f64).length);
JS
```

Given this checkout, when `nice -n 10 tools/gate.sh` runs, then it must exit 0
with final line `GATE GREEN`. The gate includes the wrapper checks described below.


## Tests and proof of equal bits

Given Node and `wasm32-unknown-unknown`, running `nice -n 10 tools/gate.sh`
builds `target/wasm/pauli.wasm`, runs `wasm/tests/check-types.mjs`, generates
`target/wasm/fixture_results.tsv` with the native `fixture_results` example, and
runs `wasm/tests/replay.mjs`. The step prints `types check:` and `wasm replay:`;
the gate ends with `GATE GREEN`. A missing Node or target prints `SKIPPED:`.

The example includes all six fixture tables and ten additional tables from
`tests/data/`: 30,331 rows. It validates native results against their reference
columns, then writes tab-separated `R` records: type, function number, case,
argument bits, result bits, status and detail field (`-` for empty). Each slot is
16 hexadecimal digits; comma separates slots, and an empty cell is an empty list.
Fourteen additional ABI probes give a total of 30,345 records before `END 30345`.
A native mismatch or unexpected `BadCall` exits with failure.

The replay checks the sole host import, counts, function coverage and every
result bit, including NaN payloads, plus status and detail field. It prints at
most 20 differences. Three named wrapper members are compared with raw `call`.
The type check compares runtime exports with source value exports and declarations,
compares all `Functions` members with the loaded wrapper, and rejects dependencies
or a non-private package.

The approved ABI exclusions are asserted: reserved numbers 4 (`identity`),
5 (`letter`), 6 (`set_letter`), 21 (`tableau_identity`) and 23 (`tableau_row`)
return `BadCall`. Seventeen oversized-index fixture rows remain native-only for
core validation; replay asserts their ABI `BadCall` responses. Fifty random-Pauli
rows use explicit fixture streams unavailable through the fixed native ABI RNG;
the example validates those with native core calls and the replay asserts their
native-only count. Random ABI probes use a host stream matching the native RNG;
this deterministic test source does not change the wrapper's production RNG.

Given a removed `Functions.words` declaration, the type check fails. Given gate
arguments exchanged only on wasm32, replay fails on asymmetric gates. Both faults
were tried and restored; worker notes record their results and timings.

## Build

The owner installs the target once: `rustup target add wasm32-unknown-unknown`. Then, from the repository root:

```sh
cargo build --offline --locked --release -p ricemath-pauli-wasm --target wasm32-unknown-unknown
```

The module is `target/wasm32-unknown-unknown/release/ricemath_pauli_wasm.wasm`. The gate copies it to `target/wasm/pauli.wasm`.

## Use from Node

Read the `.wasm` file, pass the bytes to `load` and call the members of `f64`:

```js
import { readFileSync } from 'node:fs';
import { load, PauliError } from './wasm/js/pauli.js';
const m = await load(readFileSync('target/wasm/pauli.wasm'));
console.log(m.f64.words(70)); // 2
try { m.f64.tableauBitsLen(0); } catch (e) { console.log(e instanceof PauliError, e.code); }
```

## Rules

- One module instance serves one thread. Make one instance for each worker thread; do not share it.
- The module has one import, `env.rm_pauli_host_call(slot, x)`. `load` supplies it; no other import is needed.
- A number goes through `f64`. A 32-bit float result is rounded to `f32` before it is widened; do not expect more digits.
- A list holds at most 16777216 values. A larger list gives status 100 (`bad_call`).
- A Rust panic in the module is a `WebAssembly.RuntimeError`, not a `PauliError`. The instance is then not safe to use again.
- The package `wasm/js/package.json` is published to npm as `@ricemath/pauli`.

## Example

`wasm/js/example.mjs` takes the module path as its first argument. The gate runs it and compares the output with the block below.

<!-- expected output of wasm/js/example.mjs -->
```text
version 0.1.2
words(70) = 2
tableauBitsLen(3) = 12
writePauli = -XYZ weight = 3
commutes(-XYZ, ZZI) = true
product = -YXZ
support(-XYZ) = 0,1,2
synthesisBound(3) = 33
error: 257 invalid_input n the number of qubits must be 1 to MAX_QUBITS
```

## Core error mapping

| Rust variant | Kind | Status name |
|---|---|---|
| `InvalidInput` | 1 | `invalid_input` |
| `SizeMismatch` | 2 | `size_mismatch` |
| `NotSymplectic` | 3 | `not_symplectic` |
| `Parse` | 4 | `parse` |
| `BufferTooSmall` | 5 | `buffer_too_small` |

A nonzero status encodes the kind in its low byte and the argument position in
the remaining bits: `kind + 256 * (position + 1)`. A kind alone means that no
argument position applies.
The JavaScript wrapper raises `PauliError` with the full `status` and status
name in `code`. Status 100 is the separate ABI error `bad_call`.
