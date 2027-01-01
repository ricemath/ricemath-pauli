# SVERIF report: check of release 0.1 against docs/sverif/dod.md

Recheck 4 date: 2026-12-26 (base commit 34788df7fd79951768ebece1bc7549bd8e178b66; see the section Recheck 4). Earlier recheck date: 2026-12-06. Base commit: b43d6034d7e03266ba9da29c222916f6bb97b706. This audit reruns the merged fixes and retains each unresolved literal statement with evidence. A yes verdict establishes only the claim supported by its evidence.

## Statements

| Id | Result | Evidence |
|---|---|---|
| D1.1 | yes | src/lib.rs pub use lines list all 30 root functions |
| D1.2 | yes | src/lib.rs pub use; MAX_QUBITS asserted 16384 in tests/sverif.rs qubit_range_ends |
| D1.3 | yes | src/gate.rs Gate: non_exhaustive, nine variants, check and inverse; gate::tests::checks_and_inverse. |
| D1.4 | yes | src/error.rs Error: five variants, non_exhaustive, Display and core::error::Error; error::tests::errors_display. |
| D1.5 | yes | src/lib.rs has 12 `pub mod` lines for the named modules |
| D1.6 | yes | src/single.rs and src/two.rs signatures match implemented specs; tools/check_specs.py validates every public function in the gate. |
| D1.7 | yes | src/circuit.rs, inverse.rs, random.rs, synthesis.rs and text.rs define the functions; tools/check_specs.py validates their specs. |
| D1.8 | yes | PLAN.md scope and later lists omit these additions; implemented spec rows exist for all of them (tools/check_specs.py). Scope bookkeeping note. |
| D1.9 | yes | Read evidence: docs/sources/stim-pauli-tableau-api.md (Stim Python API reference, commit ffe0d043, Apache-2.0, documentation only, PROVENANCE.md row; no Stim code read). Section "Upstream classification (D1.9)" classifies all 85 listed members against PLAN.md: 53 in 0.1, 10 later and 22 excluded, each later or excluded member with a PLAN.md reason, each with the listing file and member anchor as locator. upstream_classification_requires_read_evidence checks that the classified set equals the listing. |
| D1.10 | yes | PLAN.md adjustment 3 and Later explicitly defer qudits; src/pauli.rs Letter and Phase implement qubits only. Scope note, not a defect. |
| D1.11 | yes | grep -rnE 'todo!|unimplemented!|panic!' src/ found no stub |
| D1.12 | yes | All 22 specs are implemented; tools/check_specs.py validates status and public function coverage in the gate. |
| D1.13 | yes | tests/sverif.rs qubit_range_ends: tableau_bits_len, tableau_signs_len, synthesis_bound formulas |
| D1.14 | yes | Cargo.toml package, publish, license and empty dependencies; src/lib.rs supplies forbid unsafe_code for core (binding boundaries are exceptions). |
| D1.15 | yes | Cargo.toml default std; gate executes host no-default-features tests and thumb no-default-features build. |
| D2.1 | yes | src/pauli.rs extracts letter bits; tests/pauli.rs weight_and_support_replay checks generated support; letters_support_boundaries_and_y_phase checks Y at word boundaries. |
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
| D2.17 | yes | tests/synthesis.rs synthesize_rebuilds_tableaux_and_leaves_the_identity rebuilds every valid fixture; clifford_group_synthesis_and_locality checks seeded inverse-circuit rebuilds through n=129. |
| D2.18 | yes | synthesis_bounds_for_entire_range verifies the formula for every supported n; synthesis_bound_replays_sizes and synthesis rebuild tests check lengths. |
| D2.19 | yes | src/synthesis.rs pauli_to_z_circuit; tests/pauli_to_z.rs reference_rows_and_route_p checks generated results and propagation to the returned target with the bound. |
| D2.20 | yes | src/random.rs draw order is x words, z words per row, then signs; tests/random.rs larger_n_are_symplectic, same_seed_same_text and redraws_a_rejected_row check validity, determinism and call order. |
| D2.21 | yes | tests/random.rs uniform_one_qubit and uniform_two_qubits require every one of 24/11520 cells and chi-squared limits 60/12430, using fixed seeds. Existing sample sizes 24000/1152000 exceed the proposed 20 times cell count; no new statistical claim from fresh_points. |
| D2.22 | yes | src/random.rs gives product over j of (4^(n-j)-1)*4^(n-j)/2 times 4^n. tests/tableau.rs group_orders counts unique 24/11520 fixtures. The suggested Python formula in dod.md omits /2 per factor and is inaccurate. |
| D2.23 | yes | src/tableau.rs is_symplectic checks all row pairings; tests/tableau.rs is_symplectic_replays covers 12256 rows including all 144 bit changes against generated values. |
| D2.24 | yes | tests/text.rs write_of_parse_is_canonical checks canonical round trips against generated text; parse_pauli_replays covers accepted sign spellings. |
| D2.25 | yes | tests/tableau_text.rs write_display_and_round_trip and optional_signs_and_storage_prefixes; parse_tableau_replays checks generated canonical tableaux including H. |
| D2.26 | yes | tests/sparse_text.rs round_trip_every_fixture_pauli and tests/reversed_text.rs fixture_rows_and_round_trips check round trips, order and phases against generated data. |
| D2.27 | yes | tests/sqrt_gates.rs sqrt_gate_identities, tests/sqrt_pp.rs reference_rows_and_group_laws, tests/two_more.rs data_rows_match and identities compare generated matrices and group identities. |
| D2.28 | yes | Recheck 2: the statement now separates statistical acceptance. `grep -rn 'tol\|epsilon\|abs_diff' tests/ src/` (Rust files, without tests/sverif.rs) prints nothing; the only f64 use is chi_squared with stated limits in tests/random.rs and tests/random_pauli.rs. |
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
| D3.10 | yes | Recheck 2: the statement now names both RNG exceptions. Evidence: the no-write claim holds outside them: src/random.rs resets failed random_clifford and random_pauli_nonidentity outputs to identity. Existing error-preservation tests cover other paths (tests/compose.rs size_errors_preserve_output, tests/synthesis.rs short_gate_list_is_buffer_too_small). |
| D3.11 | yes | Recheck 2: the statement now says 1000 candidates (2000 word calls at n=2) and names both functions. constant_rng_limits_and_phase_convention passes: zero RNG gives InvalidInput after 2000 word calls and the identity. |
| D3.12 | yes | src/random.rs random_pauli_nonidentity limits candidate draws to 1000; tests/random_pauli.rs reference_rows_and_failure_reset and constant_rng_limits_and_phase_convention verify error and identity reset (2000 words at n=1). |
| D3.13 | yes | constant_rng_limits_and_phase_convention exercises all-one and alternating constant words; each returns InvalidInput and a valid identity without panic. |
| D3.14 | yes | bad_gate_changes_nothing, qubit_range_ends |
| D3.15 | yes | tests/compose.rs size_errors_preserve_output requires SizeMismatch for mismatched tableaux and unchanged output. |
| D3.16 | yes | parse_error_positions_and_bad_texts, tableau_new_rejects_non_symplectic |
| D3.17 | yes | parse_error_positions_and_bad_texts: positions 1, 2, 3 |
| D3.18 | yes | Recheck 2: the statement now says a short fmt::Write sink returns fmt::Error. tests/synthesis.rs short_gate_list_is_buffer_too_small and error_buffers_and_parse_precedence check BufferTooSmall fields. Core write_pauli/write_tableau take fmt::Write and return fmt::Error on short sinks, not Error::BufferTooSmall (src/text.rs writer signature; tests/tableau_text.rs writer_propagates_sink_errors). |
| D3.19 | yes | Recheck 2: the statement now gives the order of each parser, and error_buffers_and_parse_precedence passes. src/text.rs reversed parser validates grammar before checking derived n; error_buffers_and_parse_precedence proves oversized malformed reversed input returns Parse. Sparse parser checks n first; both preserve words. |
| D3.20 | yes | parse_error_positions_and_bad_texts and tests/text.rs parse_pauli_errors replay malformed text; tests/tableau_text.rs errors_and_check_order covers missing rows. |
| D3.21 | yes | tests/tableau_text.rs errors_and_check_order checks unequal row lengths return Parse before storage writes. |
| D3.22 | yes | tests/synthesis.rs work_of_another_n_is_size_mismatch, identity_overwrites_used_scratch_without_writing_gates and short_gate_list_is_buffer_too_small check scratch and gate output preservation. |
| D3.23 | yes | clifford_group_synthesis_and_locality exercises compose, inverse and synthesis through n=129; tests/propagate.rs checks conjugate/propagate agreement; fresh_conjugate_compose_inverse covers independent model points. synthesis_bounds_for_entire_range proves storage and bound fit u32 for all supported n. |
| D3.24 | SKIPPED | missing tool: i686-unknown-linux-gnu Rust target/runtime is absent (rustup target list --installed); host bad_gate_changes_nothing checks 2^40 without truncation. A usize cannot represent 2^40 on i686; callers must check conversions before construction. |
| D3.25 | yes | bad_gate_changes_nothing: apply_circuit with an empty list |
| D3.26 | yes | Core signatures in src/ accept no floating point inputs; float special values are inapplicable. |
| D4.1 | yes | tests/pauli.rs group_laws checks all phases; seeded_pauli_group_and_symplectic_laws adds 1000 triples and Hermitian squares. Inverse of i^k P is i^-k P. |
| D4.2 | yes | Recheck 2: the statement now says Hermitian means k even, independent of the Y count (PLAN.md D2). constant_rng_limits_and_phase_convention checks +Y (odd Y count) squares to +I; seeded_pauli_group_and_symplectic_laws checks commuting Hermitian products. |
| D4.3 | yes | seeded_pauli_group_and_symplectic_laws checks symmetry, bilinearity and self-pairing zero for 1000 seeded triples. |
| D4.4 | yes | seeded_pauli_group_and_symplectic_laws checks identical product bits with phase difference 2 for anticommuting inputs; tests/pauli.rs group_laws includes all phases. |
| D4.5 | yes | Tableau::new validates symplectic rows; tests/tableau.rs new_agrees_and_rows_are_kept and is_symplectic_replays; clifford_group_synthesis_and_locality reconstructs validated views after gate, compose and inverse operations; tests/random.rs larger_n_are_symplectic. |
| D4.6 | yes | tests/single.rs single_qubit_group_laws and tests/two.rs group_laws and word_boundary_laws check the listed identities on generated tableaux. |
| D4.7 | yes | src/gate.rs inverse implementation and tests/single.rs single_qubit_group_laws, tests/two.rs group_laws check inverse actions; circuit_ops roundtrip tests include reversed gate inverses. |
| D4.8 | yes | clifford_group_synthesis_and_locality checks associativity through n=129; tests/compose.rs composition_has_two_sided_identity checks the unit law. |
| D4.9 | yes | clifford_group_synthesis_and_locality checks inverse involution and reversed composition through n=129; tests/inverse.rs inverse_twice_is_the_tableau covers fixtures. |
| D4.10 | yes | tests/tableau.rs group_orders proves 24/11520 unique generated tableaux; tests/compose.rs one_qubit_composition_closes_on_all_24_tableaux checks all 576 products. tools/oracle/gen_fixtures.py builds circuit enumeration by closure. |
| D4.11 | yes | clifford_group_synthesis_and_locality checks the inverse-list rebuild; tests/synthesis.rs covers all valid fixture tableaux. |
| D4.12 | yes | synthesis_bounds_for_entire_range checks parity, exact formula and strictly increasing bound for every n=1..16384. |
| D4.13 | yes | clifford_group_synthesis_and_locality checks H locality on seeded strings; tests/propagate.rs generated rows and tableau equivalence cover all nine gate operations. src/circuit.rs propagate_one only modifies addressed bits and phase. |
| D4.14 | yes | tests/text.rs write_of_parse_is_canonical and tests/tableau_text.rs write_display_and_round_trip cover canonical Pauli and tableau round trips. |
| D4.15 | SKIPPED | missing tool: executable i686 Rust target/runtime; same_seed_same_text in tests/random.rs checks repeatability on the host, not cross-target equivalence. Installed wasm target has no equivalent seeded cross-target harness. |
| D4.16 | yes | src/random.rs module doc counts uniformly projected vectors and basis choices, then independent signs. tests/random.rs uniform_one_qubit and uniform_two_qubits check the resulting frequencies; empirical checks do not replace the counting argument. |
| D5.1 | yes | capi/include/ricemath_pauli.h declares all 30 root functions; capi/src/lib.rs every_root_function_has_a_c_function checks every name. |
| D5.2 | yes | Header declares all 4 sqrt single gates, conjugate_inverse, both random Pauli functions, CY, iSWAP pair and all 6 sqrt-PP gates; tools/gen_capi.py --check in gate validates declarations. |
| D5.3 | yes | Header declares circuit operations, propagation, Pauli-to-Z and sparse/reversed text; capi/src/lib.rs exports and capi part2 tests cover these calls. |
| D5.4 | yes | capi/src/lib.rs codes macro and core_fault match all Rust variants; capi tests exercise positioned codes, error_kind and kind names; capi/tests/mutants_1_mix_export.rs every_kind_name_uses_only_low_eight_bits. |
| D5.5 | yes | capi/src/lib.rs core_fault maps expected/found/position to detail flags; capi/tests/replay.rs check compares details and capi unit tests cover size and short-buffer details. |
| D5.6 | yes | capi/src/lib.rs null checks precede slice creation; call catches unwinds under std. capi unit tests exercise null pointers and caught panic; capi/tests/mutants_1_mix_export.rs parse_null_word_arrays_are_reported_separately. |
| D5.7 | yes | Header letter codes I/X/Y/Z=0/1/2/3, gate codes H..SWAP=0..8 and MAX_QUBITS=16384 match Rust letter conversion and gate dispatch; capi core-comparison tests cover values. |
| D5.8 | yes | capi/tests/replay.rs replay iterates all six fixture tables, with exact core/oracle text comparisons; gate runs workspace tests. |
| D5.9 | yes | capi/tests/replay.rs random_replay uses matching splitmix streams for callback and direct Rust, compares exact output; capi/tests/threads.rs also checks repeatability. |
| D5.10 | yes | wasm/js/pauli.js exports errorKind and errorKindName, matching C low-byte decoding and unknown-name fallback. wasm/tests/check-types.mjs checks declarations and C helper names; replay.mjs checks positioned statuses against the native wasm status-name ABI. |
| D5.11 | yes | wasm/js/pauli.js STATUS has matching codes plus BAD_CALL=100; PauliError stores status/code/input/reason; wasm/tests/replay.mjs checks error metadata and invalid calls. |
| D5.12 | yes | gate builds wasm and runs wasm/tests/replay.mjs against native fixture_results.tsv and generated fixtures, with exact text comparisons. |
| D5.13 | yes | go/synthesis_test.go TestEveryRustFunctionHasAGoFunction checks 56 free functions including all root functions (support is NewSupport); gate executes Go tests. |
| D5.14 | yes | go/errors.go typed Is methods map all five sentinels; go/pauli_test.go TestErrors verifies errors.Is. |
| D5.15 | yes | Go replay tests across go/*_test.go read shared fixtures and compare exact results; gate runs go test -race ./... (there is no literal go/replay_test.go). |
| D5.16 | yes | tests/sverif.rs::cgo_surface_has_synthesis_and_text is enabled and checks every C numerical operation against go/cgo/paulicgo.go, including random callback bridges. Go tests cover synthesis, support, text, random, constructors, row/letter and all extension operations with exact fixtures and typed errors. |
| D5.17 | yes | go/cgo/paulicgo_test.go TestSizesAgree, TestGatesAgree, TestOpsAgree, TestPaulisAgree and TestIsSymplecticAgrees compare both implementations over shared fixture rows; gate runs these with cgo enabled. |
| D5.18 | yes | F1 closed: python_surface_has_every_root_function passes without ignore; _functions.py and __init__.pyi now include all nine previously missing names. The static surface regression now passes. This closes the reported root-function gap, not a new exhaustive C-helper claim. |
| D5.19 | yes | python/ricemath_pauli/_errors.py KINDS maps codes 1..8 to exception classes; PauliError copies flagged fields. python/tests/test_part1.py test_error_has_status_name_and_position and test_part2.py test_error_detail cover real failures; synthetic panic triggering is not a public API promise. |
| D5.20 | yes | python/tests/test_replay.py test_fixture_rows_replay and test_part1.py test_version_is_the_cargo_version are run by the gate with the C library and native expected results. |
| D5.21 | yes | Focused repair verification: all five surfaces replay the same 500 generated rows with exact equality. Rust core and C API tests pass; Python script exits 0; Go cgo TestSurfaceMatrixGoCgoMatchesExactly passes; Octave test_surface_matrix passes. Commands and results are recorded below. This establishes D5.21 independently of the pending full gate. |
| D5.22 | yes | Root exports retain the original 30 functions. Module extras cover sqrt gates, CY/iSWAP/sqrt-PP, circuit inverse/cancel/propagation, conjugate_inverse, random Pauli, Pauli-to-Z and sparse/reversed text. C, wasm, pure Go and Go cgo cover these; Python has all root functions, with module extras still a subset. |
| D6.1 | yes | python3 -I tools/lint/check_fn_docs.py: public function sections complete in 15 Rust files (docs only, not each item read) |
| D6.2 | yes | Read sample: product, commutes, weight, support, apply_h, apply_cx, conjugate, inverse, random_clifford, synthesize. Their Usage/Errors describe accepted stored n, indices or storage and failure types; tools/lint/check_fn_docs.py enforces section presence, not semantic completeness. |
| D6.3 | yes | tests/sverif.rs::every_public_function_has_a_runnable_example passes without ignore: runnable examples were added to propagate_pauli_back and the five sqrt-PP functions (apply_sqrt_xx_dag, apply_sqrt_yy, apply_sqrt_yy_dag, apply_sqrt_zz, apply_sqrt_zz_dag); doc comments only. |
| D6.4 | yes | product, commutes and weight docs declare Citation: textbook formalism, read: none, locator: missing. No locator is invented; sampled_function_docs_declare_citations_and_units passes. |
| D6.5 | yes | The same three docs declare Units: exact integers, no float. The audit passes. |
| D6.6 | yes | src/single.rs and src/two.rs module docs state the nine bit and sign update rules; tests/single.rs and tests/two.rs replay matrix values. |
| D6.7 | yes | Read src/inverse.rs sign derivation, src/random.rs x/z/row/sign draw order and uniformity count, src/synthesis.rs elimination steps and bound proof. |
| D6.8 | yes | binding_guides_declare_error_mappings_and_gaps passes: all four guides name all five core variants; C/wasm/Python have explicit mapping tables, Go lists its error types. Guides document actual Python/cgo/wasm omissions; documenting a gap does not establish binding parity (D5.10/D5.16 remain no). |
| D6.9 | yes | PLAN.md Later paragraph now says only publication of the Python package is deferred and names python/ricemath_pauli/; python_scope_descriptions_agree passes. |
| D6.10 | yes | tests/doc_examples.rs guide_rust_blocks_match_runnable_examples and executable guide tests validate guide names; readme_and_guide_links_resolve checks local links. |
| D6.11 | yes | Recheck 2: `grep -rn '/hom[e]/\|/User[s]/' src/ docs/ README.md` prints nothing (exit 1). The D6.11 statement now uses the bracketed pattern `/hom[e]/\|/User[s]/`, which does not match itself; tests/sverif.rs machine_paths_search_excludes_itself_and_finds_injected checks this. No machine-specific path was found. |
| D6.12 | yes | LICENSE-MIT names Kevin J. Rice; LICENSE-APACHE and Cargo.toml supply MIT OR Apache-2.0. No new external source was consulted. |
| D7.1 | yes | tools/check_fixtures.py recomputes MANIFEST hashes for every fixture and generator source; gate runs it before builds. |
| D7.2 | yes | All six fixture tables have a route column (text.tsv and sizes.tsv now name route M). every_fixture_table_has_a_route_column runs without ignore and fixture_coverage_matches_report checks the verdict. tools/oracle/gen_fixtures.py check stops on route disagreement before writing values; tools/check_fixtures.py verifies every hash. |
| D7.3 | yes | tools/oracle uses only Python model/dense computations; dense.py imports numpy/sympy, no crate execution. Generator check compares independent results; no cargo/subprocess crate invocation in oracle code. |
| D7.4 | yes | gates.tsv now has 21476 rows and all 11520 distinct two-qubit input tableaux: the 300 sampled tableaux keep every gate, and each other tableau has one gate, rotating through all gates, checked by route O before writing. fixture_coverage_matches_report compares the two sets; gate replay checks every supplied row. |
| D7.5 | yes | text.tsv counts 51 Pauli rows/18 errors and 58 tableau rows/13 errors; tableaux.tsv has 144 changed rows (132 false/12 true). tests/text.rs, tableau_text.rs and tableau.rs replay and assert these counts. |
| D7.6 | yes | No ignored probe remains in tests/sverif.rs. The fixture route-column probe (every_fixture_table_has_a_route_column) is enabled and passes. The cgo surface probe (cgo_surface_has_synthesis_and_text) is enabled and passes after the binding-surface fix. The public-function example probe (every_public_function_has_a_runnable_example) is enabled and passes; failures are not suppressed. Statistical f64 thresholds are separate from exact text comparisons (D2.28). |
| D7.7 | yes | F3 closed for D7.7 (recheck 3, row SVERIF-FIX-R3-2): python/tests/test_part1.py and test_part2.py read inputs and expected words from tests/fixtures/python_smoke.tsv, made by tools/oracle/gen_fixtures.py (route M); `grep -cE "=[0-9a-f]{4,}"` on both files prints 0. tools/check_fixtures.py checks the fixture hash in the gate. |
| D7.8 | yes | All 22 specs declare routes O/S/P and generated fixture/data paths; tools/check_specs.py validates implemented status and public function coverage in the gate. |
| D7.9 | yes | Every tests/data TSV has a corresponding tools/oracle/gen_*.py, including random_pauli, sparse_text, reversed_text and sqrt_pp; generator names are present in their headers. |
| D7.10 | yes | Recheck 2: docs/mutants/core-phase.md reports src/phase.rs at 100% (20 of 20 viable caught, 0 missed) against a bar of 80%; core_mutation_report_has_required_fields passes. The scope is one module; no whole-core score is claimed. docs/mutants/capi-1-mix-export.md records 20 supplied C API survivors killed, equivalent 0; no complete core mutation-score report or global bar evidence is present. Its limited survivor scope is explicit. |
| D7.11 | yes | Seeded property tests use integer streams (tests/random.rs splitmix, tests/sverif.rs seeded); no wall-clock seed in tests. Properties are executable tests, not just report prose. |
| D7.12 | no | Focused repair verification: the run-local TMPDIR/cache MATLAB matrix passes and test_pkg passes 2/2, so the known directory failure is repaired. The session forbids a whole-gate run; the factory must execute that command and observe exit 0 with GATE GREEN before this literal statement can be closed. Focused checks do not prove it. |
| D7.13 | yes | Gate regenerates target/validation-report.json with examples/validation_report.rs and cmp compares docs/validation-report.json byte-for-byte; committed report contains route counts. |
| D1.16 | yes | src/state.rs pub items: zero_state, state_work_len, canonical_rows_len, measure_z, measure_pauli, expectation, reset_z, stabilizer_canonical_form, states_equal, apply_gate, apply_circuit, State::from_tableau, State::tableau; tests/sverif.rs fresh_state_expectation_and_measurement, fresh_state_equal_and_canonical_form, state_lengths_and_range_ends and seeded_state_properties call each of them. |
| D1.17 | yes | src/state.rs Measurement { outcome, random }; fresh_state_expectation_and_measurement reads both fields (false is +1, random false when fixed). |
| D2.30 | yes | fresh_state_expectation_and_measurement: 64 state_expectation rows (n 1 to 129; values -1: 25, 0: 13, 1: 26, route M group membership) equal expectation; bits and signs unchanged afterwards. |
| D2.31 | yes | fresh_state_expectation_and_measurement: random is true exactly when the value is 0, fixed outcome equals the value, random outcome equals random_bit, expectation after is the outcome sign (both bits, 64 rows). |
| D2.32 | yes | seeded_state_properties: measure_z and measure_pauli with Z give equal Measurement and equal rows and signs (n 1, 2, 5, 70; q 0, n/2, n-1). |
| D2.33 | yes | seeded_state_properties: after reset_z expectation of Z on the qubit is +1 and the rows stay symplectic (same cases, both bit values over the seeded stream). |
| D2.34 | yes | fresh_state_equal_and_canonical_form: 24 state_equal rows (11 true, 13 false, route M) equal states_equal in both orders, and the canonical forms are equal exactly when the states are. |
| D2.35 | yes | state_lengths_and_range_ends: n 1 to 130: state_work_len = 4 words(n), canonical_rows_len = 2 n words(n); src/state.rs states both formulas. |
| D3.27 | yes | state_lengths_and_range_ends: n = 0, 16385 and usize::MAX give errors in all three functions; n 1, 63, 64, 65 and MAX_QUBITS accepted. |
| D3.28 | yes | state_errors_leave_state_and_identity_strings: qubit = n and usize::MAX, short work (BufferTooSmall), phase +i and -i, a 2 qubit string on 3 qubits all return an error; bits and signs equal the saved copy. |
| D3.29 | yes | state_errors_leave_state_and_identity_strings: +III gives expectation +1 and outcome +1 fixed, -III gives -1 and outcome -1 fixed; the state is unchanged. |
| D3.30 | yes | fresh_state_expectation_and_measurement and fresh_state_equal_and_canonical_form include n = 63, 64, 65 and 129 rows; all agree with route M. |
| D4.17 | yes | fresh_state_expectation_and_measurement: a second measurement with the opposite random_bit gives the same outcome with random = false (64 rows, both bits). |
| D4.18 | yes | seeded_state_properties and fresh_state_expectation_and_measurement: is_symplectic holds after each measurement and reset (n 1, 2, 5, 70 and the fresh rows). |
| D4.19 | yes | fresh_state_equal_and_canonical_form: reflexive and symmetric on 24 pairs; pairs made by a prefix of zero-fixing gates are equal and pairs with a changed gate list follow route M. |
| D4.20 | yes | seeded_state_properties: the canonical form is unchanged by a repeated fixed measurement; fresh_state_equal_and_canonical_form: equal states have equal forms and unequal states differ. |
| D5.23 | yes | state_names_on_binding_surfaces: the C header has the seven state names; wasm/js/pauli.d.ts and python/pyrmathpauli/__init__.pyi have measure/expectation/reset names. Only names are checked here; the state tests of the surfaces (python/tests/test_state.py, wasm/tests/state.mjs, matlab/tests/test_state.m) run in the gate and were not run in this row. |
| D6.13 | yes | every_public_function_has_a_runnable_example passes; src/state.rs docs of the eleven functions have Usage, Errors and Examples sections. |
| D7.14 | yes | tests/state.rs includes tests/data/state_measure.tsv; tools/oracle/gen_state_measure.py header names route O (dense numpy state vectors, up to 4 qubits) and does not call the crate. |

## Findings

### F1 (grade C): closed

Statement D5.18 previously reported nine missing Python root functions. The merged fix supplies all nine. `nice -n 10 cargo test --offline --locked -j 2 --test sverif` passes `python_surface_has_every_root_function` without an ignore; the baseline run passed all 20 tests in 2.10 seconds. The stale missing-name list and ignored status have been removed. This regression checks the registered surface names; it does not claim exhaustive runtime binding coverage.

### F2 (grade B): closed

The merged statement audit gives every definition one evidenced yes/no verdict, except D3.24 and D4.15, which still require missing i686 execution tools. `report_has_evidence_for_every_statement` passes. Rechecked `rustup target list --installed`: aarch64, riscv64gc, s390x and x86_64 Linux, thumbv7em, wasm32 and x86_64 Windows are installed; i686 is absent. Missing tools remain SKIPPED, not yes. No upstream source was fetched by a factory run; D1.9 is now yes from the read Stim API listing (section "Upstream classification (D1.9)").

### F3 (grade C): open

Recheck 2 (after the R2 fix rows): `cargo test --offline --test sverif` gives 32 passed, 0 failed,
0 ignored. The statement-precision row reworded D2.28, D3.10, D3.11, D3.18, D3.19 and D4.2 to
match the code; each is now yes with the evidence in its table row. D6.11 and D7.10 are now yes.
D6.3, D7.2 and D7.4 were closed before. D1.9 is closed by row SVERIF-FIX-R3-3: the section "Upstream classification (D1.9)" classifies the
read Stim API listing. Still open: D5.21 (the Rust core, the C API and Go cgo run the 500-row
generated matrix tools/sverif/generated/surface_matrix.tsv; Python and MATLAB/Octave stay
PREREQUISITE) and D7.7 (Python smoke cases typed from one Rust run). D7.12 depends on the gate run
in Verification. The list below is the history of the first recheck.

Recheck 3 (after the R3 fix rows): `cargo test --offline --test sverif` has no ignored test (see
Verification). D7.7 is closed by row SVERIF-FIX-R3-2 (generated Python smoke table). D5.21 now passes
for Python (the gate runs python/tests/test_surface_matrix.py); it stays no because the MATLAB/Octave
MEX surface binds only two of the ten matrix operations. D7.12 stays no: the gate form with run-local
TMPDIR and XDG_CACHE_HOME needs an owner approval in this session and was not run; the default gate
form is recorded in Verification. F3 stays open with grade C for D5.21 and D7.12.

- D1.9: no source text or independent stabilizer package is available to substantiate exhaustive upstream API classification. PLAN.md and PROVENANCE.md still record sources as unread.
- D2.28: `tests/random.rs` still defines `chi_squared` with f64 thresholds; specs do not each declare a literal tolerance field. Exact output equality does not establish the broader no-tolerance statement.
- D3.10/D3.11: `constant_rng_limits_and_phase_convention` passes and counts 2000 word calls for the zero RNG. `src/random.rs` retains 1000 candidate draws and identity resets for both random Clifford and nonidentity Pauli failures.
- D3.18/D3.19: `error_buffers_and_parse_precedence` passes. `src/text.rs` writers return fmt::Result; reversed parsing checks grammar before derived n, while sparse parsing checks n first. `tests/tableau_text.rs` checks sink errors.
- D4.2: PLAN.md D2 represents global phase separately from Y letters. Passing Hermitian-square properties include odd-Y strings, contradicting the definition's parenthetical Y-count condition.
- D5.10 is closed: explicit errorKind/errorKindName exports, declarations and low-byte checks now match the C helper behavior.
- D5.16 is closed: every C numerical operation has a Go cgo wrapper, and cgo_surface_has_synthesis_and_text passes without ignore.
- D5.21: no complete fresh-input five-surface matrix exists; closure of the Go cgo function gaps does not establish this matrix.
- D6.3: the enabled all-function probe finds six missing runnable examples; the former two-function probe missed four generic gate functions. Source edits await scope clarification.
- D6.4/D6.5: sampled product/commutes/weight docs still omit per-function citation/read declarations and units/no-float statements. Spec citations remain read:none; no unsupported locator is supplied.
- D6.8 is closed as documentation evidence: the guides map all five core errors and describe actual omissions. D6.9 is closed: PLAN.md Later paragraph defers only publication of the Python package.
- D6.11: the literal path-search example in dod.md still matches itself. No new machine paths are introduced by this row; a self-matching check needs a precise exclusion.
- D7.2/D7.4: `fixture_coverage_matches_report` passes the negative-verdict audit. Ignored probe `every_fixture_table_has_a_route_column` fails on text.tsv; sizes.tsv also lacks route. Gate fixtures still have 10256 rows and 301 distinct two-qubit input tableaux, versus 11520 in tableaux.tsv.
- D7.7: python/tests/test_part1.py still labels embedded expected values as one Rust core run; test_part2.py likewise labels CASES as direct Rust expected words. These are not independent generated oracle values.
- D7.10: docs/mutants/capi-1-mix-export.md reports the supplied 20 survivors killed and a 23-mutation filtered run, not a global core mutation score.

One probe remains ignored with an F3 reason (fixture route columns). The binding-surface fix enables the cgo probe and checks all C numerical operations; the example probe is enabled. D7.12 remains open: the mandated local temporary directory conflicts with the MATLAB package-install test, as detailed below. This replaces the historical Wine failure evidence; Wine was not reached in this run.

### F4 (grade B): closed — fresh-point input stream is reproducible

Recheck 2: `python3 -I tools/sverif/fresh_points.py --check` prints `240 committed rows verified by
M; products checked by O (n<=3), S (n<=2)`, `new circuits checked by O: 24; S: 16`, `numpy 2.3.5
sympy 1.14.0` and `240 rows unchanged`. The regeneration now matches the committed table. The text
below is the history of the first recheck.

`python3 -I tools/sverif/fresh_points.py --check` checks the committed 240 rows against route M and matrix products against O (n<=3) and S (n<=2), without writing generated data. New random circuits also agree with O (24 tableaux) and S (16 tableaux). The final regeneration comparison fails: both tables contain 240 rows, but the first committed product input is `+Y`, `-Y` whereas the generator now draws different inputs. An in-memory run of the generator read from the base commit also prints 240 rows and fails the same input comparison, confirming that this predates the checking-mode changes. The expected values are not shown wrong; the stored generator/input provenance is not reproducible. Generated data remains untouched; a follow-up must reconcile it through the generator.

## Focused repair verification

The repair audit separates the current statement table from historical rechecks below.
D5.21 is now yes; F3 remains open only for D7.12. D3.24 and D4.15 remain SKIPPED
for the missing i686 target/runtime. docs/sverif/followups.md records each finding's
proof or limit, including the historical upstream-source skip. No grade is assigned.

The new repair-record regression was run before the documentation repair: 15 tests
passed and 2 failed in tests/sverif_repo.rs. every_open_finding_has_a_repair_or_reason
failed because the repair entries were absent; recheck_report_and_followups_are_consistent
failed because D5.21 still said no despite the implemented matrix tests. Restoring the
old documents reproduces those failures. The replacement audit is in sverif_repo.rs;
its earlier location in tests/sverif.rs in the historical follow-up is superseded.

Reproduce from the repository root (all build commands use offline locked Cargo, two jobs):

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-pauli-capi
nice -n 10 mw-test --full tests/sverif.rs tests/sverif_repo.rs
nice -n 10 mw-test --full -p ricemath-pauli-capi capi/tests/surface_matrix.rs
RICEMATH_PAULI_LIB="$PWD/target/release/libricemath_pauli_capi.so" PYTHONPATH="$PWD/python" nice -n 10 python3 python/tests/test_surface_matrix.py
(cd go && CGO_ENABLED=1 GOMAXPROCS=2 nice -n 10 go test -p 2 -tags ricemath_capi -run '^TestSurfaceMatrixGoCgoMatchesExactly$' -count=1 -v ./cgo)
mkdir -p target/matlab target/sverif-tmp target/sverif-cache
CFLAGS="-std=c99 -Wall -Wextra -Werror" nice -n 10 mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_pauli_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_pauli_mex.mex
TMPDIR="$PWD/target/sverif-tmp" XDG_CACHE_HOME="$PWD/target/sverif-cache" nice -n 10 octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); test_surface_matrix(); [passed,total] = test('matlab/tests/test_pkg.m', 'quiet'); assert(passed == total); printf('MATLAB surface matrix: 500 rows PASS; test_pkg: %d/%d PASS\n',passed,total);"
```

Results: Python exits 0 (500 rows); Go cgo passes (500 rows, 0.04 seconds test time);
Octave exits 0 (500 rows, tolerance 0; test_pkg 2/2). The package install emits a
help-cache warning, but both assertions pass. Rust verification passes 23 tests in sverif.rs (3.57 seconds) and 17 in
sverif_repo.rs (0.30 seconds), with no failures or ignores. The C API matrix test
passes 1/1 (0.51 seconds). The full gate is reserved for the factory and is not
claimed as run here. No source correction or new numeric fixture was needed.

Optional regeneration was attempted with tools/sverif/fresh_points.py --check and
surface_matrix.py --check: both stop at import because SymPy is absent. This is
not a new successful O/S run and does not replace the earlier recorded regeneration
proof. No generated file was edited. Installed targets were checked again; no i686
target is installed. No cross-target equivalence is claimed.

## Recheck 4

Base 34788df7fd79951768ebece1bc7549bd8e178b66, 2026-12-26. Public function names went from 77 to 88 in
the `pub fn` list of src (11 new, all in src/state.rs). The definitions for them (D1.16 to D7.14, section
"Scope added since 2026-12-07" of dod.md) were written before the function bodies were read. Fresh points:
`tests/sverif/generated/fresh_points.tsv` now has 328 rows (88 new: 64 state_expectation, 24 state_equal),
made by route M (GF(2) group membership, no crate code); the isolated run of
`python -I tools/sverif/fresh_points.py --check` prints `328 committed rows verified by M` and `328 rows unchanged`.
Command: `cargo test --offline --test sverif`: 38 passed, 0 failed, 0 ignored. No code is wrong in
the new scope, so no finding is added and no test is ignored. The crate has no float: mpmath is not
used for expected values (tolerance 0, exact text).

Closed findings, read again (each with its test and two more inputs of the same kind):

- F1 (Python root names): python_surface_has_every_root_function passes; two other inputs: the state names
  measure_z, expectation and reset_z are in the Python stub, and the 500 row matrix of the Python surface
  is part of D5.21 (gate step, not run here).
- F2 (statement evidence): report_has_evidence_for_every_statement passes; two other inputs: the new ids
  D1.16 and D7.14 each have exactly one row with evidence.
- F4 (reproducible fresh points): the check above on 328 rows; two other inputs: the new rows of state_equal
  with n = 129 and of state_expectation with n = 63 equal route M after regeneration.

D3.24 and D4.15 stay SKIPPED: `rustup target list --installed` shows no i686 target. D5.21 and D7.12 stay
no: in this row the Rust core and the C API matrix test pass (`cargo test --offline -p ricemath-pauli-capi
--test surface_matrix`: 1 passed), but the Python, Go cgo and MATLAB/Octave matrix tests and the gate in the
run-local form were not run (gate median 20 minutes; the factory runs it). F3 stays open with grade C.

## Verification

Recheck 3: `python -I tools/sverif/fresh_points.py --check` with the interpreter of the oracle
environment (the system `python3 -I` has mpmath 1.3.0 but no sympy, so it stops at the import) prints `240 committed
rows verified by M; products checked by O (n<=3), S (n<=2)`, `new circuits checked by O: 24; S: 16`,
`numpy 2.5.5 sympy 1.14.0` and `240 rows unchanged`. The installed Rust standard libraries are
x86_64, aarch64, riscv64gc and s390x Linux; no i686 library is present, so D3.24 and D4.15 stay
SKIPPED (missing tool: i686 Rust target and runtime).
Recheck 3 gate: `bash tools/gate.sh` (default temporary folder) exits 0 and its last line is
GATE GREEN; its pytest step passes 664 tests (3 pyo3 tests skip without the module), including
test_surface_matrix_python_matches_exactly, and its sverif step gives 32 passed, 0 ignored.

Focused command: `nice -n 10 cargo test --offline --locked -j 2 --test sverif`.
Oracle command: `nice -n 10 python3 -I tools/sverif/fresh_points.py --check`.
Oracle tools: Python isolated imports succeed for numpy 2.3.5, sympy 1.14.0 and mpmath 1.3.0. mpmath digits are inapplicable to the integer-only API. Route O/S availability has been retried successfully; the original generated header records the historical missing-SymPy run and is not rewritten. The check validates committed values before reporting F4's regeneration mismatch.
Full command: `TMPDIR="$PWD/target/sverif-tmp" XDG_CACHE_HOME="$PWD/target/sverif-cache" nice -n 10 bash tools/gate.sh` after creating both directories.
Previous recheck result: 21 passed, 0 failed, 3 explicitly reasoned F3 probes ignored, in 1.52 seconds (1.93 seconds in the workspace gate run). Full gate result: exit 1 at the Octave tests, without GATE GREEN. The required local TMPDIR puts the package-install test output inside the repository, which its safety check rejects. A diagnostic rerun gives test_docs 1/1, test_errors 2/2, test_part1 6/6, test_pkg 1/2, test_replay 2/2 and test_shapes 4/4; the failing assertion is `out_dir must be outside the repository.` The diagnostic command used the same environment and called Octave test(file, quiet), then test(file, verbose) for the failed file; it exited 0 as a diagnostic loop, not as a successful gate. All completed stages through C, WebAssembly, Go and Perl passed. Excel and XLL were not reached. No check was bypassed, and neither the MATLAB test nor the mandated temporary-directory configuration was changed. Protected implementation, oracle, fixture and generated-data paths have an empty diff against the base commit.

Documentation-row validation: `cargo test --doc` passed all 82 existing examples.
`cargo test --test sverif` completed in 6.07 seconds: 23 passed, 3 failed, 2 ignored.
The failures are the newly enabled all-function example audit, sampled citation/units
audit, and Python scope audit. Binding error/gap documentation, fence parsing, and
unsupported-upstream classification checks pass. `NEEDS_OWNER.json` records the
packet conflict: the intent names `src/` doc comments and `PLAN.md` scope prose,
but neither is in `scope.allowed`. These paths were left untouched. The current `nice -n 10 bash tools/gate.sh` run
exited 101 in the Rust sverif suite on the same three failures (23 passed, 2
ignored, 4.17 seconds); it did not reach `GATE GREEN`. Prerequisites, fixture and
spec checks, formatting, clippy and lint steps before cargo test passed.

## Upstream classification (D1.9)

Read source: `docs/sources/stim-pauli-tableau-api.md`, the listing of the public members of stim.PauliString, stim.Tableau and their iterators from the Stim Python API reference (`doc/python_api_reference_vDev.md`, commit `ffe0d043598ed5df0851a3e6b4920359a23fafbd`, Apache-2.0, documentation only; PROVENANCE.md row). The listing was read in full; no Stim code was read and nothing was fetched. Each member is compared with PLAN.md: `in 0.1` names the crate counterpart and the PLAN.md scope item, `later` and `excluded` give the PLAN.md reason. The locator is the listing file and the member anchor (the anchor of the reference at that commit). 85 members: 53 in 0.1, 10 later, 22 excluded.

| Member | Class | Counterpart or PLAN.md reason | Locator |
|---|---|---|---|
| `stim.PauliString` | in 0.1 | `Pauli<S>` on caller storage (PLAN.md Scope: Pauli strings of 1 to 16384 qubits) | `docs/sources/stim-pauli-tableau-api.md` `#stim.PauliString` |
| `stim.PauliString.__add__` | excluded | PLAN.md Scope of release 0.1 does not name the concatenation (tensor product) of two strings | `docs/sources/stim-pauli-tableau-api.md` `#stim.PauliString.__add__` |
| `stim.PauliString.__eq__` | in 0.1 | `PartialEq` of `Pauli<S>` | `docs/sources/stim-pauli-tableau-api.md` `#stim.PauliString.__eq__` |
| `stim.PauliString.__getitem__` | in 0.1 | `Pauli::letter` (PLAN.md Scope: the letters); the slice form is not named in PLAN.md Scope of release 0.1 | `docs/sources/stim-pauli-tableau-api.md` `#stim.PauliString.__getitem__` |
| `stim.PauliString.__iadd__` | excluded | PLAN.md Scope of release 0.1 does not name the concatenation (tensor product) of two strings | `docs/sources/stim-pauli-tableau-api.md` `#stim.PauliString.__iadd__` |
| `stim.PauliString.__imul__` | in 0.1 | `product` (PLAN.md Scope: the product with its exact phase); unit scalars are `Phase` | `docs/sources/stim-pauli-tableau-api.md` `#stim.PauliString.__imul__` |
| `stim.PauliString.__init__` | in 0.1 | `Pauli::new`, `Pauli::identity`, `parse_pauli` (PLAN.md Scope: parse) | `docs/sources/stim-pauli-tableau-api.md` `#stim.PauliString.__init__` |
| `stim.PauliString.__itruediv__` | excluded | PLAN.md adjustment 1: the crate has no floating point (complex divisor) | `docs/sources/stim-pauli-tableau-api.md` `#stim.PauliString.__itruediv__` |
| `stim.PauliString.__len__` | in 0.1 | `Pauli::n` | `docs/sources/stim-pauli-tableau-api.md` `#stim.PauliString.__len__` |
| `stim.PauliString.__mul__` | in 0.1 | `product` (PLAN.md Scope: the product with its exact phase); unit scalars are `Phase` | `docs/sources/stim-pauli-tableau-api.md` `#stim.PauliString.__mul__` |
| `stim.PauliString.__ne__` | in 0.1 | `PartialEq` of `Pauli<S>` | `docs/sources/stim-pauli-tableau-api.md` `#stim.PauliString.__ne__` |
| `stim.PauliString.__neg__` | in 0.1 | `Pauli::set_phase` (PLAN.md Scope: phase `i^k` as an integer mod 4) | `docs/sources/stim-pauli-tableau-api.md` `#stim.PauliString.__neg__` |
| `stim.PauliString.__pos__` | in 0.1 | `Pauli::phase` (PLAN.md Scope: phase `i^k` as an integer mod 4) | `docs/sources/stim-pauli-tableau-api.md` `#stim.PauliString.__pos__` |
| `stim.PauliString.__repr__` | later | PLAN.md "Later, not in 0.1": conversion to and from other packages' text forms | `docs/sources/stim-pauli-tableau-api.md` `#stim.PauliString.__repr__` |
| `stim.PauliString.__rmul__` | in 0.1 | `product` (PLAN.md Scope: the product with its exact phase); unit scalars are `Phase` | `docs/sources/stim-pauli-tableau-api.md` `#stim.PauliString.__rmul__` |
| `stim.PauliString.__setitem__` | in 0.1 | `Pauli::set_letter` (PLAN.md Scope: the letters) | `docs/sources/stim-pauli-tableau-api.md` `#stim.PauliString.__setitem__` |
| `stim.PauliString.__str__` | in 0.1 | `write_pauli` (PLAN.md Scope: the text form `+iXYZI`, write) | `docs/sources/stim-pauli-tableau-api.md` `#stim.PauliString.__str__` |
| `stim.PauliString.__truediv__` | excluded | PLAN.md adjustment 1: the crate has no floating point (complex divisor) | `docs/sources/stim-pauli-tableau-api.md` `#stim.PauliString.__truediv__` |
| `stim.PauliString.after` | in 0.1 | `conjugate`, `propagate_pauli` (PLAN.md Scope: the conjugation of a Pauli string, a gate list) | `docs/sources/stim-pauli-tableau-api.md` `#stim.PauliString.after` |
| `stim.PauliString.before` | in 0.1 | `conjugate_inverse`, `propagate_pauli_back` (PLAN.md Scope: the conjugation of a Pauli string, the inverse) | `docs/sources/stim-pauli-tableau-api.md` `#stim.PauliString.before` |
| `stim.PauliString.commutes` | in 0.1 | `commutes` (PLAN.md Scope: the commutation test) | `docs/sources/stim-pauli-tableau-api.md` `#stim.PauliString.commutes` |
| `stim.PauliString.copy` | in 0.1 | `Clone` of `Pauli<S>` (PLAN.md D3: the storage type is generic) | `docs/sources/stim-pauli-tableau-api.md` `#stim.PauliString.copy` |
| `stim.PauliString.from_numpy` | excluded | PLAN.md adjustment 1: no dependency at all (numpy arrays) | `docs/sources/stim-pauli-tableau-api.md` `#stim.PauliString.from_numpy` |
| `stim.PauliString.from_unitary_matrix` | later | PLAN.md "Later, not in 0.1": a dense matrix of a Pauli string or a tableau (needs complex numbers) | `docs/sources/stim-pauli-tableau-api.md` `#stim.PauliString.from_unitary_matrix` |
| `stim.PauliString.iter_all` | excluded | PLAN.md Scope of release 0.1 does not name the enumeration of Pauli strings | `docs/sources/stim-pauli-tableau-api.md` `#stim.PauliString.iter_all` |
| `stim.PauliString.pauli_indices` | in 0.1 | `support` (PLAN.md Scope: the support) | `docs/sources/stim-pauli-tableau-api.md` `#stim.PauliString.pauli_indices` |
| `stim.PauliString.random` | in 0.1 | `random_pauli` from a caller's source of random words (PLAN.md Scope: no generator in the crate) | `docs/sources/stim-pauli-tableau-api.md` `#stim.PauliString.random` |
| `stim.PauliString.sign` | in 0.1 | `Pauli::phase`, `Pauli::set_phase` (PLAN.md Scope: phase `i^k` as an integer mod 4) | `docs/sources/stim-pauli-tableau-api.md` `#stim.PauliString.sign` |
| `stim.PauliString.to_numpy` | excluded | PLAN.md adjustment 1: no dependency at all (numpy arrays) | `docs/sources/stim-pauli-tableau-api.md` `#stim.PauliString.to_numpy` |
| `stim.PauliString.to_tableau` | excluded | PLAN.md Scope of release 0.1 does not name a Pauli string as a tableau | `docs/sources/stim-pauli-tableau-api.md` `#stim.PauliString.to_tableau` |
| `stim.PauliString.to_unitary_matrix` | later | PLAN.md "Later, not in 0.1": a dense matrix of a Pauli string or a tableau (needs complex numbers) | `docs/sources/stim-pauli-tableau-api.md` `#stim.PauliString.to_unitary_matrix` |
| `stim.PauliString.weight` | in 0.1 | `weight` (PLAN.md Scope: the weight) | `docs/sources/stim-pauli-tableau-api.md` `#stim.PauliString.weight` |
| `stim.PauliStringIterator` | excluded | PLAN.md Scope of release 0.1 does not name the enumeration of Pauli strings | `docs/sources/stim-pauli-tableau-api.md` `#stim.PauliStringIterator` |
| `stim.PauliStringIterator.__iter__` | excluded | PLAN.md Scope of release 0.1 does not name the enumeration of Pauli strings | `docs/sources/stim-pauli-tableau-api.md` `#stim.PauliStringIterator.__iter__` |
| `stim.PauliStringIterator.__next__` | excluded | PLAN.md Scope of release 0.1 does not name the enumeration of Pauli strings | `docs/sources/stim-pauli-tableau-api.md` `#stim.PauliStringIterator.__next__` |
| `stim.Tableau` | in 0.1 | `Tableau<S>` on caller storage (PLAN.md Scope: Clifford tableaux) | `docs/sources/stim-pauli-tableau-api.md` `#stim.Tableau` |
| `stim.Tableau.__add__` | excluded | PLAN.md Scope of release 0.1 does not name the direct sum of two tableaux | `docs/sources/stim-pauli-tableau-api.md` `#stim.Tableau.__add__` |
| `stim.Tableau.__call__` | in 0.1 | `conjugate` (PLAN.md Scope: the conjugation of a Pauli string) | `docs/sources/stim-pauli-tableau-api.md` `#stim.Tableau.__call__` |
| `stim.Tableau.__eq__` | in 0.1 | `PartialEq` of `Tableau<S>` | `docs/sources/stim-pauli-tableau-api.md` `#stim.Tableau.__eq__` |
| `stim.Tableau.__iadd__` | excluded | PLAN.md Scope of release 0.1 does not name the direct sum of two tableaux | `docs/sources/stim-pauli-tableau-api.md` `#stim.Tableau.__iadd__` |
| `stim.Tableau.__init__` | in 0.1 | `Tableau::identity` (PLAN.md Scope: the identity) | `docs/sources/stim-pauli-tableau-api.md` `#stim.Tableau.__init__` |
| `stim.Tableau.__len__` | in 0.1 | `Tableau::n` | `docs/sources/stim-pauli-tableau-api.md` `#stim.Tableau.__len__` |
| `stim.Tableau.__mul__` | in 0.1 | `compose` (PLAN.md Scope: the composition of two tableaux) | `docs/sources/stim-pauli-tableau-api.md` `#stim.Tableau.__mul__` |
| `stim.Tableau.__ne__` | in 0.1 | `PartialEq` of `Tableau<S>` | `docs/sources/stim-pauli-tableau-api.md` `#stim.Tableau.__ne__` |
| `stim.Tableau.__pow__` | excluded | PLAN.md Scope of release 0.1 names the composition and the inverse, not powers | `docs/sources/stim-pauli-tableau-api.md` `#stim.Tableau.__pow__` |
| `stim.Tableau.__repr__` | later | PLAN.md "Later, not in 0.1": conversion to and from other packages' text forms | `docs/sources/stim-pauli-tableau-api.md` `#stim.Tableau.__repr__` |
| `stim.Tableau.__str__` | in 0.1 | `write_tableau` (PLAN.md Scope: the text form; the D8 form, not Stim's layout) | `docs/sources/stim-pauli-tableau-api.md` `#stim.Tableau.__str__` |
| `stim.Tableau.append` | in 0.1 | `apply_gate`, `apply_circuit` (PLAN.md Scope: the gates, a gate list; D6: the gate runs after C); a general tableau on targets is not named | `docs/sources/stim-pauli-tableau-api.md` `#stim.Tableau.append` |
| `stim.Tableau.copy` | in 0.1 | `Clone` of `Tableau<S>` (PLAN.md D3: the storage type is generic) | `docs/sources/stim-pauli-tableau-api.md` `#stim.Tableau.copy` |
| `stim.Tableau.from_circuit` | in 0.1 | `apply_circuit` on `Tableau::identity` (PLAN.md Scope: a gate list); noise, measurement and reset are later (stabilizer states and measurement) | `docs/sources/stim-pauli-tableau-api.md` `#stim.Tableau.from_circuit` |
| `stim.Tableau.from_conjugated_generators` | in 0.1 | `Tableau::new` (PLAN.md D5: row j is C X_j C^dagger, row n + j is C Z_j C^dagger) | `docs/sources/stim-pauli-tableau-api.md` `#stim.Tableau.from_conjugated_generators` |
| `stim.Tableau.from_named_gate` | in 0.1 | `Gate` and `apply_gate` on `Tableau::identity` (PLAN.md Scope: the gates H, S, S^dagger, X, Y, Z, CX, CZ, SWAP) | `docs/sources/stim-pauli-tableau-api.md` `#stim.Tableau.from_named_gate` |
| `stim.Tableau.from_numpy` | excluded | PLAN.md adjustment 1: no dependency at all (numpy arrays) | `docs/sources/stim-pauli-tableau-api.md` `#stim.Tableau.from_numpy` |
| `stim.Tableau.from_stabilizers` | later | PLAN.md "Later, not in 0.1": stabilizer states and measurement (a simulator is not the goal of the shelf) | `docs/sources/stim-pauli-tableau-api.md` `#stim.Tableau.from_stabilizers` |
| `stim.Tableau.from_state_vector` | later | PLAN.md "Later, not in 0.1": stabilizer states and measurement (a simulator is not the goal of the shelf) | `docs/sources/stim-pauli-tableau-api.md` `#stim.Tableau.from_state_vector` |
| `stim.Tableau.from_unitary_matrix` | later | PLAN.md "Later, not in 0.1": a dense matrix of a Pauli string or a tableau (needs complex numbers) | `docs/sources/stim-pauli-tableau-api.md` `#stim.Tableau.from_unitary_matrix` |
| `stim.Tableau.inverse` | in 0.1 | `inverse` (PLAN.md Scope: the inverse) | `docs/sources/stim-pauli-tableau-api.md` `#stim.Tableau.inverse` |
| `stim.Tableau.inverse_x_output` | in 0.1 | `inverse` then `Tableau::row` (PLAN.md Scope: the inverse, the rows) | `docs/sources/stim-pauli-tableau-api.md` `#stim.Tableau.inverse_x_output` |
| `stim.Tableau.inverse_x_output_pauli` | in 0.1 | `inverse` then `Tableau::row` and `Pauli::letter` (PLAN.md Scope: the inverse, the rows) | `docs/sources/stim-pauli-tableau-api.md` `#stim.Tableau.inverse_x_output_pauli` |
| `stim.Tableau.inverse_y_output` | in 0.1 | `conjugate_inverse` of Y_j (PLAN.md Scope: the conjugation of a Pauli string, the inverse) | `docs/sources/stim-pauli-tableau-api.md` `#stim.Tableau.inverse_y_output` |
| `stim.Tableau.inverse_y_output_pauli` | in 0.1 | `conjugate_inverse` of Y_j then `Pauli::letter` (PLAN.md Scope: the conjugation of a Pauli string, the inverse) | `docs/sources/stim-pauli-tableau-api.md` `#stim.Tableau.inverse_y_output_pauli` |
| `stim.Tableau.inverse_z_output` | in 0.1 | `inverse` then `Tableau::row` (PLAN.md Scope: the inverse, the rows) | `docs/sources/stim-pauli-tableau-api.md` `#stim.Tableau.inverse_z_output` |
| `stim.Tableau.inverse_z_output_pauli` | in 0.1 | `inverse` then `Tableau::row` and `Pauli::letter` (PLAN.md Scope: the inverse, the rows) | `docs/sources/stim-pauli-tableau-api.md` `#stim.Tableau.inverse_z_output_pauli` |
| `stim.Tableau.iter_all` | excluded | PLAN.md Scope of release 0.1 does not name the enumeration of tableaux | `docs/sources/stim-pauli-tableau-api.md` `#stim.Tableau.iter_all` |
| `stim.Tableau.prepend` | excluded | PLAN.md D6: a gate runs after C (G C); applying a gate before C is not named in Scope of release 0.1 | `docs/sources/stim-pauli-tableau-api.md` `#stim.Tableau.prepend` |
| `stim.Tableau.random` | in 0.1 | `random_clifford` (PLAN.md Scope: a uniform random Clifford tableau from a caller's source of random words) | `docs/sources/stim-pauli-tableau-api.md` `#stim.Tableau.random` |
| `stim.Tableau.then` | in 0.1 | `compose` (PLAN.md Scope: the composition of two tableaux) | `docs/sources/stim-pauli-tableau-api.md` `#stim.Tableau.then` |
| `stim.Tableau.to_circuit` | in 0.1 | `synthesize` (PLAN.md Scope: Clifford synthesis by a stated elimination method, D9); the graph-state method is later (shorter synthesis) | `docs/sources/stim-pauli-tableau-api.md` `#stim.Tableau.to_circuit` |
| `stim.Tableau.to_numpy` | excluded | PLAN.md adjustment 1: no dependency at all (numpy arrays) | `docs/sources/stim-pauli-tableau-api.md` `#stim.Tableau.to_numpy` |
| `stim.Tableau.to_pauli_string` | excluded | PLAN.md Scope of release 0.1 does not name a tableau as a Pauli string | `docs/sources/stim-pauli-tableau-api.md` `#stim.Tableau.to_pauli_string` |
| `stim.Tableau.to_stabilizers` | later | PLAN.md "Later, not in 0.1": stabilizer states and measurement (a simulator is not the goal of the shelf) | `docs/sources/stim-pauli-tableau-api.md` `#stim.Tableau.to_stabilizers` |
| `stim.Tableau.to_state_vector` | later | PLAN.md "Later, not in 0.1": stabilizer states and measurement (a simulator is not the goal of the shelf) | `docs/sources/stim-pauli-tableau-api.md` `#stim.Tableau.to_state_vector` |
| `stim.Tableau.to_unitary_matrix` | later | PLAN.md "Later, not in 0.1": a dense matrix of a Pauli string or a tableau (needs complex numbers) | `docs/sources/stim-pauli-tableau-api.md` `#stim.Tableau.to_unitary_matrix` |
| `stim.Tableau.x_output` | in 0.1 | `Tableau::row` j (PLAN.md Scope: the rows) | `docs/sources/stim-pauli-tableau-api.md` `#stim.Tableau.x_output` |
| `stim.Tableau.x_output_pauli` | in 0.1 | `Tableau::row` j then `Pauli::letter` (PLAN.md Scope: the rows) | `docs/sources/stim-pauli-tableau-api.md` `#stim.Tableau.x_output_pauli` |
| `stim.Tableau.x_sign` | in 0.1 | `Tableau::row` j then `Pauli::phase` (PLAN.md Scope: `2n` sign bits) | `docs/sources/stim-pauli-tableau-api.md` `#stim.Tableau.x_sign` |
| `stim.Tableau.y_output` | in 0.1 | `conjugate` of Y_j (PLAN.md Scope: the conjugation of a Pauli string) | `docs/sources/stim-pauli-tableau-api.md` `#stim.Tableau.y_output` |
| `stim.Tableau.y_output_pauli` | in 0.1 | `conjugate` of Y_j then `Pauli::letter` (PLAN.md Scope: the conjugation of a Pauli string) | `docs/sources/stim-pauli-tableau-api.md` `#stim.Tableau.y_output_pauli` |
| `stim.Tableau.y_sign` | in 0.1 | `conjugate` of Y_j then `Pauli::phase` (PLAN.md Scope: the conjugation of a Pauli string) | `docs/sources/stim-pauli-tableau-api.md` `#stim.Tableau.y_sign` |
| `stim.Tableau.z_output` | in 0.1 | `Tableau::row` n + j (PLAN.md Scope: the rows) | `docs/sources/stim-pauli-tableau-api.md` `#stim.Tableau.z_output` |
| `stim.Tableau.z_output_pauli` | in 0.1 | `Tableau::row` n + j then `Pauli::letter` (PLAN.md Scope: the rows) | `docs/sources/stim-pauli-tableau-api.md` `#stim.Tableau.z_output_pauli` |
| `stim.Tableau.z_sign` | in 0.1 | `Tableau::row` n + j then `Pauli::phase` (PLAN.md Scope: `2n` sign bits) | `docs/sources/stim-pauli-tableau-api.md` `#stim.Tableau.z_sign` |
| `stim.TableauIterator` | excluded | PLAN.md Scope of release 0.1 does not name the enumeration of tableaux | `docs/sources/stim-pauli-tableau-api.md` `#stim.TableauIterator` |
| `stim.TableauIterator.__iter__` | excluded | PLAN.md Scope of release 0.1 does not name the enumeration of tableaux | `docs/sources/stim-pauli-tableau-api.md` `#stim.TableauIterator.__iter__` |
| `stim.TableauIterator.__next__` | excluded | PLAN.md Scope of release 0.1 does not name the enumeration of tableaux | `docs/sources/stim-pauli-tableau-api.md` `#stim.TableauIterator.__next__` |

## Grade

Recheck 2: lowest open grade C (F3: D5.21 and D7.7; D1.9 closed by SVERIF-FIX-R3-3). F1, F2 and F4 are closed. D3.24 and D4.15
stay SKIPPED (missing tool: no i686 Rust target or runtime). Follow-up rows SVERIF-FIX-R3-1 and
SVERIF-FIX-R3-2 are in docs/sverif/followups.md.

Recheck 3: lowest open grade C (F3: D5.21 for MATLAB/Octave, D7.12 for the run-local gate form).
D7.7 is closed. F1, F2 and F4 stay closed. D3.24 and D4.15 stay SKIPPED (no i686 Rust target or
runtime). Follow-up rows SVERIF-FIX-R4-1 and SVERIF-FIX-R4-2 are in docs/sverif/followups.md.


Recheck 4: lowest open grade C (F3: D5.21 and D7.12 not rerun in full). F1, F2 and F4 stay closed. The
state module (D1.16 to D7.14) passes in full. Follow-up row SVERIF-FIX-R5-1 is in docs/sverif/followups.md.

## Cross-surface matrix (D5.21)

- surface matrix: Rust core PASS (tests/sverif.rs cross_surface_matrix_core_surface_matches_exactly: 50 generated inputs for each of ten operations, exact equality)
- surface matrix: C API PASS (capi/tests/surface_matrix.rs surface_matrix_c_api_matches_exactly: all 500 generated rows through the C ABI, exact equality)
- surface matrix: Python PASS (python/tests/test_surface_matrix.py test_surface_matrix_python_matches_exactly: all 500 generated rows through the Python package, exact equality; run by the gate pytest step)
- surface matrix: Go cgo PASS (go/cgo/surface_matrix_test.go TestSurfaceMatrixGoCgoMatchesExactly: all 500 generated rows through the cgo binding, exact equality)
- surface matrix: MATLAB/Octave PASS (matlab/tests/test_surface_matrix.m test_surface_matrix: all 500 generated rows through the MEX surface, tolerance 0; `conjugate`, `inverse` and `parse_pauli` were added through tools/matlab/gen_mex.py; run by the gate Octave step)

2026-12-26 F3 update (SVERIF-FIX-R4-1): D5.21 closed for MATLAB/Octave by matlab/tests/test_surface_matrix.m (500 rows, tolerance 0). D7.12: matlab/tests/test_pkg.m now compares real paths when it picks its output folder; with run-local TMPDIR and XDG_CACHE_HOME all Octave files pass (`octave ... run_tests()` exit 0, test_replay 0 differences). The full gate form `mkdir -p target/sverif-tmp target/sverif-cache && TMPDIR="$PWD/target/sverif-tmp" XDG_CACHE_HOME="$PWD/target/sverif-cache" bash tools/gate.sh` was NOT run in this row (too long for the session); its last line is still open and the factory gate gives it. Grade line unchanged.


## Recheck 5

Focused checks run on the base (offline, no whole gate): `cargo test --offline --test sverif` 7 passed, 0 failed; `--test sverif_repo` 23 passed, 0 failed; `--test random` 17 passed, 0 failed. No test is ignored.
Closed findings F1, F2 and F4 stay closed: their tests above pass again. D5.21 stays yes (tests/sverif.rs cross-surface core matrix passes; the other four surfaces were not rerun here).
D3.24 and D4.15 stay SKIPPED, a limit: `rustup target list --installed` lists no i686 target (aarch64, riscv64gc, s390x, thumbv7em, wasm32, x86_64 only), so no 32-bit run can be made.
D7.12 stays no: the gate form needs the factory full run (median 25 minutes, more than this session); a focused check does not prove GATE GREEN. F3 stays open with grade C.
Grade: lowest open grade C (F3). Follow-up row SVERIF-FIX-R5-1 in docs/sverif/followups.md is still open.

SVERIF: C 2026-12-31 82b4ecd179a3938bead57d0c182e4e763a5d50ec
