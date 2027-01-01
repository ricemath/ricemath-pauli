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

test('real C runs draw fresh inputs and replay a supplied seed byte for byte', () => {
  // Tables are run artifacts, never stored reference fixtures.
  const script = `
import os, subprocess, tempfile
from pathlib import Path
with tempfile.TemporaryDirectory(dir='target', prefix='random-check-replay-') as directory:
    paths = [Path(directory) / f'{n}.tsv' for n in range(4)]
    outputs = []
    for n, path in enumerate(paths):
        env = dict(os.environ)
        env.pop('RICEMATH_RANDOM_SEED', None)
        if n >= 2:
            env['RICEMATH_RANDOM_SEED'] = '987654321'
        result = subprocess.run(['python3', '-I', 'tools/random_check.py', '--count', '5', '--table', str(path)], env=env, capture_output=True, text=True, check=True)
        outputs.append(result.stdout)
    assert outputs[0].splitlines()[0] != outputs[1].splitlines()[0]
    assert paths[0].read_bytes().splitlines()[1:] != paths[1].read_bytes().splitlines()[1:]
    assert outputs[2] == outputs[3]
    assert paths[2].read_bytes() == paths[3].read_bytes()
    assert outputs[2].startswith('random check: seed 987654321\\n')
    assert outputs[2].endswith('random check: 40 cases, 8 functions, 0 failures\\n')
print('real C seed and table replay: PASS')
`;
  const result = spawnSync('python3', ['-I', '-c', script], { encoding: 'utf8', timeout: 15000 });
  assert.equal(result.status, 0, result.stdout + result.stderr);
});
