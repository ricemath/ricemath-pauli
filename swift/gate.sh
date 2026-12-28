#!/usr/bin/env bash
# Build, test and run the Swift package over the C library. Run from anywhere.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."
command -v swift >/dev/null 2>&1 || { echo "SKIPPED: Swift: swift is not installed, nothing was tested"; exit 0; }

lib_dir="$PWD/target/release"
out="$PWD/target/swift"
mkdir -p "$out"

nice -n 10 cargo build --release --offline --locked -p ricemath-pauli-capi
[ -f "$lib_dir/libricemath_pauli_capi.so" ] || { echo "swift: the C library is not built" >&2; exit 1; }

# The replay data is the committed data of the Java replay (tests/fixtures); no earlier step writes it.
[ -f tests/fixtures/gates.tsv ] || { echo "swift: replay data is missing" >&2; exit 1; }

flags=(--package-path swift --scratch-path "$out" -Xlinker -L"$lib_dir" -Xlinker -rpath -Xlinker "$lib_dir")

swift build "${flags[@]}" -Xswiftc -warnings-as-errors 2>&1 | tee "$out/build.log"
if grep -q "warning:" "$out/build.log"; then
  # The manifest warning about a missing test folder is not a build warning of the package code.
  if grep "warning:" "$out/build.log" | grep -vq "Source files for target"; then
    echo "swift: the build has a warning" >&2; exit 1
  fi
fi

swift test "${flags[@]}" -Xswiftc -warnings-as-errors 2>&1 | tee "$out/test.log"
executed=$(grep -E "^\s*Executed [0-9]+ tests?, with 0 failures" "$out/test.log" | tail -n 1 | sed -E 's/.*Executed ([0-9]+) test.*/\1/')
[ -n "${executed:-}" ] && [ "$executed" -gt 0 ] || { echo "swift: no executed test, or a test failed" >&2; exit 1; }
if grep -qE "XCTSkip|skipped" "$out/test.log"; then echo "swift: a test was skipped" >&2; exit 1; fi
echo "swift: $executed tests executed"

# The example of the page must be the example program, and its output must be the output of the page.
python3 -I - "$PWD" "$out" <<'PY'
import re, sys
root, out = sys.argv[1], sys.argv[2]
page = open(f"{root}/swift/README.md", encoding="utf-8").read()
code = re.search(r"## Example\n\n```swift\n(.*?)```\n\nOutput:\n\n```text\n(.*?)```", page, re.S)
if not code:
    sys.exit("swift: the page has no example with its output")
program = open(f"{root}/swift/Sources/RiceMathPauliExample/main.swift", encoding="utf-8").read()
if program.strip() != code.group(1).strip():
    sys.exit("swift: the example of the page is not the example program")
open(f"{out}/expected.txt", "w", encoding="utf-8").write(code.group(2))
PY
swift run "${flags[@]}" -Xswiftc -warnings-as-errors RiceMathPauliExample 2>/dev/null > "$out/actual.txt"
diff "$out/expected.txt" "$out/actual.txt" || { echo "swift: the example output differs from the page" >&2; exit 1; }
echo "swift: example output agrees with the page"
