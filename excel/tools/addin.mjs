import { cpSync, existsSync, mkdirSync, readFileSync, readdirSync, writeFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { spawnSync } from "node:child_process";

const excel = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const repo = resolve(excel, "..");
const read = (path) => readFileSync(resolve(excel, path), "utf8");
const fail = (message) => {
  throw new Error(message);
};
function shape(type) {
  if (type === "Range") return { type: "any", dimensionality: "matrix" };
  const matrix = type.endsWith("[][]");
  const scalar = matrix ? type.slice(0, -4) : type;
  if (!["number", "string", "boolean"].includes(scalar)) fail(`Unsupported type: ${type}`);
  return { type: scalar, dimensionality: matrix ? "matrix" : "scalar" };
}
function metadata() {
  const functions = [];
  for (const file of readdirSync(resolve(excel, "src"))
    .filter((f) => f.endsWith(".ts"))
    .sort()) {
    const text = read(`src/${file}`);
    for (const match of text.matchAll(
      /\/\*\*([\s\S]*?)\*\/\s*export function (\w+)\(([^)]*)\):\s*([^\s{]+)\s*\{/g,
    )) {
      const doc = match[1].replace(/^\s*\* ?/gm, "").trim();
      const id = /@customfunction\s+(\w+)/.exec(doc)?.[1];
      if (!id || doc.includes("Reserved ABI member")) continue;
      const description = doc.split("@")[0].trim().replace(/\s+/g, " ");
      if (!description) fail(`${id}: missing description`);
      const parameters = match[3].trim()
        ? match[3].split(",").map((parameter) => {
            const [name, type] = parameter.trim().split(/:\s*/);
            const description = new RegExp(`@param ${name}([^\\n]*)`).exec(doc)?.[1].trim();
            if (!description) fail(`${id}: @param ${name} missing text`);
            return { name, description, ...shape(type) };
          })
        : [];
      if (functions.some((f) => f.id === id)) fail(`${id}: duplicate id`);
      functions.push({ id, name: id, description, parameters, result: shape(match[4]) });
    }
  }
  return { functions };
}
function functionsJson(check) {
  const data = metadata();
  const wanted = JSON.stringify(data, null, 2) + "\n";
  if (check) {
    const actual = read("generated/functions.json");
    if (actual !== wanted) {
      const a = actual.split("\n"),
        b = wanted.split("\n");
      let index = 0;
      while (a[index] === b[index] && index < Math.max(a.length, b.length)) index++;
      const id = wanted
        .slice(0, b.slice(0, index + 1).join("\n").length)
        .match(/"id": "[^"]+"/g)
        ?.at(-1);
      fail(
        `functions.json line ${index + 1} (${id ?? "metadata"}): expected ${b[index] ?? "EOF"}; found ${a[index] ?? "EOF"}`,
      );
    }
  } else {
    mkdirSync(resolve(excel, "generated"), { recursive: true });
    writeFileSync(resolve(excel, "generated/functions.json"), wanted);
  }
}
// Small, dependency-free XML recognizer: declarations, comments, quoted attributes and nested elements.
function xmlElements(xml) {
  const stack = [],
    elements = [];
  const token =
    /<!--[\s\S]*?-->|<\?xml[^?]*\?>|<\/[\w:.-]+\s*>|<[\w:.-]+(?:\s+[\w:.-]+\s*=\s*(?:"[^"<]*"|'[^'<]*'))*\s*\/?>|[^<]+/gy;
  let end = 0,
    roots = 0;
  for (const m of xml.matchAll(token)) {
    const part = m[0];
    end = m.index + part.length;
    if (part.startsWith("<!--") || part.startsWith("<?")) continue;
    if (/&(?!(?:amp|lt|gt|quot|apos|#\d+|#x[\da-fA-F]+);)/.test(part))
      fail("Malformed XML: entity");
    if (part.startsWith("</")) {
      if (stack.pop() !== part.slice(2, -1).trim()) fail("Malformed XML: mismatched element");
    } else if (part.startsWith("<")) {
      const name = /^<([\w:.-]+)/.exec(part)[1];
      const attrs = [...part.matchAll(/\s([\w:.-]+)\s*=/g)].map((a) => a[1]);
      if (new Set(attrs).size !== attrs.length) fail("Malformed XML: duplicate attribute");
      if (!stack.length) roots++;
      elements.push(part);
      if (!part.endsWith("/>")) stack.push(name);
    } else if (!stack.length && part.trim()) fail("Malformed XML: text outside root");
  }
  if (end !== xml.length || stack.length || roots !== 1) fail("Malformed XML");
  return elements;
}
const assets = {
  "excel/src/functions.html": "src/functions.html",
  "excel/generated/functions.json": "generated/functions.json",
  "excel/src/register.js": "src/register.ts",
};
function checkManifest(out) {
  const xml = read("manifest.xml"),
    elements = xmlElements(xml);
  if (!/<Id>[0-9a-f]{8}(?:-[0-9a-f]{4}){3}-[0-9a-f]{12}<\/Id>/i.test(xml))
    fail("Invalid manifest Id");
  if (!/<bt:String\b[^>]*id="Functions.Namespace"[^>]*DefaultValue="PAULI"\s*\/>/.test(xml))
    fail("Invalid namespace: expected PAULI");
  if (!/<Namespace resid="Functions.Namespace"\s*\/>/.test(xml))
    fail("Missing namespace reference");
  if (!xml.includes(`<Version>${JSON.parse(read("package.json")).version}.0</Version>`))
    fail("Invalid manifest Version");
  const resources = new Set([...xml.matchAll(/\bid="([^"]+)"/g)].map((m) => m[1]));
  for (const m of xml.matchAll(/\bresid="([^"]+)"/g))
    if (!resources.has(m[1])) fail(`Missing manifest resource: ${m[1]}`);
  const urls = elements.flatMap((e) =>
    [...e.matchAll(/(?:DefaultValue|SourceLocation)="(https:[^"]+)"/g)].map((m) => m[1]),
  );
  for (const url of urls) {
    const parsed = new URL(url),
      path = parsed.pathname.slice(1);
    if (parsed.origin !== "https://localhost:3000" || !assets[path])
      fail(`Unknown manifest resource: ${url}`);
    if (!existsSync(out ? resolve(out, path) : resolve(excel, assets[path])))
      fail(`Missing manifest resource: ${path}`);
  }
  if (!urls.length) fail("Missing manifest resources");
}
function build(out) {
  if (!out) fail("Usage: build <out>");
  checkManifest();
  functionsJson(true);
  out = resolve(out);
  const result = spawnSync(
    "tsc",
    ["-p", resolve(excel, "tsconfig.json"), "--rootDir", repo, "--outDir", out],
    { stdio: "inherit" },
  );
  if (result.error) throw result.error;
  if (result.status !== 0) fail("TypeScript compilation failed");
  const copy = (from, to) => {
    const target = resolve(out, to);
    mkdirSync(dirname(target), { recursive: true });
    cpSync(resolve(repo, from), target);
  };
  for (const path of [
    "wasm/js/pauli.js",
    "wasm/js/package.json",
    "excel/src/functions.html",
    "excel/generated/functions.json",
    "excel/manifest.xml",
  ])
    copy(path, path);
  const wasm = "target/wasm/pauli.wasm";
  if (existsSync(resolve(repo, wasm))) copy(wasm, "excel/src/pauli.wasm");
  else console.log("SKIPPED: pauli.wasm is not built; add-in module copy");
  checkManifest(out);
}
try {
  const [command, argument] = process.argv.slice(2);
  if (command === "functions-json" && (!argument || argument === "--check"))
    functionsJson(argument === "--check");
  else if (command === "check-manifest" && !argument) checkManifest();
  else if (command === "build") build(argument);
  else fail("Usage: addin.mjs functions-json [--check] | check-manifest | build <out>");
} catch (error) {
  console.error(error.message);
  process.exitCode = 1;
}
