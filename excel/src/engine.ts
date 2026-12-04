import { PauliError, STATUS } from "../../wasm/js/pauli.js";
import type { Module } from "../../wasm/js/pauli.js";

export type ExcelErrorCode = "#NUM!" | "#N/A" | "#VALUE!";
type ErrorFactory = (code: ExcelErrorCode, message: string) => Error;
let current: Module | undefined;
let errorFactory: ErrorFactory = (code, message): Error => new Error(`${code}: ${message}`);

export function setEngine(module: Module): void {
  current = module;
}

export function engine(): Module {
  if (!current) throw new Error("Pauli engine has not been initialized");
  return current;
}

export function setErrorFactory(factory: ErrorFactory): void {
  errorFactory = factory;
}

export function call<T>(fn: () => T): T {
  try {
    return fn();
  } catch (error: unknown) {
    if (!(error instanceof PauliError)) throw error;
    const code =
      (error.status & 255) === STATUS.INVALID_INPUT || error.code === "no_value"
        ? "#NUM!"
        : "#VALUE!";
    throw errorFactory(code, error.message);
  }
}
