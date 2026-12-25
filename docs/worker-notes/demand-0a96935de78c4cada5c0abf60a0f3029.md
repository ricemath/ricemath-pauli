Plan: edit matlab/tests/run_tests.m to print file name and pass/total counts on failure, rerun verbose for that file, keep return value. Then check the step in tools/gate.sh for matlab and run it.
Edited run_tests.m (FAILED line + verbose rerun). mh_style/lint/metric pass. Next: prove with a temporary bad expectation if the mex build works.
- 2026-12-25T18:38:43Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-0a96935de78c4cada5c0abf60a0f3029.md, matlab/tests/run_tests.m.
Proof done: bad expectation gave rc=1 and FAILED line + ASSERT message; restored test_shapes.m. Baseline rc=0. Committing.
