I will resolve the retained XLL review findings at the current source head.
I will inspect the existing UDF and replay implementation without changing the task plan.
I will keep edits within the authorized scope and run the declared project gate.
The retained include findings appear stale: both source files already include stddef.h directly. I will run the gate to find the current failure before editing code.
The gate passed fixture, spec, rustdoc, format, clippy, and lint-baseline checks. Direct stddef.h includes and the authorized replay include exception are already present.
Focused XLL clang-tidy reproduced both retained size_t findings despite stddef.h. I will correct the MinGW provider includes and rerun the focused lint.
Added direct corecrt.h includes to xll.c and harness.c: MinGW defines size_t there. Focused XLL clang-tidy now exits 0; the full gate is still running.
Confirmed with the MinGW preprocessor that corecrt.h declares size_t. Standard Rust tests and validation replay pass; no behavioral code change or lint suppression is needed.
The first full gate passed Rust checks but stopped at staticcheck because its default cache is read-only. I will rerun with XDG_CACHE_HOME inside target/; no project configuration changes.
The cache-adjusted gate passed Rust tests, no_std checks, docs, and validation replay again. It has reached Go lint; XLL focused lint remains green.
Writable cache resolved the environment failure: Go lint reports zero issues and Go race tests pass. The gate is proceeding through cross builds and language bindings.
Go cross builds and C smoke checks pass. WebAssembly replays 30,281 fixture rows with equal bits; the full gate has reached Perl checks.
Perl tests pass (583 tests). MATLAB lint passes; the full gate is running Octave package tests before Excel and XLL checks.
MATLAB replay has zero differences and all 13 Excel tests pass. The XLL cross-build passes with -Werror; the gate is now checking XLL lint and Wine replay.
XLL -Werror build, clang-tidy, and cppcheck pass. Wine cannot create its server directory under the read-only runtime path; I will use a private target/runtime directory for tests.
Wine 9 ignores XDG_RUNTIME_DIR for its server path. A private bwrap mount redirects that path to target/runtime without changing host files; the focused harness is now running.
Private runtime mounting allows Wine to start. XLL loading still fails with error 126; checking runtime dependencies using process output, without reading any log files.
Focused Wine harness passes: 30,345 rows, 30,287 registered rows replayed, 58 unregistered, zero differences, zero UDF failures. Copying the installed MinGW libgcc runtime into target/xll resolved loading. I will rerun the unchanged full gate with the private runtime mount and writable cache.
The Wine harness passes, but putting the entire gate inside bwrap blocks cargo metadata. I will keep the gate outside bwrap and wrap only the Wine test command through an exported shell function.
- 2026-12-04T15:54:47Z launcher: no commit for 60 s; 608 s elapsed. Files changed so far: docs/worker-notes/demand-f9c34cfdc1fb41ad8f2bd134f108905e.md, excel-xll/src/xll.c, excel-xll/tests/harness.c.
The full gate now runs normally with only Wine wrapped. Focused replay already proves all 30,287 registered rows with zero differences; source changes remain the two direct includes.
The final gate retry passed Rust, Go, C, WebAssembly, and Perl checks and reached MATLAB tests. git diff --check exits 0.
- 2026-12-04T15:57:19Z launcher: no commit for 60 s; 760 s elapsed. Files changed so far: docs/worker-notes/demand-f9c34cfdc1fb41ad8f2bd134f108905e.md, excel-xll/src/xll.c, excel-xll/tests/harness.c.
The final retry passed MATLAB replay and all 13 Excel tests. XLL -Werror build passes; final lint and Wine replay are running.
Complete: tools/gate.sh exits 0 and ends GATE GREEN with writable cache and a private Wine runtime mount. Wine replays 30,287 registered rows with zero differences and zero UDF failures. The source fix adds corecrt.h directly in xll.c and harness.c.
