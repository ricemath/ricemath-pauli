import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

const text = readFileSync(".github/workflows/nuget.yml", "utf8");

test("Given nuget.yml, when read, then only a v tag publishes from the nuget environment", () => {
  assert.match(text, /tags: \['v\*'\]/);
  assert.match(text, /workflow_dispatch:/);
  const publish = text.split(/^  publish:$/m)[1];
  assert.ok(publish);
  assert.match(
    publish,
    /if: github.event_name == 'push' && startsWith\(github.ref, 'refs\/tags\/v'\)/,
  );
  assert.match(publish, /environment: nuget/);
  assert.match(publish, /needs: replay/);
  assert.match(publish, /Missing NuGet secret: NUGET_API_KEY/);
  assert.match(publish, /already on NuGet/);
  assert.doesNotMatch(text.split(/^  publish:$/m)[0], /nuget push/);
});

test("Given nuget.yml, when read, then each action has a full commit id and none is a workflow of another repository", () => {
  const uses = text.split("\n").filter((line) => /^\s*(?:-\s*)?uses:/.test(line));
  assert.ok(uses.length > 0);
  for (const line of uses) {
    assert.match(line, /uses: (actions\/[\w-]+|dtolnay\/rust-toolchain)@[a-f0-9]{40} #/);
    assert.doesNotMatch(line, /ricemath\/|\.github\/workflows\//);
  }
});

test("Given nuget.yml, when read, then it builds the platforms of c-release.yml and replays on each", () => {
  const c = readFileSync(".github/workflows/c-release.yml", "utf8");
  const targets = [
    ...c.matchAll(
      /- target: (\S+)\n\s+os: (\S+)\n\s+shared: \S+\n\s+static: \S+\n\s+level: baseline/g,
    ),
  ].filter(([, target]) => target !== "aarch64-pc-windows-msvc");
  assert.equal(targets.length, 5);
  for (const [, target, os] of targets) {
    assert.ok(text.includes(`- target: ${target}\n            os: ${os}`));
  }
  assert.match(text, /merge-multiple: true/);
  assert.match(text, /matrix: \*platforms/);
  assert.match(text, /unset RICEMATH_PAULI_LIB/);
});
