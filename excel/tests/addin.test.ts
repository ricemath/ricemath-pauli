import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { cpSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { test } from "node:test";
function sandbox(): string {
  const root = mkdtempSync(join(tmpdir(), "pauli-addin-"));
  cpSync("excel", join(root, "excel"), { recursive: true });
  return root;
}
// Child processes need a busy machine's time: a build can take minutes, not seconds.
const TIME_LIMIT_MS = 120000;

function stoppedMessage(result: {
  status: number | null;
  signal: string | null;
  stderr: unknown;
}): string {
  if (result.status === null && result.signal)
    return `stopped by signal ${result.signal}: the time limit of ${String(TIME_LIMIT_MS)} ms was reached`;
  return String(result.stderr);
}

function run(root: string, ...args: string[]): ReturnType<typeof spawnSync> {
  return spawnSync(process.execPath, [resolve(root, "excel/tools/addin.mjs"), ...args], {
    cwd: root,
    encoding: "utf8",
    timeout: TIME_LIMIT_MS,
  });
}
await test("Given JSDoc, when metadata is checked, then every callable id is present", (): void => {
  assert.equal(run(".", "functions-json", "--check").status, 0);
  const metadata = JSON.parse(readFileSync("excel/generated/functions.json", "utf8")) as {
    functions: { id: string }[];
  };
  const source = readFileSync("excel/src/functions.ts", "utf8");
  const ids = [...source.matchAll(/\/\*\*([\s\S]*?)\*\//g)]
    .filter((m): boolean => !m[1]?.includes("Reserved ABI member"))
    .flatMap((m): string[] =>
      [...(m[1] ?? "").matchAll(/@customfunction (\w+)/g)].map((v): string => v[1] ?? ""),
    );
  assert.deepEqual(metadata.functions.map((f): string => f.id).sort(), ids.sort());
  const registration = readFileSync("excel/src/register.ts", "utf8");
  assert.deepEqual(
    [...registration.matchAll(/^  (\w+): f\.\w+,/gm)].map((m): string => m[1] ?? "").sort(),
    ids,
  );
});
await test("Given changed or missing JSDoc text, when checked, then WORDS is named", (): void => {
  const root = sandbox(),
    path = join(root, "excel/src/functions.ts");
  const original = readFileSync(path, "utf8");
  for (const replacement of ["@param n Changed description.", "@param n", "@param n "]) {
    writeFileSync(path, original.replace(/@param n[^\n]*/, replacement));
    const result = run(root, "functions-json", "--check");
    assert.notEqual(result.status, 0);
    assert.match(String(result.stderr), /WORDS/);
  }
  writeFileSync(path, original.replace("Count the 64-bit words holding n bits.", ""));
  assert.match(String(run(root, "functions-json").stderr), /WORDS/);
});
await test("Given a manifest, when its namespace or resource is wrong, then validation fails", (): void => {
  assert.equal(run(".", "check-manifest").status, 0);
  const root = sandbox(),
    path = join(root, "excel/manifest.xml");
  const original = readFileSync(path, "utf8");
  for (const [from, to] of [
    ['DefaultValue="PAULI"', 'DefaultValue="WRONG"'],
    ["functions.html", "missing.html"],
    ["</Hosts>", "</Host>"],
    ["Exact Pauli", "Exact & Pauli"],
    [' id="Functions.Script.Url"', ' id="Missing.Url"'],
  ]) {
    writeFileSync(path, original.replaceAll(from ?? "", to ?? ""));
    assert.notEqual(run(root, "check-manifest").status, 0, from);
  }
});
await test("Given Office readiness, when the module loads, then every id is associated", async (): Promise<void> => {
  const ids: string[] = [];
  let ready: (() => Promise<void>) | undefined;
  const original = globalThis.fetch;
  globalThis.fetch = (): Promise<Response> =>
    Promise.resolve(
      new Response(readFileSync(process.env.RICEMATH_PAULI_WASM ?? "target/wasm/pauli.wasm")),
    );
  Object.assign(globalThis, {
    Office: {
      onReady: (callback: () => Promise<void>): void => {
        ready = callback;
      },
    },
    CustomFunctions: {
      associate: (id: string): void => {
        ids.push(id);
      },
      Error,
      ErrorCode: {
        invalidNumber: "invalidNumber",
        notAvailable: "notAvailable",
        invalidValue: "invalidValue",
      },
    },
  });
  try {
    const { registrations } = await import("../src/register.ts");
    assert.ok(ready);
    assert.equal(ids.length, 0);
    await ready();
    assert.deepEqual(ids.sort(), Object.keys(registrations).sort());
    assert.throws((): unknown => registrations.WORDS(-1), /invalidNumber/);
  } finally {
    globalThis.fetch = original;
  }
});
await test("Given an output directory, when built, then browser imports and resources exist", (): void => {
  const out = mkdtempSync(join(tmpdir(), "pauli-dist-"));
  const result = run(".", "build", out);
  assert.equal(result.status, 0, stoppedMessage(result));
  for (const path of [
    "excel/src/register.js",
    "excel/src/engine.js",
    "excel/src/functions.js",
    "wasm/js/pauli.js",
    "excel/src/functions.html",
    "excel/generated/functions.json",
    "excel/manifest.xml",
  ])
    assert.ok(readFileSync(join(out, path)).length);
});
