# Multiply Pauli strings and test commutation

Compute exact, dimensionless Pauli string products, commutation and symplectic inner products with the binary symplectic representation.
`product(a, b, out)` computes the ordered product `a b`, including its power-of-i phase.

## Compute a product and its support

Run this body in a Rust function or test with `ricemath-pauli` installed as in the [README](../../README.md).

```rust
use ricemath_pauli::{
    Pauli, Phase, commutes, product, support, symplectic_inner_product, weight,
};
// One qubit; one u64 word per x and z slice. Operators are dimensionless.
let x = Pauli::new(1, Phase::ONE, [1u64], [0u64]).unwrap();
let z = Pauli::new(1, Phase::ONE, [0u64], [1u64]).unwrap();
let mut out = Pauli::identity(1, [0u64], [0u64]).unwrap();
product(&x, &z, &mut out).unwrap();
assert_eq!(out.to_string(), "-iY");
assert_eq!(commutes(&x, &z), Ok(false));
assert_eq!(symplectic_inner_product(&x, &z), Ok(1));
assert_eq!(weight(&out), 1);
assert_eq!(support(&out).collect::<Vec<_>>(), vec![0]);
println!("X Z = {out}; weight = {} qubit", weight(&out));
```

The result printed is `X Z = -iY; weight = 1 qubit`.

The example owns its storage in `Vec`s; the crate itself allocates nothing.

## Supply inputs in qubits and words

| Input | Unit | Valid range | Outside the range |
|---|---|---|---|
| `n` for each Pauli | qubits | 1 to 16384; equal for both inputs and output | Constructor: `InvalidInput`; unequal counts: `SizeMismatch` |
| `x`, `z` in `Pauli::new` | `u64` words | Exactly `words(n) = ceil(n / 64)` each | `SizeMismatch` |
| Padding bits | bits | All bits at or above `n` are zero | Constructor: `InvalidInput` |
| Phase | dimensionless | `Phase`; exponent reduced modulo 4 | `Phase::from_exponent` reduces any `u32` |

## Handle errors

The example unwraps known valid inputs. In an application, propagate constructor and product errors with `?`,
or match `Error::SizeMismatch` and supply equally sized strings and output.
`commutes` and `symplectic_inner_product` also reject unequal qubit counts.
`weight` and `support` cannot fail for a constructed Pauli.

## Check accuracy

The [validation report](../validation-report.json) records 666 rows and 3 error rows each for
`product`, `commutes` and `symplectic_inner_product`; `weight` and `support` each have 733 rows.
Results use exact integer arithmetic and text equality, with no tolerance.
The [product spec](../../spec/pauli_product.yaml) uses dense numpy matrices through 4 qubits and exact sympy product tables for every length tested.
Validation counts are checks, not numerical error estimates.

## Avoid phase and bit-order mistakes

Qubit 0 is the lowest bit and the first text letter. `(x, z) = (1, 1)` means Y, with `Y = i X Z`.
Changing product order can change the sign; ignoring the phase loses information.
Weight counts nonidentity letters; support yields their qubit indices in rising order.
The crate has no `f32` or `f64` API. At word boundaries, keep unused bits clear; see the [storage design](../../PLAN.md).

## Related

Use `parse_pauli` and `write_pauli` for [Pauli text](parse-pauli-strings-and-clifford-tableaux.md).
Use `conjugate` for [Clifford conjugation](conjugate-pauli-strings-and-compose-clifford-tableaux.md).
See the [basic functions spec](../../spec/pauli_basics.yaml) for `words`, `weight` and `support`.
