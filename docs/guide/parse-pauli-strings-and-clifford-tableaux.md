# Parse and write Pauli strings and Clifford tableaux

Parse and write dimensionless Pauli strings and Clifford tableaux as signed I, X, Y, Z text, with qubit 0 first.
`parse_pauli` accepts optional phases; `parse_tableau` accepts comma-separated Hermitian generator images.

## Convert text to caller storage and back

Run this body in a Rust function or test with the dependency from the [README](../../README.md).

```rust
use ricemath_pauli::{parse_pauli, parse_tableau, write_pauli, write_tableau};
// Four Pauli qubits need one word in each bit vector.
let (mut x, mut z) = ([0u64; 1], [0u64; 1]);
let p = parse_pauli("iXYZI", &mut x, &mut z).unwrap();
let mut text = String::new();
write_pauli(&p, &mut text).unwrap();
assert_eq!(text, "+iXYZI");
println!("Pauli: {text}");
// One tableau qubit needs four bit words and one sign word.
let (mut bits, mut signs) = ([0u64; 4], [0u64; 1]);
let h = parse_tableau("Z,X", &mut bits, &mut signs).unwrap();
let mut text = String::new();
write_tableau(&h, &mut text).unwrap();
assert_eq!(text, "+Z,+X");
println!("Hadamard tableau: {text}");
```

It prints `Pauli: +iXYZI` and `Hadamard tableau: +Z,+X`.
The writers always include a sign.

## Supply text and word buffers

| Input | Unit | Valid range | Outside the range |
|---|---|---|---|
| Pauli text | letters / qubits | 1 to 16384 uppercase IXYZ; optional `+`, `-`, `+i`, `-i`, `i` | Bad syntax: `Parse`; too many letters: `InvalidInput` |
| Pauli `x`, `z` | `u64` words | At least `words(n) = ceil(n / 64)` each | `BufferTooSmall` |
| Tableau text | rows, letters / qubits | `2n` rows of `n` letters, 1 to 16384 qubits; optional `+` or `-` per row | Bad shape or syntax: `Parse`; excess `n`: `InvalidInput` |
| Tableau buffers | `u64` words | At least `tableau_bits_len(n) = 4 n words(n)` and `tableau_signs_len(n) = words(2n)` | `BufferTooSmall` |
| Tableau rows | dimensionless | A symplectic basis | `NotSymplectic` |
| Writer | characters | Any `core::fmt::Write` sink able to accept the text | `core::fmt::Error` |

## Handle parse and writer errors

In application code, replace unwraps with `?` or match the error and ask for corrected text or larger buffers.
Checks run in order: complete syntax, qubit count, buffer sizes, then tableau symplectic validity.
`Parse.position` is a byte offset. A `NotSymplectic` failure has already written the tableau buffers.
Earlier parse failures leave buffers unchanged. Writers propagate sink errors and may have written a prefix.
Both parsers use only the required buffer prefix and preserve trailing words.

## Check accuracy

The [validation report](../validation-report.json) records `parse_pauli`: 51 rows / 18 error rows;
`write_pauli`: 33 rows; `parse_tableau`: 58 rows / 13 error rows; `write_tableau`: 12124 rows.
These are exact text checks, not decimal accuracy estimates. There is no floating-point conversion or tolerance.
See the [Pauli text spec](../../spec/pauli_text.yaml) and [tableau text spec](../../spec/tableau_text.yaml) for validation routes and round-trip properties.

## Avoid text-format mistakes

Spaces, lowercase letters and underscores are invalid. A phase without any letters is invalid.
Tableau rows cannot have imaginary phases. Their order is images of all X generators, then all Z generators.
An identity row list with the right shape can still fail the symplectic check.
There are no `f32` limits: letters, phases and buffers use bits and integers.

## Related

Use `product` to [multiply parsed Pauli strings](multiply-pauli-strings.md).
Use `apply_circuit` to [build tableaux from gates](apply-clifford-gates-and-circuits.md),
or `compose` to [combine tableaux](conjugate-pauli-strings-and-compose-clifford-tableaux.md).
