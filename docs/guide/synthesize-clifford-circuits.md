# Synthesize Clifford circuits

Convert a dimensionless Clifford tableau to a gate list with binary symplectic elimination, also called Clifford circuit synthesis.
The list builds the input tableau from identity in time order.

## Rebuild a tableau from synthesized gates

Run this body in a Rust function or test with the dependency from the [README](../../README.md).

```rust
use ricemath_pauli::{
    Error, Gate, Tableau, apply_circuit, apply_gate, synthesis_bound, synthesize,
};
// One qubit: four bit words and one sign word per tableau.
let mut target = Tableau::identity(1, vec![0u64; 4], vec![0u64; 1]).unwrap();
apply_gate(&mut target, Gate::H(0)).unwrap();
let mut work = Tableau::identity(1, vec![0u64; 4], vec![0u64; 1]).unwrap();
// The buffer must fit the bound even when the answer needs fewer gates.
assert!(matches!(
    synthesize(&target, &mut work, &mut []),
    Err(Error::BufferTooSmall { .. })
));
let mut gates = vec![Gate::X(0); synthesis_bound(target.n()).unwrap()];
let count = synthesize(&target, &mut work, &mut gates).unwrap();
assert!(count <= gates.len());
assert_eq!(work.to_string(), "+X,+Z");
let mut rebuilt = Tableau::identity(1, vec![0u64; 4], vec![0u64; 1]).unwrap();
apply_circuit(&mut rebuilt, &gates[..count]).unwrap();
assert_eq!(rebuilt.bits(), target.bits());
assert_eq!(rebuilt.signs(), target.signs());
println!("Rebuilt: {rebuilt}");
```

It prints `Rebuilt: +Z,+X`.
The example owns its tableau storage and gate buffer in `Vec`s; the crate itself allocates nothing.

## Supply scratch storage and gate slots

| Input | Unit | Valid range | Outside the range |
|---|---|---|---|
| Tableau `n`; `synthesis_bound(n)` | qubits | 1 to 16384 | Constructor or bound: `InvalidInput` |
| Target and work | qubits | Same `n` | `SizeMismatch` |
| Each tableau's bit and sign storage | `u64` words | Exactly `4 n words(n)` and `words(2n)` | Constructor: `SizeMismatch` |
| Gate buffer | gate slots | At least `synthesis_bound(n) = (5 n^2 + 7 n) / 2` | `BufferTooSmall` |
| Input tableau rows | dimensionless | Symplectic basis | `Tableau::new`: `NotSymplectic` |

## Handle short buffers and incompatible work

Propagate errors with `?` in application code, or match `Error::BufferTooSmall` and supply the required bound.
The function checks work size and gate capacity before changing either buffer.
On success, `work` holds identity and only `gates[..count]` is the result.
The target is borrowed without mutation. Use separate scratch storage with the same qubit count.

## Check accuracy

The [validation report](../validation-report.json) records 12112 synthesis rows and 10 bound rows with 2 bound error rows.
Rebuild comparisons use exact row bits and signs, with no tolerance or floating-point accuracy estimate.
The [synthesis spec](../../spec/synthesis.yaml) describes fixture routes and the rebuild property.
The [plan](../../PLAN.md) distinguishes dense numpy checks through 4 qubits from larger GF(2) model cases.

## Avoid treating the bound as a shortest circuit

The method eliminates generator images qubit by qubit and then corrects signs, as specified in PLAN.md D9.
The gate bound is proved for that method; the result is not guaranteed to be shortest.
Use the returned count, not the buffer length, when applying or saving gates.
Tableaux omit the Clifford unitary's global phase. There is no `f32` or `f64` rounding.
The named Aaronson and Gottesman reference in the spec has `read: none`; this is the plan's elimination method.

## Related

Use `apply_circuit` to [apply the returned gate list](apply-clifford-gates-and-circuits.md).
Use `random_clifford` to [sample input tableaux](sample-uniform-random-clifford-tableaux.md).
See the [guide index](index.md) to choose another operation.
