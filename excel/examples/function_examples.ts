import { readFile } from "node:fs/promises";
import { load } from "../../wasm/js/pauli.js";
import { setEngine } from "../src/engine.ts";
import * as f from "../src/functions.ts";

const modulePath = process.argv[2];
if (!modulePath) throw new Error("Usage: node excel/examples/function_examples.ts <module.wasm>");
setEngine(await load(await readFile(modulePath)));

function show(formula: string, calculate: () => unknown): void {
  try {
    console.log(`${formula} | ${JSON.stringify(calculate())}`);
  } catch (error: unknown) {
    if (!(error instanceof Error)) throw error;
    console.log(`${formula} | ${error.message}`);
  }
}

show("PAULI.WORDS(70)", (): unknown => f.words(70));
show("PAULI.WEIGHT({3,0,3,6})", (): unknown => f.weight([[3, 0, 3, 6]]));
show("PAULI.SUPPORT({3,0,3,6})", (): unknown => f.support([[3, 0, 3, 6]]));
show(
  'PAULI.WRITE_PAULI(PAULI.PRODUCT(PAULI.PARSE_PAULI("XZ",{0},{0}),PAULI.PARSE_PAULI("ZX",{0},{0}),PAULI.PARSE_PAULI("II",{0},{0})),"")',
  (): unknown =>
    f.write_pauli(
      f.product(
        f.parse_pauli("XZ", [[0]], [[0]]),
        f.parse_pauli("ZX", [[0]], [[0]]),
        f.parse_pauli("II", [[0]], [[0]]),
      ),
      "",
    ),
);
show(
  'PAULI.SYMPLECTIC_INNER_PRODUCT(PAULI.PARSE_PAULI("X",{0},{0}),PAULI.PARSE_PAULI("Z",{0},{0}))',
  (): unknown =>
    f.symplectic_inner_product(f.parse_pauli("X", [[0]], [[0]]), f.parse_pauli("Z", [[0]], [[0]])),
);
show(
  'PAULI.COMMUTES(PAULI.PARSE_PAULI("XX",{0},{0}),PAULI.PARSE_PAULI("ZZ",{0},{0}))',
  (): unknown => f.commutes(f.parse_pauli("XX", [[0]], [[0]]), f.parse_pauli("ZZ", [[0]], [[0]])),
);
show("PAULI.TABLEAU_BITS_LEN(3)", (): unknown => f.tableau_bits_len(3));
show("PAULI.TABLEAU_SIGNS_LEN(3)", (): unknown => f.tableau_signs_len(3));
show("PAULI.IS_SYMPLECTIC(1,{1,0,0,1})", (): unknown => f.is_symplectic(1, [[1, 0, 0, 1]]));
show('PAULI.WRITE_TABLEAU(PAULI.PARSE_TABLEAU("+Z,+X",{0,0,0,0},{0}),"")', (): unknown =>
  f.write_tableau(f.parse_tableau("+Z,+X", [[0, 0, 0, 0]], [[0]]), ""),
);
show('PAULI.WRITE_PAULI(PAULI.PARSE_PAULI("-XYZ",{0},{0}),"")', (): unknown =>
  f.write_pauli(f.parse_pauli("-XYZ", [[0]], [[0]]), ""),
);
show('PAULI.WRITE_PAULI(PAULI.PARSE_PAULI_SPARSE("+X0*Z2",3,{0},{0}),"")', (): unknown =>
  f.write_pauli(f.parse_pauli_sparse("+X0*Z2", 3, [[0]], [[0]]), ""),
);
show('PAULI.WRITE_TABLEAU(PAULI.PARSE_TABLEAU("+X,+Z",{0,0,0,0},{0}),"")', (): unknown =>
  f.write_tableau(f.parse_tableau("+X,+Z", [[0, 0, 0, 0]], [[0]]), ""),
);
show('PAULI.WRITE_PAULI(PAULI.PARSE_PAULI("+iXYZ",{0},{0}),"")', (): unknown =>
  f.write_pauli(f.parse_pauli("+iXYZ", [[0]], [[0]]), ""),
);
show('PAULI.WRITE_PAULI_SPARSE(PAULI.PARSE_PAULI("+XIZ",{0},{0}),"")', (): unknown =>
  f.write_pauli_sparse(f.parse_pauli("+XIZ", [[0]], [[0]]), ""),
);
show('PAULI.WRITE_PAULI(PAULI.PARSE_PAULI_REVERSED("+XYZ",{0},{0}),"")', (): unknown =>
  f.write_pauli(f.parse_pauli_reversed("+XYZ", [[0]], [[0]]), ""),
);
show('PAULI.WRITE_PAULI_REVERSED(PAULI.PARSE_PAULI("+XYZ",{0},{0}),"")', (): unknown =>
  f.write_pauli_reversed(f.parse_pauli("+XYZ", [[0]], [[0]]), ""),
);
show(
  'PAULI.WRITE_PAULI(PAULI.CONJUGATE(PAULI.APPLY_H(PAULI.PARSE_TABLEAU("+X,+Z",{0,0,0,0},{0}),0),PAULI.PARSE_PAULI("X",{0},{0}),PAULI.PARSE_PAULI("I",{0},{0})),"")',
  (): unknown =>
    f.write_pauli(
      f.conjugate(
        f.apply_h(f.parse_tableau("+X,+Z", [[0, 0, 0, 0]], [[0]]), 0),
        f.parse_pauli("X", [[0]], [[0]]),
        f.parse_pauli("I", [[0]], [[0]]),
      ),
      "",
    ),
);
show(
  'PAULI.WRITE_PAULI(PAULI.CONJUGATE_INVERSE(PAULI.APPLY_S(PAULI.PARSE_TABLEAU("+X,+Z",{0,0,0,0},{0}),0),PAULI.PARSE_PAULI("X",{0},{0}),PAULI.PARSE_PAULI("I",{0},{0}),{0,0}),"")',
  (): unknown =>
    f.write_pauli(
      f.conjugate_inverse(
        f.apply_s(f.parse_tableau("+X,+Z", [[0, 0, 0, 0]], [[0]]), 0),
        f.parse_pauli("X", [[0]], [[0]]),
        f.parse_pauli("I", [[0]], [[0]]),
        [[0, 0]],
      ),
      "",
    ),
);
show(
  'PAULI.WRITE_TABLEAU(PAULI.COMPOSE(PAULI.APPLY_H(PAULI.PARSE_TABLEAU("+X,+Z",{0,0,0,0},{0}),0),PAULI.APPLY_S(PAULI.PARSE_TABLEAU("+X,+Z",{0,0,0,0},{0}),0),PAULI.PARSE_TABLEAU("+X,+Z",{0,0,0,0},{0})),"")',
  (): unknown =>
    f.write_tableau(
      f.compose(
        f.apply_h(f.parse_tableau("+X,+Z", [[0, 0, 0, 0]], [[0]]), 0),
        f.apply_s(f.parse_tableau("+X,+Z", [[0, 0, 0, 0]], [[0]]), 0),
        f.parse_tableau("+X,+Z", [[0, 0, 0, 0]], [[0]]),
      ),
      "",
    ),
);
show(
  'PAULI.WRITE_TABLEAU(PAULI.INVERSE(PAULI.APPLY_S(PAULI.PARSE_TABLEAU("+X,+Z",{0,0,0,0},{0}),0),PAULI.PARSE_TABLEAU("+X,+Z",{0,0,0,0},{0})),"")',
  (): unknown =>
    f.write_tableau(
      f.inverse(
        f.apply_s(f.parse_tableau("+X,+Z", [[0, 0, 0, 0]], [[0]]), 0),
        f.parse_tableau("+X,+Z", [[0, 0, 0, 0]], [[0]]),
      ),
      "",
    ),
);
show(
  'PAULI.WRITE_TABLEAU(PAULI.APPLY_GATE(PAULI.PARSE_TABLEAU("+XI,+IX,+ZI,+IZ",{0,0,0,0,0,0,0,0},{0}),{6,0,1}),"")',
  (): unknown =>
    f.write_tableau(
      f.apply_gate(f.parse_tableau("+XI,+IX,+ZI,+IZ", [[0, 0, 0, 0, 0, 0, 0, 0]], [[0]]), [
        [6, 0, 1],
      ]),
      "",
    ),
);
show(
  'PAULI.WRITE_TABLEAU(PAULI.APPLY_CIRCUIT(PAULI.PARSE_TABLEAU("+XI,+IX,+ZI,+IZ",{0,0,0,0,0,0,0,0},{0}),{0,0,0;6,0,1}),"")',
  (): unknown =>
    f.write_tableau(
      f.apply_circuit(f.parse_tableau("+XI,+IX,+ZI,+IZ", [[0, 0, 0, 0, 0, 0, 0, 0]], [[0]]), [
        [0, 0, 0],
        [6, 0, 1],
      ]),
      "",
    ),
);
show("PAULI.INVERT_CIRCUIT(2,{1,0,0;6,0,1},{0,0,0;0,0,0})", (): unknown =>
  f.invert_circuit(
    2,
    [
      [1, 0, 0],
      [6, 0, 1],
    ],
    [
      [0, 0, 0],
      [0, 0, 0],
    ],
  ),
);
show("PAULI.CANCEL_INVERSE_PAIRS(2,{0,0,0;0,0,0;6,0,1})", (): unknown =>
  f.cancel_inverse_pairs(2, [
    [0, 0, 0],
    [0, 0, 0],
    [6, 0, 1],
  ]),
);
show(
  'PAULI.WRITE_PAULI(PAULI.PROPAGATE_PAULI({0,0,0;6,0,1},PAULI.PARSE_PAULI("XI",{0},{0})),"")',
  (): unknown =>
    f.write_pauli(
      f.propagate_pauli(
        [
          [0, 0, 0],
          [6, 0, 1],
        ],
        f.parse_pauli("XI", [[0]], [[0]]),
      ),
      "",
    ),
);
show(
  'PAULI.WRITE_PAULI(PAULI.PROPAGATE_PAULI_BACK({0,0,0;6,0,1},PAULI.PARSE_PAULI("XX",{0},{0})),"")',
  (): unknown =>
    f.write_pauli(
      f.propagate_pauli_back(
        [
          [0, 0, 0],
          [6, 0, 1],
        ],
        f.parse_pauli("XX", [[0]], [[0]]),
      ),
      "",
    ),
);
show("PAULI.SYNTHESIS_BOUND(3)", (): unknown => f.synthesis_bound(3));
show("PAULI.PAULI_TO_Z_BOUND(3)", (): unknown => f.pauli_to_z_bound(3));
show(
  'PAULI.SYNTHESIZE(PAULI.APPLY_H(PAULI.PARSE_TABLEAU("+X,+Z",{0,0,0,0},{0}),0),PAULI.PARSE_TABLEAU("+X,+Z",{0,0,0,0},{0}),{0,0,0;0,0,0;0,0,0;0,0,0;0,0,0;0,0,0})',
  (): unknown =>
    f.synthesize(
      f.apply_h(f.parse_tableau("+X,+Z", [[0, 0, 0, 0]], [[0]]), 0),
      f.parse_tableau("+X,+Z", [[0, 0, 0, 0]], [[0]]),
      [
        [0, 0, 0],
        [0, 0, 0],
        [0, 0, 0],
        [0, 0, 0],
        [0, 0, 0],
        [0, 0, 0],
      ],
    ),
);
show('PAULI.PAULI_TO_Z_CIRCUIT(PAULI.PARSE_PAULI("+X",{0},{0}),{0,0,0;0,0,0;0,0,0})', (): unknown =>
  f.pauli_to_z_circuit(f.parse_pauli("+X", [[0]], [[0]]), [
    [0, 0, 0],
    [0, 0, 0],
    [0, 0, 0],
  ]),
);
show("PAULI.WEIGHT(PAULI.RANDOM_PAULI_NONIDENTITY(1))", (): unknown =>
  f.weight(f.random_pauli_nonidentity(1)),
);
show("PAULI.WEIGHT(PAULI.RANDOM_PAULI(3))<=3", (): unknown => f.weight(f.random_pauli(3)) <= 3);
show(
  'LEN(PAULI.WRITE_TABLEAU(PAULI.RANDOM_CLIFFORD(1),""))',
  (): unknown => f.write_tableau(f.random_clifford(1), "").length,
);
show(
  'PAULI.WRITE_TABLEAU(PAULI.APPLY_H(PAULI.PARSE_TABLEAU("+X,+Z",{0,0,0,0},{0}),0),"")',
  (): unknown => f.write_tableau(f.apply_h(f.parse_tableau("+X,+Z", [[0, 0, 0, 0]], [[0]]), 0), ""),
);
show(
  'PAULI.WRITE_TABLEAU(PAULI.APPLY_S(PAULI.PARSE_TABLEAU("+X,+Z",{0,0,0,0},{0}),0),"")',
  (): unknown => f.write_tableau(f.apply_s(f.parse_tableau("+X,+Z", [[0, 0, 0, 0]], [[0]]), 0), ""),
);
show(
  'PAULI.WRITE_TABLEAU(PAULI.APPLY_S_DAG(PAULI.PARSE_TABLEAU("+X,+Z",{0,0,0,0},{0}),0),"")',
  (): unknown =>
    f.write_tableau(f.apply_s_dag(f.parse_tableau("+X,+Z", [[0, 0, 0, 0]], [[0]]), 0), ""),
);
show(
  'PAULI.WRITE_TABLEAU(PAULI.APPLY_X(PAULI.PARSE_TABLEAU("+X,+Z",{0,0,0,0},{0}),0),"")',
  (): unknown => f.write_tableau(f.apply_x(f.parse_tableau("+X,+Z", [[0, 0, 0, 0]], [[0]]), 0), ""),
);
show(
  'PAULI.WRITE_TABLEAU(PAULI.APPLY_Y(PAULI.PARSE_TABLEAU("+X,+Z",{0,0,0,0},{0}),0),"")',
  (): unknown => f.write_tableau(f.apply_y(f.parse_tableau("+X,+Z", [[0, 0, 0, 0]], [[0]]), 0), ""),
);
show(
  'PAULI.WRITE_TABLEAU(PAULI.APPLY_Z(PAULI.PARSE_TABLEAU("+X,+Z",{0,0,0,0},{0}),0),"")',
  (): unknown => f.write_tableau(f.apply_z(f.parse_tableau("+X,+Z", [[0, 0, 0, 0]], [[0]]), 0), ""),
);
show(
  'PAULI.WRITE_TABLEAU(PAULI.APPLY_SQRT_X(PAULI.PARSE_TABLEAU("+X,+Z",{0,0,0,0},{0}),0),"")',
  (): unknown =>
    f.write_tableau(f.apply_sqrt_x(f.parse_tableau("+X,+Z", [[0, 0, 0, 0]], [[0]]), 0), ""),
);
show(
  'PAULI.WRITE_TABLEAU(PAULI.APPLY_SQRT_X_DAG(PAULI.PARSE_TABLEAU("+X,+Z",{0,0,0,0},{0}),0),"")',
  (): unknown =>
    f.write_tableau(f.apply_sqrt_x_dag(f.parse_tableau("+X,+Z", [[0, 0, 0, 0]], [[0]]), 0), ""),
);
show(
  'PAULI.WRITE_TABLEAU(PAULI.APPLY_SQRT_Y(PAULI.PARSE_TABLEAU("+X,+Z",{0,0,0,0},{0}),0),"")',
  (): unknown =>
    f.write_tableau(f.apply_sqrt_y(f.parse_tableau("+X,+Z", [[0, 0, 0, 0]], [[0]]), 0), ""),
);
show(
  'PAULI.WRITE_TABLEAU(PAULI.APPLY_SQRT_Y_DAG(PAULI.PARSE_TABLEAU("+X,+Z",{0,0,0,0},{0}),0),"")',
  (): unknown =>
    f.write_tableau(f.apply_sqrt_y_dag(f.parse_tableau("+X,+Z", [[0, 0, 0, 0]], [[0]]), 0), ""),
);
show(
  'PAULI.WRITE_TABLEAU(PAULI.APPLY_CX(PAULI.PARSE_TABLEAU("+XI,+IX,+ZI,+IZ",{0,0,0,0,0,0,0,0},{0}),0,1),"")',
  (): unknown =>
    f.write_tableau(
      f.apply_cx(f.parse_tableau("+XI,+IX,+ZI,+IZ", [[0, 0, 0, 0, 0, 0, 0, 0]], [[0]]), 0, 1),
      "",
    ),
);
show(
  'PAULI.WRITE_TABLEAU(PAULI.APPLY_CZ(PAULI.PARSE_TABLEAU("+XI,+IX,+ZI,+IZ",{0,0,0,0,0,0,0,0},{0}),0,1),"")',
  (): unknown =>
    f.write_tableau(
      f.apply_cz(f.parse_tableau("+XI,+IX,+ZI,+IZ", [[0, 0, 0, 0, 0, 0, 0, 0]], [[0]]), 0, 1),
      "",
    ),
);
show(
  'PAULI.WRITE_TABLEAU(PAULI.APPLY_SWAP(PAULI.PARSE_TABLEAU("+XI,+IX,+ZI,+IZ",{0,0,0,0,0,0,0,0},{0}),0,1),"")',
  (): unknown =>
    f.write_tableau(
      f.apply_swap(f.parse_tableau("+XI,+IX,+ZI,+IZ", [[0, 0, 0, 0, 0, 0, 0, 0]], [[0]]), 0, 1),
      "",
    ),
);
show(
  'PAULI.WRITE_TABLEAU(PAULI.APPLY_CY(PAULI.PARSE_TABLEAU("+XI,+IX,+ZI,+IZ",{0,0,0,0,0,0,0,0},{0}),0,1),"")',
  (): unknown =>
    f.write_tableau(
      f.apply_cy(f.parse_tableau("+XI,+IX,+ZI,+IZ", [[0, 0, 0, 0, 0, 0, 0, 0]], [[0]]), 0, 1),
      "",
    ),
);
show(
  'PAULI.WRITE_TABLEAU(PAULI.APPLY_ISWAP(PAULI.PARSE_TABLEAU("+XI,+IX,+ZI,+IZ",{0,0,0,0,0,0,0,0},{0}),0,1),"")',
  (): unknown =>
    f.write_tableau(
      f.apply_iswap(f.parse_tableau("+XI,+IX,+ZI,+IZ", [[0, 0, 0, 0, 0, 0, 0, 0]], [[0]]), 0, 1),
      "",
    ),
);
show(
  'PAULI.WRITE_TABLEAU(PAULI.APPLY_ISWAP_DAG(PAULI.PARSE_TABLEAU("+XI,+IX,+ZI,+IZ",{0,0,0,0,0,0,0,0},{0}),0,1),"")',
  (): unknown =>
    f.write_tableau(
      f.apply_iswap_dag(
        f.parse_tableau("+XI,+IX,+ZI,+IZ", [[0, 0, 0, 0, 0, 0, 0, 0]], [[0]]),
        0,
        1,
      ),
      "",
    ),
);
show(
  'PAULI.WRITE_TABLEAU(PAULI.APPLY_SQRT_XX(PAULI.PARSE_TABLEAU("+XI,+IX,+ZI,+IZ",{0,0,0,0,0,0,0,0},{0}),0,1),"")',
  (): unknown =>
    f.write_tableau(
      f.apply_sqrt_xx(f.parse_tableau("+XI,+IX,+ZI,+IZ", [[0, 0, 0, 0, 0, 0, 0, 0]], [[0]]), 0, 1),
      "",
    ),
);
show(
  'PAULI.WRITE_TABLEAU(PAULI.APPLY_SQRT_XX_DAG(PAULI.PARSE_TABLEAU("+XI,+IX,+ZI,+IZ",{0,0,0,0,0,0,0,0},{0}),0,1),"")',
  (): unknown =>
    f.write_tableau(
      f.apply_sqrt_xx_dag(
        f.parse_tableau("+XI,+IX,+ZI,+IZ", [[0, 0, 0, 0, 0, 0, 0, 0]], [[0]]),
        0,
        1,
      ),
      "",
    ),
);
show(
  'PAULI.WRITE_TABLEAU(PAULI.APPLY_SQRT_YY(PAULI.PARSE_TABLEAU("+XI,+IX,+ZI,+IZ",{0,0,0,0,0,0,0,0},{0}),0,1),"")',
  (): unknown =>
    f.write_tableau(
      f.apply_sqrt_yy(f.parse_tableau("+XI,+IX,+ZI,+IZ", [[0, 0, 0, 0, 0, 0, 0, 0]], [[0]]), 0, 1),
      "",
    ),
);
show(
  'PAULI.WRITE_TABLEAU(PAULI.APPLY_SQRT_YY_DAG(PAULI.PARSE_TABLEAU("+XI,+IX,+ZI,+IZ",{0,0,0,0,0,0,0,0},{0}),0,1),"")',
  (): unknown =>
    f.write_tableau(
      f.apply_sqrt_yy_dag(
        f.parse_tableau("+XI,+IX,+ZI,+IZ", [[0, 0, 0, 0, 0, 0, 0, 0]], [[0]]),
        0,
        1,
      ),
      "",
    ),
);
show(
  'PAULI.WRITE_TABLEAU(PAULI.APPLY_SQRT_ZZ(PAULI.PARSE_TABLEAU("+XI,+IX,+ZI,+IZ",{0,0,0,0,0,0,0,0},{0}),0,1),"")',
  (): unknown =>
    f.write_tableau(
      f.apply_sqrt_zz(f.parse_tableau("+XI,+IX,+ZI,+IZ", [[0, 0, 0, 0, 0, 0, 0, 0]], [[0]]), 0, 1),
      "",
    ),
);
show(
  'PAULI.WRITE_TABLEAU(PAULI.APPLY_SQRT_ZZ_DAG(PAULI.PARSE_TABLEAU("+XI,+IX,+ZI,+IZ",{0,0,0,0,0,0,0,0},{0}),0,1),"")',
  (): unknown =>
    f.write_tableau(
      f.apply_sqrt_zz_dag(
        f.parse_tableau("+XI,+IX,+ZI,+IZ", [[0, 0, 0, 0, 0, 0, 0, 0]], [[0]]),
        0,
        1,
      ),
      "",
    ),
);
show("PAULI.STATE_WORK_LEN(70)", (): unknown => f.state_work_len(70));
show("PAULI.CANONICAL_ROWS_LEN(2)", (): unknown => f.canonical_rows_len(2));
show("PAULI.ZERO_STATE(1)", (): unknown => f.zero_state(1));
show("PAULI.STATE_APPLY_GATE(PAULI.ZERO_STATE(1),{0,0,0})", (): unknown =>
  f.state_apply_gate(f.zero_state(1), [[0, 0, 0]]),
);
show("PAULI.STATE_APPLY_CIRCUIT(PAULI.ZERO_STATE(2),{0,0,0;6,0,1})", (): unknown =>
  f.state_apply_circuit(f.zero_state(2), [
    [0, 0, 0],
    [6, 0, 1],
  ]),
);
show('PAULI.EXPECTATION(PAULI.ZERO_STATE(1),PAULI.PARSE_PAULI("+Z",{0},{0}))', (): unknown =>
  f.expectation(f.zero_state(1), f.parse_pauli("+Z", [[0]], [[0]])),
);
show("PAULI.MEASURE_Z(PAULI.STATE_APPLY_GATE(PAULI.ZERO_STATE(1),{0,0,0}),0,1)", (): unknown =>
  f.measure_z(f.state_apply_gate(f.zero_state(1), [[0, 0, 0]]), 0, 1),
);
show(
  'PAULI.MEASURE_PAULI(PAULI.STATE_APPLY_GATE(PAULI.ZERO_STATE(1),{0,0,0}),PAULI.PARSE_PAULI("+X",{0},{0}),1)',
  (): unknown =>
    f.measure_pauli(
      f.state_apply_gate(f.zero_state(1), [[0, 0, 0]]),
      f.parse_pauli("+X", [[0]], [[0]]),
      1,
    ),
);
show("PAULI.RESET_Z(PAULI.STATE_APPLY_GATE(PAULI.ZERO_STATE(1),{3,0,0}),0,0)", (): unknown =>
  f.reset_z(f.state_apply_gate(f.zero_state(1), [[3, 0, 0]]), 0, 0),
);
show(
  "PAULI.STABILIZER_CANONICAL_FORM(PAULI.STATE_APPLY_GATE(PAULI.ZERO_STATE(1),{0,0,0}))",
  (): unknown => f.stabilizer_canonical_form(f.state_apply_gate(f.zero_state(1), [[0, 0, 0]])),
);
show(
  "PAULI.STATES_EQUAL(PAULI.ZERO_STATE(2),PAULI.STATE_APPLY_GATE(PAULI.ZERO_STATE(2),{0,0,0}))",
  (): unknown => f.states_equal(f.zero_state(2), f.state_apply_gate(f.zero_state(2), [[0, 0, 0]])),
);
