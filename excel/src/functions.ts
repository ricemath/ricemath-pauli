import { PauliError, STATUS } from "../../wasm/js/pauli.js";
import type { Pauli } from "../../wasm/js/pauli.js";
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

function row(p: Pauli): Range {
  const cell = (w: bigint): Cell => (w > BigInt(Number.MAX_SAFE_INTEGER) ? String(w) : Number(w));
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
