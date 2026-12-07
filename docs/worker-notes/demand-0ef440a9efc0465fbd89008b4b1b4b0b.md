# demand-0ef440a9 notes (PAULI-PYTHON-PYO3-PYRMPAULI-3, rev 4)
Prior run 3b7c29ca did most of the work (pyo3 import switch, maturin pyproject, gate wheel step, wheels.yml, docs).
Plan: check what merge c69eb96a (part b) changed, wire newly ported pyo3 functions, measure call overhead, run gate to GATE GREEN.
Why: owner wants the merged head green and measured overhead numbers in the commit message.
- gate started in background; prior run left bench numbers unmeasured, will run python/bench/call_overhead.py in the wheel venv after gate
