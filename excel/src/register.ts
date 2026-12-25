import { load } from "../../wasm/js/pauli.js";
import { setEngine, setErrorFactory } from "./engine.ts";
import * as f from "./functions.ts";
declare const Office: { onReady(callback: () => Promise<void>): void };
declare const CustomFunctions: {
  associate(id: string, fn: unknown): void;
  Error: new (code: string, message: string) => Error;
  ErrorCode: { invalidNumber: string; notAvailable: string; invalidValue: string };
};
export const registrations = {
  WORDS: f.words,
  WEIGHT: f.weight,
  SUPPORT: f.support,
  PRODUCT: f.product,
  SYMPLECTIC_INNER_PRODUCT: f.symplectic_inner_product,
  COMMUTES: f.commutes,
  TABLEAU_BITS_LEN: f.tableau_bits_len,
  TABLEAU_SIGNS_LEN: f.tableau_signs_len,
  IS_SYMPLECTIC: f.is_symplectic,
  APPLY_H: f.apply_h,
  APPLY_S: f.apply_s,
  APPLY_S_DAG: f.apply_s_dag,
  APPLY_X: f.apply_x,
  APPLY_Y: f.apply_y,
  APPLY_Z: f.apply_z,
  APPLY_SQRT_X: f.apply_sqrt_x,
  APPLY_SQRT_X_DAG: f.apply_sqrt_x_dag,
  APPLY_SQRT_Y: f.apply_sqrt_y,
  APPLY_SQRT_Y_DAG: f.apply_sqrt_y_dag,
  CONJUGATE: f.conjugate,
  CONJUGATE_INVERSE: f.conjugate_inverse,
  COMPOSE: f.compose,
  INVERSE: f.inverse,
  PARSE_TABLEAU: f.parse_tableau,
  PARSE_PAULI: f.parse_pauli,
  PARSE_PAULI_SPARSE: f.parse_pauli_sparse,
  WRITE_TABLEAU: f.write_tableau,
  WRITE_PAULI: f.write_pauli,
  WRITE_PAULI_SPARSE: f.write_pauli_sparse,
  APPLY_CX: f.apply_cx,
  APPLY_CZ: f.apply_cz,
  APPLY_SWAP: f.apply_swap,
  APPLY_CY: f.apply_cy,
  APPLY_ISWAP: f.apply_iswap,
  APPLY_ISWAP_DAG: f.apply_iswap_dag,
  APPLY_SQRT_XX: f.apply_sqrt_xx,
  APPLY_SQRT_XX_DAG: f.apply_sqrt_xx_dag,
  APPLY_SQRT_YY: f.apply_sqrt_yy,
  APPLY_SQRT_YY_DAG: f.apply_sqrt_yy_dag,
  APPLY_SQRT_ZZ: f.apply_sqrt_zz,
  APPLY_SQRT_ZZ_DAG: f.apply_sqrt_zz_dag,
  PARSE_PAULI_REVERSED: f.parse_pauli_reversed,
  WRITE_PAULI_REVERSED: f.write_pauli_reversed,
  APPLY_GATE: f.apply_gate,
  APPLY_CIRCUIT: f.apply_circuit,
  INVERT_CIRCUIT: f.invert_circuit,
  CANCEL_INVERSE_PAIRS: f.cancel_inverse_pairs,
  PROPAGATE_PAULI: f.propagate_pauli,
  PROPAGATE_PAULI_BACK: f.propagate_pauli_back,
  SYNTHESIS_BOUND: f.synthesis_bound,
  PAULI_TO_Z_BOUND: f.pauli_to_z_bound,
  SYNTHESIZE: f.synthesize,
  PAULI_TO_Z_CIRCUIT: f.pauli_to_z_circuit,
  ZERO_STATE: f.zero_state,
  STATE_WORK_LEN: f.state_work_len,
  CANONICAL_ROWS_LEN: f.canonical_rows_len,
  STATE_APPLY_GATE: f.state_apply_gate,
  STATE_APPLY_CIRCUIT: f.state_apply_circuit,
  MEASURE_Z: f.measure_z,
  MEASURE_PAULI: f.measure_pauli,
  EXPECTATION: f.expectation,
  RESET_Z: f.reset_z,
  STABILIZER_CANONICAL_FORM: f.stabilizer_canonical_form,
  STATES_EQUAL: f.states_equal,
  RANDOM_CLIFFORD: f.random_clifford,
  RANDOM_PAULI: f.random_pauli,
  RANDOM_PAULI_NONIDENTITY: f.random_pauli_nonidentity,
};
Office.onReady(async (): Promise<void> => {
  const response = await fetch(new URL("./pauli.wasm", import.meta.url));
  if (!response.ok) throw new Error(`Pauli module fetch failed: ${String(response.status)}`);
  setEngine(await load(await response.arrayBuffer()));
  const codes = CustomFunctions.ErrorCode;
  const errors = {
    "#NUM!": codes.invalidNumber,
    "#N/A": codes.notAvailable,
    "#VALUE!": codes.invalidValue,
  };
  setErrorFactory((code, message): Error => new CustomFunctions.Error(errors[code], message));
  for (const [id, fn] of Object.entries(registrations)) CustomFunctions.associate(id, fn);
});
