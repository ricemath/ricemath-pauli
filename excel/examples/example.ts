import { readFile } from "node:fs/promises";
import { load } from "../../wasm/js/pauli.js";
import { setEngine } from "../src/engine.ts";
import * as f from "../src/functions.ts";

const modulePath = process.argv[2];
if (!modulePath) throw new Error("Usage: node excel/examples/example.ts <module.wasm>");
setEngine(await load(await readFile(modulePath)));

function show(formula: string, calculate: () => number | string): void {
  try {
    const value = calculate();
    console.log(`${formula} | ${typeof value === "number" ? value.toPrecision(12) : value}`);
  } catch (error: unknown) {
    if (!(error instanceof Error)) throw error;
    console.log(`${formula} | ${error.message}`);
  }
}

console.log("Formula | Result");
show("=PAULI.WORDS(70)", (): number => f.words(70));
show("=PAULI.WEIGHT({3,0,3,6})", (): number => f.weight([[3, 0, 3, 6]]));
show("=PAULI.TABLEAU_BITS_LEN(3)", (): number => f.tableau_bits_len(3));
show("=PAULI.SYNTHESIS_BOUND(3)", (): number => f.synthesis_bound(3));
show('=PAULI.WRITE_PAULI(PAULI.PARSE_PAULI("-XYZ",{0},{0}),"")', (): string =>
  f.write_pauli(f.parse_pauli("-XYZ", [[0]], [[0]]), ""),
);
show("=PAULI.WORDS(-1)", (): number => f.words(-1));
show('=PAULI.PARSE_PAULI("?",{0},{0})', (): string =>
  JSON.stringify(f.parse_pauli("?", [[0]], [[0]])),
);
