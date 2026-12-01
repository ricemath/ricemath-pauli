# Sample uniform random Clifford tableaux

Sample dimensionless uniform random Clifford tableaux modulo global phase with symplectic Gram-Schmidt and a caller's source of independent uniform `u64` words.
The crate supplies the sampler; you supply the random word source and output storage.

## Connect a word source and handle a failed draw

Run this body in a Rust function or test with the dependency from the [README](../../README.md).

```rust
use ricemath_pauli::{Error, Gate, Tableau, apply_gate, random_clifford};
// One qubit: four bit words and one sign word.
let mut out = Tableau::identity(1, vec![0u64; 4], vec![0u64; 1]).unwrap();
// This scripted stream demonstrates the callback, not uniform randomness.
// For sampling, replace it with your independent uniform u64 word source.
let mut words = [1u64, 0, 0, 1, 0].into_iter();
random_clifford(&mut out, &mut || words.next().unwrap()).unwrap();
assert_eq!(out.to_string(), "+X,+Z");
println!("Scripted stream: {out}");
apply_gate(&mut out, Gate::H(0)).unwrap();
// A constant zero source cannot produce an allowed nonzero row.
assert!(matches!(
    random_clifford(&mut out, &mut || 0),
    Err(Error::InvalidInput { name: "rng", .. })
));
assert_eq!(out.to_string(), "+X,+Z");
```

It prints `Scripted stream: +X,+Z` and checks that a rejected source resets output to identity.
A fixed stream is useful for reproducible tests; this example does not establish uniformity.
The example owns its storage in `Vec`s; the crate itself allocates nothing.

## Supply qubits, storage and uniform words

| Input | Unit | Valid range | Outside the range |
|---|---|---|---|
| Output tableau `n` | qubits | 1 to 16384 | Constructor: `InvalidInput` |
| Identity bit and sign storage | `u64` words | Exactly `tableau_bits_len(n) = 4 n words(n)` and `tableau_signs_len(n) = words(2n)` | Constructor: `SizeMismatch` |
| Word source | 64-bit words | `FnMut() -> u64`; independent and uniform for uniform sampling | Bias can bias tableaux; failed row draws can return `InvalidInput` |

## Handle a rejected word source

Propagate errors with `?` or match `Error::InvalidInput { name: "rng", .. }`.
After 1000 unsuccessful draws for one row, the sampler returns this error and resets output to identity.
Do not consume that identity as a successful sample. Check your word source before retrying.
On success, existing generator images and signs are replaced.
The callback has no error return; arrange source failure handling in the caller.

## Check uniformity and exactness

The [validation report](../validation-report.json) records 24000 samples at 1 qubit with chi-squared 25,
and 1152000 samples at 2 qubits with chi-squared 11304.
These are statistical checks over the 24 and 11520 tableaux, respectively, not accuracy bounds or proof that a caller's generator is uniform.
The [sampling spec](../../spec/random_clifford.yaml) records fixture membership, symplectic validity and repeatability tests.
Tableau bits and signs are exact integers; there is no floating-point tolerance.

## Avoid confusing tableaux with random states

A sample represents a Clifford operation modulo global phase, not a state vector or measurement outcome.
PLAN.md D10 specifies symplectic Gram-Schmidt: draw paired generator images in symplectic complements, then draw signs.
The Bravyi and Maslov and Koenig and Smolin references in the spec have `read: none`; their named algorithms are not the implemented method.
There is no random generator in the crate and no `f32` or `f64` API.

## Related

Use `synthesize` to [convert the sample into gates](synthesize-clifford-circuits.md).
Use `conjugate` to [transform a Pauli with the sample](conjugate-pauli-strings-and-compose-clifford-tableaux.md).
See the [guide index](index.md) to choose another operation.
