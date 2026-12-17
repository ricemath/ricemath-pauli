# ricemath-pauli

<<<<<<< HEAD
**Languages:** [Rust](https://github.com/ricemath/ricemath-pauli/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-pauli/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-pauli/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-pauli/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-pauli/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-pauli/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-pauli/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-pauli/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-pauli/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-pauli/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-pauli/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-pauli/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-pauli/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-pauli/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-pauli/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-pauli/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-pauli/blob/main/docs/pages/under-construction.md#vb)
=======
**Languages:** [Rust](https://github.com/ricemath/ricemath-pauli/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-pauli/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-pauli/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-pauli/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-pauli/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-pauli/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-pauli/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-pauli/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-pauli/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-pauli/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-pauli/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-pauli/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-pauli/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-pauli/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-pauli/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-pauli/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-pauli/blob/main/docs/pages/under-construction.md#vb)
>>>>>>> origin/dev-001

This library helps you work with the building blocks of quantum computers.
A quantum computer has parts called qubits. A qubit is the quantum version of a bit.
Engineers must often check what a circuit of simple steps does to a qubit.
This library gives the exact answer for a large family of such circuits.
It uses only whole numbers and bits, so the answers have no rounding errors.
Researchers and software teams use it to test quantum error correction and to build simulators.
Example: you write a circuit of 3 qubits with 10 steps. You ask what the circuit does to the string `XZI`. The library gives the new string, for example `-YZZ`, at once.

**Words to know:**

- **Qubit:** the quantum version of a bit. The library counts qubits from 0.
- **Pauli string:** one letter for each qubit. The letters are `I` (do nothing), `X`, `Y` and `Z`. Example: `XZI`.
- **Phase:** a sign that goes with a Pauli string. It is `+1`, `+i`, `-1` or `-i`. In text it is `+`, `+i`, `-` or `-i`.
- **Clifford operation:** a quantum step that turns each Pauli string into another Pauli string. Gates such as H, S and CX are Clifford operations.
- **Gate:** one simple step on one or two qubits.
- **Circuit:** a list of gates, in time order.
- **Tableau:** a table that stores a Clifford operation. It holds the result of the operation for each single-qubit `X` and `Z`.
- **Conjugation:** the way a Clifford operation changes a Pauli string.
- **Weight:** the number of qubits where a Pauli string is not `I`.
- **Support:** the list of qubits where a Pauli string is not `I`.
- **Commute:** two Pauli strings commute when the order of their product does not matter. Otherwise they anticommute.
- **Symplectic:** a rule for the bits of a tableau. A tableau from a real Clifford operation obeys it.
- **Word:** a block of 64 bits. You give the library storage made of words.
- **Storage:** the memory that you own. The library writes its results into it. The library never allocates memory.

- `no_std` without default features.
- No allocation: you supply all storage.
- No unsafe code.
- No dependencies.
- No `f32` or `f64` API: results use bits and integers, with exact phases and no tolerance.

## Install

Run this command in your project:

```sh
cargo add ricemath-pauli
```

Or add this line below `[dependencies]` in `Cargo.toml`:

```toml
ricemath-pauli = "0.1"
```

For `no_std`, set `default-features = false` on the dependency.

- **Latest release:** 0.1.1, on crates.io, 2026-12-08.
- **Go package:** run `go get ricemath.com/pauli@latest`. The page is [pkg.go.dev/ricemath.com/pauli](https://pkg.go.dev/ricemath.com/pauli).
- **Python package:** its source is in the folder `python/pyrmathpauli/` of the repository.
- **Perl package:** install with `cpanm Math::RiceMath::Pauli`. See [the Perl install guide](docs/perl.md).
- **Rust version:** 1.85 or later. The crate uses edition 2024.
- **Platforms:** the crate has no platform code. The release check builds and tests it on Linux (x86-64 and aarch64), macOS (arm64) and Windows (x86-64, MSVC). It also runs the tests under emulation on big-endian s390x and on riscv64. See [platform limits](https://github.com/ricemath/ricemath-pauli/blob/main/docs/platforms.md).

Import what you need. The crate name has an underscore in Rust code:

```rust,ignore
use ricemath_pauli::{Pauli, Phase, Tableau, commutes, product};
```

## Quick start

This complete program multiplies `XYZ` by `ZZI` and prints the result `YXZ`.

```rust
use ricemath_pauli::{Error, Pauli, Phase, product};

fn main() -> Result<(), Error> {
    // Qubit 0 is the lowest bit. `a` is XYZ and `b` is ZZI.
    let a = Pauli::new(3, Phase::ONE, [0b011u64], [0b110u64])?;
    let b = Pauli::new(3, Phase::ONE, [0u64], [0b011u64])?;
    let mut out = Pauli::identity(3, [0u64], [0u64])?;
    product(&a, &b, &mut out)?;
    println!("{a} times {b} is {out}");
    Ok(())
}
```

Printed result:

```text
+XYZ times +ZZI is +YXZ
```

This complete program shows an error. A bit is set for a qubit that does not exist, so `Pauli::new` gives `Error::InvalidInput`.

```rust
use ricemath_pauli::{Error, Pauli, Phase};

fn main() {
    // Bit 3 is set, but the string has only 3 qubits. This is an error.
    match Pauli::new(3, Phase::ONE, [0b1000u64], [0u64]) {
        Ok(p) => println!("made {p}"),
        Err(Error::InvalidInput { name, reason }) => {
            println!("invalid input {name}: {reason}");
        }
        Err(other) => println!("other error: {other}"),
    }
}
```

Printed result:

```text
invalid input x: a bit at or above the number of qubits is set
```

Each short example in the function sections runs inside a function that returns `Result<(), ricemath_pauli::Error>`. The tests add a final `Ok(())` line.

## Functions

In every function, a qubit count `n` is from 1 to 16384 unless a line says more. A size error means that your storage has the wrong length.

- [Multiply Pauli strings and test commutation](https://github.com/ricemath/ricemath-pauli/blob/main/docs/guide/multiply-pauli-strings.md): exact phases, symplectic inner products, weight and support.
- [Parse and write Pauli strings and Clifford tableaux](https://github.com/ricemath/ricemath-pauli/blob/main/docs/guide/parse-pauli-strings-and-clifford-tableaux.md): text such as `+iXYZI` and `+Z,+X`.
- [Apply Clifford gates and circuits](https://github.com/ricemath/ricemath-pauli/blob/main/docs/guide/apply-clifford-gates-and-circuits.md): H, S, S adjoint, X, Y, Z, CX (CNOT), CZ and SWAP.
- [Conjugate Pauli strings and compose Clifford tableaux](https://github.com/ricemath/ricemath-pauli/blob/main/docs/guide/conjugate-pauli-strings-and-compose-clifford-tableaux.md): conjugation, composition and inverse.
- [Synthesize Clifford circuits](https://github.com/ricemath/ricemath-pauli/blob/main/docs/guide/synthesize-clifford-circuits.md): elimination gives a gate list with a proved gate bound.
- [Sample uniform random Clifford tableaux](https://github.com/ricemath/ricemath-pauli/blob/main/docs/guide/sample-uniform-random-clifford-tableaux.md): symplectic Gram-Schmidt with your random word source.

The [guide index](https://github.com/ricemath/ricemath-pauli/blob/main/docs/guide/index.md) has a “Which function do I need?” map.
The index below lists every function of the crate root. Each name links to its section.

- [`apply_circuit`](#apply_circuit): returns `Result<()>`; updated tableau (dimensionless); inputs Tableau; gates in time order. Checks the whole list before mutation.
- [`apply_gate`](#apply_gate): returns `Result<()>`; updated tableau (dimensionless); inputs Tableau; one `Gate`; indices (qubits). Gate runs after the tableau operation.
- [`compose`](#compose): returns `Result<()>`; output tableau (dimensionless); inputs First, second and output tableaux. Computes `second * first`.
- [`conjugate`](#conjugate): returns `Result<()>`; output Pauli (dimensionless); inputs Tableau of C; Pauli P; output. Computes `C P C^dagger`, with phase.
- [`inverse`](#inverse): returns `Result<()>`; inverse tableau (dimensionless); inputs Input and output tableaux. Represents the inverse Clifford up to global phase.
- [`commutes`](#commutes): returns `Result<bool>` (dimensionless); inputs Two Pauli strings. True when their products commute.
- [`product`](#product): returns `Result<()>`; output Pauli (dimensionless); inputs Two Pauli strings; output. Ordered product `a b`, including exact phase.
- [`support`](#support): returns `Support` iterator (qubit indices); inputs Pauli string. Nonidentity positions in rising order.
- [`symplectic_inner_product`](#symplectic_inner_product): returns `Result<u8>` (bit); inputs Two Pauli strings. 0 for commuting, 1 for anticommuting.
- [`weight`](#weight): returns `usize` (qubits); inputs Pauli string. Counts nonidentity letters.
- [`words`](#words): returns `usize` (`u64` words); inputs `n` (bits). `ceil(n / 64)`; accepts any `usize`.
- [`random_clifford`](#random_clifford): returns `Result<()>`; sampled tableau (dimensionless); inputs Output tableau; `FnMut() -> u64` word source. Uniform when words are independent and uniform.
- [`apply_h`](#apply_h): returns `Result<()>`; updated tableau (dimensionless); inputs Tableau; q (qubit index). Hadamard: exchanges X and Z, negates Y.
- [`apply_s`](#apply_s): returns `Result<()>`; updated tableau (dimensionless); inputs Tableau; q (qubit index). Phase gate: X maps to Y.
- [`apply_s_dag`](#apply_s_dag): returns `Result<()>`; updated tableau (dimensionless); inputs Tableau; q (qubit index). Adjoint phase gate: X maps to -Y.
- [`apply_x`](#apply_x): returns `Result<()>`; updated tableau (dimensionless); inputs Tableau; q (qubit index). Pauli X conjugation.
- [`apply_y`](#apply_y): returns `Result<()>`; updated tableau (dimensionless); inputs Tableau; q (qubit index). Pauli Y conjugation.
- [`apply_z`](#apply_z): returns `Result<()>`; updated tableau (dimensionless); inputs Tableau; q (qubit index). Pauli Z conjugation.
- [`synthesis_bound`](#synthesis_bound): returns `Result<usize>` (gates); inputs n (qubits). Bound `(5 n^2 + 7 n) / 2` for elimination.
- [`synthesize`](#synthesize): returns `Result<usize>` (gates written); inputs Tableau; work tableau; gate buffer. Output gate prefix rebuilds the input from identity.
- [`is_symplectic`](#is_symplectic): returns `Result<bool>` (dimensionless); inputs n (qubits); tableau bits (`u64` words). Checks a symplectic basis without signs.
- [`tableau_bits_len`](#tableau_bits_len): returns `Result<usize>` (`u64` words); inputs n (qubits). `4 n words(n)` words for all row bits.
- [`tableau_signs_len`](#tableau_signs_len): returns `Result<usize>` (`u64` words); inputs n (qubits). `words(2 n)` words for row signs.
- [`parse_tableau`](#parse_tableau): returns `Result<Tableau>` (dimensionless); inputs Text; bit and sign buffers (`u64` words). Parses comma-separated Hermitian rows.
- [`write_tableau`](#write_tableau): returns `core::fmt::Result`; text (characters); inputs Tableau; `core::fmt::Write` sink. Writes signed rows separated by commas.
- [`parse_pauli`](#parse_pauli): returns `Result<Pauli>` (dimensionless); inputs Text; x and z buffers (`u64` words). Parses optional phase and uppercase I, X, Y, Z.
- [`write_pauli`](#write_pauli): returns `core::fmt::Result`; text (characters); inputs Pauli; `core::fmt::Write` sink. Writes phase and letters, qubit 0 first.
- [`apply_cx`](#apply_cx): returns `Result<()>`; updated tableau (dimensionless); inputs Tableau; control, target (qubit indices). Controlled X, also called CNOT.
- [`apply_cz`](#apply_cz): returns `Result<()>`; updated tableau (dimensionless); inputs Tableau; a, b (qubit indices). Controlled Z.
- [`apply_swap`](#apply_swap): returns `Result<()>`; updated tableau (dimensionless); inputs Tableau; a, b (qubit indices). Exchanges two qubits.

Construct values with `Pauli::new`, `Pauli::identity`, `Tableau::new` or `Tableau::identity`.
`Pauli::letter` gives letters. `Tableau::row` gives generator images.
The root also exports `Letter`, `Phase`, `Support`, `Gate`, `Error`, `MAX_QUBITS` and `VERSION`.
The `single` module has the square-root X and Y gates and their adjoints.
The crate root does not re-export them as free functions.

### `words`

**In plain words:** Tells you how many 64-bit blocks you need to hold one bit for each of `n` qubits. Use it before you make storage for a Pauli string.

**Call:**

```rust,ignore
pub const fn words(n: usize) -> usize
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `usize` | bits | Number of bits to store. | Any `usize` (0 gives 0). |

**Result:** `usize`, in `u64` words: `ceil(n / 64)`.

**Errors:** This function never fails.

**Example:**

```rust
use ricemath_pauli::words;
println!("{} {} {}", words(1), words(64), words(65));
```

Printed result:

```text
1 1 2
```

**Method:** It divides `n` by 64 and rounds up.

### `tableau_bits_len`

**In plain words:** Tells you how long the `bits` storage of a tableau must be. Use it before you make a tableau.

**Call:**

```rust,ignore
pub fn tableau_bits_len(n: usize) -> Result<usize, Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `usize` | qubits | Number of qubits. | 1 to 16384 (`MAX_QUBITS`). |

**Result:** `Result<usize, Error>`. The length of the `bits` storage, in `u64` words: `4 n words(n)`.

**Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `InvalidInput` | `n` is 0 or more than 16384. | Use a qubit count from 1 to 16384. |

**Example:**

```rust
use ricemath_pauli::tableau_bits_len;
println!("{}", tableau_bits_len(3)?);
```

Printed result:

```text
12
```

**Method:** It checks `n` and then computes `4 n words(n)`.

### `tableau_signs_len`

**In plain words:** Tells you how long the `signs` storage of a tableau must be. There is one sign for each of the `2n` rows.

**Call:**

```rust,ignore
pub fn tableau_signs_len(n: usize) -> Result<usize, Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `usize` | qubits | Number of qubits. | 1 to 16384 (`MAX_QUBITS`). |

**Result:** `Result<usize, Error>`. The length of the `signs` storage, in `u64` words: `words(2 n)`.

**Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `InvalidInput` | `n` is 0 or more than 16384. | Use a qubit count from 1 to 16384. |

**Example:**

```rust
use ricemath_pauli::tableau_signs_len;
println!("{}", tableau_signs_len(3)?);
```

Printed result:

```text
1
```

**Method:** It checks `n` and then rounds `2n` bits up to words.

### `is_symplectic`

**In plain words:** Tells you if the bits of a table can come from a real Clifford operation. Use it to check data that you read from a file or from a user.

**Call:**

```rust,ignore
pub fn is_symplectic(n: usize, bits: &[u64]) -> Result<bool, Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `usize` | qubits | Number of qubits. | 1 to 16384 (`MAX_QUBITS`). |
| `bits` | `&[u64]` | `u64` words | The row bits of a tableau. | Exactly `tableau_bits_len(n)` words; no bit set at or above `n`. |

**Result:** `Result<bool, Error>`. `true` when the rows are a symplectic basis, `false` when they are not.

**Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `InvalidInput` | `n` is out of range, or a bit at or above `n` is set. | Use `n` from 1 to 16384 and clear the unused bits. |
| `SizeMismatch` | `bits` has the wrong length. | Give exactly `tableau_bits_len(n)` words. |

**Example:**

```rust
use ricemath_pauli::{Tableau, is_symplectic};
let mut bits = [0u64; 8];
let mut signs = [0u64; 1];
let t = Tableau::identity(2, &mut bits[..], &mut signs[..])?;
println!("{}", is_symplectic(2, t.bits())?);
println!("{}", is_symplectic(2, &[1u64; 8])?);
```

Printed result:

```text
true
false
```

**Method:** It tests each pair of rows for commutation with bit operations.

### `Pauli::new`

**In plain words:** Makes a Pauli string from bits that you already have. Use it when your data is in bit form.

**Call:**

```rust,ignore
impl<S: AsRef<[u64]>> Pauli<S> {
    pub fn new(
        n: usize,
        phase: Phase,
        x: S,
        z: S,
    ) -> Result<Self, Error>
}
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `usize` | qubits | Number of qubits. | 1 to 16384 (`MAX_QUBITS`). |
| `phase` | `Phase` | none | The phase `i^k`. | `Phase::ONE`, `Phase::I`, `Phase::MINUS_ONE` or `Phase::MINUS_I`. |
| `x` | `S` | `u64` words | The X bits. Qubit 0 is the lowest bit. | Exactly `words(n)` words; no bit set at or above `n`. |
| `z` | `S` | `u64` words | The Z bits. Qubit 0 is the lowest bit. | Exactly `words(n)` words; no bit set at or above `n`. |

**Result:** `Result<Pauli<S>, Error>`. A `Pauli` holds `n`, a `phase` (type `Phase`, the value `i^k`) and the bit slices `x` and `z`. A letter `Y` sets both bits. Read them with `n()`, `phase()`, `x()`, `z()` and `letter(q)`. `letter(q)` gives a `Letter`: `I`, `X`, `Y` or `Z`. `Phase` has the four values `ONE`, `I`, `MINUS_ONE` and `MINUS_I`.

**Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `InvalidInput` | `n` is out of range, or a bit at or above `n` is set. | Use `n` from 1 to 16384 and clear the unused bits. |
| `SizeMismatch` | `x` or `z` has the wrong length. | Give exactly `words(n)` words in each. |

**Example:**

```rust
use ricemath_pauli::{Pauli, Phase};
let p = Pauli::new(3, Phase::ONE, [0b011u64], [0b110u64])?;
println!("{p}");
```

Printed result:

```text
+XYZ
```

**Method:** It checks the sizes and the unused bits, then keeps your storage.

### `Pauli::identity`

**In plain words:** Makes the string of all `I` letters with phase `+1`. Use it to get a clean string to write a result into.

**Call:**

```rust,ignore
impl<S: AsRef<[u64]> + AsMut<[u64]>> Pauli<S> {
    pub fn identity(n: usize, x: S, z: S) -> Result<Self, Error>
}
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `usize` | qubits | Number of qubits. | 1 to 16384 (`MAX_QUBITS`). |
| `x` | `S` | `u64` words | Writable X storage. | Exactly `words(n)` words. |
| `z` | `S` | `u64` words | Writable Z storage. | Exactly `words(n)` words. |

**Result:** `Result<Pauli<S>, Error>`. The string of `I` letters with phase `+1`. The function clears your storage.

**Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `InvalidInput` | `n` is out of range. | Use `n` from 1 to 16384. |
| `SizeMismatch` | The storage has the wrong length. | Give exactly `words(n)` words in each. |

**Example:**

```rust
use ricemath_pauli::{Pauli, weight};
let p = Pauli::identity(3, [0u64], [0u64])?;
println!("{p} {}", weight(&p));
```

Printed result:

```text
+III 0
```

**Method:** It checks the sizes and sets all bits to 0.

### `weight`

**In plain words:** Tells you how many qubits a Pauli string changes. Use it to measure how large an error is.

**Call:**

```rust,ignore
pub fn weight<S: AsRef<[u64]>>(p: &Pauli<S>) -> usize
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `&Pauli<S>` | none | A Pauli string. | `S` is `u64` storage. |

**Result:** `usize`, in qubits: the number of letters that are not `I`.

**Errors:** This function never fails.

**Example:**

```rust
use ricemath_pauli::{Pauli, Phase, weight};
let p = Pauli::new(4, Phase::ONE, [0b0011u64], [0b0110u64])?;
println!("{p} has weight {}", weight(&p));
```

Printed result:

```text
+XYZI has weight 3
```

**Method:** It counts the qubits where the `x` bit or the `z` bit is set.

### `support`

**In plain words:** Gives you the list of qubits that a Pauli string changes. Use it to find where an error sits.

**Call:**

```rust,ignore
pub fn support<S: AsRef<[u64]>>(p: &Pauli<S>) -> Support<'_>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `&Pauli<S>` | none | A Pauli string. | `S` is `u64` storage. |

**Result:** `Support`, an iterator of `usize` qubit indexes in rising order. It has no fields to read.

**Errors:** This function never fails.

**Example:**

```rust
use ricemath_pauli::{Pauli, Phase, support};
let p = Pauli::new(4, Phase::ONE, [0b0011u64], [0b0110u64])?;
for q in support(&p) {
    println!("qubit {q}");
}
```

Printed result:

```text
qubit 0
qubit 1
qubit 2
```

**Method:** It scans the combined `x` and `z` bits for set bits.

### `product`

**In plain words:** Multiplies two Pauli strings and gives the exact phase of the result. Use it when you join two errors or two checks.

**Call:**

```rust,ignore
pub fn product<A, B, S>(
    a: &Pauli<A>,
    b: &Pauli<B>,
    out: &mut Pauli<S>,
) -> Result<(), Error>
where
    A: AsRef<[u64]>,
    B: AsRef<[u64]>,
    S: AsRef<[u64]> + AsMut<[u64]>,
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `&Pauli<A>` | none | First Pauli string. | Same `n` as `b`. |
| `b` | `&Pauli<B>` | none | Second Pauli string. | Same `n` as `a`. |
| `out` | `&mut Pauli<S>` | none | Receives the result. | Same `n` as `a`. |

**Result:** `Result<(), Error>`. On success `out` holds `a b`, with its exact phase.

**Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `SizeMismatch` | `b` has another number of qubits than `a`. | Give two strings with the same number of qubits. |
| `SizeMismatch` | `out` has another number of qubits than `a`. | Make `out` with the same number of qubits. |

**Example:**

```rust
use ricemath_pauli::{Pauli, Phase, product};
let a = Pauli::new(3, Phase::ONE, [0b011u64], [0b110u64])?;
let b = Pauli::new(3, Phase::ONE, [0u64], [0b011u64])?;
let mut out = Pauli::identity(3, [0u64], [0u64])?;
product(&a, &b, &mut out)?;
println!("{out}");
```

Printed result:

```text
+YXZ
```

**Method:** It combines the bits with exclusive or and counts the phase turns from the letters.

### `commutes`

**In plain words:** Tells you if two Pauli strings can swap places without a sign change. Use it to test if two checks can be measured together.

**Call:**

```rust,ignore
pub fn commutes<A: AsRef<[u64]>, B: AsRef<[u64]>>(
    a: &Pauli<A>,
    b: &Pauli<B>,
) -> Result<bool, Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `&Pauli<A>` | none | First Pauli string. | Same `n` as `b`. |
| `b` | `&Pauli<B>` | none | Second Pauli string. | Same `n` as `a`. |

**Result:** `Result<bool, Error>`. `true` when the strings commute, `false` when they anticommute.

**Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `SizeMismatch` | `b` has another number of qubits than `a`. | Give two strings with the same number of qubits. |

**Example:**

```rust
use ricemath_pauli::{Pauli, Phase, commutes};
let a = Pauli::new(3, Phase::ONE, [0b011u64], [0b110u64])?;
let b = Pauli::new(3, Phase::ONE, [0u64], [0b011u64])?;
println!("{}", commutes(&a, &b)?);
```

Printed result:

```text
true
```

**Method:** It computes the symplectic inner product and tests for 0.

### `symplectic_inner_product`

**In plain words:** Gives 0 when two Pauli strings commute and 1 when they anticommute. Use it when you want a number, for example to fill a matrix.

**Call:**

```rust,ignore
pub fn symplectic_inner_product<A: AsRef<[u64]>, B: AsRef<[u64]>>(
    a: &Pauli<A>,
    b: &Pauli<B>,
) -> Result<u8, Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `&Pauli<A>` | none | First Pauli string. | Same `n` as `b`. |
| `b` | `&Pauli<B>` | none | Second Pauli string. | Same `n` as `a`. |

**Result:** `Result<u8, Error>`, in bits: 0 when the strings commute, 1 when they anticommute.

**Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `SizeMismatch` | `b` has another number of qubits than `a`. | Give two strings with the same number of qubits. |

**Example:**

```rust
use ricemath_pauli::{Pauli, Phase, symplectic_inner_product};
let a = Pauli::new(3, Phase::ONE, [0b011u64], [0b110u64])?;
let b = Pauli::new(3, Phase::ONE, [0u64], [0b011u64])?;
println!("{}", symplectic_inner_product(&a, &b)?);
```

Printed result:

```text
0
```

**Method:** It takes the parity of `x_a` with `z_b` and of `z_a` with `x_b`.

### `parse_pauli`

**In plain words:** Reads a Pauli string from text such as `-XZI`. Use it to take input from a file or a person.

**Call:**

```rust,ignore
pub fn parse_pauli<'a>(
    s: &str,
    x: &'a mut [u64],
    z: &'a mut [u64],
) -> Result<Pauli<&'a mut [u64]>, Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `s` | `&str` | text (bytes) | Optional sign `+`, `-`, `+i`, `-i` or `i`, then the letters. | 1 to 16384 letters from `I`, `X`, `Y`, `Z`; upper case; no spaces. |
| `x` | `&mut [u64]` | `u64` words | Storage for the X bits. | At least `words(n)` words. |
| `z` | `&mut [u64]` | `u64` words | Storage for the Z bits. | At least `words(n)` words. |

**Result:** `Result<Pauli<&mut [u64]>, Error>`. A Pauli string that uses your storage.

**Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `Parse` | The text has a bad byte or no letter. `position` is a byte offset. | Correct the text at that position. |
| `InvalidInput` | The text has more than 16384 letters. | Use at most 16384 letters. |
| `BufferTooSmall` | `x` or `z` is too short. | Give at least `words(n)` words. Nothing is written. |

**Example:**

```rust
use ricemath_pauli::parse_pauli;
let (mut x, mut z) = ([0u64], [0u64]);
let p = parse_pauli("-XZI", &mut x, &mut z)?;
println!("{p}");
```

Printed result:

```text
-XZI
```

**Method:** It reads the sign, then sets the `x` and `z` bits for each letter.

### `write_pauli`

**In plain words:** Writes a Pauli string as text, such as `+iXYZI`. Use it to show a result or to save it.

**Call:**

```rust,ignore
pub fn write_pauli<S: AsRef<[u64]>, W: core::fmt::Write>(
    p: &Pauli<S>,
    w: &mut W,
) -> core::fmt::Result
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `&Pauli<S>` | none | A Pauli string. | `S` is `u64` storage. |
| `w` | `&mut W` | none | A text sink. | `W` implements `core::fmt::Write`. |

**Result:** `core::fmt::Result`. The text is sent to `w`: the sign and one letter for each qubit, qubit 0 first.

**Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `core::fmt::Error` | The sink `w` cannot take a character. | Fix the sink. This is not a `ricemath_pauli::Error`. |

**Example:**

```rust
use ricemath_pauli::{Pauli, Phase, write_pauli};
let p = Pauli::new(4, Phase::I, [0b0111u64], [0b0110u64])?;
let mut text = String::new();
write_pauli(&p, &mut text).expect("a String takes all text");
println!("{text}");
```

Printed result:

```text
+iXYYI
```

**Method:** It writes the sign from the phase, then one letter for each qubit.

### `parse_tableau`

**In plain words:** Reads a Clifford operation from text such as `+Z,+X`. Use it to load a saved operation.

**Call:**

```rust,ignore
pub fn parse_tableau<'a>(
    s: &str,
    bits: &'a mut [u64],
    signs: &'a mut [u64],
) -> Result<Tableau<&'a mut [u64]>, Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `s` | `&str` | text (bytes) | `2n` rows with commas between them; each row is a sign and `n` letters. | `n` at most 16384. |
| `bits` | `&mut [u64]` | `u64` words | Storage for the row bits. | At least `tableau_bits_len(n)` words. |
| `signs` | `&mut [u64]` | `u64` words | Storage for the row signs. | At least `tableau_signs_len(n)` words. |

**Result:** `Result<Tableau<&mut [u64]>, Error>`. A `Tableau` holds `n` and the images of the X generators first, then of the Z generators, with the signs apart. Read them with `n()`, `row(r)` (a `Pauli`), `bits()` and `signs()`. `Tableau::new(n, bits, signs)` and `Tableau::identity(n, bits, signs)` make one from your storage. `bits` and `signs` have the same type `S`.

**Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `Parse` | The text is bad. `position` is a byte offset. | Correct the text at that position. |
| `InvalidInput` | `n` is above 16384. | Use at most 16384 qubits. |
| `BufferTooSmall` | A buffer is too short. | Give the lengths from `tableau_bits_len` and `tableau_signs_len`. |
| `NotSymplectic` | The rows are not a symplectic basis. The buffers are already written. | Give rows from a real Clifford operation. |

**Example:**

```rust
use ricemath_pauli::parse_tableau;
let (mut bits, mut signs) = ([0u64; 4], [0u64; 1]);
let t = parse_tableau("+Z,+X", &mut bits, &mut signs)?;
println!("{} qubit, row 0 is {}", t.n(), t.row(0)?);
```

Printed result:

```text
1 qubit, row 0 is +Z
```

**Method:** It checks the whole text, then sets the bits and signs, then checks the symplectic rule.

### `write_tableau`

**In plain words:** Writes a tableau as text. Use it to save or to show a Clifford operation.

**Call:**

```rust,ignore
pub fn write_tableau<S: AsRef<[u64]>, W: core::fmt::Write>(
    t: &Tableau<S>,
    w: &mut W,
) -> core::fmt::Result
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | `&Tableau<S>` | none | A tableau. | `S` is `u64` storage. |
| `w` | `&mut W` | none | A text sink. | `W` implements `core::fmt::Write`. |

**Result:** `core::fmt::Result`. The signed rows are sent to `w`, with commas between them.

**Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `core::fmt::Error` | The sink `w` cannot take a character. | Fix the sink. This is not a `ricemath_pauli::Error`. |

**Example:**

```rust
use ricemath_pauli::{Tableau, apply_h, write_tableau};
let mut bits = [0u64; 4];
let mut signs = [0u64; 1];
let mut t = Tableau::identity(1, &mut bits[..], &mut signs[..])?;
apply_h(&mut t, 0)?;
let mut text = String::new();
write_tableau(&t, &mut text).expect("a String takes all text");
println!("{text}");
```

Printed result:

```text
+Z,+X
```

**Method:** It writes each row as a sign and letters.

### `apply_h`

**In plain words:** Adds the Hadamard gate to a tableau. The Hadamard gate swaps the roles of `X` and `Z` on one qubit.

**Call:**

```rust,ignore
pub fn apply_h<S: AsRef<[u64]> + AsMut<[u64]>>(
    t: &mut Tableau<S>,
    q: usize,
) -> Result<(), Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | `&mut Tableau<S>` | none | The tableau to change. | `S` is `u64` storage. |
| `q` | `usize` | qubit index | The qubit to change. | 0 to `n - 1`. |

**Result:** `Result<(), Error>`. On success the tableau in `t` holds the new operation.

**Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `InvalidInput` | `q` is not less than `n`. | Use a qubit index from 0 to `n - 1`. The tableau does not change. |

**Example:**

```rust
use ricemath_pauli::{Tableau, apply_h};
let mut bits = [0u64; 8];
let mut signs = [0u64; 1];
let mut t = Tableau::identity(2, &mut bits[..], &mut signs[..])?;
apply_h(&mut t, 0)?;
println!("{t}");
```

Printed result:

```text
+ZI,+IX,+XI,+IZ
```

**Method:** It swaps the `x` and `z` bits of qubit `q` in each row and flips the sign when both are set (the binary symplectic update rule).

### `apply_s`

**In plain words:** Adds the phase gate S to a tableau. It turns `X` into `Y` on one qubit.

**Call:**

```rust,ignore
pub fn apply_s<S: AsRef<[u64]> + AsMut<[u64]>>(
    t: &mut Tableau<S>,
    q: usize,
) -> Result<(), Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | `&mut Tableau<S>` | none | The tableau to change. | `S` is `u64` storage. |
| `q` | `usize` | qubit index | The qubit to change. | 0 to `n - 1`. |

**Result:** `Result<(), Error>`. On success the tableau in `t` holds the new operation.

**Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `InvalidInput` | `q` is not less than `n`. | Use a qubit index from 0 to `n - 1`. The tableau does not change. |

**Example:**

```rust
use ricemath_pauli::{Tableau, apply_s};
let mut bits = [0u64; 8];
let mut signs = [0u64; 1];
let mut t = Tableau::identity(2, &mut bits[..], &mut signs[..])?;
apply_s(&mut t, 0)?;
println!("{t}");
```

Printed result:

```text
+YI,+IX,+ZI,+IZ
```

**Method:** It adds the `x` bit to the `z` bit of qubit `q` in each row and flips the sign when both are set.

### `apply_s_dag`

**In plain words:** Adds the gate that undoes S. Use it to take back an S gate.

**Call:**

```rust,ignore
pub fn apply_s_dag<S: AsRef<[u64]> + AsMut<[u64]>>(
    t: &mut Tableau<S>,
    q: usize,
) -> Result<(), Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | `&mut Tableau<S>` | none | The tableau to change. | `S` is `u64` storage. |
| `q` | `usize` | qubit index | The qubit to change. | 0 to `n - 1`. |

**Result:** `Result<(), Error>`. On success the tableau in `t` holds the new operation.

**Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `InvalidInput` | `q` is not less than `n`. | Use a qubit index from 0 to `n - 1`. The tableau does not change. |

**Example:**

```rust
use ricemath_pauli::{Tableau, apply_s_dag};
let mut bits = [0u64; 8];
let mut signs = [0u64; 1];
let mut t = Tableau::identity(2, &mut bits[..], &mut signs[..])?;
apply_s_dag(&mut t, 0)?;
println!("{t}");
```

Printed result:

```text
-YI,+IX,+ZI,+IZ
```

**Method:** It uses the bit change of S with the sign rule of the inverse.

### `apply_x`

**In plain words:** Adds the Pauli `X` gate, the bit flip, to a tableau.

**Call:**

```rust,ignore
pub fn apply_x<S: AsRef<[u64]> + AsMut<[u64]>>(
    t: &mut Tableau<S>,
    q: usize,
) -> Result<(), Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | `&mut Tableau<S>` | none | The tableau to change. | `S` is `u64` storage. |
| `q` | `usize` | qubit index | The qubit to change. | 0 to `n - 1`. |

**Result:** `Result<(), Error>`. On success the tableau in `t` holds the new operation.

**Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `InvalidInput` | `q` is not less than `n`. | Use a qubit index from 0 to `n - 1`. The tableau does not change. |

**Example:**

```rust
use ricemath_pauli::{Tableau, apply_x};
let mut bits = [0u64; 8];
let mut signs = [0u64; 1];
let mut t = Tableau::identity(2, &mut bits[..], &mut signs[..])?;
apply_x(&mut t, 0)?;
println!("{t}");
```

Printed result:

```text
+XI,+IX,-ZI,+IZ
```

**Method:** It flips the sign of each row that has `Z` or `Y` on qubit `q`.

### `apply_y`

**In plain words:** Adds the Pauli `Y` gate to a tableau.

**Call:**

```rust,ignore
pub fn apply_y<S: AsRef<[u64]> + AsMut<[u64]>>(
    t: &mut Tableau<S>,
    q: usize,
) -> Result<(), Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | `&mut Tableau<S>` | none | The tableau to change. | `S` is `u64` storage. |
| `q` | `usize` | qubit index | The qubit to change. | 0 to `n - 1`. |

**Result:** `Result<(), Error>`. On success the tableau in `t` holds the new operation.

**Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `InvalidInput` | `q` is not less than `n`. | Use a qubit index from 0 to `n - 1`. The tableau does not change. |

**Example:**

```rust
use ricemath_pauli::{Tableau, apply_y};
let mut bits = [0u64; 8];
let mut signs = [0u64; 1];
let mut t = Tableau::identity(2, &mut bits[..], &mut signs[..])?;
apply_y(&mut t, 0)?;
println!("{t}");
```

Printed result:

```text
-XI,+IX,-ZI,+IZ
```

**Method:** It flips the sign of each row that has `X` or `Z` on qubit `q`.

### `apply_z`

**In plain words:** Adds the Pauli `Z` gate, the phase flip, to a tableau.

**Call:**

```rust,ignore
pub fn apply_z<S: AsRef<[u64]> + AsMut<[u64]>>(
    t: &mut Tableau<S>,
    q: usize,
) -> Result<(), Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | `&mut Tableau<S>` | none | The tableau to change. | `S` is `u64` storage. |
| `q` | `usize` | qubit index | The qubit to change. | 0 to `n - 1`. |

**Result:** `Result<(), Error>`. On success the tableau in `t` holds the new operation.

**Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `InvalidInput` | `q` is not less than `n`. | Use a qubit index from 0 to `n - 1`. The tableau does not change. |

**Example:**

```rust
use ricemath_pauli::{Tableau, apply_z};
let mut bits = [0u64; 8];
let mut signs = [0u64; 1];
let mut t = Tableau::identity(2, &mut bits[..], &mut signs[..])?;
apply_z(&mut t, 0)?;
println!("{t}");
```

Printed result:

```text
-XI,+IX,+ZI,+IZ
```

**Method:** It flips the sign of each row that has `X` or `Y` on qubit `q`.

### `apply_cx`

**In plain words:** Adds the controlled-NOT gate. It flips the target qubit when the control qubit is set.

**Call:**

```rust,ignore
pub fn apply_cx<S: AsRef<[u64]> + AsMut<[u64]>>(
    t: &mut Tableau<S>,
    control: usize,
    target: usize,
) -> Result<(), Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | `&mut Tableau<S>` | none | The tableau to change. | `S` is `u64` storage. |
| `control` | `usize` | qubit index | First qubit. | 0 to `n - 1`; not equal to `target`. |
| `target` | `usize` | qubit index | Second qubit. | 0 to `n - 1`; not equal to `control`. |

**Result:** `Result<(), Error>`. On success the tableau in `t` holds the new operation.

**Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `InvalidInput` | `control` or `target` is not less than `n`, or `control` equals `target`. | Use two different qubit indexes from 0 to `n - 1`. The tableau does not change. |

**Example:**

```rust
use ricemath_pauli::{Tableau, apply_cx};
let mut bits = [0u64; 8];
let mut signs = [0u64; 1];
let mut t = Tableau::identity(2, &mut bits[..], &mut signs[..])?;
apply_cx(&mut t, 0, 1)?;
println!("{t}");
```

Printed result:

```text
+XX,+IX,+ZI,+ZZ
```

**Method:** It updates the bits of both qubits in each row and flips the sign by the gate rule.

### `apply_cz`

**In plain words:** Adds the controlled-Z gate. It flips the phase when both qubits are set. The order of the two qubits does not matter.

**Call:**

```rust,ignore
pub fn apply_cz<S: AsRef<[u64]> + AsMut<[u64]>>(
    t: &mut Tableau<S>,
    a: usize,
    b: usize,
) -> Result<(), Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | `&mut Tableau<S>` | none | The tableau to change. | `S` is `u64` storage. |
| `a` | `usize` | qubit index | First qubit. | 0 to `n - 1`; not equal to `b`. |
| `b` | `usize` | qubit index | Second qubit. | 0 to `n - 1`; not equal to `a`. |

**Result:** `Result<(), Error>`. On success the tableau in `t` holds the new operation.

**Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `InvalidInput` | `a` or `b` is not less than `n`, or `a` equals `b`. | Use two different qubit indexes from 0 to `n - 1`. The tableau does not change. |

**Example:**

```rust
use ricemath_pauli::{Tableau, apply_cz};
let mut bits = [0u64; 8];
let mut signs = [0u64; 1];
let mut t = Tableau::identity(2, &mut bits[..], &mut signs[..])?;
apply_cz(&mut t, 0, 1)?;
println!("{t}");
```

Printed result:

```text
+XZ,+ZX,+ZI,+IZ
```

**Method:** It updates the bits of both qubits in each row and flips the sign by the gate rule.

### `apply_swap`

**In plain words:** Adds a swap of two qubits. Use it to move the contents of two qubits.

**Call:**

```rust,ignore
pub fn apply_swap<S: AsRef<[u64]> + AsMut<[u64]>>(
    t: &mut Tableau<S>,
    a: usize,
    b: usize,
) -> Result<(), Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | `&mut Tableau<S>` | none | The tableau to change. | `S` is `u64` storage. |
| `a` | `usize` | qubit index | First qubit. | 0 to `n - 1`; not equal to `b`. |
| `b` | `usize` | qubit index | Second qubit. | 0 to `n - 1`; not equal to `a`. |

**Result:** `Result<(), Error>`. On success the tableau in `t` holds the new operation.

**Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `InvalidInput` | `a` or `b` is not less than `n`, or `a` equals `b`. | Use two different qubit indexes from 0 to `n - 1`. The tableau does not change. |

**Example:**

```rust
use ricemath_pauli::{Tableau, apply_swap};
let mut bits = [0u64; 8];
let mut signs = [0u64; 1];
let mut t = Tableau::identity(2, &mut bits[..], &mut signs[..])?;
apply_swap(&mut t, 0, 1)?;
println!("{t}");
```

Printed result:

```text
+IX,+XI,+IZ,+ZI
```

**Method:** It swaps the bits of the two qubits in each row.

### `apply_gate`

**In plain words:** Adds one gate of any kind to a tableau. Use it when the gate comes from data.

**Call:**

```rust,ignore
pub fn apply_gate<S: AsRef<[u64]> + AsMut<[u64]>>(
    t: &mut Tableau<S>,
    gate: Gate,
) -> Result<(), Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | `&mut Tableau<S>` | none | The tableau to change. | `S` is `u64` storage. |
| `gate` | `Gate` | qubit index | One gate. `Gate` is an enum: `H(q)`, `S(q)`, `SDag(q)`, `X(q)`, `Y(q)`, `Z(q)`, `Cx(control, target)`, `Cz(a, b)` and `Swap(a, b)`. `Gate::check(n)` tests a gate. `Gate::inverse()` gives its inverse. | Each index is 0 to `n - 1`; the two indexes of a two-qubit gate differ. |

**Result:** `Result<(), Error>`. On success the tableau in `t` holds the new operation.

**Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `InvalidInput` | A qubit index is too large, or a two-qubit gate has equal qubits (name `gate`). | Correct the gate. The tableau does not change. |

**Example:**

```rust
use ricemath_pauli::{Gate, Tableau, apply_gate};
let mut bits = [0u64; 8];
let mut signs = [0u64; 1];
let mut t = Tableau::identity(2, &mut bits[..], &mut signs[..])?;
apply_gate(&mut t, Gate::Cx(0, 1))?;
println!("{t}");
```

Printed result:

```text
+XX,+IX,+ZI,+ZZ
```

**Method:** It checks the gate and calls the function for that gate.

### `apply_circuit`

**In plain words:** Adds a whole list of gates to a tableau. It checks all gates first, so a bad list changes nothing.

**Call:**

```rust,ignore
pub fn apply_circuit<S: AsRef<[u64]> + AsMut<[u64]>>(
    t: &mut Tableau<S>,
    gates: &[Gate],
) -> Result<(), Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | `&mut Tableau<S>` | none | The tableau to change. | `S` is `u64` storage. |
| `gates` | `&[Gate]` | gates, in time order | The circuit. | Each gate is valid for `n` qubits. |

**Result:** `Result<(), Error>`. On success the tableau in `t` holds the new operation. The gates run in list order.

**Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `InvalidInput` | A gate has a qubit index that is too large, or equal qubits in a two-qubit gate (name `gate`). | Correct that gate. The function checks all gates first, so the tableau does not change. |

**Example:**

```rust
use ricemath_pauli::{Gate, Tableau, apply_circuit};
let mut bits = [0u64; 8];
let mut signs = [0u64; 1];
let mut t = Tableau::identity(2, &mut bits[..], &mut signs[..])?;
apply_circuit(&mut t, &[Gate::H(0), Gate::Cx(0, 1)])?;
println!("{t}");
```

Printed result:

```text
+ZI,+IX,+XX,+ZZ
```

**Method:** It checks each gate, then applies them in order.

### `conjugate`

**In plain words:** Tells you what a Clifford operation does to a Pauli string. Use it to follow an error through a circuit.

**Call:**

```rust,ignore
pub fn conjugate<A, B, S>(
    t: &Tableau<A>,
    p: &Pauli<B>,
    out: &mut Pauli<S>,
) -> Result<(), Error>
where
    A: AsRef<[u64]>,
    B: AsRef<[u64]>,
    S: AsRef<[u64]> + AsMut<[u64]>,
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | `&Tableau<A>` | none | The Clifford operation `C`. | Same `n` as `p`. |
| `p` | `&Pauli<B>` | none | The Pauli string `P`. | Same `n` as `t`. |
| `out` | `&mut Pauli<S>` | none | Receives the result. | Same `n` as `t`. |

**Result:** `Result<(), Error>`. On success `out` holds `C P C^dagger`, with its exact phase.

**Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `SizeMismatch` | `p` or `out` has another number of qubits than `t`. | Use the same number of qubits. `out` does not change. |

**Example:**

```rust
use ricemath_pauli::{
    Gate,
    Pauli,
    Phase,
    Tableau,
    apply_circuit,
    conjugate,
};
let mut bits = [0u64; 8];
let mut signs = [0u64; 1];
let mut t = Tableau::identity(2, &mut bits[..], &mut signs[..])?;
apply_circuit(&mut t, &[Gate::H(0), Gate::Cx(0, 1)])?;
let p = Pauli::new(2, Phase::ONE, [1u64], [0u64])?;
let mut out = Pauli::identity(2, [0u64], [0u64])?;
conjugate(&t, &p, &mut out)?;
println!("{p} becomes {out}");
```

Printed result:

```text
+XI becomes +ZI
```

**Method:** It multiplies the rows of the tableau that match the letters of `p`.

### `compose`

**In plain words:** Joins two Clifford operations into one. The first runs before the second. Use it to merge two circuits into one tableau.

**Call:**

```rust,ignore
pub fn compose<A, B, S>(
    first: &Tableau<A>,
    second: &Tableau<B>,
    out: &mut Tableau<S>,
) -> Result<(), Error>
where
    A: AsRef<[u64]>,
    B: AsRef<[u64]>,
    S: AsRef<[u64]> + AsMut<[u64]>,
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `first` | `&Tableau<A>` | none | The operation that runs first. | Same `n` as the others. |
| `second` | `&Tableau<B>` | none | The operation that runs second. | Same `n` as the others. |
| `out` | `&mut Tableau<S>` | none | Receives the result. | Same `n` as the others. |

**Result:** `Result<(), Error>`. On success `out` holds `second * first`: first, then second.

**Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `SizeMismatch` | `second` or `out` has another number of qubits than `first`. | Use the same number of qubits. `out` does not change. |

**Example:**

```rust
use ricemath_pauli::{Tableau, apply_h, apply_s, compose};
let (mut b1, mut s1) = ([0u64; 4], [0u64; 1]);
let (mut b2, mut s2) = ([0u64; 4], [0u64; 1]);
let (mut b3, mut s3) = ([0u64; 4], [0u64; 1]);
let mut first = Tableau::identity(1, &mut b1[..], &mut s1[..])?;
let mut second = Tableau::identity(1, &mut b2[..], &mut s2[..])?;
let mut out = Tableau::identity(1, &mut b3[..], &mut s3[..])?;
apply_h(&mut first, 0)?;
apply_s(&mut second, 0)?;
compose(&first, &second, &mut out)?;
println!("{out}");
```

Printed result:

```text
+Z,+Y
```

**Method:** It conjugates each row of `first` by `second`.

### `inverse`

**In plain words:** Gives the operation that undoes a Clifford operation. Use it to run a circuit backward.

**Call:**

```rust,ignore
pub fn inverse<A: AsRef<[u64]>, S: AsRef<[u64]> + AsMut<[u64]>>(
    t: &Tableau<A>,
    out: &mut Tableau<S>,
) -> Result<(), Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | `&Tableau<A>` | none | The operation to undo. | Same `n` as `out`. |
| `out` | `&mut Tableau<S>` | none | Receives the inverse. | Same `n` as `t`. |

**Result:** `Result<(), Error>`. On success `out` holds the inverse operation, up to a global phase.

**Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `SizeMismatch` | `out` has another number of qubits than `t`. | Use the same number of qubits. `out` does not change. |

**Example:**

```rust
use ricemath_pauli::{Tableau, apply_s, inverse};
let (mut b1, mut s1) = ([0u64; 4], [0u64; 1]);
let (mut b2, mut s2) = ([0u64; 4], [0u64; 1]);
let mut t = Tableau::identity(1, &mut b1[..], &mut s1[..])?;
let mut out = Tableau::identity(1, &mut b2[..], &mut s2[..])?;
apply_s(&mut t, 0)?;
inverse(&t, &mut out)?;
println!("{out}");
```

Printed result:

```text
-Y,+Z
```

**Method:** It transposes the symplectic bit matrix and fixes the signs.

### `synthesis_bound`

**In plain words:** Tells you how many gates you must make room for before you ask for a circuit. It is an upper limit.

**Call:**

```rust,ignore
pub fn synthesis_bound(n: usize) -> Result<usize, Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `usize` | qubits | Number of qubits. | 1 to 16384 (`MAX_QUBITS`). |

**Result:** `Result<usize, Error>`, in gates: `(5 n^2 + 7 n) / 2`.

**Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `InvalidInput` | `n` is 0 or more than 16384. | Use a qubit count from 1 to 16384. |

**Example:**

```rust
use ricemath_pauli::synthesis_bound;
println!("{}", synthesis_bound(2)?);
```

Printed result:

```text
17
```

**Method:** It checks `n` and evaluates the formula `(5 n^2 + 7 n) / 2` with whole numbers.

### `synthesize`

**In plain words:** Builds a circuit of gates for a Clifford operation that you have as a tableau. Use it to turn a table into steps that a machine can run.

**Call:**

```rust,ignore
pub fn synthesize<A: AsRef<[u64]>, S: AsRef<[u64]> + AsMut<[u64]>>(
    t: &Tableau<A>,
    work: &mut Tableau<S>,
    gates: &mut [Gate],
) -> Result<usize, Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | `&Tableau<A>` | none | The operation to build. | Same `n` as `work`. |
| `work` | `&mut Tableau<S>` | none | Scratch tableau. It ends as the identity. | Same `n` as `t`. |
| `gates` | `&mut [Gate]` | gates | Output list. | At least `synthesis_bound(n)` entries. |

**Result:** `Result<usize, Error>`, in gates: the number `m` of gates written to `gates[..m]`. Applied in order to the identity, they give `t`.

**Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `SizeMismatch` | `work` has another number of qubits than `t`. | Use the same number of qubits. Nothing is written. |
| `BufferTooSmall` | `gates` has fewer than `synthesis_bound(n)` entries. | Give a longer list. Nothing is written. |

**Example:**

```rust
use ricemath_pauli::{
    Gate,
    Tableau,
    apply_circuit,
    synthesis_bound,
    synthesize,
};
let mut bits = [0u64; 8];
let mut signs = [0u64; 1];
let mut t = Tableau::identity(2, &mut bits[..], &mut signs[..])?;
apply_circuit(&mut t, &[Gate::H(0), Gate::Cx(0, 1)])?;
let (mut wb, mut ws) = ([0u64; 8], [0u64; 1]);
let mut work = Tableau::identity(2, &mut wb[..], &mut ws[..])?;
let mut gates = [Gate::H(0); 17];
assert_eq!(gates.len(), synthesis_bound(2)?);
let m = synthesize(&t, &mut work, &mut gates)?;
println!("{:?}", &gates[..m]);
```

Printed result:

```text
[H(1), Cx(1, 0), H(1), H(0)]
```

**Method:** Clifford elimination: it clears the rows one qubit at a time with Hadamard, S, CX and swap gates, and it records each gate.

### `random_clifford`

**In plain words:** Makes a random Clifford operation, where each possible operation is equally likely. Use it to test a program with random circuits.

**Call:**

```rust,ignore
pub fn random_clifford<S, R>(
    out: &mut Tableau<S>,
    rng: &mut R,
) -> Result<(), Error>
where
    S: AsRef<[u64]> + AsMut<[u64]>,
    R: FnMut() -> u64,
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `out` | `&mut Tableau<S>` | none | Receives the sample. | 1 to 16384 qubits. |
| `rng` | `&mut R` | `u64` words | A word source. | Independent, uniform words. |

**Result:** `Result<(), Error>`. On success `out` holds a uniform random Clifford operation, if the words are independent and uniform.

**Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `InvalidInput` | One row is not allowed after 1000 draws (name `rng`). | Use a better source. `out` is reset to the identity. |

**Example:**

```rust
use ricemath_pauli::{Tableau, random_clifford};
let mut state = 0x9E37_79B9_7F4A_7C15u64;
let mut rng = || {
    state ^= state << 13;
    state ^= state >> 7;
    state ^= state << 17;
    state
};
let (mut bits, mut signs) = ([0u64; 8], [0u64; 1]);
let mut t = Tableau::identity(2, &mut bits[..], &mut signs[..])?;
random_clifford(&mut t, &mut rng)?;
println!("{t}");
```

Printed result:

```text
-XZ,+ZX,-IX,-YX
```

**Method:** Symplectic Gram-Schmidt sampling: it draws each row at random until it has the correct commutation with the rows before it.

## Errors

Pauli strings and tableaux support 1 through `MAX_QUBITS = 16384` qubits.
A Pauli uses exactly `words(n)` words in each of x and z. Clear the unused bits.
Its phase is `i^k`, with k modulo 4. `(x, z) = (1, 1)` means Y = `i X Z`.
A tableau stores the images of X generators first, then Z generators. Sign bits are separate.
`Tableau::new` checks that these rows form a symplectic basis.

`Result<T>` in the function index means `Result<T, Error>`.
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

Each function section lists the errors of that function.

## Number types

The crate has no floating-point number types: no `f32` and no `f64` in any signature, so there is no rounding error.
The functions use these types:

- `usize` for qubit counts, qubit indexes, lengths and weights.
- `u64` for bit storage, in words of 64 bits. Qubit 0 is the lowest bit.
- `u8` for the symplectic inner product (0 or 1) and `bool` for yes or no results.
- `Phase` for the phase `i^k`, with k modulo 4.
- `Letter` for one letter (`I`, `X`, `Y` or `Z`) and `Gate` for one gate.

You supply storage and formatting sinks.
For random sampling, you also supply independent uniform `u64` words.

## Accuracy

The crate uses only whole numbers and bits, so every result is exact. The checks use exact equality. No tolerance is used.

- **What was compared.** The results of each function were compared with values from three other sources: a bit-level model of the algebra over GF(2) (all sizes), numpy matrices (up to 4 qubits) and exact sympy matrices or product tables. The numpy and sympy values are an independent check of the bit-level model where they exist.
- **Property tests.** Group laws, inverse laws and circuit rebuilds were also tested.
- **Counts.** `product` has 666 comparison rows and 3 error rows. `is_symplectic` has 12256 rows. The synthesis check has 12112 rows. [Validation counts](https://github.com/ricemath/ricemath-pauli/blob/main/docs/validation-report.json) record the checks for each function. They are not independent error estimates.
- **Largest error.** 0. Every comparison is an exact match.
- **Random sampling.** Statistical checks used 24000 samples at 1 qubit (chi-squared 25) and 1152000 samples at 2 qubits (chi-squared 11304). These are statistical checks, not numerical accuracy bounds.
- **Not done.** No comparison with another stabilizer package and no speed measurement is recorded.

## Sources

The code is written new from the mathematical definitions. No code of another library was copied or ported.

- **Methods.** Circuit synthesis uses Clifford elimination. Random sampling uses symplectic Gram-Schmidt. The tableau is the binary symplectic form of a Clifford operation.
- **Test values.** numpy 2.3.5 and sympy 1.14.0 (both BSD-3-Clause) gave values for the checks only.
- **Papers.** The papers by Aaronson and Gottesman (2004), Bravyi and Maslov (2021) and Koenig and Smolin (2014) are named as related references. Their text was not read for the formulas.
- **Stim** (Apache-2.0) is a related stabilizer package. No Stim code was read or copied, and no result was compared with it.

[PROVENANCE.md](https://github.com/ricemath/ricemath-pauli/blob/main/PROVENANCE.md) has the details: each source, its licence and what was read.

## Release notes

Newest first. [CHANGELOG.md](https://github.com/ricemath/ricemath-pauli/blob/main/CHANGELOG.md) has the full list, with the releases in other languages.

### Rust 0.1.1 (2026-12-08)

- Release of the crate `ricemath-pauli` on crates.io, on the same day as 0.1.0.

### Rust 0.1.0 (2026-12-08)

- First release of the crate `ricemath-pauli` on crates.io.
- Pauli strings and Clifford tableaux of qubits, on storage that you own. The crate has no dependency, no floating point, no memory allocation and no unsafe code.
- Types: `Error`, `Phase`, `Letter`, `Pauli`, `Tableau` and `Gate`.
- Pauli strings: `words`, `weight`, `support`, `product`, `commutes`, `symplectic_inner_product`.
- Tableaux: `tableau_bits_len`, `tableau_signs_len`, `is_symplectic`, `parse_tableau`, `write_tableau`.
- Text: `parse_pauli`, `write_pauli`.
- Gates: `apply_h`, `apply_s`, `apply_s_dag`, `apply_x`, `apply_y`, `apply_z`, `apply_cx`, `apply_cz`, `apply_swap`, `apply_gate`, `apply_circuit`.
- Clifford operations: `conjugate`, `compose`, `inverse`, `synthesis_bound`, `synthesize`, `random_clifford`.
- The checked results come from numpy matrices, exact sympy values and a bit-level model. The file `docs/validation-report.json` lists them for each function.

## Help

Found a fault, or need help? Open an issue on the [issues page](https://github.com/ricemath/ricemath-pauli/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-pauli/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-pauli/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
