I will preserve the existing XLL documentation implementation and resolve the README merge conflict.
I will reproduce the retained lint finding and make only changes authorized by this row.
I will check the documentation harness, including its failure case, and run tools/gate.sh.
The launcher owns git writes; changes will remain in the working tree.
Resolved README by retaining both language-binding links. Reproducing XLL clang-tidy diagnostics before deciding whether the protected source path blocks a fix.
Focused clang-tidy is running; the existing document has @EXAMPLE@ and misses four registered two-qubit functions. Full gate started to validate the merged tree and build the wine harness.
Confirmed clang-tidy exits 1 for unused corecrt.h in both xll.c and harness.c. The former is explicitly protected; I will finish safe documentation checks and report the required scope decision.
Removed the unused harness include, completed all 57 function entries, and replaced the example placeholder with WORDS, WEIGHT, APPLY_H and the numeric error case. Windows execution remains unavailable on this host.
Cross-compiler syntax check and all 57 documented-id checks passed. The example now covers tableau, pauli and single modules; the full gate is still progressing.
Correction: the first focused check failed on MinGW fprintf %zu support and duplicate function-table rows. Changed the diagnostic to bounded unsigned formatting and removed duplicates; rerunning the compiler.
Final coverage count is 53 registered UDFs (the four rows were already present). Removed the duplicate additions and restored the correct documented count.
MinGW syntax check now exits 0 with every gate warning flag. README retains both merge intents, and the document has exactly 53 unique registered ids. Awaiting the full gate result before filing the protected-path decision.
Harness clang-tidy now exits 0. Rust workspace tests, no_std tests, doctests and documentation checks have passed in the gate; it is now checking the language bindings.
Full gate exited 1 because staticcheck tried to write its cache outside the writable checkout. Rerunning with XDG_CACHE_HOME and GOLANGCI_LINT_CACHE under target/; no project configuration changes.
All safe row changes are on disk: resolved README links, completed the checked example, clarified range units, removed the unused harness include, and made mismatch diagnostics portable. XLL execution still needs the missing Windows Rust target.
The cache-adjusted gate rerun has passed Rust lint and workspace tests again. Waiting for the remaining binding checks; no further code changes are planned within the allowed paths.
The cache-adjusted gate continues through no_std tests after the workspace and C replay tests passed. The protected-source include warning remains independently reproduced; no network or installation was used.
Waiting for Go lint with writable caches; focused XLL harness gcc, clang-tidy and cppcheck checks have all passed. Remaining owner decision is whether this row may remove the unused include in protected excel-xll/src/xll.c.
Go lint passed with zero issues using writable caches. The gate is running the Go race tests and benchmarks before the later binding and XLL stages.
Go race tests and benchmarks passed. Gate is cross-compiling Go bindings; focused source lint still identifies the protected corecrt.h include as the known code blocker.
C smoke test passed all 139 checks and the C documentation example passed; gate is building WebAssembly. No protected files have been changed.
WebAssembly replay passed 30281 rows; Perl passed 583 tests. MATLAB style/lint/metrics passed; the gate is approaching Excel and XLL checks.
Octave package tests are running. The eventual owner question will offer either authorization for the one-line protected-source cleanup or a separate prerequisite row for that cleanup.
MATLAB replay reported zero differences; all 16 Excel Node tests passed. Awaiting final XLL lint stage to record the complete gate failure.
Stopped after the cache-adjusted full gate exited 1 solely at the protected xll.c unused corecrt.h include. All preceding stages passed; harness gcc/clang-tidy/cppcheck passed. NEEDS_OWNER.json records prerequisite options. Wine execution remains unrun because the Windows Rust target is absent.
