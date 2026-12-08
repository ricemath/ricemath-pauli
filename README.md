# ricemath-pauli

Compute exact Pauli string products and Clifford tableaux in Rust for quantum information work, using the binary symplectic representation, Clifford elimination and symplectic Gram-Schmidt sampling.

A pure Go port of every function is in `go/` (package `pauli`, standard library only); see [docs/go.md](docs/go.md).

## What you can compute

- [Multiply Pauli strings and test commutation](docs/guide/multiply-pauli-strings.md): exact phases, symplectic inner products, weight and support.
- [Parse and write Pauli strings and Clifford tableaux](docs/guide/parse-pauli-strings-and-clifford-tableaux.md): text such as `+iXYZI` and `+Z,+X`.
- [Apply Clifford gates and circuits](docs/guide/apply-clifford-gates-and-circuits.md): H, S, S adjoint, X, Y, Z, CX (CNOT), CZ and SWAP.
- [Conjugate Pauli strings and compose Clifford tableaux](docs/guide/conjugate-pauli-strings-and-compose-clifford-tableaux.md): conjugation, composition and inverse.
- [Synthesize Clifford circuits](docs/guide/synthesize-clifford-circuits.md): elimination to a gate list with a proved gate bound.
- [Sample uniform random Clifford tableaux](docs/guide/sample-uniform-random-clifford-tableaux.md): symplectic Gram-Schmidt with your random word source.

Use the [guide index](docs/guide/index.md) for a “Which function do I need?” map.
The function index below covers the current crate-root API.

## Install and multiply Pauli strings

Release 0.1.0 is ready for the owner but is not on crates.io; `publish = false` remains set.
Clone this repository beside your application and add this local dependency to its `Cargo.toml`:

```toml
[dependencies]
ricemath-pauli = { version = "0.1.0", path = "../ricemath-pauli-rust" }
```

This example multiplies `XYZ` by `ZZI` to get `YXZ`. Qubit 0 is the lowest bit.
The body can run in a function returning `Result<(), ricemath_pauli::Error>`.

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

## Find a function

This index follows the free-function re-exports in [src/lib.rs](src/lib.rs).
Algebraic results are dimensionless. Sizes below count qubits, gates, bits or `u64` words;
text positions count bytes. For a mutating function, `()` means success with the result in caller storage.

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
`Pauli::letter` and `Tableau::row` expose letters and generator images.
The root also exports `Letter`, `Phase`, `Support`, `Gate`, `Error`, `MAX_QUBITS` and `VERSION`.
Square-root X and Y gates and their adjoints are available in the `single` module;
they are not free-function re-exports at the crate root.

## Handle errors and choose storage

Pauli strings and tableaux support 1 through `MAX_QUBITS = 16384` qubits.
A Pauli uses exactly `words(n)` words in each of x and z, with unused bits cleared.
Its phase is `i^k`, with k modulo 4; `(x, z) = (1, 1)` denotes Y = `i X Z`.
A tableau stores the images of X generators first, then Z generators, with separate sign bits.
`Tableau::new` checks that these rows form a symplectic basis.

`Result<T>` in the index means `Result<T, Error>`. `Error` is non-exhaustive,
implements `Display` and `core::error::Error`, and has these variants:

| Error | When it occurs |
|---|---|
| `InvalidInput` | Invalid qubit count or index, equal indices for a two-qubit gate, or set padding bits in constructors / the symplectic check. `random_clifford` also rejects a source after 1000 failed draws for one row and resets output to identity. |
| `SizeMismatch` | Constructors or `is_symplectic` receive storage of the wrong length; Pauli products / commutation checks, conjugation, composition or inverse receive incompatible qubit counts; synthesis work has another qubit count. |
| `NotSymplectic` | `Tableau::new` or `parse_tableau` receives rows that are not a symplectic basis. `is_symplectic` instead returns `Ok(false)` for such rows. |
| `Parse` | `parse_pauli` or `parse_tableau` receives invalid text; position is a byte offset. |
| `BufferTooSmall` | Parse buffers are too short, or synthesis has fewer than `synthesis_bound(n)` gate slots. |

Text parsers check syntax, qubit count and buffer lengths in that order.
`parse_tableau` then checks symplectic validity; its buffers have already been written if that check fails.
Writers propagate the sink's `core::fmt::Error`, rather than the crate's `Error`.
Gate and circuit input checks run before changing the tableau.

There is no `f32` or `f64` API: all results use bits and integers, with exact phases and no tolerance.
The crate allocates nothing, has no dependencies and forbids unsafe code.
Disable default features with `default-features = false` on the dependency for `no_std`.
You provide storage, formatting sinks and, for random sampling, independent uniform `u64` words.

## Check accuracy and validation

[Validation counts](docs/validation-report.json) record checks per function, not independent error estimates: `product` has 666 fixture rows and 3 error rows; `is_symplectic` has 12256 rows.
Routes O (dense numpy matrices, up to 4 qubits) and S (exact sympy matrices / product tables) cross-check the separate GF(2) model M where available; larger cases use M, as [PLAN.md](PLAN.md) specifies.
Route P tests group laws, inverse laws and synthesis rebuilds; the report records 12112 synthesis rows. Fixture comparisons use exact equality, with no floating-point tolerance.
Random uniformity checks record 24000 samples at 1 qubit (chi-squared 25) and 1152000 at 2 qubits (chi-squared 11304); these are statistical checks, not numerical accuracy bounds.
No comparison with another stabilizer package or speed measurement is recorded. See [platform limits](docs/platforms.md) and the [release checklist](docs/release-checklist-0.1.md) for build coverage.

## C library

The C library `capi/` gives every function to C on caller storage, with the words of the Rust result. It uses `unsafe` only at the C boundary; the Rust crate has no unsafe code. It builds without `std` and is not published. See [docs/c-api.md](docs/c-api.md).

## JavaScript and WebAssembly

The workspace member `wasm/` builds the functions as a WebAssembly module with a plain C ABI, and `wasm/js/pauli.js` is a JavaScript wrapper for Node and browsers. It is not published. See [docs/wasm.md](docs/wasm.md).

## Python

The package `python/pyrmathpauli/` calls the C library through `ctypes` and uses only the Python standard library. It returns the words of the Rust result and raises `PauliError` classes for error codes. See [docs/python.md](docs/python.md).

The PyPI package is `pyrmathpauli`: platform wheels with the C library inside (`pip install pyrmathpauli`, then `import pyrmathpauli`).
The Perl binding `perl/` calls the C library with FFI::Platypus; see [docs/perl.md](docs/perl.md).
- The MATLAB/Octave functions `ricemath.pauli` call the C library through a MEX gateway; see [docs/matlab.md](docs/matlab.md).
- [Excel add-in](docs/excel.md)
- [Excel XLL](docs/excel-xll.md)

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
