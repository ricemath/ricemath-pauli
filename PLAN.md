# PLAN: ricemath-pauli

Status 2026-12-01: all rows of release 0.1 are done. The owner publishes. Nothing is on crates.io yet
(`publish = false`). A row key is written here by its tail (the service adds the project prefix). Plan
source: the owner's `ricemathplan` directory (domains/quantum-information.md row QUANTUM-1, the first
project of the shelf `quantum`; 08-owner-decisions.md; 14-citations-and-validation.md).

## Scope of release 0.1

Pauli strings and Clifford tableaux of qubits, exact (bits and integers), on caller storage:

- Pauli strings of 1 to 16384 qubits on caller slices of `u64` words, phase `i^k` as an integer mod 4: the
  letters, the weight, the support, the product with its exact phase, the commutation test and the symplectic
  inner product (seed); the text form `+iXYZI`, parse and write.
- Clifford tableaux (the images of `X_j` and `Z_j`, `2n` rows of `2n` bits, and `2n` sign bits) on caller
  storage: the storage sizes, the identity, the rows and the symplectic check (seed); the text form; the gates
  H, S, S^dagger, X, Y, Z, CX, CZ, SWAP; a gate list; the conjugation of a Pauli string; the composition of two
  tableaux; the inverse.
- Clifford synthesis to a gate list by a stated elimination method with a proved bound of
  `(5 n^2 + 7 n) / 2` gates.
- A uniform random Clifford tableau from a caller's source of random words (no generator in the crate).

Owner rules: licence `MIT OR Apache-2.0`, copyright holder Kevin J. Rice; `no_std` with the default feature
`std`; no allocation; no unsafe code; `publish = false` until the owner publishes; no dependency on another
ricemath crate.

Adjustments to the recommended scope (2026-11-30):

1. No dependency at all, not even `libm`: the crate has no floating point. The owner rule "all transcendental
   math through `libm`" has nothing to act on here. Results are the same bits on every platform because they
   are integers.
2. No `Float` trait and no `f32`/`f64` twins of the fixtures: every value is exact, and each fixture row is
   compared by equality of its text form. There is no tolerance in this crate.
3. Qudits are later, not in 0.1 (the plan row names them; the sheet of the seed defers them). Their phase
   group is `Z_d` or `Z_2d` and their letters are pairs mod `d`: a type of its own, not a change of the qubit
   type.
4. The uniform random Clifford is in 0.1, written from the definition (a symplectic Gram-Schmidt process,
   design point D10), not the method of Bravyi and Maslov (2021), which was not read. The proof of
   uniformity is the count of the choices; the test is a chi-squared test over all 24 tableaux of 1 qubit and
   all 11520 of 2 qubits.
5. The synthesis is an elimination method of this plan (design point D9), not the canonical form of Aaronson
   and Gottesman (2004), which was not read. Its gate count is not optimal; the bound is proved in D9.
6. No independent stabilizer package is a validation route: Stim, Qiskit and other packages are not installed
   where the fixtures were made, and nothing was downloaded. Routes O (dense numpy matrices) and S (exact
   sympy) take that place (see below).
7. The maximum number of qubits is 16384 (design point D3), so every size and the synthesis bound fit in a
   32-bit `usize`.

Later, not in 0.1: qudits; the canonical form of Aaronson and Gottesman and shorter synthesis (for example
CX count bounds); the method of Bravyi and Maslov; stabilizer states and measurement (a simulator is not the
goal of the shelf); Pauli strings with allocation (`Vec` storage under `std` works with the generic storage
type already); a dense matrix of a Pauli string or a tableau (needs complex numbers); conversion to and
from other packages' text forms; the publication of the Python package (the local binding `python/ricemath_pauli/` is in the tree), calculator pages, other
languages, a comparison with Stim or Qiskit values (verify report), the platform matrix of the owner decision
of 2026-11-28 (a row of its own after 0.1).

## Design points

| # | Point |
|---|---|
| D1 | No floating point, no dependency, no dev-dependency. `no_std` without the default feature `std`; no allocation; `#![forbid(unsafe_code)]` through `[lints]`. |
| D2 | A Pauli string on `n` qubits is `i^k` ([`Phase`], `k` in `0..4`) times one letter for each qubit. The letter of qubit `q` is `(x_q, z_q)`: `(0,0)` I, `(1,0)` X, `(1,1)` Y, `(0,1)` Z. So `Y = i X Z` on each qubit and the operator of `(k, x, z)` is `i^(k + |x & z|) X^x Z^z` (`|v|`: the number of set bits). Hermitian strings have `k` = 0 or 2. Qubit 0 is the first letter of the text and the leftmost factor of the Kronecker product (the oracle matrices). |
| D3 | Storage. A Pauli string has two slices `x`, `z` of exactly `words(n) = ceil(n / 64)` words; qubit `q` is bit `q % 64` of word `q / 64`; the bits at or above `n` are 0 (checked by `Pauli::new`). The storage type `S` is generic (`&[u64]`, `&mut [u64]`, arrays, vectors) and the same for `x` and `z`. `MAX_QUBITS = 16384`: then `4 n words(n)` (tableau storage) and the synthesis bound `(5 n^2 + 7 n) / 2` fit in a 32-bit `usize`. |
| D4 | Products. For each qubit, `P(x1,z1) P(x2,z2) = i^(x1 z1 + x2 z2 + 2 z1 x2 - x3 z3) P(x3, z3)` with `x3 = x1 ^ x2`, `z3 = z1 ^ z2` (from `Z X = -X Z`). Summed over the words with `count_ones`: `k = ka + kb + |ax & az| + |bx & bz| + 2 |az & bx| - |x & z| mod 4` (wrapping `u32` sums; `2^32` is a multiple of 4). The symplectic inner product is `|ax & bz| + |az & bx| mod 2`; 0 means the strings commute. The conjugation of `P = (k, x, z)` by a Clifford `C` is `i^(k + |x & z|) prod_j C X_j^(x_j) C^dagger C Z_j^(z_j) C^dagger` in rising `j`, X before Z: the product of the tableau rows in that order. |
| D5 | A tableau of `n` qubits: row `j` is `C X_j C^dagger`, row `n + j` is `C Z_j C^dagger` (Hermitian, so a sign bit). `bits`: `2n` rows of `2 words(n)` words (x words, then z words); `signs`: `words(2n)` words. A `Tableau` value is always symplectic: `Tableau::new` checks `<row r, row s> = 1` exactly for `s = r + n`, `r < n`. The inverse: `M^-1 = Omega M^T Omega` for the bits, and the signs from one conjugation per row (module doc of `src/inverse.rs`). |
| D6 | Gates. Applying a gate `G` to the tableau of `C` gives the tableau of `G C` (the gate runs after `C`); each row is conjugated by `G`, a column operation on qubit `q` (or `a`, `b`) of every row. A gate list is in time order. The update rules of the 9 gates are in the module docs of `src/single.rs` and `src/two.rs`; the generator checked them against dense matrices (`tools/oracle/model.py` `apply_gate` and `dense.py`). `Gate` is a `#[non_exhaustive]` enum with `check(n)` and `inverse()`. |
| D7 | `Error` (one `#[non_exhaustive]` enum, `Display`, `core::error::Error`): `InvalidInput { name, reason }`, `SizeMismatch { name, expected, found }`, `NotSymplectic`, `Parse { position, reason }`, `BufferTooSmall { needed, found }`. Every function checks all inputs first and writes no output before the checks pass. A function that fails later (only `random_clifford`, design point D10) leaves its output as the identity. |
| D8 | Text forms. A Pauli string: a sign `+`, `-`, `+i`, `-i` (write; parse also accepts `i` and no sign) and one upper-case letter of `IXYZ` for each qubit, qubit 0 first: `+iXYZI`. A tableau: its `2n` rows separated by `,`, each with sign `+` or `-` (`+Z,+X` is H). No spaces. |
| D9 | Synthesis by elimination. For `j = 0 .. n-1`: (a) make row `j` all-X letters on qubits `>= j` (Z by H, Y by S), clear all but the lowest X qubit `p` by `CX(p, k)`, move it to `j` by `SWAP(j, p)`; (b) make the letters of row `n + j` on qubits `> j` Z (X by H, Y by S then H), clear them by `CX(k, j)`, and turn a Y at `j` into Z by H S H; (c) fix the signs by X, Y, Z. With `e_1 .. e_m` the gates of the elimination, the result is `e_m^-1 .. e_1^-1` reversed into time order. Bound: step `j` uses at most `(n-j) + (n-j-1) + 1 + 3 (n-j-1) + 3 = 5 (n-j)` gates and (c) at most `n`, so `m <= 5 n (n+1) / 2 + n = (5 n^2 + 7 n) / 2`. The generator ran this method (route M) on every valid tableau of the fixtures up to 65 qubits: largest counts 5 (n=1, bound 6), 15 (2, 17), 26 (3, 33), 41 (4, 54), 78 (6, 111), 158 (10, 285), 3739 (64, 10464), 4036 (65, 10790). |
| D10 | Uniform random Clifford, written from the definition. The rows are drawn in the order `X_0, Z_0, X_1, ...`: row `X_j` uniform among the nonzero vectors of the symplectic complement of the rows drawn before, row `Z_j` uniform in that complement with `<X_j, Z_j> = 1`, by the projection `v' = v + sum_i (<v, Z_i> X_i + <v, X_i> Z_i)` of a uniform vector `v` and redraws; then `2n` uniform sign bits. Each symplectic basis comes from exactly one sequence of choices, and the number of sequences is `prod_j (4^(n-j) - 1) 4^(n-j) / 2 = |Sp(2n, 2)|`, so the result is uniform over the `|Sp(2n, 2)| 4^n` tableaux. The order of the `rng()` calls is fixed in the module doc, so a seed gives the same tableau on every platform. At most 1000 draws for one row. |
| D11 | One public module per row (`text`, `tableau_text`, `single`, `two`, `circuit`, `compose`, `inverse`, `synthesis`, `random`), declared in the seed. A stub holds only its doc (row, signatures, spec names, method). Only the seed items are re-exported at the crate root now; the report row adds the other re-exports, so no function row edits `src/lib.rs`. `tests/common/mod.rs` switches off `dead_code` for itself only. |

## Sources and validation routes

No source text was read in the seed session, and nothing was downloaded: the formulas are the stabilizer
formalism and the symplectic representation of the Pauli group as the textbooks give them, and the methods of
D9 and D10 were written for this plan. Each spec cites Aaronson and Gottesman (2004) and, for the random
Clifford, Bravyi and Maslov (2021) and Koenig and Smolin (2014) with `read: none` and no locator. No code of
Stim or another stabilizer package was read or copied.

| Route | What | Where |
|---|---|---|
| O | Dense complex matrices in numpy (`tools/oracle/dense.py`), up to 4 qubits: the product and commutation of Pauli matrices, the conjugation table of the unitary of each circuit (gates as matrices), `U_b U_a`, `U^dagger`, `U P U^dagger`, each decomposed back into a phase and a Pauli string | `route` column `O` |
| S | Exact sympy: the 1-qubit product table applied qubit by qubit (Pauli products of every length), exact matrices for 1 and 2 qubits (products; the tableaux of all 24 one-qubit Cliffords and the first 60 two-qubit ones; `M Omega M^T = Omega` for the bit-changed rows) | `route` column `S` |
| M | The GF(2) model `tools/oracle/model.py` (Python, written for this plan). It must agree with O and S on every row where they exist; it is the only route for more than 4 qubits | `route` column `M` |
| P | Properties: group laws of Pauli products, the commutation sign, the group orders 24 and 11520, identity and inverse laws, rebuild of the synthesis, uniformity | `tests/common/`, the test files |

The generator stops when two routes differ. Every value is exact: a test compares text forms. A validation
route never calls the code under test. There is no independent stabilizer package route in this seed.

Hard cases in the fixtures: strings of 63, 64, 65, 127, 128, 129 and 1000 qubits (word boundaries; the
phase of 1000 Y letters); tableaux of 64, 65 and 129 qubits; all 11520 two-qubit tableaux; 144 bit changes of
valid tableaux (132 not symplectic, 12 still symplectic); bad gates (an index at `n`, two equal qubits, an
index of `2^40`); 31 bad texts.

## Fixture rule for the rows

The rows of 0.1 may NOT change a fixture, the generator or `tests/common/`. The values are exact, so a row
either reproduces a fixture row or it is wrong. If a row finds a fixture row that it believes is wrong, the
author does not change the fixture and writes in the commit message: the function, the fixture row (file and
the whole line), the result of the code, and why the author believes the fixture is wrong. The owner then
decides on a new generator run.

## Rows

| Row (key tail) | Content | Depends on |
|---|---|---|
| seed | Shared API, `pauli`, `tableau`, `gate`, oracle, fixtures, stubs, specs, gate | - |
| PAULI-TEXT | `text`: `parse_pauli`, `write_pauli`, `Display` of `Pauli` | - |
| TABLEAU-TEXT | `tableau_text`: `parse_tableau`, `write_tableau`, `Display` of `Tableau` | - |
| SINGLE-QUBIT-GATES | `single`: H, S, S^dagger, X, Y, Z | - |
| TWO-QUBIT-GATES | `two`: CX, CZ, SWAP | - |
| CONJUGATE-AND-COMPOSE | `compose`: `conjugate`, `compose` | - |
| RANDOM-CLIFFORD | `random`: `random_clifford` | - |
| CIRCUIT | `circuit`: `apply_gate`, `apply_circuit` | single, two |
| INVERSE | `inverse`: `inverse` | - |
| SYNTHESIS | `synthesis`: `synthesis_bound`, `synthesize` | circuit |
| ROOT-RE-EXPORTS-AND-VALIDATION-REPORT | Root re-exports, `examples/validation_report.rs`, `docs/validation-report.json`, gate step | all rows above |
| RELEASE-0-1-DRY-RUN | README table, CHANGELOG, PLAN status, version 0.1.0, `docs/release-checklist-0.1.md` (the owner publishes) | report row |
| C-LIBRARY-1 to -7 | C library `capi/`: C functions for all 30 root functions on caller storage, error details, generated header, C test, fixture replay through C, thread test, docs/c-api.md | RELEASE-0-1-DRY-RUN |
| PAULI-WASM-1 to -5 | WebAssembly `wasm/`: module with a C ABI, JavaScript wrapper, gate step with types check and fixture replay, docs/wasm.md and Node example | C-LIBRARY-1 to -7 |
| PAULI-PYTHON-1 to -4 | Python `python/ricemath_pauli/`: ctypes package over the C library, fixture replay, thread test, docs/python.md and checked example | C-LIBRARY-1 to -7 |

Each function row edits only its own module file and spec file and creates its own test file, so the seven rows
without a dependency run in parallel without conflicts.

## Not measured or not done in the seed

- No comparison with Stim, Qiskit or another stabilizer package (not installed, nothing downloaded).
- The method of D9 is checked by the generator (route M) on every valid tableau up to 65 qubits; the tableaux
  of 129 qubits are not synthesized by the generator (time). The Rust rows check the rebuild on all rows.
- Speed is not measured. `is_symplectic` and `Tableau::new` cost `O(n^2 words(n))`; a caller with a known
  valid tableau pays this once.
- The no_std build for `thumbv7em-none-eabihf` is a SKIPPED line in the gate when the target is not
  installed. `cargo test --no-default-features` runs the no_std mode on the host.
- The MSRV (1.85) is declared and kept by clippy's `incompatible_msrv` lint; no 1.85 toolchain build.
- No CI workflow file: adding one is an owner step.
