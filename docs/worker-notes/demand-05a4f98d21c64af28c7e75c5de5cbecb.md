Read the repository plan and rules, then inspect the existing C number-form generator.
Implement only the missing C forms and required language coverage exclusions.
Run focused generator, C/Rust, and lint checks; the factory owns the full gate.
The index contains 67 functions and every numeric form is absent (no real number); no C export or downstream exclusion is needed.
Added a failing C coverage test first; implementing index validation in the existing header generator and documenting absent forms.
The first mw-test invocation rejected cargo-style arguments; reran the focused Rust test directly and tried mw-test with its file-only syntax.
Both focused C coverage tests passed (0.24 s); corrected formatting and Python exception-message lints, and added an exact C bit-word edge test.
C fixture replay, state replay, surface matrix, index and API-name tests passed. Clippy found unnecessary raw-string hashes in the new test; removed them.
Clippy is clean; all 3 new C tests and 4 COBOL/XLL coverage tests pass. Shared coverage reports 73 C functions across 12 languages; compiling focused Kotlin/Java/Swift coverage tests.
PHP, Java, Kotlin and Swift coverage checks all pass; release C smoke passes 139 checks; ruff reports no findings across tools/ and tests/.
Final verification: fixture manifest unchanged; generator checks, fmt, clippy -D warnings, ruff, lint policy/self-test, C fixture replay and smoke, and language coverage passed. Full gate deliberately left to the factory.
Finished: added C index coverage and absent-form documentation; no C exports or fixtures changed.
An extra host C-ABI --no-default-features test could not link: no panic_handler and unwind support without std. This is outside the gate test configuration; rerunning the supported std C tests.
Supported C tests passed again (3/3); the extra host no_std C build limitation is documented above. No scope changes or C ABI changes were needed. Work is complete; full gate remains for factory verification.
