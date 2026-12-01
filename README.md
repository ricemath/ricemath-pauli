# ricemath-pauli

Pauli strings and Clifford tableaux of qubits in Rust, exact and on caller storage: the product of Pauli
strings with its phase, commutation, the symplectic inner product, weight and support, the text form
`+iXYZI`, Clifford tableaux with the gates H, S, S^dagger, X, Y, Z, CX, CZ and SWAP, the conjugation of a
Pauli string, composition, inverse, synthesis to a gate list with a proved gate bound, and a uniform random
Clifford from your own random source. `no_std`, no allocation, no unsafe code, no dependency, no floating
point.

## Status: started, nothing published

The repository is seeded: the Pauli string type with its product, commutation, symplectic inner product,
weight and support; the tableau type with its storage sizes, identity and symplectic check; the gate type;
the oracle fixtures of every planned function; and the gate. The SkyBuild factory writes the other functions
row by row (`PLAN.md`). Nothing is on crates.io; the crate has `publish = false`.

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

The release row fills this table (function, what it gives, stated range, fixture rows).

## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to design and check it.
