# Methods of the functions of src/text.rs

Each section says what the function calculates, the equation, the steps the code does, the range and the errors, and the derivation or the source. The code decides; a difference is a fault of this page.

## parse_pauli

**What it calculates.** Reads a Pauli string such as -iXYZ: an optional phase and n letters I, X, Y, Z; letter q of the text is qubit q.

**Equation.** Phase prefix +i, -i, +, -, i or none; letter bits I = (0,0), X = (1,0), Y = (1,1), Z = (0,1).

**Steps in the code.** Read the phase prefix (two-character forms first). Check every letter (Parse with position), count n, reject n = 0 (Parse), check_qubits(n), check the buffers have words(n) words (BufferTooSmall), clear them, set the bits of each letter at qubit q = index, then Pauli::new.

**Range and errors.** Parse { position, reason }; InvalidInput for n out of range; BufferTooSmall.

**Derivation or source.** Definition. A fixed text form.

## write_pauli

**What it calculates.** Writes a Pauli as the phase prefix (+, +i, -, -i) and one letter for each qubit, qubit 0 first. Display uses it.

**Equation.** None.

**Steps in the code.** Write the prefix from the phase exponent 0..3, then the letter of each qubit 0..n from Pauli::letter.

**Range and errors.** fmt::Error when the writer fails.

**Derivation or source.** Definition.

## parse_pauli_sparse

**What it calculates.** Reads the sparse form such as -iX0*Z3 (ascending indices joined by *, or I for the identity), for a given n.

**Equation.** Each factor is a letter X, Y, Z and a qubit index without a leading zero.

**Steps in the code.** check_qubits(n). Phase: optional + or -, then optional i. Pass 1 (sparse_factors with no action) checks the text; check the buffers have words(n) words; clear; pass 2 sets the bits. I alone is the identity. Indices must be below n and strictly increasing.

**Range and errors.** Parse { position, reason } for a bad factor, index, leading zero, a repeated or descending index; InvalidInput for n; BufferTooSmall.

**Derivation or source.** Definition. A fixed text form.

## write_pauli_sparse

**What it calculates.** Writes a Pauli in the sparse form of parse_pauli_sparse.

**Equation.** None.

**Steps in the code.** Write the phase prefix (+, +i, -, -i), then for each support qubit q in ascending order the letter and q, joined by *; write I when the support is empty.

**Range and errors.** fmt::Error when the writer fails.

**Derivation or source.** Definition.

## parse_pauli_reversed

**What it calculates.** Reads a Pauli string with the highest qubit first: the last letter of the text is qubit 0. The phase prefixes are those of parse_pauli.

**Equation.** As parse_pauli with the letters in reverse order.

**Steps in the code.** As parse_pauli for the prefix and the letter check (Parse with position, empty string rejected), check_qubits(len), check the buffers, then set the bits walking the letters from the end, so index q of the walk is qubit q.

**Range and errors.** Parse { position, reason }; InvalidInput for n; BufferTooSmall.

**Derivation or source.** Definition. A fixed text form.

## write_pauli_reversed

**What it calculates.** Writes a Pauli with the highest qubit first, the reverse of write_pauli. The phase prefix is +, i, - or -i.

**Equation.** None.

**Steps in the code.** Write the prefix from the phase exponent (the exponent 1 is written i, not +i), then the letters from qubit n - 1 down to 0.

**Range and errors.** fmt::Error when the writer fails.

**Derivation or source.** Definition.
