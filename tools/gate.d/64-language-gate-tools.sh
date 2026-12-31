#!/usr/bin/env bash
set -euo pipefail

repo=$PWD
bin="$repo/target/language-gate-tools/bin"
mkdir -p "$bin"
for name in bash dirname readlink; do
  ln -sf "$(command -v "$name")" "$bin/$name"
done

failed=0
for item in 'kotlin kotlinc' 'php php' 'swift swift' 'vb dotnet'; do
  read -r folder tool <<< "$item"
  output="$repo/target/language-gate-tools/$folder.out"
  status=0
  PATH="$bin" bash "$repo/$folder/gate.sh" >"$output" 2>&1 || status=$?
  if [ "$status" -ne 1 ] || ! grep -Fxq "MISSING TOOL: $tool" "$output"; then
    echo "language gate tool check failed: $folder (status $status)" >&2
    cat "$output" >&2
    failed=1
  fi
  if grep -Eq 'S[K]IPPED' "$repo/$folder/gate.sh"; then
    echo "language gate contains a skipped-tool check: $folder" >&2
    failed=1
  fi
done

if [ "$failed" -ne 0 ]; then
  exit 1
fi
echo "language gate missing-tool checks passed"
