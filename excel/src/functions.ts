import { PauliError, STATUS, type Gate, type Pauli, type Tableau } from "../../wasm/js/pauli.js";
import { call, engine } from "./engine.ts";

type Cell = number | string;
type Range = Cell[][];

function invalid(name: string): never {
  throw new PauliError(
    STATUS.INVALID_INPUT,
    "invalid_input",
    name,
    "invalid integer or Pauli range",
  );
}

function integer(value: Cell | undefined, name: string, max = Number.MAX_SAFE_INTEGER): number {
  if (typeof value !== "number" || !Number.isSafeInteger(value) || value < 0 || value > max)
    invalid(name);
  return value;
}

function word(value: Cell, name: string): bigint {
  if (typeof value === "number") return BigInt(integer(value, name, Number.MAX_SAFE_INTEGER));
  if (!/^\d+$/.test(value)) invalid(name);
  const result = BigInt(value);
  if (result > 0xffffffffffffffffn) invalid(name);
  return result;
}

// Pauli ranges use n, phase, x words, z words in row order; digit text preserves wide words.
function pauli(range: Range, name: string): Pauli {
  const values = range.flat();
  const n = integer(values[0], name, 16384);
  if (n === 0) invalid(name);
  const phase = integer(values[1], name, 3);
  const count = Math.ceil(n / 64);
  if (values.length !== 2 + 2 * count) invalid(name);
  return {
    n,
    phase,
    x: values.slice(2, 2 + count).map((v): bigint => word(v, name)),
    z: values.slice(2 + count).map((v): bigint => word(v, name)),
  };
}

function cell(w: bigint): Cell {
  return w > BigInt(Number.MAX_SAFE_INTEGER) ? String(w) : Number(w);
}

function row(p: Pauli): Range {
  return [[p.n, p.phase, ...p.x.map(cell), ...p.z.map(cell)]];
}

/**
 * Count the 64-bit words holding n bits.
 * @customfunction WORDS
 * @param n Bit count, integer 0 to 16777216 (wrapper limit); zero is accepted.
 * @returns Word count, ceil(n / 64), in words.
 */
export function words(n: number): number {
  return call(() => engine().f64.words(integer(n, "n", 16777216)));
}

/**
 * Count nonidentity letters, ignoring global phase.
 * @customfunction WEIGHT
 * @param p Pauli range: n (1 to 16384 qubits), phase (0 to 3), x words, z words; wide words as digit text.
 * @returns Nonidentity qubit count, from 0 to n qubits.
 */
export function weight(p: Range): number {
  return call(() => engine().f64.weight(pauli(p, "p")));
}

/**
 * List nonidentity qubit indices in rising order.
 * @customfunction SUPPORT
 * @param p Pauli range: n (1 to 16384 qubits), phase (0 to 3), x words, z words; wide words as digit text.
 * @returns Column of zero-based qubit indices, 0 to n-1; empty for identity.
 */
export function support(p: Range): number[][] {
  return call(() =>
    engine()
      .f64.support(pauli(p, "p"))
      .map((q): number[] => [q]),
  );
}

/**
 * Multiply equal-length Pauli strings, including their phase.
 * @customfunction PRODUCT
 * @param a Pauli range: n (1 to 16384 qubits), phase (0 to 3), x words, z words; wide words as digit text.
 * @param b Pauli range with the same qubit count as a.
 * @param out Pauli range with the same qubit count as a; previous contents are replaced in the result.
 * @returns One row: n in qubits, phase modulo 4, x words, z words; integers above 2^53 as digit text.
 */
export function product(a: Range, b: Range, out: Range): Range {
  return call(() => {
    const left = pauli(a, "a");
    if (pauli(out, "out").n !== left.n) {
      throw new PauliError(
        STATUS.SIZE_MISMATCH,
        "size_mismatch",
        "out",
        "qubit count differs from a",
      );
    }
    return row(engine().f64.product(left, pauli(b, "b")));
  });
}
function buffers(x: Range, z: Range): number {
  return Math.min(capacity(x, "x"), capacity(z, "z"));
}
function wordRange(values: Range, name: string): bigint[] {
  return values.flat().map((v): bigint => word(v, name));
}
function tableau(range: Range, name: string): Tableau {
  const values = range.flat();
  const n = integer(values[0], name, 16384);
  if (n === 0) invalid(name);
  const count = 4 * n * Math.ceil(n / 64);
  if (values.length !== 1 + count + Math.ceil((2 * n) / 64)) invalid(name);
  const data = wordRange([values.slice(1)], name);
  return { n, bits: data.slice(0, count), signs: data.slice(count) };
}
function tableauRow(t: Tableau): Range {
  return [[t.n, ...t.bits.map(cell), ...t.signs.map(cell)]];
}
function same(n: number, out: Pauli | Tableau, name = "out"): void {
  if (n !== out.n)
    throw new PauliError(STATUS.SIZE_MISMATCH, "size_mismatch", name, "qubit counts differ");
}
function capacity(values: Range, name: string): number {
  return wordRange(values, name).length;
}
/** Compute commutation parity, ignoring phase.
 * @customfunction SYMPLECTIC_INNER_PRODUCT
 * @param a Pauli range: n in 1 to 16384 qubits, phase 0 to 3, x words, z words; wide words as digit text.
 * @param b Pauli range with the same qubit count as a.
 * @returns Binary parity, 0 or 1. */
export function symplectic_inner_product(a: Range, b: Range): number {
  return call(() => engine().f64.symplecticInnerProduct(pauli(a, "a"), pauli(b, "b")));
}
/** Test commutation of equal-length Pauli strings.
 * @customfunction COMMUTES
 * @param a Pauli range: n in 1 to 16384 qubits, phase 0 to 3, x words, z words; wide words as digit text.
 * @param b Pauli range with the same qubit count as a.
 * @returns TRUE when the strings commute. */
export function commutes(a: Range, b: Range): boolean {
  return call(() => engine().f64.commutes(pauli(a, "a"), pauli(b, "b")));
}
/** Count tableau bit-storage words.
 * @customfunction TABLEAU_BITS_LEN
 * @param n Qubit count, integer 1 to 16384.
 * @returns Storage length in 64-bit words. */
export function tableau_bits_len(n: number): number {
  return call(() => engine().f64.tableauBitsLen(integer(n, "n", 16384)));
}
/** Count tableau sign-storage words.
 * @customfunction TABLEAU_SIGNS_LEN
 * @param n Qubit count, integer 1 to 16384.
 * @returns Storage length in 64-bit words. */
export function tableau_signs_len(n: number): number {
  return call(() => engine().f64.tableauSignsLen(integer(n, "n", 16384)));
}
/** Test whether raw tableau rows preserve the symplectic form.
 * @customfunction IS_SYMPLECTIC
 * @param n Qubit count, integer 1 to 16384.
 * @param bits Exactly 4*n*ceil(n/64) unsigned 64-bit words, row by row.
 * @returns TRUE for symplectic rows, FALSE otherwise. */
export function is_symplectic(n: number, bits: Range): boolean {
  return call(() => engine().f64.isSymplectic(integer(n, "n", 16384), wordRange(bits, "bits")));
}
/** Apply H after the tableau operation.
 * @customfunction APPLY_H
 * @param t Tableau range: n in 1 to 16384 qubits, bits (4*n*ceil(n/64) words), signs (ceil(2*n/64) words); wide words as digit text.
 * @param q Zero-based qubit index, integer 0 to n-1.
 * @returns One row: n in qubits, bit words, sign words; wide words as digit text. */
export function apply_h(t: Range, q: number): Range {
  return call(() => tableauRow(engine().f64.applyH(tableau(t, "t"), integer(q, "q"))));
}
/** Apply S after the tableau operation.
 * @customfunction APPLY_S
 * @param t Tableau range: n in 1 to 16384 qubits, bits (4*n*ceil(n/64) words), signs (ceil(2*n/64) words); wide words as digit text.
 * @param q Zero-based qubit index, integer 0 to n-1.
 * @returns One row: n in qubits, bit words, sign words; wide words as digit text. */
export function apply_s(t: Range, q: number): Range {
  return call(() => tableauRow(engine().f64.applyS(tableau(t, "t"), integer(q, "q"))));
}
/** Apply S_DAG after the tableau operation.
 * @customfunction APPLY_S_DAG
 * @param t Tableau range: n in 1 to 16384 qubits, bits (4*n*ceil(n/64) words), signs (ceil(2*n/64) words); wide words as digit text.
 * @param q Zero-based qubit index, integer 0 to n-1.
 * @returns One row: n in qubits, bit words, sign words; wide words as digit text. */
export function apply_s_dag(t: Range, q: number): Range {
  return call(() => tableauRow(engine().f64.applySDag(tableau(t, "t"), integer(q, "q"))));
}
/** Apply X after the tableau operation.
 * @customfunction APPLY_X
 * @param t Tableau range: n in 1 to 16384 qubits, bits (4*n*ceil(n/64) words), signs (ceil(2*n/64) words); wide words as digit text.
 * @param q Zero-based qubit index, integer 0 to n-1.
 * @returns One row: n in qubits, bit words, sign words; wide words as digit text. */
export function apply_x(t: Range, q: number): Range {
  return call(() => tableauRow(engine().f64.applyX(tableau(t, "t"), integer(q, "q"))));
}
/** Apply Y after the tableau operation.
 * @customfunction APPLY_Y
 * @param t Tableau range: n in 1 to 16384 qubits, bits (4*n*ceil(n/64) words), signs (ceil(2*n/64) words); wide words as digit text.
 * @param q Zero-based qubit index, integer 0 to n-1.
 * @returns One row: n in qubits, bit words, sign words; wide words as digit text. */
export function apply_y(t: Range, q: number): Range {
  return call(() => tableauRow(engine().f64.applyY(tableau(t, "t"), integer(q, "q"))));
}
/** Apply Z after the tableau operation.
 * @customfunction APPLY_Z
 * @param t Tableau range: n in 1 to 16384 qubits, bits (4*n*ceil(n/64) words), signs (ceil(2*n/64) words); wide words as digit text.
 * @param q Zero-based qubit index, integer 0 to n-1.
 * @returns One row: n in qubits, bit words, sign words; wide words as digit text. */
export function apply_z(t: Range, q: number): Range {
  return call(() => tableauRow(engine().f64.applyZ(tableau(t, "t"), integer(q, "q"))));
}
/** Apply SQRT_X after the tableau operation.
 * @customfunction APPLY_SQRT_X
 * @param t Tableau range: n in 1 to 16384 qubits, bits (4*n*ceil(n/64) words), signs (ceil(2*n/64) words); wide words as digit text.
 * @param q Zero-based qubit index, integer 0 to n-1.
 * @returns One row: n in qubits, bit words, sign words; wide words as digit text. */
export function apply_sqrt_x(t: Range, q: number): Range {
  return call(() => tableauRow(engine().f64.applySqrtX(tableau(t, "t"), integer(q, "q"))));
}
/** Apply SQRT_X_DAG after the tableau operation.
 * @customfunction APPLY_SQRT_X_DAG
 * @param t Tableau range: n in 1 to 16384 qubits, bits (4*n*ceil(n/64) words), signs (ceil(2*n/64) words); wide words as digit text.
 * @param q Zero-based qubit index, integer 0 to n-1.
 * @returns One row: n in qubits, bit words, sign words; wide words as digit text. */
export function apply_sqrt_x_dag(t: Range, q: number): Range {
  return call(() => tableauRow(engine().f64.applySqrtXDag(tableau(t, "t"), integer(q, "q"))));
}
/** Apply SQRT_Y after the tableau operation.
 * @customfunction APPLY_SQRT_Y
 * @param t Tableau range: n in 1 to 16384 qubits, bits (4*n*ceil(n/64) words), signs (ceil(2*n/64) words); wide words as digit text.
 * @param q Zero-based qubit index, integer 0 to n-1.
 * @returns One row: n in qubits, bit words, sign words; wide words as digit text. */
export function apply_sqrt_y(t: Range, q: number): Range {
  return call(() => tableauRow(engine().f64.applySqrtY(tableau(t, "t"), integer(q, "q"))));
}
/** Apply SQRT_Y_DAG after the tableau operation.
 * @customfunction APPLY_SQRT_Y_DAG
 * @param t Tableau range: n in 1 to 16384 qubits, bits (4*n*ceil(n/64) words), signs (ceil(2*n/64) words); wide words as digit text.
 * @param q Zero-based qubit index, integer 0 to n-1.
 * @returns One row: n in qubits, bit words, sign words; wide words as digit text. */
export function apply_sqrt_y_dag(t: Range, q: number): Range {
  return call(() => tableauRow(engine().f64.applySqrtYDag(tableau(t, "t"), integer(q, "q"))));
}
/** Compute C P C dagger.
 * @customfunction CONJUGATE
 * @param t Tableau range: n in 1 to 16384 qubits, bits (4*n*ceil(n/64) words), signs (ceil(2*n/64) words); wide words as digit text.
 * @param p Pauli range: n in 1 to 16384 qubits, phase 0 to 3, x words, z words; wide words as digit text.
 * @param out Pauli range with the same qubit count as t; replaced in the result.
 * @returns One row: n in qubits, phase modulo 4, x words, z words; wide words as digit text. */
export function conjugate(t: Range, p: Range, out: Range): Range {
  return call(() => {
    const t0 = tableau(t, "t");
    same(t0.n, pauli(out, "out"));
    return row(engine().f64.conjugate(t0, pauli(p, "p")));
  });
}
/** Compute C dagger P C.
 * @customfunction CONJUGATE_INVERSE
 * @param t Tableau range: n in 1 to 16384 qubits, bits (4*n*ceil(n/64) words), signs (ceil(2*n/64) words); wide words as digit text.
 * @param p Pauli range: n in 1 to 16384 qubits, phase 0 to 3, x words, z words; wide words as digit text.
 * @param out Pauli range with the same qubit count as t; replaced in the result.
 * @param work Scratch range of at least 2*ceil(n/64) unsigned 64-bit words.
 * @returns One row: n in qubits, phase modulo 4, x words, z words; wide words as digit text. */
export function conjugate_inverse(t: Range, p: Range, out: Range, work: Range): Range {
  return call(() => {
    const t0 = tableau(t, "t");
    same(t0.n, pauli(out, "out"));
    const needed = 2 * Math.ceil(t0.n / 64);
    if (capacity(work, "work") < needed)
      throw new PauliError(STATUS.BUFFER_TOO_SMALL, "buffer_too_small", "work");
    return row(engine().f64.conjugateInverse(t0, pauli(p, "p")));
  });
}
/** Compose tableaux in time order: first, then second.
 * @customfunction COMPOSE
 * @param first Tableau range: n in 1 to 16384 qubits, bits (4*n*ceil(n/64) words), signs (ceil(2*n/64) words); wide words as digit text.
 * @param second Tableau range with the same qubit count as first.
 * @param out Tableau range with the same qubit count as first; replaced in the result.
 * @returns One row: n in qubits, bit words, sign words; wide words as digit text. */
export function compose(first: Range, second: Range, out: Range): Range {
  return call(() => {
    const t = tableau(first, "first");
    same(t.n, tableau(out, "out"));
    return tableauRow(engine().f64.compose(t, tableau(second, "second")));
  });
}
/** Invert a Clifford tableau.
 * @customfunction INVERSE
 * @param t Tableau range: n in 1 to 16384 qubits, bits (4*n*ceil(n/64) words), signs (ceil(2*n/64) words); wide words as digit text.
 * @param out Tableau range with the same qubit count as t; replaced in the result.
 * @returns One row: n in qubits, bit words, sign words; wide words as digit text. */
export function inverse(t: Range, out: Range): Range {
  return call(() => {
    const t0 = tableau(t, "t");
    same(t0.n, tableau(out, "out"));
    return tableauRow(engine().f64.inverse(t0));
  });
}
/** Parse signed Hermitian rows separated by commas.
 * @customfunction PARSE_TABLEAU
 * @param s Text with 2*n rows of n letters I, X, Y, Z; n in 1 to 16384 qubits.
 * @param bits Bit-storage range of at least 4*n*ceil(n/64) unsigned 64-bit words.
 * @param signs Sign-storage range of at least ceil(2*n/64) unsigned 64-bit words.
 * @returns One row: n in qubits, bit words, sign words; wide words as digit text. */
export function parse_tableau(s: string, bits: Range, signs: Range): Range {
  return call(() =>
    tableauRow(engine().f64.parseTableau(s, capacity(bits, "bits"), capacity(signs, "signs"))),
  );
}
/** Parse a Pauli string.
 * @customfunction PARSE_PAULI
 * @param s Signed letters I, X, Y, Z, qubit 0 first; 1 to 16384 qubits.
 * @param x X-storage range of at least ceil(n/64) unsigned 64-bit words.
 * @param z Z-storage range of at least ceil(n/64) unsigned 64-bit words.
 * @returns One row: n in qubits, phase modulo 4, x words, z words; wide words as digit text. */
export function parse_pauli(s: string, x: Range, z: Range): Range {
  return call(() => row(engine().f64.parsePauli(s, buffers(x, z))));
}
/** Parse a sparse Pauli string.
 * @customfunction PARSE_PAULI_SPARSE
 * @param s Signed sparse indexed letters, for example +X0*Z2.
 * @param n Qubit count, integer 1 to 16384.
 * @param x X-storage range of at least ceil(n/64) unsigned 64-bit words.
 * @param z Z-storage range of at least ceil(n/64) unsigned 64-bit words.
 * @returns One row: n in qubits, phase modulo 4, x words, z words; wide words as digit text. */
export function parse_pauli_sparse(s: string, n: number, x: Range, z: Range): Range {
  return call(() => row(engine().f64.parsePauliSparse(s, integer(n, "n", 16384), buffers(x, z))));
}
/** Write the tableau text form.
 * @customfunction WRITE_TABLEAU
 * @param t Tableau range: n in 1 to 16384 qubits, bits (4*n*ceil(n/64) words), signs (ceil(2*n/64) words); wide words as digit text.
 * @param w Initial text of the writer; empty text starts a new result.
 * @returns Text appended to w, in characters. */
export function write_tableau(t: Range, w: string): string {
  return call(() => w + engine().f64.writeTableau(tableau(t, "t")));
}
/** Write the Pauli text form.
 * @customfunction WRITE_PAULI
 * @param p Pauli range: n in 1 to 16384 qubits, phase 0 to 3, x words, z words; wide words as digit text.
 * @param w Initial text of the writer; empty text starts a new result.
 * @returns Text appended to w, in characters. */
export function write_pauli(p: Range, w: string): string {
  return call(() => w + engine().f64.writePauli(pauli(p, "p")));
}
/** Write the Pauli text form.
 * @customfunction WRITE_PAULI_SPARSE
 * @param p Pauli range: n in 1 to 16384 qubits, phase 0 to 3, x words, z words; wide words as digit text.
 * @param w Initial text of the writer; empty text starts a new result.
 * @returns Text appended to w, in characters. */
export function write_pauli_sparse(p: Range, w: string): string {
  return call(() => w + engine().f64.writePauliSparse(pauli(p, "p")));
}

function two(
  t: Range,
  a: number,
  b: number,
  f: (t: Tableau, a: number, b: number) => Tableau,
): Range {
  return tableauRow(f(tableau(t, "t"), integer(a, "a"), integer(b, "b")));
}
function gateInput(values: Range, name = "gates"): Gate[] {
  const flat = values.flat();
  if (flat.length % 3 !== 0) invalid(name);
  return Array.from({ length: flat.length / 3 }, (_, i): Gate => ({
    kind: integer(flat[3 * i], name, 8),
    a: integer(flat[3 * i + 1], name),
    b: integer(flat[3 * i + 2], name),
  }));
}
function gateRows(values: readonly Gate[]): number[][] {
  return values.map((g): number[] => [g.kind, g.a, g.b]);
}
function room(found: number, needed: number, name: string): void {
  if (found < needed)
    throw new PauliError(STATUS.BUFFER_TOO_SMALL, "buffer_too_small", name, "insufficient storage");
}
/** Apply CX after the tableau operation.
 * @customfunction APPLY_CX
 * @param t Tableau range: n (1 to 16384 qubits), bit words, sign words; wide words as digit text.
 * @param control Qubit index, integer 0 to n-1.
 * @param target Qubit index, integer 0 to n-1, different from control.
 * @returns One row: n qubits, bit words, sign words; wide words as digit text. */
export function apply_cx(t: Range, control: number, target: number): Range {
  return call(() => two(t, control, target, engine().f64.applyCx));
}
/** Apply CZ after the tableau operation.
 * @customfunction APPLY_CZ
 * @param t Tableau range: n (1 to 16384 qubits), bit words, sign words; wide words as digit text.
 * @param a Qubit index, integer 0 to n-1.
 * @param b Qubit index, integer 0 to n-1, different from a.
 * @returns One row: n qubits, bit words, sign words; wide words as digit text. */
export function apply_cz(t: Range, a: number, b: number): Range {
  return call(() => two(t, a, b, engine().f64.applyCz));
}
/** Apply SWAP after the tableau operation.
 * @customfunction APPLY_SWAP
 * @param t Tableau range: n (1 to 16384 qubits), bit words, sign words; wide words as digit text.
 * @param a Qubit index, integer 0 to n-1.
 * @param b Qubit index, integer 0 to n-1, different from a.
 * @returns One row: n qubits, bit words, sign words; wide words as digit text. */
export function apply_swap(t: Range, a: number, b: number): Range {
  return call(() => two(t, a, b, engine().f64.applySwap));
}
/** Apply CY after the tableau operation.
 * @customfunction APPLY_CY
 * @param t Tableau range: n (1 to 16384 qubits), bit words, sign words; wide words as digit text.
 * @param control Qubit index, integer 0 to n-1.
 * @param target Qubit index, integer 0 to n-1, different from control.
 * @returns One row: n qubits, bit words, sign words; wide words as digit text. */
export function apply_cy(t: Range, control: number, target: number): Range {
  return call(() => two(t, control, target, engine().f64.applyCy));
}
/** Apply ISWAP after the tableau operation.
 * @customfunction APPLY_ISWAP
 * @param t Tableau range: n (1 to 16384 qubits), bit words, sign words; wide words as digit text.
 * @param a Qubit index, integer 0 to n-1.
 * @param b Qubit index, integer 0 to n-1, different from a.
 * @returns One row: n qubits, bit words, sign words; wide words as digit text. */
export function apply_iswap(t: Range, a: number, b: number): Range {
  return call(() => two(t, a, b, engine().f64.applyIswap));
}
/** Apply ISWAP_DAG after the tableau operation.
 * @customfunction APPLY_ISWAP_DAG
 * @param t Tableau range: n (1 to 16384 qubits), bit words, sign words; wide words as digit text.
 * @param a Qubit index, integer 0 to n-1.
 * @param b Qubit index, integer 0 to n-1, different from a.
 * @returns One row: n qubits, bit words, sign words; wide words as digit text. */
export function apply_iswap_dag(t: Range, a: number, b: number): Range {
  return call(() => two(t, a, b, engine().f64.applyIswapDag));
}
/** Apply SQRT_XX after the tableau operation.
 * @customfunction APPLY_SQRT_XX
 * @param t Tableau range: n (1 to 16384 qubits), bit words, sign words; wide words as digit text.
 * @param a Qubit index, integer 0 to n-1.
 * @param b Qubit index, integer 0 to n-1, different from a.
 * @returns One row: n qubits, bit words, sign words; wide words as digit text. */
export function apply_sqrt_xx(t: Range, a: number, b: number): Range {
  return call(() => two(t, a, b, engine().f64.applySqrtXx));
}
/** Apply SQRT_XX_DAG after the tableau operation.
 * @customfunction APPLY_SQRT_XX_DAG
 * @param t Tableau range: n (1 to 16384 qubits), bit words, sign words; wide words as digit text.
 * @param a Qubit index, integer 0 to n-1.
 * @param b Qubit index, integer 0 to n-1, different from a.
 * @returns One row: n qubits, bit words, sign words; wide words as digit text. */
export function apply_sqrt_xx_dag(t: Range, a: number, b: number): Range {
  return call(() => two(t, a, b, engine().f64.applySqrtXxDag));
}
/** Apply SQRT_YY after the tableau operation.
 * @customfunction APPLY_SQRT_YY
 * @param t Tableau range: n (1 to 16384 qubits), bit words, sign words; wide words as digit text.
 * @param a Qubit index, integer 0 to n-1.
 * @param b Qubit index, integer 0 to n-1, different from a.
 * @returns One row: n qubits, bit words, sign words; wide words as digit text. */
export function apply_sqrt_yy(t: Range, a: number, b: number): Range {
  return call(() => two(t, a, b, engine().f64.applySqrtYy));
}
/** Apply SQRT_YY_DAG after the tableau operation.
 * @customfunction APPLY_SQRT_YY_DAG
 * @param t Tableau range: n (1 to 16384 qubits), bit words, sign words; wide words as digit text.
 * @param a Qubit index, integer 0 to n-1.
 * @param b Qubit index, integer 0 to n-1, different from a.
 * @returns One row: n qubits, bit words, sign words; wide words as digit text. */
export function apply_sqrt_yy_dag(t: Range, a: number, b: number): Range {
  return call(() => two(t, a, b, engine().f64.applySqrtYyDag));
}
/** Apply SQRT_ZZ after the tableau operation.
 * @customfunction APPLY_SQRT_ZZ
 * @param t Tableau range: n (1 to 16384 qubits), bit words, sign words; wide words as digit text.
 * @param a Qubit index, integer 0 to n-1.
 * @param b Qubit index, integer 0 to n-1, different from a.
 * @returns One row: n qubits, bit words, sign words; wide words as digit text. */
export function apply_sqrt_zz(t: Range, a: number, b: number): Range {
  return call(() => two(t, a, b, engine().f64.applySqrtZz));
}
/** Apply SQRT_ZZ_DAG after the tableau operation.
 * @customfunction APPLY_SQRT_ZZ_DAG
 * @param t Tableau range: n (1 to 16384 qubits), bit words, sign words; wide words as digit text.
 * @param a Qubit index, integer 0 to n-1.
 * @param b Qubit index, integer 0 to n-1, different from a.
 * @returns One row: n qubits, bit words, sign words; wide words as digit text. */
export function apply_sqrt_zz_dag(t: Range, a: number, b: number): Range {
  return call(() => two(t, a, b, engine().f64.applySqrtZzDag));
}
/** Parse signed letters with qubit zero last.
 * @customfunction PARSE_PAULI_REVERSED
 * @param s Signed IXYZ letters for 1 to 16384 qubits, qubit zero last.
 * @param x X-storage range, at least ceil(n/64) unsigned 64-bit words.
 * @param z Z-storage range, at least ceil(n/64) unsigned 64-bit words.
 * @returns One row: n qubits, phase modulo 4, x words, z words; wide words as digit text. */
export function parse_pauli_reversed(s: string, x: Range, z: Range): Range {
  return call(() => row(engine().f64.parsePauliReversed(s, buffers(x, z))));
}
/** Write signed letters with qubit zero last.
 * @customfunction WRITE_PAULI_REVERSED
 * @param p Pauli range: n (1 to 16384 qubits), phase (0 to 3), x words, z words; wide words as digit text.
 * @param w Initial writer text, empty to start a new result.
 * @returns Text appended to w, in characters. */
export function write_pauli_reversed(p: Range, w: string): string {
  return call(() => w + engine().f64.writePauliReversed(pauli(p, "p")));
}
/** Apply one gate after the tableau operation.
 * @customfunction APPLY_GATE
 * @param t Tableau range: n (1 to 16384 qubits), bit words, sign words; wide words as digit text.
 * @param gate Gate triples row by row: kind 0 H, 1 S, 2 SDag, 3 X, 4 Y, 5 Z, 6 CX, 7 CZ, 8 SWAP; indices 0 to n-1, distinct for two-qubit gates; b=0 for single-qubit gates. Exactly one triple.
 * @returns One row: n qubits, bit words, sign words; wide words as digit text. */
export function apply_gate(t: Range, gate: Range): Range {
  return call(() => {
    const list = gateInput(gate, "gate");
    if (list.length !== 1 || !list[0]) invalid("gate");
    return tableauRow(engine().f64.applyGate(tableau(t, "t"), list[0]));
  });
}
/** Apply gates in time order.
 * @customfunction APPLY_CIRCUIT
 * @param t Tableau range: n (1 to 16384 qubits), bit words, sign words; wide words as digit text.
 * @param gates Gate triples row by row: kind 0 H, 1 S, 2 SDag, 3 X, 4 Y, 5 Z, 6 CX, 7 CZ, 8 SWAP; indices 0 to n-1, distinct for two-qubit gates; b=0 for single-qubit gates.
 * @returns One row: n qubits, bit words, sign words; wide words as digit text. */
export function apply_circuit(t: Range, gates: Range): Range {
  return call(() => tableauRow(engine().f64.applyCircuit(tableau(t, "t"), gateInput(gates))));
}
/** Invert a circuit.
 * @customfunction INVERT_CIRCUIT
 * @param n Qubit count, integer 1 to 16384.
 * @param gates Gate triples row by row: kind 0 H, 1 S, 2 SDag, 3 X, 4 Y, 5 Z, 6 CX, 7 CZ, 8 SWAP; indices 0 to n-1, distinct for two-qubit gates; b=0 for single-qubit gates.
 * @param out Output gate triples, exactly as many as gates.
 * @returns Gate triples as rows, in inverse time order. */
export function invert_circuit(n: number, gates: Range, out: Range): number[][] {
  return call(() => {
    const input = gateInput(gates),
      output = gateInput(out, "out");
    const result = engine().f64.invertCircuit(integer(n, "n", 16384), input);
    if (input.length !== output.length)
      throw new PauliError(STATUS.SIZE_MISMATCH, "size_mismatch", "out", "gate counts differ");
    return gateRows(result);
  });
}
/** Cancel inverse pairs across disjoint gates.
 * @customfunction CANCEL_INVERSE_PAIRS
 * @param n Qubit count, integer 1 to 16384.
 * @param gates Gate triples row by row: kind 0 H, 1 S, 2 SDag, 3 X, 4 Y, 5 Z, 6 CX, 7 CZ, 8 SWAP; indices 0 to n-1, distinct for two-qubit gates; b=0 for single-qubit gates.
 * @returns One row: retained count in gates, then retained kind,a,b triples. */
export function cancel_inverse_pairs(n: number, gates: Range): number[][] {
  return call(() => {
    const result = engine().f64.cancelInversePairs(integer(n, "n", 16384), gateInput(gates));
    return [[result.count, ...gateRows(result.gates).flat()]];
  });
}
/** Conjugate a Pauli by the circuit.
 * @customfunction PROPAGATE_PAULI
 * @param gates Gate triples row by row: kind 0 H, 1 S, 2 SDag, 3 X, 4 Y, 5 Z, 6 CX, 7 CZ, 8 SWAP; indices 0 to n-1, distinct for two-qubit gates; b=0 for single-qubit gates.
 * @param p Pauli range: n (1 to 16384 qubits), phase (0 to 3), x words, z words; wide words as digit text.
 * @returns One row: n qubits, phase modulo 4, x words, z words; wide words as digit text. */
export function propagate_pauli(gates: Range, p: Range): Range {
  return call(() => row(engine().f64.propagatePauli(gateInput(gates), pauli(p, "p"))));
}
/** Conjugate a Pauli by the inverse circuit.
 * @customfunction PROPAGATE_PAULI_BACK
 * @param gates Gate triples row by row: kind 0 H, 1 S, 2 SDag, 3 X, 4 Y, 5 Z, 6 CX, 7 CZ, 8 SWAP; indices 0 to n-1, distinct for two-qubit gates; b=0 for single-qubit gates.
 * @param p Pauli range: n (1 to 16384 qubits), phase (0 to 3), x words, z words; wide words as digit text.
 * @returns One row: n qubits, phase modulo 4, x words, z words; wide words as digit text. */
export function propagate_pauli_back(gates: Range, p: Range): Range {
  return call(() => row(engine().f64.propagatePauliBack(gateInput(gates), pauli(p, "p"))));
}
/** Bound the required gate storage.
 * @customfunction SYNTHESIS_BOUND
 * @param n Qubit count, integer 1 to 16384.
 * @returns Gate-storage upper bound, in gates. */
export function synthesis_bound(n: number): number {
  return call(() => engine().f64.synthesisBound(integer(n, "n", 16384)));
}
/** Bound the required gate storage.
 * @customfunction PAULI_TO_Z_BOUND
 * @param n Qubit count, integer 1 to 16384.
 * @returns Gate-storage upper bound, in gates. */
export function pauli_to_z_bound(n: number): number {
  return call(() => engine().f64.pauliToZBound(integer(n, "n", 16384)));
}
/** Synthesize a tableau into a circuit.
 * @customfunction SYNTHESIZE
 * @param t Tableau range: n (1 to 16384 qubits), bit words, sign words; wide words as digit text.
 * @param work Scratch tableau range with the same qubit count as t.
 * @param gates Gate triples row by row: kind 0 H, 1 S, 2 SDag, 3 X, 4 Y, 5 Z, 6 CX, 7 CZ, 8 SWAP; indices 0 to n-1, distinct for two-qubit gates; b=0 for single-qubit gates. Storage for at least synthesis_bound(n) triples.
 * @returns One row: gate count, then kind,a,b triples in time order. */
export function synthesize(t: Range, work: Range, gates: Range): number[][] {
  return call(() => {
    const input = tableau(t, "t");
    same(input.n, tableau(work, "work"), "work");
    room(gateInput(gates).length, engine().f64.synthesisBound(input.n), "gates");
    const result = engine().f64.synthesize(input);
    return [[result.count, ...gateRows(result.gates).flat()]];
  });
}
/** Map a nonidentity Hermitian Pauli to positive Z.
 * @customfunction PAULI_TO_Z_CIRCUIT
 * @param p Pauli range: n (1 to 16384 qubits), phase (0 to 3), x words, z words; wide words as digit text. Phase must be 0 or 2, weight positive.
 * @param gates Gate triples row by row: kind 0 H, 1 S, 2 SDag, 3 X, 4 Y, 5 Z, 6 CX, 7 CZ, 8 SWAP; indices 0 to n-1, distinct for two-qubit gates; b=0 for single-qubit gates. Storage for at least 3*weight(p) triples.
 * @returns One row: gate count, target qubit index, then kind,a,b triples. */
export function pauli_to_z_circuit(p: Range, gates: Range): number[][] {
  return call(() => {
    const input = pauli(p, "p"),
      result = engine().f64.pauliToZCircuit(input);
    room(gateInput(gates).length, 3 * engine().f64.weight(input), "gates");
    return [[result.count, result.target, ...gateRows(result.gates).flat()]];
  });
}
/** Draw a uniformly random Clifford tableau from the host random source.
 * @customfunction RANDOM_CLIFFORD
 * @param n Qubit count, integer 1 to 16384.
 * @returns One row: n qubits, bit words, sign words; wide words as digit text. */
export function random_clifford(n: number): Range {
  return call(() => tableauRow(engine().f64.randomClifford(integer(n, "n", 16384), 0)));
}
/** Draw a uniformly random Hermitian Pauli string from the host random source.
 * @customfunction RANDOM_PAULI
 * @param n Qubit count, integer 1 to 16384.
 * @returns One row: n qubits, phase 0 or 2, x words, z words; wide words as digit text. */
export function random_pauli(n: number): Range {
  return call(() => row(engine().f64.randomPauli(integer(n, "n", 16384), 0)));
}
/** Draw a uniformly random nonidentity Hermitian Pauli string from the host random source.
 * @customfunction RANDOM_PAULI_NONIDENTITY
 * @param n Qubit count, integer 1 to 16384.
 * @returns One row: n qubits, phase 0 or 2, x words, z words; wide words as digit text; weight 1 or more. */
export function random_pauli_nonidentity(n: number): Range {
  return call(() => row(engine().f64.randomPauliNonidentity(integer(n, "n", 16384), 0)));
}
/** Reserved ABI member; reports an Excel error until supported.
 * @customfunction IDENTITY
 */
export function identity(n: number): Range {
  return call(() => row(engine().f64.identity(integer(n, "n", 16384))));
}
/** Reserved ABI member; reports an Excel error until supported.
 * @customfunction LETTER
 */
export function letter(p: Range, q: number): number {
  return call(() => engine().f64.letter(pauli(p, "p"), integer(q, "q")));
}
/** Reserved ABI member; reports an Excel error until supported.
 * @customfunction SET_LETTER
 */
export function set_letter(p: Range, q: number, letter: number): Range {
  return call(() =>
    row(engine().f64.setLetter(pauli(p, "p"), integer(q, "q"), integer(letter, "letter", 3))),
  );
}
/** Reserved ABI member; reports an Excel error until supported.
 * @customfunction TABLEAU_IDENTITY
 */
export function tableau_identity(n: number): Range {
  return call(() => tableauRow(engine().f64.tableauIdentity(integer(n, "n", 16384))));
}
/** Reserved ABI member; reports an Excel error until supported.
 * @customfunction TABLEAU_ROW
 */
export function tableau_row(t: Range, index: number): Range {
  return call(() => row(engine().f64.tableauRow(tableau(t, "t"), integer(index, "row"))));
}
function bit(value: Cell | undefined, name: string): 0 | 1 {
  return integer(value, name, 1) as 0 | 1;
}
function measureRow(m: { outcome: boolean; random: boolean; state: Tableau }): Range {
  return [
    [
      m.outcome ? 1 : 0,
      m.random ? 1 : 0,
      m.state.n,
      ...m.state.bits.map(cell),
      ...m.state.signs.map(cell),
    ],
  ];
}
/** Write the state of all qubits in 0.
 * @customfunction ZERO_STATE
 * @param n Qubit count, integer 1 to 16384.
 * @returns One row: n qubits, bit words, sign words; wide words as digit text. */
export function zero_state(n: number): Range {
  return call(() => tableauRow(engine().f64.zeroState(integer(n, "n", 16384))));
}
/** Count the work words of the state functions.
 * @customfunction STATE_WORK_LEN
 * @param n Qubit count, integer 1 to 16384.
 * @returns Work storage, 4*ceil(n/64), in words. */
export function state_work_len(n: number): number {
  return call(() => engine().f64.stateWorkLen(integer(n, "n", 16384)));
}
/** Count the row words of the canonical form.
 * @customfunction CANONICAL_ROWS_LEN
 * @param n Qubit count, integer 1 to 16384.
 * @returns Row storage, 2*n*ceil(n/64), in words. */
export function canonical_rows_len(n: number): number {
  return call(() => engine().f64.canonicalRowsLen(integer(n, "n", 16384)));
}
/** Apply one gate to a state.
 * @customfunction STATE_APPLY_GATE
 * @param t State range: n (1 to 16384 qubits), bit words, sign words; wide words as digit text.
 * @param gate Gate triples row by row: kind 0 H, 1 S, 2 SDag, 3 X, 4 Y, 5 Z, 6 CX, 7 CZ, 8 SWAP; indices 0 to n-1, distinct for two-qubit gates; b=0 for single-qubit gates. Exactly one triple.
 * @returns One row: n qubits, bit words, sign words; wide words as digit text. */
export function state_apply_gate(t: Range, gate: Range): Range {
  return call(() => {
    const list = gateInput(gate, "gate");
    if (list.length !== 1 || !list[0]) invalid("gate");
    return tableauRow(engine().f64.stateApplyGate(tableau(t, "t"), list[0]));
  });
}
/** Apply gates in time order to a state.
 * @customfunction STATE_APPLY_CIRCUIT
 * @param t State range: n (1 to 16384 qubits), bit words, sign words; wide words as digit text.
 * @param gates Gate triples row by row: kind 0 H, 1 S, 2 SDag, 3 X, 4 Y, 5 Z, 6 CX, 7 CZ, 8 SWAP; indices 0 to n-1, distinct for two-qubit gates; b=0 for single-qubit gates.
 * @returns One row: n qubits, bit words, sign words; wide words as digit text. */
export function state_apply_circuit(t: Range, gates: Range): Range {
  return call(() =>
    tableauRow(engine().f64.stateApplyCircuit(tableau(t, "t"), gateInput(gates, "gates"))),
  );
}
/** Measure qubit q of a state in the Z basis.
 * @customfunction MEASURE_Z
 * @param t State range: n (1 to 16384 qubits), bit words, sign words; wide words as digit text.
 * @param q Qubit index, integer 0 to n-1.
 * @param random_bit Outcome for a random result, 0 for the eigenvalue +1 or 1 for -1.
 * @returns One row: outcome (1 is eigenvalue -1), random (1 when the outcome was random), then the state after the measurement: n qubits, bit words, sign words. */
export function measure_z(t: Range, q: number, random_bit: number): Range {
  return call(() =>
    measureRow(
      engine().f64.measureZ(tableau(t, "t"), integer(q, "q"), bit(random_bit, "random_bit")),
    ),
  );
}
/** Measure a Hermitian Pauli string on a state.
 * @customfunction MEASURE_PAULI
 * @param t State range: n (1 to 16384 qubits), bit words, sign words; wide words as digit text.
 * @param p Pauli range: n in 1 to 16384 qubits, phase 0 or 2 (a sign), x words, z words; wide words as digit text.
 * @param random_bit Outcome for a random result, 0 for the eigenvalue +1 or 1 for -1.
 * @returns One row: outcome (1 is eigenvalue -1), random (1 when the outcome was random), then the state after the measurement: n qubits, bit words, sign words. */
export function measure_pauli(t: Range, p: Range, random_bit: number): Range {
  return call(() =>
    measureRow(
      engine().f64.measurePauli(tableau(t, "t"), pauli(p, "p"), bit(random_bit, "random_bit")),
    ),
  );
}
/** Read the expectation of a Hermitian Pauli string on a state.
 * @customfunction EXPECTATION
 * @param t State range: n (1 to 16384 qubits), bit words, sign words; wide words as digit text.
 * @param p Pauli range: n in 1 to 16384 qubits, phase 0 or 2 (a sign), x words, z words; wide words as digit text.
 * @returns 1 when the string has the value +1, -1 when it has -1, 0 when the outcome is random. */
export function expectation(t: Range, p: Range): number {
  return call(() => engine().f64.expectation(tableau(t, "t"), pauli(p, "p")));
}
/** Measure qubit q in the Z basis and set it to 0.
 * @customfunction RESET_Z
 * @param t State range: n (1 to 16384 qubits), bit words, sign words; wide words as digit text.
 * @param q Qubit index, integer 0 to n-1.
 * @param random_bit Outcome for a random result, 0 for the eigenvalue +1 or 1 for -1.
 * @returns One row: outcome (1 is eigenvalue -1), random (1 when the outcome was random), then the state after the reset: n qubits, bit words, sign words. */
export function reset_z(t: Range, q: number, random_bit: number): Range {
  return call(() =>
    measureRow(
      engine().f64.resetZ(tableau(t, "t"), integer(q, "q"), bit(random_bit, "random_bit")),
    ),
  );
}
/** Write the unique canonical form of the stabilizers of a state.
 * @customfunction STABILIZER_CANONICAL_FORM
 * @param t State range: n (1 to 16384 qubits), bit words, sign words; wide words as digit text.
 * @returns One row: n qubits, 2*n*ceil(n/64) row words (x words then z words of each stabilizer), ceil(n/64) sign words; wide words as digit text. */
export function stabilizer_canonical_form(t: Range): Range {
  return call(() => {
    const c = engine().f64.stabilizerCanonicalForm(tableau(t, "t"));
    return [[c.n, ...c.rows.map(cell), ...c.signs.map(cell)]];
  });
}
/** Test that two states are the same state.
 * @customfunction STATES_EQUAL
 * @param a State range: n (1 to 16384 qubits), bit words, sign words; wide words as digit text.
 * @param b State range with the same qubit count as a.
 * @returns TRUE when both states have the same stabilizer group. */
export function states_equal(a: Range, b: Range): boolean {
  return call(() => engine().f64.statesEqual(tableau(a, "a"), tableau(b, "b")));
}
