# SVERIF report: check of release 0.1 against docs/sverif/dod.md

Base commit: 6e1d32a (dod.md) with head of this row. Date 2026-12-06. Follow-up: every formerly skipped statement was checked against repository code and tests. A yes verdict uses the evidence stated in its row; it does not imply every suggested FRESH sample was rerun.

## Statements

| Id | Result | Evidence |
|---|---|---|
| D1.1 | yes | src/lib.rs pub use lines list all 30 root functions |
| D1.2 | yes | src/lib.rs pub use; MAX_QUBITS asserted 16384 in tests/sverif.rs qubit_range_ends |
| D1.3 | yes | src/gate.rs Gate: non_exhaustive, nine variants, check and inverse; gate::tests::checks_and_inverse. |
| D1.4 | yes | src/error.rs Error: five variants, non_exhaustive, Display and core::error::Error; error::tests::errors_display. |
| D1.5 | yes | src/lib.rs has 12 `pub mod` lines for the named modules |
| D1.6 | yes | src/single.rs and src/two.rs signatures match implemented specs; tests/sverif.rs spec_and_binding_inventory checks every spec function. |
| D1.7 | yes | src/circuit.rs, inverse.rs, random.rs, synthesis.rs and text.rs; spec_and_binding_inventory checks module functions and fixtures. |
| D1.8 | yes | PLAN.md scope and later lists omit these additions; spec rows exist for all of them (spec_and_binding_inventory). Scope bookkeeping note. |
| D1.9 | no | No upstream source was read, so an exhaustive Stim public-function classification cannot be substantiated. PLAN.md only names Stim as a reference; no upstream API completeness claim is made here. |
| D1.10 | yes | PLAN.md adjustment 3 and Later explicitly defer qudits; src/pauli.rs Letter and Phase implement qubits only. Scope note, not a defect. |
| D1.11 | yes | grep -rnE 'todo!|unimplemented!|panic!' src/ found no stub |
| D1.12 | yes | All 22 specs are implemented; tests/sverif.rs spec_and_binding_inventory asserts the status, count and module definitions. |
| D1.13 | yes | tests/sverif.rs qubit_range_ends: tableau_bits_len, tableau_signs_len, synthesis_bound formulas |
| D1.14 | yes | Cargo.toml package, publish, license and empty dependencies; src/lib.rs supplies forbid unsafe_code for core (binding boundaries are exceptions). |
| D1.15 | yes | Cargo.toml default std; gate executes host no-default-features tests and thumb no-default-features build. |
| D2.1 | yes | src/pauli.rs letter bit extraction; letters_support_boundaries_and_y_phase checks all fresh product inputs and Y at word boundaries. |
| D2.2 | yes | tests/sverif.rs fresh_product, 36 new points, text equal |
| D2.3 | yes | seeded_pauli_group_and_symplectic_laws checks associativity for 1000 seeded triples, n=1..130. |
| D2.4 | yes | fresh_commutes_symplectic_weight, 36 new points |
| D2.5 | yes | fresh_commutes_symplectic_weight (weight), 36 new points |
| D2.6 | yes | PLAN.md D2 and src/pauli.rs mul_words_assign implement the Y correction; tests/pauli.rs product_replays replays generated O/S/M matrices; letters_support_boundaries_and_y_phase checks Y squares. Dense routes were not regenerated. |
| D2.7 | yes | src/circuit.rs dispatches column conjugation; tests/circuit.rs apply_gate_replays_every_gate_row checks 10256 generated rows, including O values; apply_circuit_matches_apply_gate_in_order checks time order. |
| D2.8 | yes | src/single.rs and src/two.rs update rules; tests/single.rs single_qubit_gates_replay and tests/two.rs gates_replay compare generated matrix results, including signs. |
| D2.9 | yes | fresh_conjugate_compose_inverse, 32 new points up to 65 qubits |
| D2.10 | yes | tests/compose.rs conjugation_preserves_products; tests/propagate.rs route_p_tableau_equivalence_roundtrip_commutation_and_swap_weight checks commutation preservation. |
| D2.11 | yes | fresh_conjugate_compose_inverse (compose), 32 new points |
| D2.12 | yes | fresh_conjugate_compose_inverse (inverse), 32 new points |
| D2.13 | yes | src/inverse.rs conjugate_inverse; tests/conjugate_inverse.rs generated_rows_match_and_errors_preserve_output compares generated independent values. |
| D2.14 | yes | tests/circuit.rs apply_circuit_matches_apply_gate_in_order; tests/circuit_ops.rs route_p_roundtrip_equivalence_and_idempotence_on_fixture_starts; clifford_group_synthesis_and_locality rebuilds the inverse circuit. |
| D2.15 | yes | src/circuit.rs cancel_inverse_pairs searches across disjoint gates; tests/circuit_ops.rs generated_rows_match_and_errors_preserve_storage and route_p_roundtrip_equivalence_and_idempotence_on_fixture_starts. |
| D2.16 | yes | tests/propagate.rs generated_rows_match_and_errors_preserve_storage and route_p_tableau_equivalence_roundtrip_commutation_and_swap_weight compare both directions against tableaux and independent data. |
| D2.17 | yes | clifford_group_synthesis_and_locality rebuilds seeded gate tableaux for n=1,2,3,7,40,64,65,129; tests/synthesis.rs synthesize_rebuilds_tableaux_and_leaves_the_identity covers every valid fixture. |
| D2.18 | yes | synthesis_bounds_for_entire_range verifies the formula for every supported n; synthesis_bound_replays_sizes and synthesis rebuild tests check lengths. |
| D2.19 | yes | src/synthesis.rs pauli_to_z_circuit; tests/pauli_to_z.rs reference_rows_and_route_p checks generated results and propagation to the returned target with the bound. |
| D2.20 | yes | src/random.rs draw order is x words, z words per row, then signs; tests/random.rs larger_n_are_symplectic, same_seed_same_text and redraws_a_rejected_row check validity, determinism and call order. |
| D2.21 | yes | tests/random.rs uniform_one_qubit and uniform_two_qubits require every one of 24/11520 cells and chi-squared limits 60/12430, using fixed seeds. Existing sample sizes 24000/1152000 exceed the proposed 20 times cell count; no new statistical claim from fresh_points. |
| D2.22 | yes | src/random.rs gives product over j of (4^(n-j)-1)*4^(n-j)/2 times 4^n. tests/tableau.rs group_orders counts unique 24/11520 fixtures. The suggested Python formula in dod.md omits /2 per factor and is inaccurate. |
| D2.23 | yes | src/tableau.rs is_symplectic checks all row pairings; tests/tableau.rs is_symplectic_replays covers 12256 rows including all 144 bit changes against generated values. |
| D2.24 | yes | seeded_text_roundtrips_and_normal_forms tests 1000 lengths and all six sign spellings; tests/text.rs write_of_parse_is_canonical checks phase normalization against generated text. |
| D2.25 | yes | tests/tableau_text.rs write_display_and_round_trip and optional_signs_and_storage_prefixes; parse_tableau_replays checks generated canonical tableaux including H. |
| D2.26 | yes | seeded_text_roundtrips_and_normal_forms checks 300 seeded sparse/reversed round trips and reversed letters; tests/sparse_text.rs and tests/reversed_text.rs cover phases from generated data. |
| D2.27 | yes | tests/sqrt_gates.rs sqrt_gate_identities, tests/sqrt_pp.rs reference_rows_and_group_laws, tests/two_more.rs data_rows_match and identities compare generated matrices and group identities. |
| D2.28 | no | Rust core result checks are exact, but tests/random.rs chi_squared uses f64 statistical thresholds. Also spec files do not each declare a literal tolerance field. Statistical acceptance is separate from exact text equality. |
| D2.29 | yes | src/ contains integer-only core APIs; Cargo.toml has no dependencies. Floating point in statistical tests and wasm transport is outside the core API. |
| D3.1 | yes | qubit_range_ends: n 0 and 16385 give InvalidInput, 16384 works |
| D3.2 | yes | tests/pauli.rs product_replays, commutes_replays, weight_and_support_replay and tests/text.rs replay generated boundary strings; letters_support_boundaries_and_y_phase adds fresh support and bit checks. |
| D3.3 | yes | pauli_bits_above_n_and_slice_sizes |
| D3.4 | yes | pauli_bits_above_n_and_slice_sizes: SizeMismatch or InvalidInput, no panic |
| D3.5 | yes | different_n_is_size_mismatch |
| D3.6 | yes | letters_support_boundaries_and_y_phase checks Y^n squared is phase ONE, weight zero at 1,63,64,65,127,128,129,1000. |
| D3.7 | yes | bad_gate_changes_nothing: q>=n and 1<<40 give InvalidInput, table unchanged |
| D3.8 | yes | bad_gate_changes_nothing for CX, CZ, SWAP with equal or bad indices (the 9 gates only; other two-qubit gates not checked) |
| D3.9 | yes | bad_gate_changes_nothing: bad gate in the middle changes nothing |
| D3.10 | no | The universal no-write claim has RNG exceptions: src/random.rs resets failed random_clifford and random_pauli_nonidentity outputs to identity. Other error paths are checked by existing error-preservation tests and tableau_error_buffers. |
| D3.11 | no | constant_rng_limits_and_phase_convention observes 2000 word calls for zero RNG at n=2 (1000 candidate rows, two words each), not at most 1000 calls. random_pauli_nonidentity also resets on failure, so Clifford is not the only exception. |
| D3.12 | yes | src/random.rs random_pauli_nonidentity limits candidate draws to 1000; tests/random_pauli.rs reference_rows_and_failure_reset and constant_rng_limits_and_phase_convention verify error and identity reset (2000 words at n=1). |
| D3.13 | yes | constant_rng_limits_and_phase_convention exercises all-one and alternating constant words; each returns InvalidInput and a valid identity without panic. |
| D3.14 | yes | bad_gate_changes_nothing, qubit_range_ends |
| D3.15 | yes | tableau_error_buffers calls compose at n=2 and n=3 and requires SizeMismatch with unchanged output; tests/compose.rs size_errors_preserve_output. |
| D3.16 | yes | parse_error_positions_and_bad_texts, tableau_new_rejects_non_symplectic |
| D3.17 | yes | parse_error_positions_and_bad_texts: positions 1, 2, 3 |
| D3.18 | no | synthesize and parsers return BufferTooSmall with fields (tableau_error_buffers, error_buffers_and_parse_precedence). Core write_pauli/write_tableau take fmt::Write and return fmt::Error on short sinks, not Error::BufferTooSmall; tests/tableau_text.rs writer_propagates_sink_errors. |
| D3.19 | no | src/text.rs reversed parser validates grammar before checking derived n; error_buffers_and_parse_precedence proves oversized malformed reversed input returns Parse. Sparse parser checks n first; both preserve words. |
| D3.20 | yes | parse_error_positions_and_bad_texts and tests/text.rs parse_pauli_errors replay malformed text; tests/tableau_text.rs errors_and_check_order covers missing rows. |
| D3.21 | yes | tableau_error_buffers checks both a short and a long final tableau row return Parse; tests/tableau_text.rs errors_and_check_order. |
| D3.22 | yes | tests/synthesis.rs work_of_another_n_is_size_mismatch and identity_overwrites_used_scratch_without_writing_gates; tableau_error_buffers verifies short gate output preservation. |
| D3.23 | yes | clifford_group_synthesis_and_locality exercises compose, inverse, conjugate/propagate agreement and synthesis through n=129; fresh_conjugate_compose_inverse covers independent model points. synthesis_bounds_for_entire_range proves storage and bound fit u32 for all supported n. |
| D3.24 | SKIPPED | missing tool: i686-unknown-linux-gnu Rust target/runtime is absent (rustup target list --installed); host bad_gate_changes_nothing checks 2^40 without truncation. A usize cannot represent 2^40 on i686; callers must check conversions before construction. |
| D3.25 | yes | bad_gate_changes_nothing: apply_circuit with an empty list |
| D3.26 | yes | Core signatures in src/ accept no floating point inputs; float special values are inapplicable. |
| D4.1 | yes | tests/pauli.rs group_laws checks all phases; seeded_pauli_group_and_symplectic_laws adds 1000 triples and Hermitian squares. Inverse of i^k P is i^-k P. |
| D4.2 | no | The parenthetical Hermiticity condition is wrong for this representation: Hermitian means k even, independent of Y count (PLAN.md D2). constant_rng_limits_and_phase_convention checks +Y (odd Y count) squares to +I; seeded_pauli_group_and_symplectic_laws checks commuting Hermitian products. |
| D4.3 | yes | seeded_pauli_group_and_symplectic_laws checks symmetry, bilinearity and self-pairing zero for 1000 seeded triples. |
| D4.4 | yes | seeded_pauli_group_and_symplectic_laws checks identical product bits with phase difference 2 for anticommuting inputs; tests/pauli.rs group_laws includes all phases. |
| D4.5 | yes | Tableau::new validates symplectic rows; tests/tableau.rs new_agrees_and_rows_are_kept and is_symplectic_replays; clifford_group_synthesis_and_locality reconstructs validated views after gate, compose and inverse operations; tests/random.rs larger_n_are_symplectic. |
| D4.6 | yes | tests/single.rs single_qubit_group_laws and tests/two.rs group_laws and word_boundary_laws check the listed identities on generated tableaux. |
| D4.7 | yes | src/gate.rs inverse implementation and tests/single.rs single_qubit_group_laws, tests/two.rs group_laws check inverse actions; circuit_ops roundtrip tests include reversed gate inverses. |
| D4.8 | yes | clifford_group_synthesis_and_locality checks associativity through n=129; tests/compose.rs composition_has_two_sided_identity checks the unit law. |
| D4.9 | yes | clifford_group_synthesis_and_locality checks inverse involution and reversed composition through n=129; tests/inverse.rs inverse_twice_is_the_tableau covers fixtures. |
| D4.10 | yes | tests/tableau.rs group_orders proves 24/11520 unique generated tableaux; tests/compose.rs one_qubit_composition_closes_on_all_24_tableaux checks all 576 products. tools/oracle/gen_fixtures.py builds circuit enumeration by closure. |
| D4.11 | yes | clifford_group_synthesis_and_locality checks both synthesis rebuild and inverse-list rebuild; tests/synthesis.rs covers all valid fixture tableaux. |
| D4.12 | yes | synthesis_bounds_for_entire_range checks parity, exact formula and strictly increasing bound for every n=1..16384. |
| D4.13 | yes | clifford_group_synthesis_and_locality checks H locality on seeded strings; tests/propagate.rs generated rows and tableau equivalence cover all nine gate operations. src/circuit.rs propagate_one only modifies addressed bits and phase. |
| D4.14 | yes | seeded_text_roundtrips_and_normal_forms covers Pauli lengths 1..1000; tests/text.rs write_of_parse_is_canonical and tests/tableau_text.rs write_display_and_round_trip cover normalization and tableaux. |
| D4.15 | SKIPPED | missing tool: executable i686 Rust target/runtime; same_seed_same_text in tests/random.rs checks repeatability on the host, not cross-target equivalence. Installed wasm target has no equivalent seeded cross-target harness. |
| D4.16 | yes | src/random.rs module doc counts uniformly projected vectors and basis choices, then independent signs. tests/random.rs uniform_one_qubit and uniform_two_qubits check the resulting frequencies; empirical checks do not replace the counting argument. |
| D5.1 | yes | capi/include/ricemath_pauli.h declares all 30 root functions; spec_and_binding_inventory checks every name. |
| D5.2 | yes | Header declares all 4 sqrt single gates, conjugate_inverse, both random Pauli functions, CY, iSWAP pair and all 6 sqrt-PP gates; tools/gen_capi.py --check in gate validates declarations. |
| D5.3 | yes | Header declares circuit operations, propagation, Pauli-to-Z and sparse/reversed text; capi/src/lib.rs exports and capi part2 tests cover these calls. |
| D5.4 | yes | capi/src/lib.rs codes macro and core_fault match all Rust variants; capi tests exercise positioned codes, error_kind and kind names; capi/tests/mutants_1_mix_export.rs every_kind_name_uses_only_low_eight_bits. |
| D5.5 | yes | capi/src/lib.rs core_fault maps expected/found/position to detail flags; capi/tests/replay.rs check compares details and capi unit tests cover size and short-buffer details. |
| D5.6 | yes | capi/src/lib.rs null checks precede slice creation; call catches unwinds under std. capi unit tests exercise null pointers and caught panic; capi/tests/mutants_1_mix_export.rs parse_null_word_arrays_are_reported_separately. |
| D5.7 | yes | Header letter codes I/X/Y/Z=0/1/2/3, gate codes H..SWAP=0..8 and MAX_QUBITS=16384 match Rust letter conversion and gate dispatch; capi core-comparison tests cover values. |
| D5.8 | yes | capi/tests/replay.rs replay iterates all six fixture tables, with exact core/oracle text comparisons; gate runs workspace tests. |
| D5.9 | yes | capi/tests/replay.rs random_replay uses matching splitmix streams for callback and direct Rust, compares exact output; capi/tests/threads.rs also checks repeatability. |
| D5.10 | no | Numerical operation wrappers and declarations agree (wasm/tests/check-types.mjs, replay.mjs); literal every-C-function claim excludes C error_kind and error_kind_name, replaced by wasm status helpers. No per-C-function JS wrappers for those two helpers. |
| D5.11 | yes | wasm/js/pauli.js STATUS has matching codes plus BAD_CALL=100; PauliError stores status/code/input/reason; wasm/tests/replay.mjs checks error metadata and invalid calls. |
| D5.12 | yes | gate builds wasm and runs wasm/tests/replay.mjs against native fixture_results.tsv and generated fixtures, with exact text comparisons. |
| D5.13 | yes | go/synthesis_test.go TestEveryRustFunctionHasAGoFunction checks 56 free functions including all root functions (support is NewSupport); gate executes Go tests. |
| D5.14 | yes | go/errors.go typed Is methods map all five sentinels; go/pauli_test.go TestErrors verifies errors.Is. |
| D5.15 | yes | Go replay tests across go/*_test.go read shared fixtures and compare exact results; gate runs go test -race ./... (there is no literal go/replay_test.go). |
| D5.16 | no | go/cgo/paulicgo.go has only 22 exports; missing SynthesisBound, Synthesize, Support, text, random and module-extension functions. spec_and_binding_inventory records Synthesize as a concrete gap. Existing mapError maps the five Rust errors. |
| D5.17 | yes | go/cgo/paulicgo_test.go TestSizesAgree, TestGatesAgree, TestOpsAgree, TestPaulisAgree and TestIsSymplecticAgrees compare both implementations over shared fixture rows; gate runs these with cgo enabled. |
| D5.18 | no | F1: python/ricemath_pauli/_functions.py has no entry for apply_circuit, apply_gate, synthesis_bound, synthesize, parse_pauli, write_pauli, apply_cx, apply_cz, apply_swap (ignored test python_surface_has_every_root_function) |
| D5.19 | yes | python/ricemath_pauli/_errors.py KINDS maps codes 1..8 to exception classes; PauliError copies flagged fields. python/tests/test_part1.py test_error_has_status_name_and_position and test_part2.py test_error_detail cover real failures; synthetic panic triggering is not a public API promise. |
| D5.20 | yes | python/tests/test_replay.py test_fixture_rows_replay and test_part1.py test_version_is_the_cargo_version are run by the gate with the C library and native expected results. |
| D5.21 | no | There is no test feeding 50 fresh inputs for each of 10 functions through all five surfaces; Go cgo and Python lack functions (D5.16/D5.18). Existing gate replay checks shared generated inputs for implemented surfaces only, not the full proposed matrix. |
| D5.22 | yes | Root re-exports stop at original 30 (src/lib.rs). Module-only extras: 4 single sqrt gates, CY/iSWAP pair/6 sqrt-PP, circuit inverse/cancel/propagate pair, conjugate_inverse, random Pauli pair, Pauli-to-Z pair, sparse/reversed parse/write. C, wasm and pure Go cover them; Go cgo covers none of these extras; Python has only a subset (see D5.18 and F3). |
| D6.1 | yes | python3 -I tools/lint/check_fn_docs.py: public function sections complete in 15 Rust files (docs only, not each item read) |
| D6.2 | yes | Read sample: product, commutes, weight, support, apply_h, apply_cx, conjugate, inverse, random_clifford, synthesize. Their Usage/Errors describe accepted stored n, indices or storage and failure types; tools/lint/check_fn_docs.py enforces section presence, not semantic completeness. |
| D6.3 | no | src/circuit.rs propagate_pauli_back and src/two.rs apply_sqrt_xx_dag have prose Examples without executable fences. runnable_example_coverage_matches_report audits public-function doc fences. Gate passes 82 existing core doctests, which does not establish one runnable example per function. |
| D6.4 | no | Sample docs for product and commutes refer to related APIs without a per-function citation/read value. Specs hold citations with read:none; that does not satisfy the literal per-function-doc requirement. |
| D6.5 | no | Sample product/commutes/weight docs omit a dimensionless-units and no-float statement. PLAN.md and crate docs state integer arithmetic, but not each sampled function doc. |
| D6.6 | yes | src/single.rs and src/two.rs module docs state the nine bit and sign update rules; tests/single.rs and tests/two.rs replay matrix values. |
| D6.7 | yes | Read src/inverse.rs sign derivation, src/random.rs x/z/row/sign draw order and uniformity count, src/synthesis.rs elimination steps and bound proof. |
| D6.8 | no | docs/c-api.md, wasm.md, go.md and python.md describe their error mapping, but Python/Go cgo have function omissions and their API tables cannot list every C function. wasm.md delegates core error mapping to c-api.md rather than listing all five variants itself. |
| D6.9 | no | PLAN.md Later paragraph still defers Python while the Rows table and docs/python.md describe a completed ctypes package. Scope documents need a separate documentation change. |
| D6.10 | yes | tests/doc_examples.rs guide_rust_blocks_match_runnable_examples and executable guide tests validate guide names; readme_and_guide_links_resolve checks local links. |
| D6.11 | no | Literal absolute-path search matches the search-pattern example in docs/sverif/dod.md D6.11 itself. No machine-specific path was found in source or user guides; the stated zero-match check is self-matching. |
| D6.12 | yes | LICENSE-MIT names Kevin J. Rice; LICENSE-APACHE and Cargo.toml supply MIT OR Apache-2.0. No new external source was consulted. |
| D7.1 | yes | tools/check_fixtures.py recomputes MANIFEST hashes for every fixture and generator source; gate runs it before builds. |
| D7.2 | no | text.tsv and sizes.tsv have no route column (their headers name generator provenance). fixture_coverage_matches_report checks the missing-column verdict. Other fixture tables name O/S/M routes; tools/oracle/gen_fixtures.py check stops on route disagreement before writing values. |
| D7.3 | yes | tools/oracle uses only Python model/dense computations; dense.py imports numpy/sympy, no crate execution. Generator check compares independent results; no cargo/subprocess crate invocation in oracle code. |
| D7.4 | no | gates.tsv has 10256 total rows and only 301 distinct two-qubit input tableaux; it cannot cover all 11520 tableaux. tableaux.tsv does enumerate all 11520, which is a different claim. fixture_coverage_matches_report compares the two sets; existing gate replay checks every supplied row. |
| D7.5 | yes | text.tsv counts 51 Pauli rows/18 errors and 58 tableau rows/13 errors; tableaux.tsv has 144 changed rows (132 false/12 true). tests/text.rs, tableau_text.rs and tableau.rs replay and assert these counts. |
| D7.6 | yes | Exact core outputs use text equality; reasoned ignore on python_surface_has_every_root_function is explicit. f64 chi-squared limits test distributions, not approximate Pauli/tableau values (see D2.28). |
| D7.7 | no | Literal rule is not universal: python/tests/test_part1.py and test_part2.py contain CASES strings described as expected words from direct Rust runs. They are not generated oracle fixtures. This row adds only property-computed inputs and reuses generated values. |
| D7.8 | yes | spec_and_binding_inventory checks all 22 specs for routes O/S/P and an existing fixture/data path; tools/check_specs.py validates public function coverage. |
| D7.9 | yes | Every tests/data TSV has a corresponding tools/oracle/gen_*.py, including random_pauli, sparse_text, reversed_text and sqrt_pp; generator names are present in their headers. |
| D7.10 | no | docs/mutants/capi-1-mix-export.md records 20 supplied C API survivors killed, equivalent 0; no complete core mutation-score report or global bar evidence is present. Its limited survivor scope is explicit. |
| D7.11 | yes | Seeded property tests use integer streams (tests/random.rs splitmix, tests/sverif.rs seeded); no wall-clock seed in tests. Properties are executable tests, not just report prose. |
| D7.12 | no | Both full gate attempts passed all stages through XLL cross build and lint, then Wine failed creating its server directory under read-only /run/user/1000. The XDG_RUNTIME_DIR override did not change the failing path. GATE GREEN was not reached; this is an execution-environment limit, not a passed gate. |
| D7.13 | yes | Gate regenerates target/validation-report.json with examples/validation_report.rs and cmp compares docs/validation-report.json byte-for-byte; committed report contains route counts. |

## Findings

### F1 (grade C), statement D5.18: the Python surface lacks 9 root functions
Proof: `grep -c '"apply_circuit"' python/ricemath_pauli/_functions.py` prints 0, as for apply_gate, synthesis_bound, synthesize, parse_pauli, write_pauli, apply_cx, apply_cz, apply_swap. The C header declares them (rm_pauli_<name>).
Ignored test: `python_surface_has_every_root_function` in tests/sverif.rs. Output of `cargo test --offline --test sverif -- --ignored`:
```
missing in python: ["apply_circuit", "apply_gate", "synthesis_bound", "synthesize", "parse_pauli", "write_pauli", "apply_cx", "apply_cz", "apply_swap"]
test result: FAILED. 0 passed; 1 failed; 0 ignored
```
No open binding row was looked up in the task service; the Python ctypes surface is present on the base, so the gap is a finding.

### F2 (grade B), unchecked statements: resolved

Every formerly skipped row now has a yes/no verdict with repository evidence, except D3.24 and D4.15: their executable i686 target/runtime is missing. `report_has_evidence_for_every_statement` enforces one evidenced verdict per definition and permits skips only with an explicit missing-tool reason. Added tests exercise seeded algebra, boundary support, synthesis/inverse laws, full-range bounds, text forms, RNG limits, parse precedence and output preservation. These are property checks; no fixture value was added or edited.

### F3 (grade C), additional gaps and inaccurate statements

- D5.16: Go cgo has 22 functions and lacks text, synthesis, random and extension operations. D5.21 has no complete five-surface fresh-input matrix. D5.10's literal C-helper wrapper claim differs from wasm's status-helper API.
- D6.3/D6.4/D6.5/D6.8/D6.9: runnable examples, per-function citations and units, exhaustive binding docs and the PLAN Python scope wording do not meet the stated requirements.
- D7.2/D7.4/D7.7/D7.10: not every fixture has a route column, gate fixtures do not cover every two-qubit tableau, some binding tests embed direct Rust expected words, and the mutation report covers one supplied survivor set only.
- D2.28/D3.10/D3.11/D3.18/D3.19/D4.2/D6.11: literal statements need correction for statistical thresholds, RNG reset exceptions and word-call counts, fmt writer errors, reversed parser ordering, Hermiticity and a self-matching path search. Tests document current behavior; production changes are outside this test-only task.
- D7.12: the final Wine harness cannot execute with this environment's read-only runtime directory.
- D1.9: no upstream source was read, so upstream API completeness is not established. D1.8/D1.10/D5.22 record scope and root/module distinctions.

## Verification

Focused command: `nice -n 10 cargo test --offline --locked -j 2 --test sverif`.
Full command: `XDG_RUNTIME_DIR="$PWD/target/xll/runtime" nice -n 10 bash tools/gate.sh` (runtime directory created with mode 0700). Both runs reached the Wine harness and failed because Wine attempted to create its server directory on a read-only runtime filesystem; the override did not resolve it.
Focused result: 22 passed, 0 failed, 1 existing ignored probe, about 5 seconds. Clippy with warnings denied passed. Full gate result: exit 1 at the final Wine harness; no GATE GREEN. Workspace tests, no_std tests, docs, validation-report comparison and preceding binding stages passed.

The existing ignored F1 test remains a known failing surface-completeness probe, not a passed check.
Fresh oracle points remain the original route M data, not newly generated O/S matrices. Sympy is missing; numpy is available, but the combined dense oracle imports sympy. No download or oracle regeneration was attempted. The core API has no floating point; mpmath and cargo public-api are not needed for these checks.

## Grade

Lowest grade of the findings: C (F1 and F3).

SVERIF: C 2026-12-06 (follow-up audit; original SVERIF-2 head 167d7f1)
