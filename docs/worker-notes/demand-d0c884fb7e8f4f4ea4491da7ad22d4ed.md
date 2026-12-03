Plan: clear ruff findings in tools/oracle/model.py (annotations, docstrings, split long functions), behaviour unchanged.
Then update the model.py sha256 line in tests/fixtures/MANIFEST only (rule R2) and drop model.py from tools/lint/ruff-baseline.toml.
