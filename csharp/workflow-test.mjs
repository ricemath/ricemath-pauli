import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

const text = readFileSync(".github/workflows/nuget.yml", "utf8");
const packSh = readFileSync("csharp/pack.sh", "utf8");

test("Given nuget.yml, when read, then it starts on a v tag and on a nuget/** branch and publishes nothing", () => {
  assert.match(text, /tags: \['v\*'\]/);
  assert.match(text, /branches: \['nuget\/\*\*'\]/);
  assert.match(text, /workflow_dispatch:/);
  assert.doesNotMatch(text, /^  publish:$/m);
  assert.doesNotMatch(text, /nuget push/);
  assert.doesNotMatch(text, /NUGET_API_KEY/);
  assert.doesNotMatch(text, /environment: nuget/);
  assert.doesNotMatch(text, /api\.nuget\.org/);
});

test("Given nuget.yml, when read, then the package job uploads the tested nupkg as nuget-package from the ubuntu-24.04 leg only", () => {
  const pkg = text.split(/^  package:$/m)[1];
  assert.ok(pkg);
  assert.match(pkg, /if: matrix\.os == 'ubuntu-24\.04'/);
  assert.match(pkg, /name: nuget-package/);
  assert.match(pkg, /path: target\/csharp\/pkg\/\*\.nupkg/);
  assert.match(pkg, /if-no-files-found: error/);
  assert.match(pkg, /bash csharp\/pack\.sh target\/csharp\/native/);
});

test("Given csharp/pack.sh, when read, then it writes the package to target/csharp/pkg, the folder the workflow uploads", () => {
  assert.match(packSh, /-o target\/csharp\/pkg /);
  assert.match(packSh, /pkg="target\/csharp\/pkg\/RiceMath\.Pauli\.\$version\.nupkg"/);
  assert.match(packSh, /--source "\$PWD\/target\/csharp\/pkg"/);
  assert.doesNotMatch(packSh, /target\/nuget/);
});

test("Given nuget.yml, when read, then each action has a full commit id and none is a workflow of another repository", () => {
  const uses = text.split("\n").filter((line) => /^\s*(?:-\s*)?uses:/.test(line));
  assert.ok(uses.length > 0);
  for (const line of uses) {
    assert.match(line, /uses: (actions\/[\w-]+|dtolnay\/rust-toolchain)@[a-f0-9]{40} #/);
    assert.doesNotMatch(line, /ricemath\/|\.github\/workflows\//);
  }
});

test("Given nuget.yml, when read, then it builds the platforms of c-release.yml and packs from each native artifact", () => {
  const c = readFileSync(".github/workflows/c-release.yml", "utf8");
  const targets = [...c.matchAll(/- target: (\S+)\n\s+os: (\S+)/g)];
  assert.equal(targets.length, 5);
  for (const [, target, os] of targets) {
    assert.ok(text.includes(`- target: ${target}\n            os: ${os}`));
  }
  assert.match(text, /merge-multiple: true/);
  assert.match(text, /pattern: native-\*/);
  assert.match(packSh, /unset RICEMATH_PAULI_LIB/);
});
