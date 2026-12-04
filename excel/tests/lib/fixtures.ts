import assert from "node:assert/strict";
import { readFileSync, existsSync } from "node:fs";
export type Cell = number | string;
export function fields(path: string): string[][] {
  const lines = readFileSync(path, "utf8").trimEnd().split("\n");
  return lines.filter((s): boolean => !s.startsWith("#")).map((s): string[] => s.split("\t"));
}
export function decode(s: string): Float64Array {
  const words = s && s !== "-" ? s.split(",") : [];
  const view = new DataView(new ArrayBuffer(words.length * 8));
  words.forEach((w, i): void => {
    assert.match(w, /^[0-9a-f]{16}$/);
    view.setBigUint64(i * 8, BigInt(`0x${w}`), true);
  });
  return new Float64Array(view.buffer);
}
export function bits(values: readonly Cell[], prefix: number): string {
  const view = new DataView(new ArrayBuffer(values.length * 8));
  values.forEach((v, i): void => {
    if (i < prefix) view.setFloat64(i * 8, Number(v), true);
    else view.setBigUint64(i * 8, BigInt(v), true);
  });
  const hex = (i: number): string =>
    view
      .getBigUint64(i * 8, true)
      .toString(16)
      .padStart(16, "0");
  return values.map((_, i): string => hex(i)).join(",");
}
export function fixtureCount(name: string): number {
  const path = `tests/fixtures/${name}.tsv`;
  return fields(existsSync(path) ? path : `tests/data/${name}.tsv`).length;
}
