KEY_TAIL: SVERIF-FIX-R3-1-BINDING-SURFACE-MATRIX
TITLE: Run the generated cross-surface matrix through all binding surfaces
SIZE: m
DEPENDS_ON: none
TEXT: F3, D5.21: replay the 500 rows of tools/sverif/generated/surface_matrix.tsv (50 inputs of each of ten operations) through the C API, Python, Go cgo and MATLAB/Octave surfaces with tolerance 0, and change each PREREQUISITE line of the report section Cross-surface matrix (D5.21) to PASS with the test name. No ignored test is turned on; cross_surface_matrix_core_surface_matches_exactly must keep passing. Do not edit the generated table by hand.
Files it may change: capi/tests/, python/tests/, go/cgo/, matlab/tests/, tests/sverif.rs, docs/sverif/report.md.
Limits: tests only.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given surface_matrix.tsv, When the C API surface test runs, Then every row gives the text of column o.
2. Given surface_matrix.tsv, When the Python and Go cgo surface tests run, Then every row gives the text of column o.
3. Given surface_matrix.tsv, When the MATLAB/Octave surface test runs, Then every row gives the text of column o.
4. Given the report, When cross_surface_matrix_core_surface_matches_exactly runs, Then no surface line says PREREQUISITE and D5.21 is yes.

KEY_TAIL: SVERIF-FIX-R3-2-PYTHON-GENERATED-EXPECTATIONS
TITLE: Replace typed Python smoke expectations with generated values
SIZE: m
DEPENDS_ON: none
TEXT: F3, D7.7: python/tests/test_part1.py holds a RUST string and test_part2.py holds CASES, both with expected hex words typed from one Rust core run. Move these expectations into a table made by a generator under tools/oracle/ (or compute them by a property) and read them from tests/fixtures/. No ignored test is turned on. Then set D7.7 to yes in the report with the evidence.
Files it may change: python/tests/, tools/oracle/, tests/fixtures/, docs/sverif/report.md.
Limits: tests only.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given python/tests/test_part1.py and test_part2.py, When they are read, Then no expected value is typed in the file.
2. Given the generator under tools/oracle/, When it runs in check mode, Then the Python fixture table is unchanged.
3. Given the Python tests, When pytest runs in the gate, Then every case passes against the generated table.

KEY_TAIL: SVERIF-FIX-R3-3-UPSTREAM-CLASSIFICATION
TITLE: Check the upstream function classification against a permitted source
SIZE: m
DEPENDS_ON: none
TEXT: F3, D1.9: the classification of Stim's public Pauli string and tableau functions is by name from PLAN.md only; no upstream source was read. Check it against a public function list that AGENTS.md permits (documentation, not code; no code read or written from memory), record the locator only after reading it, and update upstream_classification_requires_read_evidence to the new verdict. No ignored test is turned on. If no permitted source exists, keep D1.9 no and ask the owner to accept the PLAN.md-only scope.
Files it may change: PROVENANCE.md, docs/sverif/report.md, tests/sverif.rs.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given a permitted upstream function list, When each name is compared with PLAN.md, Then each is in scope or excluded with a PLAN.md reason.
2. Given PROVENANCE.md, When it is read, Then it names the source and locator that were read and states that no code was read.
3. Given the report, When upstream_classification_requires_read_evidence runs, Then the D1.9 verdict agrees with the recorded read evidence.
