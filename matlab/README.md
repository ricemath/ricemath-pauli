# ricemath.pauli for MATLAB and Octave

See [the MATLAB and Octave page](../docs/matlab.md) for installation, types, errors and examples.
Wrappers call the C library through one MEX gateway. Generate them with
`python3 -I tools/matlab/gen_mex.py`; do not edit `generated/` by hand.

| Function | Call | Result |
| --- | --- | --- |
| [apply_h](../docs/matlab.md#apply_h) | `ricemath.pauli.apply_h(tableau, q)` | New tableau struct |
| [apply_s](../docs/matlab.md#apply_s) | `ricemath.pauli.apply_s(tableau, q)` | New tableau struct |
| [apply_s_dag](../docs/matlab.md#apply_s_dag) | `ricemath.pauli.apply_s_dag(tableau, q)` | New tableau struct |
| [apply_x](../docs/matlab.md#apply_x) | `ricemath.pauli.apply_x(tableau, q)` | New tableau struct |
| [apply_y](../docs/matlab.md#apply_y) | `ricemath.pauli.apply_y(tableau, q)` | New tableau struct |
| [apply_z](../docs/matlab.md#apply_z) | `ricemath.pauli.apply_z(tableau, q)` | New tableau struct |
| [apply_swap](../docs/matlab.md#apply_swap) | `ricemath.pauli.apply_swap(tableau, a, b)` | New tableau struct |
| [support](../docs/matlab.md#support) | `ricemath.pauli.support(pauli)` | Column of zero-based indices |
| [tableau_row](../docs/matlab.md#tableau_row) | `ricemath.pauli.tableau_row(tableau, row)` | Pauli struct |
| state_apply_circuit | `ricemath.pauli.apply_circuit(tableau, gates)` | New state tableau; gates run in time order |

Qubit and row indices start at zero. Input structs stay unchanged.
Use one output to throw on C errors or two outputs for `[result, err]`.
`matlab/tests/test_tableau.m` replays gate and support fixtures;
`matlab/tests/test_language_gaps.m` replays support and signed rows from `tests/data/`.
`matlab/tests/test_state.m` replays state circuits and measurements from `tests/data/state_measure.tsv`.
The generic native replay in `matlab/tests/test_replay.m` also checks basic gate wrappers.
