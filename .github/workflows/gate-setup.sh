#!/usr/bin/env bash
# Network provisioning is separate from the offline gate.
set -euo pipefail
sudo apt-get update
sudo apt-get install -y build-essential clang-tidy cppcheck gcc-mingw-w64-x86-64 \
  libffi-platypus-perl octave-dev libperl-critic-perl libtest2-suite-perl \
  octave perltidy wine wine64 python3-venv python3-pip perl-doc openjdk-22-jdk-headless
rustup target add thumbv7em-none-eabihf wasm32-unknown-unknown x86_64-pc-windows-gnu
sudo npm install --global typescript@5.9.3
python3 -m pip install --user --break-system-packages ruff==0.17.6 miss_hit==0.9.44 \
  pytest==9.0.2 maturin==1.9.0
go install mvdan.cc/gofumpt@v0.8.0
go install golang.org/x/tools/cmd/goimports@v0.31.0
go install honnef.co/go/tools/cmd/staticcheck@v0.8.2
go install github.com/golangci/golangci-lint/v2/cmd/golangci-lint@v2.15.0
JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"
npm install --prefix "$JS_TOOLS" --no-audit --no-fund \
  typescript@5.9.3 @types/node@22.20.7 eslint@9.39.5 prettier@3.10.1 typescript-eslint@8.74.0
cargo fetch --locked
cargo fetch --locked --manifest-path capi/Cargo.toml
