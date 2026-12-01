# Conjugate Pauli strings and compose Clifford tableaux

Compute exact, dimensionless Clifford conjugation `C P C^dagger`, compose Clifford tableaux and invert them using the binary symplectic representation.
`compose(first, second, out)` represents `second * first`: the first operation runs first.

## Transform a Pauli and combine two operations

Run this body in a Rust function or test with the dependency from the [README](../../README.md).

```rust
use ricemath_pauli::{Gate, Pauli, Phase, Tableau, apply_gate, compose, conjugate, inverse};
// One qubit: four bit words and one sign word per tableau.
let mut h = Tableau::identity(1, vec![0u64; 4], vec![0u64; 1]).unwrap();
let mut s = Tableau::identity(1, vec![0u64; 4], vec![0u64; 1]).unwrap();
apply_gate(&mut h, Gate::H(0)).unwrap();
apply_gate(&mut s, Gate::S(0)).unwrap();
let y = Pauli::new(1, Phase::ONE, [1u64], [1u64]).unwrap();
let mut out = Pauli::identity(1, [0u64], [0u64]).unwrap();
conjugate(&h, &y, &mut out).unwrap();
assert_eq!(out.to_string(), "-Y");
println!("H Y H adjoint = {out}");
let mut combined = Tableau::identity(1, vec![0u64; 4], vec![0u64; 1]).unwrap();
compose(&h, &s, &mut combined).unwrap();
assert_eq!(combined.to_string(), "+Z,+Y");
println!("H then S: {combined}");
let mut undo = Tableau::identity(1, vec![0u64; 4], vec![0u64; 1]).unwrap();
inverse(&combined, &mut undo).unwrap();
let mut identity = Tableau::identity(1, vec![0u64; 4], vec![0u64; 1]).unwrap();
compose(&combined, &undo, &mut identity).unwrap();
assert_eq!(identity.to_string(), "+X,+Z");
println!("Circuit then inverse: {identity}");
```

It prints `H Y H adjoint = -Y`, `H then S: +Z,+Y` and `Circuit then inverse: +X,+Z`.

The example owns its storage in `Vec`s; the crate itself allocates nothing.

## Supply equally sized operators

| Input | Unit | Valid range | Outside the range |
|---|---|---|---|
| Each operator's `n` | qubits | 1 to 16384; identical for all inputs and output | Constructor: `InvalidInput`; operation: `SizeMismatch` |
| Pauli `x`, `z` | `u64` words | Exactly `words(n) = ceil(n / 64)` each | Constructor: `SizeMismatch` |
| Tableau bit and sign storage | `u64` words | Exactly `4 n words(n)` and `words(2n)` | Constructor: `SizeMismatch` |
| Constructor padding | bits | Zero above `n` per row, and above `2n` in tableau signs | `InvalidInput` |
| Input tableau rows | dimensionless | Symplectic basis, checked by `Tableau::new` | `NotSymplectic` |

## Handle incompatible sizes

The example unwraps known valid inputs. Propagate errors with `?` for application input,
or match `Error::SizeMismatch` and rebuild output with the same qubit count as the inputs.
`conjugate`, `compose` and `inverse` check counts before writing output.
Supply separate output storage; Rust borrows prevent passing an input as mutable output at the same time.

## Check accuracy

The [validation report](../validation-report.json) records `conjugate`: 1300 rows / 1 error row;
`compose`: 1490 rows / 1 error row; `inverse`: 839 rows.
Results use exact bits and integer phases, with no tolerance or floating-point accuracy estimate.
The [composition spec](../../spec/compose.yaml) and [inverse spec](../../spec/inverse.yaml)
record dense numpy checks through 4 qubits, larger GF(2) model cases, and group-law tests.

## Avoid order and phase mistakes

`conjugate` retains the Pauli's phase. A tableau represents a Clifford only up to global phase.
Thus composing an operation with its inverse returns an identity tableau without recovering a unitary global phase.
Do not reverse `first` and `second` when translating a circuit in time order.
There are no `f32` or `f64` limits; at word boundaries, keep constructor padding clear.

## Related

Use `apply_gate` or `apply_circuit` to [build the input tableaux](apply-clifford-gates-and-circuits.md).
Use `product` and `commutes` for [Pauli algebra](multiply-pauli-strings.md),
or `parse_tableau` and `write_tableau` for [text conversion](parse-pauli-strings-and-clifford-tableaux.md).
