#!/usr/bin/env bash
# Build the wasm32-unknown-unknown module and put it and the licence files into wasm/js/ for npm pack.
# The copied files are git-ignored. Extra arguments go to cargo build (for example --offline --locked).
set -euo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cargo build --release --target wasm32-unknown-unknown --manifest-path "$root/wasm/Cargo.toml" "$@"
target_dir="${CARGO_TARGET_DIR:-$root/target}"
cp "$target_dir/wasm32-unknown-unknown/release/ricemath_pauli_wasm.wasm" "$root/wasm/js/pauli.wasm"
for f in LICENSE-MIT LICENSE-APACHE NOTICE; do cp "$root/$f" "$root/wasm/js/$f"; done
echo "wasm/js: pauli.wasm $(wc -c < "$root/wasm/js/pauli.wasm") bytes, LICENSE-MIT, LICENSE-APACHE, NOTICE"
