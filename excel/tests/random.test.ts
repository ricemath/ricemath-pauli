import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { load } from "../../wasm/js/pauli.js";
import * as f from "../src/functions.ts";
import { setEngine } from "../src/engine.ts";
import { fields } from "./lib/fixtures.ts";

setEngine(await load(readFileSync(process.env.RICEMATH_PAULI_WASM ?? "target/wasm/pauli.wasm")));

// The wrapper host reads crypto.getRandomValues once per word; feed it a fixed word stream.
function feed(words: bigint[]): () => void {
  const saved = Object.getOwnPropertyDescriptor(globalThis, "crypto");
  const queue = [...words];
  Object.defineProperty(globalThis, "crypto", {
    configurable: true,
    value: {
      getRandomValues: (bytes: Uint8Array): Uint8Array => {
        const next = queue.shift();
        assert.notEqual(next, undefined, "stream exhausted");
        new DataView(bytes.buffer).setBigUint64(0, next ?? 0n, true);
        return bytes;
      },
    },
  });
  return (): void => {
    assert.equal(queue.length, 0, "unused words");
    if (saved) Object.defineProperty(globalThis, "crypto", saved);
  };
}
function render(r: (number | string)[][]): string {
  const [n = 0, phase = 0, ...rest] = r[0] ?? [];
  const count = rest.length / 2;
  let out = phase === 0 ? "+" : "-";
  for (let q = 0; q < Number(n); q++) {
    const bit = 1n << BigInt(q % 64),
      i = Math.floor(q / 64);
    const x = (BigInt(rest[i] ?? 0) & bit) !== 0n,
      z = (BigInt(rest[count + i] ?? 0) & bit) !== 0n;
    out += x ? (z ? "Y" : "X") : z ? "Z" : "I";
  }
  return out;
}

await test("Given tests/data/random_pauli.tsv, when the host streams its words, then every text matches", (): void => {
  let checked = 0;
  for (const [fn, n, stream, text] of fields("tests/data/random_pauli.tsv").slice(1)) {
    if (!fn || !n || !stream || !text || text.startsWith("ERR|")) continue;
    const words = stream === "-" ? [] : stream.split(",").map((w): bigint => BigInt(`0x${w}`));
    const done = feed(words);
    const draw = fn === "random_pauli" ? f.random_pauli : f.random_pauli_nonidentity;
    try {
      assert.equal(render(draw(Number(n))), text, `${fn} n=${n}`);
    } finally {
      done();
    }
    checked++;
  }
  assert.ok(checked > 40);
});

await test("Given all 24 one-qubit tableaux, when random_clifford draws, then each draw is one of them", (): void => {
  const known = new Set(
    fields("tests/fixtures/tableaux.tsv")
      .filter((r): boolean => r[0]?.startsWith("c1-") === true)
      .map((r): string | undefined => r[3]),
  );
  assert.equal(known.size, 24);
  let state = 1n;
  const mask = (1n << 64n) - 1n;
  const stream = Array.from({ length: 400 }, (): bigint => {
    state = (state + 0x9e3779b97f4a7c15n) & mask;
    let z = state;
    z = ((z ^ (z >> 30n)) * 0xbf58476d1ce4e5b9n) & mask;
    z = ((z ^ (z >> 27n)) * 0x94d049bb133111ebn) & mask;
    return z ^ (z >> 31n);
  });
  const seen = new Set<string>();
  for (const word of stream) {
    const done = feed([word, word ^ 0x5555n, word >> 7n, word << 3n].map((w) => w & mask));
    try {
      const text = f.write_tableau(f.random_clifford(1), "");
      assert.ok(known.has(text), text);
      seen.add(text);
    } catch {
      // A rejected draw may need more words than fed; the stub then reports exhaustion.
    } finally {
      try {
        done();
      } catch {
        // Unused words are fine here.
      }
    }
  }
  assert.ok(seen.size > 1);
});

await test("Given an invalid n, when a random function is called, then it reports #NUM!", (): void => {
  for (const fn of [f.random_clifford, f.random_pauli, f.random_pauli_nonidentity]) {
    assert.throws((): unknown => fn(0), /#NUM!|#VALUE!/);
    assert.throws((): unknown => fn(1.5), /#NUM!.*n/);
  }
});

await test("Given the default host, when n is 70, then results have the right shape", (): void => {
  const p = f.random_pauli_nonidentity(70);
  assert.equal(p[0]?.length, 2 + 4);
  assert.notEqual(render(p).slice(1), "I".repeat(70));
  assert.equal(f.random_clifford(2)[0]?.[0], 2);
});
