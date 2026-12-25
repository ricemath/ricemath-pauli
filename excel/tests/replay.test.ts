import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { load } from "../../wasm/js/pauli.js";
import * as functions from "../src/functions.ts";
import { setEngine } from "../src/engine.ts";
import { bits, decode, fields, fixtureCount, type Cell } from "./lib/fixtures.ts";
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
  const gateList = (): number[][] =>
    Array.from({ length: number() }, (): number[] => [number(), number(), number()]);
  if (["identity", "tableau_identity"].includes(name)) return [1];
  if (["letter", "set_letter"].includes(name))
    return [[[1, 0, 0, 0]], 0, ...(name === "set_letter" ? [0] : [])];
  if (name === "tableau_row") return [[[1, 1, 0, 0, 1, 0]], 0];
  if (/(_bound|_len)$/.test(name) || name === "words") return [number()];
  if (["invert_circuit", "cancel_inverse_pairs"].includes(name)) {
    const n = number(),
      gates = gateList();
    return [n, gates, ...(name === "invert_circuit" ? [gates] : [])];
  }
  if (name.startsWith("propagate_")) return [gateList(), record(true)];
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
  const recordArguments = (): unknown[] => {
    const p = record(!/^(apply_|inverse|compose|conjugate|write_tableau|synthesize)/.test(name));
    if (name === "apply_gate") return [p, [[number(), number(), number()]]];
    if (name === "apply_circuit") return [p, gateList()];
    if (name.startsWith("apply_"))
      return [p, ...Array.from({ length: values.length - offset }, number)];
    if (name === "synthesize" || name === "pauli_to_z_circuit") {
      const n = Number(p[0]?.[0]);
      const count =
        name === "synthesize" ? functions.synthesis_bound(n) : functions.pauli_to_z_bound(n);
      const gates = Array.from({ length: count }, (): number[] => [0, 0, 0]);
      return name === "synthesize" ? [p, p, gates] : [p, gates];
    }
    if (name === "compose") return [p, record(false), p];
    if (name === "inverse") return [p, p];
    if (name.startsWith("write_")) return [p, ""];
    if (["weight", "support"].includes(name)) return [p];
    const q = record(true);
    if (name === "conjugate_inverse")
      return [p, q, q, [Array(2 * Math.ceil(Number(q.flat()[0]) / 64)).fill(0)]];
    return [p, q, ...(["product", "conjugate"].includes(name) ? [q] : [])];
  };
  return recordArguments();
}
function resultBits(name: string, result: Value): string {
  if (typeof result === "string") return bits([...new TextEncoder().encode(result)], Infinity);
  if (typeof result === "number" || typeof result === "boolean")
    return bits([Number(result)], Infinity);
  if (/^(synthesize|pauli_to_z_circuit|invert_circuit|cancel_inverse_pairs|support)$/.test(name))
    return bits(result.flat(), Infinity);
  const pauli = /^(product|conjugate|parse_pauli|propagate_pauli)/.test(name);
  return bits(result.flat(), pauli ? 2 : 1);
}
const stateFunctions = [
  "zero_state",
  "state_work_len",
  "canonical_rows_len",
  "state_apply_gate",
  "state_apply_circuit",
  "measure_z",
  "measure_pauli",
  "expectation",
  "reset_z",
  "stabilizer_canonical_form",
  "states_equal",
];
await test("Given native results, when bound Excel functions replay, then bits and mapped errors agree", async (): Promise<void> => {
  const path = process.env.RICEMATH_PAULI_RESULTS;
  assert.ok(path, "RICEMATH_PAULI_RESULTS must name the native results file");
  const module = await load(
    readFileSync(process.env.RICEMATH_PAULI_WASM ?? "target/wasm/pauli.wasm"),
  );
  setEngine(module);
  let total = 0,
    replayed = 0,
    callbacks = 0;
  let ended = false;
  const covered = new Set<string>();
  const tables = new Map<string, number>();
  const source = readFileSync("excel/src/functions.ts", "utf8");
  for (const member of Object.keys(module.f64).filter(
    (m): boolean => m !== "call" && !m.startsWith("random"),
  )) {
    const name = member.replace(/[A-Z]/g, (c): string => "_" + c.toLowerCase());
    assert.equal(
      typeof (functions as Record<string, Binding>)[name],
      "function",
      `missing custom function: ${name}`,
    );
    assert.equal(source.split(`@customfunction ${name.toUpperCase()}\n`).length - 1, 1, name);
  }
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
    if (name.startsWith("random_")) {
      callbacks++;
      continue;
    }
    assert.ok(fn, `missing custom function: ${name}`);
    const invoke = (): Value => fn(...(argumentsFor(name, decode(args ?? "-")) as never[]));
    if (status !== "0")
      assert.throws(invoke, new RegExp(Number(status) % 256 === 1 ? "#NUM!" : "#VALUE!"), id);
    else assert.equal(resultBits(name, invoke()), expected === "-" ? "" : expected, id);
    replayed++;
    covered.add(name);
  }
  assert.ok(ended, "missing END record");
  // The state functions have their own replay of tests/data/state_measure.tsv in the wasm tests.
  const stateNames = new Set(
    Object.keys(functions).filter((k): boolean => stateFunctions.includes(k)),
  );
  assert.deepEqual([...covered, ...stateNames].sort(), Object.keys(functions).sort());
  assert.equal(tables.size, 16);
  for (const [name, count] of tables) assert.equal(count, fixtureCount(name) - 1, name);
  assert.equal(replayed, total - callbacks);
  assert.equal(decode("-").length, 0);
  const t = functions.parse_tableau("+X,+Z", [Array<number>(4).fill(0)], [[0]]);
  const p = functions.parse_pauli("+X", [[0]], [[0]]);
  assert.throws((): unknown => functions.apply_h(t, 0.5), /#NUM!.*q/);
  assert.throws(
    (): unknown => functions.inverse(t, [[2, 1, 0, 2, 0, 0, 1, 0, 2, 0]]),
    /#VALUE!.*out/,
  );
  assert.throws((): unknown => functions.conjugate_inverse(t, p, p, [[0]]), /#VALUE!.*work/);
  console.log("Excel replay R lines:", replayed, "/", total, "callbacks:", callbacks);
});
