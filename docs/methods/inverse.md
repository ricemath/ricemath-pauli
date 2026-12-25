# Methods of the functions of src/inverse.rs

Each section says what the function calculates, the equation, the steps the code does, the range and the errors, and the derivation or the source. The code decides; a difference is a fault of this page.

## inverse

**What it calculates.** The tableau of C^-1 from the tableau of C.

**Equation.** M^-1 = Omega M^T Omega, Omega = [[0, I], [I, 0]].

**Steps in the code.** For each row r in 0..2n: set the row to 0 and k = popcount(v_x & v_z), where v is the row of the inverse bits (the bit formulas of the rustdoc); multiply the row by the rows of t that v selects (x factor before z factor), adding the phase increments and 2 for a negative row; the sign bit is 1 when k mod 4 = 2; then write the bits v into the row. Cost O(n^2 words(n)).

**Range and errors.** SizeMismatch when out has another n.

**Derivation or source.** Derivation. Start: the bit matrix M of a tableau preserves the symplectic form: M Omega M^T = Omega (the check of is_symplectic). Over GF(2), Omega Omega = I, so M^-1 = Omega M^T Omega. The sign: t maps the Pauli with bits v to i^k times a generator; so the inverse maps that generator to i^(-k) times v, with k mod 4 equal to 0 or 2 because both are Hermitian; the sign bit is 1 when k = 2.

## conjugate_inverse

**What it calculates.** C^dagger P C for the tableau t of C.

**Equation.** x_j = <P, row(n + j)>, z_j = <P, row(j)>, with <,> the symplectic inner product.

**Steps in the code.** Check sizes and that work has 2 words(n) words. The bits of the result come from the symplectic products of p with the rows (row n + j gives x_j, row j gives z_j). Then conjugate the result by t to get the phase it has, and subtract it from the phase of p.

**Range and errors.** SizeMismatch for p or out; BufferTooSmall when work is shorter than 2 words(n).

**Derivation or source.** Derivation. Start: the rows of t form a symplectic basis (C X_j C^dagger, C Z_j C^dagger). A Pauli P commutes with a basis element exactly when their symplectic product is 0. Write C^dagger P C = i^m prod X_j^(a_j) Z_j^(b_j); conjugating by C gives P up to phase. The coefficient of X_j in the result is detected by whether P anticommutes with C Z_j C^dagger (row n + j), and of Z_j by row j. The phase is found by conjugating the bits forward and comparing with the phase of P.
