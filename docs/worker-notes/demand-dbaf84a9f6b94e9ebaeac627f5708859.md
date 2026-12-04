I will add focused C API regression tests for the listed surviving mutations.
I will keep production code and generated fixtures unchanged.
I will check the available mutation tool, prove selected mutations fail, and run the project gate.
The mutation tool is available; the baseline has 295 mutants and runs with two jobs and a ten-second timeout to bound hangs. I identified exported circuit paths and private test helpers needing assertions.
Added exported inverse/reduction/replay, null-array, text-capacity and kind-name tests, plus helper assertions and a reversible check of the test mixer. Focused tests are compiling now.
Focused tests pass in 0.00 seconds each. The initial baseline exceeded ten seconds in the existing replay test; the rerun selects library and new export tests while the gate will run all tests.
The ten regression tests pass. Clippy found raw-pointer spelling and safety-comment placement issues; those are corrected. Manual test-helper mutations are being checked because cargo-mutants excludes cfg(test) helpers.
All eleven manual test-helper mutations failed their new tests and were restored. Added the twenty-entry report and the copy_text unbounded-loop analysis; waiting for the full production-mutation sweep.
Clippy now passes. The full gate is running alongside the bounded production mutation sweep; no production change or equivalent mutant has been identified.
The diff against the supplied base contains only new tests and reports; production code is unchanged. Adjusted the private text test to use c_char so it also compiles where C char is unsigned.
The bounded mutation sweep and full gate are still running; no additional survivor has appeared in the command output. The gate is building the workspace test targets.
Validation remains active: the full gate is compiling workspace tests and the mutation sweep has reported only the documented copy_text timeout so far.
The full gate passed the new unit and integration tests (0.61 seconds for all C API unit tests, 0.05 seconds for the new integration suite) and the existing C fixture replay (14.86 seconds).
- 2026-12-04T04:00:40Z launcher: no commit for 60 s; 577 s elapsed. Files changed so far: capi/src/lib.rs, capi/tests/mutants_1_mix_export.rs, docs/mutants/capi-1-mix-export.md, docs/worker-notes/demand-dbaf84a9f6b94e9ebaeac627f5708859.md.
The sweep found unpack_gates still survived because converting descriptors to Gate discarded the single-qubit b field; added its required zero assertion. The tool listing confirms it also mutates test helpers, correcting my earlier assumption.
The focused unpack_gates mutation rerun now reports 1 caught, 0 missed. The full gate has passed workspace, no_std host, documentation and microcontroller checks and is running Go checks.
Full mutation sweep: 295 tested, 168 caught, 125 unviable, unpack_gates missed once then caught by the strengthened test, and the documented copy_text timeout. Gate stopped on a read-only staticcheck cache; rerunning with caches under target and checking the listed mutation locations on the final tests.
- 2026-12-04T04:03:42Z launcher: no commit for 60 s; 759 s elapsed. Files changed so far: capi/src/lib.rs, capi/tests/mutants_1_mix_export.rs, docs/mutants/capi-1-mix-export.md, docs/worker-notes/demand-dbaf84a9f6b94e9ebaeac627f5708859.md.
The final mutation pass catches the pointer checks, span replacement, S/CZ exports, gate buffers, dirty sentinel and four-case helper; all listed mutations seen so far are caught. The gate rerun uses writable caches and has passed formatting and clippy again.
Final targeted mutation result: 23 tested, 21 caught, 2 unviable; every one of the twenty supplied survivors is explicitly caught. Updated the report with exact sweep and rerun counts; only the full gate remains.
All final mutation checks are complete with zero survivors among the supplied twenty; the gate has reached Go checks with writable caches. Tests and the report are finished.
- 2026-12-04T04:06:44Z launcher: no commit for 60 s; 941 s elapsed. Files changed so far: capi/src/lib.rs, capi/tests/mutants_1_mix_export.rs, docs/mutants/capi-1-mix-export.md, docs/worker-notes/demand-dbaf84a9f6b94e9ebaeac627f5708859.md.
Go lint and race tests passed; the gate is running cross builds before the remaining C, WebAssembly and Perl checks. No further code changes are needed.
The gate reached Perl but its existing replay test reported two R-line mismatches; all other checks passed. Investigating the mismatch and source comparison before deciding whether the protected binding code requires separate work.
The source diff confirms 69 added test lines and no production edits; the separate prefix comparison was invalid because git-show output was truncated by the runner. Running verbose Perl replay to identify its two mismatches.
Finished: all twenty listed mutants are caught, production code is unchanged, and the report records the unbounded copy_text mutant. The gate is blocked by existing Perl sparse_text:63/:64 status 769/513 mismatches at perl/t/10-replay.t:36; protected binding files were not changed.
