import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { load } from "../../wasm/js/pauli.js";
import * as functions from "../src/functions.ts";
import { setEngine } from "../src/engine.ts";
import { bits, decode, fields, fixtureCount } from "./lib/fixtures.ts";
import type { Cell } from "./lib/fixtures.ts";
type Value = number | boolean | string | Cell[][];
type Binding = (...args: never[]) => Value;
function argumentsFor(name: string, values: Float64Array): unknown[] {
  let offset = 0;
  const number = (): number => Number(values[offset++]);
  const view = new DataView(values.buffer, values.byteOffset, values.byteLength);
  const words = (count: number): Cell[] =>
    Array.from({ length: count }, (): string => String(view.getBigUint64(offset++ * 8, true)));
  const record = (pauli: boolean): Cell[][] => {
    const n = number();
    const phase = pauli ? [number()] : [];
    const w = Math.ceil(n / 64);
    return [[n, ...phase, ...words(pauli ? 2 * w : 4 * n * w + Math.ceil(n / 32))]];
  };
  if (["words", "tableau_bits_len", "tableau_signs_len"].includes(name)) return [number()];
  if (name === "is_symplectic") return [number(), [words(values.length - offset)]];
  if (name.startsWith("parse_")) {
    const length = number();
    const bytes = Uint8Array.from(values.slice(offset, (offset += length)));
    const text = new TextDecoder().decode(bytes);
    if (name === "parse_tableau")
      return [text, [Array(number()).fill(0)], [Array(number()).fill(0)]];
    const n = name === "parse_pauli_sparse" ? [number()] : [];
    const buffer = [Array(number()).fill(0)];
    return [text, ...n, buffer, buffer];
  }
  const p = record(!/^(apply_|inverse$|compose$|conjugate|write_tableau$)/.test(name));
  if (name.startsWith("apply_")) return [p, number()];
  if (name === "compose") return [p, record(false), p];
  if (name === "inverse") return [p, p];
  if (name.startsWith("write_")) return [p, ""];
  if (["weight", "support"].includes(name)) return [p];
  const q = record(true);
  if (name === "conjugate_inverse")
    return [p, q, q, [Array(2 * Math.ceil(Number(q.flat()[0]) / 64)).fill(0)]];
  return [p, q, ...(["product", "conjugate"].includes(name) ? [q] : [])];
}
function resultBits(name: string, result: Value): string {
  if (typeof result === "string") return bits([...new TextEncoder().encode(result)], Infinity);
  if (typeof result === "number" || typeof result === "boolean")
    return bits([Number(result)], Infinity);
  if (name === "support") return bits(result.flat(), Infinity);
  const pauli = /^(product|conjugate|conjugate_inverse|parse_pauli|parse_pauli_sparse)$/.test(name);
  return bits(result.flat(), pauli ? 2 : 1);
}
await test("Given absent fields or word patterns, when decoded, then none stays empty and bits stay exact", (): void => {
  assert.equal(decode("-").length, 0);
  assert.equal(decode("").length, 0);
  const patterns = "0000000000000000,8000000000000000,7ff8000000000001,ffffffffffffffff";
  const values = decode(patterns);
  const view = new DataView(values.buffer);
  const words = Array.from({ length: values.length }, (_, i): string =>
    String(view.getBigUint64(i * 8, true)),
  );
  assert.equal(bits(words, 0), patterns);
  assert.throws((): unknown => decode("xyz"), /AssertionError/);
});
await test("Given native results, when bound Excel functions replay, then bits and mapped errors agree", async (): Promise<void> => {
  const path = process.env.RICEMATH_PAULI_RESULTS;
  assert.ok(path, "RICEMATH_PAULI_RESULTS must name the native results file");
  const module = await load(
    readFileSync(process.env.RICEMATH_PAULI_WASM ?? "target/wasm/pauli.wasm"),
  );
  setEngine(module);
  assert.equal(Object.keys(functions).length, 29);
  let total = 0,
    replayed = 0;
  let ended = false;
  const covered = new Set<string>();
  const unbound = new Map<string, number>(),
    tables = new Map<string, number>();
  for (const [tag, type, index, id, args, expected, status] of fields(path)) {
    assert.equal(ended, false, "data after END");
    if (tag?.startsWith("END ")) {
      assert.equal(total, Number(tag.slice(4)));
      ended = true;
      continue;
    }
    assert.equal(tag, "R");
    total++;
    if (type !== "probe") {
      const table = String(id).split(":")[0] ?? "";
      tables.set(table, (tables.get(table) ?? 0) + 1);
    }
    const name = module.functionNames[Number(index)] ?? "";
    const fn = (functions as Record<string, Binding>)[name];
    if (!fn) {
      unbound.set(name, (unbound.get(name) ?? 0) + 1);
      continue;
    }
    const invoke = (): Value => fn(...(argumentsFor(name, decode(args ?? "-")) as never[]));
    if (status !== "0")
      assert.throws(invoke, new RegExp(Number(status) % 256 === 1 ? "#NUM!" : "#VALUE!"), id);
    else assert.equal(resultBits(name, invoke()), expected === "-" ? "" : expected, id);
    replayed++;
    covered.add(name);
  }
  assert.ok(ended, "missing END record");
  assert.deepEqual([...covered].sort(), Object.keys(functions).sort());
  assert.equal(total, 30345);
  assert.equal(tables.size, 16);
  for (const [name, count] of tables) assert.equal(count, fixtureCount(name) - 1, name);
  assert.equal(replayed, 25571);
  assert.equal(decode("-").length, 0);
  const t = functions.parse_tableau("+X,+Z", [Array<number>(4).fill(0)], [[0]]);
  const p = functions.parse_pauli("+X", [[0]], [[0]]);
  assert.throws((): unknown => functions.apply_h(t, 0.5), /#NUM!.*q/);
  assert.throws(
    (): unknown => functions.inverse(t, [[2, 1, 0, 2, 0, 0, 1, 0, 2, 0]]),
    /#VALUE!.*out/,
  );
  assert.throws((): unknown => functions.conjugate_inverse(t, p, p, [[0]]), /#VALUE!.*work/);
  console.log(
    `Excel replay: ${String(replayed)}/${String(total)} R lines; unbound: ${JSON.stringify(Object.fromEntries(unbound))}`,
  );
});
