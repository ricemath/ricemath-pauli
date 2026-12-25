# Methods of the functions of src/gate.rs

Each section says what the function calculates, the equation, the steps the code does, the range and the errors, and the derivation or the source. The code decides; a difference is a fault of this page.

## Gate::check

**What it calculates.** Whether a gate is valid for n qubits.

**Equation.** valid iff every index q < n and, for Cx, Cz and Swap, a != b.

**Steps in the code.** Match on the variant; check each index with check_qubit (name "gate"); for a two-qubit gate compare the two indices.

**Range and errors.** Error::InvalidInput (name gate) for an index >= n or two equal indices. No gate is valid for n = 0.

**Derivation or source.** Definition of the gate type.

## Gate::inverse

**What it calculates.** The inverse gate.

**Equation.** S^-1 = S^dagger, (S^dagger)^-1 = S; H, X, Y, Z, CX, CZ, SWAP square to the identity.

**Steps in the code.** Swap S and SDag; return every other gate as it is. Indices are not checked.

**Range and errors.** No error.

**Derivation or source.** Each of H, X, Y, Z, CX, CZ and SWAP is a Hermitian unitary, so its square is the identity; S S^dagger = I by definition of S^dagger.
