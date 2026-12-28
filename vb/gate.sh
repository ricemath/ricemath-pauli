#!/usr/bin/env bash
# Gate of the Visual Basic package: build, run the tests and run the example of the page.
set -euo pipefail
cd "$(dirname "$0")/.."
command -v dotnet >/dev/null 2>&1 || { echo "SKIPPED: Visual Basic: dotnet is not installed, nothing was tested"; exit 0; }
export DOTNET_CLI_TELEMETRY_OPTOUT=1 DOTNET_NOLOGO=1
cargo build --release --offline --locked -p ricemath-pauli-capi
lib="$PWD/target/release/libricemath_pauli_capi.so"
[ -f "$lib" ] || { echo "Visual Basic: the C library $lib is not built" >&2; exit 1; }
python3 -I -c 'import shutil; shutil.rmtree("target/vb", ignore_errors=True)'
mkdir -p target/vb/nosrc target/vb/page
src="$PWD/target/vb/nosrc"
# The replay data is the committed folder tests/fixtures and tests/data, as in the C# step.
for p in vb/example/Example.vbproj vb/tests/RiceMath.Pauli.Vb.Tests.vbproj; do
  dotnet restore "$p" "-p:RestoreSources=$src" >/dev/null
  dotnet build "$p" --no-restore -c Release -warnaserror -nologo -v q
done
RICEMATH_PAULI_LIB="$lib" RICEMATH_PAULI_REPO="$PWD" \
  dotnet target/vb/bin/RiceMath.Pauli.Vb.Tests/Release/net10.0/RiceMath.Pauli.Vb.Tests.dll
# The example and its output come from the page.
python3 -I - target/vb/page <<'PY'
import re, sys
from pathlib import Path
text = Path("vb/README.md").read_text(encoding="utf-8")
part = text.split("\n## Example", 1)[1].split("\n## ", 1)[0]
code = re.search(r"```vb\n(.*?)```", part, re.S).group(1)
want = re.search(r"Output:\n\n```text\n(.*?)```", part, re.S).group(1)
Path("vb/example/Program.vb").read_text(encoding="utf-8") == code or sys.exit("Visual Basic: vb/example/Program.vb differs from the page")
Path(sys.argv[1], "expected.txt").write_text(want, encoding="utf-8")
PY
RICEMATH_PAULI_LIB="$lib" dotnet target/vb/bin/Example/Release/net10.0/Example.dll > target/vb/page/actual.txt
diff target/vb/page/expected.txt target/vb/page/actual.txt || { echo "Visual Basic: the example output differs from the page" >&2; exit 1; }
echo "Visual Basic: tests and example passed"
