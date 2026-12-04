import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { mkdtempSync, mkdirSync, writeFileSync, chmodSync, symlinkSync, readdirSync, readFileSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { test } from 'node:test';

const tools = 'c++ cargo cc clang-tidy cppcheck g++ gcc go gofumpt goimports golangci-lint mh_lint mh_metric mh_style mkoctfile node octave perl perlcritic perltidy prove python3 ruff rustup staticcheck tsc wine x86_64-w64-mingw32-gcc'.split(' ');
const targets = ['thumbv7em-none-eabihf', 'wasm32-unknown-unknown', 'x86_64-pc-windows-gnu'];
const gate = resolve('tools/gate.sh');

function checkWorkflowPins(folder) {
  for (const file of readdirSync(folder).filter((name) => name.endsWith('.yml'))) {
    for (const line of readFileSync(join(folder, file), 'utf8').split('\n')) {
      if (/^\s*(?:-\s*)?uses:/.test(line) &&
          !/^\s*(?:-\s*)?uses: [\w.-]+\/[\w.-]+(?:\/[\w./-]+)?@[a-fA-F0-9]{40} # \S.*$/.test(line)) {
        throw new Error(`${file}: workflow action must be pinned by full commit hash: ${line.trim()}`);
      }
    }
  }
}

if (process.argv[2] === '--check-workflows') {
  checkWorkflowPins(process.argv[3]);
} else {
  function runGate(options = {}) {
    const home = mkdtempSync(join(tmpdir(), 'gate-prerequisites-'));
    const bin = join(home, 'bin');
    mkdirSync(bin);
    const stub = (name, body) => {
      const path = join(bin, name);
      writeFileSync(path, `#!/bin/bash\n${body}\n`);
      chmodSync(path, 0o755);
    };
    for (const tool of tools) {
      if (tool !== options.missingTool) stub(tool, 'exit 0');
    }
    symlinkSync('/usr/bin/dirname', join(bin, 'dirname'));
    if (options.missingTool !== 'cargo') {
      stub('cargo', options.component
        ? `if [[ "$1" == "${options.component}" ]]; then exit 1; fi\nexit 0`
        : 'echo "unexpected cargo invocation" >&2\nexit 73');
    }
    if (options.missingTool !== 'rustup') {
      stub('rustup', options.rustupFails ? 'exit 9' :
        `printf '%s\\n' ${targets.filter((target) => target !== options.missingTarget).join(' ')}`);
    }
    if (options.module) stub('perl', `[[ "$1" != "-M${options.module}" ]]`);
    try {
      return spawnSync('/bin/bash', [gate], {
        env: { HOME: home, PATH: bin, RICEMATH_JS_TOOLS: join(home, 'js-tools') },
        encoding: 'utf8', timeout: 2000,
      });
    } finally {
      rmSync(home, { recursive: true, force: true });
    }
  }

  function expectFailure(options, message) {
    const result = runGate(options);
    assert.equal(result.status, 1, result.stderr);
    assert.ok(result.stderr.includes(`gate: ERROR: ${message}`), result.stderr);
    assert.doesNotMatch(result.stdout + result.stderr, /SKIPPED|GATE GREEN|unexpected cargo invocation/);
  }

  for (const tool of tools) test(`Given missing ${tool}, when the gate runs, then it fails before cargo`, () => {
    expectFailure({ missingTool: tool }, `required tool ${tool} is not installed`);
  });
  for (const target of targets) test(`Given missing ${target}, when the gate runs, then it fails`, () => {
    expectFailure({ missingTarget: target }, `required Rust target ${target} is not installed (rustup target add ${target})`);
  });
  test('Given failing rustup, when targets are listed, then the gate reports the failure', () => {
    expectFailure({ rustupFails: true }, 'cannot list installed Rust targets');
  });
  for (const module of ['FFI::Platypus', 'Test2::V0']) test(`Given missing ${module}, then the gate fails`, () => {
    expectFailure({ module }, `required Perl module ${module} is missing`);
  });
  for (const component of ['fmt', 'clippy']) test(`Given missing ${component}, then the gate fails`, () => {
    expectFailure({ component }, `required Rust component ${component === 'fmt' ? 'rustfmt' : 'clippy'} is not installed`);
  });
  test('Given workflow actions, when checked, then only full hashes with tags pass', () => {
    const folder = mkdtempSync(join(tmpdir(), 'gate-workflows-'));
    try {
      checkWorkflowPins(folder);
      const file = join(folder, 'test.yml');
      writeFileSync(file, '- uses: actions/checkout@v4\n');
      assert.throws(() => checkWorkflowPins(folder), /must be pinned/);
      writeFileSync(file, '- uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2\n');
      checkWorkflowPins(folder);
    } finally {
      rmSync(folder, { recursive: true, force: true });
    }
  });
}
