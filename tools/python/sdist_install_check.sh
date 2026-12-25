#!/usr/bin/env bash
# Install the source package in a new virtual environment with no built C library, then replay.
# Usage: tools/python/sdist_install_check.sh <folder with the .tar.gz> <results file>
set -euo pipefail

if [ "$#" -ne 2 ]; then echo "usage: $0 <folder with the .tar.gz> <results file>" >&2; exit 2; fi
SDIST_DIR=$(cd "$1" && pwd)
RESULTS=$(cd "$(dirname "$2")" && pwd)/$(basename "$2")
REPO=$(cd "$(dirname "$0")/../.." && pwd)
shopt -s nullglob
ARCHIVES=("$SDIST_DIR"/*.tar.gz)
if [ "${#ARCHIVES[@]}" -ne 1 ]; then echo "sdist check: expected one .tar.gz in $SDIST_DIR" >&2; exit 1; fi
[ -f "$RESULTS" ] || { echo "sdist check: no results file $RESULTS" >&2; exit 1; }

WORK=$(mktemp -d)
trap 'rm -rf "$WORK"' EXIT
unset RICEMATH_PAULI_LIB PYTHONPATH
python3 -m venv --system-site-packages "$WORK/venv"
PY="$WORK/venv/bin/python"
[ -x "$PY" ] || PY="$WORK/venv/Scripts/python.exe"

if "$PY" -c 'import maturin' 2>/dev/null; then
  "$PY" -m pip install --no-deps --no-build-isolation --quiet "${ARCHIVES[0]}"
else
  # maturin is only a program here: unpack, build the wheel offline, install it.
  mkdir "$WORK/src"
  tar -xzf "${ARCHIVES[0]}" -C "$WORK/src"
  UNPACKED=("$WORK"/src/*/)
  (cd "${UNPACKED[0]}" && maturin build --release --offline --out "$WORK/wheels" >/dev/null)
  "$PY" -m pip install --no-deps --no-index --quiet "$WORK"/wheels/*.whl
fi

SITE=$("$PY" -I -c 'import sysconfig; print(sysconfig.get_paths()["purelib"])')
if [ -e "$SITE/pyrmathpauli/_lib" ]; then echo "sdist check: _lib/ exists in the install" >&2; exit 1; fi

cd "$WORK"
"$PY" - <<'PYEOF'
import sys
import pyrmathpauli._native as native

module = native.module_file()
if module is None or not module.is_file():
    sys.exit("sdist check: no pyo3 module file found")
loaded = native.LIB._name
if loaded != str(module):
    sys.exit(f"sdist check: ctypes layer loaded {loaded}, not the module file {module}")
print(f"sdist check: ctypes layer loaded {loaded}")
PYEOF
RICEMATH_PAULI_RESULTS="$RESULTS" RICEMATH_PAULI_EXPECT_PYO3=1 \
  "$PY" -m pytest -q -p no:cacheprovider --rootdir "$WORK" "$REPO/python/tests/test_replay.py"
