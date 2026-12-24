import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { test } from "node:test";

test("Given maven.yml, when read, then publishing requires a v tag and local pinned actions", () => {
  const text = readFileSync(".github/workflows/maven.yml", "utf8");
  assert.match(text, /tags: \['v\*'\]/);
  assert.match(text, /workflow_dispatch:/);
  const publish = text.split(/^  publish:$/m)[1];
  assert.ok(publish);
  assert.match(
    publish,
    /if: github.event_name == 'push' && startsWith\(github.ref, 'refs\/tags\/v'\)/,
  );
  assert.match(publish, /environment: maven-central/);
  assert.match(publish, /needs: replay/);
  assert.match(publish, /MAVEN_CENTRAL_USERNAME/);
  assert.match(publish, /MAVEN_CENTRAL_PASSWORD/);
  assert.match(publish, /MAVEN_GPG_PRIVATE_KEY/);
  assert.match(publish, /MAVEN_GPG_PASSPHRASE/);
  assert.match(publish, /Missing Maven Central secret/);
  assert.match(publish, /already published/);
  for (const line of text
    .split("\n")
    .filter((line) => /^\s*(?:-\s*)?uses:/.test(line))) {
    assert.match(
      line,
      /uses: (actions\/[\w-]+|dtolnay\/rust-toolchain)@[a-f0-9]{40} #/,
    );
    assert.doesNotMatch(line, /\/\.github\/workflows\//);
  }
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
  assert.match(text, /bash java\/replay-jar.sh/);
  assert.match(text, /test "\$GITHUB_REF_NAME" = "v\$version"/);
});

test("Given Central responses, when the version check runs, then 200 skips, 404 publishes and other failures stop", () => {
  const source = String.raw`
import contextlib
import io
import os
import runpy
import tempfile
import urllib.error
from pathlib import Path
from unittest.mock import MagicMock, patch

for status in (200, 404, 403, 500):
    with tempfile.TemporaryDirectory() as folder:
        output = Path(folder) / "output"
        error = urllib.error.HTTPError("https://example.invalid", status, "test", None, None)
        with patch.dict(os.environ, {"GITHUB_OUTPUT": str(output)}), patch(
            "urllib.request.urlopen", return_value=MagicMock(),
            side_effect=None if status == 200 else error
        ), contextlib.redirect_stdout(io.StringIO()):
            try:
                runpy.run_path("java/central-exists.py", run_name="__main__")
            except urllib.error.HTTPError:
                assert status not in (200, 404)
                assert not output.exists()
            else:
                assert status in (200, 404)
                assert output.read_text() == ("exists=true\n" if status == 200 else "exists=false\n")
`;
  const result = spawnSync("python3", ["-I", "-c", source], {
    encoding: "utf8",
    timeout: 2000,
  });
  assert.equal(result.status, 0, result.stderr);
});

test("Given no publish secrets, when the workflow checks them, then it fails clearly without printing values", () => {
  const text = readFileSync(".github/workflows/maven.yml", "utf8");
  const check = text.match(
    /          for name in MAVEN_CENTRAL_USERNAME[^]*?          done/,
  )[0];
  const result = spawnSync("bash", ["-c", check], {
    env: {},
    encoding: "utf8",
    timeout: 1000,
  });
  assert.equal(result.status, 1);
  assert.match(
    result.stderr,
    /Missing Maven Central secret: MAVEN_CENTRAL_USERNAME/,
  );
  assert.match(
    text,
    /cmp "tested\/ricemath-pauli-\$version.jar" "java\/target\/ricemath-pauli-\$version.jar"/,
  );
});
