# Methods of the functions of src/circuit.rs

Each section says what the function calculates, the equation, the steps the code does, the range and the errors, and the derivation or the source. The code decides; a difference is a fault of this page.

## circuit::apply_gate

**What it calculates.** Applies one gate to a tableau.

**Equation.** tableau of G C from the tableau of C.

**Steps in the code.** A match on the nine Gate variants calls apply_h, apply_s, apply_s_dag, apply_x, apply_y, apply_z, apply_cx, apply_cz or apply_swap.

**Range and errors.** Errors are those of the called function (InvalidInput for a bad index).

**Derivation or source.** Dispatch only; the methods are in docs/methods/single.md and the two-qubit module (next part).

## circuit::apply_circuit

**What it calculates.** Applies a gate list in time order.

**Equation.** tableau of g_last ... g_1 C.

**Steps in the code.** Check every gate with Gate::check(n) first; then apply the gates in order with apply_gate.

**Range and errors.** The error of the first bad gate; the tableau does not change then. An empty list changes nothing.

**Derivation or source.** Definition: a circuit is the product of its gates in time order.

## invert_circuit

**What it calculates.** The inverse circuit.

**Equation.** (g_k ... g_1)^-1 = g_1^-1 ... g_k^-1.

**Steps in the code.** Check each gate with Gate::check(n); check that out has the length of gates (check_size); write the inverse of each gate in reverse order.

**Range and errors.** InvalidInput for a bad gate; SizeMismatch for a wrong out length.

**Derivation or source.** Derivation. Start: for unitaries A and B, (A B)^-1 = B^-1 A^-1, and Gate::inverse gives the inverse of one gate. By induction on k the inverse of the product g_k ... g_1 is g_1^-1 ... g_k^-1, which as a time order list is the gates inverted and reversed.

## cancel_inverse_pairs

**What it calculates.** Removes pairs of gates that cancel, in place; returns the new length.

**Equation.** g g^-1 = I; two gates that share no qubit commute.

**Steps in the code.** Check every gate. Keep a list of kept gates (the front of the slice). For each input gate find the last kept gate that shares a qubit with it. If that gate is the inverse (or, for Cz and Swap, the same gate with the qubits swapped), remove it and drop the input gate; otherwise keep the input gate. Kept gates shift left with copy_within.

**Range and errors.** InvalidInput for a bad gate; the slice is not changed then. The tail after the returned length is not meaningful.

**Derivation or source.** Derivation. Start: g g^-1 = I, CZ and SWAP are symmetric in their two qubits, and gates on disjoint qubits commute. The last kept gate sharing a qubit with the new gate has only gates on other qubits between it and the new gate (the gates between do not share a qubit with the new gate), so it can move next to the new gate without a change of the product; then the pair is the identity and is removed. Each step keeps the product, so the product of the result equals the product of the input.

## propagate_pauli

**What it calculates.** Conjugates a Pauli string through a gate list (Heisenberg picture).

**Equation.** P -> g_k ... g_1 P g_1^dagger ... g_k^dagger.

**Steps in the code.** Check every gate against p.n(); then, in time order, update the letters of the gate's qubits and the phase with the table of single-gate rules (X,Z bit update and sign flip).

**Range and errors.** InvalidInput for a bad gate; p does not change then.

**Derivation or source.** Derivation. Start: the conjugation rules of each gate on the letters, given in the rustdoc of Gate (H: X->Z, Z->X, Y->-Y; S: X->Y, Y->-X; and so on; CX: X_c -> X_c X_t, Z_t -> Z_c Z_t), and that conjugation is a homomorphism: G (P Q) G^dagger = (G P G^dagger)(G Q G^dagger). A Pauli string is a product of letters, so one conjugation changes only the letters on the qubits of G; the code writes the result of the table as bit updates and a sign flip (the flip term in the code is the sign of the table entry).

## propagate_pauli_back

**What it calculates.** Conjugates a Pauli string backward through a gate list.

**Equation.** P -> g_1^dagger ... g_k^dagger P g_k ... g_1.

**Steps in the code.** Check every gate; apply the inverse of each gate in reverse order with the same update as propagate_pauli.

**Range and errors.** As propagate_pauli.

**Derivation or source.** Derivation. Start: propagate_pauli, and (g_k ... g_1)^-1 = g_1^-1 ... g_k^-1 (see invert_circuit). Conjugating backward is conjugating forward by the inverse circuit.
