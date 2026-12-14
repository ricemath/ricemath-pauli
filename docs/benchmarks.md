# Batch API candidate review

## Result

No public function qualifies for the arithmetic batch API in PAULI-SIMD-1.
The task permits this result when no candidate qualifies.

The Rust library uses exact integers and packed bits. PLAN.md design points
D1 and D2 exclude floating point. Its scope adjustments also exclude a Float
trait and f32/f64 fixture pairs. There are no scalar f32 or f64 functions to
serve as the definition for the requested lanes. NaN and infinity are not
inputs to this API.

The selection rule requires functions whose main work is a fixed sequence of
add, subtract, multiply, divide, square root, or polynomial operations.
The review below includes the public module functions and associated methods,
including functions that are not re-exported at the crate root.

## Candidates

| Functions | Main work and reason for exclusion |
|---|---|
| `weight` | OR and population count, then a sum across a variable number of packed words. The main work is bit counting, not a fixed arithmetic expression per input. |
| `product` | Copy words, XOR letters, count intersecting bits, and accumulate a phase modulo four. Work varies with the string length. This is a packed bit operation, not the requested arithmetic kernel. |
| `symplectic_inner_product` | AND, XOR, and population-count parity across a variable number of words. Its main work is a binary reduction. |
| `commutes` | Calls `symplectic_inner_product` and tests its parity. It has the same exclusion reason. |
| `support`, `Support::next` | Find set bits and skip empty words. The search and output count depend on the input. |
| `is_symplectic` | Checks pairs of rows and returns early on the first wrong parity. The task excludes early-stop searches. |
| `conjugate` | Selects tableau rows from the input bits and multiplies them. The selected work depends on the input. |
| `compose` | Calls conjugation for each row. Both the row count and selected products vary. |
| `inverse` | Traverses tableau bits and conditionally multiplies rows to recover signs. It has variable dimensions and input-dependent work. |
| `conjugate_inverse` | Computes binary inner products across rows, then recovers the phase from selected row products. It is not a fixed arithmetic expression. |
| `apply_h`, `apply_s`, `apply_s_dag`, `apply_x`, `apply_y`, `apply_z` | Update selected bits and signs in every tableau row. The main work is Boolean logic and indexed storage access. |
| `apply_sqrt_x`, `apply_sqrt_x_dag`, `apply_sqrt_y`, `apply_sqrt_y_dag` | Use Boolean updates of selected bits and signs across a variable number of rows. Their names refer to square roots of gates; they do not compute numeric square roots. |
| `apply_cx`, `apply_cz`, `apply_swap`, `apply_cy` | Read and update selected packed bits across rows. Their main work is Boolean logic and storage access. |
| `apply_iswap`, `apply_iswap_dag` | Use the same packed row update with a sign rule. They are not arithmetic scalar kernels. |
| `apply_sqrt_xx`, `apply_sqrt_xx_dag`, `apply_sqrt_yy`, `apply_sqrt_yy_dag`, `apply_sqrt_zz`, `apply_sqrt_zz_dag` | Apply conditional bit and phase updates or sequences of other gates. Work includes row traversal and Boolean operations, not numeric square roots. |
| `apply_gate` | Dispatches a gate variant to a bit update. The variant selects the operation. |
| `apply_circuit` | Validates and dispatches a variable-length list of gates. |
| `invert_circuit` | Validates, reverses, and maps a variable-length gate list. Its main work is list traversal. |
| `cancel_inverse_pairs` | Searches earlier gates for a possible cancellation and moves entries. The search depends on the input. |
| `propagate_pauli`, `propagate_pauli_back` | Traverse a gate list and dispatch Boolean letter and phase updates. |
| `synthesize` | Uses elimination, pivot searches, and a variable output gate list. The task excludes searches with an early stop. |
| `pauli_to_z_circuit` | Finds the lowest support qubit and emits gates according to the occupied letters. Work and output length depend on the input. |
| `random_clifford` | Calls a caller-supplied random source and uses rejection sampling with a draw limit. It is not a fixed arithmetic sequence. |
| `random_pauli` | Calls a caller-supplied random source, fills words, and masks padding. Its main work is external draws and storage writes. |
| `random_pauli_nonidentity` | Adds rejection sampling to word draws. The number of attempts depends on the draws. |
| `parse_pauli`, `parse_pauli_sparse`, `parse_pauli_reversed`, `parse_tableau` | Validate variable-length text and populate packed storage. Parsing and error position depend on the text. |
| `write_pauli`, `write_pauli_sparse`, `write_pauli_reversed`, `write_tableau` | Traverse letters or support and call a text writer. Their main work is formatting and output. |
| `words` | Computes a storage size with integer division and a remainder check. This small helper sizes one input buffer; it is not a computational workload with an established batch need. |
| `tableau_bits_len`, `tableau_signs_len` | Validate a dimension and compute storage sizes using `words`. These small setup helpers do not supply the requested f32/f64 arithmetic workload. |
| `synthesis_bound`, `pauli_to_z_bound` | Compute integer capacity bounds after a dimension check. Although the formulas are fixed arithmetic, their role is buffer setup, not repeated numerical evaluation. No batch use or speed benefit is established. |
| `Pauli::new`, `Pauli::identity` | Check storage sizes and padding or fill caller storage. The work varies with the storage length. |
| `Tableau::new`, `Tableau::identity` | Validate a tableau, including an early-stop symplectic check, or fill identity storage. The work varies with the dimension. |
| `Pauli::n`, `Pauli::phase`, `Pauli::x`, `Pauli::z`, `Pauli::view`, `Pauli::set_phase` | Access or copy metadata and borrowed slices. There is no arithmetic kernel to batch. |
| `Pauli::letter`, `Pauli::set_letter` | Check an index and read or write a pair of packed bits. |
| `Tableau::n`, `Tableau::bits`, `Tableau::signs`, `Tableau::view`, `Tableau::row` | Access metadata or borrowed storage, with a row index check where needed. |
| `Letter::from_bits`, `Letter::bits` | Convert between a letter and two Boolean values. |
| `Phase::from_exponent`, `Phase::exponent`, `Phase::is_real`, `Phase::conj`, phase multiplication | Reduce or inspect a two-bit phase. These small representation operations do not provide the requested numerical workload. |
| `Gate::check`, `Gate::inverse` | Check indices or map an enum variant. Control flow depends on the gate variant. |
| `Display`, `Debug`, and other derived trait operations | Format values or perform representation operations. They provide no separate arithmetic batch candidate. |

## Scope and evidence

No function was selected. This review does not claim that integer SIMD is
useless. Packed bit operations may merit a separate task with integer lanes,
word layouts, and suitable tests. That would use different selection criteria.

No timing benchmark was run. These findings come from the current Rust source,
not from measured speed. No batch API, BatchError, kernel selector, or simd
feature is added by this result. The lane-equivalence and length-error criteria
apply only when functions are selected, so they have no instances here.

The candidate table supplies the reasons for the commit description. The
launcher creates the commit; this task does not write Git metadata.
