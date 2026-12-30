# Release notes

## Unreleased

<!-- parts -->
- GitHub CI gate runs with corrected tool versions in its shared image.

- C#: the NuGet workflow `.github/workflows/nuget.yml` builds and tests the package `RiceMath.Pauli` and uploads it as the artifact `nuget-package`; it publishes nothing. The upload is done by `ricemath/ricemath-publish`. The package is not on nuget.org yet.
- Kotlin, PHP, Swift and Visual Basic each have a page. Each package is in preparation. A Kotlin program can call the Java classes now, a PHP or Swift program can call the C library now, and a Visual Basic program can call the C# assembly now.
- C library: the shared library names itself by its file name (`libricemath_pauli_capi.so` on Linux, `@rpath/libricemath_pauli_capi.dylib` on macOS), so a program finds it where it is installed, not in the build folder of the release machine.
- The gate and the platform runs test the unpacked crate package (`cargo test` there, with no python3, node or git); tests of the repository itself are left out of the package (`tests/sverif_repo.rs`, `tests/doc_links_repo.rs` and others) and still run in `tools/gate.sh`.
- MATLAB and Octave have `conjugate`, `inverse` and `parse_pauli`, and replay the 500-row cross-surface matrix with tolerance 0 (`matlab/tests/test_surface_matrix.m`).
- GitHub CI `gate` runs for pushes only to `main`, `dev-*` and `release/**` and for tags, and for pull requests; task branches are gated on our own computers before the merge.
- Excel XLL and COBOL have the stabilizer state functions (`expectation`, `measure_pauli`, `measure_z`, `reset_z`, `stabilizer_canonical_form`, `states_equal`) and the element functions `set_letter`, `tableau_identity`, `tableau_row`, with a new test `tests/xll_cobol_coverage.rs` that reads the C header.
- R, Perl, MATLAB and Octave have the stabilizer state functions (`measure_z`, `measure_pauli`, `expectation`, `reset_z`, `stabilizer_canonical_form`, `states_equal`; Perl and MATLAB also `zero_state`), MATLAB and Octave also have the 13 gates `apply_cy`, `apply_iswap`, `apply_sqrt_x` and the rest. Each folder has a test that reads the C header. MATLAB and Octave also have `letter`, `set_letter`, `parse_pauli_sparse`, `parse_pauli_reversed`, `write_pauli_sparse` and `write_pauli_reversed`; the dense `parse_pauli`, `write_pauli`, `parse_tableau` and `write_tableau` stay open there, with reasons on the MATLAB page.
- MATLAB and Octave have 10 more functions: `apply_cx`, `apply_cz`, `commutes`, `compose`, `parse_tableau`, `product`, `symplectic_inner_product`, `tableau_identity`, `weight` and `write_tableau`. They match the shared fixtures; `matlab/tests/test_tableau.m` reads the C header and names each missing function.
- Go (native port), JavaScript and WebAssembly (`zeroState`, `measureZ`, `measurePauli`, `expectation`, `resetZ`, `stabilizerCanonicalForm`, `statesEqual` and helpers) and the Excel Office add-in (`ZERO_STATE`, `MEASURE_Z` and nine more) have the stabilizer state and measurement functions. Ada has no folder in this repository.
- Python: a source package (job `sdist` of `wheels.yml`, no built C library inside) and wheels for free-threaded Python 3.14t (job `freethreaded`); neither goes to PyPI yet.
- Excel add-in: new functions `RANDOM_CLIFFORD`, `RANDOM_PAULI` and `RANDOM_PAULI_NONIDENTITY`. They take the qubit count `n` and draw from the random source of the browser.
- C library, Python (ctypes), C#, Java and Fortran have the stabilizer state and measurement functions (`rm_pauli_zero_state`, `rm_pauli_measure_z`, `rm_pauli_measure_pauli`, `rm_pauli_expectation`, `rm_pauli_reset_z`, `rm_pauli_stabilizer_canonical_form`, `rm_pauli_states_equal` and helpers).
- C archives: a new archive for Windows on ARM64, and archives for x86-64-v3 and x86-64-v4 on Linux and Windows. The normal archives stay baseline.
- New module `ricemath_pauli::state` (Rust only): stabilizer states, measurement of Z and of Hermitian Pauli strings, expectation, reset, canonical form and equality, on caller storage.
- Fortran and COBOL have user pages (`fortran/README.md`, `cobol/README.md`). The gate builds and runs their tests. COBOL has `conjugate_inverse`; no function of the C library is missing in these two folders.
- The guides list the five error kinds of the core library. They also say which functions each language binding has.
- C library `capi/`: a static and a shared library with a generated header, `capi/include/ricemath_pauli.h`. Every function works on storage that you own. It is in this repository and in no package registry. Build it from a checkout.

- Removed the scratch folder `scratch-cpan/` that a task run had left in the repository. `tools/gate.sh` now fails when a tracked path at the root starts with `scratch-` or is `msg.tmp/`.

## Rust 0.1.2 and Python 0.1.2 (2026-12-14)

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- No change to the functions or their results.
- JavaScript and TypeScript (npm) 0.1.2: 2026-12-17
- Go 0.1.2: 2026-12-15
- C library archives 0.1.2: 2026-12-17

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
