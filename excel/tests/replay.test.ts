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
  const number = (): number => values[offset++]!;
  const words = (count: number): Cell[][] => {
    const view = new DataView(values.buffer, values.byteOffset, values.byteLength);
    return [
      Array.from({ length: count }, (): string => String(view.getBigUint64(offset++ * 8, true))),
    ];
  };
  const record = (pauli: boolean): Cell[][] => {
    const n = number(),
      phase = pauli ? [number()] : [];
    return [
      [
        n,
        ...phase,
        ...words(
          pauli ? 2 * Math.ceil(n / 64) : 4 * n * Math.ceil(n / 64) + Math.ceil((2 * n) / 64),
        )[0]!,
      ],
    ];
  };
  if (["words", "tableau_bits_len", "tableau_signs_len"].includes(name)) return [number()];
  if (name === "is_symplectic") return [number(), words(values.length - offset)];
  if (name.startsWith("parse_")) {
    const length = number();
    const text = new TextDecoder().decode(
      Uint8Array.from(values.slice(offset, (offset += length))),
    );
    if (name === "parse_tableau")
      return [text, [Array(number()).fill(0)], [Array(number()).fill(0)]];
    const n = name === "parse_pauli_sparse" ? [number()] : [];
    const buffer = [Array(number()).fill(0)];
    return [text, ...n, buffer, buffer];
  }
  const p = record(
    !["inverse", "compose", "conjugate", "conjugate_inverse", "write_tableau"].includes(name) &&
      !name.startsWith("apply_"),
  );
  if (name.startsWith("apply_")) return [p, number()];
  if (name === "compose") return [p, record(false), p];
  if (name === "inverse") return [p, p];
  if (name.startsWith("write_")) return [p, ""];
  if (["weight", "support"].includes(name)) return [p];
  const q = record(true);
  if (name === "conjugate_inverse")
    return [p, q, q, [Array(2 * Math.ceil(Number(q[0]![0]) / 64)).fill(0)]];
  return [p, q, ...(["product", "conjugate"].includes(name) ? [q] : [])];
}
function resultBits(name: string, result: Value): string {
  if (typeof result === "string") return bits([...new TextEncoder().encode(result)], Infinity);
  if (typeof result === "number" || typeof result === "boolean")
    return bits([Number(result)], Infinity);
  const prefix =
    name === "support"
      ? Infinity
      : ["product", "conjugate", "conjugate_inverse", "parse_pauli", "parse_pauli_sparse"].includes(
            name,
          )
        ? 2
        : 1;
  return bits(result.flat(), prefix);
}
await test("Given native results, when bound Excel functions replay, then bits and mapped errors agree", async (): Promise<void> => {
  const path = process.env.RICEMATH_PAULI_RESULTS;
  assert.ok(path, "RICEMATH_PAULI_RESULTS must name the native results file");
  const module = await load(
    readFileSync(process.env.RICEMATH_PAULI_WASM ?? "target/wasm/pauli.wasm"),
  );
  setEngine(module);
  for (const name of [
    "symplectic_inner_product",
    "commutes",
    "tableau_bits_len",
    "tableau_signs_len",
    "is_symplectic",
    "conjugate",
    "compose",
    "inverse",
    "conjugate_inverse",
    "parse_tableau",
    "write_tableau",
    "parse_pauli",
    "write_pauli",
    "parse_pauli_sparse",
    "write_pauli_sparse",
    ...["h", "s", "s_dag", "x", "y", "z", "sqrt_x", "sqrt_x_dag", "sqrt_y", "sqrt_y_dag"].map(
      (s): string => `apply_${s}`,
    ),
  ])
    assert.ok(name in functions, `missing custom function ${name}`);
  let total = 0,
    replayed = 0;
  const unbound = new Map<string, number>(),
    tables = new Map<string, number>();
  for (const [tag, type, index, id, args, expected, status] of fields(path)) {
    if (tag?.startsWith("END ")) {
      assert.equal(total, Number(tag.slice(4)));
      continue;
    }
    assert.equal(tag, "R");
    total++;
    if (type !== "probe") {
      const table = id!.split(":")[0]!;
      tables.set(table, (tables.get(table) ?? 0) + 1);
    }
    const name = module.functionNames[Number(index)]!;
    const fn = (functions as Record<string, Binding>)[name];
    if (!fn) {
      unbound.set(name, (unbound.get(name) ?? 0) + 1);
      continue;
    }
    const invoke = (): Value => fn(...(argumentsFor(name, decode(args!)) as never[]));
    if (status !== "0")
      assert.throws(invoke, new RegExp(Number(status) % 256 === 1 ? "#NUM!" : "#VALUE!"), id);
    else assert.equal(resultBits(name, invoke()), expected === "-" ? "" : expected, id);
    replayed++;
  }
  assert.equal(tables.size, 16);
  for (const [name, count] of tables) assert.equal(count, fixtureCount(name), name);
  assert.ok(replayed > 0);
  console.log(
    `Excel replay: ${replayed}/${total} R lines; unbound: ${JSON.stringify(Object.fromEntries(unbound))}`,
  );
});
