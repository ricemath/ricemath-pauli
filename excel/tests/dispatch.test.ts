import { words, weight, support, product } from "../src/functions.ts";
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load, PauliError, STATUS } from "../../wasm/js/pauli.js";
import { call, engine, setEngine, setErrorFactory } from "../src/engine.ts";

await test(
  "engine requires initialization, then loads the real wasm module",
  async (): Promise<void> => {
    assert.throws((): unknown => engine(), /engine.*initialized/i);
    const path = process.env.RICEMATH_PAULI_WASM;
    assert.ok(path, "RICEMATH_PAULI_WASM must name the wasm module");
    const module = await load(await readFile(path));
    setEngine(module);
    assert.equal(engine(), module);
  },
);

await test("Pauli errors map to Excel codes and retain the input name", (): void => {
  for (const [status, kind, expected] of [
    [STATUS.INVALID_INPUT, "invalid_input", "#NUM!"],
    [STATUS.UNKNOWN_ERROR, "no_value", "#NUM!"],
    [STATUS.INVALID_INPUT | 256, "invalid_input", "#NUM!"],
    [STATUS.SIZE_MISMATCH, "size_mismatch", "#VALUE!"],
  ] as const) {
    assert.throws(
      (): unknown =>
        call((): never => {
          throw new PauliError(status, kind, "n", "bad input");
        }),
      (error: unknown): boolean =>
        error instanceof Error && error.message.includes(expected) && error.message.includes("n"),
    );
  }
  const original = new Error("unrelated");
  assert.throws(
    (): unknown =>
      call((): never => {
        throw original;
      }),
    (error: unknown): boolean => error === original,
  );
  const mapped = new Error("Excel error instance");
  setErrorFactory((code: string, message: string): Error => {
    assert.equal(code, "#NUM!");
    assert.match(message, /n/);
    return mapped;
  });
  assert.throws(
    (): unknown => words(-1),
    (error: unknown): boolean => error === mapped,
  );
  setErrorFactory((code: string, message: string): Error => new Error(`${code}: ${message}`));
  assert.equal(
    call((): number => 7),
    7,
  );
});

await test("four custom functions match f64 results exactly", (): void => {
  for (const n of [0, 1, 63, 64, 65, 16384]) assert.equal(words(n), engine().f64.words(n));
  for (const text of ["+I", "+X", "-iXYZ", `+${"Y".repeat(65)}`]) {
    const p = engine().f64.parsePauli(text, Math.ceil(text.replace(/^[+\-i]+/, "").length / 64));
    const row = [[p.n, p.phase, ...p.x.map(String), ...p.z.map(String)]];
    assert.equal(weight(row), engine().f64.weight(p));
    assert.deepEqual(
      support(row),
      engine()
        .f64.support(p)
        .map((q: number): number[] => [q]),
    );
    const result = engine().f64.product(p, p);
    assert.deepEqual(product(row, row, row), [
      [
        result.n,
        result.phase,
        ...result.x.map((w: bigint): number | string =>
          w > BigInt(Number.MAX_SAFE_INTEGER) ? String(w) : Number(w),
        ),
        ...result.z.map((w: bigint): number | string =>
          w > BigInt(Number.MAX_SAFE_INTEGER) ? String(w) : Number(w),
        ),
      ],
    ]);
  }
});

await test("invalid integers and record shapes name their inputs", (): void => {
  for (const n of [-1, 0.5, NaN, Infinity, 16777217]) {
    assert.throws((): unknown => words(n), /#NUM!.*n/);
  }
  assert.throws((): unknown => weight([[1, 0, Number.MAX_SAFE_INTEGER + 1, 0]]), /#NUM!.*p/);
  assert.throws((): unknown => weight([[1, 0, "18446744073709551616", 0]]), /#NUM!.*p/);
  assert.throws((): unknown => weight([[1, 0, 0]]), /#NUM!.*p/);
  assert.throws(
    (): unknown => product([[1, 0, 1, 0]], [[1, 0, 0, 1]], [[2, 0, 0, 0]]),
    /#VALUE!.*out/,
  );
  assert.deepEqual(support([[1, 0, 0, 0]]), []);
  assert.deepEqual(product([[1, 0, 1, 0]], [[1, 0, 0, 1]], [[1, 0, 0, 0]]), [[1, 3, 1, 1]]);
});

await test("Given wide words in a range, product preserves their exact digit text", (): void => {
  const p = engine().f64.parsePauli(`+${"Y".repeat(64)}`, 1);
  const identity = engine().f64.parsePauli(`+${"I".repeat(p.n)}`, 1);
  const a = [[p.n, p.phase], p.x.map(String), p.z.map(String)];
  const b = [[identity.n, identity.phase, ...identity.x.map(String), ...identity.z.map(String)]];
  const result = engine().f64.product(p, identity);
  assert.deepEqual(product(a, b, b), [
    [result.n, result.phase, ...result.x.map(String), ...result.z.map(String)],
  ]);
  assert.equal(weight(a), engine().f64.weight(p));
  assert.deepEqual(
    support(a),
    engine()
      .f64.support(p)
      .map((q: number): number[] => [q]),
  );
});
