# demand-0ef440a9 notes (PAULI-PYTHON-PYO3-PYRMPAULI-3, rev 4)
Prior run 3b7c29ca did most of the work (pyo3 import switch, maturin pyproject, gate wheel step, wheels.yml, docs).
Plan: check what merge c69eb96a (part b) changed, wire newly ported pyo3 functions, measure call overhead, run gate to GATE GREEN.
Why: owner wants the merged head green and measured overhead numbers in the commit message.
- gate started in background; prior run left bench numbers unmeasured, will run python/bench/call_overhead.py in the wheel venv after gate
- 2026-12-07T23:51:15Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-0ef440a9efc0465fbd89008b4b1b4b0b.md.
- 2026-12-07T23:52:15Z launcher: no commit for 60 s; 150 s elapsed. Files changed so far: docs/worker-notes/demand-0ef440a9efc0465fbd89008b4b1b4b0b.md.
- 2026-12-07T23:53:16Z launcher: no commit for 60 s; 211 s elapsed. Files changed so far: docs/worker-notes/demand-0ef440a9efc0465fbd89008b4b1b4b0b.md.
- 2026-12-07T23:54:17Z launcher: no commit for 60 s; 271 s elapsed. Files changed so far: docs/worker-notes/demand-0ef440a9efc0465fbd89008b4b1b4b0b.md.
- 2026-12-07T23:55:18Z launcher: no commit for 60 s; 332 s elapsed. Files changed so far: docs/worker-notes/demand-0ef440a9efc0465fbd89008b4b1b4b0b.md.
- 2026-12-07T23:56:18Z launcher: no commit for 60 s; 393 s elapsed. Files changed so far: docs/worker-notes/demand-0ef440a9efc0465fbd89008b4b1b4b0b.md.
- 2026-12-07T23:57:20Z launcher: no commit for 60 s; 455 s elapsed. Files changed so far: docs/worker-notes/demand-0ef440a9efc0465fbd89008b4b1b4b0b.md.
- 2026-12-07T23:58:20Z launcher: no commit for 60 s; 515 s elapsed. Files changed so far: docs/worker-notes/demand-0ef440a9efc0465fbd89008b4b1b4b0b.md.
- 2026-12-08T00:00:22Z launcher: no commit for 60 s; 636 s elapsed. Files changed so far: docs/worker-notes/demand-0ef440a9efc0465fbd89008b4b1b4b0b.md.
- first gate run failed: log path under target/ was removed by the gate; re-running gate (>10 min, in background)
- 2026-12-08T00:01:52Z launcher: no commit for 60 s; 727 s elapsed. Files changed so far: docs/worker-notes/demand-0ef440a9efc0465fbd89008b4b1b4b0b.md.
- 2026-12-08T00:02:53Z launcher: no commit for 60 s; 787 s elapsed. Files changed so far: docs/worker-notes/demand-0ef440a9efc0465fbd89008b4b1b4b0b.md.
- 2026-12-08T00:03:53Z launcher: no commit for 60 s; 848 s elapsed. Files changed so far: docs/worker-notes/demand-0ef440a9efc0465fbd89008b4b1b4b0b.md.
- 2026-12-08T00:04:54Z launcher: no commit for 60 s; 908 s elapsed. Files changed so far: docs/worker-notes/demand-0ef440a9efc0465fbd89008b4b1b4b0b.md.
- 2026-12-08T00:05:54Z launcher: no commit for 60 s; 969 s elapsed. Files changed so far: docs/worker-notes/demand-0ef440a9efc0465fbd89008b4b1b4b0b.md.
- 2026-12-08T00:06:55Z launcher: no commit for 60 s; 1029 s elapsed. Files changed so far: docs/worker-notes/demand-0ef440a9efc0465fbd89008b4b1b4b0b.md.
- 2026-12-08T00:07:55Z launcher: no commit for 60 s; 1090 s elapsed. Files changed so far: docs/worker-notes/demand-0ef440a9efc0465fbd89008b4b1b4b0b.md.
- 2026-12-08T00:08:56Z launcher: no commit for 60 s; 1150 s elapsed. Files changed so far: docs/worker-notes/demand-0ef440a9efc0465fbd89008b4b1b4b0b.md.
- 2026-12-08T00:09:56Z launcher: no commit for 60 s; 1211 s elapsed. Files changed so far: docs/worker-notes/demand-0ef440a9efc0465fbd89008b4b1b4b0b.md.
- 2026-12-08T00:10:57Z launcher: no commit for 60 s; 1271 s elapsed. Files changed so far: docs/worker-notes/demand-0ef440a9efc0465fbd89008b4b1b4b0b.md.
