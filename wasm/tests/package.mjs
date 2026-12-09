// Given wasm/build-npm.sh output in wasm/js/, when npm packs and the tarball is installed in a temporary
// folder, then @ricemath/pauli imports from there, load() with no argument loads the packaged .wasm file,
// load(bytes) still works, and one recorded fixture result has equal bits.
// Run: wasm/build-npm.sh, then node --test wasm/tests/package.mjs (the fixture results come from
// RICEMATH_PAULI_RESULTS, default target/wasm/fixture_results.tsv, written by the gate).
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { existsSync, mkdirSync, mkdtempSync, readFileSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';

const root = fileURLToPath(new URL('../..', import.meta.url));
const js = join(root, 'wasm', 'js');
const pkg = JSON.parse(readFileSync(join(js, 'package.json'), 'utf8'));
const results = process.env.RICEMATH_PAULI_RESULTS ?? join(root, 'target', 'wasm', 'fixture_results.tsv');

test('package.json is publishable and matches the root Cargo.toml version', () => {
  assert.equal(pkg.private, undefined);
  assert.equal(pkg.name, '@ricemath/pauli');
  const cargo = readFileSync(join(root, 'Cargo.toml'), 'utf8').match(/^version = "([^"]+)"/m);
  assert.ok(cargo);
  assert.equal(pkg.version, cargo[1]);
  assert.deepEqual([...pkg.files].sort(),
    ['LICENSE-APACHE', 'LICENSE-MIT', 'NOTICE', 'README.md', 'pauli.d.ts', 'pauli.js', 'pauli.wasm']);
  assert.deepEqual(pkg.publishConfig, { access: 'public' });
  assert.equal(pkg.repository.directory, 'wasm/js');
  assert.equal(pkg.engines.node, '>=22');
});

// Given the root Cargo.toml repository, when package.json is read, then the npm page fields name that repository.
test('package.json names the repository of the root Cargo.toml', () => {
  const cargoText = readFileSync(join(root, 'Cargo.toml'), 'utf8');
  const repo = cargoText.match(/^repository = "([^"]+)"/m);
  assert.ok(repo, 'Cargo.toml: field repository missing');
  const repository = repo[1];
  const version = cargoText.match(/^version = "([^"]+)"/m);
  assert.ok(version, 'Cargo.toml: field version missing');
  assert.equal(pkg.repository?.url, `git+${repository}.git`, 'field repository.url must be "git+" + Cargo.toml repository + ".git"');
  assert.equal(pkg.repository?.directory, 'wasm/js', 'field repository.directory must be "wasm/js"');
  assert.ok(typeof pkg.homepage === 'string' && pkg.homepage.startsWith(repository), 'field homepage must start with the Cargo.toml repository');
  assert.ok(typeof pkg.bugs?.url === 'string' && pkg.bugs.url.startsWith(repository), 'field bugs.url must start with the Cargo.toml repository');
  assert.ok(Array.isArray(pkg.keywords) && pkg.keywords.length > 0, 'field keywords must be a non-empty list');
  assert.equal(pkg.version, version[1], 'field version must equal the Cargo.toml version');
});

test('npm pack tarball contains no ricemath-pauli-rust text', { timeout: 60000 }, () => {
  const tmp = mkdtempSync(join(tmpdir(), 'ricemath-pauli-rename-'));
  const packed = JSON.parse(execFileSync('npm', ['pack', '--json', '--pack-destination', tmp],
    { cwd: js, encoding: 'utf8' }));
  const dir = join(tmp, 'x');
  mkdirSync(dir, { recursive: true });
  execFileSync('tar', ['-xzf', join(tmp, packed[0].filename), '-C', dir]);
  for (const f of packed[0].files.map(entry => entry.path)) {
    const text = readFileSync(join(dir, 'package', f), 'utf8').includes('ricemath-pauli-rust');
    assert.equal(text, false, `packed file ${f} contains ricemath-pauli-rust (field: repository, homepage or bugs.url)`);
  }
});

test('npm pack tarball installs and load() works with and without bytes', { timeout: 60000 }, () => {
  for (const f of ['pauli.wasm', 'LICENSE-MIT', 'LICENSE-APACHE', 'NOTICE']) {
    assert.ok(existsSync(join(js, f)), `wasm/js/${f} missing: run wasm/build-npm.sh first`);
  }
  assert.ok(existsSync(results), `${results} missing: run the gate's fixture_results step first`);
  const tmp = mkdtempSync(join(tmpdir(), 'ricemath-pauli-npm-'));
  const packed = JSON.parse(execFileSync('npm', ['pack', '--json', '--pack-destination', tmp],
    { cwd: js, encoding: 'utf8' }));
  const listed = packed[0].files.map(f => f.path).sort();
  // npm always adds package.json; every other file must come from the "files" list.
  assert.deepEqual(listed, [...pkg.files, 'package.json'].sort());
  assert.ok(listed.includes('pauli.wasm'));
  const tarball = join(tmp, packed[0].filename);

  // Install by extraction: no registry, no network, no package-lock.json.
  const dir = join(tmp, 'app', 'node_modules', '@ricemath', 'pauli');
  mkdirSync(dir, { recursive: true });
  execFileSync('tar', ['-xzf', tarball, '-C', dir, '--strip-components=1']);

  // One recorded result: the first fixture row of a function that draws no random numbers.
  const row = readFileSync(results, 'utf8').split('\n').map(line => line.split('\t'))
    .find(([tag, type, number]) => tag === 'R' && type === 'fixture' && ![29, 40, 41].includes(Number(number)));
  assert.ok(row, 'no fixture row');
  const [, , number, id, args, expected, status] = row;

  const probe = join(tmp, 'app', 'probe.mjs');
  writeFileSync(probe, `
import { readFile } from 'node:fs/promises';
import { load, PauliError } from '@ricemath/pauli';
const [number, args] = process.argv.slice(2);
const decode = s => {
  const words = s ? s.split(',') : [];
  const view = new DataView(new ArrayBuffer(words.length * 8));
  words.forEach((w, i) => view.setBigUint64(i * 8, BigInt('0x' + w), true));
  return new Float64Array(view.buffer);
};
const bits = values => {
  const view = new DataView(values.buffer, values.byteOffset, values.byteLength);
  return Array.from({ length: values.length }, (_, i) => view.getBigUint64(i * 8, true).toString(16).padStart(16, '0')).join(',');
};
const run = m => {
  try { return { bits: bits(m.f64.call(m.functionNames[Number(number)], decode(args))), status: 0 }; }
  catch (e) { if (!(e instanceof PauliError)) throw e; return { bits: '', status: e.status }; }
};
const packaged = await load();
const bytes = await readFile(new URL(import.meta.resolve('@ricemath/pauli').replace(/pauli\\.js$/, 'pauli.wasm')));
const given = await load(bytes);
console.log(JSON.stringify({ version: packaged.version, url: import.meta.resolve('@ricemath/pauli'),
  noArgument: run(packaged), withBytes: run(given), names: packaged.functionNames.length === given.functionNames.length }));
`);
  const out = JSON.parse(execFileSync(process.execPath, [probe, number, args],
    { cwd: join(tmp, 'app'), encoding: 'utf8' }));
  assert.ok(out.url.startsWith(`file://${dir}`.replace(/\\/g, '/')), `imported from ${out.url}`);
  assert.equal(out.version, pkg.version);
  assert.ok(out.names);
  for (const result of [out.noArgument, out.withBytes]) {
    assert.equal(result.status, Number(status), `fixture ${id} status`);
    assert.equal(result.bits, expected, `fixture ${id} bits`);
  }
});
