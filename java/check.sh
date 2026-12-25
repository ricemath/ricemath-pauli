#!/usr/bin/env bash
# Compile, document and test the Java binding. Run from the repository root.
# Needs JDK tools (Java 22 or later) and the built C library in target/release.
set -euo pipefail
for tool in javac java javadoc jar; do
  command -v "$tool" >/dev/null 2>&1 || { echo "required tool $tool is not installed" >&2; exit 1; }
done
out=target/java
python3 -c 'import shutil; shutil.rmtree("target/java", ignore_errors=True)'
mkdir -p "$out/main" "$out/test" "$out/doc"
main_files=$(find java/src/main/java -name '*.java' | sort)
test_files=$(find java/src/test/java -name '*.java' | sort)
# shellcheck disable=SC2086
native_flag=""
# JDK 24 and later warn on each restricted method unless native access is declared.
if javac --help-lint 2>&1 | grep -q '^ *restricted '; then
  native_flag="-Xlint:-restricted"
fi
javac --release 22 -Xlint:all -Werror $native_flag -d "$out/main" $main_files
# shellcheck disable=SC2086
javadoc -Xdoclint:all -Werror -quiet -d "$out/doc" $main_files
# shellcheck disable=SC2086
javac --release 22 -Xlint:all -Werror $native_flag -cp "$out/main" -d "$out/test" $test_files
case "$(uname -s)" in
  Linux) os=linux; file=libricemath_pauli_capi.so ;;
  Darwin) os=macos; file=libricemath_pauli_capi.dylib ;;
  *) os=windows; file=ricemath_pauli_capi.dll ;;
esac
case "$(uname -m)" in
  x86_64|amd64) arch=x86_64 ;;
  aarch64|arm64) arch=aarch64 ;;
  *) echo "unsupported architecture" >&2; exit 1 ;;
esac
lib="$PWD/target/release/$file"
[ -f "$lib" ] || { echo "the C library $lib is not built" >&2; exit 1; }
for t in CoverageTest ReplayTest StateTest ErrorTest ThreadTest; do
  java --enable-native-access=ALL-UNNAMED -Dricemath.pauli.lib="$lib" -cp "$out/main:$out/test" \
    "com.ricemath.pauli.$t"
done

# The gate uses only JDK tools; Maven and network access are not needed.
python3 -I java/check-pom.py
mkdir -p "$out/resources/native/$os-$arch" "$out/resources/META-INF"
cp "$lib" "$out/resources/native/$os-$arch/$file"
cp LICENSE-MIT LICENSE-APACHE NOTICE "$out/resources/META-INF/"
jar --create --file "$out/ricemath-pauli.jar" -C "$out/main" . -C "$out/resources" .
bash java/replay-jar.sh "$out/ricemath-pauli.jar" "$out/test"
