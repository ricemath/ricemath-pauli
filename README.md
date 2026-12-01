# ricemath-pauli

Pauli strings and Clifford tableaux of qubits in Rust, exact and on caller storage: the product of Pauli
strings with its phase, commutation, the symplectic inner product, weight and support, the text form
`+iXYZI`, Clifford tableaux with the gates H, S, S^dagger, X, Y, Z, CX, CZ and SWAP, the conjugation of a
Pauli string, composition, inverse, synthesis to a gate list with a proved gate bound, and a uniform random
Clifford from your own random source. `no_std`, no allocation, no unsafe code, no dependency, no floating
point.

## Status: release 0.1 is ready for the owner

Release 0.1 is ready for the owner. Nothing is on crates.io yet. The crate still has `publish = false`.
The owner does the first publish. The steps are in `docs/release-checklist-0.1.md`.

Every function is checked against dense complex matrices (numpy, up to 4 qubits), against exact sympy
matrices and an exact product table, against a separate GF(2) model, and by properties (group laws, the
24 and 11520 Clifford tableaux of 1 and 2 qubits, inverse and rebuild laws). There is no comparison with
another stabilizer package yet.

```rust
use ricemath_pauli::{Pauli, Phase, commutes, product};

// X Y Z on 3 qubits (qubit 0 is bit 0): x bits 0b011, z bits 0b110.
let a = Pauli::new(3, Phase::ONE, [0b011u64], [0b110u64]).unwrap();
let b = Pauli::new(3, Phase::ONE, [0u64], [0b011u64]).unwrap(); // Z Z I
assert_eq!(commutes(&a, &b), Ok(true));
let mut c = Pauli::identity(3, [0u64], [0u64]).unwrap();
product(&a, &b, &mut c).unwrap(); // Y X Z
```

Conventions: a letter is the bit pair `(x, z)` with Y = `(1, 1)` = `i X Z`; the phase is `i^k`; a tableau row
`j` is the image of `X_j` and row `n + j` the image of `Z_j`; a gate applied to a tableau runs after it.

## Functions

Each row is one public function. "Gives" is the spec field `summary`. "Range" is a short form of the spec
field `range_note`. Fixture rows and error rows are the `rows` and `error_rows` fields of
`docs/validation-report.json`. The order is the order of that report.

| Function | Gives | Range | Fixture | Fixture rows | Error rows |
|---|---|---|---|---|---|
| `apply_gate` | one gate, or a gate list in time order, applied after the operation of a tableau | every row of gates.tsv; every valid row of tableaux.tsv (its circuit from the identity) | gates.tsv | 10256 | 8 |
| `apply_circuit` | one gate, or a gate list in time order, applied after the operation of a tableau | every row of gates.tsv; every valid row of tableaux.tsv (its circuit from the identity) | tableaux.tsv | 12112 | 0 |
| `conjugate` | C P C^dagger for a tableau of C and a Pauli string P, and the tableau of D C (C first) | SizeMismatch when n differs; n 1 to 4, 6, 10, 65, 129 | ops.tsv | 1300 | 1 |
| `compose` | C P C^dagger for a tableau of C and a Pauli string P, and the tableau of D C (C first) | SizeMismatch when n differs; n 1 to 4, 6, 10, 65, 129 | ops.tsv | 1490 | 1 |
| `inverse` | the tableau of the inverse Clifford operation | SizeMismatch when n differs; all 24 of 1 qubit, 600 of 2, and n 3, 4, 6, 10, 65, 129 | ops.tsv | 839 | 0 |
| `words` | the number of words of n bits, the weight (letters that are not I) and the support (their qubits, rising) of a Pauli string | any n (a Pauli string is n 1 to 16384) | sizes.tsv | 13 | 0 |
| `weight` | the number of words of n bits, the weight (letters that are not I) and the support (their qubits, rising) of a Pauli string | n 1 to 16384 | paulis.tsv | 733 | 0 |
| `support` | the number of words of n bits, the weight (letters that are not I) and the support (their qubits, rising) of a Pauli string | n 1 to 16384 | paulis.tsv | 733 | 0 |
| `product` | the product of two Pauli strings with its exact phase, the commutation test and the symplectic inner product | n 1 to 16384; SizeMismatch when n differs | paulis.tsv | 666 | 3 |
| `commutes` | the product of two Pauli strings with its exact phase, the commutation test and the symplectic inner product | n 1 to 16384; SizeMismatch when n differs | paulis.tsv | 666 | 3 |
| `symplectic_inner_product` | the product of two Pauli strings with its exact phase, the commutation test and the symplectic inner product | n 1 to 16384; SizeMismatch when n differs | paulis.tsv | 666 | 3 |
| `random_clifford` | a uniform random Clifford tableau from a caller's source of uniform 64-bit words | n 1 to 16384; InvalidInput after 1000 draws for one row (the output is then the identity) | tableaux.tsv | uniformity: n=1 seed 1 samples 24000 chi-squared 25; n=2 seed 2 samples 1152000 chi-squared 11304 | — |
| `apply_h` | a one-qubit gate (H, S, S^dagger, X, Y, Z) applied after the operation of a tableau: the tableau of G C | q less than n, else InvalidInput and the tableau does not change | gates.tsv | 986 | 2 |
| `apply_s` | a one-qubit gate (H, S, S^dagger, X, Y, Z) applied after the operation of a tableau: the tableau of G C | q less than n, else InvalidInput and the tableau does not change | gates.tsv | 985 | 1 |
| `apply_s_dag` | a one-qubit gate (H, S, S^dagger, X, Y, Z) applied after the operation of a tableau: the tableau of G C | q less than n, else InvalidInput and the tableau does not change | gates.tsv | 984 | 0 |
| `apply_x` | a one-qubit gate (H, S, S^dagger, X, Y, Z) applied after the operation of a tableau: the tableau of G C | q less than n, else InvalidInput and the tableau does not change | gates.tsv | 985 | 1 |
| `apply_y` | a one-qubit gate (H, S, S^dagger, X, Y, Z) applied after the operation of a tableau: the tableau of G C | q less than n, else InvalidInput and the tableau does not change | gates.tsv | 984 | 0 |
| `apply_z` | a one-qubit gate (H, S, S^dagger, X, Y, Z) applied after the operation of a tableau: the tableau of G C | q less than n, else InvalidInput and the tableau does not change | gates.tsv | 984 | 0 |
| `synthesis_bound` | a gate list in time order (H, S, S^dagger, X, Y, Z, CX, SWAP) that makes the tableau from the identity, with at most (5 n^2 + 7 n) / 2 gates | n 1 to 16384; BufferTooSmall when the gate list is shorter than the bound; SizeMismatch when work has another n | sizes.tsv | 10 | 2 |
| `synthesize` | a gate list in time order (H, S, S^dagger, X, Y, Z, CX, SWAP) that makes the tableau from the identity, with at most (5 n^2 + 7 n) / 2 gates | n 1 to 16384; BufferTooSmall when the gate list is shorter than the bound; SizeMismatch when work has another n | tableaux.tsv | 12112 | 0 |
| `tableau_bits_len` | the storage sizes of a tableau and the check that its rows are a symplectic basis | n 1 to 16384 | sizes.tsv | 10 | 2 |
| `tableau_signs_len` | the storage sizes of a tableau and the check that its rows are a symplectic basis | n 1 to 16384 | sizes.tsv | 10 | 2 |
| `is_symplectic` | the storage sizes of a tableau and the check that its rows are a symplectic basis | n 1 to 16384 | tableaux.tsv | 12256 | 0 |
| `parse_tableau` | the text form of a tableau: the 2n rows (images of X_j, then Z_j) separated by commas, each with sign + or - | n 1 to 16384; Parse at a byte position, NotSymplectic, or BufferTooSmall | text.tsv | 58 | 13 |
| `write_tableau` | the text form of a tableau: the 2n rows (images of X_j, then Z_j) separated by commas, each with sign + or - | n 1 to 16384; Parse at a byte position, NotSymplectic, or BufferTooSmall | tableaux.tsv | 12124 | 0 |
| `parse_pauli` | the text form of a Pauli string: a sign (+, -, +i, -i) and one letter I, X, Y, Z for each qubit, qubit 0 first | n 1 to 16384 letters; Parse at a byte position; BufferTooSmall when x or z is short | text.tsv | 51 | 18 |
| `write_pauli` | the text form of a Pauli string: a sign (+, -, +i, -i) and one letter I, X, Y, Z for each qubit, qubit 0 first | n 1 to 16384 letters; Parse at a byte position; BufferTooSmall when x or z is short | text.tsv | 33 | 0 |
| `apply_cx` | a two-qubit gate (CX, CZ, SWAP) applied after the operation of a tableau: the tableau of G C | indices less than n and different, else InvalidInput and the tableau does not change | gates.tsv | 1447 | 2 |
| `apply_cz` | a two-qubit gate (CX, CZ, SWAP) applied after the operation of a tableau: the tableau of G C | indices less than n and different, else InvalidInput and the tableau does not change | gates.tsv | 1456 | 1 |
| `apply_swap` | a two-qubit gate (CX, CZ, SWAP) applied after the operation of a tableau: the tableau of G C | indices less than n and different, else InvalidInput and the tableau does not change | gates.tsv | 1445 | 1 |

`random_clifford` has no `rows` or `error_rows` field. The fixture-rows cell is its `uniformity` field.
`synthesize` also records `gate_counts` max gates: n=1 is 5, n=2 is 15, n=3 is 26, n=4 is 41, n=6 is 78,
n=10 is 158, n=64 is 3739, n=65 is 4036, n=129 is 11128.

```rust
use ricemath_pauli::{Letter, Phase, Tableau, apply_h, parse_pauli};

let mut x = [0u64; 1];
let mut z = [0u64; 1];
let p = parse_pauli("+X", &mut x, &mut z).unwrap();
assert_eq!(p.letter(0), Ok(Letter::X));

let mut bits = [0u64; 4];
let mut signs = [0u64; 1];
let mut t = Tableau::identity(1, &mut bits[..], &mut signs[..]).unwrap();
apply_h(&mut t, 0).unwrap();
// H sends X to Z, so row 0 is +Z.
assert_eq!(t.row(0).unwrap().letter(0), Ok(Letter::Z));
assert_eq!(t.row(0).unwrap().phase(), Phase::ONE);
```

## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to design and check it.
