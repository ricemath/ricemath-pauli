KEY_TAIL: SVERIF-FIX-R4-1-MATLAB-SURFACE-MATRIX
TITLE: Run the generated cross-surface matrix through the MATLAB/Octave surface
SIZE: m
DEPENDS_ON: none
TEXT: F3, D5.21: the MEX surface binds apply_circuit and synthesis_bound only; product, commutes, symplectic_inner_product, weight, parse_pauli, conjugate, compose and inverse are in `python3 -I tools/matlab/gen_mex.py --list-skipped`. Bind these eight operations through the generator tools/matlab/gen_mex.py, replay the 500 rows of tools/sverif/generated/surface_matrix.tsv in an Octave test with tolerance 0, change the MATLAB/Octave line of the report section Cross-surface matrix (D5.21) to PASS with the test name, set D5.21 to yes and update check_surface_matrix_report in tests/sverif.rs. No ignored test is turned on. Do not edit the generated table by hand.
Files it may change: tools/matlab/, matlab/, tests/sverif.rs, docs/sverif/report.md.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given tools/matlab/gen_mex.py, When it runs with --list-skipped, Then none of the ten matrix operations is listed.
2. Given surface_matrix.tsv, When the Octave surface matrix test runs, Then every row gives the text of column o.
3. Given the report, When cross_surface_matrix_core_surface_matches_exactly runs, Then no surface line says PREREQUISITE and D5.21 is yes.

KEY_TAIL: SVERIF-FIX-R4-2-LOCAL-TMPDIR-GATE
TITLE: Make the gate pass with run-local temporary and cache folders
SIZE: m
DEPENDS_ON: none
TEXT: F3, D7.12: with TMPDIR and XDG_CACHE_HOME under target/ the Octave test matlab/tests/test_pkg.m fails with `out_dir must be outside the repository.` (first recheck); recheck 3 could not run this form. Let test_pkg.m choose an output folder that its safety check accepts when TMPDIR is inside the repository, without removing the check, then run the gate in the run-local form and set D7.12 to yes with the command and its last line. No ignored test is turned on.
Files it may change: matlab/tests/, docs/sverif/report.md.
Limits: tests only.
Pass when: `mkdir -p target/sverif-tmp target/sverif-cache && TMPDIR="$PWD/target/sverif-tmp" XDG_CACHE_HOME="$PWD/target/sverif-cache" bash tools/gate.sh` exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given TMPDIR inside target/, When matlab/tests/test_pkg.m runs, Then both of its tests pass.
2. Given an output folder inside the repository, When the safety check of test_pkg.m runs, Then it still rejects that folder.
3. Given run-local TMPDIR and XDG_CACHE_HOME, When tools/gate.sh runs, Then it exits 0 and its last line is GATE GREEN.
