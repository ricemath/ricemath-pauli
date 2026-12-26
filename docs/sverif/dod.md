SVERIF definitions of done, written from the inputs only, 2026-12-06, base 6e1d32a

## Input limits

Read: AGENTS.md, PLAN.md, PROVENANCE.md, the 22 files of spec/ (header fields only: module, status, functions,
range_note, citations), the `pub use` and `pub mod` lines of src/lib.rs, the `pub fn` lines of the modules, the
`#define` and prototype lines of capi/include/ricemath_pauli.h, the exported names of wasm/js, go/ and
python/ricemath_pauli/. Not read: function bodies, tests, fixtures, oracle sources.

SKIPPED: upstream sources. No copy of Stim (Apache-2.0), of Aaronson and Gottesman (2004), of Bravyi and Maslov
(2021) or of Koenig and Smolin (2014) is in the repository or was fetched (no download tried; PROVENANCE.md
says `read: none`). The upstream names below come from PLAN.md and the spec citations. Route X (upstream
values) is therefore not available: PLAN.md states that no independent stabilizer package is a route. Every
check of "agrees with upstream" is replaced by route O (dense numpy), S (sympy) or M (the GF(2) model).
The crate has no floating point (PLAN.md adjustment 2): D2 to D4 compare exact text forms, tolerance is 0, and
there is no f32 or f64 twin. Statements about f32 or f64 are checked as "not applicable, no float in the API".

Checks use these short names. FRESH: SVERIF-2 draws new points with the oracle generators of tools/oracle
(seeds not used by the fixtures) and compares the text form by equality. GATE: `bash tools/gate.sh`, last
line `GATE GREEN`. READ: SVERIF-2 reads the named file and answers yes or no.

## Statements

### D1 Scope complete

| Id | Statement | Input | Check |
|---|---|---|---|
| D1.1 | The crate root re-exports the 30 root functions: apply_circuit, apply_gate, compose, conjugate, inverse, commutes, product, support, symplectic_inner_product, weight, words, random_clifford, apply_h, apply_s, apply_s_dag, apply_x, apply_y, apply_z, synthesis_bound, synthesize, is_symplectic, tableau_bits_len, tableau_signs_len, parse_tableau, write_tableau, parse_pauli, write_pauli, apply_cx, apply_cz, apply_swap | PLAN.md scope; C-LIBRARY row "all 30 root functions"; src/lib.rs `pub use` | `grep -n 'pub use' src/lib.rs`; each name is found |
| D1.2 | The crate root re-exports the types Error, Gate, Letter, Pauli, Support, Phase, Tableau and the constant MAX_QUBITS = 16384 | PLAN.md D2, D3, D5, D7 | `grep -n 'pub use' src/lib.rs`; `MAX_QUBITS` value read in src/pauli.rs |
| D1.3 | `Gate` is `#[non_exhaustive]` with the 9 gates H, S, S_dag, X, Y, Z, CX, CZ, SWAP, and has `check(n)` and `inverse()` | PLAN.md D6 | READ src/gate.rs with `grep -n 'non_exhaustive\|fn check\|fn inverse'` |
| D1.4 | `Error` is `#[non_exhaustive]` with exactly 5 variants InvalidInput, SizeMismatch, NotSymplectic, Parse, BufferTooSmall, and implements Display and `core::error::Error` | PLAN.md D7 | READ src/error.rs variant lines; `cargo doc` lists the impls |
| D1.5 | Modules text, tableau_text, single, two, circuit, compose, inverse, synthesis, random, pauli, tableau, gate are public | PLAN.md D11 | `grep -n '^pub mod' src/lib.rs` |
| D1.6 | Extra public functions named by a spec with `status: implemented` exist in their module: apply_sqrt_x, apply_sqrt_x_dag, apply_sqrt_y, apply_sqrt_y_dag (single); apply_cy, apply_iswap, apply_iswap_dag, apply_sqrt_xx, apply_sqrt_xx_dag, apply_sqrt_yy, apply_sqrt_yy_dag, apply_sqrt_zz, apply_sqrt_zz_dag (two) | spec/sqrt_gates.yaml, two_more_gates.yaml, sqrt_pp_gates.yaml `functions` | `grep -n 'pub fn apply_' src/single.rs src/two.rs` |
| D1.7 | Also present: invert_circuit, cancel_inverse_pairs, propagate_pauli, propagate_pauli_back (circuit); conjugate_inverse (inverse); random_pauli, random_pauli_nonidentity (random); pauli_to_z_bound, pauli_to_z_circuit (synthesis); parse_pauli_sparse, write_pauli_sparse, parse_pauli_reversed, write_pauli_reversed (text) | spec/circuit_ops, propagate, conjugate_inverse, random_pauli, pauli_to_z, sparse_text, reversed_text `functions` | `grep -n 'pub fn' src/circuit.rs src/inverse.rs src/random.rs src/synthesis.rs src/text.rs` |
| D1.8 | These spec-named functions are in no PLAN.md scope list and no "later" list (PLAN.md was not extended): the 4 sqrt gates, the 9 two-qubit additions, the circuit_ops, propagate, conjugate_inverse, random_pauli, pauli_to_z, sparse and reversed text functions. Finding class: doc finding (PLAN.md out of date), not a code finding | PLAN.md scope vs spec/ | READ PLAN.md: the names are absent; record each as a doc finding |
| D1.9 | Upstream public functions of Stim's Pauli string and tableau modules (Stim, reference named by PLAN.md) are classified: in scope = product, commutes, weight, conjugation of a Pauli string (`tableau(P)`), compose, inverse, random Clifford (`random`), text parse and write; excluded with the PLAN.md reason = stabilizer states and measurement ("a simulator is not the goal"), dense matrices ("needs complex numbers"), conversion to other packages' text forms, qudits, canonical forms and shorter synthesis, the Bravyi-Maslov method. Upstream source not available: the list is by name from PLAN.md only | PLAN.md "Later, not in 0.1" | READ: each excluded item is a sentence of PLAN.md "Later, not in 0.1" |
| D1.10 | Qudit support is absent and is named in PLAN.md as later (adjustment 3). The catalog scope "qubits and qudits" is not met by 0.1; SVERIF-2 reports this as a scope note, not as a defect | catalog row QUANTUM-1 (in the task text); PLAN.md adjustment 3 | READ: no `qudit` type in `grep -rn 'qudit' src/` except docs |
| D1.11 | The crate has 0 occurrences of `todo!`, `unimplemented!` and `unreachable!("stub` in src/ | task D1 | `grep -rn 'todo!\|unimplemented!' src/` prints nothing |
| D1.12 | No spec file has `status: planned`; all 22 have `status: implemented` | task D1 | `grep -L 'status: implemented' spec/*.yaml` prints nothing |
| D1.13 | The size functions: words(n) = ceil(n/64); tableau_bits_len(n) = 2n * 2 words(n); tableau_signs_len(n) = words(2n); synthesis_bound(n) = (5n^2 + 7n)/2 | PLAN.md D3, D5, D9 | FRESH: n in 1, 2, 63, 64, 65, 127, 128, 129, 1000, 16384 against Python integer formulas |
| D1.14 | The Cargo package is named `ricemath-pauli`, has `publish = false`, licence `MIT OR Apache-2.0`, no dependency and no dev-dependency, and `forbid(unsafe_code)` | PLAN.md owner rules, D1 | `grep -n 'name\|publish\|license\|\[dependencies\]\|\[dev-dependencies\]' Cargo.toml` |
| D1.15 | The default feature `std` exists; `cargo build --no-default-features` and `cargo test --no-default-features` pass | PLAN.md D1 | run both commands, exit 0 |

### D2 Formula correct (exact, tolerance 0)

| Id | Statement | Input | Check |
|---|---|---|---|
| D2.1 | The Pauli letter map is (x,z): (0,0) I, (1,0) X, (1,1) Y, (0,1) Z; qubit q is bit q%64 of word q/64 | PLAN.md D2, D3 | FRESH: random strings of 1 to 200 qubits from the oracle; letters via `Pauli::letter` equal the oracle letters |
| D2.2 | product(a, b) gives the phase `ka + kb + \|ax&az\| + \|bx&bz\| + 2\|az&bx\| - \|x&z\|` mod 4 and bits x = ax^bx, z = az^bz | PLAN.md D4 | FRESH: products of random strings of 1 to 4 qubits against dense numpy matrices (route O), 5 to 300 qubits against the GF(2) model (route M) |
| D2.3 | product is associative: (a b) c = a (b c), for random triples | PLAN.md D4 (group law) | FRESH property, 1000 triples of 1 to 130 qubits |
| D2.4 | commutes(a, b) is true exactly when the symplectic inner product `\|ax&bz\| + \|az&bx\|` mod 2 is 0, and equals product(a,b) = product(b,a) | PLAN.md D4 | FRESH: 1 to 4 qubits dense commutator zero test; larger by property |
| D2.5 | weight(p) is the number of non-I letters; support(p) lists those qubits in rising order | spec/pauli_basics.yaml | FRESH: random strings of 1 to 1000 qubits against letters of the oracle |
| D2.6 | The operator of (k, x, z) is `i^(k + \|x&z\|) X^x Z^z`; a string of m letters Y and phase 0 is `i^m` times the X/Z form | PLAN.md D2 | FRESH: dense matrix of 1 to 4 qubits (route O) equals the oracle matrix of the text |
| D2.7 | Each of the 9 gates updates a tableau to the tableau of `G C` (gate after C), on every row | PLAN.md D6 | FRESH: random tableaux of 1 to 4 qubits, all 9 gates on all qubit choices, against dense unitary conjugation (route O) |
| D2.8 | The H, S, S_dag, X, Y, Z, CX, CZ, SWAP images are as dense matrices give: H: X<->Z; S: X->Y, Z->Z; X, Y, Z only change signs; CX: X_c->X_c X_t, Z_t->Z_c Z_t; CZ: X_a->X_a Z_b; SWAP exchanges the qubits | PLAN.md D6; textbook formalism (no source read) | FRESH: the identity tableau after each gate on 2 qubits, text compared with oracle text |
| D2.9 | conjugate(t, p) = `i^(k+\|x&z\|) prod_j C X_j^x_j C^dagger C Z_j^z_j C^dagger` in rising j, X before Z | PLAN.md D4 | FRESH: 1 to 4 qubits dense `U P U^dagger`, up to 129 qubits against model M |
| D2.10 | conjugate(t, P Q) = conjugate(t, P) conjugate(t, Q) (homomorphism), conjugate preserves commutation | PLAN.md D4 | FRESH property |
| D2.11 | compose(first, second) is the tableau of `second after first`; its conjugation of P equals conjugate(second, conjugate(first, P)) | PLAN.md D5, D6; spec/compose.yaml | FRESH: pairs of 1 to 4 qubits (route O), 6, 10, 65, 129 (route M) |
| D2.12 | inverse(t) = M^-1 with bits `Omega M^T Omega` and signs from one conjugation per row; compose(t, inverse(t)) and compose(inverse(t), t) are the identity | PLAN.md D5 | FRESH: random tableaux of 1 to 130 qubits |
| D2.13 | conjugate_inverse(t, p) equals conjugate(inverse(t), p) without building the inverse | spec/conjugate_inverse.yaml | FRESH: 1 to 65 qubits |
| D2.14 | apply_circuit(t, gates) equals applying each gate in time order; invert_circuit gives the reversed list of inverse gates; the list followed by its inverse leaves the tableau unchanged | PLAN.md D6; spec/circuit.yaml, circuit_ops.yaml | FRESH: random lists of up to 40 gates on 1 to 65 qubits |
| D2.15 | cancel_inverse_pairs removes only adjacent inverse pairs (and pairs separated by gates on disjoint qubits) and returns the new length; the circuit action does not change | spec/circuit_ops.yaml range_note | FRESH property: tableau from the list before and after are equal |
| D2.16 | propagate_pauli(gates, p) equals conjugate(tableau of gates, p); propagate_pauli_back equals conjugation by the inverse | spec/propagate.yaml | FRESH: random circuits on 2 to 6 qubits and at 64, 65 |
| D2.17 | synthesize(t) writes a gate list of length at most synthesis_bound(n) whose tableau, applied to the identity, is exactly t (rebuild) | PLAN.md D9 | FRESH: random valid tableaux of 1 to 40 qubits (and one of 129 if time allows) rebuild equal |
| D2.18 | The synthesis count of every checked tableau is at most `(5n^2 + 7n)/2`; the first bounds are 6, 17, 33, 54 for n = 1 to 4 | PLAN.md D9 | FRESH counts; bound values by formula |
| D2.19 | pauli_to_z_circuit(p) writes a gate list whose conjugation turns p into a single-letter Z string (or the stated target); length at most pauli_to_z_bound(n) | spec/pauli_to_z.yaml | FRESH: 1 to 65 qubits, apply the list with propagate_pauli and compare to the oracle's target text |
| D2.20 | random_clifford(out, rng) returns a valid symplectic tableau for every n tried and uses the rng calls in the order the module doc fixes (same seed, same tableau) | PLAN.md D10 | FRESH: 200 draws of 1 to 130 qubits pass is_symplectic; two runs with one seed are equal |
| D2.21 | The 11520 two-qubit and 24 one-qubit tableaux are all reached by random_clifford: chi-squared test of 24 cells (1 qubit) and 11520 cells (2 qubits) accepted at p > 0.001 | PLAN.md adjustment 4 | FRESH: new seed, sample size 20 times the cells, chi-squared computed by SVERIF-2 script |
| D2.22 | The count of tableaux of n qubits is `|Sp(2n,2)| 4^n`; 24 for n = 1 and 11520 for n = 2 | PLAN.md D10 | FRESH: formula `prod (4^i - 1) 4^i` in Python for i = 1..n times `2^(2n)` (compare 24 and 11520) |
| D2.23 | is_symplectic(n, bits) is true exactly when `<row r, row n+r> = 1` and all other pairs of rows have inner product 0, i.e. `M Omega M^T = Omega` | PLAN.md D5 | FRESH: valid tableaux true; single-bit changes of valid tableaux match the sympy decision (route S) |
| D2.24 | parse_pauli accepts signs `+`, `-`, `+i`, `-i`, `i` and no sign, and the letters I, X, Y, Z; write_pauli writes `+`, `-`, `+i`, `-i` and the letters, qubit 0 first | PLAN.md D8 | FRESH: round trip on 500 random strings; each of the 4 sign forms parsed to the same phase as the oracle |
| D2.25 | parse_tableau(write_tableau(t)) = t; write form is 2n comma-separated rows with `+` or `-` and no spaces; `+Z,+X` parses to H | PLAN.md D8 | FRESH: 100 random tableaux of 1 to 70 qubits; the 1-qubit example |
| D2.26 | Sparse and reversed text forms round trip: parse_x(write_x(p)) = p; reversed text lists qubit n-1 first and equals the plain text reversed in letters | spec/sparse_text.yaml, reversed_text.yaml | FRESH: 300 strings of 1 to 200 qubits |
| D2.27 | The sqrt gates satisfy apply_sqrt_x twice = apply_x, sqrt_x then sqrt_x_dag = identity; likewise sqrt_y; the sqrt_xx, sqrt_yy, sqrt_zz and their duals, cy, iswap, iswap_dag follow the dense matrices | spec/sqrt_gates.yaml, sqrt_pp_gates.yaml, two_more_gates.yaml | FRESH: dense numpy for 2 qubits, all qubit orders |
| D2.28 | Every function result is checked by exact text equality with tolerance 0; statistical acceptance (chi-squared limits in tests/random.rs and tests/random_pauli.rs) is separate and uses stated f64 thresholds | PLAN.md adjustment 2 | READ: `grep -rn 'tol\|epsilon\|abs_diff' tests/ src/` has no float compare |
| D2.29 | No f32 or f64 twin exists, so the f32 rule (D45) is not applicable | PLAN.md adjustment 2 | `grep -rn 'f32\|f64' src/` prints nothing outside comments |

### D3 Edges

| Id | Statement | Input | Check |
|---|---|---|---|
| D3.1 | Pauli strings of n = 1 and n = 16384 qubits work; n = 0 and n = 16385 give InvalidInput | PLAN.md D3; range_note of pauli_basics | FRESH: call each |
| D3.2 | Word boundaries 63, 64, 65, 127, 128, 129 qubits: product, commutes, weight, support, parse and write agree with model M | PLAN.md hard cases | FRESH: new strings at each size |
| D3.3 | Bits at or above n in a Pauli string make `Pauli::new` fail with InvalidInput | PLAN.md D3 | FRESH: set bit n of x, then of z |
| D3.4 | A slice with other than words(n) words gives SizeMismatch or InvalidInput, never a panic | PLAN.md D3, D7 | FRESH: slices of length words(n) +- 1, 0 |
| D3.5 | product, commutes and symplectic_inner_product of strings of different n return SizeMismatch | spec/pauli_product.yaml | FRESH |
| D3.6 | All-Y strings of 1, 63, 64, 65, 1000 qubits give the right phase in product (the phase of 1000 letters Y) | PLAN.md hard cases | FRESH: Y^n times Y^n is the identity with phase 0 |
| D3.7 | Each of the 9 gates called with a qubit index q >= n gives InvalidInput and leaves the tableau unchanged (bytewise) | PLAN.md D7; range_note of single_qubit_gates | FRESH: q = n, n+1, 2^40, usize::MAX |
| D3.8 | CX, CZ, SWAP, CY, ISWAP, ISWAP_dag, SQRT_xx, yy, zz and duals with equal indices, or an index at n, give InvalidInput and leave the tableau unchanged | spec/two_qubit_gates.yaml, two_more_gates.yaml, sqrt_pp_gates.yaml | FRESH: a = b, a = n, b = 2^40 |
| D3.9 | apply_circuit with one bad gate in the middle checks all gates first and changes nothing (no partial write) | PLAN.md D7 | FRESH: a list with a bad gate at the end; tableau bytes unchanged |
| D3.10 | Every function except random_clifford and random_pauli_nonidentity checks all inputs before any write: on every error return, the output buffers are bytewise unchanged | PLAN.md D7 | FRESH: for each fallible function, one failing call per error variant, compare buffers before and after |
| D3.11 | random_clifford and random_pauli_nonidentity may leave a partial output while they run; on their error the output is the identity (Clifford) or the identity Pauli with phase 0 (nonidentity) | PLAN.md D7, D10 | FRESH: an rng that returns 0 forever gives InvalidInput after 1000 candidates (2000 word calls at n=2) and the identity |
| D3.12 | random_pauli_nonidentity with an rng that returns 0 gives InvalidInput after 1000 draws and an identity output | spec/random_pauli.yaml | FRESH |
| D3.13 | random_clifford with rng words of all ones and of alternating bits gives a valid tableau or the stated error, never a panic | PLAN.md D10 | FRESH |
| D3.14 | Error variant InvalidInput is reachable from a public call (n = 0, bad gate) | PLAN.md D7 | FRESH |
| D3.15 | Error variant SizeMismatch is reachable (compose of 2 and 3 qubits) | spec/compose.yaml | FRESH |
| D3.16 | Error variant NotSymplectic is reachable (parse_tableau of a non-symplectic text, Tableau::new of a bad bit change) | spec/tableau_text.yaml | FRESH |
| D3.17 | Error variant Parse is reachable and carries the byte position of the first bad byte (a bad letter at position p gives position p) | spec/pauli_text.yaml | FRESH: strings with a bad byte at positions 0, 1, last |
| D3.18 | Error variant BufferTooSmall is reachable (x or z with fewer than words(n) words; synthesize gates shorter than the bound) with the `needed` and `found` fields set; a short fmt::Write sink returns fmt::Error, not Error::BufferTooSmall | spec/pauli_text.yaml, synthesis.yaml | FRESH |
| D3.19 | parse_pauli_sparse checks n range, then Parse at the first bad byte, then BufferTooSmall; parse_pauli_reversed checks grammar (Parse) before the derived n; errors write no word | spec/sparse_text.yaml, reversed_text.yaml | FRESH: a string that is both too long and bad reports the first stated error |
| D3.20 | Texts with spaces, lower-case letters, an empty string, a sign alone, a doubled sign, or a tableau with a missing row are refused with Parse | PLAN.md D8 (no spaces) | FRESH: 30 new bad texts |
| D3.21 | A tableau parse of 2n rows with the wrong number of letters in a row is Parse (not NotSymplectic) | PLAN.md D8 | FRESH |
| D3.22 | synthesize with a work tableau of another n gives SizeMismatch; synthesize of the identity gives an empty or minimal list that rebuilds the identity | spec/synthesis.yaml | FRESH |
| D3.23 | Tableaux of 64, 65 and 129 qubits: compose, inverse, conjugate and synthesize (up to 65) work; storage sizes do not overflow a 32-bit usize at n = 16384 | PLAN.md D3 | FRESH; arithmetic check `4 n words(n)` and bound under 2^32 |
| D3.24 | Gate indices of 2^40 do not wrap or panic on a 32-bit target | PLAN.md hard cases (bad gates) | FRESH: run the bad-gate check; `cargo test --target i686` where installed, else SKIPPED stated |
| D3.25 | Empty gate lists work in apply_circuit, invert_circuit, cancel_inverse_pairs, propagate_pauli | spec/circuit_ops.yaml range_note | FRESH |
| D3.26 | Float inputs (0, negative, NaN, infinity, subnormal, largest finite): not applicable, the API has no float parameter | PLAN.md adjustment 2 | `grep -rn 'f32\|f64' src/` prints nothing outside comments |

### D4 Properties

| Id | Statement | Input | Check |
|---|---|---|---|
| D4.1 | Pauli products form a group up to the phase: identity, inverse (P times P is the identity with phase in {0, 2}-related by Hermiticity), associativity | PLAN.md D4; PLAN.md route P | FRESH property |
| D4.2 | Hermitian strings (phase exponent k even, independent of the Y count; +Y is Hermitian) square to the identity with phase 0; product of two commuting Hermitian strings is Hermitian | PLAN.md D2 | FRESH property |
| D4.3 | Symplectic inner product is symmetric, bilinear over GF(2), and zero for a string with itself | PLAN.md D4 | FRESH property |
| D4.4 | For anticommuting a, b: product(a,b) and product(b,a) differ by phase 2 (a sign) | PLAN.md D4 (`Z X = -X Z`) | FRESH property |
| D4.5 | Every tableau reached by gates, compose, inverse, random_clifford or parse is symplectic | PLAN.md D5 | FRESH property: is_symplectic after each operation |
| D4.6 | Gate identities: H H = I, S S = Z, S S_dag = I, X X = I, CX CX = I, CZ CZ = I, SWAP SWAP = I, SWAP = CX(a,b) CX(b,a) CX(a,b), CZ = H_b CX(a,b) H_b, H Z H = X | PLAN.md D6; textbooks | FRESH: apply gate sequences to random tableaux, compare text |
| D4.7 | Gate.inverse() gives a gate that undoes it: apply_gate(g) then apply_gate(g.inverse()) is the identity map | PLAN.md D6 | FRESH: all 9 gates, random tableaux |
| D4.8 | compose is associative: compose(compose(a,b),c) = compose(a,compose(b,c)); the identity tableau is a two-sided unit | PLAN.md D5 | FRESH property, 1 to 65 qubits |
| D4.9 | inverse(inverse(t)) = t; inverse(compose(a,b)) = compose(inverse(b), inverse(a)) | PLAN.md D5 | FRESH property |
| D4.10 | The Clifford group of 1 qubit has 24 tableaux and of 2 qubits 11520; closure: composition of any two of the 24 is one of the 24 | PLAN.md route P | FRESH: enumerate by closure from H and S; count 24; from H, S, CX 2-qubit count 11520 |
| D4.11 | Synthesis round trip: for random valid t, apply_circuit(identity, synthesize(t)) = t; and inverse circuit rebuilds inverse(t) | PLAN.md D9 | FRESH property |
| D4.12 | Synthesis length bound is increasing in n and equals `(5n^2 + 7n)/2` as an integer for every n (5n^2 + 7n is always even) | PLAN.md D9 | FRESH: n 1 to 16384, integer check |
| D4.13 | Conjugation of a string by one gate changes only the letters at the gate's qubits (q, or a and b) | PLAN.md D6 | FRESH: random strings, one gate each |
| D4.14 | Text round trips: parse(write(p)) = p for Pauli strings of every size 1 to 1000, parse(write(t)) = t for tableaux; write(parse(s)) is the normal form of s | PLAN.md D8 | FRESH |
| D4.15 | Same seed gives the same random tableau on a 32-bit and a 64-bit target (integers only, no platform dependence) | PLAN.md adjustment 1, D10 | FRESH: two runs; the i686 run is SKIPPED if the target is absent |
| D4.16 | Uniformity: each row choice has the stated count, so every tableau has probability `1/(|Sp(2n,2)| 4^n)` | PLAN.md D10 | covered by D2.21; READ the module doc of src/random.rs for the count argument |

### D5 Bindings agree

Surfaces present on the base: C (capi/, header capi/include/ricemath_pauli.h), wasm (wasm/, wasm/js/pauli.js,
pauli.d.ts), Go pure (go/), Go cgo (go/cgo/paulicgo.go, 22 exported functions), Python ctypes
(python/ricemath_pauli/). pyo3 and SIMD are not on the base: not a finding.

| Id | Statement | Input | Check |
|---|---|---|---|
| D5.1 | C: the header declares a function for each root function of D1.1, named `rm_pauli_<name>` (words, tableau_bits_len, tableau_signs_len, synthesis_bound, is_symplectic, weight, support, product, symplectic_inner_product, commutes, apply_h, apply_s, apply_s_dag, apply_x, apply_y, apply_z, apply_cx, apply_cz, apply_swap, apply_gate, apply_circuit, conjugate, compose, inverse, random_clifford, synthesize, parse_pauli, write_pauli, parse_tableau, write_tableau) | PLAN.md row C-LIBRARY | `grep -c 'rm_pauli_' capi/include/ricemath_pauli.h`; each name found |
| D5.2 | C: the extra functions sqrt_x, sqrt_x_dag, sqrt_y, sqrt_y_dag, conjugate_inverse, random_pauli, random_pauli_nonidentity, cy, iswap, iswap_dag, sqrt_xx, sqrt_xx_dag, sqrt_yy and the rest of the sqrt_pp family are declared or listed as missing (finding) | D1.6, D1.7 | READ header; list each missing name |
| D5.3 | C: invert_circuit, cancel_inverse_pairs, propagate_pauli, propagate_pauli_back, pauli_to_z_bound, pauli_to_z_circuit, parse and write of sparse and reversed text are declared or listed as missing (finding) | D1.7 | READ header |
| D5.4 | C: status codes OK 0, INVALID_INPUT 1, SIZE_MISMATCH 2, NOT_SYMPLECTIC 3, PARSE 4, BUFFER_TOO_SMALL 5, NULL_POINTER 6, PANIC 7, UNKNOWN_ERROR 8: each of the 5 Rust variants maps to its code; `rm_pauli_error_kind` and `rm_pauli_error_kind_name` agree | header `#define` lines | FRESH: a failing call per variant through the C test harness |
| D5.5 | C: the detail struct fields (EXPECTED, FOUND, INDEX, EXPECTED_VALUE, FOUND_VALUE flags) match the Rust error fields (name, reason, expected, found, position, needed) | header `RM_PAULI_DETAIL_*` | FRESH: SizeMismatch and BufferTooSmall details equal Rust values |
| D5.6 | C: a null pointer argument gives RM_PAULI_NULL_POINTER and never a crash; a Rust panic gives RM_PAULI_PANIC | header codes | FRESH: call each function with a null argument |
| D5.7 | C: letter, gate and MAX_QUBITS constants equal the Rust values (I 0, X 1, Y 2, Z 3; gates H 0 to SWAP 8; 16384) | header `#define` lines | READ against src/pauli.rs, src/gate.rs |
| D5.8 | C: the capi crate replays every row of tests/fixtures/*.tsv with equal text | PLAN.md row C-LIBRARY-5 | run the capi replay test; exit 0 |
| D5.9 | C: random_clifford through the rng callback gives the same tableau as Rust for the same rng sequence | header `rm_pauli_rng` | FRESH: one fixed word list in both |
| D5.10 | wasm: wasm/js/pauli.js exports a wrapper for each function the C library has; pauli.d.ts declares the same names | PLAN.md row PAULI-WASM | `grep -n 'export' wasm/js/pauli.js wasm/js/pauli.d.ts`; compare to D5.1 |
| D5.11 | wasm: STATUS in pauli.js has the 9 codes of D5.4 with the same numbers, and the thrown error carries status, code, input and reason | wasm/js/pauli.js lines 1 to 12 | READ; FRESH: a failing call per variant under Node |
| D5.12 | wasm: the Node replay of the fixtures passes with equal text | PLAN.md row PAULI-WASM-3 | run the wasm gate step; exit 0 |
| D5.13 | Go pure: go/ has an exported function for each root function of D1.1 (pure Go, no cgo) | go/*.go | `grep -n '^func [A-Z]' go/*.go` |
| D5.14 | Go pure: errors.Is works for ErrInvalidInput, ErrSizeMismatch, ErrNotSymplectic, ErrParse, ErrBufferTooSmall with the typed errors InvalidInputError, SizeMismatchError, NotSymplecticError, ParseError, BufferTooSmallError | go/errors.go | FRESH: one failing call per variant, `errors.Is` and `errors.As` |
| D5.15 | Go pure: replay of tests/fixtures gives equal text (go/replay_test.go exists) | task D5 | `cd go && go test ./...` exit 0 |
| D5.16 | Go cgo: go/cgo exports a function for each function of the C header, and maps the C codes to the Go errors of D5.14 | go/cgo/paulicgo.go (22 exported functions) | `grep -n '^func [A-Z]' go/cgo/paulicgo.go`; compare to D5.1; missing names are findings |
| D5.17 | Go cgo and Go pure agree: for the same inputs, equal text | task D5 | FRESH: 100 inputs through both |
| D5.18 | Python ctypes: python/ricemath_pauli exposes one function for each C function, named as the Rust function (`__init__.pyi` lists them) | python/ricemath_pauli/__init__.pyi | `grep -n 'def ' python/ricemath_pauli/__init__.pyi` |
| D5.19 | Python: the exception classes in `_errors.py` cover the 5 variants and the C codes 6, 7, 8, each with the details fields | python/ricemath_pauli/_errors.py | READ; FRESH: one failing call per code |
| D5.20 | Python: the replay of tests/fixtures gives equal text, and `version()` equals the Cargo version | task D5 | run the python replay test |
| D5.21 | All five surfaces give the same text for the same FRESH inputs of D2 (cross-binding agreement); tolerance 0 | task D5 | FRESH: 50 inputs of each of 10 functions through all 5 surfaces |
| D5.22 | The root re-export gap is stated: items public in modules but not at the crate root (D1.6, D1.7) are listed against the bindings that have them | PLAN.md D11 | READ |

### D6 Docs

| Id | Statement | Input | Check |
|---|---|---|---|
| D6.1 | Every public item (functions, types, constants, enum variants) has a doc comment | task D6 | `RUSTDOCFLAGS='-D missing_docs' cargo doc --no-deps` exit 0 |
| D6.2 | Every public function doc states its valid range (n from 1 to MAX_QUBITS, qubit index below n, slice length) and each error it can return | task D6; PLAN.md D7 | READ the docs of a sample of 10 functions drawn by SVERIF-2, yes or no for each |
| D6.3 | Every public function doc has an example that compiles and runs | task D6 | `cargo test --doc` exit 0, number of doc tests at least the number of public functions |
| D6.4 | Every public function doc has a citation (spec citation, "textbook formalism" with the stated `read: none`) | task D6; spec `citations` | READ the same sample |
| D6.5 | The docs say "Units: none, exact integers" or equivalent and state the f32 rule as "not applicable, no float" | task D6; PLAN.md adjustment 2 | READ the same sample; a doc finding if absent |
| D6.6 | Gate update rules of the 9 gates are in the module docs of src/single.rs and src/two.rs | PLAN.md D6 | `grep -n '//!' src/single.rs src/two.rs` |
| D6.7 | The module doc of src/inverse.rs states the sign rule; the module doc of src/random.rs fixes the order of rng calls; the module doc of src/synthesis.rs states the method and the bound proof | PLAN.md D5, D9, D10 | READ the three module docs |
| D6.8 | The docs of the bindings (docs/c-api.md, docs/wasm.md, docs/go.md, docs/python.md) list each function and the error mapping of D5.4 | task D5, D6 | READ; each of the 5 variants appears in each file |
| D6.9 | README, CHANGELOG and PLAN.md agree about the scope (PLAN.md still says bindings are later in a sentence: doc finding) | task D5 note | READ PLAN.md "Later, not in 0.1" against docs/ |
| D6.10 | The task guides in docs/guide each name functions that exist; no guide names a function that is missing | docs/guide/index.md | `grep -o 'apply_[a-z_]*\|[a-z_]*_pauli[a-z_]*' docs/guide/*.md` and each name exists in src/ |
| D6.11 | Docs and comments name no build machine, no development branch and no absolute path of a machine | AGENTS.md section 1.5; task limits | `grep -rn '/hom[e]/\|/User[s]/' src/ docs/ README.md` prints nothing (the bracket keeps the pattern from matching its own text) |
| D6.12 | The licence files and the copyright holder are named (Kevin J. Rice) | PLAN.md owner rules | READ LICENSE files and Cargo.toml |

### D7 Tests mean what they say

| Id | Statement | Input | Check |
|---|---|---|---|
| D7.1 | Every file in tests/fixtures/ is listed in tests/fixtures/MANIFEST, with its checksum, and the checksums match | PLAN.md fixture rule | `grep -c . tests/fixtures/MANIFEST`; recompute the checksums as the gate does |
| D7.2 | Each fixture row has a route column (O, S, M or P); the generator stops when two routes differ; no value comes from the crate | PLAN.md validation routes | READ the header of each tsv and the rows' route column (`cut -f` count of routes) |
| D7.3 | No oracle script imports or runs the crate (a validation route never calls the code under test) | PLAN.md routes | `grep -rn 'ricemath\|cargo' tools/oracle/` prints nothing |
| D7.4 | Fixtures of 1-qubit gates cover every gate on every one of the 24 tableaux; 2-qubit fixtures cover the all 11520 tableaux | PLAN.md hard cases | count rows by `cut -f1 tests/fixtures/*.tsv \| sort \| uniq -c` |
| D7.5 | The count of fixture rows meets the spec range notes (text.tsv: 51 parse_pauli rows with 18 errors, 58 parse_tableau rows with 13 errors; 144 bit changes with 132 not symplectic; 31 bad texts) | spec range_note fields; PLAN.md hard cases | count rows with `awk`/`grep -c` |
| D7.6 | No test has a tolerance (exact compare) and no test is `#[ignore]` without a reason string | task D7 | `grep -rn '#\[ignore' tests/ src/ capi/ wasm/ go/ python/` each has a reason |
| D7.7 | No test file or tool types a fixture value by hand: values in tests/ come from files in tests/fixtures/ or tests/data/ or are computed by a property | AGENTS.md fixture rule; task rule | READ: `grep -rn 'include_str!' tests/` and common/mod.rs entry points |
| D7.8 | Every spec has a validation list with the routes O, S, P, and its fixture file exists | spec `validation` fields | `grep -c 'route:' spec/*.yaml`; each tsv named exists |
| D7.9 | Extra data files in tests/data (circuit_ops, conjugate_inverse, pauli_to_z, propagate, sqrt_gates, two_more) are produced by tools/oracle generators (gen_*.py) | context pack; spec fixture fields | READ tools/oracle file list: a gen_ file for each tsv; rerun is by owner only |
| D7.10 | Mutation testing is at the bar in docs/mutants/: the report lists missed mutants, each with a stated reason | PLAN.md status; docs/mutants/ | READ docs/mutants/ |
| D7.11 | Property tests (D2.3, D2.10, D2.12, D4.x) exist as tests and use a seeded integer rng, not a clock | PLAN.md route P | `grep -rn 'SystemTime\|Instant' tests/` prints nothing |
| D7.12 | The gate runs fmt, clippy, tests, doc, no_std build and the binding steps; `bash tools/gate.sh` ends with `GATE GREEN`; a SKIPPED line is allowed only where PLAN.md says (the no_std target) | PLAN.md "Not measured"; task | GATE with run-local temporary and cache folders |
| D7.13 | The validation report docs/validation-report.json lists the routes and counts and is regenerated by `examples/validation_report.rs` without a change | PLAN.md row ROOT-RE-EXPORTS | run the example; `git diff --stat docs/validation-report.json` empty |

## Scope added since 2026-12-07

Written from PLAN.md, spec/state.yaml, PROVENANCE.md and the public signatures only, before the
function bodies were read. New public names since the last check (the `pub fn` list of the old commit
against today): canonical_rows_len, expectation, from_tableau, measure_pauli, measure_z, reset_z,
stabilizer_canonical_form, states_equal, state_work_len, tableau, zero_state (all in src/state.rs).
The crate has no floating point: tolerance is 0 and exact values are compared. Route M is the GF(2)
group model of tools/sverif/fresh_points.py (it shares no code with the crate).

### D1 Scope complete (added)

| Id | Statement | Input | Check |
|---|---|---|---|
| D1.16 | The module `state` exports zero_state, state_work_len, canonical_rows_len, measure_z, measure_pauli, expectation, reset_z, stabilizer_canonical_form, states_equal, apply_gate and apply_circuit for states, and the types State and Measurement; State has from_tableau and tableau | spec/state.yaml functions and signatures | READ the `pub` items of src/state.rs; FRESH test names each one |
| D1.17 | A Measurement has an outcome bit (false is +1, true is -1) and a random flag (false when the outcome was fixed) | spec/state.yaml formula; signature | READ; test reads both fields |

### D2 Formula correct (added)

| Id | Statement | Input | Check |
|---|---|---|---|
| D2.30 | expectation(state, P) is 0 when some stabilizer row anticommutes with P, else +1 or -1 by the sign of the product of the stabilizers that gives P; it never changes the state | spec/state.yaml formula | FRESH state_expectation rows (route M group membership) |
| D2.31 | measure_pauli(state, P) for a Hermitian P (phase +1 or -1) has random = true exactly when expectation is 0; a fixed outcome equals the expectation; a random outcome equals random_bit; afterwards expectation of P is the outcome sign | spec/state.yaml formula; range_note | FRESH state_expectation rows; test of the stated post-state |
| D2.32 | measure_z(state, q, bit, work) equals measure_pauli with the string Z on qubit q, and the same state results | spec/state.yaml summary | test on fresh circuits |
| D2.33 | reset_z(state, q, bit, work) measures Z on q and flips it when the outcome is -1, so that afterwards expectation of Z on q is +1 and the stabilizers that commute with Z on q are kept | spec/state.yaml summary | test on fresh circuits |
| D2.34 | states_equal(a, b) is true exactly when a and b have the same stabilizer group (same signed group, not the same rows); stabilizer_canonical_form writes a form that depends on the group only | spec/state.yaml summary | FRESH state_equal rows (route M group comparison) |
| D2.35 | state_work_len(n) is 4 words(n); canonical_rows_len(n) is the row storage size of the canonical form, 2 n words(n) words | spec/state.yaml range_note | READ the formulas; test for n from 1 to 130 |

### D3 Edges (added)

| Id | Statement | Input | Check |
|---|---|---|---|
| D3.27 | n = 0 and n above MAX_QUBITS give an error from zero_state, state_work_len and canonical_rows_len; n = 1, 63, 64, 65 and MAX_QUBITS are accepted | spec/state.yaml range_note | FRESH edge test |
| D3.28 | qubit equal to n, a work slice shorter than state_work_len (BufferTooSmall), a Pauli of another qubit count and a Pauli with phase +i or -i are errors, and the error leaves the state and the bits unchanged | spec/state.yaml range_note | FRESH edge test of each function |
| D3.29 | The identity string with phase +1 gives expectation +1 and a fixed outcome +1; with phase -1 gives expectation -1 and a fixed outcome -1; neither changes the state | spec/state.yaml formula | FRESH edge test |
| D3.30 | States at the word edges (n = 63, 64, 65, 129) measure, reset and compare as at small n | spec/state.yaml range_note | FRESH state rows at those n |

### D4 Properties (added)

| Id | Statement | Input | Check |
|---|---|---|---|
| D4.17 | A second measurement of the same string gives the same outcome with random = false, whatever random_bit is | spec/state.yaml validation route P | seeded test |
| D4.18 | After any gate, measurement or reset the rows stay symplectic (is_symplectic) | spec/state.yaml validation route P | seeded test on 5 and 70 qubits |
| D4.19 | states_equal is reflexive and symmetric; it holds between a state and the same state after a basis change that keeps the group (a stabilizer measured with its fixed outcome); it fails after a gate that changes the group | spec/state.yaml summary | seeded test |
| D4.20 | stabilizer_canonical_form depends on the group only: a repeated fixed measurement and a prefix of gates that fix the zero state leave the form unchanged | spec/state.yaml summary | seeded test |

### D5 Bindings agree (added)

| Id | Statement | Input | Check |
|---|---|---|---|
| D5.23 | The C header, the wasm names and the Python names offer the state operations of D1.16 (work length, zero state, apply, measure_z, measure_pauli, expectation, reset_z, states_equal); the canonical form operations that a surface lacks are listed as gaps | capi/include/ricemath_pauli.h; wasm/js and python exports (names only) | READ names; surface test lists the missing ones |

### D6 Docs (added)

| Id | Statement | Input | Check |
|---|---|---|---|
| D6.13 | Each new public function of D1.16 has a doc with its valid range, its errors and a runnable example | task D6 | READ the docs in src/state.rs; the existing every_public_function_has_a_runnable_example test |

### D7 Tests mean what they say (added)

| Id | Statement | Input | Check |
|---|---|---|---|
| D7.14 | tests/state.rs checks the state functions against rows of tests/data/state_measure.tsv, which tools/oracle/gen_state_measure.py makes with dense state vectors (route O); the test does not use the crate to make expected values | spec/state.yaml validation | READ the generator header and the test |
