import { PauliError, STATUS } from "../../wasm/js/pauli.js";
import type { Pauli, Tableau } from "../../wasm/js/pauli.js";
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

function integer(value: Cell | undefined, name: string, max: number): number {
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

function wordRange(values: Range, name: string): bigint[] {
  return values.flat().map((v): bigint => word(v, name));
}

function tableau(range: Range, name: string): Tableau {
  const values = range.flat();
  const n = integer(values[0], name, 16384);
  if (n === 0) invalid(name);
  const count = 4 * n * Math.ceil(n / 64);
  if (values.length !== 1 + count + Math.ceil((2 * n) / 64)) invalid(name);
  return {
    n,
    bits: values.slice(1, 1 + count).map((v): bigint => word(v, name)),
    signs: values.slice(1 + count).map((v): bigint => word(v, name)),
  };
}

function tableauRow(t: Tableau): Range {
  return [[t.n, ...t.bits.map(cell), ...t.signs.map(cell)]];
}

function same(n: number, out: Pauli | Tableau): void {
  if (n !== out.n)
    throw new PauliError(STATUS.SIZE_MISMATCH, "size_mismatch", "out", "qubit counts differ");
}

function capacity(values: Range, name: string): number {
  return wordRange(values, name).length;
}

/** Compute commutation parity, ignoring phase.
 * @customfunction SYMPLECTIC_INNER_PRODUCT
 * @param a Pauli range: n in 1 to 16384 qubits, phase 0 to 3, x words, z words; wide words as digit text.
 * @param b Pauli range with the same qubit count as a.
 * @returns Binary parity, 0 or 1.
 */
export function symplectic_inner_product(a: Range, b: Range): number {
  return call(() => engine().f64.symplecticInnerProduct(pauli(a, "a"), pauli(b, "b")));
}

/** Test commutation of equal-length Pauli strings.
 * @customfunction COMMUTES
 * @param a Pauli range: n in 1 to 16384 qubits, phase 0 to 3, x words, z words; wide words as digit text.
 * @param b Pauli range with the same qubit count as a.
 * @returns TRUE when the strings commute.
 */
export function commutes(a: Range, b: Range): boolean {
  return call(() => engine().f64.commutes(pauli(a, "a"), pauli(b, "b")));
}

/** Count tableau bit-storage words.
 * @customfunction TABLEAU_BITS_LEN
 * @param n Qubit count, integer 1 to 16384.
 * @returns Storage length in 64-bit words.
 */
export function tableau_bits_len(n: number): number {
  return call(() => engine().f64.tableauBitsLen(integer(n, "n", 16384)));
}

/** Count tableau sign-storage words.
 * @customfunction TABLEAU_SIGNS_LEN
 * @param n Qubit count, integer 1 to 16384.
 * @returns Storage length in 64-bit words.
 */
export function tableau_signs_len(n: number): number {
  return call(() => engine().f64.tableauSignsLen(integer(n, "n", 16384)));
}

/** Test whether raw tableau rows preserve the symplectic form.
 * @customfunction IS_SYMPLECTIC
 * @param n Qubit count, integer 1 to 16384.
 * @param bits Exactly 4*n*ceil(n/64) unsigned 64-bit words, row by row.
 * @returns TRUE for symplectic rows, FALSE otherwise.
 */
export function is_symplectic(n: number, bits: Range): boolean {
  return call(() => engine().f64.isSymplectic(integer(n, "n", 16384), wordRange(bits, "bits")));
}

/** Apply H after the tableau operation.
 * @customfunction APPLY_H
 * @param t Tableau range: n in 1 to 16384 qubits, bits (4*n*ceil(n/64) words), signs (ceil(2*n/64) words); wide words as digit text.
 * @param q Zero-based qubit index, integer 0 to n-1.
 * @returns One row: n in qubits, bit words, sign words; wide words as digit text.
 */
export function apply_h(t: Range, q: number): Range {
  return call(() => tableauRow(engine().f64.applyH(tableau(t, "t"), integer(q, "q", 16777216))));
}

/** Apply S after the tableau operation.
 * @customfunction APPLY_S
 * @param t Tableau range: n in 1 to 16384 qubits, bits (4*n*ceil(n/64) words), signs (ceil(2*n/64) words); wide words as digit text.
 * @param q Zero-based qubit index, integer 0 to n-1.
 * @returns One row: n in qubits, bit words, sign words; wide words as digit text.
 */
export function apply_s(t: Range, q: number): Range {
  return call(() => tableauRow(engine().f64.applyS(tableau(t, "t"), integer(q, "q", 16777216))));
}

/** Apply S_DAG after the tableau operation.
 * @customfunction APPLY_S_DAG
 * @param t Tableau range: n in 1 to 16384 qubits, bits (4*n*ceil(n/64) words), signs (ceil(2*n/64) words); wide words as digit text.
 * @param q Zero-based qubit index, integer 0 to n-1.
 * @returns One row: n in qubits, bit words, sign words; wide words as digit text.
 */
export function apply_s_dag(t: Range, q: number): Range {
  return call(() => tableauRow(engine().f64.applySDag(tableau(t, "t"), integer(q, "q", 16777216))));
}

/** Apply X after the tableau operation.
 * @customfunction APPLY_X
 * @param t Tableau range: n in 1 to 16384 qubits, bits (4*n*ceil(n/64) words), signs (ceil(2*n/64) words); wide words as digit text.
 * @param q Zero-based qubit index, integer 0 to n-1.
 * @returns One row: n in qubits, bit words, sign words; wide words as digit text.
 */
export function apply_x(t: Range, q: number): Range {
  return call(() => tableauRow(engine().f64.applyX(tableau(t, "t"), integer(q, "q", 16777216))));
}

/** Apply Y after the tableau operation.
 * @customfunction APPLY_Y
 * @param t Tableau range: n in 1 to 16384 qubits, bits (4*n*ceil(n/64) words), signs (ceil(2*n/64) words); wide words as digit text.
 * @param q Zero-based qubit index, integer 0 to n-1.
 * @returns One row: n in qubits, bit words, sign words; wide words as digit text.
 */
export function apply_y(t: Range, q: number): Range {
  return call(() => tableauRow(engine().f64.applyY(tableau(t, "t"), integer(q, "q", 16777216))));
}

/** Apply Z after the tableau operation.
 * @customfunction APPLY_Z
 * @param t Tableau range: n in 1 to 16384 qubits, bits (4*n*ceil(n/64) words), signs (ceil(2*n/64) words); wide words as digit text.
 * @param q Zero-based qubit index, integer 0 to n-1.
 * @returns One row: n in qubits, bit words, sign words; wide words as digit text.
 */
export function apply_z(t: Range, q: number): Range {
  return call(() => tableauRow(engine().f64.applyZ(tableau(t, "t"), integer(q, "q", 16777216))));
}

/** Apply SQRT_X after the tableau operation.
 * @customfunction APPLY_SQRT_X
 * @param t Tableau range: n in 1 to 16384 qubits, bits (4*n*ceil(n/64) words), signs (ceil(2*n/64) words); wide words as digit text.
 * @param q Zero-based qubit index, integer 0 to n-1.
 * @returns One row: n in qubits, bit words, sign words; wide words as digit text.
 */
export function apply_sqrt_x(t: Range, q: number): Range {
  return call(() =>
    tableauRow(engine().f64.applySqrtX(tableau(t, "t"), integer(q, "q", 16777216))),
  );
}

/** Apply SQRT_X_DAG after the tableau operation.
 * @customfunction APPLY_SQRT_X_DAG
 * @param t Tableau range: n in 1 to 16384 qubits, bits (4*n*ceil(n/64) words), signs (ceil(2*n/64) words); wide words as digit text.
 * @param q Zero-based qubit index, integer 0 to n-1.
 * @returns One row: n in qubits, bit words, sign words; wide words as digit text.
 */
export function apply_sqrt_x_dag(t: Range, q: number): Range {
  return call(() =>
    tableauRow(engine().f64.applySqrtXDag(tableau(t, "t"), integer(q, "q", 16777216))),
  );
}

/** Apply SQRT_Y after the tableau operation.
 * @customfunction APPLY_SQRT_Y
 * @param t Tableau range: n in 1 to 16384 qubits, bits (4*n*ceil(n/64) words), signs (ceil(2*n/64) words); wide words as digit text.
 * @param q Zero-based qubit index, integer 0 to n-1.
 * @returns One row: n in qubits, bit words, sign words; wide words as digit text.
 */
export function apply_sqrt_y(t: Range, q: number): Range {
  return call(() =>
    tableauRow(engine().f64.applySqrtY(tableau(t, "t"), integer(q, "q", 16777216))),
  );
}

/** Apply SQRT_Y_DAG after the tableau operation.
 * @customfunction APPLY_SQRT_Y_DAG
 * @param t Tableau range: n in 1 to 16384 qubits, bits (4*n*ceil(n/64) words), signs (ceil(2*n/64) words); wide words as digit text.
 * @param q Zero-based qubit index, integer 0 to n-1.
 * @returns One row: n in qubits, bit words, sign words; wide words as digit text.
 */
export function apply_sqrt_y_dag(t: Range, q: number): Range {
  return call(() =>
    tableauRow(engine().f64.applySqrtYDag(tableau(t, "t"), integer(q, "q", 16777216))),
  );
}

/** Conjugate P by C P C dagger.
 * @customfunction CONJUGATE
 * @param t Tableau range: n in 1 to 16384 qubits, bits (4*n*ceil(n/64) words), signs (ceil(2*n/64) words); wide words as digit text.
 * @param p Pauli range: n in 1 to 16384 qubits, phase 0 to 3, x words, z words; wide words as digit text.
 * @param out Pauli range with the same qubit count as t; replaced in the result.
 * @returns One row: n in qubits, phase modulo 4, x words, z words; wide words as digit text.
 */
export function conjugate(t: Range, p: Range, out: Range): Range {
  return call(() => {
    const t0 = tableau(t, "t"),
      p0 = pauli(p, "p");
    same(t0.n, pauli(out, "out"));
    return row(engine().f64.conjugate(t0, p0));
  });
}

/** Conjugate P by C dagger P C.
 * @customfunction CONJUGATE_INVERSE
 * @param t Tableau range: n in 1 to 16384 qubits, bits (4*n*ceil(n/64) words), signs (ceil(2*n/64) words); wide words as digit text.
 * @param p Pauli range: n in 1 to 16384 qubits, phase 0 to 3, x words, z words; wide words as digit text.
 * @param out Pauli range with the same qubit count as t; replaced in the result.
 * @param work Scratch range of at least 2*ceil(n/64) unsigned 64-bit words.
 * @returns One row: n in qubits, phase modulo 4, x words, z words; wide words as digit text.
 */
export function conjugate_inverse(t: Range, p: Range, out: Range, work: Range): Range {
  return call(() => {
    const t0 = tableau(t, "t"),
      p0 = pauli(p, "p");
    same(t0.n, pauli(out, "out"));
    const needed = 2 * Math.ceil(t0.n / 64);
    if (capacity(work, "work") < needed)
      throw new PauliError(
        STATUS.BUFFER_TOO_SMALL,
        "buffer_too_small",
        "work",
        "scratch storage too short",
      );
    return row(engine().f64.conjugateInverse(t0, p0));
  });
}

/** Compose tableaux in time order: first, then second.
 * @customfunction COMPOSE
 * @param first Tableau range: n in 1 to 16384 qubits, bits (4*n*ceil(n/64) words), signs (ceil(2*n/64) words); wide words as digit text.
 * @param second Tableau range with the same qubit count as first.
 * @param out Tableau range with the same qubit count as first; replaced in the result.
 * @returns One row: n in qubits, bit words, sign words; wide words as digit text.
 */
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
 * @returns One row: n in qubits, bit words, sign words; wide words as digit text.
 */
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
 * @returns One row: n in qubits, bit words, sign words; wide words as digit text.
 */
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
 * @returns One row: n in qubits, phase modulo 4, x words, z words; wide words as digit text.
 */
export function parse_pauli(s: string, x: Range, z: Range): Range {
  return call(() => row(engine().f64.parsePauli(s, Math.min(capacity(x, "x"), capacity(z, "z")))));
}

/** Parse a sparse Pauli string.
 * @customfunction PARSE_PAULI_SPARSE
 * @param s Signed sparse indexed letters, for example +X0 Z2.
 * @param n Qubit count, integer 1 to 16384.
 * @param x X-storage range of at least ceil(n/64) unsigned 64-bit words.
 * @param z Z-storage range of at least ceil(n/64) unsigned 64-bit words.
 * @returns One row: n in qubits, phase modulo 4, x words, z words; wide words as digit text.
 */
export function parse_pauli_sparse(s: string, n: number, x: Range, z: Range): Range {
  return call(() =>
    row(
      engine().f64.parsePauliSparse(
        s,
        integer(n, "n", 16384),
        Math.min(capacity(x, "x"), capacity(z, "z")),
      ),
    ),
  );
}

/** Write the tableau text form.
 * @customfunction WRITE_TABLEAU
 * @param t Tableau range: n in 1 to 16384 qubits, bits (4*n*ceil(n/64) words), signs (ceil(2*n/64) words); wide words as digit text.
 * @param w Initial text of the writer; empty text starts a new result.
 * @returns Text appended to w, in characters.
 */
export function write_tableau(t: Range, w: string): string {
  return call(() => w + engine().f64.writeTableau(tableau(t, "t")));
}

/** Write the Pauli text form.
 * @customfunction WRITE_PAULI
 * @param p Pauli range: n in 1 to 16384 qubits, phase 0 to 3, x words, z words; wide words as digit text.
 * @param w Initial text of the writer; empty text starts a new result.
 * @returns Text appended to w, in characters.
 */
export function write_pauli(p: Range, w: string): string {
  return call(() => w + engine().f64.writePauli(pauli(p, "p")));
}

/** Write the Pauli text form.
 * @customfunction WRITE_PAULI_SPARSE
 * @param p Pauli range: n in 1 to 16384 qubits, phase 0 to 3, x words, z words; wide words as digit text.
 * @param w Initial text of the writer; empty text starts a new result.
 * @returns Text appended to w, in characters.
 */
export function write_pauli_sparse(p: Range, w: string): string {
  return call(() => w + engine().f64.writePauliSparse(pauli(p, "p")));
}
