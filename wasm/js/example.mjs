// Example of docs/wasm.md: load the module, call members of several groups, show one error.
import { readFileSync } from 'node:fs';
import { load, PauliError } from './pauli.js';

const m = await load(readFileSync(process.argv[2]));
const f = m.f64;
console.log('version', m.version);
console.log('words(70) =', f.words(70));
console.log('tableauBitsLen(3) =', f.tableauBitsLen(3));
const p = f.parsePauli('-XYZ', 1);
console.log('writePauli =', f.writePauli(p), 'weight =', f.weight(p));
const q = f.parsePauli('ZZI', 1);
console.log('commutes(-XYZ, ZZI) =', f.commutes(p, q));
console.log('product =', f.writePauli(f.product(p, q)));
console.log('support(-XYZ) =', [...f.support(p)].join(','));
console.log('synthesisBound(3) =', f.synthesisBound(3));
try {
  f.tableauBitsLen(0);
} catch (e) {
  if (!(e instanceof PauliError)) throw e;
  console.log('error:', e.status, e.code, e.input, e.reason);
}
