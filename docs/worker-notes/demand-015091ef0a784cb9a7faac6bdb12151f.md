# demand-015091ef0a784cb9a7faac6bdb12151f (PAULI-PYTHON-WHEEL-PYRMPAULI rev 5)
Earlier run already did the rename, pyproject, setup.py, gate step and wheels.yml.
Plan: run tools/gate.sh, fix what fails (path refs from rule 2, SKIPPED count rule 1, ruff rule 3),
check the wheel step is not SKIPPED, then commit.
