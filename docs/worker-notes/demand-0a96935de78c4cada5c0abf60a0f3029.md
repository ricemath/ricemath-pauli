Plan: edit matlab/tests/run_tests.m to print file name and pass/total counts on failure, rerun verbose for that file, keep return value. Then check the step in tools/gate.sh for matlab and run it.
Edited run_tests.m (FAILED line + verbose rerun). mh_style/lint/metric pass. Next: prove with a temporary bad expectation if the mex build works.
