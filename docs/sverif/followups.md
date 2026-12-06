KEY_TAIL: SVERIF-FIX-1-PYTHON-ROOT-FUNCTIONS
TITLE: Pauli SVERIF fix 1: add the 9 missing root functions to the Python ctypes surface
SIZE: m
DEPENDS_ON: none
TEXT: Finding F1 (statement D5.18, grade C). python/ricemath_pauli lacks apply_circuit, apply_gate, synthesis_bound, synthesize, parse_pauli, write_pauli, apply_cx, apply_cz and apply_swap, which the C header declares. Turn on the ignored test python_surface_has_every_root_function in tests/sverif.rs (remove its ignore). Files it may change: python/ricemath_pauli/, python/tests/, tests/sverif.rs, docs/python.md. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given python/ricemath_pauli, when `python_surface_has_every_root_function` runs, then it passes with the ignore removed.
2. Given a fixture row of apply_cx, compose or parse_pauli, when the Python replay runs it, then the text equals the fixture column.
3. Given a bad gate index, when apply_gate is called from Python, then it raises the InvalidInput exception.

KEY_TAIL: SVERIF-FIX-2-CHECK-SKIPPED-STATEMENTS
TITLE: Pauli SVERIF fix 2: check the statements that SVERIF-2 left SKIPPED (finding F2)
SIZE: m
DEPENDS_ON: none
TEXT: Finding F2 (grade B). Every statement marked SKIPPED in docs/sverif/report.md is checked against the code and gets yes or no with evidence; add tests for those that had none. Files it may change: tests/sverif.rs, docs/sverif/report.md. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given docs/sverif/report.md, when it is read, then no statement is SKIPPED except for a tool that is missing, with the reason.
2. Given a statement with no test, when `cargo test --offline --test sverif` runs, then a test for it passes.
