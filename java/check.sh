#!/usr/bin/env bash
# Compile, document and test the Java binding. Run from the repository root.
# Needs javac and javadoc (Java 22 or later) and the built C library in target/release.
set -euo pipefail
for tool in javac java javadoc; do
  command -v "$tool" >/dev/null 2>&1 || { echo "required tool $tool is not installed" >&2; exit 1; }
done
out=target/java
rm -rf "$out"
mkdir -p "$out/main" "$out/test" "$out/doc"
main_files=$(find java/src/main/java -name '*.java' | sort)
test_files=$(find java/src/test/java -name '*.java' | sort)
# shellcheck disable=SC2086
native_flag=""
# JDK 24 and later warn on each restricted method unless native access is declared.
if javac --enable-native-access=ALL-UNNAMED -version >/dev/null 2>&1; then
  native_flag="--enable-native-access=ALL-UNNAMED"
fi
javac --release 22 -Xlint:all -Werror $native_flag -d "$out/main" $main_files
# shellcheck disable=SC2086
javadoc -Xdoclint:all -Werror -quiet -d "$out/doc" $main_files
# shellcheck disable=SC2086
javac --release 22 -Xlint:all -Werror $native_flag -cp "$out/main" -d "$out/test" $test_files
lib="$PWD/target/release/libricemath_pauli_capi.so"
[ -f "$lib" ] || { echo "the C library $lib is not built" >&2; exit 1; }
for t in CoverageTest ReplayTest ErrorTest ThreadTest; do
  java --enable-native-access=ALL-UNNAMED -Dricemath.pauli.lib="$lib" -cp "$out/main:$out/test" \
    "com.ricemath.pauli.$t"
done
