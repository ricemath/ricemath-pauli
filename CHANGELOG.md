# Release notes

## Unreleased

- The guides list the five error kinds of the core library. They also say which functions each language binding has.
- C library `capi/`: a static and a shared library with a generated header, `capi/include/ricemath_pauli.h`. Every function works on storage that you own. It is in this repository and in no package registry. Build it from a checkout.

## Rust 0.1.2 and Python 0.1.2 (2026-12-14)

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- No change to the functions or their results.

## JavaScript 0.1.1 (2026-12-11)

- First release of the npm package `@ricemath/pauli`.
- WebAssembly module `wasm/` and JavaScript wrapper `wasm/js/pauli.js`, with all functions of the library.

## Python 0.1.1 (2026-12-11)

- First release of the PyPI package `pyrmathpauli`.
- The package folder is `python/pyrmathpauli/`. It calls the C library with `ctypes` and has an example.

## Rust 0.1.1 (2026-12-08)

- Release of the crate `ricemath-pauli` on crates.io, on the same day as 0.1.0.

## Rust 0.1.0 (2026-12-08)

- First release of the crate `ricemath-pauli` on crates.io.
- Pauli strings and Clifford tableaux of qubits, on storage that you own. The crate has no dependency, no floating point, no memory allocation and no unsafe code.
- Types: `Error`, `Phase`, `Letter`, `Pauli`, `Tableau` and `Gate`.
- Pauli strings: `words`, `weight`, `support`, `product`, `commutes`, `symplectic_inner_product`.
- Tableaux: `tableau_bits_len`, `tableau_signs_len`, `is_symplectic`, `parse_tableau`, `write_tableau`.
- Text: `parse_pauli`, `write_pauli`.
- Gates: `apply_h`, `apply_s`, `apply_s_dag`, `apply_x`, `apply_y`, `apply_z`, `apply_cx`, `apply_cz`, `apply_swap`, `apply_gate`, `apply_circuit`.
- Clifford operations: `conjugate`, `compose`, `inverse`, `synthesis_bound`, `synthesize`, `random_clifford`.
- The checked results come from numpy matrices, exact sympy values and a bit-level model. The file `docs/validation-report.json` lists them for each function.
