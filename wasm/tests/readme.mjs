// Given wasm/js/README.md, when the first "Example (Node)" code block runs on the built package, then its
// output equals the expected output in the comments; the sections are in the order of the row, every link
// starts with https:// and no line names ricemath-pauli-rust (the failure names the line).
// Run: node --test wasm/tests/readme.mjs (needs wasm/js/pauli.wasm, target/wasm/pauli.wasm or the cargo
// release build of ricemath-pauli-wasm for wasm32-unknown-unknown).
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { copyFileSync, existsSync, mkdtempSync, readFileSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';

const root = fileURLToPath(new URL('../..', import.meta.url));
const js = join(root, 'wasm', 'js');
const lines = readFileSync(join(js, 'README.md'), 'utf8').split('\n');

const SECTIONS = ['# @ricemath/pauli', '## Install', '## Example (Node)', '## Example (browser)',
  '## Functions', '## Errors', '## Numbers and accuracy', '## Documentation', '## Licence'];

// Returns the lines of the first code block after the heading.
function firstBlock(heading) {
  const start = lines.indexOf(heading);
  assert.ok(start >= 0, `${heading} missing`);
  const open = lines.findIndex((l, i) => i > start && l.startsWith('```'));
  assert.ok(open >= 0, `no code block after ${heading}`);
  const close = lines.findIndex((l, i) => i > open && l.startsWith('```'));
  assert.ok(close > open, 'code block not closed');
  return lines.slice(open + 1, close);
}

function wasmFile() {
  for (const p of [join(js, 'pauli.wasm'), join(root, 'target', 'wasm', 'pauli.wasm'),
    join(root, 'target', 'wasm32-unknown-unknown', 'release', 'ricemath_pauli_wasm.wasm')]) {
    if (existsSync(p)) return p;
  }
  throw new Error('no built pauli.wasm: run wasm/build-npm.sh first');
}

test('the Node example prints the output of its comments', { timeout: 60000 }, () => {
  const expected = [];
  const code = [];
  for (const line of firstBlock('## Example (Node)')) {
    // A comment line right after a console.log line is expected output; other comments are notes.
    const m = line.match(/^\/\/ (.*)$/);
    if (m && code.length > 0 && /^console\.log\(/.test(code[code.length - 1])) expected.push(m[1]);
    else code.push(line);
  }
  const logs = code.filter(l => /^console\.log\(/.test(l)).length;
  assert.ok(logs >= 2, 'the example needs at least two console.log calls');
  assert.equal(expected.length, logs, 'one expected comment for each console.log');
  // Same layout as the installed package: pauli.js and pauli.wasm side by side.
  const dir = mkdtempSync(join(tmpdir(), 'ricemath-pauli-readme-'));
  copyFileSync(join(js, 'pauli.js'), join(dir, 'pauli.js'));
  copyFileSync(wasmFile(), join(dir, 'pauli.wasm'));
  writeFileSync(join(dir, 'example.mjs'), code.join('\n').replace("'@ricemath/pauli'", "'./pauli.js'"));
  const out = execFileSync(process.execPath, [join(dir, 'example.mjs')], { cwd: dir, encoding: 'utf8' });
  assert.deepEqual(out.trimEnd().split('\n'), expected);
});

test('the sections are in the order of the row', () => {
  assert.deepEqual(lines.filter(l => /^#{1,2} /.test(l)), SECTIONS);
});

test('every link starts with https:// and no line names ricemath-pauli-rust', () => {
  lines.forEach((line, i) => {
    assert.ok(!line.includes('ricemath-pauli-rust'), `line ${i + 1} names ricemath-pauli-rust: ${line}`);
    for (const m of line.matchAll(/\]\(([^)]*)\)/g)) {
      assert.ok(m[1].startsWith('https://'), `line ${i + 1}: link ${m[1]} does not start with https://`);
    }
  });
});
