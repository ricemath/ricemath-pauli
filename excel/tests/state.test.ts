import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { load, type Pauli, type Tableau } from "../../wasm/js/pauli.js";
import * as f from "../src/functions.ts";
import { setEngine } from "../src/engine.ts";
const m = await load(readFileSync(process.env.RICEMATH_PAULI_WASM ?? "target/wasm/pauli.wasm"));
setEngine(m);
const tRow = (t: Tableau): (number | string)[][] => [
  [t.n, ...t.bits.map(Number), ...t.signs.map(Number)],
];
const pRow = (p: Pauli): (number | string)[][] => [
  [p.n, p.phase, ...p.x.map(Number), ...p.z.map(Number)],
];
await test("Given a Bell state, when the Excel functions run, then every value equals the wrapper", (): void => {
  const zero = f.zero_state(2);
  assert.deepEqual(zero, tRow(m.f64.zeroState(2)));
  const bell = f.state_apply_circuit(zero, [
    [0, 0, 0],
    [6, 0, 1],
  ]);
  const wb = m.f64.stateApplyCircuit(m.f64.zeroState(2), [
    { kind: 0, a: 0, b: 0 },
    { kind: 6, a: 0, b: 1 },
  ]);
  assert.deepEqual(bell, tRow(wb));
  assert.deepEqual(
    f.state_apply_gate(zero, [[0, 1, 0]]),
    tRow(m.f64.stateApplyGate(m.f64.zeroState(2), { kind: 0, a: 1, b: 0 })),
  );
  assert.equal(f.state_work_len(70), m.f64.stateWorkLen(70));
  assert.equal(f.canonical_rows_len(2), m.f64.canonicalRowsLen(2));
  const zz = pRow(m.f64.parsePauli("+ZZ", 1));
  assert.equal(f.expectation(bell, zz), 1);
  const mz = m.f64.measureZ(wb, 0, 1);
  assert.deepEqual(f.measure_z(bell, 0, 1), [[1, 1, ...(tRow(mz.state)[0] ?? [])]]);
  const mp = m.f64.measurePauli(wb, m.f64.parsePauli("+ZZ", 1), 0);
  assert.deepEqual(f.measure_pauli(bell, zz, 0), [[0, 0, ...(tRow(mp.state)[0] ?? [])]]);
  const rz = m.f64.resetZ(wb, 0, 1);
  assert.deepEqual(f.reset_z(bell, 0, 1), [[1, 1, ...(tRow(rz.state)[0] ?? [])]]);
  const c = m.f64.stabilizerCanonicalForm(wb);
  assert.deepEqual(f.stabilizer_canonical_form(bell), [
    [c.n, ...c.rows.map(Number), ...c.signs.map(Number)],
  ]);
  assert.equal(f.states_equal(bell, bell), true);
  assert.equal(f.states_equal(bell, zero), false);
});
await test("Given invalid input, when a state function runs, then it throws and does not return", (): void => {
  const zero = f.zero_state(2);
  assert.throws((): unknown => f.measure_z(zero, 2, 0), /invalid_input/);
  assert.throws((): unknown => f.measure_z(zero, 0, 2), /#NUM!/);
  assert.throws((): unknown => f.zero_state(0), /#NUM!/);
  assert.throws(
    (): unknown =>
      f.state_apply_gate(zero, [
        [0, 0, 0],
        [0, 1, 0],
      ]),
    /#NUM!/,
  );
});
