export declare function errorKind(code: number): number;
export declare function errorKindName(code: number): string;
export declare const STATUS: Readonly<{ OK: 0; INVALID_INPUT: 1; SIZE_MISMATCH: 2;
  NOT_SYMPLECTIC: 3; PARSE: 4; BUFFER_TOO_SMALL: 5; NULL_POINTER: 6;
  PANIC: 7; UNKNOWN_ERROR: 8; BAD_CALL: 100 }>;
export declare class PauliError extends Error {
  readonly status: number;
  readonly code: string;
  readonly input: string;
  readonly reason: string;
  constructor(status: number, code: string, input?: string, reason?: string);
}
export interface Pauli { readonly n: number; readonly phase: number; readonly x: readonly bigint[]; readonly z: readonly bigint[] }
export interface Tableau { readonly n: number; readonly bits: readonly bigint[]; readonly signs: readonly bigint[] }
export interface Gate { readonly kind: number; readonly a: number; readonly b: number }
export interface Synthesis { readonly count: number; readonly gates: readonly Gate[] }
export interface TargetCircuit extends Synthesis { readonly target: number }
/** A measurement: `outcome` true is the eigenvalue -1; `random` true is a coin outcome; `state` is the state after it. */
export interface Measurement { readonly outcome: boolean; readonly random: boolean; readonly state: Tableau; }
/** The unique stabilizer rows (2n words(n) words) and their signs. */
export interface CanonicalForm { readonly n: number; readonly rows: readonly bigint[]; readonly signs: readonly bigint[]; }
export interface Functions {
  call(name: string, args: readonly (number | bigint)[] | Float64Array): Float64Array;
  words(n: number): number;
  tableauBitsLen(n: number): number;
  tableauSignsLen(n: number): number;
  synthesisBound(n: number): number;
  identity(n: number): Pauli;
  letter(p: Pauli, q: number): number;
  setLetter(p: Pauli, q: number, letter: number): Pauli;
  weight(p: Pauli): number;
  support(p: Pauli): readonly number[];
  product(a: Pauli, b: Pauli): Pauli;
  symplecticInnerProduct(a: Pauli, b: Pauli): number;
  commutes(a: Pauli, b: Pauli): boolean;
  applyH(t: Tableau, q: number): Tableau;
  applyS(t: Tableau, q: number): Tableau;
  applySDag(t: Tableau, q: number): Tableau;
  applyX(t: Tableau, q: number): Tableau;
  applyY(t: Tableau, q: number): Tableau;
  applyZ(t: Tableau, q: number): Tableau;
  applyCx(t: Tableau, a: number, b: number): Tableau;
  applyCz(t: Tableau, a: number, b: number): Tableau;
  applySwap(t: Tableau, a: number, b: number): Tableau;
  tableauIdentity(n: number): Tableau;
  isSymplectic(n: number, bits: readonly bigint[]): boolean;
  tableauRow(t: Tableau, row: number): Pauli;
  applyGate(t: Tableau, gate: Gate): Tableau;
  applyCircuit(t: Tableau, gates: readonly Gate[]): Tableau;
  conjugate(t: Tableau, p: Pauli): Pauli;
  compose(first: Tableau, second: Tableau): Tableau;
  inverse(t: Tableau): Tableau;
  randomClifford(n: number, slot: number): Tableau;
  synthesize(t: Tableau): Synthesis;
  parsePauli(text: string, wordsLen: number): Pauli;
  writePauli(p: Pauli): string;
  parseTableau(text: string, bitsLen: number, signsLen: number): Tableau;
  writeTableau(t: Tableau): string;
  applySqrtX(t: Tableau, q: number): Tableau;
  applySqrtXDag(t: Tableau, q: number): Tableau;
  applySqrtY(t: Tableau, q: number): Tableau;
  applySqrtYDag(t: Tableau, q: number): Tableau;
  conjugateInverse(t: Tableau, p: Pauli): Pauli;
  randomPauli(n: number, slot: number): Pauli;
  randomPauliNonidentity(n: number, slot: number): Pauli;
  applyCy(t: Tableau, a: number, b: number): Tableau;
  applyIswap(t: Tableau, a: number, b: number): Tableau;
  applyIswapDag(t: Tableau, a: number, b: number): Tableau;
  applySqrtXx(t: Tableau, a: number, b: number): Tableau;
  invertCircuit(n: number, gates: readonly Gate[]): readonly Gate[];
  cancelInversePairs(n: number, gates: readonly Gate[]): Synthesis;
  propagatePauli(gates: readonly Gate[], p: Pauli): Pauli;
  propagatePauliBack(gates: readonly Gate[], p: Pauli): Pauli;
  pauliToZBound(n: number): number;
  pauliToZCircuit(p: Pauli): TargetCircuit;
  parsePauliSparse(text: string, n: number, wordsLen: number): Pauli;
  writePauliSparse(p: Pauli): string;
  parsePauliReversed(text: string, wordsLen: number): Pauli;
  writePauliReversed(p: Pauli): string;
  applySqrtXxDag(t: Tableau, a: number, b: number): Tableau;
  applySqrtYy(t: Tableau, a: number, b: number): Tableau;
  applySqrtYyDag(t: Tableau, a: number, b: number): Tableau;
  applySqrtZz(t: Tableau, a: number, b: number): Tableau;
  applySqrtZzDag(t: Tableau, a: number, b: number): Tableau;
  zeroState(n: number): Tableau;
  stateWorkLen(n: number): number;
  canonicalRowsLen(n: number): number;
  stateApplyGate(t: Tableau, gate: Gate): Tableau;
  stateApplyCircuit(t: Tableau, gates: readonly Gate[]): Tableau;
  measureZ(t: Tableau, q: number, randomBit: 0 | 1): Measurement;
  measurePauli(t: Tableau, p: Pauli, randomBit: 0 | 1): Measurement;
  expectation(t: Tableau, p: Pauli): number;
  resetZ(t: Tableau, q: number, randomBit: 0 | 1): Measurement;
  stabilizerCanonicalForm(t: Tableau): CanonicalForm;
  statesEqual(a: Tableau, b: Tableau): boolean;
}
export interface Module {
  readonly version: string;
  readonly exports: WebAssembly.Exports;
  readonly functionNames: readonly string[];
  readonly f64: Readonly<Functions>;
}
/** With no argument, loads the pauli.wasm file packaged next to pauli.js. */
export declare function load(source?: ArrayBuffer | ArrayBufferView | WebAssembly.Module): Promise<Module>;
