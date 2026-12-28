#!/usr/bin/env bash
# Gate of the Kotlin package: build, run the tests and run the example of the page.
set -euo pipefail
cd "$(dirname "$0")/.."
command -v kotlinc >/dev/null 2>&1 || { echo "SKIPPED: Kotlin: kotlinc is not installed, nothing was tested"; exit 0; }
for tool in javac java python3; do
  command -v "$tool" >/dev/null 2>&1 || { echo "Kotlin: required tool $tool is not installed" >&2; exit 1; }
done
stdlib="$(dirname "$(readlink -f "$(command -v kotlinc)")")/../lib/kotlin-stdlib.jar"
[ -f "$stdlib" ] || { echo "Kotlin: kotlin-stdlib.jar is not in $stdlib" >&2; exit 1; }
cargo build --release --offline --locked -p ricemath-pauli-capi
lib="$PWD/target/release/libricemath_pauli_capi.so"
[ -f "$lib" ] || { echo "Kotlin: the C library $lib is not built" >&2; exit 1; }
out=target/kotlin
python3 -I -c 'import shutil; shutil.rmtree("target/kotlin", ignore_errors=True)'
mkdir -p "$out/java" "$out/main" "$out/test" "$out/example"
# The replay data is the committed folder tests/fixtures, as in the Java step.
javac --release 22 -d "$out/java" $(find java/src/main/java -name '*.java' | sort)
kotlinc -Werror -jvm-target 22 -cp "$out/java" -d "$out/main" \
  $(find kotlin/src/main/kotlin -name '*.kt' | sort)
kotlinc -Werror -jvm-target 22 -cp "$out/java:$out/main" -d "$out/test" \
  $(find kotlin/src/test/kotlin -name '*.kt' | sort)
cp="$out/java:$out/main:$out/test:$stdlib"
for t in coverage replay errors page; do
  java --enable-native-access=ALL-UNNAMED -Dricemath.pauli.lib="$lib" -cp "$cp" TestMainKt "$t"
done
# The example and its output come from the page.
python3 -I - "$out/example" <<'PY'
import re, sys
from pathlib import Path
text = Path("kotlin/README.md").read_text(encoding="utf-8")
part = text.split("\n## Example", 1)[1].split("\n## ", 1)[0]
code = re.search(r"```kotlin\n(.*?)```", part, re.S).group(1)
want = re.search(r"Output:\n\n```text\n(.*?)```", part, re.S).group(1)
Path(sys.argv[1], "Bell.kt").write_text(code, encoding="utf-8")
Path(sys.argv[1], "expected.txt").write_text(want, encoding="utf-8")
PY
kotlinc -Werror -jvm-target 22 -cp "$out/java:$out/main" -d "$out/example" "$out/example/Bell.kt"
java --enable-native-access=ALL-UNNAMED -Dricemath.pauli.lib="$lib" \
  -cp "$out/java:$out/main:$out/example:$stdlib" BellKt > "$out/example/actual.txt"
diff "$out/example/expected.txt" "$out/example/actual.txt" || { echo "Kotlin: the example output differs from the page" >&2; exit 1; }
echo "Kotlin: tests and example passed"
