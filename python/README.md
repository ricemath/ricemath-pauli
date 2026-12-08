# pyrmathpauli

`pyrmathpauli` calculates exact Pauli string products, commutation and Clifford tableaux.
It is for Python programmers who do quantum information work.
It uses the binary symplectic representation, Clifford elimination and symplectic Gram-Schmidt sampling.

## Install

```sh
pip install pyrmathpauli
```

The package needs Python 3.11 or later (`>=3.11`).
Wheels are built for these platforms:

- Linux x86_64 and aarch64.
- macOS x86_64 and arm64, version 11.0 or later.
- Windows x86_64 (AMD64).

A wheel has no runtime dependency.

Read the [install guide](https://github.com/ricemath/ricemath-pauli/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-pauli/blob/main/docs/python-wheels.md) and the [Python notes](https://github.com/ricemath/ricemath-pauli/blob/main/docs/python-notes.md).

## Example

This example multiplies `XYZ` by `ZZI`. Then it tests if the two strings commute.
In `parse_pauli`, the two numbers are the capacities for the x and z words.
In `product`, the last argument is the number of qubits of the result.
In `write_pauli`, the number is the capacity of the text.

```python
import pyrmathpauli as rp

a = rp.parse_pauli("+XYZ", 1, 1)
b = rp.parse_pauli("+ZZI", 1, 1)
c = rp.product(a, b, 3)
print(rp.write_pauli(c, 8))
print(rp.commutes(a, b))
```

Output:

```text
+YXZ
True
```

## What you can calculate

Pauli strings:

- `product`: the ordered product, with the exact phase.
- `commutes`, `symplectic_inner_product`: the commutation test.
- `weight`, `support`: the nonidentity qubits.

Clifford gates and circuits:

- `apply_h`, `apply_s`, `apply_s_dag`: Hadamard and phase gates.
- `apply_x`, `apply_y`, `apply_z`: Pauli gates.
- `apply_sqrt_x`, `apply_sqrt_x_dag`, `apply_sqrt_y`, `apply_sqrt_y_dag`: square-root gates.
- `apply_cx`, `apply_cz`, `apply_swap`: two-qubit gates.
- `apply_gate`, `apply_circuit`: one gate, or a gate list in time order.
- `invert_circuit`, `cancel_inverse_pairs`: changes to a gate list.
- `propagate_pauli`, `propagate_pauli_back`: a Pauli string moved through a circuit.
- `pauli_to_z_circuit`: a circuit and a target qubit for one Pauli string.

Clifford tableaux:

- `conjugate`, `conjugate_inverse`: conjugation of a Pauli string.
- `compose`, `inverse`: composition and inverse.
- `is_symplectic`: the test for a symplectic basis.
- `synthesize`, `synthesis_bound`: a gate list for a tableau, and its gate bound.

Random values:

- `random_clifford`: a uniform random Clifford tableau.
- `random_pauli`, `random_pauli_nonidentity`: a random Pauli string.

Text:

- `parse_pauli`, `write_pauli`: text such as `+iXYZI`.
- `parse_pauli_reversed`, `write_pauli_reversed`: text in the reversed qubit order.
- `parse_pauli_sparse`, `write_pauli_sparse`: sparse text such as `+X0*Y1`.
- `parse_tableau`, `write_tableau`: text such as `+Z,+X`.

Sizes:

- `words`, `tableau_bits_len`, `tableau_signs_len`: the number of 64-bit words.

The [Python document](https://github.com/ricemath/ricemath-pauli/blob/main/docs/python.md) has the details.

## Errors and number types

An error raises a subclass of `PauliError`:

- `InvalidInputError`, `SizeMismatchError`, `ParseError` (each is also a `ValueError`).
- `BufferTooSmallError`, `NullPointerError` (each is also a `ValueError`).
- `NotSymplecticError` (also an `ArithmeticError`).
- `PanicError`, `UnknownError`.

`LibraryNotFoundError` (an `OSError`) reports a missing library.
A `PauliError` has the fields `status`, `kind`, `kind_name`, `name`, `reason` and `position`.
It also has `expected`, `found`, `index`, `expected_value` and `found_value`, which can be `None`.
An exception from your random word function reaches your code unchanged.

Numbers are Python `int` values. A word is an unsigned 64-bit integer.
A `PauliString` has `n`, `x`, `z` and `phase`.
The `x` and `z` fields are tuples of words. The `phase` field is `k` in `i^k`, from 0 to 3.
A `Tableau` has `n`, `bits` and `signs`. The `bits` and `signs` fields are tuples of words.
Pauli strings and tableaux have from 1 to 16384 qubits.
A gate is a tuple `(kind, a, b)`. `Gate` and `Letter` are `IntEnum` classes.

## Accuracy

The results are exact: they use bits and integers, with no floating point and no tolerance.
Each result has the same words as the Rust result.
Tests compare results with stored reference rows by exact equality.
For example, `product` has 666 rows and 3 error rows, and `is_symplectic` has 12256 rows.
The [validation report](https://github.com/ricemath/ricemath-pauli/blob/main/docs/validation-report.json) gives the counts for each function.

## Rust core

The package calls the Rust crate [`ricemath-pauli`](https://crates.io/crates/ricemath-pauli).

## Licence

`MIT OR Apache-2.0`
