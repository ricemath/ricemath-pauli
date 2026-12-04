# Excel Office.js add-in

The private `excel/` add-in exposes Pauli strings and Clifford tableaux in the
`PAULI` namespace. It calls the JavaScript wrapper over the Rust WebAssembly module.

## Status

Nothing is published to AppSource or npm. The Office.js chain includes the custom
functions, metadata, shared runtime, build, Node tests, and this guide. The native
Excel XLL chain follows separately.

## Functions

Excel uses double precision only: numeric cells are JavaScript `number` values.
The Rust core still computes exact bits and integers, with no floating point.
Pass unsigned 64-bit words above `Number.MAX_SAFE_INTEGER` (2^53 - 1) as decimal
digit text, up to 18446744073709551615. Results preserve wide words as digit text.
Do not enter a wide word as a numeric cell and expect lost digits to be recovered.
All algebraic values are dimensionless; counts and indices use the units below.

Ranges flatten in row order. A Pauli range is `n, phase, x words, z words`:
`n` is 1 to 16384 qubits, `phase` is 0 to 3 for `i^phase`, and each of x and z
has `ceil(n/64)` words. Qubit 0 is the lowest bit; `(x,z)=(1,1)` means Y.
A tableau range is `n, bit words, sign words`, with `4*n*ceil(n/64)` bit words
and `ceil(2*n/64)` sign words. Rows describe X generators first, then Z generators.
Unused padding bits must be zero. Related Pauli and tableau inputs need equal n.

Gate ranges contain triples `kind,a,b`, in time order: 0 H, 1 S, 2 SDag, 3 X,
4 Y, 5 Z, 6 CX, 7 CZ, 8 SWAP. Indices count qubits from 0 to n-1. Two-qubit
indices differ; b is 0 for single-qubit gates. Other gate kinds have dedicated
functions but cannot appear in these triples. Storage arguments are capacity
ranges, not cells that the function mutates. Output arrays spill into new cells;
leave the spill area empty. Writer argument w is initial text, usually `""`.

Every callable id in `excel/generated/functions.json` appears below. Arguments
are positional. Rust function names refer to the core operations; Excel adapters
supply caller storage and convert records to ranges.

| Excel name | Arguments (units and ranges) | Rust function |
|---|---|---|
| `PAULI.WORDS` | `n`: Bit count, integer 0 to 16777216 (wrapper limit); zero is accepted. | `words` |
| `PAULI.WEIGHT` | `p`: Pauli range: n (1 to 16384 qubits), phase (0 to 3), x words, z words; wide words as digit text. | `weight` |
| `PAULI.SUPPORT` | `p`: Pauli range: n (1 to 16384 qubits), phase (0 to 3), x words, z words; wide words as digit text. | `support` |
| `PAULI.PRODUCT` | `a`: Pauli range: n (1 to 16384 qubits), phase (0 to 3), x words, z words; wide words as digit text.; `b`: Pauli range with the same qubit count as a.; `out`: Pauli range with the same qubit count as a; previous contents are replaced in the result. | `product` |
| `PAULI.SYMPLECTIC_INNER_PRODUCT` | `a`: Pauli range: n in 1 to 16384 qubits, phase 0 to 3, x words, z words; wide words as digit text.; `b`: Pauli range with the same qubit count as a. | `symplectic_inner_product` |
| `PAULI.COMMUTES` | `a`: Pauli range: n in 1 to 16384 qubits, phase 0 to 3, x words, z words; wide words as digit text.; `b`: Pauli range with the same qubit count as a. | `commutes` |
| `PAULI.TABLEAU_BITS_LEN` | `n`: Qubit count, integer 1 to 16384. | `tableau_bits_len` |
| `PAULI.TABLEAU_SIGNS_LEN` | `n`: Qubit count, integer 1 to 16384. | `tableau_signs_len` |
| `PAULI.IS_SYMPLECTIC` | `n`: Qubit count, integer 1 to 16384.; `bits`: Exactly 4*n*ceil(n/64) unsigned 64-bit words, row by row. | `is_symplectic` |
| `PAULI.APPLY_H` | `t`: Tableau range: n in 1 to 16384 qubits, bits (4*n*ceil(n/64) words), signs (ceil(2*n/64) words); wide words as digit text.; `q`: Zero-based qubit index, integer 0 to n-1. | `apply_h` |
| `PAULI.APPLY_S` | `t`: Tableau range: n in 1 to 16384 qubits, bits (4*n*ceil(n/64) words), signs (ceil(2*n/64) words); wide words as digit text.; `q`: Zero-based qubit index, integer 0 to n-1. | `apply_s` |
| `PAULI.APPLY_S_DAG` | `t`: Tableau range: n in 1 to 16384 qubits, bits (4*n*ceil(n/64) words), signs (ceil(2*n/64) words); wide words as digit text.; `q`: Zero-based qubit index, integer 0 to n-1. | `apply_s_dag` |
| `PAULI.APPLY_X` | `t`: Tableau range: n in 1 to 16384 qubits, bits (4*n*ceil(n/64) words), signs (ceil(2*n/64) words); wide words as digit text.; `q`: Zero-based qubit index, integer 0 to n-1. | `apply_x` |
| `PAULI.APPLY_Y` | `t`: Tableau range: n in 1 to 16384 qubits, bits (4*n*ceil(n/64) words), signs (ceil(2*n/64) words); wide words as digit text.; `q`: Zero-based qubit index, integer 0 to n-1. | `apply_y` |
| `PAULI.APPLY_Z` | `t`: Tableau range: n in 1 to 16384 qubits, bits (4*n*ceil(n/64) words), signs (ceil(2*n/64) words); wide words as digit text.; `q`: Zero-based qubit index, integer 0 to n-1. | `apply_z` |
| `PAULI.APPLY_SQRT_X` | `t`: Tableau range: n in 1 to 16384 qubits, bits (4*n*ceil(n/64) words), signs (ceil(2*n/64) words); wide words as digit text.; `q`: Zero-based qubit index, integer 0 to n-1. | `apply_sqrt_x` |
| `PAULI.APPLY_SQRT_X_DAG` | `t`: Tableau range: n in 1 to 16384 qubits, bits (4*n*ceil(n/64) words), signs (ceil(2*n/64) words); wide words as digit text.; `q`: Zero-based qubit index, integer 0 to n-1. | `apply_sqrt_x_dag` |
| `PAULI.APPLY_SQRT_Y` | `t`: Tableau range: n in 1 to 16384 qubits, bits (4*n*ceil(n/64) words), signs (ceil(2*n/64) words); wide words as digit text.; `q`: Zero-based qubit index, integer 0 to n-1. | `apply_sqrt_y` |
| `PAULI.APPLY_SQRT_Y_DAG` | `t`: Tableau range: n in 1 to 16384 qubits, bits (4*n*ceil(n/64) words), signs (ceil(2*n/64) words); wide words as digit text.; `q`: Zero-based qubit index, integer 0 to n-1. | `apply_sqrt_y_dag` |
| `PAULI.CONJUGATE` | `t`: Tableau range: n in 1 to 16384 qubits, bits (4*n*ceil(n/64) words), signs (ceil(2*n/64) words); wide words as digit text.; `p`: Pauli range: n in 1 to 16384 qubits, phase 0 to 3, x words, z words; wide words as digit text.; `out`: Pauli range with the same qubit count as t; replaced in the result. | `conjugate` |
| `PAULI.CONJUGATE_INVERSE` | `t`: Tableau range: n in 1 to 16384 qubits, bits (4*n*ceil(n/64) words), signs (ceil(2*n/64) words); wide words as digit text.; `p`: Pauli range: n in 1 to 16384 qubits, phase 0 to 3, x words, z words; wide words as digit text.; `out`: Pauli range with the same qubit count as t; replaced in the result.; `work`: Scratch range of at least 2*ceil(n/64) unsigned 64-bit words. | `conjugate_inverse` |
| `PAULI.COMPOSE` | `first`: Tableau range: n in 1 to 16384 qubits, bits (4*n*ceil(n/64) words), signs (ceil(2*n/64) words); wide words as digit text.; `second`: Tableau range with the same qubit count as first.; `out`: Tableau range with the same qubit count as first; replaced in the result. | `compose` |
| `PAULI.INVERSE` | `t`: Tableau range: n in 1 to 16384 qubits, bits (4*n*ceil(n/64) words), signs (ceil(2*n/64) words); wide words as digit text.; `out`: Tableau range with the same qubit count as t; replaced in the result. | `inverse` |
| `PAULI.PARSE_TABLEAU` | `s`: Text with 2*n rows of n letters I, X, Y, Z; n in 1 to 16384 qubits.; `bits`: Bit-storage range of at least 4*n*ceil(n/64) unsigned 64-bit words.; `signs`: Sign-storage range of at least ceil(2*n/64) unsigned 64-bit words. | `parse_tableau` |
| `PAULI.PARSE_PAULI` | `s`: Signed letters I, X, Y, Z, qubit 0 first; 1 to 16384 qubits.; `x`: X-storage range of at least ceil(n/64) unsigned 64-bit words.; `z`: Z-storage range of at least ceil(n/64) unsigned 64-bit words. | `parse_pauli` |
| `PAULI.PARSE_PAULI_SPARSE` | `s`: Signed sparse indexed letters, for example +X0*Z2.; `n`: Qubit count, integer 1 to 16384.; `x`: X-storage range of at least ceil(n/64) unsigned 64-bit words.; `z`: Z-storage range of at least ceil(n/64) unsigned 64-bit words. | `parse_pauli_sparse` |
| `PAULI.WRITE_TABLEAU` | `t`: Tableau range: n in 1 to 16384 qubits, bits (4*n*ceil(n/64) words), signs (ceil(2*n/64) words); wide words as digit text.; `w`: Initial text of the writer; empty text starts a new result. | `write_tableau` |
| `PAULI.WRITE_PAULI` | `p`: Pauli range: n in 1 to 16384 qubits, phase 0 to 3, x words, z words; wide words as digit text.; `w`: Initial text of the writer; empty text starts a new result. | `write_pauli` |
| `PAULI.WRITE_PAULI_SPARSE` | `p`: Pauli range: n in 1 to 16384 qubits, phase 0 to 3, x words, z words; wide words as digit text.; `w`: Initial text of the writer; empty text starts a new result. | `write_pauli_sparse` |
| `PAULI.APPLY_CX` | `t`: Tableau range: n (1 to 16384 qubits), bit words, sign words; wide words as digit text.; `control`: Qubit index, integer 0 to n-1.; `target`: Qubit index, integer 0 to n-1, different from control. | `apply_cx` |
| `PAULI.APPLY_CZ` | `t`: Tableau range: n (1 to 16384 qubits), bit words, sign words; wide words as digit text.; `a`: Qubit index, integer 0 to n-1.; `b`: Qubit index, integer 0 to n-1, different from a. | `apply_cz` |
| `PAULI.APPLY_SWAP` | `t`: Tableau range: n (1 to 16384 qubits), bit words, sign words; wide words as digit text.; `a`: Qubit index, integer 0 to n-1.; `b`: Qubit index, integer 0 to n-1, different from a. | `apply_swap` |
| `PAULI.APPLY_CY` | `t`: Tableau range: n (1 to 16384 qubits), bit words, sign words; wide words as digit text.; `control`: Qubit index, integer 0 to n-1.; `target`: Qubit index, integer 0 to n-1, different from control. | `apply_cy` |
| `PAULI.APPLY_ISWAP` | `t`: Tableau range: n (1 to 16384 qubits), bit words, sign words; wide words as digit text.; `a`: Qubit index, integer 0 to n-1.; `b`: Qubit index, integer 0 to n-1, different from a. | `apply_iswap` |
| `PAULI.APPLY_ISWAP_DAG` | `t`: Tableau range: n (1 to 16384 qubits), bit words, sign words; wide words as digit text.; `a`: Qubit index, integer 0 to n-1.; `b`: Qubit index, integer 0 to n-1, different from a. | `apply_iswap_dag` |
| `PAULI.APPLY_SQRT_XX` | `t`: Tableau range: n (1 to 16384 qubits), bit words, sign words; wide words as digit text.; `a`: Qubit index, integer 0 to n-1.; `b`: Qubit index, integer 0 to n-1, different from a. | `apply_sqrt_xx` |
| `PAULI.APPLY_SQRT_XX_DAG` | `t`: Tableau range: n (1 to 16384 qubits), bit words, sign words; wide words as digit text.; `a`: Qubit index, integer 0 to n-1.; `b`: Qubit index, integer 0 to n-1, different from a. | `apply_sqrt_xx_dag` |
| `PAULI.APPLY_SQRT_YY` | `t`: Tableau range: n (1 to 16384 qubits), bit words, sign words; wide words as digit text.; `a`: Qubit index, integer 0 to n-1.; `b`: Qubit index, integer 0 to n-1, different from a. | `apply_sqrt_yy` |
| `PAULI.APPLY_SQRT_YY_DAG` | `t`: Tableau range: n (1 to 16384 qubits), bit words, sign words; wide words as digit text.; `a`: Qubit index, integer 0 to n-1.; `b`: Qubit index, integer 0 to n-1, different from a. | `apply_sqrt_yy_dag` |
| `PAULI.APPLY_SQRT_ZZ` | `t`: Tableau range: n (1 to 16384 qubits), bit words, sign words; wide words as digit text.; `a`: Qubit index, integer 0 to n-1.; `b`: Qubit index, integer 0 to n-1, different from a. | `apply_sqrt_zz` |
| `PAULI.APPLY_SQRT_ZZ_DAG` | `t`: Tableau range: n (1 to 16384 qubits), bit words, sign words; wide words as digit text.; `a`: Qubit index, integer 0 to n-1.; `b`: Qubit index, integer 0 to n-1, different from a. | `apply_sqrt_zz_dag` |
| `PAULI.PARSE_PAULI_REVERSED` | `s`: Signed IXYZ letters for 1 to 16384 qubits, qubit zero last.; `x`: X-storage range, at least ceil(n/64) unsigned 64-bit words.; `z`: Z-storage range, at least ceil(n/64) unsigned 64-bit words. | `parse_pauli_reversed` |
| `PAULI.WRITE_PAULI_REVERSED` | `p`: Pauli range: n (1 to 16384 qubits), phase (0 to 3), x words, z words; wide words as digit text.; `w`: Initial writer text, empty to start a new result. | `write_pauli_reversed` |
| `PAULI.APPLY_GATE` | `t`: Tableau range: n (1 to 16384 qubits), bit words, sign words; wide words as digit text.; `gate`: Gate triples row by row: kind 0 H, 1 S, 2 SDag, 3 X, 4 Y, 5 Z, 6 CX, 7 CZ, 8 SWAP; indices 0 to n-1, distinct for two-qubit gates; b=0 for single-qubit gates. Exactly one triple. | `apply_gate` |
| `PAULI.APPLY_CIRCUIT` | `t`: Tableau range: n (1 to 16384 qubits), bit words, sign words; wide words as digit text.; `gates`: Gate triples row by row: kind 0 H, 1 S, 2 SDag, 3 X, 4 Y, 5 Z, 6 CX, 7 CZ, 8 SWAP; indices 0 to n-1, distinct for two-qubit gates; b=0 for single-qubit gates. | `apply_circuit` |
| `PAULI.INVERT_CIRCUIT` | `n`: Qubit count, integer 1 to 16384.; `gates`: Gate triples row by row: kind 0 H, 1 S, 2 SDag, 3 X, 4 Y, 5 Z, 6 CX, 7 CZ, 8 SWAP; indices 0 to n-1, distinct for two-qubit gates; b=0 for single-qubit gates.; `out`: Output gate triples, exactly as many as gates. | `invert_circuit` |
| `PAULI.CANCEL_INVERSE_PAIRS` | `n`: Qubit count, integer 1 to 16384.; `gates`: Gate triples row by row: kind 0 H, 1 S, 2 SDag, 3 X, 4 Y, 5 Z, 6 CX, 7 CZ, 8 SWAP; indices 0 to n-1, distinct for two-qubit gates; b=0 for single-qubit gates. | `cancel_inverse_pairs` |
| `PAULI.PROPAGATE_PAULI` | `gates`: Gate triples row by row: kind 0 H, 1 S, 2 SDag, 3 X, 4 Y, 5 Z, 6 CX, 7 CZ, 8 SWAP; indices 0 to n-1, distinct for two-qubit gates; b=0 for single-qubit gates.; `p`: Pauli range: n (1 to 16384 qubits), phase (0 to 3), x words, z words; wide words as digit text. | `propagate_pauli` |
| `PAULI.PROPAGATE_PAULI_BACK` | `gates`: Gate triples row by row: kind 0 H, 1 S, 2 SDag, 3 X, 4 Y, 5 Z, 6 CX, 7 CZ, 8 SWAP; indices 0 to n-1, distinct for two-qubit gates; b=0 for single-qubit gates.; `p`: Pauli range: n (1 to 16384 qubits), phase (0 to 3), x words, z words; wide words as digit text. | `propagate_pauli_back` |
| `PAULI.SYNTHESIS_BOUND` | `n`: Qubit count, integer 1 to 16384. | `synthesis_bound` |
| `PAULI.PAULI_TO_Z_BOUND` | `n`: Qubit count, integer 1 to 16384. | `pauli_to_z_bound` |
| `PAULI.SYNTHESIZE` | `t`: Tableau range: n (1 to 16384 qubits), bit words, sign words; wide words as digit text.; `work`: Scratch tableau range with the same qubit count as t.; `gates`: Gate triples row by row: kind 0 H, 1 S, 2 SDag, 3 X, 4 Y, 5 Z, 6 CX, 7 CZ, 8 SWAP; indices 0 to n-1, distinct for two-qubit gates; b=0 for single-qubit gates. Storage for at least synthesis_bound(n) triples. | `synthesize` |
| `PAULI.PAULI_TO_Z_CIRCUIT` | `p`: Pauli range: n (1 to 16384 qubits), phase (0 to 3), x words, z words; wide words as digit text. Phase must be 0 or 2, weight positive.; `gates`: Gate triples row by row: kind 0 H, 1 S, 2 SDag, 3 X, 4 Y, 5 Z, 6 CX, 7 CZ, 8 SWAP; indices 0 to n-1, distinct for two-qubit gates; b=0 for single-qubit gates. Storage for at least 3*weight(p) triples. | `pauli_to_z_circuit` |

The callback functions `random_clifford`, `random_pauli`, and
`random_pauli_nonidentity` have no Excel form. Excel formulas cannot supply their
random-word callbacks. The reserved ABI members `identity`, `letter`, `set_letter`,
`tableau_identity`, and `tableau_row` are also absent from the generated metadata
and runtime registration. Use parsers to construct supported input records.

## Errors

| Failure | Cell |
|---|---|
| Invalid input (including integer/range validation), or code `no_value` | `#NUM!` |
| Size mismatch, parse failure, insufficient buffer, nonsymplectic tableau, bad ABI call, or another Pauli error | `#VALUE!` |

The runtime constructs `CustomFunctions.Error` with the mapped Excel code and
the original Pauli error message. Hover over an error cell to read that message,
including its input field and reason when present. `#N/A` is available in the
runtime error factory but no current Pauli error maps to it. Unexpected JavaScript
errors are rethrown; they do not use this Pauli mapping.

## How it works

`excel/src/functions.html` is the shared runtime page. It loads Office.js and
`register.js`. After `Office.onReady`, the runtime fetches `pauli.wasm`, calls
`load`, installs the module with `setEngine`, sets the Office error factory, and
associates each id with its TypeScript function through `CustomFunctions.associate`.
The manifest uses a long-lived shared runtime and namespace `PAULI`.

`excel/tools/addin.mjs` generates `excel/generated/functions.json` from the JSDoc
in `excel/src/`. The metadata gives Excel names, parameter descriptions, and
result shapes. Reserved ABI members are excluded. `functions-json --check`
compares the checked-in JSON with the generated content without changing it.

The adapters call `wasm/js/pauli.js`, which marshals records into the wasm ABI.
Rust supplies the exact integer and bit operations through the wasm and C
wrappers. The add-in has no runtime package dependency; Office.js is loaded by
the host page. The build rewrites TypeScript imports to JavaScript and copies the
wrapper, metadata, manifest, runtime page, and available wasm module into the
output tree, preserving relative paths.

## Build and sideload

Owner steps (not run by the gate):

1. Install Node 22 with type stripping support, Rust, the wasm target, and the
   host JavaScript tools listed below. Install the target once with
   `rustup target add wasm32-unknown-unknown`.
2. From the repository root, build the module and stage it at the path the
   add-in builder expects:

   ```sh
   nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-pauli-wasm --target wasm32-unknown-unknown
   mkdir -p target/wasm
   cp target/wasm32-unknown-unknown/release/ricemath_pauli_wasm.wasm target/wasm/pauli.wasm
   node excel/tools/addin.mjs build target/excel/dist
   ```

3. Serve `target/excel/dist` over HTTPS on `localhost:3000`, using a locally
   trusted certificate. Keep its directory structure. The manifest URLs are
   sideload placeholders, not a deployed service. They point to
   `https://localhost:3000/excel/src/functions.html`,
   `https://localhost:3000/excel/src/register.js`, and
   `https://localhost:3000/excel/generated/functions.json`. The wasm file is
   beside the runtime page at `excel/src/pauli.wasm`.
4. In an Excel host that supports custom functions and SharedRuntime, use
   **Insert > Add-ins > Upload My Add-in** and select
   `target/excel/dist/excel/manifest.xml`. Availability depends on the host and
   its sideload policy. Enter `=PAULI.WORDS(70)` to check loading.
5. The online `office-addin-manifest validate target/excel/dist/excel/manifest.xml`
   command is an owner check, using the separately installed manifest validator.
   The gate performs only the repository offline manifest check. No gate step
   serves HTTPS, opens Excel, uploads an add-in, or publishes anything.

## Lint and tests

The owner installs host tools outside the repository:

```sh
npm install --prefix ~/.local/share/ricemath-js-tools typescript eslint typescript-eslint prettier @types/node
export PATH="$HOME/.local/share/ricemath-js-tools/node_modules/.bin:$PATH"
```

`RICEMATH_JS_TOOLS` may select a different host tool prefix. No `npm install`
runs in the gate. TypeScript stays erasable; the Excel package is private.
Any lint exception must use `// eslint-disable-next-line <rule> -- <reason>`.
The new example and tests need no exceptions.

Run `nice -n 10 tools/gate.sh` from the repository root. The Excel steps check:

- `node excel/tools/addin.mjs functions-json --check` for JSDoc/JSON parity.
- `tsc -p excel/tsconfig.json --noEmit`, then strict, erasable Node test types.
- ESLint with `excel/eslint.config.mjs` and zero warnings on src and tests;
  `prettier --config excel/package.json --check excel` on the whole add-in tree.
- `node excel/tools/addin.mjs check-manifest` for offline manifest structure,
  namespace, version, resource references, and local asset paths.
- Every `excel/tests/*.test.ts` under Node against the built wasm module and
  native fixture results, without Excel. Coverage includes fixture replay,
  dispatch and errors, runtime association, build output, and this document.
- `node excel/tools/addin.mjs build target/excel/dist` for the staged add-in.

Missing host tools or wasm target produce explicit `SKIPPED:` lines. A successful
full gate exits 0 and ends with `GATE GREEN`. The gate also checks the Rust core
and the other language bindings.

After the gate builds `target/wasm/pauli.wasm`, run only the document tests with:

```sh
RICEMATH_PAULI_WASM="$PWD/target/wasm/pauli.wasm" node --experimental-strip-types --test excel/tests/docs.test.ts
```

The tests compare the example output line by line, report the first changed line,
compare the source block byte for byte, and check every metadata id and section.
Each new test has a ten-second timeout; no Excel instance or network is required.

## Example

`excel/examples/example.ts` loads its first argument with `load`, then calls
`setEngine`. Run it from the repository root:

```sh
node --experimental-strip-types excel/examples/example.ts target/wasm/pauli.wasm
```

The first five formulas cover storage, Pauli weight, tableau storage, synthesis,
and text conversion. The last two show error cells with their hover messages.
Numeric results print 12 significant digits. These formulas use English Excel
separators and array constants; other locales may use different separators.

<!-- expected output of excel/examples/example.ts -->
```text
Formula | Result
=PAULI.WORDS(70) | 2.00000000000
=PAULI.WEIGHT({3,0,3,6}) | 3.00000000000
=PAULI.TABLEAU_BITS_LEN(3) | 12.0000000000
=PAULI.SYNTHESIS_BOUND(3) | 33.0000000000
=PAULI.WRITE_PAULI(PAULI.PARSE_PAULI("-XYZ",{0},{0}),"") | -XYZ
=PAULI.WORDS(-1) | #NUM!: invalid_input (n): invalid integer or Pauli range
=PAULI.PARSE_PAULI("?",{0},{0}) | #VALUE!: parse: a Pauli string starts with a sign or a letter I, X, Y or Z
```

```ts
import { readFile } from "node:fs/promises";
import { load } from "../../wasm/js/pauli.js";
import { setEngine } from "../src/engine.ts";
import * as f from "../src/functions.ts";

const modulePath = process.argv[2];
if (!modulePath) throw new Error("Usage: node excel/examples/example.ts <module.wasm>");
setEngine(await load(await readFile(modulePath)));

function show(formula: string, calculate: () => number | string): void {
  try {
    const value = calculate();
    console.log(`${formula} | ${typeof value === "number" ? value.toPrecision(12) : value}`);
  } catch (error: unknown) {
    if (!(error instanceof Error)) throw error;
    console.log(`${formula} | ${error.message}`);
  }
}

console.log("Formula | Result");
show("=PAULI.WORDS(70)", (): number => f.words(70));
show("=PAULI.WEIGHT({3,0,3,6})", (): number => f.weight([[3, 0, 3, 6]]));
show("=PAULI.TABLEAU_BITS_LEN(3)", (): number => f.tableau_bits_len(3));
show("=PAULI.SYNTHESIS_BOUND(3)", (): number => f.synthesis_bound(3));
show('=PAULI.WRITE_PAULI(PAULI.PARSE_PAULI("-XYZ",{0},{0}),"")', (): string =>
  f.write_pauli(f.parse_pauli("-XYZ", [[0]], [[0]]), ""),
);
show("=PAULI.WORDS(-1)", (): number => f.words(-1));
show('=PAULI.PARSE_PAULI("?",{0},{0})', (): string =>
  JSON.stringify(f.parse_pauli("?", [[0]], [[0]])),
);
```
