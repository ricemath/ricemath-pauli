// Focused command-line regression tests; each subprocess has a short timeout.
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { test } from 'node:test';

const run = (args) => spawnSync('python3', ['-I', 'tools/random_check.py', ...args], {
  encoding: 'utf8', timeout: 15000,
});

test('random checker self-test covers seed, replay, forms, retries and failure reports', () => {
  const result = run(['--self-test']);
  assert.equal(result.status, 0, result.stdout + result.stderr);
  for (const name of ['fresh seeds', 'seed replay', 'wrong result', 'retry limit', 'header coverage', 'number forms']) {
    assert.ok(result.stdout.includes(`self-test: ${name}: PASS`), result.stdout);
  }
});

test('missing C library is a failure with seed and repeat command', () => {
  const result = run(['--library', '/nonexistent/random-check-library.so']);
  assert.equal(result.status, 1);
  assert.match(result.stdout, /^random check: seed \d+\n/);
  assert.match(result.stdout, /repeat with RICEMATH_RANDOM_SEED=\d+/);
});

test('zero count cannot produce an empty successful table', () => {
  const result = run(['--count', '0']);
  assert.notEqual(result.status, 0);
});
