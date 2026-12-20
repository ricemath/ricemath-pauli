Read PLAN.md and repository rules; scope is the two XLL C files and lint baseline.
Remove the three named lint markers and fix their underlying diagnostics without changing arithmetic or public signatures.
Use the existing XLL harness and fixture replays to verify behavior, then run tools/gate.sh.
Keep fixture files and generators unchanged; record focused checks and gate results here.
Removed the three markers first; running clang-tidy to expose the underlying include diagnostics before fixing them.
Clang-tidy failed on exactly the three exposed markers. Removed unused corecrt includes, renamed included test helpers to headers, and removed the clang-only docs stub so lint checks the real helper.
Focused GCC and cppcheck passed. Exposing the existing docs stub triggered unrelated recursive-formatting lint errors; retained its compiler selection and limited the rename to replay.c -> replay.h.
Full gate passed prerequisite tests, fixture manifest checks, specs and formatting; cargo/clippy checks are running. API declarations and fixtures have no diff against base 3c4cd541.
Verified replay.h and docs.c against base Git blob hashes: both helper bodies are byte-identical. Rust fixture replay tests so far pass; full gate continues.
- 2026-12-20T16:54:46Z launcher: no commit for 60 s; 273 s elapsed. Files changed so far: docs/worker-notes/demand-c3a4c8bb5f4c4b9596d3400cec3ad09d.md, excel-xll/src/xll.c, excel-xll/tests/harness.c, excel-xll/tests/replay.h, tools/lint/baseline.txt.
Full gate continues; latest gate output inspected for failures. No further implementation changes.
Full gate continues; latest gate output inspected for failures. No further implementation changes.
Full gate continues; latest gate output inspected for failures. No further implementation changes.
Full gate continues; latest gate output inspected for failures. No further implementation changes.
Full gate continues; latest gate output inspected for failures. No further implementation changes.
Full gate continues; latest gate output inspected for failures. No further implementation changes.
Full gate continues; latest gate output inspected for failures. No further implementation changes.
Full gate continues; latest gate output inspected for failures. No further implementation changes.
Full gate continues; latest gate output inspected for failures. No further implementation changes.
Full gate continues; latest gate output inspected for failures. No further implementation changes.
Full gate continues; latest gate output inspected for failures. No further implementation changes.
Full gate continues; latest gate output inspected for failures. No further implementation changes.
Full gate continues; latest gate output inspected for failures. No further implementation changes.
Full gate continues; latest gate output inspected for failures. No further implementation changes.
Full gate continues; latest gate output inspected for failures. No further implementation changes.
Full gate continues; latest gate output inspected for failures. No further implementation changes.
Final verification: tools/gate.sh exited 0 with GATE GREEN; XLL replayed 41507 rows with 0 differences and registration/UDF checks had 0 failures. All three markers are gone, baseline is zero, and public declarations and fixtures are unchanged.
