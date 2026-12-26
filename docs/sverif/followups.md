KEY_TAIL: SVERIF-FIX-R5-1-GATE-FORM-AND-SURFACE-MATRIX
TITLE: Run the gate in the run-local form and set D5.21 and D7.12 from its result
SIZE: m
DEPENDS_ON: none
TEXT: F3, D5.21, D7.12: recheck 4 did not run the Python, Go cgo and MATLAB/Octave matrix tests or the whole gate in the run-local form (it is too long for the session of that row). Run `mkdir -p target/sverif-tmp target/sverif-cache && TMPDIR="$PWD/target/sverif-tmp" XDG_CACHE_HOME="$PWD/target/sverif-cache" bash tools/gate.sh`, and when it ends with GATE GREEN set D5.21 and D7.12 to yes in the report with the command and the last line, close F3, and update recheck_report_and_followups_are_consistent in tests/sverif.rs to the new verdicts. Do not edit src/. No ignored test is turned on.
Files it may change: docs/sverif/report.md, docs/sverif/followups.md, tests/sverif.rs.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given TMPDIR and XDG_CACHE_HOME under target/, When tools/gate.sh runs, Then it exits 0 and its last line is GATE GREEN.
2. Given the five surface lines of the section Cross-surface matrix, When check_surface_matrix_report runs, Then each line is PASS and D5.21 is yes.
3. Given the report, When recheck_report_and_followups_are_consistent runs, Then D5.21 and D7.12 are yes and F3 is closed.
