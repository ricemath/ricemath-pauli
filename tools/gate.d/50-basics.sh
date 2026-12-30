# Gate step: small rules of the repository, the parts list and the pkg-config file of the C library.
step "repository basics"
python3 -I tools/check_basics.py --self-test
python3 -I tools/check_basics.py

step "parts list and pkg-config file"
BASICS_TMP=$(mktemp -d)
python3 -I tools/make_sbom.py ricemath-pauli-capi "$BASICS_TMP/capi.cdx.json"
test -s "$BASICS_TMP/capi.cdx.json"
mkdir -p "$BASICS_TMP/pkg/include" "$BASICS_TMP/pkg/lib"
cp capi/include/ricemath_pauli.h "$BASICS_TMP/pkg/include/"
cp target/release/libricemath_pauli_capi.so "$BASICS_TMP/pkg/lib/" 2>/dev/null \
  || cp target/release/libricemath_pauli_capi.dylib "$BASICS_TMP/pkg/lib/"
python3 -I tools/c_pkg_config.py "$BASICS_TMP/pkg" ricemath_pauli_capi
export PKG_CONFIG_PATH="$BASICS_TMP/pkg/lib/pkgconfig"
# shellcheck disable=SC2046
gcc -std=c99 capi/examples/example.c -o "$BASICS_TMP/example" $(pkg-config --cflags --libs ricemath_pauli_capi)
LD_LIBRARY_PATH="$BASICS_TMP/pkg/lib" DYLD_LIBRARY_PATH="$BASICS_TMP/pkg/lib" "$BASICS_TMP/example" >/dev/null
unset PKG_CONFIG_PATH
