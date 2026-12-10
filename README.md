# ricemath-pauli

This Rust crate calculates exact Pauli string products, commutation and Clifford tableaux.
It is for Rust programmers who do quantum information work.
It uses the binary symplectic representation, Clifford elimination and symplectic Gram-Schmidt sampling.

- `no_std` without default features.
- No allocation: you supply all storage.
- No unsafe code.
- No dependencies.
- No `f32` or `f64` API: results use bits and integers, with exact phases and no tolerance.

## Install

```sh
cargo add ricemath-pauli
```

Or add this line below `[dependencies]` in `Cargo.toml`:

```toml
ricemath-pauli = "0.1"
```

For `no_std`, set `default-features = false` on the dependency.

## Example

This example multiplies `XYZ` by `ZZI` to get `YXZ`. Qubit 0 is the lowest bit.
You can run the body in a function that returns `Result<(), ricemath_pauli::Error>`.

```rust
use ricemath_pauli::{Pauli, Phase, commutes, product};
let a = Pauli::new(3, Phase::ONE, [0b011u64], [0b110u64])?;
let b = Pauli::new(3, Phase::ONE, [0u64], [0b011u64])?;
assert_eq!(commutes(&a, &b), Ok(true));
let mut out = Pauli::identity(3, [0u64], [0u64])?;
product(&a, &b, &mut out)?;
assert_eq!(out.phase(), Phase::ONE);
assert_eq!(out.x(), &[0b011]);
assert_eq!(out.z(), &[0b101]);
Ok::<(), ricemath_pauli::Error>(())
```

## What you can calculate

- [Multiply Pauli strings and test commutation](docs/guide/multiply-pauli-strings.md): exact phases, symplectic inner products, weight and support.
- [Parse and write Pauli strings and Clifford tableaux](docs/guide/parse-pauli-strings-and-clifford-tableaux.md): text such as `+iXYZI` and `+Z,+X`.
- [Apply Clifford gates and circuits](docs/guide/apply-clifford-gates-and-circuits.md): H, S, S adjoint, X, Y, Z, CX (CNOT), CZ and SWAP.
- [Conjugate Pauli strings and compose Clifford tableaux](docs/guide/conjugate-pauli-strings-and-compose-clifford-tableaux.md): conjugation, composition and inverse.
- [Synthesize Clifford circuits](docs/guide/synthesize-clifford-circuits.md): elimination gives a gate list with a proved gate bound.
- [Sample uniform random Clifford tableaux](docs/guide/sample-uniform-random-clifford-tableaux.md): symplectic Gram-Schmidt with your random word source.

The [guide index](docs/guide/index.md) has a “Which function do I need?” map.
The function index below covers the crate-root API.

## Find a function

This index follows the free-function re-exports in [src/lib.rs](src/lib.rs).
Algebraic results are dimensionless. Sizes count qubits, gates, bits or `u64` words.
Text positions count bytes.
For a mutating function, `()` means success. The result is then in your storage.

| Function | Returns / output (units) | Main inputs (units) | Note |
|---|---|---|---|
| `apply_circuit` | `Result<()>`; updated tableau (dimensionless) | Tableau; gates in time order | Checks the whole list before mutation. |
| `apply_gate` | `Result<()>`; updated tableau (dimensionless) | Tableau; one `Gate`; indices (qubits) | Gate runs after the tableau operation. |
| `compose` | `Result<()>`; output tableau (dimensionless) | First, second and output tableaux | Computes `second * first`. |
| `conjugate` | `Result<()>`; output Pauli (dimensionless) | Tableau of C; Pauli P; output | Computes `C P C^dagger`, with phase. |
| `inverse` | `Result<()>`; inverse tableau (dimensionless) | Input and output tableaux | Represents the inverse Clifford up to global phase. |
| `commutes` | `Result<bool>` (dimensionless) | Two Pauli strings | True when their products commute. |
| `product` | `Result<()>`; output Pauli (dimensionless) | Two Pauli strings; output | Ordered product `a b`, including exact phase. |
| `support` | `Support` iterator (qubit indices) | Pauli string | Nonidentity positions in rising order. |
| `symplectic_inner_product` | `Result<u8>` (bit) | Two Pauli strings | 0 for commuting, 1 for anticommuting. |
| `weight` | `usize` (qubits) | Pauli string | Counts nonidentity letters. |
| `words` | `usize` (`u64` words) | `n` (bits) | `ceil(n / 64)`; accepts any `usize`. |
| `random_clifford` | `Result<()>`; sampled tableau (dimensionless) | Output tableau; `FnMut() -> u64` word source | Uniform when words are independent and uniform. |
| `apply_h` | `Result<()>`; updated tableau (dimensionless) | Tableau; q (qubit index) | Hadamard: exchanges X and Z, negates Y. |
| `apply_s` | `Result<()>`; updated tableau (dimensionless) | Tableau; q (qubit index) | Phase gate: X maps to Y. |
| `apply_s_dag` | `Result<()>`; updated tableau (dimensionless) | Tableau; q (qubit index) | Adjoint phase gate: X maps to -Y. |
| `apply_x` | `Result<()>`; updated tableau (dimensionless) | Tableau; q (qubit index) | Pauli X conjugation. |
| `apply_y` | `Result<()>`; updated tableau (dimensionless) | Tableau; q (qubit index) | Pauli Y conjugation. |
| `apply_z` | `Result<()>`; updated tableau (dimensionless) | Tableau; q (qubit index) | Pauli Z conjugation. |
| `synthesis_bound` | `Result<usize>` (gates) | n (qubits) | Bound `(5 n^2 + 7 n) / 2` for elimination. |
| `synthesize` | `Result<usize>` (gates written) | Tableau; work tableau; gate buffer | Output gate prefix rebuilds the input from identity. |
| `is_symplectic` | `Result<bool>` (dimensionless) | n (qubits); tableau bits (`u64` words) | Checks a symplectic basis without signs. |
| `tableau_bits_len` | `Result<usize>` (`u64` words) | n (qubits) | `4 n words(n)` words for all row bits. |
| `tableau_signs_len` | `Result<usize>` (`u64` words) | n (qubits) | `words(2 n)` words for row signs. |
| `parse_tableau` | `Result<Tableau>` (dimensionless) | Text; bit and sign buffers (`u64` words) | Parses comma-separated Hermitian rows. |
| `write_tableau` | `core::fmt::Result`; text (characters) | Tableau; `core::fmt::Write` sink | Writes signed rows separated by commas. |
| `parse_pauli` | `Result<Pauli>` (dimensionless) | Text; x and z buffers (`u64` words) | Parses optional phase and uppercase I, X, Y, Z. |
| `write_pauli` | `core::fmt::Result`; text (characters) | Pauli; `core::fmt::Write` sink | Writes phase and letters, qubit 0 first. |
| `apply_cx` | `Result<()>`; updated tableau (dimensionless) | Tableau; control, target (qubit indices) | Controlled X, also called CNOT. |
| `apply_cz` | `Result<()>`; updated tableau (dimensionless) | Tableau; a, b (qubit indices) | Controlled Z. |
| `apply_swap` | `Result<()>`; updated tableau (dimensionless) | Tableau; a, b (qubit indices) | Exchanges two qubits. |

Construct values with `Pauli::new`, `Pauli::identity`, `Tableau::new` or `Tableau::identity`.
`Pauli::letter` gives letters. `Tableau::row` gives generator images.
The root also exports `Letter`, `Phase`, `Support`, `Gate`, `Error`, `MAX_QUBITS` and `VERSION`.
The `single` module has the square-root X and Y gates and their adjoints.
The crate root does not re-export them as free functions.

## Handle errors and choose storage

Pauli strings and tableaux support 1 through `MAX_QUBITS = 16384` qubits.
A Pauli uses exactly `words(n)` words in each of x and z. Clear the unused bits.
Its phase is `i^k`, with k modulo 4. `(x, z) = (1, 1)` means Y = `i X Z`.
A tableau stores the images of X generators first, then Z generators. Sign bits are separate.
`Tableau::new` checks that these rows form a symplectic basis.

`Result<T>` in the index means `Result<T, Error>`.
`Error` is non-exhaustive and implements `Display` and `core::error::Error`.
It has these variants:

| Error | When it occurs |
|---|---|
| `InvalidInput` | Invalid qubit count or index, equal indices for a two-qubit gate, or set padding bits in constructors / the symplectic check. `random_clifford` also rejects a source after 1000 failed draws for one row and resets output to identity. |
| `SizeMismatch` | Constructors or `is_symplectic` receive storage of the wrong length; Pauli products / commutation checks, conjugation, composition or inverse receive incompatible qubit counts; synthesis work has another qubit count. |
| `NotSymplectic` | `Tableau::new` or `parse_tableau` receives rows that are not a symplectic basis. `is_symplectic` instead returns `Ok(false)` for such rows. |
| `Parse` | `parse_pauli` or `parse_tableau` receives invalid text; position is a byte offset. |
| `BufferTooSmall` | Parse buffers are too short, or synthesis has fewer than `synthesis_bound(n)` gate slots. |

Text parsers check syntax, qubit count and buffer lengths in that order.
Then `parse_tableau` checks symplectic validity. If that check fails, it has already written its buffers.
Writers return the `core::fmt::Error` of the sink, not the `Error` of the crate.
Gate and circuit functions check inputs before they change the tableau.

The crate has no floating-point number types.
You supply storage and formatting sinks.
For random sampling, you also supply independent uniform `u64` words.

## Check accuracy and validation

[Validation counts](docs/validation-report.json) record checks per function. They are not independent error estimates.
`product` has 666 fixture rows and 3 error rows. `is_symplectic` has 12256 rows.
Route M is a separate GF(2) model.
Route O uses dense numpy matrices, up to 4 qubits. Route S uses exact sympy matrices or product tables.
Routes O and S cross-check M where available. Larger cases use M, as [PLAN.md](PLAN.md) specifies.
Route P tests group laws, inverse laws and synthesis rebuilds.
The report records 12112 synthesis rows.
Fixture comparisons use exact equality, with no floating-point tolerance.
Uniformity checks record 24000 samples at 1 qubit (chi-squared 25).
They record 1152000 samples at 2 qubits (chi-squared 11304).
These are statistical checks, not numerical accuracy bounds.
No comparison with another stabilizer package or speed measurement is recorded.
See [platform limits](docs/platforms.md) for build coverage.

## Other languages

### Python

The repository of this crate also contains a binding over the C library for Python. It is in `python/pyrmathpauli/`.
The package calls the C library through `ctypes` and uses only the Python standard library. It returns the words of the Rust result and raises `PauliError` classes for error codes.
The PyPI package is `pyrmathpauli`: platform wheels with the C library inside (`pip install pyrmathpauli`, then `import pyrmathpauli`).
Status: partial. See [docs/python.md](docs/python.md).

### C

The repository of this crate also contains a binding over the C library for C.
Status: complete, not yet published. See [docs/c-api.md](docs/c-api.md).

### WebAssembly and JavaScript

The repository of this crate also contains a complete port for WebAssembly and JavaScript.
The npm package is `@ricemath/pauli` (`npm install @ricemath/pauli`, then `import { load } from '@ricemath/pauli'`). It needs Node 22 or later.
Status: complete, not yet published. See [docs/wasm.md](docs/wasm.md).

### Go

The repository of this crate also contains a complete port for Go.
Status: complete, not yet published. See [docs/go.md](docs/go.md).

### Perl

The repository of this crate also contains a binding over the C library for Perl. It is in `perl/` and calls the C library with FFI::Platypus.
Status: complete, not yet published. See [docs/perl.md](docs/perl.md).

### Excel (Office add-in)

The repository of this crate also contains a binding over the WebAssembly module for Excel as an Office add-in.
Status: partial. See [docs/excel.md](docs/excel.md).

### Excel (XLL add-in)

The repository of this crate also contains a binding over the C library for Excel as an XLL add-in. It has no random sampling functions.
Status: partial. See [docs/excel-xll.md](docs/excel-xll.md).

### MATLAB and Octave

The repository of this crate also contains a binding over the C library for MATLAB and Octave. The functions `ricemath.pauli` call the C library through a MEX gateway.
Status: complete, not yet published. See [docs/matlab.md](docs/matlab.md).

## Citations and licence

[PROVENANCE.md](PROVENANCE.md) and [the specs](spec/) record the sources and read states.
No source text was read for the formulas; each citation below has `read: none`.

- Aaronson, S. and Gottesman, D. (2004), *Improved simulation of stabilizer circuits*: named for the tableau method; locator `missing`.
- Bravyi, S. and Maslov, D. (2021), *Hadamard-free circuits expose the structure of the Clifford group*: related reference; its method is not used; locator `missing`.
- Koenig, R. and Smolin, J. A. (2014), *How to efficiently select an arbitrary Clifford group element*: related reference; locator `missing`.
- numpy 2.3.5 (BSD-3-Clause) and sympy 1.14.0 (BSD-3-Clause): oracle values only; locator recorded as “route values only; source not read”.

Synthesis uses the elimination method of PLAN.md D9; sampling uses the symplectic Gram-Schmidt method of D10.
Stim (Apache-2.0) is named in the plan as a reference, with no code read or copied and no validation comparison.

Licence: `MIT OR Apache-2.0`, as declared in [Cargo.toml](Cargo.toml). Copyright Kevin J. Rice.
