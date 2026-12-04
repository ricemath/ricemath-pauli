import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load, PauliError, STATUS } from "../../wasm/js/pauli.js";
import { call, engine, setEngine, setErrorFactory } from "../src/engine.ts";

await test("engine requires initialization, then loads the real wasm module", async (): Promise<void> => {
  assert.throws((): unknown => engine(), /engine.*initialized/i);
  const path = process.env.RICEMATH_PAULI_WASM;
  assert.ok(path, "RICEMATH_PAULI_WASM must name the wasm module");
  const module = await load(await readFile(path));
  setEngine(module);
  assert.equal(engine(), module);
});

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
  setErrorFactory((code: string, message: string): Error => new Error(`${code}: ${message}`));
  assert.equal(
    call((): number => 7),
    7,
  );
});
