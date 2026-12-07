import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { load, PauliError, errorKind, errorKindName } from '../js/pauli.js';
const module = await WebAssembly.compile(readFileSync(process.argv[2] ?? 'target/wasm/pauli.wasm'));
assert.deepEqual(WebAssembly.Module.imports(module), [
  { module: 'env', name: 'rm_pauli_host_call', kind: 'function' },
]);
// The wrapper's crypto source supplies the native ABI's fixed stream for probes.
const originalCrypto = Object.getOwnPropertyDescriptor(globalThis, 'crypto');
let draw = 0;
Object.defineProperty(globalThis, 'crypto', { configurable: true, value: {
  getRandomValues(bytes) {
    const view = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);
    view.setFloat64(0, ++draw, true);
    let z = view.getBigUint64(0, true);
    z = BigInt.asUintN(64, (z ^ (z >> 30n)) * 0xbf58476d1ce4e5b9n);
    z = BigInt.asUintN(64, (z ^ (z >> 27n)) * 0x94d049bb133111ebn);
    view.setBigUint64(0, z ^ (z >> 31n), true);
    return bytes;
  },
} });
const m = await load(module);
const decode = s => {
  const words = s ? s.split(',') : [];
  assert.ok(words.every(w => /^[0-9a-f]{16}$/.test(w)));
  const buffer = new ArrayBuffer(words.length * 8);
  const view = new DataView(buffer);
  words.forEach((w, i) => view.setBigUint64(i * 8, BigInt(`0x${w}`), true));
  return new Float64Array(buffer);
};
const bits = values => {
  const view = new DataView(values.buffer, values.byteOffset, values.byteLength);
  return Array.from({ length: values.length }, (_, i) => view.getBigUint64(i * 8, true).toString(16).padStart(16, '0')).join(',');
};
const seen = new Set();
const cases = new Set();
const tables = {};
let rows = 0, fixtures = 0, native = 0, oversized = 0, differences = 0, end;
for (const line of readFileSync(process.argv[3] ?? 'target/wasm/fixture_results.tsv', 'utf8').trimEnd().split('\n')) {
  assert.equal(end, undefined, 'data after END');
  if (line.startsWith('END ')) { end = Number(line.slice(4)); continue; }
  const [tag, type, number, id, args, expected, status, field, extra] = line.split('\t');
  assert.equal(tag, 'R'); assert.equal(extra, undefined); assert.ok(field);
  assert.ok(['fixture', 'native-random', 'oversized-index', 'probe'].includes(type));
  const f = Number(number); assert.ok(m.functionNames[f]);
  assert.ok(!cases.has(`${type}:${id}:${f}`), 'duplicate row'); cases.add(`${type}:${id}:${f}`);
  rows++;
  if (type !== 'probe') { fixtures++; const table = id.split(':')[0]; tables[table] = (tables[table] ?? 0) + 1; }
  if (type === 'native-random') { assert.ok(f === 40 || f === 41); native++; continue; }
  if (type === 'oversized-index') { oversized++; assert.equal(status, '100'); }
  seen.add(f); draw = 0;
  let actual = '', code = 0, input = '-';
  try { actual = bits(m.f64.call(m.functionNames[f], decode(args))); }
  catch (error) { if (!(error instanceof PauliError)) throw error; code = error.status; input = error.input || '-'; }
  if (actual !== expected || code !== Number(status) || input !== field) {
    if (++differences <= 20) console.error(`${id} function ${f}: status ${code}/${status}, field ${input}/${field}, equal bits ${actual === expected}`);
  }
}
assert.equal(rows, end, 'END count'); assert.equal(fixtures, 41551, 'fixture count');
assert.deepEqual(tables, { gates: 21476, ops: 3629, paulis: 3464, sizes: 43, tableaux: 12256, text: 109,
  circuit_ops: 60, conjugate_inverse: 45, pauli_to_z: 69, propagate: 62, random_pauli: 50,
  reversed_text: 43, sparse_text: 65, sqrt_gates: 60, sqrt_pp: 66, two_more: 54 });
assert.equal(native, 50, 'native-only random stream rows'); assert.equal(oversized, 17, 'native-only oversized-index rows');
// Reserved ABI numbers: identity, letter, set_letter, tableau_identity, tableau_row.
for (const f of [4, 5, 6, 21, 23]) {
  assert.throws(() => m.f64.call(m.functionNames[f], []), e => e instanceof PauliError && e.status === 100);
}
for (let f = 0; f < m.functionNames.length; f++) assert.ok(seen.has(f), `no replay line for function ${f}`);
assert.equal(differences, 0, 'fixture differences');
assert.equal(m.f64.words(70), m.f64.call('words', [70])[0]);
const p = m.f64.parsePauli('-XYZ', 1);
assert.equal(m.f64.writePauli(p), new TextDecoder().decode(Uint8Array.from(m.f64.call('write_pauli', [p.n, p.phase, ...p.x, ...p.z]))));
assert.deepEqual([p.n, p.phase, ...p.x, ...p.z], (() => {
  const raw = m.f64.call('parse_pauli', [4, 45, 88, 89, 90, 1]);
  const view = new DataView(raw.buffer);
  return [raw[0], raw[1], view.getBigUint64(16, true), view.getBigUint64(24, true)];
})());
if (originalCrypto) Object.defineProperty(globalThis, 'crypto', originalCrypto);
else delete globalThis.crypto;
console.log(`wasm replay: ${fixtures - native} fixture rows with equal bits (${native} native-only random rows; ${oversized} BadCall index rows; ${rows - fixtures} probes)`);

// Given positioned C errors, when helpers decode them, then only the low byte selects the kind.
const kindNames = ['ok', 'invalid_input', 'size_mismatch', 'not_symplectic', 'parse',
  'buffer_too_small', 'null_pointer', 'panic', 'unknown_error'];
for (const upper of [0, 256, 65536, 0x7fffff00, -256]) {
  for (let kind = 0; kind < kindNames.length; kind++) {
    assert.equal(errorKind(upper + kind), kind);
    assert.equal(errorKindName(upper + kind), kindNames[kind]);
    const bytes = new Uint8Array(m.exports.memory.buffer);
    const ptr = m.exports.rm_pauli_wasm_status_name(upper + kind);
    const end = bytes.indexOf(0, ptr);
    assert.equal(errorKindName(upper + kind), new TextDecoder().decode(bytes.subarray(ptr, end)));
  }
  assert.equal(errorKindName(upper + 99), 'unknown');
}
assert.equal(errorKind(-1), 255);
assert.equal(errorKindName(-1), 'unknown');
assert.equal(errorKindName(100), 'unknown');
