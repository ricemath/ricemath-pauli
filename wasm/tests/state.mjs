// Replay of tests/data/state_measure.tsv through the WebAssembly functions of stabilizer states and measurement.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { load, PauliError } from '../js/pauli.js';
const m = await load(readFileSync(process.argv[2] ?? 'target/wasm/pauli.wasm'));
const f = m.f64;
const KINDS = { H: 0, S: 1, SDG: 2, X: 3, Y: 4, Z: 5, CX: 6, CZ: 7, SWAP: 8 };
const gates = text => text === '-' ? [] : text.split(';').map(g => {
  const [name, a, b] = g.split(' ');
  return { kind: KINDS[name], a: Number(a), b: Number(b ?? 0) };
});
const pauli = text => f.parsePauli(text, 1);
const rowText = (t, i) => canonText({ n: t.n, rows: t.bits, signs: t.signs }, i);
const canonText = (c, i) => {
  const w = 1, n = c.n;
  let out = (c.signs[Math.floor(i / 64)] >> BigInt(i % 64)) & 1n ? '-' : '+';
  for (let q = 0; q < n; q++) {
    const x = (c.rows[2 * w * i + Math.floor(q / 64)] >> BigInt(q % 64)) & 1n;
    const z = (c.rows[2 * w * i + w + Math.floor(q / 64)] >> BigInt(q % 64)) & 1n;
    out += 'IXZY'[Number(x + 2n * z)];
  }
  return out;
};
const check = (t, n, group, line) => {
  assert.ok(f.isSymplectic(n, t.bits), line);
  for (let i = 0; i < n; i++) assert.ok(group.includes(rowText(t, n + i).replace('+i', '?')), `${line}: stabilizer ${i}`);
  const c = f.stabilizerCanonicalForm(t);
  for (let i = 0; i < n; i++) assert.ok(group.includes(canonText(c, i)), `${line}: canonical ${i}`);
};
let count = 0;
for (const line of readFileSync(new URL('../../tests/data/state_measure.tsv', import.meta.url), 'utf8').split('\n')) {
  if (!line || line.startsWith('#')) continue;
  const c = line.split('\t');
  const n = Number(c[1]);
  let t = f.stateApplyCircuit(f.zeroState(n), gates(c[2]));
  const bit = Number(c[4]);
  const group = c[8].split(',');
  let r;
  switch (c[0]) {
    case 'z': r = f.measureZ(t, c[3].indexOf('Z') - 1, bit); break;
    case 'reset': r = f.resetZ(t, Number(c[3]), bit); break;
    case 'pauli': {
      const before = f.expectation(t, pauli(c[3]));
      r = f.measurePauli(t, pauli(c[3]), bit);
      assert.equal(before === 0, r.random, line);
      break;
    }
    case 'expect': assert.equal(f.expectation(t, pauli(c[3])), Number(c[5]), line); continue;
    default: check(t, n, group, line); count++; continue;
  }
  assert.equal(r.outcome, c[5] === '1', line);
  assert.equal(r.random, c[6] === '1', line);
  check(r.state, n, group, line);
  count++;
}
assert.equal(count, 1281);
// Given a Bell state, when it is compared, then equal states are equal and the zero state is not.
const bell = f.stateApplyCircuit(f.zeroState(2), gates('H 0;CX 0 1'));
assert.ok(f.statesEqual(bell, f.stateApplyCircuit(f.zeroState(2), gates('H 0;CX 0 1'))));
assert.ok(!f.statesEqual(bell, f.zeroState(2)));
assert.equal(f.stateWorkLen(2), 4);
assert.equal(f.canonicalRowsLen(2), 4);
assert.equal(f.stateApplyGate(f.zeroState(1), gates('H 0')[0]).bits.length, 4);
// Given invalid input, then the call throws and nothing crosses as a bad value.
assert.throws(() => f.measureZ(bell, 2, 0), e => e instanceof PauliError && e.code === 'invalid_input');
assert.throws(() => f.measureZ(bell, 0, 2), e => e instanceof PauliError && e.code === 'bad_call');
assert.throws(() => f.expectation(bell, f.parsePauli('+XXX', 1)), e => e instanceof PauliError && e.code === 'size_mismatch');
assert.throws(() => f.zeroState(0), e => e instanceof PauliError && e.code === 'invalid_input');
console.log(`wasm state replay: ${count} rows from tests/data/state_measure.tsv`);
