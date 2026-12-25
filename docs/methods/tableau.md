# Methods of the functions of src/tableau.rs

Each section says what the function calculates, the equation, the steps the code does, the range and the errors, and the derivation or the source. The code decides; a difference is a fault of this page.

## tableau_bits_len

**What it calculates.** The number of u64 words that the bits storage of an n-qubit tableau needs.

**Equation.** 4 n words(n), words(n) = ceil(n / 64).

**Steps in the code.** check_qubits(n); return 4 n words(n).

**Range and errors.** InvalidInput (name n) unless 1 <= n <= MAX_QUBITS.

**Derivation or source.** Definition. 2 n rows, each of an x part and a z part of words(n) words.

## tableau_signs_len

**What it calculates.** The number of u64 words that the sign storage needs.

**Equation.** words(2 n).

**Steps in the code.** check_qubits(n); return words(2 n).

**Range and errors.** InvalidInput (name n) unless 1 <= n <= MAX_QUBITS.

**Derivation or source.** Definition. One sign bit for each of the 2 n rows.

## is_symplectic

**What it calculates.** Tells whether the 2 n rows of the bits are a symplectic basis: the rows r and r + n anticommute and every other pair commutes.

**Equation.** omega(row r, row s) = 1 for s = r + n (r < n) and 0 for every other pair r < s, with omega the symplectic product sum_q (x_q z'_q + z_q x'_q) mod 2.

**Steps in the code.** check_qubits(n); check the storage (length 4 n words(n), padding bits clear). For each pair of rows r < s compute symplectic_words of the x, z parts and compare with the wanted value u32::from(r < n && s == r + n). Return false at the first difference, else true. Cost O(n^3 / 64).

**Range and errors.** InvalidInput (name n) for a bad n; SizeMismatch (name bits) for a wrong length; InvalidInput (name bits) for a set padding bit. A wrong pair gives Ok(false), not an error.

**Derivation or source.** Derivation. Rows that are the images X_j -> row j, Z_j -> row n + j of a Clifford keep the commutation of X_j and Z_j: X_j and Z_j anticommute, every other pair commutes. The check is that condition on the bits; a Pauli product commutes exactly when the symplectic product is 0 (standard in the stabilizer formalism).

## Tableau::new

**What it calculates.** Wraps given storage as a tableau after checking it.

**Equation.** None.

**Steps in the code.** check_qubits(n); check_storage (bits and signs lengths, padding clear); is_symplectic(n, bits); store n, bits, signs.

**Range and errors.** InvalidInput, SizeMismatch for the storage as in check_storage; NotSymplectic when is_symplectic is false.

**Derivation or source.** Definition. A tableau is a 2 n row symplectic table with a sign for each row.

## Tableau::identity

**What it calculates.** Fills storage with the identity tableau: row j = X_j, row n + j = Z_j, all signs +.

**Equation.** Row j has x bit j, row n + j has z bit j.

**Steps in the code.** check_qubits(n); check the sizes of bits and signs; reset: fill both with 0, then set bit j of the x part of row j and bit j of the z part of row n + j.

**Range and errors.** InvalidInput (name n); SizeMismatch (names bits, signs) for a wrong length.

**Derivation or source.** Definition. The identity Clifford maps each X_j and Z_j to itself.

## Tableau::row

**What it calculates.** The Pauli of row r (the image of X_r for r < n, of Z_(r-n) for r >= n), with the sign as phase +1 or -1.

**Equation.** None.

**Steps in the code.** check_qubit(r, 2 n); take the 2 w words of row r, split into x and z; phase MINUS_ONE if the sign bit is set, else ONE; Pauli::new on the slices.

**Range and errors.** InvalidInput (name r) for r >= 2 n.

**Derivation or source.** Definition. A view of the storage; nothing is copied.

## Tableau accessors

**What it calculates.** Plain accessors: n, bits, signs, and view (a tableau that borrows the storage).

**Equation.** None.

**Steps in the code.** Return the field, as a slice for bits and signs; view builds a Tableau<&[u64]> from the same fields.

**Range and errors.** No error.

**Derivation or source.** Definition.
