# Methods of the functions of src/pauli.rs

Each section says what the function calculates, the equation, the steps the code does, the range and the errors, and the derivation or the source. The code decides; a difference is a fault of this page.

## words

**What it calculates.** The number of 64-bit words for n bits.

**Equation.** ceil(n / 64).

**Steps in the code.** Integer arithmetic: (n + 63) / 64 without overflow.

**Range and errors.** Any usize; no error.

**Derivation or source.** Definition.

## Letter::from_bits

**What it calculates.** The letter of the bits (x, z).

**Equation.** (0,0)=I, (1,0)=X, (0,1)=Z, (1,1)=Y.

**Steps in the code.** A match on the two bits.

**Range and errors.** No error.

**Derivation or source.** Definition of the symplectic representation of the Pauli letters.

## Letter::bits

**What it calculates.** The bits (x, z) of a letter.

**Equation.** I=(0,0), X=(1,0), Z=(0,1), Y=(1,1).

**Steps in the code.** A match on the letter.

**Range and errors.** No error.

**Derivation or source.** Definition (inverse of Letter::from_bits).

## Pauli::new

**What it calculates.** A Pauli string on the given storage.

**Equation.** P = i^k times the product of the letters of the bits x, z.

**Steps in the code.** Check 1 <= n <= MAX_QUBITS, check that x and z have words(n) words, check that the bits at or above n are 0.

**Range and errors.** InvalidQubitCount, SizeMismatch, or InvalidInput (name x) for a set padding bit.

**Derivation or source.** Definition.

## Pauli::identity

**What it calculates.** The identity string with phase +1.

**Equation.** x = z = 0, phase i^0.

**Steps in the code.** Check n and the sizes; fill x and z with zero.

**Range and errors.** As Pauli::new for n and sizes.

**Derivation or source.** Definition.

## Pauli accessors

**What it calculates.** Plain accessors: the number of qubits, the phase, the x words, the z words, a borrowed view.

**Equation.** None.

**Steps in the code.** Each returns a field or a borrow of the storage.

**Range and errors.** No error.

**Derivation or source.** Definition.

## Pauli::set_phase

**What it calculates.** Replaces the phase.

**Equation.** phase := i^k.

**Steps in the code.** Stores the phase; letters stay.

**Range and errors.** No error.

**Derivation or source.** Definition.

## Pauli::letter

**What it calculates.** The letter at qubit q.

**Equation.** letter = from_bits(x_q, z_q).

**Steps in the code.** Read bit q % 64 of word q / 64 of x and z.

**Range and errors.** InvalidInput (name q) for q >= n.

**Derivation or source.** Definition.

## Pauli::set_letter

**What it calculates.** Sets the letter at qubit q.

**Equation.** (x_q, z_q) := bits(letter).

**Steps in the code.** Clear the bit q in the x and z word and write the new bits.

**Range and errors.** InvalidInput (name q) for q >= n.

**Derivation or source.** Definition.

## weight

**What it calculates.** The number of qubits whose letter is not I.

**Equation.** popcount(x | z).

**Steps in the code.** Sum of the popcounts of the word-wise OR of x and z.

**Range and errors.** No error.

**Derivation or source.** Definition of the Hamming weight of x | z.

## support

**What it calculates.** The nonidentity qubits in rising order.

**Equation.** {q : x_q | z_q = 1}.

**Steps in the code.** An iterator holding the word x | z; each step takes the lowest set bit, clears it and moves to the next word when the word is empty.

**Range and errors.** No error.

**Derivation or source.** Definition.

## product

**What it calculates.** The product a b of two Pauli strings.

**Equation.** a b = i^(k_a + k_b + sum_q [a_x a_z + b_x b_z + 2 a_z b_x - x z]) P_(a xor b).

**Steps in the code.** Check sizes. Copy a to out; multiply out by b with mul_words_assign (XOR of the bits; sum over words of the per-bit phase exponent, reduced mod 4); out's phase is the product of the two phases times i^g.

**Range and errors.** SizeMismatch for b or out.

**Derivation or source.** Derivation. Start: the letter with bits (x, z) is i^(x z) X^x Z^z, and Z X = -X Z, X^2 = Z^2 = I. For one qubit, P_a P_b = i^(ax az + bx bz) X^ax Z^az X^bx Z^bz = i^(ax az + bx bz) (-1)^(az bx) X^(ax+bx) Z^(az+bz). The exponents ax+bx and az+bz may be reduced mod 2 because X^2 = Z^2 = I. With x = ax xor bx and z = az xor bz, X^x Z^z = i^(-x z) P_(x,z). So P_a P_b = i^(ax az + bx bz + 2 az bx - x z) P_(x,z). Qubits are independent, so the exponents add; the code adds them with popcounts per word.

## symplectic_inner_product

**What it calculates.** The symplectic inner product of two strings, 0 or 1.

**Equation.** <a, b> = sum_q (a_x b_z + a_z b_x) mod 2.

**Steps in the code.** Check sizes; XOR-accumulate the popcount parity of (ax & bz) ^ (az & bx) over the words.

**Range and errors.** SizeMismatch.

**Derivation or source.** Derivation. Start: X Z = -Z X and every other pair of letters on one qubit either commutes (equal letters, or an I) or anticommutes (two different non-I letters). Two letters anticommute exactly when ax bz + az bx is odd (check the three cases X,Z; X,Y; Y,Z). Strings on different qubits commute, so the number of anticommuting qubits mod 2 decides.

## commutes

**What it calculates.** Whether two strings commute.

**Equation.** a b = (-1)^<a,b> b a.

**Steps in the code.** Returns symplectic_inner_product(a, b) == 0.

**Range and errors.** SizeMismatch.

**Derivation or source.** Derivation. Start: the derivation of symplectic_inner_product, which shows a b = (-1)^<a,b> b a: the strings commute iff <a, b> = 0.
