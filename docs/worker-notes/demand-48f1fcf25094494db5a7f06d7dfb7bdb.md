# Worker notes: PAULI-SVERIF-FIX-R3-2-PYTHON-GENERATED-EXPECTATIONS

Plan: move the typed RUST / CASES expectations of python/tests/test_part1.py and test_part2.py into a
generated table tests/fixtures/python_smoke.tsv, made by a generator under tools/oracle/ from the
independent Python model (not from the Rust core). The tests keep only inputs and read the expected
values from the table. Then mark D7.7 yes in docs/sverif/report.md.

- read gate.sh, test_part1.py, test_part2.py; next: read tools/oracle model and fixture generator.
