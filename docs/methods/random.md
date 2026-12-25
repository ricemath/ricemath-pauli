# Methods of the functions of src/random.rs

Each section says what the function calculates, the equation, the steps the code does, the range and the errors, and the derivation or the source. The code decides; a difference is a fault of this page.

## random_pauli

**What it calculates.** A uniform Hermitian Pauli string.

**Equation.** x, z uniform over n bits; sign +1 or -1 with equal chance.

**Steps in the code.** Draw words(n) words for x and words(n) for z (the bits at or above n cleared), then one more word whose lowest bit gives the sign.

**Range and errors.** No error from the code; the quality is that of rng.

**Derivation or source.** Definition of the uniform draw on the 4^n letters and two signs.

## random_pauli_nonidentity

**What it calculates.** A uniform nonidentity Hermitian Pauli string.

**Equation.** uniform on the 4^n - 1 nonidentity letter strings, sign +-1.

**Steps in the code.** Draw (x, z) as in random_pauli; repeat while x = z = 0, at most 1000 times; then draw the sign. After 1000 draws of the identity write the identity and return InvalidInput (name rng).

**Range and errors.** InvalidInput (name rng) after 1000 identity draws; chance below 2^-900 for a uniform rng.

**Derivation or source.** Derivation. Start: a draw is uniform on the 4^n bit pairs. Rejection of one value gives the conditional distribution, which is uniform on the other 4^n - 1 values because each has the same chance before the rejection.

## random_clifford

**What it calculates.** A uniform random Clifford tableau (modulo global phase).

**Equation.** |Sp(2n, 2)| 4^n tableaux, each equally likely.

**Steps in the code.** Symplectic Gram-Schmidt: build the rows X_0, Z_0, X_1, ... each as the projection of a random vector onto the symplectic complement of the rows made so far (redraw while the projection is 0, or for Z_j while <X_j, v'> = 0); then draw the sign bits. At most 1000 draws for a row.

**Range and errors.** InvalidInput (name rng) after 1000 draws; the tableau is then the identity.

**Derivation or source.** The count argument is in the module doc of src/random.rs. A proof of uniformity is not written in this register and no source about the sampler was read, so the function stays in the gap list.
