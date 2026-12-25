import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { fileURLToPath } from "node:url";

const documentPath = new URL("../../docs/excel.md", import.meta.url);
const examplePath = new URL("../examples/example.ts", import.meta.url);
const functionExamplesPath = new URL("../examples/function_examples.ts", import.meta.url);
const marker = "<!-- expected output of excel/examples/example.ts -->";
// Child processes and tests share one limit: a busy machine can need minutes, not seconds.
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

function block(document: string, language: string, after = ""): string {
  const start = document.indexOf(after);
  assert.notEqual(start, -1, `Missing marker: ${after}`);
  const match = new RegExp("```" + language + "\\n([\\s\\S]*?)```").exec(document.slice(start));
  assert.ok(match?.[1], `Missing ${language} block`);
  return match[1];
}

function equalLines(actual: string, expected: string): void {
  const a = actual.split("\n");
  const b = expected.split("\n");
  for (let i = 0; i < Math.max(a.length, b.length); i++)
    assert.equal(a[i], b[i], `Example output line ${String(i + 1)}`);
}

await test(
  "Given the guide, when the Node example runs, then its output and source match",
  { timeout: TIME_LIMIT_MS },
  (): void => {
    const document = readFileSync(documentPath, "utf8");
    const modulePath = process.env.RICEMATH_PAULI_WASM;
    assert.ok(modulePath, "RICEMATH_PAULI_WASM must name the built module");
    const result = spawnSync(
      process.execPath,
      ["--experimental-strip-types", fileURLToPath(examplePath), modulePath],
      {
        encoding: "utf8",
        timeout: TIME_LIMIT_MS,
      },
    );
    assert.equal(result.status, 0, stoppedMessage(result));
    equalLines(result.stdout, block(document, "text", marker));
    assert.equal(block(document, "ts"), readFileSync(examplePath, "utf8"));
  },
);

await test(
  "Given one changed output line, when compared, then the failure names that line",
  { timeout: TIME_LIMIT_MS },
  (): void => {
    const document = readFileSync(documentPath, "utf8");
    const expected = block(document, "text", marker);
    const changed = expected.split("\n");
    changed[2] = "changed output";
    const alteredDocument = document.replace(expected, changed.join("\n"));
    assert.throws((): void => {
      equalLines(expected, block(alteredDocument, "text", marker));
    }, /Example output line 3/);
  },
);

await test(
  "Given the guide, when checked, then every id and required section is documented",
  { timeout: TIME_LIMIT_MS },
  (): void => {
    const document = readFileSync(documentPath, "utf8");
    const metadata = JSON.parse(
      readFileSync(new URL("../generated/functions.json", import.meta.url), "utf8"),
    ) as {
      functions: { id: string }[];
    };
    for (const entry of metadata.functions)
      assert.ok(document.includes(`=PAULI.${entry.id}(`), `Missing Excel id ${entry.id}`);
    for (const heading of [
      "Install",
      "Quick start",
      "Functions",
      "Errors",
      "Number types",
      "Accuracy",
      "Release notes",
      "Help",
      "Technical notes",
    ])
      assert.ok(document.includes(`## ${heading}\n`), `Missing section ${heading}`);
    for (const heading of ["How it works", "Build and sideload", "Lint and tests"])
      assert.ok(document.includes(`### ${heading}\n`), `Missing section ${heading}`);
    for (const entry of metadata.functions) {
      const start = document.indexOf(`### \`${entry.id}\`\n`);
      assert.notEqual(start, -1, `Missing section of ${entry.id}`);
      const next = document.indexOf("\n### ", start + 5);
      const section = document.slice(start, next === -1 ? undefined : next);
      for (const label of [
        "In plain words",
        "Call",
        "Inputs",
        "Result",
        "Errors",
        "Example",
        "Method",
      ])
        assert.ok(section.includes(`**${label}:**`), `${entry.id}: missing ${label}`);
    }
    assert.match(document, /Owner steps/);
    assert.doesNotMatch(document, /TODO/);
  },
);

await test(
  "Given each function section, when the examples replay, then every result equals the page",
  { timeout: TIME_LIMIT_MS },
  (): void => {
    const document = readFileSync(documentPath, "utf8");
    const modulePath = process.env.RICEMATH_PAULI_WASM;
    assert.ok(modulePath, "RICEMATH_PAULI_WASM must name the built module");
    const result = spawnSync(
      process.execPath,
      ["--experimental-strip-types", fileURLToPath(functionExamplesPath), modulePath],
      { encoding: "utf8", timeout: TIME_LIMIT_MS },
    );
    assert.equal(result.status, 0, stoppedMessage(result));
    const replay = new Map<string, string>();
    for (const line of result.stdout.split("\n").filter((l): boolean => l.length > 0)) {
      const cut = line.lastIndexOf(" | ");
      replay.set(line.slice(0, cut), line.slice(cut + 3));
    }
    const shown = [...document.matchAll(/- \*\*Example:\*\*\n\n {2}```text\n {2}=(.*)\n {2}```/g)];
    assert.equal(shown.length, replay.size, "one example for each replayed function");
    for (const match of shown) {
      const line = match[1] ?? "";
      const cut = line.lastIndexOf(" | ");
      assert.equal(replay.get(line.slice(0, cut)), line.slice(cut + 3), line.slice(0, cut));
    }
  },
);
