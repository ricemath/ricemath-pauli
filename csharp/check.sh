#!/usr/bin/env bash
# Build, format-check and test the C# binding. Run from the repository root.
# Needs the dotnet SDK and the built C library in target/release. No package source is used.
set -euo pipefail
command -v dotnet >/dev/null 2>&1 || { echo "required tool dotnet is not installed" >&2; exit 1; }
case "$(uname -s)" in
  Linux) file=libricemath_pauli_capi.so ;;
  Darwin) file=libricemath_pauli_capi.dylib ;;
  *) file=ricemath_pauli_capi.dll ;;
esac
lib="$PWD/target/release/$file"
[ -f "$lib" ] || { echo "the C library $lib is not built" >&2; exit 1; }
export DOTNET_CLI_TELEMETRY_OPTOUT=1 DOTNET_NOLOGO=1
projects="csharp/src/RiceMath.Pauli.csproj csharp/tests/RiceMath.Pauli.Tests.csproj"
for p in $projects; do
  dotnet restore "$p" --source "" >/dev/null
done
dotnet build csharp/tests/RiceMath.Pauli.Tests.csproj --no-restore -c Release -nologo -v q
for p in $projects; do
  dotnet format "$p" --verify-no-changes --no-restore
done
RICEMATH_PAULI_LIB="$lib" RICEMATH_PAULI_REPO="$PWD" \
  dotnet target/csharp/bin/RiceMath.Pauli.Tests/Release/net10.0/RiceMath.Pauli.Tests.dll
