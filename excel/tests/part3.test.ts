import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { load, type Gate, type Pauli, type Tableau } from "../../wasm/js/pauli.js";
import * as f from "../src/functions.ts";
import { setEngine } from "../src/engine.ts";
const m = await load(readFileSync(process.env.RICEMATH_PAULI_WASM ?? "target/wasm/pauli.wasm"));
setEngine(m);
const cell = (w: bigint): number | string =>
  w > BigInt(Number.MAX_SAFE_INTEGER) ? String(w) : Number(w);
const pRow = (p: Pauli): (number | string)[][] => [
  [p.n, p.phase, ...p.x.map(cell), ...p.z.map(cell)],
];
const tRow = (t: Tableau): (number | string)[][] => [
  [t.n, ...t.bits.map(cell), ...t.signs.map(cell)],
];
const gRow = (gates: readonly Gate[]): number[][] => gates.map((g): number[] => [g.kind, g.a, g.b]);
const synthesis = (s: { count: number; gates: readonly Gate[] }): number[][] => [
  [s.count, ...gRow(s.gates).flat()],
];
await test("Given two inputs per function, when part 3 calls f64, then every bit agrees", (): void => {
  for (const text of ["-XY", `+${"Z".repeat(64)}X`]) {
    const n = text.length - 1,
      w = Math.ceil(n / 64),
      buffer = [Array<number>(w).fill(0)];
    const p = m.f64.parsePauliReversed(text, w),
      pr = pRow(p);
    assert.deepEqual(f.parse_pauli_reversed(text, buffer, buffer), pr);
    assert.equal(f.write_pauli_reversed(pr, "prefix:"), "prefix:" + m.f64.writePauliReversed(p));
    const t = m.f64.parseTableau(
      "+" +
        Array.from({ length: 2 * n }, (_, r): string =>
          Array.from({ length: n }, (_, q): string =>
            q === r % n ? (r < n ? "X" : "Z") : "I",
          ).join(""),
        ).join(",+"),
      4 * n * w,
      Math.ceil(n / 32),
    );
    const tr = tRow(t),
      a = n - 1,
      b = 0;
    for (const [excel, wrapper] of [
      [f.apply_cx, m.f64.applyCx],
      [f.apply_cz, m.f64.applyCz],
      [f.apply_swap, m.f64.applySwap],
      [f.apply_cy, m.f64.applyCy],
      [f.apply_iswap, m.f64.applyIswap],
      [f.apply_iswap_dag, m.f64.applyIswapDag],
      [f.apply_sqrt_xx, m.f64.applySqrtXx],
      [f.apply_sqrt_xx_dag, m.f64.applySqrtXxDag],
      [f.apply_sqrt_yy, m.f64.applySqrtYy],
      [f.apply_sqrt_yy_dag, m.f64.applySqrtYyDag],
      [f.apply_sqrt_zz, m.f64.applySqrtZz],
      [f.apply_sqrt_zz_dag, m.f64.applySqrtZzDag],
    ] as const)
      assert.deepEqual(excel(tr, a, b), tRow(wrapper(t, a, b)));
    const gates = [
        { kind: 0, a, b: 0 },
        { kind: 6, a, b },
      ],
      gr = gRow(gates);
    assert.deepEqual(f.apply_gate(tr, [gr[0]!]), tRow(m.f64.applyGate(t, gates[0]!)));
    assert.deepEqual(f.apply_circuit(tr, gr), tRow(m.f64.applyCircuit(t, gates)));
    assert.deepEqual(f.invert_circuit(n, gr, gr), gRow(m.f64.invertCircuit(n, gates)));
    assert.deepEqual(f.cancel_inverse_pairs(n, gr), synthesis(m.f64.cancelInversePairs(n, gates)));
    assert.deepEqual(f.propagate_pauli(gr, pr), pRow(m.f64.propagatePauli(gates, p)));
    assert.deepEqual(f.propagate_pauli_back(gr, pr), pRow(m.f64.propagatePauliBack(gates, p)));
    assert.equal(f.synthesis_bound(n), m.f64.synthesisBound(n));
    assert.equal(f.pauli_to_z_bound(n), m.f64.pauliToZBound(n));
    const slots = Array.from({ length: m.f64.synthesisBound(n) }, (): number[] => [0, 0, 0]);
    const changed = m.f64.applyCircuit(t, gates);
    assert.deepEqual(f.synthesize(tRow(changed), tr, slots), synthesis(m.f64.synthesize(changed)));
    const target = m.f64.pauliToZCircuit(p);
    assert.deepEqual(f.pauli_to_z_circuit(pr, slots), [
      [target.count, target.target, ...gRow(target.gates).flat()],
    ]);
  }
});
await test("Given invalid inputs in each module, when called, then Excel errors retain details", (): void => {
  assert.throws((): unknown => f.parse_pauli_reversed("?", [[0]], [[0]]), /#VALUE!/);
  const t = f.parse_tableau("+XI,+IX,+ZI,+IZ", [Array<number>(8).fill(0)], [[0]]);
  assert.throws((): unknown => f.apply_cx(t, 0, 0), /#NUM!/);
  assert.throws((): unknown => f.apply_gate(t, [[9, 0, 0]]), /#NUM!/);
  assert.throws((): unknown => f.synthesis_bound(0), /#NUM!/);
  assert.throws((): unknown => f.invert_circuit(2, [[0, 0, 0]], []), /#VALUE!.*out/);
  assert.throws((): unknown => f.synthesize(t, t, []), /#VALUE!.*gates/);
  assert.throws((): unknown => f.pauli_to_z_circuit([[2, 0, 0, 0]], []), /#NUM!/);
});
