# Methods of the functions of src/compose.rs

Each section says what the function calculates, the equation, the steps the code does, the range and the errors, and the derivation or the source. The code decides; a difference is a fault of this page.

## conjugate

**What it calculates.** C P C^dagger for the tableau t of C and a Pauli string P.

**Equation.** P = i^(k + |x & z|) prod_j X_j^(x_j) Z_j^(z_j); C P C^dagger = i^(k + |x & z|) prod_j row(j)^(x_j) row(n + j)^(z_j).

**Steps in the code.** Check sizes of p and out. Start from the identity with phase i^(k + popcount(x & z)). For each qubit j in rising order multiply on the right by row j when x_j = 1, then by row n + j when z_j = 1, each with its sign (-1 adds 2 to the phase), with mul_words_assign. Cost: up to 2n row products.

**Range and errors.** SizeMismatch when p or out has another n than t. out does not change then.

**Derivation or source.** Derivation. Start: row j of t is C X_j C^dagger and row n + j is C Z_j C^dagger, and conjugation is a homomorphism. A Pauli letter with bits (x, z) is i^(x z) X^x Z^z (I: 1; X: X; Z: Z; Y = i X Z). So P = i^k prod_j i^(x_j z_j) X_j^(x_j) Z_j^(z_j), and the factors on different qubits commute, so the product can be taken in rising j. Conjugating each factor gives the formula. The code multiplies the rows in that order and tracks the phase exponent mod 4.

## compose

**What it calculates.** The tableau of D C from the tableaux of C (first) and D (second).

**Equation.** row r of out = conjugate(second, row r of first).

**Steps in the code.** Check the sizes; for each row r in 0..2n conjugate the row r of first by second; the phase is +1 or -1 and is stored as the sign bit.

**Range and errors.** SizeMismatch when second or out has another n than first.

**Derivation or source.** Derivation. Start: row r of first is C G_r C^dagger for the generator G_r (X_j or Z_j). Then D C G_r C^dagger D^dagger = conjugate(second, row r of first) by the definition of conjugate.
