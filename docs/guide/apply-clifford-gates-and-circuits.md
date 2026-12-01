# Apply Clifford gates and circuits

Apply dimensionless Clifford gates and circuits to a binary symplectic tableau with Hadamard H, phase S, S adjoint, Pauli X/Y/Z, CNOT (CX), CZ and SWAP.
Each gate runs after the Clifford operation already represented by the tableau.

## Build a Hadamard and CNOT circuit

Run this body in a Rust function or test with the dependency from the [README](../../README.md).

```rust
use ricemath_pauli::{Error, Gate, Tableau, apply_circuit, apply_gate};
// Two qubits: eight u64 bit words and one sign word.
let mut t = Tableau::identity(2, vec![0u64; 8], vec![0u64; 1]).unwrap();
apply_gate(&mut t, Gate::H(0)).unwrap();
apply_circuit(&mut t, &[Gate::Cx(0, 1)]).unwrap();
assert_eq!(t.to_string(), "+ZI,+IX,+XX,+ZZ");
println!("H(0), CNOT(0, 1): {t}");
// Even a later invalid gate prevents the whole list from changing t.
let before = t.to_string();
assert!(matches!(
    apply_circuit(&mut t, &[Gate::S(0), Gate::Cx(0, 0)]),
    Err(Error::InvalidInput { .. })
));
assert_eq!(t.to_string(), before);
```

It prints `H(0), CNOT(0, 1): +ZI,+IX,+XX,+ZZ`.
These are generator images, not a state vector or measurement probabilities.

The example owns its storage in `Vec`s; the crate itself allocates nothing.

## Supply qubits, gates and storage

| Input | Unit | Valid range | Outside the range |
|---|---|---|---|
| Tableau `n` | qubits | 1 to 16384 | Constructor: `InvalidInput` |
| Identity bit and sign storage | `u64` words | Exactly `tableau_bits_len(n) = 4 n words(n)` and `tableau_signs_len(n) = words(2n)` | `SizeMismatch` |
| Gate index `q` | qubit index | `0 <= q < n` | `InvalidInput` |
| Two-qubit indices | qubit indices | Both less than `n`, and different | `InvalidInput` |
| Gate list | gates | Any slice, including empty; first gate runs first | Invalid member rejects the whole list |

## Handle invalid gates

Use `?` to propagate errors or match `Error::InvalidInput` and correct the indices.
`apply_gate` and `apply_circuit` check inputs before changing the tableau.
The example verifies rejection of equal control and target, even after a valid gate in the list.
An empty circuit succeeds and leaves the tableau unchanged.

## Check accuracy

The [validation report](../validation-report.json) records `apply_gate`: 10256 rows / 8 error rows;
`apply_circuit`: 12112 rows. Individual counts are H 986, S 985, S adjoint 984,
X 985, Y 984, Z 984, CX 1447, CZ 1456 and SWAP 1445 rows.
All phases and row bits are exact; no floating-point tolerance or speed result is reported.
The [circuit spec](../../spec/circuit.yaml) describes dense numpy and exact sympy checks and circuit properties.

## Avoid circuit-order mistakes

`Gate::Cx(control, target)` is ordered; reversing its arguments changes the operation.
Use `Gate::SDag` for S adjoint. `Gate::inverse()` swaps S and S adjoint; the other listed gates are self-inverse.
The direct functions `apply_h`, `apply_s`, `apply_s_dag`, `apply_x`, `apply_y`, `apply_z`,
`apply_cx`, `apply_cz` and `apply_swap` use the same conventions.
No `f32` or `f64` rounding applies. Tableaux omit the Clifford unitary's global phase.
See [single-qubit](../../spec/single_qubit_gates.yaml) and [two-qubit](../../spec/two_qubit_gates.yaml) rules.

## Related

Use `parse_tableau` and `write_tableau` for [tableau text](parse-pauli-strings-and-clifford-tableaux.md).
Use `conjugate`, `compose` and `inverse` to [transform Paulis and combine operations](conjugate-pauli-strings-and-compose-clifford-tableaux.md).
