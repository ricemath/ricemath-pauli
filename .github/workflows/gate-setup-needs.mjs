// The gate runs in the shared tool image (ghcr.io/ricemath/ricemath-gate), which has every tool.
// The setup script only fetches crates for this repository. These tests fail when a tool
// installation comes back into the setup script.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

// Each installer: a name, a pattern for the setup text, and an example line that it matches.
// The pattern uses word bounds, so "pipefail" in the shell options is not an installer.
export const installers = [
  { name: "apt-get", pattern: /\bapt(?:-get)?\b/, example: "apt-get install tool" },
  { name: "npm", pattern: /\bnpm\s+(?:install|i)\b/, example: "npm install tool" },
  { name: "pip", pattern: /\bpip3?\b/, example: "pip install tool" },
  { name: "rustup", pattern: /\brustup\b/, example: "rustup target add tool" },
  { name: "go install", pattern: /\bgo install\b/, example: "go install tool" },
  { name: "sudo", pattern: /\bsudo\b/, example: "sudo tool" },
  { name: "curl", pattern: /\bcurl\b/, example: "curl -o tool" },
  { name: "wget", pattern: /\bwget\b/, example: "wget tool" },
];

export function installersIn(setupText) {
  return installers
    .filter(({ pattern }) => pattern.test(setupText))
    .map(({ name }) => name);
}

const setup = readFileSync(".github/workflows/gate-setup.sh", "utf8");

test("Given the setup script, when read, then it installs no tool", () => {
  assert.deepEqual(installersIn(setup), []);
});
test("Given the setup script, when read, then it fetches the crates of each tracked Cargo.lock", () => {
  assert.match(setup, /git ls-files '\*Cargo\.lock'/);
  assert.match(setup, /cargo fetch --locked --manifest-path "\$folder\/Cargo\.toml"/);
});
for (const { name, example } of installers)
  test(`Given ${name} added to the setup, when the prerequisites test runs, then it fails and names ${name}`, () => {
    assert.deepEqual(installersIn(setup + `\n${example}\n`), [name]);
  });
test("Given the setup script, when read, then it names the image module mpmath 1.3.0", () => {
  assert.match(setup, /mpmath 1\.3\.0/);
});
