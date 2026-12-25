# Methods of the functions of src/phase.rs

Each section says what the function calculates, the equation, the steps the code does, the range and the errors, and the derivation or the source. The code decides; a difference is a fault of this page.

## Phase::from_exponent

**What it calculates.** The phase i^k from any exponent k.

**Equation.** phase = i^(k mod 4), k in 0..3.

**Steps in the code.** Stores k % 4 in one byte.

**Range and errors.** Any phase; no error.

**Derivation or source.** Definition of the powers of i; i^4 = 1 gives the reduction mod 4.

## Phase::exponent

**What it calculates.** The exponent k in 0..3 of i^k.

**Equation.** k with phase = i^k.

**Steps in the code.** Returns the stored byte.

**Range and errors.** Any phase; no error.

**Derivation or source.** Definition of the powers of i; i^4 = 1 gives the reduction mod 4.

## Phase::is_real

**What it calculates.** Whether the phase is +1 or -1.

**Equation.** i^k is real if and only if k is even.

**Steps in the code.** Tests the lowest bit of the stored exponent: k & 1 == 0.

**Range and errors.** Any phase; no error.

**Derivation or source.** Definition of the powers of i; i^4 = 1 gives the reduction mod 4.

## Phase::conj

**What it calculates.** The complex conjugate of the phase.

**Equation.** conj(i^k) = i^(-k) = i^(4 - k mod 4).

**Steps in the code.** Returns the exponent (4 - k) mod 4 as a phase.

**Range and errors.** Any phase; no error.

**Derivation or source.** Definition of the powers of i; i^4 = 1 gives the reduction mod 4.
