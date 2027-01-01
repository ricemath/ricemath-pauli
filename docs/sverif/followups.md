# Repair record for the open verification findings

Each entry is repaired by proof or by an explicit limit. A limit records why the literal
check cannot be closed in this session; it does not turn a missing check into a pass.
Historical findings in report.md remain as history. Recheck 5 (2026-12-31): focused tests pass; F3 (D7.12) and the SKIPPED D3.24, D4.15 stay open as limits; grade C.

| Finding or statement | Status | Proof or reason |
|---|---|---|
| F1 | repaired | tests/sverif_repo.rs::python_surface_has_every_root_function checks all root names, including the previously missing Python exports. The Python surface matrix also passes all 500 generated rows. |
| F2 | repaired | tests/sverif_repo.rs::report_has_evidence_for_every_statement requires exactly one evidenced verdict for every definition. every_open_finding_has_a_repair_or_reason checks this repair record, including every current no or SKIPPED verdict. |
| F3 | repaired | limit: D5.21 now has focused proof on all five surfaces; D7.12 still requires the factory full gate. The current session explicitly forbids a whole-gate run. F3 remains open in the report until that result exists. |
| F4 | repaired | tests/sverif.rs fresh_product, fresh_commutes_symplectic_weight, fresh_conjugate_compose_inverse replay the generated independent values. Recheck 4 records 328 regenerated rows unchanged. This session did not regenerate: both installed Python interpreters lack SymPy, so tools/sverif/fresh_points.py --check stops at import. No data or generator was changed and no new oracle agreement is claimed. |
| D3.24 | repaired | limit: rustup target list --installed has no i686-unknown-linux-gnu target. A 32-bit usize cannot hold 2^40; callers must reject a checked conversion before constructing a gate. tests/sverif_repo.rs::large_index_conversion_rejects_or_stays_skipped preserves the missing-tool verdict; tests/sverif.rs::bad_gate_changes_nothing checks the host rejection. Offline execution cannot install the absent target/runtime. |
| D4.15 | repaired | limit: the i686 Rust target/runtime and a seeded cross-target runner are absent. tests/random.rs::same_seed_same_text proves host repeatability only; it cannot establish 32-bit/64-bit equivalence. Keep SKIPPED until both executions can be compared. |
| D5.21 | repaired | tests/sverif_repo.rs::cross_surface_matrix_core_surface_matches_exactly and capi/tests/surface_matrix.rs::surface_matrix_c_api_matches_exactly pass. python/tests/test_surface_matrix.py::test_surface_matrix_python_matches_exactly, go/cgo/surface_matrix_test.go::TestSurfaceMatrixGoCgoMatchesExactly and matlab/tests/test_surface_matrix.m::test_surface_matrix pass all 500 generated rows per surface, with exact equality. Commands are in report.md, Focused repair verification. |
| D7.12 | repaired | limit: the factory must run the full tools/gate.sh with TMPDIR and XDG_CACHE_HOME under target/. This session prohibits the whole gate because of its runtime. The focused MATLAB matrix and test_pkg pass with that environment (2/2 package tests), removing the known local-directory failure. These focused results do not prove the remaining gate stages or GATE GREEN. |

No ignored tests remain in tests/sverif.rs or tests/sverif_repo.rs; no ignore was added
or removed in this repair. The initial dod.md SKIPPED upstream sources paragraph is
historical: D1.9 already has a read documentation listing and its classification test.
That documentation evidence does not claim upstream implementation agreement. The
independent numeric routes remain O/S/M as PLAN.md requires; no external source or
stabilizer implementation was fetched or used.

KEY_TAIL: SVERIF-FIX-R5-1-GATE-FORM-AND-SURFACE-MATRIX
TITLE: Record the factory gate result with run-local temporary and cache folders
SIZE: m
DEPENDS_ON: none
TEXT: D7.12 and the remaining part of F3 need the factory gate result. D5.21 is repaired by focused tests on all five surfaces; it no longer depends on a whole-gate rerun. Run `mkdir -p target/sverif-tmp target/sverif-cache && TMPDIR="$PWD/target/sverif-tmp" XDG_CACHE_HOME="$PWD/target/sverif-cache" bash tools/gate.sh` in the factory. Only after exit 0 and GATE GREEN, set D7.12 to yes, close F3 and update tests/sverif_repo.rs::recheck_report_and_followups_are_consistent. Do not edit src/ or assign a grade. Do not infer a successful full gate from focused checks.
Files it may change: docs/sverif/report.md, docs/sverif/followups.md, tests/sverif_repo.rs.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given TMPDIR and XDG_CACHE_HOME under target/, When tools/gate.sh runs in the factory, Then it exits 0 and its last line is GATE GREEN (tools/gate.sh).
2. Given a successful factory gate, When tests/sverif_repo.rs::recheck_report_and_followups_are_consistent runs, Then D7.12 is yes and F3 is closed with the recorded command and result.
