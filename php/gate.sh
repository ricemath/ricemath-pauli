#!/usr/bin/env bash
# Gate of the PHP package: generator check, C library, syntax check, tests, example of the page.
set -euo pipefail
here=${BASH_SOURCE[0]}
case $here in */*) here=${here%/*} ;; *) here=. ;; esac
cd "$here/.."
command -v php >/dev/null 2>&1 || { echo "SKIPPED: PHP: php is not installed, nothing was tested"; exit 0; }
fail() { echo "PHP gate error: $*" >&2; exit 1; }
php -r 'exit(PHP_VERSION_ID >= 80200 ? 0 : 1);' || fail "PHP is older than 8.2 ($(php -r 'echo PHP_VERSION;'))"
php -r 'exit(extension_loaded("ffi") ? 0 : 1);' || fail "the PHP extension ffi is not loaded"
python3 -I tools/gen_php.py --check || fail "php/src/declarations.h is not current"
nice -n 10 cargo build --release --offline --locked -p ricemath-pauli-capi
lib="$PWD/target/release/libricemath_pauli_capi.so"
[ -f "$lib" ] || fail "the C library $lib was not built"
# The replay data is tests/fixtures: the Java step reads the same files and writes none.
mkdir -p target/php
while IFS= read -r f; do php -l "$f" >/dev/null || fail "php -l failed on $f"; done < <(find php -name '*.php' | sort)
for t in coverage replay errors loader page; do
  echo "php test: $t"
  RICEMATH_PAULI_LIB="$lib" php -d ffi.enable=1 -d error_reporting=-1 -d display_errors=1 "php/tests/$t.php"
done
echo "PHP gate: ok"
