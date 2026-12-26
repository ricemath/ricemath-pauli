# Methods of the functions of src/synthesis.rs

Each section says what the function calculates, the equation, the steps the code does, the range and the errors, and the derivation or the source. The code decides; a difference is a fault of this page.

## synthesis_bound

**What it calculates.** The most gates synthesize writes for n qubits.

**Equation.** (5 n^2 + 7 n) / 2.

**Steps in the code.** check_qubits(n); return midpoint(5 n n, 7 n) (the exact half, since 5 n^2 + 7 n = n (5 n + 7) is even).

**Range and errors.** InvalidInput (name n) unless 1 <= n <= MAX_QUBITS.

**Derivation or source.** Derivation. Step j of the elimination uses at most 5 (n - j) gates (part a: n - j one-qubit gates, n - j - 1 CX, 1 SWAP; part b: 3 (n - j - 1) + 3), and the final sign step at most n. The sum over j = 0..n-1 is 5 n (n + 1) / 2 + n = (5 n^2 + 7 n) / 2.

## synthesize

**What it calculates.** Writes a gate list that makes the tableau t from the identity tableau; returns the number m of gates.

**Equation.** With e_1 .. e_m the gates applied to the copy of t, e_m ... e_1 C = I, so C = e_1^-1 ... e_m^-1.

**Steps in the code.** check_size(work.n == t.n), needed = synthesis_bound(n), gates.len() >= needed. Copy t into work. For j in 0..n: step_a(j) (row j to +-X_j: letters Z -> H, Y -> S, then CX from the lowest qubit p to each other X letter, SWAP(j, p) if p != j), step_b(j) (row n + j to +-Z_j: X -> H, Y -> S then H, CX(k, j) for each Z letter k > j, H S H if the letter at j is Y). Then step_c fixes the signs with Y, Z or X on each qubit. Each gate is applied to work and stored. At the end the stored list is reversed and each gate is replaced by its inverse, so gates[..m] is in time order. Cost O(n^2) gates, each applied in O(n).

**Range and errors.** SizeMismatch if work.n != t.n; BufferTooSmall { needed: synthesis_bound(n), found: gates.len() } for a short list; the checks run before any write. work holds the identity at the end.

**Derivation or source.** Derivation (design point D9 of PLAN.md). Each step uses only gates that map the Pauli rows as stated: H swaps X and Z, S maps Y to -X, CX(p, k) removes an X letter on k from a row whose X letter is on p, SWAP moves the letter. Step a leaves row j equal to +-X_j; the qubits below j keep their images because the later gates act on qubits >= j (rows of earlier qubits are +-X_i, +-Z_i and have I there). Step b clears row n + j without touching row j, using that row n + j anticommutes with row j and commutes with the others (the tableau is symplectic), so its letter at j is Z or Y and after the clearing it is +-Z_j. Step c removes the signs. The gate counts add to the bound of synthesis_bound. The method was run on every valid tableau of the fixtures (tests/fixtures/tableaux.tsv).

## pauli_to_z_bound

**What it calculates.** The size of the gate list for pauli_to_z_circuit: 3 n.

**Equation.** 3 n.

**Steps in the code.** check_qubits(n); return 3 n.

**Range and errors.** InvalidInput (name n) unless 1 <= n <= MAX_QUBITS.

**Derivation or source.** Definition. A Pauli of weight w uses at most 3 w gates and w <= n.

## pauli_to_z_circuit

**What it calculates.** Writes a Clifford circuit that maps a Hermitian non-identity Pauli p to positive Z on its lowest support qubit; returns (gate count, target).

**Equation.** C p C^dagger = +Z_target.

**Steps in the code.** Reject a phase with odd exponent (InvalidInput name p) and the identity (InvalidInput name p); needed = 3 weight(p), BufferTooSmall if gates.len() < needed. For each support qubit q in ascending order: letter Y -> SDag(q), H(q); letter X -> H(q); Z -> nothing. Then CX(q, target) for each other support qubit q. If the phase is -1, X(target). Count is at most 3 weight.

**Range and errors.** InvalidInput (name p) for phase +i or -i and for the identity; BufferTooSmall for fewer than 3 weight slots. The checks run before any write.

**Derivation or source.** Derivation. SDag maps Y to X, H maps X to Z, so every letter becomes Z (signs of the single-qubit steps: SDag Y S = X with sign +, H X H = Z). A product of Z letters Z_q Z_target is mapped by CX(q, target) to Z_target (Z_t -> Z_c Z_t). X(target) flips Z_target to -Z_target, which clears a minus sign. Data tests/data/pauli_to_z.tsv.
