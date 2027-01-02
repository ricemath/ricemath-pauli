# AGENTS.md: rules for every agent and person working in this repository

`CLAUDE.md` points here. Read `PLAN.md` first (scope, design points D1 to D11, rows).

## 1. Sources (provenance)

1. Read only the sources in `PROVENANCE.md` (today: numpy and sympy for the oracle; no text source was read
   for the formulas). To add a source: check its licence, then add a row to `PROVENANCE.md` first.
2. **Source denylist. Do not read, download, run or copy:** Numerical Recipes (any edition, book code or
   text), GSL and any other GPL or LGPL code. Owner decision of 2026-12-25. Use only public academic papers, government publications, and open source works whose licence fits MIT OR Apache-2.0. Do not read or use a paid standard (ISO, IEC, ASTM and others), a draft or a copy of one, or code with a licence that conflicts with MIT or Apache-2.0. Trace each formula and number to a source that was read; a number from memory is not a source. A free paper gives us the formula, not the right to copy its text, tables or figures.
3. No upstream code is ported. Write the Rust code new from the mathematical definition in the spec and the
   method in the stub module doc. The plan names Stim (Apache-2.0) as a reference: no Stim code was read or
   copied for the seed, and a row does not write Stim code (or code of another stabilizer package) from
   memory. numpy and sympy are reference value sources only.
4. No dependency (design point D1). The library may also depend on the shared number crate (alias `num_core`), the checked copy in vendor/generated/num-core/. No other dependency, no dev-dependency and no other ricemath crate without the
   owner's approval.
5. Code and comments name no build box, no person other than the copyright holder and the authors of cited
   sources, and no development branch.

## 2. Fixture rule

1. Fixtures (`tests/fixtures/`) are made by `tools/oracle/gen_fixtures.py` from `tools/oracle/model.py` and
   `tools/oracle/dense.py`. Never type a fixture value.
2. Rows may not change `tests/fixtures/`, `tools/` or `tests/common/`. If a fixture row looks wrong, report it
   in the commit message as `PLAN.md` ("Fixture rule for the rows") says. Do not "fix" the fixture to make a
   test pass.
3. `tests/fixtures/MANIFEST` holds the sha256 of each fixture file and of the generator sources.
   `tools/check_fixtures.py` (standard library, in the gate) finds a hand edit.
4. A validation route must not call the code under test. Route O (numpy matrices), route S (sympy) and route
   M (the GF(2) model of the generator) share no code with the crate. Route P is defined in the helpers of
   `tests/common/` and in the test files.
5. The fixture header names the generator, its version, the Python, numpy and sympy versions and the date.
   The values are exact: a test compares text forms, with no tolerance.
6. The generator needs numpy and sympy. The gate does not run it and needs none of them.

## 3. One file set per row

1. A function row edits only its own module file (`src/<module>.rs`), creates its own test file
   (`tests/<module>.rs`) and edits its own spec file (`spec/<name>.yaml`). It adds nothing to `src/lib.rs`,
   `src/error.rs`, `src/phase.rs`, `src/pauli.rs`, `src/tableau.rs`, `src/gate.rs`, `tests/common/`, `tools/`,
   `README.md`, `PLAN.md` or `Cargo.toml`. It may call the crate-internal helpers of those files.
2. The stub module doc gives the signatures and the method to write. Keep them exactly.
3. When the functions of a spec exist, set `status: implemented` in it. `tools/check_specs.py` checks this.
4. A row adds at most 800 lines outside `tests/fixtures/` and at most 3 new files. No `unsafe`, no new
   `allow` of a lint, no `todo!()`, no `unimplemented!()`, no allocation in `src/`. Exception: the crates `capi/` (the C library) and `wasm/` (the WebAssembly module) use `unsafe` only at the C boundary and the WebAssembly boundary, each time with a `// SAFETY:` comment; the core crate keeps `#![forbid(unsafe_code)]`.
5. A row puts each new file in a folder (`src/`, `tests/`, `spec/`, `docs/`, `examples/`). A new file in
   the repository root is not saved by the factory. Every root file of release 0.1 is in the seed.
6. A file that `tools/gate.sh` compares (for example `docs/validation-report.json`) is committed by the
   row that makes it.
7. Start with the failing test. A new test must fail without the code of its row.
8. Unit tests inside `src/` also run in the no_std mode: they use `core` only (no `vec!`, no `String`, no
   `format!`) unless they are under `#[cfg(feature = "std")]`. Test files in `tests/` may use `std`.

## 4. Citation rule

1. A citation has a source, a locator and a `read` value: `direct` (the author of the spec read it), `via`
   (taken from another source, named in `via`) or `none` (no source text was read).
2. Never write an equation number, page, section, DOI or locator that you did not read. A missing locator is
   written `missing`. In the seed every citation is `read: none`: Aaronson and Gottesman (2004), Bravyi and
   Maslov (2021), Koenig and Smolin (2014) and Stim were not read.

## 5. Quality rules

1. Rust API Guidelines, `rustfmt`, `clippy` with warnings as errors, standard names and layout.
2. The crate is `no_std` without the default feature `std`. It allocates nothing. It has no floating point.
3. Every public function has a spec in `spec/` with the routes O, S and P, all three tested through
   `tests/common/` and the test file of the spec.
4. `tools/gate.sh` must end with the line `GATE GREEN` before you hand work in. It runs cargo `--offline
   --locked` and needs only cargo and python3 (standard library).
5. Keep builds small and CPU-limited: `nice -n 10`, `-j 2` (the gate does this). Run no other project's
   tests.
6. Do not publish, push, or create remote repositories. The owner does the first publish.
7. The Go module `go/` ports the public API with the Go standard library only (no `require`, no `go.sum`); Go rows edit only `go/` (the document row also `docs/go.md` and `README.md`), may add up to 6 new files, keep the Go steps of `tools/gate.sh` green, write a lint exception only as `//nolint:<linter> // reason`, and write `T(x*y) + z` where a product feeds a sum.
8. The Perl dist `perl/` (Math::RiceMath::Pauli) binds the C library with FFI::Platypus (its only runtime dependency; tests use Test2::V0); Perl rows edit only `perl/` (the document row also `docs/perl.md` and `README.md`), add at most 6 new files, keep the Perl steps of `tools/gate.sh` green, and write a lint exception only as `## no critic (Policy::Name) -- reason`.
9. The MATLAB/Octave functions (`ricemath.pauli`) call the C library through one MEX gateway; `tools/matlab/gen_mex.py` writes `matlab/generated/` (never edit it by hand; a row that changes the C header reruns it); MATLAB rows edit only `matlab/` and that generator (the document row also `docs/matlab.md` and `README.md`), add at most 6 new files, keep the MATLAB steps of `tools/gate.sh` green, and write a lint exception only as `%| pragma Justify(mh_metric, "<metric>", "<reason>");` or `% mh:ignore_style -- <reason>`.
10. The Excel add-in `excel/` holds Office.js custom functions over the wasm wrapper (erasable TypeScript, no runtime dependency, namespace `PAULI`); Excel rows edit only `excel/` (the document row also `docs/excel.md` and `README.md`), add at most 6 new files, keep every file prettier clean and the Excel steps of `tools/gate.sh` green, never run `npm install` in the gate, and write a lint exception only as `// eslint-disable-next-line <rule> -- <reason>`.
11. The XLL `excel-xll/` is C over the static library of `capi/` with its own Excel C API declarations (`excel-xll/src/xll_abi.h`); never add, read or copy a Microsoft SDK file; XLL rows edit only `excel-xll/` (the document row also `docs/excel-xll.md` and `README.md`), add at most 6 new files, keep the XLL steps of `tools/gate.sh` green, and write a lint exception only as `// NOLINT(<check>): <reason>` or `// cppcheck-suppress <id> ; <reason>`.
12. The folders `kotlin/`, `php/`, `swift/` and `vb/` each have their package, their tests, their page and their own `gate.sh`. A task of one language changes only its folder and its generator in `tools/`.

## 5b. Register rule

1. A new public function comes with its entry in `docs/bibliography/functions.toml` and its section in
   `docs/methods/<module>.md`. The form is in `docs/bibliography/README.md`; `tools/bibliography.py --check`
   (in the gate) fails without them.
2. A function whose only named source is a paid standard stays in `docs/missing-citations.txt` with the
   reason "only a paid standard; closed by the owner's decision of 2026-12-25".

## 6. Where things are

| Path | Content |
|---|---|
| `PLAN.md` | Scope, design points, routes, rows, later work |
| `src/error.rs`, `src/phase.rs`, `src/gate.rs` | The error type and its checks, the phase, the gate type (seed; rows do not edit) |
| `src/pauli.rs` | The Pauli string type and the seed functions, with the crate-internal `mul_words_assign`, `symplectic_words`, `padding_clear` (seed) |
| `src/tableau.rs` | The tableau type, the storage sizes, the symplectic check, with the crate-internal `row_mut`, `sign`, `set_sign`, `storage_mut`, `reset` (seed) |
| `src/<module>.rs` | One module per row; the stub doc names its row, signatures and method |
| `tests/common/` | Fixture reader, text parser and writer of the tests, replay helper (seed; rows do not edit) |
| `tests/fixtures/` | Generated reference values and their MANIFEST |
| `tools/oracle/` | The GF(2) model, the numpy and sympy routes and the fixture generator |
| `spec/` | One spec per function group |
| `docs/` | Generated reports (made by rows) |

## C library error details

- Each C function that can fail takes `detail: *mut RmPauliErrorDetail` as its last argument; null is allowed and means no details.
- `rm_pauli_error_kind`, `rm_pauli_error_kind_name` and `rm_pauli_version` cannot fail and have no `detail`.
- Private helpers return `Result<(), Fault>`; only `finish` touches `detail`.
- Order in an export: null checks, conversions, core call, outputs on success, `finish` (one write of the whole struct, all zero on success), return.
- The code gives the C argument; `field` gives the core input name; `reason` is a fixed text.
- The library keeps no state between calls: no `thread_local`, `static mut`, lock or stored error.

## One file for each writer

`tools/language_gaps/LANGUAGE.txt`: change only the file of your language, with
`python3 -I tools/check_language_functions.py --write`. After a merge conflict in
`tools/language_gaps.txt` or in this folder: take the version of the base (when the base does not
have the file, `git rm` it), then run the same command. Never join both sides: this brings back
lines of finished functions.

Many tasks run side by side, and two tasks never write the same file. The folder NAME.d/ makes the file NAME.EXT:
`python3 -I tools/parts.py --write` joins `_frame.EXT` and the parts. Run it before you read a joined file or run a tool alone.
Never commit a joined file and never change a `_frame` file: write your own part. WRITER is the name of your module or language;
a later task for the same module uses the last part of its own task name. A part that says the same key as the frame replaces it.

A Rust test that reads a joined file gets the text at run time from `python3 -I tools/parts.py --show NAME` (std::process::Command, current_dir CARGO_MANIFEST_DIR); it uses no `include_str!` and no read_to_string of a joined file, so `cargo test --offline` passes in a fresh clone where `tools/parts.py --write` never ran. A test that reads files outside of the package gets a line `"!/tests/NAME.rs"` in `include` of Cargo.toml when it cannot pass in the package.

| For | Your file |
|---|---|
| a source that was read | `PROVENANCE.d/WRITER.KEY.md` (one table row) and `docs/bibliography/works.d/WRITER.KEY.toml` |
| a remark on the sources | `PROVENANCE.d/WRITER.md` |
| the change log | `CHANGELOG.d/WRITER.md` (lines that start with `- `) |
| the register of the functions | `docs/bibliography/functions.d/WRITER.toml` |
| a function with no source | `docs/missing-citations.d/WRITER.txt` (`name<TAB>reason`; `-name` removes a line of another file) |
| lint exceptions | `tools/lint/baseline.d/WRITER.txt` (`PATH COUNT`; `-PATH` removes a line) |
| a gate step | `tools/gate.d/NN-WRITER.sh` |
| the rules of a language folder | `AGENTS.md` in that folder |

A function cites only works of its own WRITER, of `seed` or of the frame. When another module has the source already, write your
own file with the same KEY; the join keeps one. src/lib.rs, Cargo.toml, Cargo.lock, README.md, the pages in docs/ and this file have no part: only a
task whose text names the file changes it, and two such tasks never run at the same time. A task for a new module needs a task
before it that adds the empty module to src/lib.rs.
After a merge of the base that stops in a joined file or in a `_frame` file: take the side of the base (a joined file is not in
git), and put the lines that your branch added into your own part. In src/MODULE.rs of your module take the side of your branch.

## Number forms

Each public function with real numbers has the forms `name` (`f64`), `name_f32`, `name_u` (measured numbers) and `name_ratio` (integers of 32 and 64 bits and exact ratios). `tools/gen_number_forms.py --write MODULE` writes `name_f32` and `name_ratio` to src/generated/ and the list to docs/number-forms/MODULE.tsv. Edit only the columns formula, example and reason of that list. Never edit a generated file. When you change a public function, run `--write` for its module, then `--join` when docs/number-forms.tsv exists.
In the files of tools/exact_scope.txt an exact number is a fraction of two integers, never rounded decimal text; `tools/check_exact_numbers.py` stops the gate on each other decimal literal.
A task that adds a source file with new functions adds its path to tools/exact_scope.txt.

`tools/random_check.py` draws fresh scalar C inputs in the gate; replay a finding with `RICEMATH_RANDOM_SEED` (see `docs/random-input-check.md`).

`python3 -I tools/random_check.py --reference` compares the Rust result on new random inputs with a 50 digit mpmath result (mpmath 1.3.0; without it the line `MISSING TOOL: mpmath (version 1.3.0)` and exit 1). The list is `tools/random_reference.d/PROGRAM.tsv`; a function with no independent calculation has a line `none` and a reason. An open fault goes to `tools/random_inputs.d/findings.tsv` only after the reference is proved right; never a larger limit.
