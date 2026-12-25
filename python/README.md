# pyrmathpauli

**Languages:** [Rust](https://github.com/ricemath/ricemath-pauli/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-pauli/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-pauli/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-pauli/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-pauli/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-pauli/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-pauli/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-pauli/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-pauli/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-pauli/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-pauli/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-pauli/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-pauli/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-pauli/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-pauli/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-pauli/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-pauli/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-pauli/blob/main/docs/pages/under-construction.md#vb)

This library helps you work with the building blocks of quantum computers.
A quantum computer has parts called qubits. A qubit is the quantum version of a bit.
Engineers must often check what a circuit of simple steps does to a qubit.
This library gives the exact answer for a large family of such circuits.
It uses only whole numbers and bits, so the answers have no rounding errors.
Researchers and software teams use it to test quantum error correction and to build simulators.
Example: you write a circuit of 3 qubits with 10 steps. You ask what the circuit does to the string `XZI`. The library gives the new string, for example `-YZZ`, at once.

## Install

```sh
pip install pyrmathpauli
```

The newest release is 0.1.2.
The package needs Python 3.11 or later (`>=3.11`).
Wheels are built for these platforms:

- Linux x86_64 and aarch64.
- macOS x86_64 and arm64, version 11.0 or later.
- Windows x86_64 (AMD64).

| Platform | Package | State |
|---|---|---|
| Linux, macOS and Windows (listed above) | Wheel (abi3, Python 3.11 or later) | On PyPI |
| Any other system with Rust (for example FreeBSD, riscv64 or ppc64le) | Source package | Not on PyPI yet |
| Free-threaded Python 3.14t (Linux, macOS, Windows) | Wheel for free-threaded Python | Built by the workflow, not on PyPI yet |

A wheel has no runtime dependency. Add this line to your program:

```python
import pyrmathpauli as rp
```

The [install guide](https://github.com/ricemath/ricemath-pauli/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-pauli/blob/main/docs/python-wheels.md) and the [Python notes](https://github.com/ricemath/ricemath-pauli/blob/main/docs/python-notes.md) have more help.

## Quick start

This program multiplies `XYZ` by `ZZI`. Then it tests if the two strings commute.
In `parse_pauli`, the two numbers are the sizes of the storage for the x and z words.
In `product`, the last argument is the number of qubits of the result.
In `write_pauli`, the number is the size of the text.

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

This program gives an error. `product` needs two strings with the same number of qubits.

```python
import pyrmathpauli as rp

a = rp.parse_pauli("+X", 1, 1)
b = rp.parse_pauli("+XX", 1, 1)
try:
    rp.product(a, b, 1)
except rp.PauliError as error:
    print(type(error).__name__, isinstance(error, ValueError))
    print(error.kind_name, error.name)
    print(error.reason)
```

Output:

```text
SizeMismatchError True
size_mismatch b

```

## Functions

Each name links to its section. A function that has a number argument for storage needs a size that is large enough; the section says how large.

- [`words`](#words): Tells you how many 64-bit blocks you need to hold one bit for each of `n` qubits.
- [`tableau_bits_len`](#tableau_bits_len): Tells you how long the `bits` storage of a tableau must be.
- [`tableau_signs_len`](#tableau_signs_len): Tells you how long the `signs` storage of a tableau must be.
- [`is_symplectic`](#is_symplectic): Tells you if the bits of a table can come from a real Clifford operation.
- [`weight`](#weight): Tells you how many qubits a Pauli string changes.
- [`support`](#support): Gives you the list of qubits that a Pauli string changes.
- [`product`](#product): Multiplies two Pauli strings and gives the exact phase of the result.
- [`commutes`](#commutes): Tells you if two Pauli strings can swap places without a sign change.
- [`symplectic_inner_product`](#symplectic_inner_product): Gives 0 when two Pauli strings commute and 1 when they anticommute.
- [`parse_pauli`](#parse_pauli): Reads a Pauli string from text such as `-XZI`.
- [`write_pauli`](#write_pauli): Writes a Pauli string as text, such as `+iXYZI`.
- [`parse_pauli_sparse`](#parse_pauli_sparse): Reads a Pauli string that names only the qubits that are not `I`.
- [`write_pauli_sparse`](#write_pauli_sparse): Writes a Pauli string as text that names only the qubits that are not `I`.
- [`parse_pauli_reversed`](#parse_pauli_reversed): Reads a Pauli string that is written with the last qubit first.
- [`write_pauli_reversed`](#write_pauli_reversed): Writes a Pauli string with the last qubit first.
- [`parse_tableau`](#parse_tableau): Reads a Clifford operation from text such as `+Z,+X`.
- [`write_tableau`](#write_tableau): Writes a tableau as text.
- [`apply_h`](#apply_h): Adds the Hadamard gate to a tableau.
- [`apply_s`](#apply_s): Adds the phase gate S to a tableau.
- [`apply_s_dag`](#apply_s_dag): Adds the gate that undoes S.
- [`apply_x`](#apply_x): Adds the Pauli `X` gate, the bit flip, to a tableau.
- [`apply_y`](#apply_y): Adds the Pauli `Y` gate to a tableau.
- [`apply_z`](#apply_z): Adds the Pauli `Z` gate, the phase flip, to a tableau.
- [`apply_sqrt_x`](#apply_sqrt_x): Adds a gate to a tableau.
- [`apply_sqrt_x_dag`](#apply_sqrt_x_dag): Adds a gate to a tableau.
- [`apply_sqrt_y`](#apply_sqrt_y): Adds a gate to a tableau.
- [`apply_sqrt_y_dag`](#apply_sqrt_y_dag): Adds a gate to a tableau.
- [`apply_cx`](#apply_cx): Adds the controlled-NOT gate.
- [`apply_cz`](#apply_cz): Adds the controlled-Z gate.
- [`apply_swap`](#apply_swap): Adds a swap of two qubits.
- [`apply_gate`](#apply_gate): Adds one gate of any kind to a tableau.
- [`apply_circuit`](#apply_circuit): Adds a whole list of gates to a tableau.
- [`invert_circuit`](#invert_circuit): Gives the circuit that undoes a circuit.
- [`cancel_inverse_pairs`](#cancel_inverse_pairs): Removes two gates that follow each other and undo each other.
- [`propagate_pauli`](#propagate_pauli): Follows a Pauli string through a circuit, gate by gate, from the first gate to the last.
- [`propagate_pauli_back`](#propagate_pauli_back): Follows a Pauli string back through a circuit, from the last gate to the first.
- [`pauli_to_z_circuit`](#pauli_to_z_circuit): Builds a circuit that turns a Pauli string into one `Z` on one qubit.
- [`conjugate`](#conjugate): Tells you what a Clifford operation does to a Pauli string.
- [`conjugate_inverse`](#conjugate_inverse): Tells you what a Clifford operation undoes to a Pauli string.
- [`compose`](#compose): Joins two Clifford operations into one.
- [`inverse`](#inverse): Gives the operation that undoes a Clifford operation.
- [`synthesis_bound`](#synthesis_bound): Tells you how many gates you must make room for before you ask for a circuit.
- [`synthesize`](#synthesize): Builds a circuit of gates for a Clifford operation that you have as a tableau.
- [`random_clifford`](#random_clifford): Makes a random Clifford operation, where each possible operation is equally likely.
- [`random_pauli`](#random_pauli): Makes a random Pauli string.
- [`random_pauli_nonidentity`](#random_pauli_nonidentity): Makes a random Pauli string that has at least one letter that is not `I`.
- [`zero_state`](#zero_state): Makes the state of `n` qubits that are all `|0>`.
- [`measure_z`](#measure_z): Measures one qubit in the Z basis. If the result is not certain, it is the bit that you give, and the state collapses to match.
- [`measure_pauli`](#measure_pauli): Measures any Hermitian Pauli string (phase +1 or -1).
- [`expectation`](#expectation): Gives the mean value of a Hermitian Pauli string on the state: -1, 0 or 1. The state does not change.
- [`reset_z`](#reset_z): Sets a qubit to `|0>`: it measures Z and flips the qubit if the result was -1.
- [`states_equal`](#states_equal): Tells if two states of the same size are the same state.

### `words`

**In plain words:** Tells you how many 64-bit blocks you need to hold one bit for each of `n` qubits. Use it before you make storage for a Pauli string.
- **Call:** `def words(n: int) -> int`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | `int` | qubits | The number of qubits. | 0 or more |

- **Result:** `int`, unit: 64-bit words. The number of words for `n` bits, `n` divided by 64, rounded up.
- **Errors:** none.
- **Example:**

```python
import pyrmathpauli as rp

print(rp.words(100))
```

Output:

```text
2
```

- **Method:** It divides `n` by 64 and rounds up.

### `tableau_bits_len`

**In plain words:** Tells you how long the `bits` storage of a tableau must be. Use it before you make a tableau.
- **Call:** `def tableau_bits_len(n: int) -> int`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | `int` | qubits | The number of qubits. | 1 to 16384 |

- **Result:** `int`, unit: 64-bit words. The length that the `bits` field of a tableau needs.
- **Errors:**

  - `InvalidInputError` (also a `ValueError`): `n` is 0 or more than 16384. Use `n` from 1 to 16384.
- **Example:**

```python
import pyrmathpauli as rp

print(rp.tableau_bits_len(3))
```

Output:

```text
12
```

- **Method:** It checks `n` and then multiplies.

### `tableau_signs_len`

**In plain words:** Tells you how long the `signs` storage of a tableau must be. There is one sign for each of the `2n` rows.
- **Call:** `def tableau_signs_len(n: int) -> int`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | `int` | qubits | The number of qubits. | 1 to 16384 |

- **Result:** `int`, unit: 64-bit words. The length that the `signs` field of a tableau needs.
- **Errors:**

  - `InvalidInputError` (also a `ValueError`): `n` is 0 or more than 16384. Use `n` from 1 to 16384.
- **Example:**

```python
import pyrmathpauli as rp

print(rp.tableau_signs_len(3))
```

Output:

```text
1
```

- **Method:** It checks `n` and then rounds `2n` bits up to words.

### `is_symplectic`

**In plain words:** Tells you if the bits of a table can come from a real Clifford operation. Use it to check data that you read from a file or from a user.
- **Call:** `def is_symplectic(n: int, bits: Sequence[int]) -> bool`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | `int` | qubits | The number of qubits. | 1 to 16384 |
| `bits` | `Sequence[int]` | 64-bit words | The `bits` of a tableau. | Exactly `tableau_bits_len(n)` words; no bit set at or above `n`. |

- **Result:** `bool`, unit: none. `True` when the rows obey the symplectic rule.
- **Errors:**

  - `InvalidInputError` (also a `ValueError`): `n` is out of range, a bit at or above `n` is set, or `bits` has the wrong length. Fix `n` or the words.
- **Example:**

```python
import pyrmathpauli as rp

t = rp.parse_tableau("+Z,+X", rp.tableau_bits_len(1), rp.tableau_signs_len(1))
print(rp.is_symplectic(1, t.bits))
```

Output:

```text
True
```

- **Method:** It checks the commutation of each pair of rows with bit operations.

### `weight`

**In plain words:** Tells you how many qubits a Pauli string changes. Use it to measure how large an error is.
- **Call:** `def weight(p: PauliString) -> int`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | `PauliString` | none | The Pauli string. | Made by this package. |

- **Result:** `int`, unit: qubits. The number of qubits where `p` is not `I`.
- **Errors:** none.
- **Example:**

```python
import pyrmathpauli as rp

p = rp.parse_pauli("+XIZ", 1, 1)
print(rp.weight(p))
```

Output:

```text
2
```

- **Method:** It counts the qubits where the `x` bit or the `z` bit is set.

**`PauliString`** is a frozen dataclass. Its fields are:

- `n`: the number of qubits.
- `x`: a tuple of 64-bit words. Bit `q` is 1 when qubit `q` has `X` or `Y`.
- `z`: a tuple of 64-bit words. Bit `q` is 1 when qubit `q` has `Z` or `Y`.
- `phase`: the number `k` in `i^k`, from 0 to 3. So 0 is `+`, 1 is `+i`, 2 is `-` and 3 is `-i`.

**`Letter`** is an `IntEnum`: `I` is 0, `X` is 1, `Y` is 2 and `Z` is 3.

### `support`

**In plain words:** Gives you the list of qubits that a Pauli string changes. Use it to find where an error sits.
- **Call:** `def support(p: PauliString) -> tuple[int, ...]`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | `PauliString` | none | The Pauli string. | Made by this package. |

- **Result:** `tuple[int, ...]`, unit: qubit indexes. The qubits where `p` is not `I`, in increasing order.
- **Errors:** none.
- **Example:**

```python
import pyrmathpauli as rp

p = rp.parse_pauli("+XIZ", 1, 1)
print(rp.support(p))
```

Output:

```text
(0, 2)
```

- **Method:** It scans the combined `x` and `z` bits for set bits.

### `product`

**In plain words:** Multiplies two Pauli strings and gives the exact phase of the result. Use it when you join two errors or two checks.
- **Call:** `def product(a: PauliString, b: PauliString, out: int) -> PauliString`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | `PauliString` | none | The left string. | Made by this package. |
| `b` | `PauliString` | none | The right string. | Made by this package. |
| `out` | `int` | qubits | The number of qubits of the result that the call returns. | 1 to 16384 |

- **Result:** `PauliString`, unit: none. `a` times `b`, with the exact phase.
- **Errors:**

  - `SizeMismatchError` (also a `ValueError`): Two objects have different numbers of qubits. Give objects with the same `n`.
  - `InvalidInputError` (also a `ValueError`): `out` is not the number of qubits of `a`. Give `out = a.n`.
- **Example:**

```python
import pyrmathpauli as rp

a = rp.parse_pauli("+XYZ", 1, 1)
b = rp.parse_pauli("+ZZI", 1, 1)
c = rp.product(a, b, 3)
print(rp.write_pauli(c, 8))
```

Output:

```text
+YXZ
```

- **Method:** It combines the bits with exclusive or and counts the phase turns from the letters.

### `commutes`

**In plain words:** Tells you if two Pauli strings can swap places without a sign change. Use it to test if two checks can be measured together.
- **Call:** `def commutes(a: PauliString, b: PauliString) -> bool`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | `PauliString` | none | The Pauli string. | Made by this package. |
| `b` | `PauliString` | none | The Pauli string. | Made by this package. |

- **Result:** `bool`, unit: none. `True` when `a` and `b` commute.
- **Errors:**

  - `SizeMismatchError` (also a `ValueError`): Two objects have different numbers of qubits. Give objects with the same `n`.
- **Example:**

```python
import pyrmathpauli as rp

a = rp.parse_pauli("+XYZ", 1, 1)
b = rp.parse_pauli("+ZZI", 1, 1)
print(rp.commutes(a, b))
```

Output:

```text
True
```

- **Method:** It computes the symplectic inner product and tests whether it is 0.

### `symplectic_inner_product`

**In plain words:** Gives 0 when two Pauli strings commute and 1 when they anticommute. Use it when you want a number, for example to fill a matrix.
- **Call:** `def symplectic_inner_product(a: PauliString, b: PauliString) -> int`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | `PauliString` | none | The Pauli string. | Made by this package. |
| `b` | `PauliString` | none | The Pauli string. | Made by this package. |

- **Result:** `int`, unit: none. 0 when `a` and `b` commute, 1 when they anticommute.
- **Errors:**

  - `SizeMismatchError` (also a `ValueError`): Two objects have different numbers of qubits. Give objects with the same `n`.
- **Example:**

```python
import pyrmathpauli as rp

a = rp.parse_pauli("+X", 1, 1)
b = rp.parse_pauli("+Z", 1, 1)
print(rp.symplectic_inner_product(a, b))
```

Output:

```text
1
```

- **Method:** It takes the parity of the bits of `x_a` with `z_b` and of `z_a` with `x_b`.

### `parse_pauli`

**In plain words:** Reads a Pauli string from text such as `-XZI`. Use it to take input from a file or a person.
- **Call:** `def parse_pauli(s: str, x: int, z: int) -> PauliString`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `s` | `str` | none | The text of the Pauli string. | A phase, then one letter for each qubit. |
| `x` | `int` | 64-bit words | The size of the `x` storage. | Large enough for the text or the result. |
| `z` | `int` | 64-bit words | The size of the `z` storage. | Large enough for the text or the result. |

- **Result:** `PauliString`, unit: none. The parsed string.
- **Errors:**

  - `ParseError` (also a `ValueError`): The text has a letter or a sign that is not allowed. Write only `I`, `X`, `Y`, `Z`, a phase and the separators of the format.
  - `BufferTooSmallError` (also a `ValueError`): `x` or `z` is smaller than `words(n)`. Give at least `rp.words(n)` words.
- **Example:**

```python
import pyrmathpauli as rp

p = rp.parse_pauli("+iXYZI", 1, 1)
print(p)
```

Output:

```text
PauliString(n=4, x=(3,), z=(6,), phase=1)
```

- **Method:** It reads the sign and then sets the `x` and `z` bits for each letter.

### `write_pauli`

**In plain words:** Writes a Pauli string as text, such as `+iXYZI`. Use it to show a result or to save it.
- **Call:** `def write_pauli(p: PauliString, w: int) -> str`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | `PauliString` | none | The Pauli string. | Made by this package. |
| `w` | `int` | 64-bit words | The capacity of the text. | Large enough for the text or the result. |

- **Result:** `str`, unit: none. The text, for example `+iXYZI`.
- **Errors:**

  - `BufferTooSmallError` (also a `ValueError`): `w` is too small for the text. Give a larger `w`.
- **Example:**

```python
import pyrmathpauli as rp

p = rp.parse_pauli("+XYZ", 1, 1)
print(rp.write_pauli(p, 8))
```

Output:

```text
+XYZ
```

- **Method:** It writes the sign from the phase and then one letter for each qubit.

### `parse_pauli_sparse`

**In plain words:** Reads a Pauli string that names only the qubits that are not `I`. Use it for long strings that have few letters.
- **Call:** `def parse_pauli_sparse(s: str, n: int, x: int, z: int) -> PauliString`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `s` | `str` | none | Sparse text such as `+X0*Y1`. | A phase, then letter and qubit number pairs. |
| `n` | `int` | qubits | The number of qubits. | 1 to 16384 |
| `x` | `int` | 64-bit words | The size of the `x` storage. | Large enough for the text or the result. |
| `z` | `int` | 64-bit words | The size of the `z` storage. | Large enough for the text or the result. |

- **Result:** `PauliString`, unit: none. The parsed string with `n` qubits.
- **Errors:**

  - `ParseError` (also a `ValueError`): The text has a letter or a sign that is not allowed. Write only `I`, `X`, `Y`, `Z`, a phase and the separators of the format.
  - `BufferTooSmallError` (also a `ValueError`): `x` or `z` is too small. Give at least `rp.words(n)` words.
- **Example:**

```python
import pyrmathpauli as rp

p = rp.parse_pauli_sparse("+X0*Y1", 2, 1, 1)
print(rp.write_pauli(p, 8))
```

Output:

```text
+XY
```

- **Method:** It parses or writes the text with the same rules as `parse_pauli` and `write_pauli`, with the sparse or reversed order.

### `write_pauli_sparse`

**In plain words:** Writes a Pauli string as text that names only the qubits that are not `I`.
- **Call:** `def write_pauli_sparse(p: PauliString, w: int) -> str`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | `PauliString` | none | The Pauli string. | Made by this package. |
| `w` | `int` | 64-bit words | The capacity of the text. | Large enough for the text or the result. |

- **Result:** `str`, unit: none. Sparse text such as `+X0*Y1`.
- **Errors:**

  - `BufferTooSmallError` (also a `ValueError`): `w` is too small for the text. Give a larger `w`.
- **Example:**

```python
import pyrmathpauli as rp

p = rp.parse_pauli("+XYI", 1, 1)
print(rp.write_pauli_sparse(p, 16))
```

Output:

```text
+X0*Y1
```

- **Method:** It parses or writes the text with the same rules as `parse_pauli` and `write_pauli`, with the sparse or reversed order.

### `parse_pauli_reversed`

**In plain words:** Reads a Pauli string that is written with the last qubit first.
- **Call:** `def parse_pauli_reversed(s: str, x: int, z: int) -> PauliString`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `s` | `str` | none | The text of the Pauli string. | A phase, then one letter for each qubit. |
| `x` | `int` | 64-bit words | The size of the `x` storage. | Large enough for the text or the result. |
| `z` | `int` | 64-bit words | The size of the `z` storage. | Large enough for the text or the result. |

- **Result:** `PauliString`, unit: none. The parsed string. The last letter of the text is qubit 0.
- **Errors:**

  - `ParseError` (also a `ValueError`): The text has a letter or a sign that is not allowed. Write only `I`, `X`, `Y`, `Z`, a phase and the separators of the format.
  - `BufferTooSmallError` (also a `ValueError`): `x` or `z` is too small. Give at least `rp.words(n)` words.
- **Example:**

```python
import pyrmathpauli as rp

p = rp.parse_pauli_reversed("+XYZ", 1, 1)
print(rp.write_pauli(p, 8))
```

Output:

```text
+ZYX
```

- **Method:** It parses or writes the text with the same rules as `parse_pauli` and `write_pauli`, with the sparse or reversed order.

### `write_pauli_reversed`

**In plain words:** Writes a Pauli string with the last qubit first.
- **Call:** `def write_pauli_reversed(p: PauliString, w: int) -> str`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | `PauliString` | none | The Pauli string. | Made by this package. |
| `w` | `int` | 64-bit words | The capacity of the text. | Large enough for the text or the result. |

- **Result:** `str`, unit: none. The text with qubit 0 last.
- **Errors:**

  - `BufferTooSmallError` (also a `ValueError`): `w` is too small for the text. Give a larger `w`.
- **Example:**

```python
import pyrmathpauli as rp

p = rp.parse_pauli("+XYZ", 1, 1)
print(rp.write_pauli_reversed(p, 8))
```

Output:

```text
+ZYX
```

- **Method:** It parses or writes the text with the same rules as `parse_pauli` and `write_pauli`, with the sparse or reversed order.

### `parse_tableau`

**In plain words:** Reads a Clifford operation from text such as `+Z,+X`. Use it to load a saved operation.
- **Call:** `def parse_tableau(s: str, bits: int, signs: int) -> Tableau`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `s` | `str` | none | The text of the tableau, for example `+Z,+X`. | One signed row for each of the `2n` rows, with commas. |
| `bits` | `int` | 64-bit words | The size of the `bits` storage. | Large enough for the text or the result. |
| `signs` | `int` | 64-bit words | The size of the `signs` storage. | Large enough for the text or the result. |

- **Result:** `Tableau`, unit: none. The parsed tableau.
- **Errors:**

  - `ParseError` (also a `ValueError`): The text has a letter or a sign that is not allowed. Write only `I`, `X`, `Y`, `Z`, a phase and the separators of the format.
  - `BufferTooSmallError` (also a `ValueError`): `bits` or `signs` is too small. Use `rp.tableau_bits_len(n)` and `rp.tableau_signs_len(n)`.
  - `InvalidInputError` (also a `ValueError`): The rows are not a valid tableau. Check the text.
- **Example:**

```python
import pyrmathpauli as rp

t = rp.parse_tableau("+Z,+X", rp.tableau_bits_len(1), rp.tableau_signs_len(1))
print(t)
```

Output:

```text
Tableau(n=1, bits=(0, 1, 1, 0), signs=(0,))
```

- **Method:** It checks the whole text first, then sets the bits and signs, then checks the symplectic rule.

**`Tableau`** is a frozen dataclass. Its fields are:

- `n`: the number of qubits.
- `bits`: a tuple of 64-bit words. They hold the `x` and `z` bits of the `2n` rows.
- `signs`: a tuple of 64-bit words. They hold one sign bit for each row.

### `write_tableau`

**In plain words:** Writes a tableau as text. Use it to save or to show a Clifford operation.
- **Call:** `def write_tableau(t: Tableau, w: int) -> str`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `t` | `Tableau` | none | The Clifford tableau. | Made by this package. |
| `w` | `int` | 64-bit words | The capacity of the text. | Large enough for the text or the result. |

- **Result:** `str`, unit: none. The text of the tableau.
- **Errors:**

  - `BufferTooSmallError` (also a `ValueError`): `w` is too small for the text. Give a larger `w`.
- **Example:**

```python
import pyrmathpauli as rp

t = rp.parse_tableau("+Z,+X", rp.tableau_bits_len(1), rp.tableau_signs_len(1))
print(rp.write_tableau(t, 16))
```

Output:

```text
+Z,+X
```

- **Method:** It writes each row as a sign and letters.

### `apply_h`

**In plain words:** Adds the Hadamard gate to a tableau. The Hadamard gate swaps the roles of `X` and `Z` on one qubit.
- **Call:** `def apply_h(t: Tableau, q: int) -> Tableau`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `t` | `Tableau` | none | The Clifford tableau. | Made by this package. |
| `q` | `int` | qubit index | The qubit to change. Qubits count from 0. | 0 to `t.n - 1` |

- **Result:** `Tableau`, unit: none. A new tableau. The call does not change the tableau that you gave.
- **Errors:**

  - `InvalidInputError` (also a `ValueError`): `q` is not smaller than `t.n`. Use a qubit from 0 to `t.n - 1`.
- **Example:**

```python
import pyrmathpauli as rp

t = rp.parse_tableau("+Z,+X", rp.tableau_bits_len(1), rp.tableau_signs_len(1))
print(rp.write_tableau(rp.apply_h(t, 0), 16))
```

Output:

```text
+X,+Z
```

- **Method:** It swaps the `x` and `z` bits of qubit `q` in each row and flips the sign when both are set.

### `apply_s`

**In plain words:** Adds the phase gate S to a tableau. It turns `X` into `Y` on one qubit.
- **Call:** `def apply_s(t: Tableau, q: int) -> Tableau`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `t` | `Tableau` | none | The Clifford tableau. | Made by this package. |
| `q` | `int` | qubit index | The qubit to change. Qubits count from 0. | 0 to `t.n - 1` |

- **Result:** `Tableau`, unit: none. A new tableau. The call does not change the tableau that you gave.
- **Errors:**

  - `InvalidInputError` (also a `ValueError`): `q` is not smaller than `t.n`. Use a qubit from 0 to `t.n - 1`.
- **Example:**

```python
import pyrmathpauli as rp

t = rp.parse_tableau("+Z,+X", rp.tableau_bits_len(1), rp.tableau_signs_len(1))
print(rp.write_tableau(rp.apply_s(t, 0), 16))
```

Output:

```text
+Z,+Y
```

- **Method:** It adds the `x` bit to the `z` bit of qubit `q` in each row and flips the sign when both are set.

### `apply_s_dag`

**In plain words:** Adds the gate that undoes S. Use it to take back an S gate.
- **Call:** `def apply_s_dag(t: Tableau, q: int) -> Tableau`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `t` | `Tableau` | none | The Clifford tableau. | Made by this package. |
| `q` | `int` | qubit index | The qubit to change. Qubits count from 0. | 0 to `t.n - 1` |

- **Result:** `Tableau`, unit: none. A new tableau. The call does not change the tableau that you gave.
- **Errors:**

  - `InvalidInputError` (also a `ValueError`): `q` is not smaller than `t.n`. Use a qubit from 0 to `t.n - 1`.
- **Example:**

```python
import pyrmathpauli as rp

t = rp.parse_tableau("+Z,+X", rp.tableau_bits_len(1), rp.tableau_signs_len(1))
print(rp.write_tableau(rp.apply_s_dag(t, 0), 16))
```

Output:

```text
+Z,-Y
```

- **Method:** It uses the same bit change as S with the sign rule for the inverse.

### `apply_x`

**In plain words:** Adds the Pauli `X` gate, the bit flip, to a tableau.
- **Call:** `def apply_x(t: Tableau, q: int) -> Tableau`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `t` | `Tableau` | none | The Clifford tableau. | Made by this package. |
| `q` | `int` | qubit index | The qubit to change. Qubits count from 0. | 0 to `t.n - 1` |

- **Result:** `Tableau`, unit: none. A new tableau. The call does not change the tableau that you gave.
- **Errors:**

  - `InvalidInputError` (also a `ValueError`): `q` is not smaller than `t.n`. Use a qubit from 0 to `t.n - 1`.
- **Example:**

```python
import pyrmathpauli as rp

t = rp.parse_tableau("+Z,+X", rp.tableau_bits_len(1), rp.tableau_signs_len(1))
print(rp.write_tableau(rp.apply_x(t, 0), 16))
```

Output:

```text
-Z,+X
```

- **Method:** It flips the sign of each row that has `Z` or `Y` on qubit `q`.

### `apply_y`

**In plain words:** Adds the Pauli `Y` gate to a tableau.
- **Call:** `def apply_y(t: Tableau, q: int) -> Tableau`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `t` | `Tableau` | none | The Clifford tableau. | Made by this package. |
| `q` | `int` | qubit index | The qubit to change. Qubits count from 0. | 0 to `t.n - 1` |

- **Result:** `Tableau`, unit: none. A new tableau. The call does not change the tableau that you gave.
- **Errors:**

  - `InvalidInputError` (also a `ValueError`): `q` is not smaller than `t.n`. Use a qubit from 0 to `t.n - 1`.
- **Example:**

```python
import pyrmathpauli as rp

t = rp.parse_tableau("+Z,+X", rp.tableau_bits_len(1), rp.tableau_signs_len(1))
print(rp.write_tableau(rp.apply_y(t, 0), 16))
```

Output:

```text
-Z,-X
```

- **Method:** It flips the sign of each row that has `X` or `Z` on qubit `q`.

### `apply_z`

**In plain words:** Adds the Pauli `Z` gate, the phase flip, to a tableau.
- **Call:** `def apply_z(t: Tableau, q: int) -> Tableau`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `t` | `Tableau` | none | The Clifford tableau. | Made by this package. |
| `q` | `int` | qubit index | The qubit to change. Qubits count from 0. | 0 to `t.n - 1` |

- **Result:** `Tableau`, unit: none. A new tableau. The call does not change the tableau that you gave.
- **Errors:**

  - `InvalidInputError` (also a `ValueError`): `q` is not smaller than `t.n`. Use a qubit from 0 to `t.n - 1`.
- **Example:**

```python
import pyrmathpauli as rp

t = rp.parse_tableau("+Z,+X", rp.tableau_bits_len(1), rp.tableau_signs_len(1))
print(rp.write_tableau(rp.apply_z(t, 0), 16))
```

Output:

```text
+Z,-X
```

- **Method:** It flips the sign of each row that has `X` or `Y` on qubit `q`.

### `apply_sqrt_x`

**In plain words:** Adds a gate to a tableau. The square root of the `X` gate.
- **Call:** `def apply_sqrt_x(t: Tableau, q: int) -> Tableau`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `t` | `Tableau` | none | The Clifford tableau. | Made by this package. |
| `q` | `int` | qubit index | The qubit to change. Qubits count from 0. | 0 to `t.n - 1` |

- **Result:** `Tableau`, unit: none. A new tableau. The call does not change the tableau that you gave.
- **Errors:**

  - `InvalidInputError` (also a `ValueError`): `q` is not smaller than `t.n`. Use a qubit from 0 to `t.n - 1`.
- **Example:**

```python
import pyrmathpauli as rp

t = rp.parse_tableau("+Z,+X", rp.tableau_bits_len(1), rp.tableau_signs_len(1))
print(rp.write_tableau(rp.apply_sqrt_x(t, 0), 16))
```

Output:

```text
-Y,+X
```

- **Method:** It applies the gate to each row of the tableau with bit operations, and it updates the signs.

### `apply_sqrt_x_dag`

**In plain words:** Adds a gate to a tableau. The inverse of the square root of the `X` gate.
- **Call:** `def apply_sqrt_x_dag(t: Tableau, q: int) -> Tableau`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `t` | `Tableau` | none | The Clifford tableau. | Made by this package. |
| `q` | `int` | qubit index | The qubit to change. Qubits count from 0. | 0 to `t.n - 1` |

- **Result:** `Tableau`, unit: none. A new tableau. The call does not change the tableau that you gave.
- **Errors:**

  - `InvalidInputError` (also a `ValueError`): `q` is not smaller than `t.n`. Use a qubit from 0 to `t.n - 1`.
- **Example:**

```python
import pyrmathpauli as rp

t = rp.parse_tableau("+Z,+X", rp.tableau_bits_len(1), rp.tableau_signs_len(1))
print(rp.write_tableau(rp.apply_sqrt_x_dag(t, 0), 16))
```

Output:

```text
+Y,+X
```

- **Method:** It applies the gate to each row of the tableau with bit operations, and it updates the signs.

### `apply_sqrt_y`

**In plain words:** Adds a gate to a tableau. The square root of the `Y` gate.
- **Call:** `def apply_sqrt_y(t: Tableau, q: int) -> Tableau`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `t` | `Tableau` | none | The Clifford tableau. | Made by this package. |
| `q` | `int` | qubit index | The qubit to change. Qubits count from 0. | 0 to `t.n - 1` |

- **Result:** `Tableau`, unit: none. A new tableau. The call does not change the tableau that you gave.
- **Errors:**

  - `InvalidInputError` (also a `ValueError`): `q` is not smaller than `t.n`. Use a qubit from 0 to `t.n - 1`.
- **Example:**

```python
import pyrmathpauli as rp

t = rp.parse_tableau("+Z,+X", rp.tableau_bits_len(1), rp.tableau_signs_len(1))
print(rp.write_tableau(rp.apply_sqrt_y(t, 0), 16))
```

Output:

```text
+X,-Z
```

- **Method:** It applies the gate to each row of the tableau with bit operations, and it updates the signs.

### `apply_sqrt_y_dag`

**In plain words:** Adds a gate to a tableau. The inverse of the square root of the `Y` gate.
- **Call:** `def apply_sqrt_y_dag(t: Tableau, q: int) -> Tableau`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `t` | `Tableau` | none | The Clifford tableau. | Made by this package. |
| `q` | `int` | qubit index | The qubit to change. Qubits count from 0. | 0 to `t.n - 1` |

- **Result:** `Tableau`, unit: none. A new tableau. The call does not change the tableau that you gave.
- **Errors:**

  - `InvalidInputError` (also a `ValueError`): `q` is not smaller than `t.n`. Use a qubit from 0 to `t.n - 1`.
- **Example:**

```python
import pyrmathpauli as rp

t = rp.parse_tableau("+Z,+X", rp.tableau_bits_len(1), rp.tableau_signs_len(1))
print(rp.write_tableau(rp.apply_sqrt_y_dag(t, 0), 16))
```

Output:

```text
-X,+Z
```

- **Method:** It applies the gate to each row of the tableau with bit operations, and it updates the signs.

### `apply_cx`

**In plain words:** Adds the controlled-NOT gate. It flips the target qubit when the control qubit is set.
- **Call:** `def apply_cx(t: Tableau, control: int, target: int) -> Tableau`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `t` | `Tableau` | none | The Clifford tableau. | Made by this package. |
| `control` | `int` | qubit index | The first qubit. | 0 to `t.n - 1` |
| `target` | `int` | qubit index | The second qubit. | 0 to `t.n - 1`, not the first qubit |

- **Result:** `Tableau`, unit: none. A new tableau. The call does not change the tableau that you gave.
- **Errors:**

  - `InvalidInputError` (also a `ValueError`): A qubit index is not smaller than `t.n`, or the two qubits are the same. Use two different qubits from 0 to `t.n - 1`.
- **Example:**

```python
import pyrmathpauli as rp

t = rp.parse_tableau("+ZI,+IZ,+XI,+IX", rp.tableau_bits_len(2), rp.tableau_signs_len(2))
t = rp.apply_h(t, 0)
print(rp.write_tableau(rp.apply_cx(t, 0, 1), 64))
```

Output:

```text
+XX,+ZZ,+ZI,+IX
```

- **Method:** It updates the bits of both qubits in each row and flips the sign by the gate rule.

### `apply_cz`

**In plain words:** Adds the controlled-Z gate. It flips the phase when both qubits are set. The order of the two qubits does not matter.
- **Call:** `def apply_cz(t: Tableau, a: int, b: int) -> Tableau`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `t` | `Tableau` | none | The Clifford tableau. | Made by this package. |
| `a` | `int` | qubit index | The first qubit. | 0 to `t.n - 1` |
| `b` | `int` | qubit index | The second qubit. | 0 to `t.n - 1`, not the first qubit |

- **Result:** `Tableau`, unit: none. A new tableau. The call does not change the tableau that you gave.
- **Errors:**

  - `InvalidInputError` (also a `ValueError`): A qubit index is not smaller than `t.n`, or the two qubits are the same. Use two different qubits from 0 to `t.n - 1`.
- **Example:**

```python
import pyrmathpauli as rp

t = rp.parse_tableau("+ZI,+IZ,+XI,+IX", rp.tableau_bits_len(2), rp.tableau_signs_len(2))
t = rp.apply_h(t, 0)
print(rp.write_tableau(rp.apply_cz(t, 0, 1), 64))
```

Output:

```text
+XZ,+IZ,+ZI,+ZX
```

- **Method:** It updates the bits of both qubits in each row and flips the sign by the gate rule.

### `apply_swap`

**In plain words:** Adds a swap of two qubits. Use it to move the contents of two qubits.
- **Call:** `def apply_swap(t: Tableau, a: int, b: int) -> Tableau`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `t` | `Tableau` | none | The Clifford tableau. | Made by this package. |
| `a` | `int` | qubit index | The first qubit. | 0 to `t.n - 1` |
| `b` | `int` | qubit index | The second qubit. | 0 to `t.n - 1`, not the first qubit |

- **Result:** `Tableau`, unit: none. A new tableau. The call does not change the tableau that you gave.
- **Errors:**

  - `InvalidInputError` (also a `ValueError`): A qubit index is not smaller than `t.n`, or the two qubits are the same. Use two different qubits from 0 to `t.n - 1`.
- **Example:**

```python
import pyrmathpauli as rp

t = rp.parse_tableau("+ZI,+IZ,+XI,+IX", rp.tableau_bits_len(2), rp.tableau_signs_len(2))
t = rp.apply_h(t, 0)
print(rp.write_tableau(rp.apply_swap(t, 0, 1), 64))
```

Output:

```text
+IX,+ZI,+IZ,+XI
```

- **Method:** It swaps the bits of the two qubits in each row.

### `apply_gate`

**In plain words:** Adds one gate of any kind to a tableau. Use it when the gate comes from data.
- **Call:** `def apply_gate(t: Tableau, gate: tuple[int, int, int]) -> Tableau`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `t` | `Tableau` | none | The Clifford tableau. | Made by this package. |
| `gate` | `tuple[int, int, int]` | none | A gate `(kind, a, b)`. `kind` is a `Gate` value. | Qubits below `t.n`. |

- **Result:** `Tableau`, unit: none. A new tableau. The call does not change the tableau that you gave.
- **Errors:**

  - `InvalidInputError` (also a `ValueError`): The gate kind is unknown or a qubit is out of range. Use a `Gate` value and valid qubits.
- **Example:**

```python
import pyrmathpauli as rp

t = rp.parse_tableau("+Z,+X", rp.tableau_bits_len(1), rp.tableau_signs_len(1))
t = rp.apply_gate(t, (rp.Gate.H, 0, 0))
print(rp.write_tableau(t, 16))
```

Output:

```text
+X,+Z
```

- **Method:** It checks the gate and calls the function for that gate.

**`Gate`** is an `IntEnum`: `H` 0, `S` 1, `S_DAG` 2, `X` 3, `Y` 4, `Z` 5, `CX` 6, `CZ` 7 and `SWAP` 8. A gate is a tuple `(kind, a, b)`. For a one-qubit gate, `a` is the qubit and `b` is not used.

### `apply_circuit`

**In plain words:** Adds a whole list of gates to a tableau. It checks all gates first, so a bad list changes nothing.
- **Call:** `def apply_circuit(t: Tableau, gates: _Gates) -> Tableau`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `t` | `Tableau` | none | The Clifford tableau. | Made by this package. |
| `gates` | `Sequence[tuple[int, int, int]]` | none | The gates in time order. | Valid gate kinds and qubits. |

- **Result:** `Tableau`, unit: none. A new tableau. The call does not change the tableau that you gave.
- **Errors:**

  - `InvalidInputError` (also a `ValueError`): A gate is not valid for `t`. Fix the gate.
- **Example:**

```python
import pyrmathpauli as rp

t = rp.parse_tableau("+ZI,+IZ,+XI,+IX", rp.tableau_bits_len(2), rp.tableau_signs_len(2))
gates = [(rp.Gate.H, 0, 0), (rp.Gate.CX, 0, 1)]
print(rp.write_tableau(rp.apply_circuit(t, gates), 64))
```

Output:

```text
+XX,+ZZ,+ZI,+IX
```

- **Method:** It checks each gate and then applies them in order.

### `invert_circuit`

**In plain words:** Gives you the circuit that undoes a list of gates.
- **Call:** `def invert_circuit(n: int, gates: _Gates, out: int) -> _Circuit`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | `int` | qubits | The number of qubits. | 1 to 16384 |
| `gates` | `Sequence[tuple[int, int, int]]` | none | The gates in time order. | Valid gate kinds and qubits. |
| `out` | `int` | gates | The capacity for the result. | At least `len(gates)` |

- **Result:** `tuple[tuple[int, int, int], ...]`, unit: none. The inverse circuit: the inverse gates in reverse order.
- **Errors:**

  - `BufferTooSmallError` (also a `ValueError`): `out` is smaller than the number of gates. Give a larger `out`.
  - `InvalidInputError` (also a `ValueError`): A gate is not valid for `n` qubits. Fix the gate.
- **Example:**

```python
import pyrmathpauli as rp

gates = [(rp.Gate.H, 0, 0), (rp.Gate.CX, 0, 1)]
print(rp.invert_circuit(2, gates, 2))
```

Output:

```text
((6, 0, 1), (0, 0, 0))
```

- **Method:** It reads the gates in order and uses the rules of each Clifford gate on the bits of the string or of the circuit.

### `cancel_inverse_pairs`

**In plain words:** Removes adjacent gates that undo each other. It can find more pairs after a removal.
- **Call:** `def cancel_inverse_pairs(n: int, gates: _Gates) -> _Circuit`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | `int` | qubits | The number of qubits. | 1 to 16384 |
| `gates` | `Sequence[tuple[int, int, int]]` | none | The gates in time order. | Valid gate kinds and qubits. |

- **Result:** `tuple[tuple[int, int, int], ...]`, unit: none. The gates that stay after the cancelled pairs are removed.
- **Errors:**

  - `InvalidInputError` (also a `ValueError`): A gate is not valid for `n` qubits. Fix the gate.
- **Example:**

```python
import pyrmathpauli as rp

gates = [(rp.Gate.H, 0, 0), (rp.Gate.H, 0, 0), (rp.Gate.CX, 0, 1)]
print(rp.cancel_inverse_pairs(2, gates))
```

Output:

```text
((6, 0, 1),)
```

- **Method:** It reads the gates in order and uses the rules of each Clifford gate on the bits of the string or of the circuit.

### `propagate_pauli`

**In plain words:** Follows a Pauli string forward through a circuit.
- **Call:** `def propagate_pauli(gates: _Gates, p: PauliString) -> PauliString`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `gates` | `Sequence[tuple[int, int, int]]` | none | The gates in time order. | Valid gate kinds and qubits. |
| `p` | `PauliString` | none | The Pauli string. | Made by this package. |

- **Result:** `PauliString`, unit: none. The string after the circuit.
- **Errors:**

  - `InvalidInputError` (also a `ValueError`): A gate is not valid for `p.n` qubits. Fix the gate.
- **Example:**

```python
import pyrmathpauli as rp

gates = [(rp.Gate.H, 0, 0), (rp.Gate.CX, 0, 1)]
p = rp.parse_pauli("+XI", 1, 1)
print(rp.write_pauli(rp.propagate_pauli(gates, p), 8))
```

Output:

```text
+ZI
```

- **Method:** It reads the gates in order and uses the rules of each Clifford gate on the bits of the string or of the circuit.

### `propagate_pauli_back`

**In plain words:** Follows a Pauli string backward through a circuit.
- **Call:** `def propagate_pauli_back(gates: _Gates, p: PauliString) -> PauliString`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `gates` | `Sequence[tuple[int, int, int]]` | none | The gates in time order. | Valid gate kinds and qubits. |
| `p` | `PauliString` | none | The Pauli string. | Made by this package. |

- **Result:** `PauliString`, unit: none. The string before the circuit.
- **Errors:**

  - `InvalidInputError` (also a `ValueError`): A gate is not valid for `p.n` qubits. Fix the gate.
- **Example:**

```python
import pyrmathpauli as rp

gates = [(rp.Gate.H, 0, 0), (rp.Gate.CX, 0, 1)]
p = rp.parse_pauli("+XI", 1, 1)
print(rp.write_pauli(rp.propagate_pauli_back(gates, p), 8))
```

Output:

```text
+ZX
```

- **Method:** It reads the gates in order and uses the rules of each Clifford gate on the bits of the string or of the circuit.

### `pauli_to_z_circuit`

**In plain words:** Builds gates that turn a nonidentity Pauli string into one positive Z letter.
- **Call:** `def pauli_to_z_circuit(p: PauliString, gates: int) -> tuple[_Circuit, int]`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | `PauliString` | none | The Pauli string. | Made by this package. |
| `gates` | `int` | gates | The capacity for the circuit. | Large enough for the circuit. |

- **Result:** `tuple[tuple[tuple[int, int, int], ...], int]`, unit: gates and qubit index. A circuit and a target qubit. The circuit turns `p` into a single `Z` on the target qubit.
- **Errors:**

  - `BufferTooSmallError` (also a `ValueError`): `gates` is too small. Give a larger `gates`.
- **Example:**

```python
import pyrmathpauli as rp

p = rp.parse_pauli("+XY", 1, 1)
print(rp.pauli_to_z_circuit(p, 8))
```

Output:

```text
(((0, 0, 0), (2, 1, 0), (0, 1, 0), (6, 1, 0)), 0)
```

- **Method:** It reads the gates in order and uses the rules of each Clifford gate on the bits of the string or of the circuit.

### `conjugate`

**In plain words:** Tells you what a Clifford operation does to a Pauli string. Use it to follow an error through a circuit.
- **Call:** `def conjugate(t: Tableau, p: PauliString, out: int) -> PauliString`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `t` | `Tableau` | none | The Clifford tableau. | Made by this package. |
| `p` | `PauliString` | none | The Pauli string. | Made by this package. |
| `out` | `int` | qubits | The number of qubits of the result that the call returns. | 1 to 16384 |

- **Result:** `PauliString`, unit: none. The changed string, with its exact phase.
- **Errors:**

  - `SizeMismatchError` (also a `ValueError`): Two objects have different numbers of qubits. Give objects with the same `n`.
- **Example:**

```python
import pyrmathpauli as rp

t = rp.parse_tableau("+Z,+X", rp.tableau_bits_len(1), rp.tableau_signs_len(1))
p = rp.parse_pauli("+Z", 1, 1)
t = rp.apply_h(t, 0)
print(rp.write_pauli(rp.conjugate(t, p, 1), 8))
```

Output:

```text
+Z
```

- **Method:** It multiplies the rows of the tableau that match the letters of `p`.

### `conjugate_inverse`

**In plain words:** Tells you how a Pauli string changes when you undo a Clifford operation.
- **Call:** `def conjugate_inverse(t: Tableau, p: PauliString, out: int, work: int) -> PauliString`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `t` | `Tableau` | none | The Clifford tableau. | Made by this package. |
| `p` | `PauliString` | none | The Pauli string. | Made by this package. |
| `out` | `int` | qubits | The number of qubits of the result that the call returns. | 1 to 16384 |
| `work` | `int` | 64-bit words | The scratch storage. | `2 * words(n)` |

- **Result:** `PauliString`, unit: none. The string that `conjugate` changes into `p`.
- **Errors:**

  - `SizeMismatchError` (also a `ValueError`): Two objects have different numbers of qubits. Give objects with the same `n`.
  - `BufferTooSmallError` (also a `ValueError`): `work` is too small. Give a larger `work`.
- **Example:**

```python
import pyrmathpauli as rp

t = rp.parse_tableau("+Z,+X", rp.tableau_bits_len(1), rp.tableau_signs_len(1))
p = rp.parse_pauli("+Z", 1, 1)
t = rp.apply_h(t, 0)
print(rp.write_pauli(rp.conjugate_inverse(t, p, 1, 2), 8))
```

Output:

```text
+Z
```

- **Method:** It uses the inverse of the tableau to find the string that `conjugate` changes into `p`.

### `compose`

**In plain words:** Joins two Clifford operations into one. The first runs before the second. Use it to merge two circuits into one tableau.
- **Call:** `def compose(first: Tableau, second: Tableau, out: int) -> Tableau`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `first` | `Tableau` | none | The operation that runs first. | Same `n` as `second`. |
| `second` | `Tableau` | none | The operation that runs second. | Same `n` as `first`. |
| `out` | `int` | qubits | The number of qubits of the tableau that the call returns. | 1 to 16384 |

- **Result:** `Tableau`, unit: none. The operation `first` and then `second`.
- **Errors:**

  - `SizeMismatchError` (also a `ValueError`): Two objects have different numbers of qubits. Give objects with the same `n`.
- **Example:**

```python
import pyrmathpauli as rp

t = rp.parse_tableau("+Z,+X", rp.tableau_bits_len(1), rp.tableau_signs_len(1))
u = rp.apply_h(t, 0)
print(rp.write_tableau(rp.compose(u, u, 1), 16))
```

Output:

```text
+X,+Z
```

- **Method:** It conjugates each row of `first` by `second`.

### `inverse`

**In plain words:** Gives the operation that undoes a Clifford operation. Use it to run a circuit backward.
- **Call:** `def inverse(t: Tableau, out: int) -> Tableau`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `t` | `Tableau` | none | The Clifford tableau. | Made by this package. |
| `out` | `int` | qubits | The number of qubits of the tableau that the call returns. | 1 to 16384 |

- **Result:** `Tableau`, unit: none. The operation that undoes `t`.
- **Errors:**

  - `SizeMismatchError` (also a `ValueError`): Two objects have different numbers of qubits. Give objects with the same `n`.
- **Example:**

```python
import pyrmathpauli as rp

t = rp.parse_tableau("+Z,+X", rp.tableau_bits_len(1), rp.tableau_signs_len(1))
u = rp.apply_s(t, 0)
print(rp.write_tableau(rp.inverse(u, 1), 16))
```

Output:

```text
+Y,+X
```

- **Method:** It transposes the symplectic bit matrix and fixes the signs.

### `synthesis_bound`

**In plain words:** Tells you how many gates you must make room for before you ask for a circuit. It is an upper limit.
- **Call:** `def synthesis_bound(n: int) -> int`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | `int` | qubits | The number of qubits. | 1 to 16384 |

- **Result:** `int`, unit: gates. The largest number of gates that `synthesize` can write for `n` qubits.
- **Errors:**

  - `InvalidInputError` (also a `ValueError`): `n` is out of range. Use `n` from 1 to 16384.
- **Example:**

```python
import pyrmathpauli as rp

print(rp.synthesis_bound(2))
```

Output:

```text
17
```

- **Method:** It checks `n` and evaluates the formula with whole numbers.

### `synthesize`

**In plain words:** Builds a circuit of gates for a Clifford operation that you have as a tableau. Use it to turn a table into steps that a machine can run.
- **Call:** `def synthesize(t: Tableau, gates: int) -> _Circuit`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `t` | `Tableau` | none | The Clifford tableau. | Made by this package. |
| `gates` | `int` | gates | The capacity for the circuit. | At least `synthesis_bound(t.n)` |

- **Result:** `tuple[tuple[int, int, int], ...]`, unit: gates. A circuit. Applied in order to the identity, it gives `t`.
- **Errors:**

  - `BufferTooSmallError` (also a `ValueError`): `gates` is smaller than `synthesis_bound(t.n)`. Give a larger `gates`.
- **Example:**

```python
import pyrmathpauli as rp

t = rp.parse_tableau("+ZI,+IZ,+XI,+IX", rp.tableau_bits_len(2), rp.tableau_signs_len(2))
t = rp.apply_cx(rp.apply_h(t, 0), 0, 1)
print(rp.synthesize(t, rp.synthesis_bound(2)))
```

Output:

```text
((0, 1, 0), (6, 0, 1))
```

- **Method:** It clears the rows one qubit at a time with Hadamard, S, CX and swap gates, and it records each gate.

### `random_clifford`

**In plain words:** Makes a random Clifford operation, where each possible operation is equally likely. Use it to test a program with random circuits.
- **Call:** `def random_clifford(out: int, rng: Callable[[], int]) -> Tableau`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `out` | `int` | qubits | The number of qubits of the tableau that the call returns. | 1 to 16384 |
| `rng` | `Callable[[], int]` | none | A function that gives a random 64-bit word each time. | Returns an `int` from 0 to 2**64 - 1. |

- **Result:** `Tableau`, unit: none. A random tableau.
- **Errors:**

  - `InvalidInputError` (also a `ValueError`): A row is still not allowed after 1000 draws. Use a good random source.
- **Example:**

```python
import pyrmathpauli as rp

import random

random.seed(1)
t = rp.random_clifford(2, lambda: random.getrandbits(64))
print(rp.is_symplectic(2, t.bits))
```

Output:

```text
True
```

- **Method:** It draws each row at random until it has the correct commutation with the rows before it.

An exception from `rng` reaches your code unchanged.

### `random_pauli`

**In plain words:** Makes a random Pauli string with a real sign. Each string, including the identity, is equally likely.
- **Call:** `def random_pauli(out: int, rng: Callable[[], int]) -> PauliString`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `out` | `int` | qubits | The number of qubits of the string that the call returns. | 1 to 16384 |
| `rng` | `Callable[[], int]` | none | A function that gives a random 64-bit word each time. | Returns an `int` from 0 to 2**64 - 1. |

- **Result:** `PauliString`, unit: none. A random Pauli string.
- **Errors:** none.
- **Example:**

```python
import pyrmathpauli as rp

import random

random.seed(1)
p = rp.random_pauli(3, lambda: random.getrandbits(64))
print(rp.write_pauli(p, 8))
```

Output:

```text
+YZY
```

- **Method:** It draws random words with `rng`, row by row, with the same rule as `random_clifford` or with no rule for a Pauli string.

### `random_pauli_nonidentity`

**In plain words:** Makes a random Pauli string with a real sign and at least one letter other than I.
- **Call:** `def random_pauli_nonidentity(out: int, rng: Callable[[], int]) -> PauliString`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `out` | `int` | qubits | The number of qubits of the string that the call returns. | 1 to 16384 |
| `rng` | `Callable[[], int]` | none | A function that gives a random 64-bit word each time. | Returns an `int` from 0 to 2**64 - 1. |

- **Result:** `PauliString`, unit: none. A random Pauli string that is not all `I`.
- **Errors:**

  - `InvalidInputError` (also a `ValueError`): The string is still all `I` after 1000 draws. Use a good random source.
- **Example:**

```python
import pyrmathpauli as rp

import random

random.seed(1)
p = rp.random_pauli_nonidentity(3, lambda: random.getrandbits(64))
print(rp.write_pauli(p, 8))
```

Output:

```text
+YZY
```

- **Method:** It draws random words with `rng`, row by row, with the same rule as `random_clifford` or with no rule for a Pauli string.

### `zero_state`

**In plain words:** Makes the state of `n` qubits that are all `|0>`.
- **Call:** `def zero_state(n: int) -> Tableau`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | `int` | qubits | The number of qubits. | 1 to 16384 |

- **Result:** `Tableau`. The state of `n` qubits that are all `|0>`.
- **Errors:**

  - `InvalidInputError` (also a `ValueError`): `n` is 0 or more than 16384. Use `n` from 1 to 16384.
- **Example:**

```python
import pyrmathpauli as rp

state = rp.zero_state(2)
state = rp.state_apply_circuit(state, [(rp.Gate.H, 0, 0), (rp.Gate.CX, 0, 1)])
zz = rp.parse_pauli("+ZZ", 2, 1)
xx = rp.parse_pauli("+XX", 2, 1)
print(rp.expectation(state, zz), rp.expectation(state, xx))
state, m = rp.measure_pauli(state, xx)
print(m.outcome, m.random)
state, m = rp.measure_z(state, 0, True)
print(m.outcome, m.random)
state, m = rp.reset_z(state, 0)
print(m.outcome, m.random)
print(rp.states_equal(state, rp.zero_state(2)))
```

Output:

```text
1 1
False False
True True
True False
False
```

- **Method:** It makes the storage for `n` qubits and sets each qubit to `|0>`.

### `measure_z`

**In plain words:** Measures one qubit in the Z basis. If the result is not certain, it is the bit that you give, and the state collapses to match.
- **Call:** `def measure_z(state: Tableau, qubit: int, random_bit: bool = False) -> tuple[Tableau, Measurement]`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `state` | `Tableau` | none | The state. | A state from `zero_state` or a gate call |
| `qubit` | `int` | qubit number | The qubit to measure. | 0 to `n - 1` |
| `random_bit` | `bool` | none | The outcome to use when the result is not certain. | `True` or `False`; default `False` |

- **Result:** A tuple of the new `Tableau` and a `Measurement`, a named tuple `(outcome, random)`: `outcome` is `True` for the eigenvalue -1; `random` is `True` when the outcome was not certain.
- **Errors:**

  - `InvalidInputError` (also a `ValueError`): `qubit` is not less than `n`. Use a qubit from 0 to `n - 1`.
- **Example:** see the example of `zero_state`.

- **Method:** It tests if the Z value of the qubit is fixed. If it is not, it uses `random_bit` and changes the state to match.

### `measure_pauli`

**In plain words:** Measures any Hermitian Pauli string (phase +1 or -1).
- **Call:** `def measure_pauli(state: Tableau, pauli: PauliString, random_bit: bool = False) -> tuple[Tableau, Measurement]`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `state` | `Tableau` | none | The state. | A state from `zero_state` or a gate call |
| `pauli` | `PauliString` | none | The Pauli string to measure. | Same `n` as the state; phase 0 or 2 |
| `random_bit` | `bool` | none | The outcome to use when the result is not certain. | `True` or `False`; default `False` |

- **Result:** A tuple of the new `Tableau` and a `Measurement`, a named tuple `(outcome, random)`: `outcome` is `True` for the eigenvalue -1; `random` is `True` when the outcome was not certain.
- **Errors:**

  - `SizeMismatchError` (also a `ValueError`): the Pauli string has another number of qubits than the state.
  - `InvalidInputError` (also a `ValueError`): the phase is 1 or 3. Use phase 0 or 2.
- **Example:** see the example of `zero_state`.

- **Method:** It uses the same rule as `measure_z` for a Pauli string.

### `expectation`

**In plain words:** Gives the mean value of a Hermitian Pauli string on the state: -1, 0 or 1. The state does not change.
- **Call:** `def expectation(state: Tableau, pauli: PauliString) -> int`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `state` | `Tableau` | none | The state. | A state from `zero_state` or a gate call |
| `pauli` | `PauliString` | none | The Pauli string to measure. | Same `n` as the state; phase 0 or 2 |

- **Result:** `int`: 1, -1 or 0. It is 0 when the outcome is random. The state does not change.
- **Errors:**

  - `SizeMismatchError` (also a `ValueError`): the Pauli string has another number of qubits than the state.
  - `InvalidInputError` (also a `ValueError`): the phase is 1 or 3. Use phase 0 or 2.
- **Example:** see the example of `zero_state`.

- **Method:** It tests if the string commutes with each stabilizer row, and reads the sign.

### `reset_z`

**In plain words:** Sets a qubit to `|0>`: it measures Z and flips the qubit if the result was -1.
- **Call:** `def reset_z(state: Tableau, qubit: int, random_bit: bool = False) -> tuple[Tableau, Measurement]`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `state` | `Tableau` | none | The state. | A state from `zero_state` or a gate call |
| `qubit` | `int` | qubit number | The qubit to measure. | 0 to `n - 1` |
| `random_bit` | `bool` | none | The outcome to use when the result is not certain. | `True` or `False`; default `False` |

- **Result:** A tuple of the new `Tableau` and a `Measurement`, a named tuple `(outcome, random)`: `outcome` is `True` for the eigenvalue -1; `random` is `True` when the outcome was not certain. The measurement is the one that was made before the reset.
- **Errors:**

  - `InvalidInputError` (also a `ValueError`): `qubit` is not less than `n`. Use a qubit from 0 to `n - 1`.
- **Example:** see the example of `zero_state`.

- **Method:** It measures Z, then adds a bit flip `X` when the outcome was -1.

### `states_equal`

**In plain words:** Tells if two states of the same size are the same state.
- **Call:** `def states_equal(a: Tableau, b: Tableau) -> bool`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | `Tableau` | none | The first state. | A state |
| `b` | `Tableau` | none | The second state. | A state with the same `n` as `a` |

- **Result:** `bool`: `True` when both states are the same state.
- **Errors:**

  - `SizeMismatchError` (also a `ValueError`): the two states have different numbers of qubits.
- **Example:** see the example of `zero_state`.

- **Method:** It writes the stabilizer rows of each state in the canonical form and compares them.

## Errors

Each error that the library gives is a subclass of `PauliError`.
`PauliError` is a subclass of `Exception`.
Each class below also has a built-in base class:

- `InvalidInputError`, `SizeMismatchError`, `ParseError`, `BufferTooSmallError` and `NullPointerError` are also `ValueError`.
- `NotSymplecticError` is also `ArithmeticError`.
- `PanicError` and `UnknownError` have no other base class.

`LibraryNotFoundError` is an `OSError`. It tells you that the package cannot find its native library.

A `PauliError` has these attributes:

- `status`, `kind`, `kind_name`, `name`, `reason`: the error code, its kind number, the kind name, the name of the function and the cause.
- `position`: the place of the fault in a text, or `None`.
- `expected`, `found`, `index`, `expected_value`, `found_value`: more facts about the fault. Each can be `None`.

An exception from your own `rng` function reaches your code unchanged.

```python
import pyrmathpauli as rp

a = rp.parse_pauli("+X", 1, 1)
b = rp.parse_pauli("+XX", 1, 1)
try:
    rp.product(a, b, 1)
except rp.PauliError as error:
    print(type(error).__name__, isinstance(error, ValueError))
    print(error.kind_name, error.name)
    print(error.reason)
```

Output:

```text
SizeMismatchError True
size_mismatch b

```

See the [Python document](https://github.com/ricemath/ricemath-pauli/blob/main/docs/python.md) for the technical details.

## Number types

- A number is a Python `int`. A word is an unsigned 64-bit `int`.
- A `PauliString` has `n`, `x`, `z` and `phase`. See [`weight`](#weight).
- A `Tableau` has `n`, `bits` and `signs`. See [`parse_tableau`](#parse_tableau).
- `Letter` and `Gate` are `IntEnum` classes. See [`weight`](#weight) and [`apply_gate`](#apply_gate).
- Pauli strings and tableaux have from 1 to 16384 qubits.
- The library has no floating point number in its results.

## Accuracy

The results are exact: they use bits and integers, with no floating point and no tolerance.
Each result has the same words as the Rust result.
Tests compare each function with stored reference rows. The reference rows come from independent matrix, symbolic and bit-level calculations. The tests compare by exact equality, so the largest error is 0.
For example, `product` has 666 rows and 3 error rows, and `is_symplectic` has 12256 rows.
The [validation report](https://github.com/ricemath/ricemath-pauli/blob/main/docs/validation-report.json) gives the counts for each function.

## Release notes

### Python 0.1.1 (2026-12-11)

- First release of the PyPI package `pyrmathpauli`.
- It has all functions of this page, type hints and an example.

The [full change log](https://github.com/ricemath/ricemath-pauli/blob/main/CHANGELOG.md) lists the releases of all languages.

## Help

Open a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-pauli/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-pauli/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-pauli/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
