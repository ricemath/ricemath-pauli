# Stim public API: PauliString and Tableau members (listing)

Source: Stim Python API reference, `doc/python_api_reference_vDev.md`,
https://github.com/quantumlib/Stim/blob/ffe0d043598ed5df0851a3e6b4920359a23fafbd/doc/python_api_reference_vDev.md
(commit `ffe0d043598ed5df0851a3e6b4920359a23fafbd`, file sha256 `923ce481cb90227171abd870a3fb4295b2cf06840b968405fab7d25bf2405546`).
Licence of the repository: Apache-2.0 (`LICENSE` sha256 `58d1e17ffe5109a7ae296caafcadfdbe6a7d176f0bc4ab01e12a689b0499d8bd`).
Read on 2026-12-08 by a session, by owner decision 2026-12-07 (row PAULI-SVERIF-FIX-R3-3-UPSTREAM-CLASSIFICATION).
This file is documentation facts only: member names, kinds and parameter signatures, extracted from the
reference. It holds no Stim code and no text of the reference. The locator of each member is its anchor
`#<name>` in the reference file at that commit.

Factory runs read this file. They do not fetch the reference.

| Member | Kind | Signatures (parameters -> result) | Locator |
|---|---|---|---|
| `stim.PauliString` | class | - | `#stim.PauliString` |
| `stim.PauliString.__add__` | method | `(rhs: stim.PauliString) -> stim.PauliString` | `#stim.PauliString.__add__` |
| `stim.PauliString.__eq__` | method | `(arg0: stim.PauliString) -> bool` | `#stim.PauliString.__eq__` |
| `stim.PauliString.__getitem__` | method | `(index_or_slice: int) -> int`<br>`(index_or_slice: slice) -> stim.PauliString`<br>`(index_or_slice: object) -> object` | `#stim.PauliString.__getitem__` |
| `stim.PauliString.__iadd__` | method | `(rhs: stim.PauliString) -> stim.PauliString` | `#stim.PauliString.__iadd__` |
| `stim.PauliString.__imul__` | method | `(rhs: object) -> stim.PauliString` | `#stim.PauliString.__imul__` |
| `stim.PauliString.__init__` | method | `(arg: Union[None, int, str, stim.PauliString, Iterable[Union[int, Literal["_", "I", "X", "Y", "Z"]]]] = None, /) -> None` | `#stim.PauliString.__init__` |
| `stim.PauliString.__itruediv__` | method | `(rhs: complex) -> stim.PauliString` | `#stim.PauliString.__itruediv__` |
| `stim.PauliString.__len__` | method | `() -> int` | `#stim.PauliString.__len__` |
| `stim.PauliString.__mul__` | method | `(rhs: object) -> stim.PauliString` | `#stim.PauliString.__mul__` |
| `stim.PauliString.__ne__` | method | `(arg0: stim.PauliString) -> bool` | `#stim.PauliString.__ne__` |
| `stim.PauliString.__neg__` | method | `() -> stim.PauliString` | `#stim.PauliString.__neg__` |
| `stim.PauliString.__pos__` | method | `() -> stim.PauliString` | `#stim.PauliString.__pos__` |
| `stim.PauliString.__repr__` | method | `() -> str` | `#stim.PauliString.__repr__` |
| `stim.PauliString.__rmul__` | method | `(lhs: object) -> stim.PauliString` | `#stim.PauliString.__rmul__` |
| `stim.PauliString.__setitem__` | method | `(index: int, new_pauli: object) -> None` | `#stim.PauliString.__setitem__` |
| `stim.PauliString.__str__` | method | `() -> str` | `#stim.PauliString.__str__` |
| `stim.PauliString.__truediv__` | method | `(rhs: complex) -> stim.PauliString` | `#stim.PauliString.__truediv__` |
| `stim.PauliString.after` | method | `(operation: Union[stim.Circuit, stim.CircuitInstruction]) -> stim.PauliString`<br>`(operation: stim.Tableau, targets: Iterable[int]) -> stim.PauliString`<br>`(operation: Union[stim.Circuit, stim.Tableau, stim.CircuitInstruction], targets: Optional[Iterable[int]] = None) -> stim.PauliString` | `#stim.PauliString.after` |
| `stim.PauliString.before` | method | `(operation: Union[stim.Circuit, stim.CircuitInstruction]) -> stim.PauliString`<br>`(operation: stim.Tableau, targets: Iterable[int]) -> stim.PauliString`<br>`(operation: Union[stim.Circuit, stim.Tableau, stim.CircuitInstruction], targets: Optional[Iterable[int]] = None) -> stim.PauliString` | `#stim.PauliString.before` |
| `stim.PauliString.commutes` | method | `(other: stim.PauliString) -> bool` | `#stim.PauliString.commutes` |
| `stim.PauliString.copy` | method | `() -> stim.PauliString` | `#stim.PauliString.copy` |
| `stim.PauliString.from_numpy` | staticmethod | `(*, xs: np.ndarray, zs: np.ndarray, sign: Union[int, float, complex] = +1, num_qubits: Optional[int] = None) -> stim.PauliString` | `#stim.PauliString.from_numpy` |
| `stim.PauliString.from_unitary_matrix` | staticmethod | `(matrix: Iterable[Iterable[Union[int, float, complex]]], *, endian: Literal["little", "big"] = 'little', unsigned: bool = False) -> stim.PauliString` | `#stim.PauliString.from_unitary_matrix` |
| `stim.PauliString.iter_all` | staticmethod | `(num_qubits: int, *, min_weight: int = 0, max_weight: object = None, allowed_paulis: str = 'XYZ') -> stim.PauliStringIterator` | `#stim.PauliString.iter_all` |
| `stim.PauliString.pauli_indices` | method | `(included_paulis: str = "XYZ") -> List[int]` | `#stim.PauliString.pauli_indices` |
| `stim.PauliString.random` | staticmethod | `(num_qubits: int, *, allow_imaginary: bool = False) -> stim.PauliString` | `#stim.PauliString.random` |
| `stim.PauliString.sign` | property | `() -> complex`<br>`(value: complex)` | `#stim.PauliString.sign` |
| `stim.PauliString.to_numpy` | method | `(*, bit_packed: bool = False) -> Tuple[np.ndarray, np.ndarray]` | `#stim.PauliString.to_numpy` |
| `stim.PauliString.to_tableau` | method | `() -> stim.Tableau` | `#stim.PauliString.to_tableau` |
| `stim.PauliString.to_unitary_matrix` | method | `(*, endian: Literal["little", "big"]) -> np.ndarray[np.complex64]` | `#stim.PauliString.to_unitary_matrix` |
| `stim.PauliString.weight` | property | `() -> int` | `#stim.PauliString.weight` |
| `stim.PauliStringIterator` | class | - | `#stim.PauliStringIterator` |
| `stim.PauliStringIterator.__iter__` | method | `() -> stim.PauliStringIterator` | `#stim.PauliStringIterator.__iter__` |
| `stim.PauliStringIterator.__next__` | method | `() -> stim.PauliString` | `#stim.PauliStringIterator.__next__` |
| `stim.Tableau` | class | - | `#stim.Tableau` |
| `stim.Tableau.__add__` | method | `(rhs: stim.Tableau) -> stim.Tableau` | `#stim.Tableau.__add__` |
| `stim.Tableau.__call__` | method | `(pauli_string: stim.PauliString) -> stim.PauliString` | `#stim.Tableau.__call__` |
| `stim.Tableau.__eq__` | method | `(arg0: stim.Tableau) -> bool` | `#stim.Tableau.__eq__` |
| `stim.Tableau.__iadd__` | method | `(rhs: stim.Tableau) -> stim.Tableau` | `#stim.Tableau.__iadd__` |
| `stim.Tableau.__init__` | method | `(num_qubits: int) -> None` | `#stim.Tableau.__init__` |
| `stim.Tableau.__len__` | method | `() -> int` | `#stim.Tableau.__len__` |
| `stim.Tableau.__mul__` | method | `(rhs: stim.Tableau) -> stim.Tableau` | `#stim.Tableau.__mul__` |
| `stim.Tableau.__ne__` | method | `(arg0: stim.Tableau) -> bool` | `#stim.Tableau.__ne__` |
| `stim.Tableau.__pow__` | method | `(exponent: int) -> stim.Tableau` | `#stim.Tableau.__pow__` |
| `stim.Tableau.__repr__` | method | `() -> str` | `#stim.Tableau.__repr__` |
| `stim.Tableau.__str__` | method | `() -> str` | `#stim.Tableau.__str__` |
| `stim.Tableau.append` | method | `(gate: stim.Tableau, targets: Sequence[int]) -> None` | `#stim.Tableau.append` |
| `stim.Tableau.copy` | method | `() -> stim.Tableau` | `#stim.Tableau.copy` |
| `stim.Tableau.from_circuit` | staticmethod | `(circuit: stim.Circuit, *, ignore_noise: bool = False, ignore_measurement: bool = False, ignore_reset: bool = False) -> stim.Tableau` | `#stim.Tableau.from_circuit` |
| `stim.Tableau.from_conjugated_generators` | staticmethod | `(*, xs: List[stim.PauliString], zs: List[stim.PauliString]) -> stim.Tableau` | `#stim.Tableau.from_conjugated_generators` |
| `stim.Tableau.from_named_gate` | staticmethod | `(name: str) -> stim.Tableau` | `#stim.Tableau.from_named_gate` |
| `stim.Tableau.from_numpy` | method | `(*, x2x: np.ndarray, x2z: np.ndarray, z2x: np.ndarray, z2z: np.ndarray, x_signs: Optional[np.ndarray] = None, z_signs: Optional[np.ndarray] = None) -> stim.Tableau` | `#stim.Tableau.from_numpy` |
| `stim.Tableau.from_stabilizers` | staticmethod | `(stabilizers: Iterable[stim.PauliString], *, allow_redundant: bool = False, allow_underconstrained: bool = False) -> stim.Tableau` | `#stim.Tableau.from_stabilizers` |
| `stim.Tableau.from_state_vector` | staticmethod | `(state_vector: Iterable[float], *, endian: Literal["little", "big"]) -> stim.Tableau` | `#stim.Tableau.from_state_vector` |
| `stim.Tableau.from_unitary_matrix` | staticmethod | `(matrix: Iterable[Iterable[float]], *, endian: Literal["little", "big"] = 'little') -> stim.Tableau` | `#stim.Tableau.from_unitary_matrix` |
| `stim.Tableau.inverse` | method | `(*, unsigned: bool = False) -> stim.Tableau` | `#stim.Tableau.inverse` |
| `stim.Tableau.inverse_x_output` | method | `(input_index: int, *, unsigned: bool = False) -> stim.PauliString` | `#stim.Tableau.inverse_x_output` |
| `stim.Tableau.inverse_x_output_pauli` | method | `(input_index: int, output_index: int) -> int` | `#stim.Tableau.inverse_x_output_pauli` |
| `stim.Tableau.inverse_y_output` | method | `(input_index: int, *, unsigned: bool = False) -> stim.PauliString` | `#stim.Tableau.inverse_y_output` |
| `stim.Tableau.inverse_y_output_pauli` | method | `(input_index: int, output_index: int) -> int` | `#stim.Tableau.inverse_y_output_pauli` |
| `stim.Tableau.inverse_z_output` | method | `(input_index: int, *, unsigned: bool = False) -> stim.PauliString` | `#stim.Tableau.inverse_z_output` |
| `stim.Tableau.inverse_z_output_pauli` | method | `(input_index: int, output_index: int) -> int` | `#stim.Tableau.inverse_z_output_pauli` |
| `stim.Tableau.iter_all` | staticmethod | `(num_qubits: int, *, unsigned: bool = False) -> stim.TableauIterator` | `#stim.Tableau.iter_all` |
| `stim.Tableau.prepend` | method | `(gate: stim.Tableau, targets: Sequence[int]) -> None` | `#stim.Tableau.prepend` |
| `stim.Tableau.random` | staticmethod | `(num_qubits: int) -> stim.Tableau` | `#stim.Tableau.random` |
| `stim.Tableau.then` | method | `(second: stim.Tableau) -> stim.Tableau` | `#stim.Tableau.then` |
| `stim.Tableau.to_circuit` | method | `(method: Literal["elimination", "graph_state"] = 'elimination') -> stim.Circuit` | `#stim.Tableau.to_circuit` |
| `stim.Tableau.to_numpy` | method | `(*, bit_packed: bool = False) -> Tuple[np.ndarray, np.ndarray, np.ndarray, np.ndarray, np.ndarray, np.ndarray]` | `#stim.Tableau.to_numpy` |
| `stim.Tableau.to_pauli_string` | method | `() -> stim.PauliString` | `#stim.Tableau.to_pauli_string` |
| `stim.Tableau.to_stabilizers` | method | `(*, canonicalize: bool = False) -> List[stim.PauliString]` | `#stim.Tableau.to_stabilizers` |
| `stim.Tableau.to_state_vector` | method | `(*, endian: Literal["little", "big"] = 'little') -> np.ndarray[np.complex64]` | `#stim.Tableau.to_state_vector` |
| `stim.Tableau.to_unitary_matrix` | method | `(*, endian: Literal["little", "big"]) -> np.ndarray[np.complex64]` | `#stim.Tableau.to_unitary_matrix` |
| `stim.Tableau.x_output` | method | `(target: int) -> stim.PauliString` | `#stim.Tableau.x_output` |
| `stim.Tableau.x_output_pauli` | method | `(input_index: int, output_index: int) -> int` | `#stim.Tableau.x_output_pauli` |
| `stim.Tableau.x_sign` | method | `(target: int) -> int` | `#stim.Tableau.x_sign` |
| `stim.Tableau.y_output` | method | `(target: int) -> stim.PauliString` | `#stim.Tableau.y_output` |
| `stim.Tableau.y_output_pauli` | method | `(input_index: int, output_index: int) -> int` | `#stim.Tableau.y_output_pauli` |
| `stim.Tableau.y_sign` | method | `(target: int) -> int` | `#stim.Tableau.y_sign` |
| `stim.Tableau.z_output` | method | `(target: int) -> stim.PauliString` | `#stim.Tableau.z_output` |
| `stim.Tableau.z_output_pauli` | method | `(input_index: int, output_index: int) -> int` | `#stim.Tableau.z_output_pauli` |
| `stim.Tableau.z_sign` | method | `(target: int) -> int` | `#stim.Tableau.z_sign` |
| `stim.TableauIterator` | class | - | `#stim.TableauIterator` |
| `stim.TableauIterator.__iter__` | method | `() -> stim.TableauIterator` | `#stim.TableauIterator.__iter__` |
| `stim.TableauIterator.__next__` | method | `() -> stim.Tableau` | `#stim.TableauIterator.__next__` |

85 entries: stim.PauliString 32, stim.Tableau 47, stim.PauliStringIterator 3, stim.TableauIterator 3 (classes counted in their own rows).
