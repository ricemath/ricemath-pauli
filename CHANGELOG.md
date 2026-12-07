# Changelog

## Unreleased

- Documentation audit: binding guides list the five core error mappings and distinguish
  implemented functions from Python, cgo and WebAssembly API omissions.

- C library `capi/` (static and shared library, generated header `capi/include/ricemath_pauli.h`, every function on caller storage, no_std, not published).
- WebAssembly module `wasm/` and JavaScript wrapper `wasm/js/pauli.js` (all functions, fixture replay under Node, `docs/wasm.md`, not published).
- Python package `python/ricemath_pauli/` over the C library with `ctypes` (fixture replay, thread test, example, `docs/python.md`, not published).

## 0.1.0 (not yet published)

Not yet published. The owner does the first publish. `publish` remains `false`.

- Pauli strings and Clifford tableaux of qubits on caller storage: no dependency, no floating point, no
  allocation, no unsafe code. Shared API: `Error`, `Phase`, `Letter`, `Pauli`, `Tableau`, `Gate`.
- Functions of release 0.1: `apply_gate`, `apply_circuit`, `conjugate`, `compose`, `inverse`, `words`,
  `weight`, `support`, `product`, `commutes`, `symplectic_inner_product`, `random_clifford`, `apply_h`,
  `apply_s`, `apply_s_dag`, `apply_x`, `apply_y`, `apply_z`, `synthesis_bound`, `synthesize`,
  `tableau_bits_len`, `tableau_signs_len`, `is_symplectic`, `parse_tableau`, `write_tableau`,
  `parse_pauli`, `write_pauli`, `apply_cx`, `apply_cz`, `apply_swap`.
- Validation report `docs/validation-report.json`: for each function, the fixture file, the fixture rows
  and the error rows (`random_clifford` records uniformity samples; `synthesize` also records max gate
  counts). The gate compares that file with the output of `examples/validation_report.rs`.
- Fixtures come from numpy matrices, exact sympy values and a GF(2) model. The gate checks the fixtures
  and the specs.
