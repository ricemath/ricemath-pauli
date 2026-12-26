# Methods of the functions of src/two.rs

Each section says what the function calculates, the equation, the steps the code does, the range and the errors, and the derivation or the source. The code decides; a difference is a fault of this page.

## apply_cx

**What it calculates.** Applies CNOT (control c, target t) to a tableau: the tableau of G C from the tableau of C.

**Equation.** X_c -> X_c X_t, Z_t -> Z_c Z_t; Z_c and X_t stay fixed.

**Steps in the code.** Check the indices (Gate::Cx(control, target).check(n)). For each row r in 0..2n with the x, z bits of the two qubits (named as in the update) and s the sign bit: with (xc, zc) of the control and (xt, zt) of the target: s ^= xc & zt & (xt ^ zc ^ 1); xt ^= xc; zc ^= zt. Cost 2n rows, O(1) each.

**Range and errors.** InvalidInput for an index >= n or for two equal indices (the check Gate::Cx(control, target).check(n)); the tableau does not change then.

**Derivation or source.** Derivation. Conjugation is a homomorphism, so each row (a product of letters) is mapped by the images of the generators X_a, Z_a, X_b, Z_b under the gate; only the letters on the two qubits change. The images are X_c -> X_c X_t, Z_c -> Z_c, X_t -> X_t, Z_t -> Z_c Z_t. Written in the bits, this gives the update above (all bits on the right are the old ones); the other letters of the row are unchanged. The rule was checked against dense matrices for the fixture rows (tools/oracle/model.py).

## apply_cz

**What it calculates.** Applies controlled-Z on qubits a and b to a tableau.

**Equation.** X_a -> X_a Z_b, X_b -> Z_a X_b; Z_a and Z_b stay fixed.

**Steps in the code.** Check the indices (Gate::Cz(a, b).check(n)). For each row r in 0..2n with the x, z bits of the two qubits (named as in the update) and s the sign bit: s ^= xa & xb & (za ^ zb); za ^= xb; zb ^= xa. Cost 2n rows, O(1) each.

**Range and errors.** InvalidInput for an index >= n or for two equal indices (the check Gate::Cz(a, b).check(n)); the tableau does not change then.

**Derivation or source.** Derivation. Conjugation is a homomorphism, so each row (a product of letters) is mapped by the images of the generators X_a, Z_a, X_b, Z_b under the gate; only the letters on the two qubits change. The images are X_a -> X_a Z_b, X_b -> Z_a X_b, Z_a -> Z_a, Z_b -> Z_b. Written in the bits, this gives the update above (all bits on the right are the old ones); the other letters of the row are unchanged. The rule was checked against dense matrices for the fixture rows (tools/oracle/model.py).

## apply_swap

**What it calculates.** Exchanges qubits a and b in every row of a tableau.

**Equation.** X_a <-> X_b, Z_a <-> Z_b.

**Steps in the code.** Check the indices (Gate::Swap(a, b).check(n)). For each row r in 0..2n with the x, z bits of the two qubits (named as in the update) and s the sign bit: exchange (xa, za) and (xb, zb); s does not change (the code does not read it). Cost 2n rows, O(1) each.

**Range and errors.** InvalidInput for an index >= n or for two equal indices (the check Gate::Swap(a, b).check(n)); the tableau does not change then.

**Derivation or source.** Derivation. Conjugation is a homomorphism, so each row (a product of letters) is mapped by the images of the generators X_a, Z_a, X_b, Z_b under the gate; only the letters on the two qubits change. The images are X_a <-> X_b and Z_a <-> Z_b; a letter moves with its qubit and no phase arises. Written in the bits, this gives the update above (all bits on the right are the old ones); the other letters of the row are unchanged. The rule was checked against dense matrices for the fixture rows (tools/oracle/model.py).

## apply_cy

**What it calculates.** Applies controlled-Y (control c, target t) to a tableau.

**Equation.** X_c -> X_c Y_t, Z_t -> Z_c Z_t, with the bit update of the steps as the exact map.

**Steps in the code.** Check the indices (Gate::Cx(control, target).check(n) (the check of CX is used, the same index rules)). For each row r in 0..2n with the x, z bits of the two qubits (named as in the update) and s the sign bit: with (xc, zc) of the control and (xt, zt) of the target: s ^= xc & (xt ^ zt) & (xt ^ zc); xt ^= xc; zt ^= xc; zc ^= xt ^ zt (old bits on the right). Cost 2n rows, O(1) each.

**Range and errors.** InvalidInput for an index >= n or for two equal indices (the check Gate::Cx(control, target).check(n)); the tableau does not change then.

**Derivation or source.** Derivation. Conjugation is a homomorphism, so each row (a product of letters) is mapped by the images of the generators X_a, Z_a, X_b, Z_b under the gate; only the letters on the two qubits change. The update is the table of the conjugation by CY, produced by the generator tools/oracle/gen_two_more.py. Written in the bits, this gives the update above (all bits on the right are the old ones); the other letters of the row are unchanged. The tests replay the generated data tests/data/two_more.tsv.

## apply_iswap

**What it calculates.** Applies ISWAP on qubits a and b to a tableau.

**Equation.** The map is the bit update of the steps.

**Steps in the code.** Check the indices (Gate::Cx(a, b).check(n) (the check of CX is used)). For each row r in 0..2n with the x, z bits of the two qubits (named as in the update) and s the sign bit: p = xa ^ xb; s ^= p & ((xa & za) ^ (xb & zb)); za ^= p; zb ^= p; then exchange (xa, za) and (xb, zb) (old bits on the right). Cost 2n rows, O(1) each.

**Range and errors.** InvalidInput for an index >= n or for two equal indices (the check Gate::Cx(a, b).check(n)); the tableau does not change then.

**Derivation or source.** Derivation. Conjugation is a homomorphism, so each row (a product of letters) is mapped by the images of the generators X_a, Z_a, X_b, Z_b under the gate; only the letters on the two qubits change. The update is the table of the conjugation by ISWAP, produced by the generator tools/oracle/gen_two_more.py. Written in the bits, this gives the update above (all bits on the right are the old ones); the other letters of the row are unchanged. The tests replay the generated data tests/data/two_more.tsv.

## apply_iswap_dag

**What it calculates.** Applies the adjoint of ISWAP on qubits a and b to a tableau.

**Equation.** The inverse of apply_iswap.

**Steps in the code.** Check the indices (Gate::Cx(a, b).check(n) (the check of CX is used)). For each row r in 0..2n with the x, z bits of the two qubits (named as in the update) and s the sign bit: As apply_iswap with s ^= p & ((xa & !za) ^ (xb & !zb)). In the code both gates share one helper with a flag dag (0 or 1) and the sign term is p & ((xa & (za ^ dag)) ^ (xb & (zb ^ dag))). Cost 2n rows, O(1) each.

**Range and errors.** InvalidInput for an index >= n or for two equal indices (the check Gate::Cx(a, b).check(n)); the tableau does not change then.

**Derivation or source.** Derivation. Conjugation is a homomorphism, so each row (a product of letters) is mapped by the images of the generators X_a, Z_a, X_b, Z_b under the gate; only the letters on the two qubits change. The update is the table of the conjugation by the adjoint of ISWAP, produced by the generator tools/oracle/gen_two_more.py. Written in the bits, this gives the update above (all bits on the right are the old ones); the other letters of the row are unchanged. The tests replay the generated data tests/data/two_more.tsv.

## apply_sqrt_xx

**What it calculates.** Applies the gate SQRT_XX (U = ((1+i) I + (1-i) XX) / 2) on qubits a and b to a tableau.

**Equation.** U = ((1+i) I + (1-i) XX) / 2, conjugation of each row.

**Steps in the code.** Check the indices (Gate::Cx(a, b).check(n)). For each row r in 0..2n read the bits of both qubits. If the row commutes with XX (the test ((xa ^ xb) & pz) ^ ((za ^ zb) & px) = 0 with the constants px = 1, pz = 0) it does not change. Else the row R is replaced by the product i^(1 + 2 dag) R XX, with the phase found by the formula 9 + 2*dag + xa*za + xb*zb + 2*px*pz + 2*px*(za+zb) - na*ma - nb*mb (dag = 0), using Y = i X Z at each qubit; the sign flips when bit 1 of that number is set, and the x, z bits of both qubits are xored with (px, pz). Cost 2n rows, O(1) each.

**Range and errors.** InvalidInput for an index >= n or for two equal indices; the tableau does not change on that error (the check runs first).

**Derivation or source.** Derivation. See apply_sqrt_xx for the core; the other forms are conjugations or products of it with one-qubit gates of this crate.

## apply_sqrt_xx_dag

**What it calculates.** Applies the gate SQRT_XX_DAG (adjoint of U = ((1+i) I + (1-i) XX) / 2) on qubits a and b to a tableau.

**Equation.** U = ((1+i) I + (1-i) XX) / 2, conjugation of each row.

**Steps in the code.** Run apply_sqrt_xx, then apply_x on a and on b (U^dagger = U XX, because XX U = ((1+i) XX + (1-i) I) / 2, which is the adjoint of U).

**Range and errors.** InvalidInput for an index >= n or for two equal indices; the tableau does not change on that error (the check runs first).

**Derivation or source.** Derivation. See apply_sqrt_xx for the core; the other forms are conjugations or products of it with one-qubit gates of this crate.

## apply_sqrt_yy

**What it calculates.** Applies the gate SQRT_YY (U = ((1+i) I + (1-i) YY) / 2) on qubits a and b to a tableau.

**Equation.** U = ((1+i) I + (1-i) YY) / 2, conjugation of each row.

**Steps in the code.** Check the indices. Conjugate by S: apply_s_dag on a and b, then apply_sqrt_xx, then apply_s on a and b (S X S^dagger = Y on each qubit).

**Range and errors.** InvalidInput for an index >= n or for two equal indices; the tableau does not change on that error (the check runs first).

**Derivation or source.** Derivation. See apply_sqrt_xx for the core; the other forms are conjugations or products of it with one-qubit gates of this crate.

## apply_sqrt_yy_dag

**What it calculates.** Applies the gate SQRT_YY_DAG (adjoint of U = ((1+i) I + (1-i) YY) / 2) on qubits a and b to a tableau.

**Equation.** U = ((1+i) I + (1-i) YY) / 2, conjugation of each row.

**Steps in the code.** Run apply_sqrt_yy, then apply_y on a and on b (U^dagger = U YY, as for XX).

**Range and errors.** InvalidInput for an index >= n or for two equal indices; the tableau does not change on that error (the check runs first).

**Derivation or source.** Derivation. See apply_sqrt_xx for the core; the other forms are conjugations or products of it with one-qubit gates of this crate.

## apply_sqrt_zz

**What it calculates.** Applies the gate SQRT_ZZ (U = ((1+i) I + (1-i) ZZ) / 2) on qubits a and b to a tableau.

**Equation.** U = ((1+i) I + (1-i) ZZ) / 2, conjugation of each row.

**Steps in the code.** Check the indices. Conjugate by H: apply_h on a and b, then apply_sqrt_xx, then apply_h on a and b (H X H = Z on each qubit).

**Range and errors.** InvalidInput for an index >= n or for two equal indices; the tableau does not change on that error (the check runs first).

**Derivation or source.** Derivation. See apply_sqrt_xx for the core; the other forms are conjugations or products of it with one-qubit gates of this crate.

## apply_sqrt_zz_dag

**What it calculates.** Applies the gate SQRT_ZZ_DAG (adjoint of U = ((1+i) I + (1-i) ZZ) / 2) on qubits a and b to a tableau.

**Equation.** U = ((1+i) I + (1-i) ZZ) / 2, conjugation of each row.

**Steps in the code.** Run apply_sqrt_zz, then apply_z on a and on b (U^dagger = U ZZ, as for XX).

**Range and errors.** InvalidInput for an index >= n or for two equal indices; the tableau does not change on that error (the check runs first).

**Derivation or source.** Derivation. See apply_sqrt_xx for the core; the other forms are conjugations or products of it with one-qubit gates of this crate.
