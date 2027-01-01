# Rust results against an independent mpmath calculation, on new random inputs.
set -eu
need() { command -v "$1" >/dev/null 2>&1 || { echo "random reference: required tool $1 is missing" >&2; exit 1; }; }
need python3
step "random inputs against the independent reference (mpmath)"
python3 -I tools/random_check.py --reference
