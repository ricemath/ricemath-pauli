// The gate runs in the shared tool image (ghcr.io/ricemath/ricemath-gate), which has every tool.
// The setup script only fetches crates for this repository. These tests fail when a tool
// installation comes back into the setup script.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

// Word patterns of the installers. "pipefail" in the shell options is not an installer.
export const installers = [
  "apt-get",
  "apt install",
  "npm (?:install|i)\\b",
  "\\bpip3?\\b",
  "rustup",
  "go install",
  "\\bsudo\\b",
  "\\bcurl\\b",
  "\\bwget\\b",
];

export function installersIn(setupText) {
  return installers
    .filter((text) => new RegExp(text).test(setupText))
    .map((text) => text.replace(/\\/g, ""));
}

const setup = readFileSync(".github/workflows/gate-setup.sh", "utf8");

test("Given the setup script, when read, then it installs no tool", () => {
  assert.deepEqual(installersIn(setup), []);
});
test("Given the setup script, when read, then it fetches the crates of each tracked Cargo.lock", () => {
  assert.match(setup, /git ls-files '\*Cargo\.lock'/);
  assert.match(setup, /cargo fetch --locked --manifest-path "\$folder\/Cargo\.toml"/);
});
for (const text of installers) {
  const name = text.replace(/\\/g, "");
  test(`Given ${name} added to the setup, when the prerequisites test runs, then it fails and names ${name}`, () => {
    const example = name.replace(/\(\?:.*\)\\b$/, "install");
    assert.deepEqual(installersIn(setup + `\n${example} example\n`), [name]);
  });
}
