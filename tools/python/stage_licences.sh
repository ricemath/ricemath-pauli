#!/usr/bin/env bash
# Stage root licence files for a Python wheel build.
set -euo pipefail

ROOT=$(cd "$(dirname "$0")/../.." && pwd)
for name in LICENSE-MIT LICENSE-APACHE NOTICE; do
  if [ ! -f "$ROOT/$name" ]; then
    echo "wheel licences: missing root $name" >&2
    exit 1
  fi
done

for name in LICENSE-MIT LICENSE-APACHE NOTICE; do
  cp "$ROOT/$name" "$ROOT/python/$name"
done
