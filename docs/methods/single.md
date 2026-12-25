# Methods of the functions of src/single.rs

Each section says what the function calculates, the equation, the steps the code does, the range and the errors, and the derivation or the source. The code decides; a difference is a fault of this page.

## apply_h

**What it calculates.** Applies the Hadamard gate to qubit q of a tableau: the tableau of G C from the tableau of C.

**Equation.** Conjugation of each row by the gate: H X H = Z, H Z H = X, H Y H = -Y.

**Steps in the code.** Check q < n (check_qubit). For each row r in 0..2n with a, b the x, z bits of qubit q and s the sign bit: s ^= a & b; swap a and b. The old values of a, b are used on the right. Cost 2n rows, O(1) each.

**Range and errors.** InvalidInput (name q) for q >= n; the tableau does not change then.

**Derivation or source.** Derivation. Start: the conjugation rules H X H = Z, H Z H = X, H Y H = -Y (for the letters; I stays I), and conjugation is a homomorphism, so each row (a product of letters) is mapped letter by letter. Only the letter on qubit q changes. In the bits (a, b): the new bits and the sign flip are the table written in bits, which gives the update above; the other letters of the row are unchanged. The rules for the sqrt gates follow from the rule of the gate and of its square (sqrt(X)^2 = X).

## apply_s

**What it calculates.** Applies the phase gate S gate to qubit q of a tableau: the tableau of G C from the tableau of C.

**Equation.** Conjugation of each row by the gate: S X S^dagger = Y, S Z S^dagger = Z, S Y S^dagger = -X.

**Steps in the code.** Check q < n (check_qubit). For each row r in 0..2n with a, b the x, z bits of qubit q and s the sign bit: s ^= a & b; b ^= a. The old values of a, b are used on the right. Cost 2n rows, O(1) each.

**Range and errors.** InvalidInput (name q) for q >= n; the tableau does not change then.

**Derivation or source.** Derivation. Start: the conjugation rules S X S^dagger = Y, S Z S^dagger = Z, S Y S^dagger = -X (for the letters; I stays I), and conjugation is a homomorphism, so each row (a product of letters) is mapped letter by letter. Only the letter on qubit q changes. In the bits (a, b): the new bits and the sign flip are the table written in bits, which gives the update above; the other letters of the row are unchanged. The rules for the sqrt gates follow from the rule of the gate and of its square (sqrt(X)^2 = X).

## apply_s_dag

**What it calculates.** Applies the S^dagger gate to qubit q of a tableau: the tableau of G C from the tableau of C.

**Equation.** Conjugation of each row by the gate: S^dagger X S = -Y, S^dagger Y S = X, Z -> Z.

**Steps in the code.** Check q < n (check_qubit). For each row r in 0..2n with a, b the x, z bits of qubit q and s the sign bit: s ^= a & !b; b ^= a. The old values of a, b are used on the right. Cost 2n rows, O(1) each.

**Range and errors.** InvalidInput (name q) for q >= n; the tableau does not change then.

**Derivation or source.** Derivation. Start: the conjugation rules S^dagger X S = -Y, S^dagger Y S = X, Z -> Z (for the letters; I stays I), and conjugation is a homomorphism, so each row (a product of letters) is mapped letter by letter. Only the letter on qubit q changes. In the bits (a, b): the new bits and the sign flip are the table written in bits, which gives the update above; the other letters of the row are unchanged. The rules for the sqrt gates follow from the rule of the gate and of its square (sqrt(X)^2 = X).

## apply_x

**What it calculates.** Applies the Pauli X gate to qubit q of a tableau: the tableau of G C from the tableau of C.

**Equation.** Conjugation of each row by the gate: X Z X = -Z, X Y X = -Y, X -> X.

**Steps in the code.** Check q < n (check_qubit). For each row r in 0..2n with a, b the x, z bits of qubit q and s the sign bit: s ^= b. The old values of a, b are used on the right. Cost 2n rows, O(1) each.

**Range and errors.** InvalidInput (name q) for q >= n; the tableau does not change then.

**Derivation or source.** Derivation. Start: the conjugation rules X Z X = -Z, X Y X = -Y, X -> X (for the letters; I stays I), and conjugation is a homomorphism, so each row (a product of letters) is mapped letter by letter. Only the letter on qubit q changes. In the bits (a, b): the new bits and the sign flip are the table written in bits, which gives the update above; the other letters of the row are unchanged. The rules for the sqrt gates follow from the rule of the gate and of its square (sqrt(X)^2 = X).

## apply_y

**What it calculates.** Applies the Pauli Y gate to qubit q of a tableau: the tableau of G C from the tableau of C.

**Equation.** Conjugation of each row by the gate: Y X Y = -X, Y Z Y = -Z, Y -> Y.

**Steps in the code.** Check q < n (check_qubit). For each row r in 0..2n with a, b the x, z bits of qubit q and s the sign bit: s ^= a ^ b. The old values of a, b are used on the right. Cost 2n rows, O(1) each.

**Range and errors.** InvalidInput (name q) for q >= n; the tableau does not change then.

**Derivation or source.** Derivation. Start: the conjugation rules Y X Y = -X, Y Z Y = -Z, Y -> Y (for the letters; I stays I), and conjugation is a homomorphism, so each row (a product of letters) is mapped letter by letter. Only the letter on qubit q changes. In the bits (a, b): the new bits and the sign flip are the table written in bits, which gives the update above; the other letters of the row are unchanged. The rules for the sqrt gates follow from the rule of the gate and of its square (sqrt(X)^2 = X).

## apply_z

**What it calculates.** Applies the Pauli Z gate to qubit q of a tableau: the tableau of G C from the tableau of C.

**Equation.** Conjugation of each row by the gate: Z X Z = -X, Z Y Z = -Y, Z -> Z.

**Steps in the code.** Check q < n (check_qubit). For each row r in 0..2n with a, b the x, z bits of qubit q and s the sign bit: s ^= a. The old values of a, b are used on the right. Cost 2n rows, O(1) each.

**Range and errors.** InvalidInput (name q) for q >= n; the tableau does not change then.

**Derivation or source.** Derivation. Start: the conjugation rules Z X Z = -X, Z Y Z = -Y, Z -> Z (for the letters; I stays I), and conjugation is a homomorphism, so each row (a product of letters) is mapped letter by letter. Only the letter on qubit q changes. In the bits (a, b): the new bits and the sign flip are the table written in bits, which gives the update above; the other letters of the row are unchanged. The rules for the sqrt gates follow from the rule of the gate and of its square (sqrt(X)^2 = X).

## apply_sqrt_x

**What it calculates.** Applies the sqrt(X) gate to qubit q of a tableau: the tableau of G C from the tableau of C.

**Equation.** Conjugation of each row by the gate: X -> X, Z -> -Y, Y -> Z.

**Steps in the code.** Check q < n (check_qubit). For each row r in 0..2n with a, b the x, z bits of qubit q and s the sign bit: s ^= !a & b; a ^= b. The old values of a, b are used on the right. Cost 2n rows, O(1) each.

**Range and errors.** InvalidInput (name q) for q >= n; the tableau does not change then.

**Derivation or source.** Derivation. Start: the conjugation rules X -> X, Z -> -Y, Y -> Z (for the letters; I stays I), and conjugation is a homomorphism, so each row (a product of letters) is mapped letter by letter. Only the letter on qubit q changes. In the bits (a, b): the new bits and the sign flip are the table written in bits, which gives the update above; the other letters of the row are unchanged. The rules for the sqrt gates follow from the rule of the gate and of its square (sqrt(X)^2 = X).

## apply_sqrt_x_dag

**What it calculates.** Applies the sqrt(X)^dagger gate to qubit q of a tableau: the tableau of G C from the tableau of C.

**Equation.** Conjugation of each row by the gate: X -> X, Z -> Y, Y -> -Z.

**Steps in the code.** Check q < n (check_qubit). For each row r in 0..2n with a, b the x, z bits of qubit q and s the sign bit: s ^= a & b; a ^= b. The old values of a, b are used on the right. Cost 2n rows, O(1) each.

**Range and errors.** InvalidInput (name q) for q >= n; the tableau does not change then.

**Derivation or source.** Derivation. Start: the conjugation rules X -> X, Z -> Y, Y -> -Z (for the letters; I stays I), and conjugation is a homomorphism, so each row (a product of letters) is mapped letter by letter. Only the letter on qubit q changes. In the bits (a, b): the new bits and the sign flip are the table written in bits, which gives the update above; the other letters of the row are unchanged. The rules for the sqrt gates follow from the rule of the gate and of its square (sqrt(X)^2 = X).

## apply_sqrt_y

**What it calculates.** Applies the sqrt(Y) gate to qubit q of a tableau: the tableau of G C from the tableau of C.

**Equation.** Conjugation of each row by the gate: Y -> Y, X -> -Z, Z -> X.

**Steps in the code.** Check q < n (check_qubit). For each row r in 0..2n with a, b the x, z bits of qubit q and s the sign bit: s ^= a & !b; swap a and b. The old values of a, b are used on the right. Cost 2n rows, O(1) each.

**Range and errors.** InvalidInput (name q) for q >= n; the tableau does not change then.

**Derivation or source.** Derivation. Start: the conjugation rules Y -> Y, X -> -Z, Z -> X (for the letters; I stays I), and conjugation is a homomorphism, so each row (a product of letters) is mapped letter by letter. Only the letter on qubit q changes. In the bits (a, b): the new bits and the sign flip are the table written in bits, which gives the update above; the other letters of the row are unchanged. The rules for the sqrt gates follow from the rule of the gate and of its square (sqrt(X)^2 = X).

## apply_sqrt_y_dag

**What it calculates.** Applies the sqrt(Y)^dagger gate to qubit q of a tableau: the tableau of G C from the tableau of C.

**Equation.** Conjugation of each row by the gate: Y -> Y, X -> Z, Z -> -X.

**Steps in the code.** Check q < n (check_qubit). For each row r in 0..2n with a, b the x, z bits of qubit q and s the sign bit: s ^= !a & b; swap a and b. The old values of a, b are used on the right. Cost 2n rows, O(1) each.

**Range and errors.** InvalidInput (name q) for q >= n; the tableau does not change then.

**Derivation or source.** Derivation. Start: the conjugation rules Y -> Y, X -> Z, Z -> -X (for the letters; I stays I), and conjugation is a homomorphism, so each row (a product of letters) is mapped letter by letter. Only the letter on qubit q changes. In the bits (a, b): the new bits and the sign flip are the table written in bits, which gives the update above; the other letters of the row are unchanged. The rules for the sqrt gates follow from the rule of the gate and of its square (sqrt(X)^2 = X).
