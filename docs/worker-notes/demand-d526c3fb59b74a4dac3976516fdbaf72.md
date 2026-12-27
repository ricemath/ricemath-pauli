Plan: add tools/third_party_notices.py (from task text), run --write to build NOTICE last section, add gate step --check, correct libm licence line in NOTICE part 1, copy NOTICE to go/ and fortran/, copy NOTICE+LICENSE files into python/ and gate/workflows, add npm/C checks.
Started: reading AGENTS.md, gate.sh, NOTICE, python/pyproject.toml.
Wrote tools/third_party_notices.py from task text; next: run --write.
NOTICE written (4 crate sections, libm not in part 1 so no libm fix). go/NOTICE copied; gate step added before macOS runner step. Next: python/ copies, workflows, test.
