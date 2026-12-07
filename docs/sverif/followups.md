KEY_TAIL: SVERIF-FIX-R2-1-BINDING-SURFACES
TITLE: Complete the missing Go cgo and wasm helper surfaces
SIZE: m
DEPENDS_ON: none
TEXT: F3, D5.10/D5.16: add missing C operations to Go cgo and explicit wasm C error-helper equivalents with declaration parity. Enable cgo_surface_has_synthesis_and_text; preserve caller storage and error mapping.
Files it may change: go/cgo/, wasm/js/, wasm/tests/, tests/sverif.rs, docs/sverif/report.md.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given the C header, When Go cgo exports are compared, Then every numerical operation has a wrapper and tests/sverif.rs::cgo_surface_has_synthesis_and_text passes without ignore.
2. Given invalid inputs and valid fixture rows, When Go cgo calls each added wrapper, Then go/cgo/paulicgo_test.go checks exact values and typed errors, including storage preservation.
3. Given C error helpers, When wasm wrappers and declarations are checked, Then wasm/tests/check-types.mjs and replay.mjs prove matching names and low-byte error mapping.

KEY_TAIL: SVERIF-FIX-R2-2-CROSS-SURFACE-PROOF
TITLE: Add bounded cross-surface and platform verification
SIZE: m
DEPENDS_ON: none
TEXT: F3, D5.21/D7.10/D7.12 and SKIPPED D3.24/D4.15: compare 50 generated inputs for ten operations through all five surfaces, establish a scoped core mutation score with survivor reasons, and retry i686 execution. Resolve the MATLAB package-test conflict with repository-local TMPDIR without weakening its outside-repository install check. Missing bindings must remain explicit prerequisites; do not claim a pass without them. No existing ignored test is enabled by this row.
Files it may change: tests/sverif.rs, tools/sverif/, matlab/tests/test_pkg.m, docs/sverif/report.md, docs/mutants/.
Limits: tests only.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given fresh oracle-generated inputs and all five surfaces, When the cross-surface check runs, Then tests/sverif.rs checks 50 inputs for each of ten named operations with exact equality and a runtime below one minute.
2. Given a documented core mutation scope, When its targeted tests run, Then docs/mutants/ records the score, bar and every survivor reason with commands that reproduce them; tests/sverif.rs validates the report fields.
3. Given an available i686 runner, When large-index conversion and fixed-word random cases run, Then tests/sverif.rs proves rejection without truncation and host agreement; otherwise both statements remain SKIPPED with the missing tool named.
4. Given repository-local TMPDIR and cache directories, When matlab/tests/test_pkg.m runs in tools/gate.sh, Then package installation still targets an outside-repository directory, both package tests pass, and the full gate reaches GATE GREEN without bypasses.

KEY_TAIL: SVERIF-FIX-R2-3-DOC-COVERAGE
TITLE: Complete function and binding documentation evidence
SIZE: m
DEPENDS_ON: none
TEXT: F3, D1.9/D6.3/D6.4/D6.5/D6.8/D6.9: enable every_public_function_has_a_runnable_example, add runnable examples, truthful citation/read declarations and units, document binding omissions and all five errors, and reconcile the stale Python scope prose. For upstream classification, obey PROVENANCE.md and the source denylist; never invent unread locators. If no licensed source is available keep D1.9 no with its reason.
Files it may change: src/ (doc comments only), docs/, README.md, CHANGELOG.md, PLAN.md (scope prose only), PROVENANCE.md, tests/sverif.rs.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given public functions, When doctests and tests/sverif.rs::every_public_function_has_a_runnable_example run, Then every function has a runnable example and the probe passes without ignore.
2. Given the sampled function docs, When tests/sverif.rs audits citation/read and units/no-float declarations, Then all sampled docs have truthful declarations without invented locators.
3. Given the binding guides and scope prose, When tests/sverif.rs audits them, Then guides state all five error mappings and actual API gaps, and Python scope descriptions agree.
4. Given upstream source restrictions, When API classification is reviewed, Then tests/sverif.rs checks that docs/sverif/report.md either cites licensed, actually read evidence or retains D1.9 as no.

KEY_TAIL: SVERIF-FIX-R2-4-FIXTURE-EVIDENCE
TITLE: Generate missing fixture coverage and independent Python expectations
SIZE: m
DEPENDS_ON: none
TEXT: F3, D7.2/D7.4/D7.7: enable every_fixture_table_has_a_route_column, generate route metadata and all two-qubit gate input tableaux, and replace embedded direct-Rust expectations with independent oracle-generated data. Every changed expected value must come from tools/oracle, with a regenerated MANIFEST; never type values by hand.
Files it may change: tools/oracle/, tests/fixtures/, tests/sverif.rs, python/tests/, docs/sverif/report.md.
Limits: tests only.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given regenerated fixtures, When tests/sverif.rs::every_fixture_table_has_a_route_column runs, Then it passes without ignore and tools/check_fixtures.py verifies every hash.
2. Given all 11520 two-qubit tableaux, When tests/sverif.rs::fixture_coverage_matches_report audits gate inputs, Then every tableau is covered and D7.4 is yes with exact replay evidence.
3. Given Python binding expected values, When the binding replay runs, Then python/tests/test_part1.py and test_part2.py obtain expectations from independent generated data, with phase and word-boundary edge cases.

KEY_TAIL: SVERIF-FIX-R2-5-STATEMENT-PRECISION
TITLE: Correct literal verification statements to match mathematical contracts
SIZE: m
DEPENDS_ON: none
TEXT: F3, D2.28/D3.10/D3.11/D3.18/D3.19/D4.2/D6.11: correct the verification definitions for statistical thresholds, RNG reset and candidate-versus-word counts, fmt sink errors, reversed parsing order, Hermiticity and the self-matching path search. Keep core behavior unchanged; retain tests that demonstrate the contracts. No ignored test is enabled by this row.
Files it may change: docs/sverif/dod.md, docs/sverif/report.md, tests/sverif.rs.
Limits: tests only.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given RNG reset and parsing failures, When tests/sverif.rs::constant_rng_limits_and_phase_convention and error_buffers_and_parse_precedence run, Then the definitions describe the observed candidate counts, resets, error types and ordering exactly.
2. Given odd-Y Hermitian strings and statistical tests, When tests/sverif.rs::seeded_pauli_group_and_symplectic_laws runs and threshold usage is audited, Then the definitions separate global phase from Y count and exact values from statistical acceptance.
3. Given a path-search example in the verification definition, When tests/sverif.rs checks machine paths, Then a precise exclusion prevents the example matching itself while an injected forbidden path is detected.

KEY_TAIL: SVERIF-FIX-R2-6-FRESH-REPRODUCIBILITY
TITLE: Restore reproducibility of generated fresh oracle inputs
SIZE: m
DEPENDS_ON: none
TEXT: F4: the checking mode verifies all 240 committed expected values but fails its regeneration comparison. Reconcile the deterministic input stream and generator through a generator-only data refresh or a documented restoration of the original stream. Never hand-edit expected values. No ignored Rust test is enabled by this row; the failing command is fresh_points.py --check.
Files it may change: tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, tests/sverif.rs, docs/sverif/report.md.
Limits: tests only.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given the committed generator and generated table, When python3 -I tools/sverif/fresh_points.py --check runs twice, Then both commands exit 0 and leave the generated file byte-for-byte unchanged.
2. Given independent O/S/M routes, When the generator checks fresh points, Then small dense/exact cases agree and tests/sverif.rs::fresh_product, fresh_commutes_symplectic_weight and fresh_conjugate_compose_inverse pass with no hand-entered values.
