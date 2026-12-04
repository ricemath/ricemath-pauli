import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import {
  mkdtempSync,
  mkdirSync,
  writeFileSync,
  chmodSync,
  symlinkSync,
  readdirSync,
  readFileSync,
  rmSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { test } from "node:test";

const tools =
  "c++ cargo cc clang-tidy cppcheck g++ gcc go gofumpt goimports golangci-lint mh_lint mh_metric mh_style mkoctfile node octave perl perlcritic perltidy prove python3 ruff rustup staticcheck tsc wine x86_64-w64-mingw32-gcc".split(
    " ",
  );
const targets = [
  "thumbv7em-none-eabihf",
  "wasm32-unknown-unknown",
  "x86_64-pc-windows-gnu",
];
const gate = resolve("tools/gate.sh");

function checkWorkflowPins(folder) {
  for (const file of readdirSync(folder).filter((name) =>
    name.endsWith(".yml"),
  )) {
    for (const line of readFileSync(join(folder, file), "utf8").split("\n")) {
      if (
        /^\s*(?:-\s*)?uses:/.test(line) &&
        !/^\s*(?:-\s*)?uses: [\w.-]+\/[\w.-]+(?:\/[\w./-]+)?@[a-fA-F0-9]{40} # \S.*$/.test(
          line,
        )
      ) {
        throw new Error(
          `${file}: workflow action must be pinned by full commit hash: ${line.trim()}`,
        );
      }
    }
  }
}

if (process.argv[2] === "--check-workflows") {
  checkWorkflowPins(process.argv[3]);
} else {
  function runGate(options = {}) {
    const home = mkdtempSync(join(tmpdir(), "gate-prerequisites-"));
    const bin = join(home, "bin");
    mkdirSync(bin);
    const stub = (name, body) => {
      const path = join(bin, name);
      writeFileSync(path, `#!/bin/bash\n${body}\n`);
      chmodSync(path, 0o755);
    };
    for (const tool of tools) {
      if (tool !== options.missingTool) stub(tool, "exit 0");
    }
    symlinkSync("/usr/bin/dirname", join(bin, "dirname"));
    if (options.missingTool !== "cargo") {
      stub(
        "cargo",
        options.component
          ? `if [[ "$1" == "${options.component}" ]]; then exit 1; fi\nexit 0`
          : 'echo "unexpected cargo invocation" >&2\nexit 73',
      );
    }
    if (options.missingTool !== "rustup") {
      stub(
        "rustup",
        options.rustupFails
          ? "exit 9"
          : `printf '%s\\n' ${targets.filter((target) => target !== options.missingTarget).join(" ")}`,
      );
    }
    if (options.module) stub("perl", `[[ "$1" != "-M${options.module}" ]]`);
    try {
      return spawnSync("/bin/bash", [gate], {
        env: {
          HOME: home,
          PATH: bin,
          RICEMATH_JS_TOOLS: join(home, "js-tools"),
        },
        encoding: "utf8",
        timeout: 2000,
      });
    } finally {
      rmSync(home, { recursive: true, force: true });
    }
  }

  function expectFailure(options, message) {
    const result = runGate(options);
    assert.equal(result.status, 1, result.stderr);
    assert.ok(result.stderr.includes(`gate: ERROR: ${message}`), result.stderr);
    assert.doesNotMatch(
      result.stdout + result.stderr,
      /SKIPPED|GATE GREEN|unexpected cargo invocation/,
    );
  }

  for (const tool of tools)
    test(`Given missing ${tool}, when the gate runs, then it fails before cargo`, () => {
      expectFailure(
        { missingTool: tool },
        `required tool ${tool} is not installed`,
      );
    });
  for (const target of targets)
    test(`Given missing ${target}, when the gate runs, then it fails`, () => {
      expectFailure(
        { missingTarget: target },
        `required Rust target ${target} is not installed (rustup target add ${target})`,
      );
    });
  test("Given failing rustup, when targets are listed, then the gate reports the failure", () => {
    expectFailure({ rustupFails: true }, "cannot list installed Rust targets");
  });
  for (const module of ["FFI::Platypus", "Test2::V0"])
    test(`Given missing ${module}, when the gate runs, then it fails`, () => {
      expectFailure({ module }, `required Perl module ${module} is missing`);
    });
  for (const component of ["fmt", "clippy"])
    test(`Given missing ${component}, when the gate runs, then it fails`, () => {
      expectFailure(
        { component },
        `required Rust component ${component === "fmt" ? "rustfmt" : "clippy"} is not installed`,
      );
    });
  test("Given gate steps, when read, then tool skips and race-test fallbacks are absent", () => {
    const source = readFileSync(gate, "utf8");
    assert.doesNotMatch(source, /\bhave(?:_go)?\b|\bxll_ready\b/);
    const skips = source
      .split("\n")
      .filter((line) => line.includes("SKIPPED:"));
    assert.equal(skips.length, 5);
    for (const line of skips)
      assert.match(
        line,
        /SKIPPED: (?:no C files|no JavaScript files|excel\/(?:manifest\.xml|tools\/addin\.mjs) is not present)/,
      );
    const raceStep = source
      .split('step "Go: tests with the race detector, benchmarks once"')[1]
      .split("step ")[0];
    assert.match(raceStep, /CGO_ENABLED=1 go test -race/);
    assert.doesNotMatch(raceStep, /CGO_ENABLED=0/);
    for (const dependency of ["eslint", "prettier"]) {
      assert.ok(source.includes(`require_tool ${dependency}`));
    }
    for (const dependency of ["@types/node", "typescript-eslint"]) {
      assert.ok(
        source.includes(
          `required JavaScript package ${dependency} is not installed`,
        ),
      );
    }
  });
  test("Given release CI, when read, then setup and regression tests precede the plain gate run", () => {
    const source = readFileSync(".github/workflows/release-ci.yml", "utf8");
    assert.match(
      source,
      /bash \.github\/workflows\/gate-setup\.sh[\s\S]*node --test \.github\/workflows\/gate-prerequisites\.mjs[\s\S]*run: nice -n 10 tools\/gate\.sh/,
    );
    assert.doesNotMatch(source, /gate\.log|tee |tail -n/);
    checkWorkflowPins(".github/workflows");
  });
  test("Given push and pull request CI, when read, then the pinned gate job provisions and checks the project", () => {
    const source = readFileSync(".github/workflows/ci.yml", "utf8");
    assert.match(source, /^name: gate$/m);
    assert.match(source, /^on: \[push, pull_request\]$/m);
    assert.match(source, /permissions:\n  contents: read/);
    assert.match(source, /runs-on: ubuntu-24\.04/);
    assert.equal((source.match(/^  \w+:$/gm) ?? []).length, 1);
    assert.match(
      source,
      /rustup toolchain install 1\.100\.1 --profile minimal --component clippy,rustfmt\n\s+rustup default 1\.100\.1/,
    );
    assert.doesNotMatch(source, /dtolnay\/rust-toolchain/);
    assert.match(source, /node-version: 22/);
    assert.match(source, /go-version: '1\.26\.11'\n\s+cache: false/);
    assert.match(
      source,
      /bash \.github\/workflows\/gate-setup\.sh[\s\S]*node --test \.github\/workflows\/gate-prerequisites\.mjs[\s\S]*run: nice -n 10 tools\/gate\.sh/,
    );
    checkWorkflowPins(".github/workflows");
  });

  function releaseFilesCheck(change = () => {}) {
    const source = readFileSync(gate, "utf8");
    const marker = 'step "release files: CITATION.cff and .zenodo.json"';
    assert.ok(source.includes(marker), "release file gate step is present");
    const section = source.split(marker)[1].split("\nstep ")[0];
    assert.match(section, /python3 -I/);
    const folder = mkdtempSync(join(tmpdir(), "gate-release-files-"));
    try {
      for (const name of ["CITATION.cff", ".zenodo.json"])
        writeFileSync(join(folder, name), readFileSync(name));
      change(folder);
      return spawnSync("/bin/bash", ["-c", section], {
        cwd: folder,
        encoding: "utf8",
        timeout: 2000,
      });
    } finally {
      rmSync(folder, { recursive: true, force: true });
    }
  }

  test("Given real release files, when the release gate step runs, then blank owner fields pass", () => {
    const result = releaseFilesCheck();
    assert.equal(result.status, 0, result.stderr);
  });
  for (const field of ["orcid", "doi", "date-released"])
    test(`Given CITATION.cff with filled ${field}, when the release gate step runs, then it fails`, () => {
      const result = releaseFilesCheck((folder) => {
        const path = join(folder, "CITATION.cff");
        writeFileSync(
          path,
          readFileSync(path, "utf8") + `\n${field}: "filled"\n`,
        );
      });
      assert.equal(result.status, 1, result.stderr);
      assert.match(result.stderr, new RegExp(field));
    });
  for (const field of ["doi", "publication_date", "orcid", "title", "license"])
    test(`Given .zenodo.json with incorrect ${field}, when the release gate step runs, then it fails`, () => {
      const result = releaseFilesCheck((folder) => {
        const path = join(folder, ".zenodo.json");
        const data = JSON.parse(readFileSync(path, "utf8"));
        if (field === "orcid")
          data.creators.push({ name: "Rice, Kevin J.", orcid: "filled" });
        else data[field] = "filled";
        writeFileSync(path, JSON.stringify(data));
      });
      assert.equal(result.status, 1, result.stderr);
      assert.match(result.stderr, new RegExp(field));
    });
  test("Given workflow actions, when checked, then only full hashes with tags pass", () => {
    const folder = mkdtempSync(join(tmpdir(), "gate-workflows-"));
    try {
      const check = () =>
        spawnSync(
          process.execPath,
          [
            resolve(".github/workflows/gate-prerequisites.mjs"),
            "--check-workflows",
            folder,
          ],
          { encoding: "utf8", timeout: 2000 },
        );
      assert.equal(check().status, 0);
      const file = join(folder, "test.yml");
      writeFileSync(file, "- uses: actions/checkout@v4\n");
      const unpinned = check();
      assert.equal(unpinned.status, 1);
      assert.match(unpinned.stderr, /must be pinned/);
      writeFileSync(
        file,
        "- uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2\n",
      );
      assert.equal(check().status, 0);
    } finally {
      rmSync(folder, { recursive: true, force: true });
    }
  });
}
