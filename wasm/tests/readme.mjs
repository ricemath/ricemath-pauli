// Given wasm/js/README.md, when each example block (a js block followed by a "Printed result" text block, or the
// Node quick start with its comment lines) runs on the built package, then its output equals the block on the page;
// the sections are in the order of the row, every link is absolute or a # link, and no line names ricemath-pauli-rust.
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

const SECTIONS = ['# @ricemath/pauli, for JavaScript and TypeScript', '## Install', '## Quick start',
  '## Words to know', '## Functions', '## Errors', '## Number types', '## Accuracy', '## Release notes', '## Help',
  '## Technical notes'];
const PARTS = ['**In plain words:**', '**Call:**', '**Inputs:**', '**Result:**', '**Errors:**', '**Example:**',
  '**Method:**'];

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

// Same layout as the installed package: pauli.js and pauli.wasm side by side.
function runCode(code) {
  const dir = mkdtempSync(join(tmpdir(), 'ricemath-pauli-readme-'));
  copyFileSync(join(js, 'pauli.js'), join(dir, 'pauli.js'));
  copyFileSync(wasmFile(), join(dir, 'pauli.wasm'));
  writeFileSync(join(dir, 'example.mjs'), code.replace("'@ricemath/pauli'", "'./pauli.js'"));
  return execFileSync(process.execPath, [join(dir, 'example.mjs')], { cwd: dir, encoding: 'utf8' }).trimEnd();
}

// Returns every fenced block as the object { lang, body, line, end } (line numbers start at 1).
function blocks() {
  const out = [];
  for (let i = 0; i < lines.length; i++) {
    if (!lines[i].startsWith('```')) continue;
    const close = lines.findIndex((l, j) => j > i && l.startsWith('```'));
    out.push({ lang: lines[i].slice(3), body: lines.slice(i + 1, close), line: i + 1, end: close + 1 });
    i = close;
  }
  return out;
}

test('the Node example prints the output of its comments', { timeout: 60000 }, () => {
  const expected = [];
  const code = [];
  for (const line of firstBlock('### Node')) {
    // A comment line right after a console.log line is expected output; other comments are notes.
    const m = line.match(/^\/\/ (.*)$/);
    if (m && code.length > 0 && /^console\.log\(/.test(code[code.length - 1])) expected.push(m[1]);
    else code.push(line);
  }
  const logs = code.filter(l => /^console\.log\(/.test(l)).length;
  assert.ok(logs >= 2, 'the example needs at least two console.log calls');
  assert.equal(expected.length, logs, 'one expected comment for each console.log');
  assert.deepEqual(runCode(code.join('\n')).split('\n'), expected);
});

test('each example with a printed result prints that result', { timeout: 120000 }, () => {
  const all = blocks();
  const read = "readFileSync(new URL('./pauli.wasm', import.meta.url))";
  const head = "import { readFileSync } from 'node:fs';\n";
  const prelude = `${head}import { load, PauliError } from '@ricemath/pauli';\nconst m = await load(${read});\nconst f = m.f64;\n`;
  let checked = 0;
  all.forEach((b, i) => {
    const next = all[i + 1];
    // The text block comes 4 lines after the js block: blank, "Printed result:", blank, fence.
    if (b.lang !== 'js' || !next || next.lang !== 'text' || next.line !== b.end + 4) return;
    let code = b.body.join('\n');
    if (/^import /m.test(code)) code = head + code.replace('await load()', `await load(${read})`);
    else code = prelude + code;
    assert.equal(runCode(code), next.body.join('\n'), `example at line ${b.line}`);
    checked++;
  });
  // 30 function sections and the error example.
  assert.ok(checked >= 31, `only ${checked} examples with a printed result`);
});

test('each library function has a section with the fixed parts', () => {
  const text = lines.join('\n').split(/^## Functions$/m)[1].split(/^## Errors$/m)[0];
  const parts = text.split(/^### /m).slice(1).filter(p => p.startsWith('`') && /\*\*Call:\*\*/.test(p));
  assert.ok(parts.length >= 30, `only ${parts.length} function sections`);
  for (const part of parts) {
    for (const tag of PARTS) assert.ok(part.includes(tag), `${part.split('\n')[0]}: no ${tag}`);
  }
});

test('the sections are in the order of the row', () => {
  assert.deepEqual(lines.filter(l => /^#{1,2} /.test(l)), SECTIONS);
});

test('every link is absolute or a # link, and no line names ricemath-pauli-rust', () => {
  lines.forEach((line, i) => {
    assert.ok(!line.includes('ricemath-pauli-rust'), `line ${i + 1} names ricemath-pauli-rust: ${line}`);
    for (const m of line.matchAll(/\]\(([^)]*)\)/g)) {
      assert.ok(m[1].startsWith('https://') || m[1].startsWith('#'), `line ${i + 1}: link ${m[1]} is not absolute`);
    }
  });
});
