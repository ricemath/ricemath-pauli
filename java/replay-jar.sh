#!/usr/bin/env bash
# Replay from the distribution jar, never from the main class output directory.
set -euo pipefail
unset RICEMATH_PAULI_LIB LD_LIBRARY_PATH DYLD_LIBRARY_PATH JAVA_TOOL_OPTIONS JDK_JAVA_OPTIONS _JAVA_OPTIONS
jar_file=$1
tests=$2
separator=:
case "$(uname -s)" in MINGW*|MSYS*|CYGWIN*) separator=';' ;; esac
for test in CoverageTest ReplayTest ThreadTest LoaderTest; do
  java --enable-native-access=ALL-UNNAMED -Djava.library.path= \
    -cp "$jar_file$separator$tests" "com.ricemath.pauli.$test"
done
