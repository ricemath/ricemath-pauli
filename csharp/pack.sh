#!/usr/bin/env bash
# Pack the C# binding with the C library into target/csharp/pkg, then run the replay against that package
# from the local folder only. No library variable is set. Run from the repository root.
# Optional first argument: a folder that holds runtimes/<rid>/native/ (the assembled libraries of the workflow).
# Without it the C library of this platform is taken from target/release.
set -euo pipefail
command -v dotnet >/dev/null 2>&1 || { echo "required tool dotnet is not installed" >&2; exit 1; }
export DOTNET_CLI_TELEMETRY_OPTOUT=1 DOTNET_NOLOGO=1
version=$(sed -n 's/^version = "\([^"]*\)"/\1/p' Cargo.toml)
case "$(uname -s)-$(uname -m)" in
  Linux-x86_64) rid=linux-x64; file=libricemath_pauli_capi.so ;;
  Linux-aarch64 | Linux-arm64) rid=linux-arm64; file=libricemath_pauli_capi.so ;;
  Darwin-x86_64) rid=osx-x64; file=libricemath_pauli_capi.dylib ;;
  Darwin-arm64) rid=osx-arm64; file=libricemath_pauli_capi.dylib ;;
  MINGW*-aarch64 | MSYS*-aarch64) rid=win-arm64; file=ricemath_pauli_capi.dll ;;
  MINGW* | MSYS* | CYGWIN*) rid=win-x64; file=ricemath_pauli_capi.dll ;;
  *) echo "unknown platform $(uname -s)-$(uname -m)" >&2; exit 1 ;;
esac
natives="${1:-}"
if [ -z "$natives" ]; then
  [ -f "target/release/$file" ] || { echo "the C library target/release/$file is not built" >&2; exit 1; }
  natives="$PWD/target/csharp/natives"
  rm -rf "$natives"
  mkdir -p "$natives/runtimes/$rid/native"
  cp "target/release/$file" "$natives/runtimes/$rid/native/"
fi
natives=$(cd "$natives" && pwd)
rm -rf target/csharp/pkg target/csharp/replay-packages
mkdir -p target/csharp/pkg
dotnet pack csharp/src/RiceMath.Pauli.csproj -c Release -nologo -v q -o target/csharp/pkg "-p:PauliNatives=$natives"
pkg="target/csharp/pkg/RiceMath.Pauli.$version.nupkg"
[ -f "$pkg" ] || { echo "the package is not named for the version $version of Cargo.toml" >&2; exit 1; }
python3 -I csharp/check-package.py "$pkg" "$version"
unset RICEMATH_PAULI_LIB
dotnet restore csharp/replay/RiceMath.Pauli.Replay.csproj --source "$PWD/target/csharp/pkg" \
  --packages "$PWD/target/csharp/replay-packages" "-p:PauliVersion=$version" >/dev/null
dotnet build csharp/replay/RiceMath.Pauli.Replay.csproj --no-restore -c Release -nologo -v q "-p:PauliVersion=$version"
RICEMATH_PAULI_REPO="$PWD" dotnet target/csharp/bin/RiceMath.Pauli.Replay/Release/net10.0/RiceMath.Pauli.Replay.dll
