# Methods of the functions of src/state.rs

Each section says what the function calculates, the equation, the steps the code does, the range and the errors, and the derivation or the source. The code decides; a difference is a fault of this page.

## State accessors

**What it calculates.** Plain accessors of a state: the number of qubits, the tableau, and the constructor from a tableau.

**Equation.** None.

**Steps in the code.** Return a field or wrap the tableau.

**Range and errors.** No error.

**Derivation or source.** Definition. A state is a tableau read as C|0...0>.

## zero_state

**What it calculates.** The state |0...0> as the identity tableau.

**Equation.** destabilizers X_j, stabilizers Z_j, all signs +.

**Steps in the code.** Tableau::identity on the given storage.

**Range and errors.** As Tableau::identity (InvalidQubitCount, SizeMismatch).

**Derivation or source.** Definition.

## state_work_len

**What it calculates.** The work words that measurement needs.

**Equation.** 4 words(n).

**Steps in the code.** Check 1 <= n <= MAX_QUBITS; return 4 * words(n).

**Range and errors.** InvalidQubitCount.

**Derivation or source.** Definition.

## canonical_rows_len

**What it calculates.** The words of the canonical form rows.

**Equation.** 2 n words(n).

**Steps in the code.** Check n; return 2 * n * words(n).

**Range and errors.** InvalidQubitCount.

**Derivation or source.** Definition.

## measure_z

**What it calculates.** Measures qubit q in the Z basis.

**Equation.** See the module doc of src/state.rs.

**Steps in the code.** See the module doc of src/state.rs (the rules for an anticommuting and for a commuting stabilizer).

**Range and errors.** Errors as the rustdoc says.

**Derivation or source.** The rules come from the equations of the task text that asked for the function; the paper was not read, and the locator is missing, so the function stays in the gap list.

## measure_pauli

**What it calculates.** Measures a Hermitian Pauli string.

**Equation.** See the module doc of src/state.rs.

**Steps in the code.** See the module doc of src/state.rs (the rules for an anticommuting and for a commuting stabilizer).

**Range and errors.** Errors as the rustdoc says.

**Derivation or source.** The rules come from the equations of the task text that asked for the function; the paper was not read, and the locator is missing, so the function stays in the gap list.

## expectation

**What it calculates.** The expectation value of a Pauli string, -1, 0 or +1.

**Equation.** See the module doc of src/state.rs.

**Steps in the code.** See the module doc of src/state.rs (the rules for an anticommuting and for a commuting stabilizer).

**Range and errors.** Errors as the rustdoc says.

**Derivation or source.** The rules come from the equations of the task text that asked for the function; the paper was not read, and the locator is missing, so the function stays in the gap list.

## reset_z

**What it calculates.** Measures qubit q and flips it to |0>.

**Equation.** See the module doc of src/state.rs.

**Steps in the code.** See the module doc of src/state.rs (the rules for an anticommuting and for a commuting stabilizer).

**Range and errors.** Errors as the rustdoc says.

**Derivation or source.** The rules come from the equations of the task text that asked for the function; the paper was not read, and the locator is missing, so the function stays in the gap list.

## stabilizer_canonical_form

**What it calculates.** The canonical stabilizer rows of a state.

**Equation.** See the module doc of src/state.rs.

**Steps in the code.** See the module doc of src/state.rs (the rules for an anticommuting and for a commuting stabilizer).

**Range and errors.** Errors as the rustdoc says.

**Derivation or source.** The rules come from the equations of the task text that asked for the function; the paper was not read, and the locator is missing, so the function stays in the gap list.

## states_equal

**What it calculates.** Whether two states are the same state.

**Equation.** See the module doc of src/state.rs.

**Steps in the code.** See the module doc of src/state.rs (the rules for an anticommuting and for a commuting stabilizer).

**Range and errors.** Errors as the rustdoc says.

**Derivation or source.** The rules come from the equations of the task text that asked for the function; the paper was not read, and the locator is missing, so the function stays in the gap list.
