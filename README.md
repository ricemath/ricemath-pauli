# ricemath-pauli

**Languages:** [Rust](https://github.com/ricemath/ricemath-pauli/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-pauli/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-pauli/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-pauli/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-pauli/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-pauli/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-pauli/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-pauli/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-pauli/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-pauli/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-pauli/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-pauli/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-pauli/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-pauli/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-pauli/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-pauli/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-pauli/blob/main/docs/pages/under-construction.md#vb)

This library helps you work with the building blocks of quantum computers.
A quantum computer has parts called qubits. A qubit is the quantum version of a bit.
Engineers must often check what a circuit of simple steps does to a qubit.
This library gives the exact answer for a large family of such circuits.
It uses only whole numbers and bits, so the answers have no rounding errors.
Researchers and software teams use it to test quantum error correction and to build simulators.
Example: you write a circuit of 3 qubits with 10 steps. You ask what the circuit does to the string `XZI`. The library gives the new string, for example `-YZZ`, at once.

This crate is the Rust version of the library.
It uses the binary symplectic representation, Clifford elimination and symplectic Gram-Schmidt sampling.

- `no_std` without default features.
- No allocation: you supply all storage.
- No unsafe code.
- No dependencies.
- No `f32` or `f64` API: results use bits and integers, with exact phases and no tolerance.

Words to know:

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

## Install

Run this command in your project:

```sh
cargo add ricemath-pauli
```

Or add this line below `[dependencies]` in `Cargo.toml`:

```toml
ricemath-pauli = "0.1"
```

- Releases: 0.1.0 and 0.1.1, both on crates.io, both from 2026-12-08.
- Rust version: 1.85 or later (edition 2024).
- Platforms: the code uses only bits and integers, so it does not depend on the machine. The release check is set up for Linux (x86_64 and aarch64), macOS (arm64), Windows (x86_64), and two other processor types (s390x and riscv64) under emulation. See the [platform notes](https://github.com/ricemath/ricemath-pauli/blob/main/docs/platforms.md).
- For `no_std`, set `default-features = false` on the dependency.
- Import the names that you need. Example: `use ricemath_pauli::{Pauli, Phase, commutes, product};`

For other languages, use the Languages line at the top of this page.

## Quick start

This program multiplies `XYZ` by `ZZI` and prints the result. Qubit 0 is the first letter and the lowest bit.

```rust
use ricemath_pauli::{Pauli, parse_pauli, product, write_pauli};

fn main() -> Result<(), ricemath_pauli::Error> {
    let mut xa = [0u64; 1];
    let mut za = [0u64; 1];
    let mut xb = [0u64; 1];
    let mut zb = [0u64; 1];
    let a = parse_pauli("+XYZ", &mut xa, &mut za)?;
    let b = parse_pauli("+ZZI", &mut xb, &mut zb)?;
    let mut out = Pauli::identity(3, [0u64; 1], [0u64; 1])?;
    product(&a, &b, &mut out)?;
    let mut text = String::new();
    write_pauli(&out, &mut text).ok();
    println!("{text}");
    Ok(())
}
```

```text
PENDING
```

This program asks for the product of two strings with different qubit counts. It shows the error.

```rust
use ricemath_pauli::{Pauli, parse_pauli, product};

fn main() {
    let mut xa = [0u64; 1];
    let mut za = [0u64; 1];
    let mut xb = [0u64; 1];
    let mut zb = [0u64; 1];
    let a = parse_pauli("+XYZ", &mut xa, &mut za).unwrap();
    let b = parse_pauli("+ZZ", &mut xb, &mut zb).unwrap();
    let mut out = Pauli::identity(3, [0u64; 1], [0u64; 1]).unwrap();
    if let Err(error) = product(&a, &b, &mut out) {
        println!("error: {error}");
    }
}
```

```text
PENDING
```

## Functions

These guides show how to do common tasks:

- [Multiply Pauli strings and test commutation](https://github.com/ricemath/ricemath-pauli/blob/main/docs/guide/multiply-pauli-strings.md)
- [Parse and write Pauli strings and Clifford tableaux](https://github.com/ricemath/ricemath-pauli/blob/main/docs/guide/parse-pauli-strings-and-clifford-tableaux.md)
- [Apply Clifford gates and circuits](https://github.com/ricemath/ricemath-pauli/blob/main/docs/guide/apply-clifford-gates-and-circuits.md)
- [Conjugate Pauli strings and compose Clifford tableaux](https://github.com/ricemath/ricemath-pauli/blob/main/docs/guide/conjugate-pauli-strings-and-compose-clifford-tableaux.md)
- [Synthesize Clifford circuits](https://github.com/ricemath/ricemath-pauli/blob/main/docs/guide/synthesize-clifford-circuits.md)
- [Sample uniform random Clifford tableaux](https://github.com/ricemath/ricemath-pauli/blob/main/docs/guide/sample-uniform-random-clifford-tableaux.md)

Algebraic results have no unit. Sizes count qubits, gates, bits or `u64` words. Text positions count bytes.
For a function that changes storage, `()` means success. The result is then in your storage.
A qubit count `n` is from 1 to 16384 unless a line says more. Qubit 0 is the lowest bit.
`Result<T>` means `Result<T, Error>`. The index links to one section for each function.
The section of the first function that uses a type describes that type.
The `single` module has the square-root X and Y gates and their adjoints. The crate root does not export them as free functions.

| Function | What it does |
|---|---|
| [`words`](#words) | Tells you how many 64-bit blocks you need to hold one bit for each of `n` qubits. |
| [`tableau_bits_len`](#tableau_bits_len) | Tells you how long the `bits` storage of a tableau must be. |
| [`tableau_signs_len`](#tableau_signs_len) | Tells you how long the `signs` storage of a tableau must be. |
| [`is_symplectic`](#is_symplectic) | Tells you if the bits of a table can come from a real Clifford operation. |
| [`Pauli::new`](#paulinew) | Makes a Pauli string from bits that you already have. |
| [`Pauli::identity`](#pauliidentity) | Makes the string of all `I` letters with phase `+1`. |
| [`weight`](#weight) | Tells you how many qubits a Pauli string changes. |
| [`support`](#support) | Gives you the list of qubits that a Pauli string changes. |
| [`product`](#product) | Multiplies two Pauli strings and gives the exact phase of the result. |
| [`commutes`](#commutes) | Tells you if two Pauli strings can swap places without a sign change. |
| [`symplectic_inner_product`](#symplectic_inner_product) | Gives 0 when two Pauli strings commute and 1 when they anticommute. |
| [`parse_pauli`](#parse_pauli) | Reads a Pauli string from text such as `-XZI`. |
| [`write_pauli`](#write_pauli) | Writes a Pauli string as text, such as `+iXYZI`. |
| [`parse_tableau`](#parse_tableau) | Reads a Clifford operation from text such as `+Z,+X`. |
| [`write_tableau`](#write_tableau) | Writes a tableau as text. |
| [`apply_h`](#apply_h) | Adds the Hadamard gate to a tableau. |
| [`apply_s`](#apply_s) | Adds the phase gate S to a tableau. |
| [`apply_s_dag`](#apply_s_dag) | Adds the gate that undoes S. |
| [`apply_x`](#apply_x) | Adds the Pauli `X` gate, the bit flip, to a tableau. |
| [`apply_y`](#apply_y) | Adds the Pauli `Y` gate to a tableau. |
| [`apply_z`](#apply_z) | Adds the Pauli `Z` gate, the phase flip, to a tableau. |
| [`apply_cx`](#apply_cx) | Adds the controlled-NOT gate. |
| [`apply_cz`](#apply_cz) | Adds the controlled-Z gate. |
| [`apply_swap`](#apply_swap) | Adds a swap of two qubits. |
| [`apply_gate`](#apply_gate) | Adds one gate of any kind to a tableau. |
| [`apply_circuit`](#apply_circuit) | Adds a whole list of gates to a tableau. |
| [`conjugate`](#conjugate) | Tells you what a Clifford operation does to a Pauli string. |
| [`compose`](#compose) | Joins two Clifford operations into one. |
| [`inverse`](#inverse) | Gives the operation that undoes a Clifford operation. |
| [`synthesis_bound`](#synthesis_bound) | Tells you how many gates you must make room for before you ask for a circuit. |
| [`synthesize`](#synthesize) | Builds a circuit of gates for a Clifford operation that you have as a tableau. |
| [`random_clifford`](#random_clifford) | Makes a random Clifford operation, where each possible operation is equally likely. |

### `words`

- **In plain words:** Tells you how many 64-bit blocks you need to hold one bit for each of `n` qubits. Use it before you make storage for a Pauli string.
- **Call:**

```rust
pub const fn words(n: usize) -> usize
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `usize` | bits or qubits | A bit count. | Any `usize`. |

- **Result:** `usize`, in `u64` words. It is `n` divided by 64, rounded up.
- **Errors:** none. This function never fails.

- **Example:**

```rust
use ricemath_pauli::words;
println!("{}", words(100));
```

```text
PENDING
```

- **Method:** It divides `n` by 64 and rounds up.

### `tableau_bits_len`

- **In plain words:** Tells you how long the `bits` storage of a tableau must be. Use it before you make a tableau.
- **Call:**

```rust
pub fn tableau_bits_len(n: usize) -> Result<usize, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `usize` | qubits | The qubit count. | 1 to 16384. |

- **Result:** `usize`, in `u64` words: `4 * n * words(n)`.
- **Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `InvalidInput` | `n` is 0 or more than 16384. | Use 1 to 16384 qubits. |

- **Example:**

```rust
use ricemath_pauli::tableau_bits_len;
println!("{}", tableau_bits_len(3)?);
```

```text
PENDING
```

- **Method:** It checks `n` and then multiplies.

### `tableau_signs_len`

- **In plain words:** Tells you how long the `signs` storage of a tableau must be. There is one sign for each of the `2n` rows.
- **Call:**

```rust
pub fn tableau_signs_len(n: usize) -> Result<usize, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `usize` | qubits | The qubit count. | 1 to 16384. |

- **Result:** `usize`, in `u64` words: `words(2 * n)`.
- **Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `InvalidInput` | `n` is 0 or more than 16384. | Use 1 to 16384 qubits. |

- **Example:**

```rust
use ricemath_pauli::tableau_signs_len;
println!("{}", tableau_signs_len(3)?);
```

```text
PENDING
```

- **Method:** It checks `n` and then rounds `2n` bits up to words.

### `is_symplectic`

- **In plain words:** Tells you if the bits of a table can come from a real Clifford operation. Use it to check data that you read from a file or from a user.
- **Call:**

```rust
pub fn is_symplectic(n: usize, bits: &[u64]) -> Result<bool, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `usize` | qubits | The qubit count. | 1 to 16384. |
| `bits` | `&[u64]` | `u64` words | The row bits of a tableau. | Exactly `tableau_bits_len(n)` words. No bit set at or above `n`. |

- **Result:** `bool`. `true` when the rows obey the symplectic rule. `false` when they do not.
- **Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `InvalidInput` | `n` is out of range, or a bit at or above `n` is set. | Use 1 to 16384 qubits and clear the unused bits. |
| `SizeMismatch` | `bits` has the wrong length. | Give exactly `tableau_bits_len(n)` words. |

- **Example:**

```rust
use ricemath_pauli::{Tableau, is_symplectic};
let t = Tableau::identity(2, vec![0u64; 8], vec![0u64; 1])?;
println!("{}", is_symplectic(2, t.bits())?);
```

```text
PENDING
```

- **Method:** It checks the commutation of each pair of rows with bit operations.

### `Pauli::new`

- **In plain words:** Makes a Pauli string from bits that you already have. Use it when your data is in bit form.
- **Call:**

```rust
pub fn new(n: usize, phase: Phase, x: S, z: S) -> Result<Pauli<S>, Error>
where
    S: AsRef<[u64]>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `usize` | qubits | The qubit count. | 1 to 16384. |
| `phase` | `Phase` | none | The phase `i^k`. | `Phase::ONE`, `Phase::I`, `Phase::MINUS_ONE` or `Phase::MINUS_I`. |
| `x` | `S` | `u64` words | The x bits. Qubit 0 is the lowest bit. | Exactly `words(n)` words. No bit set at or above `n`. |
| `z` | `S` | `u64` words | The z bits. A `Y` sets both the x bit and the z bit. | Exactly `words(n)` words. No bit set at or above `n`. |

- **Result:** A `Pauli<S>` that uses your storage. Read it with `n()`, `phase()`, `x()` and `z()`. `letter(q)` gives a `Letter` (`I`, `X`, `Y` or `Z`).
  `Phase` holds `k` modulo 4. Its constants are `ONE`, `I`, `MINUS_ONE` and `MINUS_I`.
- **Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `InvalidInput` | `n` is out of range, or a bit at or above `n` is set. | Use 1 to 16384 qubits and clear the unused bits. |
| `SizeMismatch` | `x` or `z` has the wrong length. | Give exactly `words(n)` words to each. |

- **Example:**

```rust
use ricemath_pauli::{Pauli, Phase, write_pauli};
let p = Pauli::new(3, Phase::ONE, [0b011u64], [0b110u64])?;
let mut s = String::new();
write_pauli(&p, &mut s)?;
println!("{s}");
```

```text
PENDING
```

- **Method:** It checks the sizes and the unused bits, then keeps the storage.

### `Pauli::identity`

- **In plain words:** Makes the string of all `I` letters with phase `+1`. Use it to get a clean string to write a result into.
- **Call:**

```rust
pub fn identity(n: usize, x: S, z: S) -> Result<Pauli<S>, Error>
where
    S: AsRef<[u64]> + AsMut<[u64]>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `usize` | qubits | The qubit count. | 1 to 16384. |
| `x` | `S` | `u64` words | Storage for the x bits. The call clears it. | Exactly `words(n)` words. |
| `z` | `S` | `u64` words | Storage for the z bits. The call clears it. | Exactly `words(n)` words. |

- **Result:** A `Pauli<S>` with phase `+1` and letter `I` on each qubit.
- **Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `InvalidInput` | `n` is out of range. | Use 1 to 16384 qubits. |
| `SizeMismatch` | `x` or `z` has the wrong length. | Give exactly `words(n)` words to each. |

- **Example:**

```rust
use ricemath_pauli::{Pauli, write_pauli};
let p = Pauli::identity(4, [7u64], [7u64])?;
let mut s = String::new();
write_pauli(&p, &mut s)?;
println!("{s}");
```

```text
PENDING
```

- **Method:** It checks the sizes and sets all bits to 0.

### `weight`

- **In plain words:** Tells you how many qubits a Pauli string changes. Use it to measure how large an error is.
- **Call:**

```rust
pub fn weight<S: AsRef<[u64]>>(p: &Pauli<S>) -> usize
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `&Pauli<S>` | none | A Pauli string. | None. |

- **Result:** `usize`, in qubits. It counts the letters that are not `I`.
- **Errors:** none. This function never fails.

- **Example:**

```rust
use ricemath_pauli::{parse_pauli, weight};
let mut x = [0u64; 1];
let mut z = [0u64; 1];
let p = parse_pauli("-XIZY", &mut x, &mut z)?;
println!("{}", weight(&p));
```

```text
PENDING
```

- **Method:** It counts the qubits where the `x` bit or the `z` bit is set.

### `support`

- **In plain words:** Gives you the list of qubits that a Pauli string changes. Use it to find where an error sits.
- **Call:**

```rust
pub fn support<S: AsRef<[u64]>>(p: &Pauli<S>) -> Support<'_>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `&Pauli<S>` | none | A Pauli string. | None. |

- **Result:** `Support`, an iterator. It gives the qubit indices (`usize`) of the letters that are not `I`, from low to high.
- **Errors:** none. This function never fails.

- **Example:**

```rust
use ricemath_pauli::{parse_pauli, support};
let mut x = [0u64; 1];
let mut z = [0u64; 1];
let p = parse_pauli("-XIZY", &mut x, &mut z)?;
let list: Vec<usize> = support(&p).collect();
println!("{list:?}");
```

```text
PENDING
```

- **Method:** It scans the combined `x` and `z` bits for set bits.

### `product`

- **In plain words:** Multiplies two Pauli strings and gives the exact phase of the result. Use it when you join two errors or two checks.
- **Call:**

```rust
pub fn product<A, B, S>(a: &Pauli<A>, b: &Pauli<B>, out: &mut Pauli<S>) -> Result<(), Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `&Pauli<A>` | none | A Pauli string. | Same qubit count as the other strings. |
| `b` | `&Pauli<B>` | none | A Pauli string. | Same qubit count as the other strings. |
| `out` | `&mut Pauli<S>` | none | Where the result goes. | Same qubit count as `a`. |

- **Result:** `()`. `out` holds `a` times `b`, with the exact phase.
- **Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `SizeMismatch` | `b` or `out` has another qubit count. | Make all values use the same qubit count. |

- **Example:**

```rust
use ricemath_pauli::{Pauli, parse_pauli, product, write_pauli};
let mut xa = [0u64; 1];
let mut za = [0u64; 1];
let mut xb = [0u64; 1];
let mut zb = [0u64; 1];
let a = parse_pauli("+XYZ", &mut xa, &mut za)?;
let b = parse_pauli("+ZZI", &mut xb, &mut zb)?;
let mut out = Pauli::identity(3, [0u64; 1], [0u64; 1])?;
product(&a, &b, &mut out)?;
let mut s = String::new();
write_pauli(&out, &mut s)?;
println!("{s}");
```

```text
PENDING
```

- **Method:** It combines the bits with exclusive or and counts the phase turns from the letters.

### `commutes`

- **In plain words:** Tells you if two Pauli strings can swap places without a sign change. Use it to test if two checks can be measured together.
- **Call:**

```rust
pub fn commutes<A, B>(a: &Pauli<A>, b: &Pauli<B>) -> Result<bool, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `&Pauli<A>` | none | A Pauli string. | Same qubit count as the other strings. |
| `b` | `&Pauli<B>` | none | A Pauli string. | Same qubit count as the other strings. |

- **Result:** `bool`. `true` when the strings commute. `false` when they anticommute.
- **Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `SizeMismatch` | `b` has another qubit count. | Make all values use the same qubit count. |

- **Example:**

```rust
use ricemath_pauli::{commutes, parse_pauli};
let mut xa = [0u64; 1];
let mut za = [0u64; 1];
let mut xb = [0u64; 1];
let mut zb = [0u64; 1];
let a = parse_pauli("+XX", &mut xa, &mut za)?;
let b = parse_pauli("+ZZ", &mut xb, &mut zb)?;
println!("{}", commutes(&a, &b)?);
```

```text
PENDING
```

- **Method:** It computes the symplectic inner product and tests whether it is 0.

### `symplectic_inner_product`

- **In plain words:** Gives 0 when two Pauli strings commute and 1 when they anticommute. Use it when you want a number, for example to fill a matrix.
- **Call:**

```rust
pub fn symplectic_inner_product<A, B>(a: &Pauli<A>, b: &Pauli<B>) -> Result<u8, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `&Pauli<A>` | none | A Pauli string. | Same qubit count as the other strings. |
| `b` | `&Pauli<B>` | none | A Pauli string. | Same qubit count as the other strings. |

- **Result:** `u8`, in bits. It is 0 when the strings commute and 1 when they anticommute.
- **Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `SizeMismatch` | `b` has another qubit count. | Make all values use the same qubit count. |

- **Example:**

```rust
use ricemath_pauli::{parse_pauli, symplectic_inner_product};
let mut xa = [0u64; 1];
let mut za = [0u64; 1];
let mut xb = [0u64; 1];
let mut zb = [0u64; 1];
let a = parse_pauli("+XI", &mut xa, &mut za)?;
let b = parse_pauli("+ZI", &mut xb, &mut zb)?;
println!("{}", symplectic_inner_product(&a, &b)?);
```

```text
PENDING
```

- **Method:** It takes the parity of the bits of `x_a` with `z_b` and of `z_a` with `x_b`.

### `parse_pauli`

- **In plain words:** Reads a Pauli string from text such as `-XZI`. Use it to take input from a file or a person.
- **Call:**

```rust
pub fn parse_pauli<'a>(s: &str, x: &'a mut [u64], z: &'a mut [u64]) -> Result<Pauli<&'a mut [u64]>, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `s` | `&str` | text | The Pauli string as text. | An optional sign (`+`, `-`, `+i`, `-i` or `i`), then 1 to 16384 upper case letters `I`, `X`, `Y`, `Z`. No spaces. |
| `x` | `&mut [u64]` | `u64` words | Storage for the x bits. | At least `words(n)` words, with `n` the letter count. |
| `z` | `&mut [u64]` | `u64` words | Storage for the z bits. | At least `words(n)` words. |

- **Result:** A `Pauli<&mut [u64]>` in your storage. The first letter is qubit 0.
- **Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `Parse` | The text has a bad byte or no letter. `position` is a byte offset. | Correct the text at that byte. |
| `InvalidInput` | The text has more than 16384 letters. | Use at most 16384 letters. |
| `BufferTooSmall` | `x` or `z` is too short. | Give at least `words(n)` words to each. Nothing is written. |

- **Example:**

```rust
use ricemath_pauli::{parse_pauli, write_pauli};
let mut x = [0u64; 1];
let mut z = [0u64; 1];
let p = parse_pauli("+iXYZI", &mut x, &mut z)?;
let mut s = String::new();
write_pauli(&p, &mut s)?;
println!("{s} {:?}", p.phase());
```

```text
PENDING
```

- **Method:** It reads the sign and then sets the `x` and `z` bits for each letter.

### `write_pauli`

- **In plain words:** Writes a Pauli string as text, such as `+iXYZI`. Use it to show a result or to save it.
- **Call:**

```rust
pub fn write_pauli<S: AsRef<[u64]>, W: core::fmt::Write>(p: &Pauli<S>, w: &mut W) -> core::fmt::Result
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `&Pauli<S>` | none | The Pauli string to write. | None. |
| `w` | `&mut W` | none | A text sink that implements `core::fmt::Write`. | None. |

- **Result:** `core::fmt::Result`. The sink gets the sign (`+`, `+i`, `-` or `-i`) and one letter for each qubit, qubit 0 first.
- **Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `core::fmt::Error` | The sink cannot take the next character. This is not a crate `Error`. | Give the sink more room, or use another sink. |

- **Example:**

```rust
use ricemath_pauli::{Pauli, Phase, write_pauli};
let p = Pauli::new(2, Phase::MINUS_I, [0b01u64], [0b10u64])?;
let mut s = String::new();
write_pauli(&p, &mut s)?;
println!("{s}");
```

```text
PENDING
```

- **Method:** It writes the sign from the phase and then one letter for each qubit.

### `parse_tableau`

- **In plain words:** Reads a Clifford operation from text such as `+Z,+X`. Use it to load a saved operation.
- **Call:**

```rust
pub fn parse_tableau<'a>(s: &str, bits: &'a mut [u64], signs: &'a mut [u64]) -> Result<Tableau<&'a mut [u64]>, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `s` | `&str` | text | `2n` rows with commas between them. | Each row is a sign and `n` letters. At most 16384 qubits. |
| `bits` | `&mut [u64]` | `u64` words | Storage for the row bits. | At least `tableau_bits_len(n)` words. |
| `signs` | `&mut [u64]` | `u64` words | Storage for the row signs. | At least `tableau_signs_len(n)` words. |

- **Result:** A `Tableau<&mut [u64]>` in your storage. Rows `0` to `n - 1` are the images of the X generators. Rows `n` to `2n - 1` are the images of the Z generators. Read it with `n()`, `bits()`, `signs()` and `row(r)`.
- **Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `Parse` | The text is bad. `position` is a byte offset. | Correct the text at that byte. |
| `InvalidInput` | `n` is above 16384. | Use at most 16384 qubits. |
| `BufferTooSmall` | A buffer is too short. | Give the lengths that the two `*_len` functions return. |
| `NotSymplectic` | The rows are not a symplectic basis. The buffers are already written. | Correct the rows. |

- **Example:**

```rust
use ricemath_pauli::{parse_tableau, write_tableau};
let mut bits = [0u64; 4];
let mut signs = [0u64; 1];
let t = parse_tableau("+Z,+X", &mut bits, &mut signs)?;
let mut s = String::new();
write_tableau(&t, &mut s)?;
println!("{} {s}", t.n());
```

```text
PENDING
```

- **Method:** It checks the whole text first, then sets the bits and signs, then checks the symplectic rule.

### `write_tableau`

- **In plain words:** Writes a tableau as text. Use it to save or to show a Clifford operation.
- **Call:**

```rust
pub fn write_tableau<S: AsRef<[u64]>, W: core::fmt::Write>(t: &Tableau<S>, w: &mut W) -> core::fmt::Result
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | `&Tableau<S>` | none | The tableau to write. | None. |
| `w` | `&mut W` | none | A text sink that implements `core::fmt::Write`. | None. |

- **Result:** `core::fmt::Result`. The sink gets the `2n` rows, separated by commas. Each row is a sign and one letter for each qubit.
- **Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `core::fmt::Error` | The sink cannot take the next character. This is not a crate `Error`. | Give the sink more room, or use another sink. |

- **Example:**

```rust
use ricemath_pauli::{Tableau, write_tableau};
let mut t = Tableau::identity(2, vec![0u64; 8], vec![0u64; 1])?;
let mut s = String::new();
write_tableau(&t, &mut s)?;
println!("{s}");
```

```text
PENDING
```

- **Method:** It writes each row as a sign and letters.

### `apply_h`

- **In plain words:** Adds the Hadamard gate to a tableau. The Hadamard gate swaps the roles of `X` and `Z` on one qubit.
- **Call:**

```rust
pub fn apply_h<S: AsRef<[u64]> + AsMut<[u64]>>(t: &mut Tableau<S>, q: usize) -> Result<(), Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | `&mut Tableau<S>` | none | The tableau to change. | 1 to 16384 qubits. |
| `q` | `usize` | qubit index | The qubit to change. | 0 to `n - 1`. |

- **Result:** `()`. The tableau in `t` holds the result.
- **Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `InvalidInput` | `q` is not below the qubit count. | Use a qubit index from 0 to `n - 1`. The tableau does not change. |

- **Example:**

```rust
use ricemath_pauli::{Tableau, write_tableau, apply_h};
let mut t = Tableau::identity(1, vec![0u64; 4], vec![0u64; 1])?;
apply_h(&mut t, 0)?;
let mut s = String::new();
write_tableau(&t, &mut s)?;
println!("{s}");
```

```text
PENDING
```

- **Method:** It swaps the `x` and `z` bits of qubit `q` in each row and flips the sign when both are set.

### `apply_s`

- **In plain words:** Adds the phase gate S to a tableau. It turns `X` into `Y` on one qubit.
- **Call:**

```rust
pub fn apply_s<S: AsRef<[u64]> + AsMut<[u64]>>(t: &mut Tableau<S>, q: usize) -> Result<(), Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | `&mut Tableau<S>` | none | The tableau to change. | 1 to 16384 qubits. |
| `q` | `usize` | qubit index | The qubit to change. | 0 to `n - 1`. |

- **Result:** `()`. The tableau in `t` holds the result.
- **Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `InvalidInput` | `q` is not below the qubit count. | Use a qubit index from 0 to `n - 1`. The tableau does not change. |

- **Example:**

```rust
use ricemath_pauli::{Tableau, write_tableau, apply_s};
let mut t = Tableau::identity(1, vec![0u64; 4], vec![0u64; 1])?;
apply_s(&mut t, 0)?;
let mut s = String::new();
write_tableau(&t, &mut s)?;
println!("{s}");
```

```text
PENDING
```

- **Method:** It adds the `x` bit to the `z` bit of qubit `q` in each row and flips the sign when both are set.

### `apply_s_dag`

- **In plain words:** Adds the gate that undoes S. Use it to take back an S gate.
- **Call:**

```rust
pub fn apply_s_dag<S: AsRef<[u64]> + AsMut<[u64]>>(t: &mut Tableau<S>, q: usize) -> Result<(), Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | `&mut Tableau<S>` | none | The tableau to change. | 1 to 16384 qubits. |
| `q` | `usize` | qubit index | The qubit to change. | 0 to `n - 1`. |

- **Result:** `()`. The tableau in `t` holds the result.
- **Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `InvalidInput` | `q` is not below the qubit count. | Use a qubit index from 0 to `n - 1`. The tableau does not change. |

- **Example:**

```rust
use ricemath_pauli::{Tableau, write_tableau, apply_s_dag};
let mut t = Tableau::identity(1, vec![0u64; 4], vec![0u64; 1])?;
apply_s_dag(&mut t, 0)?;
let mut s = String::new();
write_tableau(&t, &mut s)?;
println!("{s}");
```

```text
PENDING
```

- **Method:** It uses the same bit change as S with the sign rule for the inverse.

### `apply_x`

- **In plain words:** Adds the Pauli `X` gate, the bit flip, to a tableau.
- **Call:**

```rust
pub fn apply_x<S: AsRef<[u64]> + AsMut<[u64]>>(t: &mut Tableau<S>, q: usize) -> Result<(), Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | `&mut Tableau<S>` | none | The tableau to change. | 1 to 16384 qubits. |
| `q` | `usize` | qubit index | The qubit to change. | 0 to `n - 1`. |

- **Result:** `()`. The tableau in `t` holds the result.
- **Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `InvalidInput` | `q` is not below the qubit count. | Use a qubit index from 0 to `n - 1`. The tableau does not change. |

- **Example:**

```rust
use ricemath_pauli::{Tableau, write_tableau, apply_x};
let mut t = Tableau::identity(1, vec![0u64; 4], vec![0u64; 1])?;
apply_x(&mut t, 0)?;
let mut s = String::new();
write_tableau(&t, &mut s)?;
println!("{s}");
```

```text
PENDING
```

- **Method:** It flips the sign of each row that has `Z` or `Y` on qubit `q`.

### `apply_y`

- **In plain words:** Adds the Pauli `Y` gate to a tableau.
- **Call:**

```rust
pub fn apply_y<S: AsRef<[u64]> + AsMut<[u64]>>(t: &mut Tableau<S>, q: usize) -> Result<(), Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | `&mut Tableau<S>` | none | The tableau to change. | 1 to 16384 qubits. |
| `q` | `usize` | qubit index | The qubit to change. | 0 to `n - 1`. |

- **Result:** `()`. The tableau in `t` holds the result.
- **Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `InvalidInput` | `q` is not below the qubit count. | Use a qubit index from 0 to `n - 1`. The tableau does not change. |

- **Example:**

```rust
use ricemath_pauli::{Tableau, write_tableau, apply_y};
let mut t = Tableau::identity(1, vec![0u64; 4], vec![0u64; 1])?;
apply_y(&mut t, 0)?;
let mut s = String::new();
write_tableau(&t, &mut s)?;
println!("{s}");
```

```text
PENDING
```

- **Method:** It flips the sign of each row that has `X` or `Z` on qubit `q`.

### `apply_z`

- **In plain words:** Adds the Pauli `Z` gate, the phase flip, to a tableau.
- **Call:**

```rust
pub fn apply_z<S: AsRef<[u64]> + AsMut<[u64]>>(t: &mut Tableau<S>, q: usize) -> Result<(), Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | `&mut Tableau<S>` | none | The tableau to change. | 1 to 16384 qubits. |
| `q` | `usize` | qubit index | The qubit to change. | 0 to `n - 1`. |

- **Result:** `()`. The tableau in `t` holds the result.
- **Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `InvalidInput` | `q` is not below the qubit count. | Use a qubit index from 0 to `n - 1`. The tableau does not change. |

- **Example:**

```rust
use ricemath_pauli::{Tableau, write_tableau, apply_z};
let mut t = Tableau::identity(1, vec![0u64; 4], vec![0u64; 1])?;
apply_z(&mut t, 0)?;
let mut s = String::new();
write_tableau(&t, &mut s)?;
println!("{s}");
```

```text
PENDING
```

- **Method:** It flips the sign of each row that has `X` or `Y` on qubit `q`.

### `apply_cx`

- **In plain words:** Adds the controlled-NOT gate. It flips the target qubit when the control qubit is set.
- **Call:**

```rust
pub fn apply_cx<S: AsRef<[u64]> + AsMut<[u64]>>(t: &mut Tableau<S>, control: usize, target: usize) -> Result<(), Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | `&mut Tableau<S>` | none | The tableau to change. | 1 to 16384 qubits. |
| `control` | `usize` | qubit index | The first qubit. | 0 to `n - 1`. |
| `target` | `usize` | qubit index | The second qubit. | 0 to `n - 1`. Not equal to the first. |

- **Result:** `()`. The tableau in `t` holds the result.
- **Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `InvalidInput` | A qubit index is too large, or the two indices are equal. | Use two different indices from 0 to `n - 1`. The tableau does not change. |

- **Example:**

```rust
use ricemath_pauli::{Tableau, write_tableau, apply_cx};
let mut t = Tableau::identity(2, vec![0u64; 8], vec![0u64; 1])?;
apply_cx(&mut t, 0, 1)?;
let mut s = String::new();
write_tableau(&t, &mut s)?;
println!("{s}");
```

```text
PENDING
```

- **Method:** It updates the bits of both qubits in each row and flips the sign by the gate rule.

### `apply_cz`

- **In plain words:** Adds the controlled-Z gate. It flips the phase when both qubits are set. The order of the two qubits does not matter.
- **Call:**

```rust
pub fn apply_cz<S: AsRef<[u64]> + AsMut<[u64]>>(t: &mut Tableau<S>, a: usize, b: usize) -> Result<(), Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | `&mut Tableau<S>` | none | The tableau to change. | 1 to 16384 qubits. |
| `a` | `usize` | qubit index | The first qubit. | 0 to `n - 1`. |
| `b` | `usize` | qubit index | The second qubit. | 0 to `n - 1`. Not equal to the first. |

- **Result:** `()`. The tableau in `t` holds the result.
- **Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `InvalidInput` | A qubit index is too large, or the two indices are equal. | Use two different indices from 0 to `n - 1`. The tableau does not change. |

- **Example:**

```rust
use ricemath_pauli::{Tableau, write_tableau, apply_cz};
let mut t = Tableau::identity(2, vec![0u64; 8], vec![0u64; 1])?;
apply_cz(&mut t, 0, 1)?;
let mut s = String::new();
write_tableau(&t, &mut s)?;
println!("{s}");
```

```text
PENDING
```

- **Method:** It updates the bits of both qubits in each row and flips the sign by the gate rule.

### `apply_swap`

- **In plain words:** Adds a swap of two qubits. Use it to move the contents of two qubits.
- **Call:**

```rust
pub fn apply_swap<S: AsRef<[u64]> + AsMut<[u64]>>(t: &mut Tableau<S>, a: usize, b: usize) -> Result<(), Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | `&mut Tableau<S>` | none | The tableau to change. | 1 to 16384 qubits. |
| `a` | `usize` | qubit index | The first qubit. | 0 to `n - 1`. |
| `b` | `usize` | qubit index | The second qubit. | 0 to `n - 1`. Not equal to the first. |

- **Result:** `()`. The tableau in `t` holds the result.
- **Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `InvalidInput` | A qubit index is too large, or the two indices are equal. | Use two different indices from 0 to `n - 1`. The tableau does not change. |

- **Example:**

```rust
use ricemath_pauli::{Tableau, write_tableau, apply_swap};
let mut t = Tableau::identity(2, vec![0u64; 8], vec![0u64; 1])?;
apply_swap(&mut t, 0, 1)?;
let mut s = String::new();
write_tableau(&t, &mut s)?;
println!("{s}");
```

```text
PENDING
```

- **Method:** It swaps the bits of the two qubits in each row.

### `apply_gate`

- **In plain words:** Adds one gate of any kind to a tableau. Use it when the gate comes from data.
- **Call:**

```rust
pub fn apply_gate<S: AsRef<[u64]> + AsMut<[u64]>>(t: &mut Tableau<S>, gate: Gate) -> Result<(), Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | `&mut Tableau<S>` | none | The tableau to change. | 1 to 16384 qubits. |
| `gate` | `Gate` | none | One gate. | Qubit indices from 0 to `n - 1`. |

- **Result:** `()`. The tableau in `t` holds the result.
  `Gate` is an enum: `H(q)`, `S(q)`, `SDag(q)`, `X(q)`, `Y(q)`, `Z(q)`, `Cx(control, target)`, `Cz(a, b)` and `Swap(a, b)`. Each field is a `usize` qubit index.
- **Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `InvalidInput` | A qubit index is too large, or the two indices of a two-qubit gate are equal. | Use valid indices. The tableau does not change. |

- **Example:**

```rust
use ricemath_pauli::{Gate, Tableau, apply_gate, write_tableau};
let mut t = Tableau::identity(2, vec![0u64; 8], vec![0u64; 1])?;
apply_gate(&mut t, Gate::Cx(0, 1))?;
let mut s = String::new();
write_tableau(&t, &mut s)?;
println!("{s}");
```

```text
PENDING
```

- **Method:** It checks the gate and calls the function for that gate.

### `apply_circuit`

- **In plain words:** Adds a whole list of gates to a tableau. It checks all gates first, so a bad list changes nothing.
- **Call:**

```rust
pub fn apply_circuit<S: AsRef<[u64]> + AsMut<[u64]>>(t: &mut Tableau<S>, gates: &[Gate]) -> Result<(), Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | `&mut Tableau<S>` | none | The tableau to change. | 1 to 16384 qubits. |
| `gates` | `&[Gate]` | gates | The gates, in time order. | Qubit indices from 0 to `n - 1`. |

- **Result:** `()`. The tableau in `t` holds the result of all gates.
- **Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `InvalidInput` | Some gate has a bad index, or equal indices. | Correct the list. The call checks all gates first, so the tableau does not change. |

- **Example:**

```rust
use ricemath_pauli::{Gate, Tableau, apply_circuit, write_tableau};
let mut t = Tableau::identity(2, vec![0u64; 8], vec![0u64; 1])?;
apply_circuit(&mut t, &[Gate::H(0), Gate::Cx(0, 1)])?;
let mut s = String::new();
write_tableau(&t, &mut s)?;
println!("{s}");
```

```text
PENDING
```

- **Method:** It checks each gate and then applies them in order.

### `conjugate`

- **In plain words:** Tells you what a Clifford operation does to a Pauli string. Use it to follow an error through a circuit.
- **Call:**

```rust
pub fn conjugate<A, B, S>(t: &Tableau<A>, p: &Pauli<B>, out: &mut Pauli<S>) -> Result<(), Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | `&Tableau<A>` | none | The tableau to read. | 1 to 16384 qubits. |
| `p` | `&Pauli<B>` | none | The Pauli string to change. | Same qubit count as `t`. |
| `out` | `&mut Pauli<S>` | none | Where the result goes. | Same qubit count as `t`. |

- **Result:** `()`. `out` holds `C p C^dagger`, with the exact phase.
- **Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `SizeMismatch` | `p` or `out` has another qubit count. | Make all values use the same qubit count. |

- **Example:**

```rust
use ricemath_pauli::{Gate, Pauli, Tableau, apply_circuit, conjugate, parse_pauli, write_pauli};
let mut t = Tableau::identity(2, vec![0u64; 8], vec![0u64; 1])?;
apply_circuit(&mut t, &[Gate::H(0), Gate::Cx(0, 1)])?;
let mut xp = [0u64; 1];
let mut zp = [0u64; 1];
let p = parse_pauli("+XI", &mut xp, &mut zp)?;
let mut out = Pauli::identity(2, [0u64; 1], [0u64; 1])?;
conjugate(&t, &p, &mut out)?;
let mut s = String::new();
write_pauli(&out, &mut s)?;
println!("{s}");
```

```text
PENDING
```

- **Method:** It multiplies the rows of the tableau that match the letters of `p`.

### `compose`

- **In plain words:** Joins two Clifford operations into one. The first runs before the second. Use it to merge two circuits into one tableau.
- **Call:**

```rust
pub fn compose<A, B, S>(first: &Tableau<A>, second: &Tableau<B>, out: &mut Tableau<S>) -> Result<(), Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `first` | `&Tableau<A>` | none | The operation that runs first. | 1 to 16384 qubits. |
| `second` | `&Tableau<B>` | none | The operation that runs second. | Same qubit count as `first`. |
| `out` | `&mut Tableau<S>` | none | Where the result goes. | Same qubit count as `first`. |

- **Result:** `()`. `out` holds the operation "first, then second".
- **Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `SizeMismatch` | `second` or `out` has another qubit count. | Make all values use the same qubit count. |

- **Example:**

```rust
use ricemath_pauli::{Tableau, apply_h, apply_s, compose, write_tableau};
let mut first = Tableau::identity(1, vec![0u64; 4], vec![0u64; 1])?;
apply_h(&mut first, 0)?;
let mut second = Tableau::identity(1, vec![0u64; 4], vec![0u64; 1])?;
apply_s(&mut second, 0)?;
let mut t = Tableau::identity(1, vec![0u64; 4], vec![0u64; 1])?;
compose(&first, &second, &mut t)?;
let mut s = String::new();
write_tableau(&t, &mut s)?;
println!("{s}");
```

```text
PENDING
```

- **Method:** It conjugates each row of `first` by `second`.

### `inverse`

- **In plain words:** Gives the operation that undoes a Clifford operation. Use it to run a circuit backward.
- **Call:**

```rust
pub fn inverse<A: AsRef<[u64]>, S: AsRef<[u64]> + AsMut<[u64]>>(t: &Tableau<A>, out: &mut Tableau<S>) -> Result<(), Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | `&Tableau<A>` | none | The tableau to read. | 1 to 16384 qubits. |
| `out` | `&mut Tableau<S>` | none | Where the result goes. | Same qubit count as `t`. |

- **Result:** `()`. `out` holds the inverse operation, up to a global phase.
- **Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `SizeMismatch` | `out` has another qubit count. | Make all values use the same qubit count. |

- **Example:**

```rust
use ricemath_pauli::{Tableau, apply_s, inverse, write_tableau};
let mut s_gate = Tableau::identity(1, vec![0u64; 4], vec![0u64; 1])?;
apply_s(&mut s_gate, 0)?;
let mut t = Tableau::identity(1, vec![0u64; 4], vec![0u64; 1])?;
inverse(&s_gate, &mut t)?;
let mut s = String::new();
write_tableau(&t, &mut s)?;
println!("{s}");
```

```text
PENDING
```

- **Method:** It transposes the symplectic bit matrix and fixes the signs.

### `synthesis_bound`

- **In plain words:** Tells you how many gates you must make room for before you ask for a circuit. It is an upper limit.
- **Call:**

```rust
pub fn synthesis_bound(n: usize) -> Result<usize, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `usize` | qubits | The qubit count. | 1 to 16384. |

- **Result:** `usize`, in gates: `(5 n^2 + 7 n) / 2`.
- **Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `InvalidInput` | `n` is 0 or more than 16384. | Use 1 to 16384 qubits. |

- **Example:**

```rust
use ricemath_pauli::synthesis_bound;
println!("{}", synthesis_bound(2)?);
```

```text
PENDING
```

- **Method:** It checks `n` and evaluates the formula with whole numbers.

### `synthesize`

- **In plain words:** Builds a circuit of gates for a Clifford operation that you have as a tableau. Use it to turn a table into steps that a machine can run.
- **Call:**

```rust
pub fn synthesize<A: AsRef<[u64]>, S: AsRef<[u64]> + AsMut<[u64]>>(t: &Tableau<A>, work: &mut Tableau<S>, gates: &mut [Gate]) -> Result<usize, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | `&Tableau<A>` | none | The tableau to read. | 1 to 16384 qubits. |
| `work` | `&mut Tableau<S>` | none | Scratch tableau. It ends as the identity. | Same qubit count as `t`. |
| `gates` | `&mut [Gate]` | gates | Output list. | At least `synthesis_bound(n)` entries. |

- **Result:** `usize`, in gates. It is the number `m` of gates in `gates[..m]`. Applied in order to the identity, they give `t`.
- **Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `SizeMismatch` | `work` has another qubit count than `t`. | Make `work` use the same qubit count. |
| `BufferTooSmall` | `gates` has fewer than `synthesis_bound(n)` entries. Nothing is written. | Make `gates` longer. |

- **Example:**

```rust
use ricemath_pauli::{Gate, Tableau, apply_circuit, synthesize};
let mut t = Tableau::identity(2, vec![0u64; 8], vec![0u64; 1])?;
apply_circuit(&mut t, &[Gate::H(0), Gate::Cx(0, 1)])?;
let mut work = Tableau::identity(2, vec![0u64; 8], vec![0u64; 1])?;
let mut gates = [Gate::H(0); 17];
let m = synthesize(&t, &mut work, &mut gates)?;
println!("{m} {:?}", &gates[..m]);
```

```text
PENDING
```

- **Method:** It clears the rows one qubit at a time with Hadamard, S, CX and swap gates, and it records each gate.

### `random_clifford`

- **In plain words:** Makes a random Clifford operation, where each possible operation is equally likely. Use it to test a program with random circuits.
- **Call:**

```rust
pub fn random_clifford<S, R>(out: &mut Tableau<S>, rng: &mut R) -> Result<(), Error>
where
    S: AsRef<[u64]> + AsMut<[u64]>,
    R: FnMut() -> u64
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `out` | `&mut Tableau<S>` | none | Takes the result. | 1 to 16384 qubits. |
| `rng` | `&mut R` | `u64` words | A function that gives one random word each call. | Independent, uniform words give a uniform result. |

- **Result:** `()`. `out` holds a random Clifford operation. Each operation is equally likely.
- **Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `InvalidInput` | One row is still not allowed after 1000 draws. `out` is then the identity. | Use a better random source. |

- **Example:**

```rust
use ricemath_pauli::{Tableau, is_symplectic, random_clifford, write_tableau};
let mut state = 0x9E37_79B9_7F4A_7C15u64;
let mut rng = move || {
    state ^= state << 13;
    state ^= state >> 7;
    state ^= state << 17;
    state
};
let mut t = Tableau::identity(2, vec![0u64; 8], vec![0u64; 1])?;
random_clifford(&mut t, &mut rng)?;
println!("{}", is_symplectic(2, t.bits())?);
let mut s = String::new();
write_tableau(&t, &mut s)?;
println!("{s}");
```

```text
PENDING
```

- **Method:** It draws each row at random until it has the correct commutation with the rows before it.

## Errors

`Error` is non-exhaustive. It implements `Display` and `core::error::Error`. It has these variants:

| Error | Fields | When it occurs |
|---|---|---|
| `InvalidInput` | `name`, `reason` | Invalid qubit count or index, equal indices for a two-qubit gate, or set padding bits in a constructor or in the symplectic check. `random_clifford` also rejects a source after 1000 failed draws for one row and resets the output to identity. |
| `SizeMismatch` | `name`, `expected`, `found` | A constructor or `is_symplectic` gets storage of the wrong length. Two values have different qubit counts. Synthesis work has another qubit count. |
| `NotSymplectic` | none | `Tableau::new` or `parse_tableau` gets rows that are not a symplectic basis. `is_symplectic` returns `Ok(false)` for such rows. |
| `Parse` | `position`, `reason` | `parse_pauli` or `parse_tableau` gets invalid text. `position` is a byte offset. |
| `BufferTooSmall` | `needed`, `found` | A parse buffer is too short, or synthesis has fewer than `synthesis_bound(n)` gate slots. |

- Text parsers check syntax, qubit count and buffer lengths, in that order.
- `parse_tableau` then checks the symplectic rule. If that check fails, the buffers are already written.
- Writers return the `core::fmt::Error` of the sink, not the `Error` of the crate.
- Gate and circuit functions check their inputs before they change the tableau.

## Number types

- The crate has no `f32` and no `f64`. No result is a floating-point number, so there is no rounding and no tolerance.
- Counts and indices are `usize`. Storage is `u64` words. Bit results are `u8` or `bool`.
- Pauli strings and tableaux hold 1 to `MAX_QUBITS = 16384` qubits.
- A Pauli uses exactly `words(n)` words in each of x and z. Clear the unused bits.
- The phase is `i^k`, with k modulo 4. The bits `(x, z) = (1, 1)` mean Y = `i X Z`.
- A tableau stores the images of the X generators first, then the Z generators. The sign bits are separate.
- `Tableau::new` and `Tableau::identity` make a tableau. `Tableau::row` gives the image of one generator.
- The crate root also exports `Letter`, `Phase`, `Support`, `Gate`, `Error`, `MAX_QUBITS` and `VERSION`.
- You supply storage, text sinks, and for random sampling the independent uniform `u64` words.

## Accuracy

The results are exact, so there is no numerical error. The largest error is 0.
The [validation report](https://github.com/ricemath/ricemath-pauli/blob/main/docs/validation-report.json) lists the checks for each function.

- Each result was compared with an independent calculation: dense numpy matrices (up to 4 qubits), exact sympy values, and a separate bit-level model.
- The comparisons use exact equality, with no tolerance.
- `product` has 666 reference cases and 3 error cases. `is_symplectic` has 12256 cases. Synthesis has 12112 cases.
- Larger sizes use the bit-level model. Tests of group laws, inverse laws and synthesis rebuilds also run.
- The random sampler has statistical checks, not error bounds: 24000 samples at 1 qubit (chi-squared 25) and 1152000 samples at 2 qubits (chi-squared 11304).
- No comparison with another stabilizer package and no speed test is recorded.

## Sources

- Tableau method: Aaronson and Gottesman (2004), "Improved simulation of stabilizer circuits". It is named for the method. No source text was read.
- Synthesis: elimination, written from the definitions. The gate bound is `(5 n^2 + 7 n) / 2`.
- Random sampling: symplectic Gram-Schmidt, written from the definitions. Koenig and Smolin (2014) is a related reference. It was not read.
- Bravyi and Maslov (2021) is a related reference. Its method is not used. It was not read.
- numpy 2.3.5 and sympy 1.14.0 (both BSD-3-Clause) give the reference values for the checks. Only their documentation was used.
- No code of another stabilizer package was read or copied.

See [PROVENANCE.md](https://github.com/ricemath/ricemath-pauli/blob/main/PROVENANCE.md) for the citation table, the "Read" column and the details.

## Release notes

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

See the full [CHANGELOG.md](https://github.com/ricemath/ricemath-pauli/blob/main/CHANGELOG.md).

## Help

Ask a question or report a problem on the [issues page](https://github.com/ricemath/ricemath-pauli/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-pauli/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-pauli/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
