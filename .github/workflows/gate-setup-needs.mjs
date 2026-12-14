// Each tool that tools/gate.sh uses comes from the runner image (ubuntu-24.04) or from
// gate-setup.sh. This table lists each tool that the setup must install, with a text that
// the setup must hold. The tests fail and name the tool when its text is gone.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

export const setupNeeds = {
  "clang-tidy": "clang-tidy",
  cppcheck: "cppcheck",
  gofumpt: "mvdan.cc/gofumpt@v",
  goimports: "golang.org/x/tools/cmd/goimports@v",
  "golangci-lint": "golangci-lint/v2/cmd/golangci-lint@v",
  staticcheck: "honnef.co/go/tools/cmd/staticcheck@v",
  miss_hit: "miss_hit==",
  mkoctfile: "octave-dev",
  octave: "octave ",
  perlcritic: "libperl-critic-perl",
  perltidy: "perltidy",
  ruff: "ruff==",
  tsc: "typescript@",
  wine: "wine ",
  "x86_64-w64-mingw32-gcc": "gcc-mingw-w64-x86-64",
  pytest: "pytest==",
  maturin: "maturin==",
  podchecker: "perl-doc",
  "python3 -m venv": "python3-venv",
  "FFI::Platypus": "libffi-platypus-perl",
  "Test2::V0": "libtest2-suite-perl",
  eslint: " eslint@",
  prettier: "prettier@",
  "@types/node": "@types/node@",
  "typescript-eslint": "typescript-eslint@",
  "cargo fetch": "cargo fetch --locked",
  "capi Cargo.lock": "--manifest-path capi/Cargo.toml",
  "Rust targets": "rustup target add thumbv7em-none-eabihf wasm32-unknown-unknown x86_64-pc-windows-gnu",
};

export function missingFromSetup(setupText, needs = setupNeeds) {
  return Object.entries(needs)
    .filter(([, text]) => !setupText.includes(text))
    .map(([tool]) => tool);
}

const setup = readFileSync(".github/workflows/gate-setup.sh", "utf8");
const gateText = readFileSync("tools/gate.sh", "utf8");

test("Given the setup script, when read, then it installs every tool the gate needs", () => {
  assert.deepEqual(missingFromSetup(setup), []);
});
for (const word of ["pytest", "maturin", "podchecker", "-m venv"])
  test(`Given the gate uses ${word}, when read, then the table names its setup`, () => {
    assert.ok(gateText.includes(word));
  });
for (const [tool, text] of Object.entries(setupNeeds))
  test(`Given ${tool} removed from the setup, when the prerequisites test runs, then it fails and names ${tool}`, () => {
    assert.deepEqual(missingFromSetup(setup.split(text).join("")), [tool]);
  });
