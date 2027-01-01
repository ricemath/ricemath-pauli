// Exercise the gate part with missing prerequisites and a seed-only table.
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { chmodSync, mkdirSync, mkdtempSync, symlinkSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { test } from 'node:test';

const python = spawnSync('python3', ['-c', 'import sys; print(sys.executable)'], { encoding: 'utf8' }).stdout.trim();
const part = resolve('tools/gate.d/40-random-inputs.sh');
const gate = (env) => spawnSync('/bin/bash', ['-c', 'step() { :; }; . "$1"', 'test', part], {
  env: { ...process.env, ...env }, encoding: 'utf8', timeout: 15000,
});

mkdirSync('target', { recursive: true });

test('gate part fails when python3 is missing', () => {
  const empty = mkdtempSync(resolve('target/random-check-no-python-'));
  const result = gate({ PATH: empty });
  assert.notEqual(result.status, 0, result.stdout + result.stderr);
  assert.match(result.stderr, /required tool python3 is missing/);
});

test('gate part fails when the C library is missing', () => {
  const result = gate({ RICEMATH_PAULI_LIB: '/nonexistent/random-check-library.so' });
  assert.notEqual(result.status, 0, result.stdout + result.stderr);
  assert.match(result.stdout, /repeat with RICEMATH_RANDOM_SEED=/);
});

test('gate part rejects a table containing only its seed header', () => {
  const folder = mkdtempSync(resolve('target/random-check-empty-table-'));
  const stub = resolve(folder, 'python3');
  writeFileSync(stub, `#!/bin/sh
if [ "$3" = "--self-test" ]; then exit 0; fi
if [ "$3" = "--table" ]; then printf '# seed 1\\n' > "$4"; exit 0; fi
exec '${python}' "$@"
`);
  chmodSync(stub, 0o755);
  symlinkSync('/usr/bin/mktemp', resolve(folder, 'mktemp'));
  const result = gate({ PATH: folder });
  assert.notEqual(result.status, 0, result.stdout + result.stderr);
  assert.match(result.stderr, /table has no case/);
});

test('gate part records a nonempty real C table and completes successfully', () => {
  const result = gate({ RICEMATH_RANDOM_SEED: '42' });
  assert.equal(result.status, 0, result.stdout + result.stderr);
  assert.match(result.stdout, /random check: seed 42/);
  assert.match(result.stdout, /random check: 1600 cases, 8 functions, 0 failures/);
});
