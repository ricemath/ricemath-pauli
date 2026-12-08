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
        /SKIPPED: (?:no C files|no JavaScript files|excel\/(?:manifest\.xml|tools\/addin\.mjs) is not present|setuptools or wheel is not installed)/,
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
  let packageList;
  function repositoryPackageList() {
    if (packageList === undefined) {
      const result = spawnSync(
        "cargo",
        ["package", "--list", "--allow-dirty", "--offline"],
        { encoding: "utf8", timeout: 50000 },
      );
      assert.equal(result.status, 0, result.stderr);
      packageList = result.stdout.split("\n").filter((line) => line !== "");
    }
    return packageList;
  }
  function cratePackageCheck(lines, exitCode = 0) {
    const source = readFileSync(gate, "utf8");
    const marker = 'step "crates.io package: file list and size"';
    assert.ok(source.includes(marker), "crates.io package gate step is present");
    const section = source.split(marker)[1].split("\nstep ")[0];
    assert.match(section, /python3 -I/);
    const folder = mkdtempSync(join(tmpdir(), "gate-crate-package-"));
    try {
      writeFileSync(join(folder, "list.txt"), lines.join("\n") + "\n");
      const stub = join(folder, "cargo");
      writeFileSync(
        stub,
        `#!/bin/sh\ncat '${join(folder, "list.txt")}'\nexit ${exitCode}\n`,
      );
      chmodSync(stub, 0o755);
      return spawnSync("/bin/bash", ["-c", section], {
        cwd: resolve("."),
        env: { ...process.env, PATH: `${folder}:${process.env.PATH}` },
        encoding: "utf8",
        timeout: 20000,
      });
    } finally {
      rmSync(folder, { recursive: true, force: true });
    }
  }

  test("Given the package list of this repository, when the crates.io package step runs, then it passes", () => {
    const result = cratePackageCheck(repositoryPackageList());
    assert.equal(result.status, 0, result.stderr);
    assert.match(result.stdout, /crates\.io package: \d+ files, archive \d+ bytes/);
  });
  test("Given an extra path tools/gate.sh, when the crates.io package step runs, then it fails and names it", () => {
    const result = cratePackageCheck([...repositoryPackageList(), "tools/gate.sh"]);
    assert.equal(result.status, 1, result.stderr);
    assert.match(result.stderr, /not allowed.*tools\/gate\.sh/);
  });
  test("Given a list without LICENSE-MIT, when the crates.io package step runs, then it fails", () => {
    const result = cratePackageCheck(
      repositoryPackageList().filter((line) => line !== "LICENSE-MIT"),
    );
    assert.equal(result.status, 1, result.stderr);
    assert.match(result.stderr, /missing.*LICENSE-MIT/);
  });
  test("Given a cargo that exits 1, when the crates.io package step runs, then it fails", () => {
    const result = cratePackageCheck(repositoryPackageList(), 1);
    assert.equal(result.status, 1, result.stderr);
    assert.match(result.stderr, /cargo package --list failed/);
  });
  test("Given the release workflow, when read, then it publishes from a v tag through trusted publishing only", () => {
    const text = readFileSync(".github/workflows/release.yml", "utf8");
    assert.match(text, /^name: release$/m);
    assert.match(text, /^on:\n  push:\n    tags: \["v\*"\]\npermissions:\n  contents: read\njobs:/m);
    assert.equal(text.match(/^on:/gm).length, 1);
    assert.doesNotMatch(text, /pull_request|workflow_dispatch|schedule|release:/);
    assert.doesNotMatch(text, /secrets\./);
    assert.equal(text.match(/id-token: write/g).length, 1);
    const [check, publish] = text.split(/^  publish-crate:$/m);
    assert.ok(publish, "job publish-crate is present");
    assert.doesNotMatch(check, /id-token/);
    assert.match(check, /^  check:$/m);
    assert.match(check, /bash \.github\/workflows\/gate-setup\.sh[\s\S]*nice -n 10 tools\/gate\.sh/);
    assert.match(check, /test "\$\{GITHUB_REF_NAME\}" = "v\$\{v\}"/);
    assert.match(check, /cargo publish --dry-run --locked/);
    assert.match(publish, /^    needs: check$/m);
    assert.match(publish, /^    environment: crates-io$/m);
    assert.match(publish, /^    permissions:\n      contents: read\n      id-token: write$/m);
    assert.match(publish, /id: exists[\s\S]*index\.crates\.io\/ri\/ce\/ricemath-pauli/);
    assert.match(
      publish,
      /uses: rust-lang\/crates-io-auth-action@3268eb413133e2960fa4ae0e963ca76380c54cd9 # v1\.0\.6\n\s+id: auth\n\s+if: steps\.exists\.outputs\.found == 'false'/,
    );
    assert.match(
      publish,
      /run: cargo publish --locked\n\s+if: steps\.exists\.outputs\.found == 'false'\n\s+env:\n\s+CARGO_REGISTRY_TOKEN: \$\{\{ steps\.auth\.outputs\.token \}\}/,
    );
    for (const line of text.split("\n").filter((l) => /^\s*(?:-\s*)?uses:/.test(l)))
      assert.match(line, /@[a-f0-9]{40} # v\S+$/);
  });
  test("Given the wheels workflow, when read, then the py-v publish job is trusted-publishing only and the gate checks it", () => {
    const text = readFileSync(".github/workflows/wheels.yml", "utf8");
    assert.match(text, /tags: \["py-v\*"\]/);
    assert.doesNotMatch(text, /"v\*"/);
    assert.match(text, /^  publish:\n[\s\S]*^    needs: wheels$/m);
    assert.match(text, /url: https:\/\/pypi\.org\/p\/pyrmathpauli/);
    assert.equal(text.match(/id-token: write/g).length, 1);
    assert.doesNotMatch(text, /secrets\./);
    const source = readFileSync(gate, "utf8");
    assert.ok(source.includes("wheels.yml: py-v* trigger, publish job"));
  });
  test("Given the wheels workflow, when read, then Linux builds the C library in the manylinux container", () => {
    const text = readFileSync(".github/workflows/wheels.yml", "utf8");
    assert.doesNotMatch(text, /manylinux:\s*["']?off/);
    assert.match(text, /^          manylinux: auto$/m);
    assert.match(
      text,
      /^          before-script-linux: \|\n\s+cargo build --release --locked --manifest-path \.\.\/Cargo\.toml -p ricemath-pauli-capi[\s\S]*?mkdir -p pyrmathpauli\/_lib\n\s+cp \S.* pyrmathpauli\/_lib\/$/m,
    );
    assert.match(
      text,
      /- name: C library into pyrmathpauli\/_lib\/\n        if: runner\.os != 'Linux'\n/,
    );
  });
  test("Given manylinux off for an ubuntu runner, when the gate check runs, then it fails and names the runner", () => {
    const script = readFileSync(gate, "utf8")
      .split("<<'PY_WHEELS_PUBLISH'\n")[1]
      .split("\nPY_WHEELS_PUBLISH\n")[0];
    const real = readFileSync(".github/workflows/wheels.yml", "utf8");
    const folder = mkdtempSync(join(tmpdir(), "gate-wheels-"));
    try {
      mkdirSync(join(folder, ".github/workflows"), { recursive: true });
      const check = (text) => {
        writeFileSync(join(folder, ".github/workflows/wheels.yml"), text);
        return spawnSync("python3", ["-I", "-"], {
          cwd: folder,
          input: script,
          encoding: "utf8",
          timeout: 10000,
        });
      };
      const good = check(real);
      assert.equal(good.status, 0, good.stderr);
      const literal = check(real.replace("manylinux: auto", 'manylinux: "off"'));
      assert.equal(literal.status, 1);
      assert.match(literal.stderr, /runner ubuntu-24\.04, ubuntu-24\.04-arm:/);
      const entry = check(
        real.replace(
          "os: ubuntu-24.04-arm,",
          'os: ubuntu-24.04-arm, manylinux: "off",',
        ),
      );
      assert.equal(entry.status, 1);
      assert.match(entry.stderr, /runner ubuntu-24\.04-arm:/);
    } finally {
      rmSync(folder, { recursive: true, force: true });
    }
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
