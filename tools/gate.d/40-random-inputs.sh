# Scalar random inputs and C number forms. Any failure includes its replay seed.
set -eu
need() { command -v "$1" >/dev/null 2>&1 || { echo "random check: required tool $1 is missing" >&2; exit 1; }; }
need python3
step "random scalar inputs and C number forms"
python3 -I tools/random_check.py --self-test
WORK=$(mktemp -d)
python3 -I tools/random_check.py --table "$WORK/random.tsv"
# A seed header alone is not a table of cases. Never skip an empty result.
python3 -I - "$WORK/random.tsv" <<'PY_RANDOM_TABLE'
import sys
from pathlib import Path

lines = Path(sys.argv[1]).read_text(encoding="utf-8").splitlines()
if len(lines) < 2 or not lines[0].startswith("# seed ") or not all("\t" in x for x in lines[1:]):
    sys.exit("random check: table has no case or has an invalid row")
PY_RANDOM_TABLE
# Each drawn function has a line in tools/random_reference.d/; a missing line fails.
python3 -I tools/random_check.py --reference --complete
