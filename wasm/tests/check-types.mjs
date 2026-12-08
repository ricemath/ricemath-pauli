import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import * as wrapper from '../js/pauli.js';
const source = readFileSync(new URL('../js/pauli.js', import.meta.url), 'utf8');
const declarations = readFileSync(new URL('../js/pauli.d.ts', import.meta.url), 'utf8');
assert.doesNotMatch(source, /export\s*(?:\{|default\b)/);
const names = (text, pattern) => [...text.matchAll(pattern)].map(m => m[1]).sort();
const values = names(source, /^export (?:async )?(?:const|class|function) (\w+)/gm);
assert.deepEqual(values, Object.keys(wrapper).sort());
assert.deepEqual(values, names(declarations, /^export declare (?:const|class|function) (\w+)/gm));
const m = await wrapper.load(readFileSync(process.argv[2] ?? 'target/wasm/pauli.wasm'));
const functions = declarations.match(/export interface Functions \{([^}]+)\}/s);
assert.ok(functions);
assert.deepEqual(names(functions[1], /^  (\w+)\(/gm), Object.keys(m.f64).sort());
const pkg = JSON.parse(readFileSync(new URL('../js/package.json', import.meta.url)));
assert.equal(pkg.private, undefined);
for (const key of ['dependencies', 'devDependencies', 'peerDependencies', 'optionalDependencies']) {
  assert.equal(Object.keys(pkg[key] ?? {}).length, 0);
}
console.log(`types check: ${values.length} value exports; ${Object.keys(m.f64).length} Functions members`);

// Given the C helpers, when JS and declarations are compared, then both named equivalents exist.
const header = readFileSync(new URL('../../capi/include/ricemath_pauli.h', import.meta.url), 'utf8');
for (const member of ['errorKind', 'errorKindName']) {
  const suffix = member.replace(/[A-Z]/g, letter => `_${letter.toLowerCase()}`);
  assert.ok(header.includes(`rm_pauli_${suffix}(int32_t code)`));
  assert.equal(typeof wrapper[member], 'function');
  assert.ok(declarations.includes(`function ${member}(code: number): ${member === 'errorKind' ? 'number' : 'string'}`));
}
