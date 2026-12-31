# Worked examples

These examples show common tasks with Pauli strings and Clifford operations.

## Multiply two three-qubit checks

A developer combines the three-qubit checks `XYZ` and `ZZI`. Each letter describes one qubit, and the phase is exact.

```rust
use ricemath_pauli::{Pauli, Phase, product};
let a = Pauli::new(3, Phase::ONE, [0b011u64], [0b110u64]).unwrap();
let b = Pauli::new(3, Phase::ONE, [0u64], [0b011u64]).unwrap();
let mut out = Pauli::identity(3, [0u64], [0u64]).unwrap();
product(&a, &b, &mut out).unwrap();
assert_eq!(out.to_string(), "+YXZ");
println!("{a} times {b} is {out}");
```

```python
import pyrmathpauli as rp

a = rp.parse_pauli("+XYZ", 1, 1)
b = rp.parse_pauli("+ZZI", 1, 1)
c = rp.product(a, b, 3)
print(rp.write_pauli(c, 32))
```

```text
+XYZ times +ZZI is +YXZ
+YXZ
```

The result gives the combined check, including its phase.

## Check a two-qubit circuit

A developer applies Hadamard to qubit 0, then CNOT from qubit 0 to qubit 1. Qubit indices start at 0.

```rust
use ricemath_pauli::{Gate, Tableau, apply_circuit, apply_gate};
let mut t = Tableau::identity(2, vec![0u64; 8], vec![0u64; 1]).unwrap();
apply_gate(&mut t, Gate::H(0)).unwrap();
apply_circuit(&mut t, &[Gate::Cx(0, 1)]).unwrap();
assert_eq!(t.to_string(), "+ZI,+IX,+XX,+ZZ");
println!("H(0), CNOT(0, 1): {t}");
```

```python
import pyrmathpauli as rp

t = rp.parse_tableau("+XI,+IX,+ZI,+IZ", rp.tableau_bits_len(2), rp.tableau_signs_len(2))
t = rp.apply_h(t, 0)
t = rp.apply_cx(t, 0, 1)
print(rp.write_tableau(t, 64))
```

```text
H(0), CNOT(0, 1): +ZI,+IX,+XX,+ZZ
+ZI,+IX,+XX,+ZZ
```

The rows show how the circuit transforms each Pauli generator.

## Find qubits touched by a string

A developer checks a four-qubit string before applying an operation to its nonidentity qubits. The returned indices use zero-based qubit numbers.

```rust
use ricemath_pauli::{Pauli, Phase, support};
let p = Pauli::new(4, Phase::ONE, [0b0011u64], [0b0110u64]).unwrap();
assert_eq!(support(&p).collect::<Vec<_>>(), vec![0, 1, 2]);
for q in support(&p) {
    println!("qubit {q}");
}
```

```python
import pyrmathpauli as rp

p = rp.parse_pauli("+XYZI", 1, 1)
print(rp.support(p))
```

```text
qubit 0
qubit 1
qubit 2
(0, 1, 2)
```

The indices identify the three qubits that carry X, Y, or Z.
