#!/usr/bin/env bash
# Build a source package without duplicating the root licence files.
set -euo pipefail

if [ "$#" -ne 1 ]; then
  echo "usage: tools/python/build_sdist.sh OUT_FOLDER" >&2
  exit 2
fi

ROOT=$(cd "$(dirname "$0")/../.." && pwd)
OUT=$1
case "$OUT" in
  /*) ;;
  *) OUT="$ROOT/$OUT" ;;
esac
mkdir -p "$OUT"

names=(LICENSE-MIT LICENSE-APACHE NOTICE)
stash=$(mktemp -d "${TMPDIR:-/tmp}/pauli-sdist-licences.XXXXXX")
moved=()
restore() {
  local status=$?
  trap - EXIT
  for name in "${moved[@]}"; do
    mv "$stash/$name" "$ROOT/python/$name"
  done
  rmdir "$stash"
  exit "$status"
}
trap restore EXIT

for name in "${names[@]}"; do
  if [ -e "$ROOT/python/$name" ]; then
    if [ -e "$ROOT/$name" ]; then
      mv "$ROOT/python/$name" "$stash/$name"
      moved+=("$name")
    else
      echo "source package: missing root $name" >&2
      exit 1
    fi
  fi
done

cd "$ROOT/python"
"${MATURIN:-maturin}" sdist --out "$OUT"
