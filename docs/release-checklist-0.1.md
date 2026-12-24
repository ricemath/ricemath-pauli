# Release checklist 0.1

The owner publishes release 0.1. This file does not publish, and it does not make a tag.
`publish = false` stays in `Cargo.toml` until the owner removes it.

The fixture files under `tests/fixtures/` are about 3.3 MB (3,391,216 bytes). The owner decides whether
the package holds them.

## Owner steps

1. Remove `publish = false` from `Cargo.toml`.
2. Run `tools/gate.sh`. The last line must be `GATE GREEN`.
3. Run `cargo package --offline --locked --list`.
4. Run `cargo publish --dry-run`.
5. Run `cargo publish`.
6. Tag `v0.1.0`.

## Package file list

This list is the output of `cargo package --offline --locked --list --allow-dirty` on this tree.
Each line is one file cargo would put in the package. `.cargo_vcs_info.json` and `Cargo.toml.orig` are
files cargo adds when it builds the package. They are not files of the repository.

- `.cargo_vcs_info.json`
- `.gitignore`
- `AGENTS.md`
- `CHANGELOG.md`
- `CITATION.cff`
- `CLAUDE.md`
- `Cargo.lock`
- `Cargo.toml`
- `Cargo.toml.orig`
- `LICENSE-APACHE`
- `LICENSE-MIT`
- `NOTICE`
- `PLAN.md`
- `PROVENANCE.md`
- `README.md`
- `deny.toml`
- `docs/release-checklist-0.1.md`
- `docs/validation-report.json`
- `docs/worker-notes/demand-bcf36c840340425eba5fc2f0831b0e70.md`
- `examples/validation_report.rs`
- `rust-toolchain.toml`
- `spec/circuit.yaml`
- `spec/compose.yaml`
- `spec/inverse.yaml`
- `spec/pauli_basics.yaml`
- `spec/pauli_product.yaml`
- `spec/pauli_text.yaml`
- `spec/random_clifford.yaml`
- `spec/single_qubit_gates.yaml`
- `spec/synthesis.yaml`
- `spec/tableau_basics.yaml`
- `spec/tableau_text.yaml`
- `spec/two_qubit_gates.yaml`
- `src/circuit.rs`
- `src/compose.rs`
- `src/error.rs`
- `src/gate.rs`
- `src/inverse.rs`
- `src/lib.rs`
- `src/pauli.rs`
- `src/phase.rs`
- `src/random.rs`
- `src/single.rs`
- `src/synthesis.rs`
- `src/tableau.rs`
- `src/tableau_text.rs`
- `src/text.rs`
- `src/two.rs`
- `tests/circuit.rs`
- `tests/common/mod.rs`
- `tests/compose.rs`
- `tests/fixtures/MANIFEST`
- `tests/fixtures/gates.tsv`
- `tests/fixtures/ops.tsv`
- `tests/fixtures/paulis.tsv`
- `tests/fixtures/sizes.tsv`
- `tests/fixtures/tableaux.tsv`
- `tests/fixtures/text.tsv`
- `tests/fixtures.rs`
- `tests/inverse.rs`
- `tests/pauli.rs`
- `tests/random.rs`
- `tests/replay_guard.rs`
- `tests/single.rs`
- `tests/synthesis.rs`
- `tests/tableau.rs`
- `tests/tableau_text.rs`
- `tests/text.rs`
- `tests/two.rs`
- `tools/check_fixtures.py`
- `tools/check_specs.py`
- `tools/gate.sh`
- `tools/oracle/README.md`
- `tools/oracle/dense.py`
- `tools/oracle/gen_fixtures.py`
- `tools/oracle/model.py`

`tests/fixtures/` is in the package. The list names `tests/fixtures/MANIFEST` and the six fixture files
`gates.tsv`, `ops.tsv`, `paulis.tsv`, `sizes.tsv`, `tableaux.tsv` and `text.tsv`.

`tools/` is in the package. The list names `tools/gate.sh`, `tools/check_fixtures.py`,
`tools/check_specs.py` and the four files under `tools/oracle/`.

The fixture files are about 3.3 MB. They are in this list. The owner decides whether the published package
keeps them.

## crates.io package

The `include` key of `Cargo.toml` sets the package; the section "Package file list" above shows the list
before that key. The gate step `crates.io package: file list and size` prints:

    crates.io package: 98 files, archive 852885 bytes

Extra paths in `include` (outside `src/`, `tests/`, `examples/` and the release files), each with the test
that reads it:

- `PLAN.md`, `go/cgo/paulicgo.go`, `capi/include/ricemath_pauli.h`, `docs/c-api.md`, `docs/go.md`,
  `docs/python.md`, `docs/wasm.md`, `docs/sverif/report.md`, `docs/sverif/dod.md`,
  `docs/sverif/followups.md`, `docs/mutants/core-phase.md`, `python/ricemath_pauli/_functions.py`,
  `tools/sverif/generated/surface_matrix.tsv`: `tests/sverif.rs` (`include_str!` or a file read).
- `docs/guide/**`: `tests/doc_examples.rs` (`include_str!` of each page, `read_dir` and `docs/guide/index.md`).
- `tools/lint/check_fn_docs.py`: `tests/fn_docs.rs` (runs it with `python3 -I`).
- `tools/lint/check_lints.py`, `tools/lint/baseline.txt`: `tests/lint_unsafe_members.rs`.

Owner steps for trusted publishing, after the first publish by hand:

1. crates.io, crate `ricemath-pauli`, Settings, Trusted Publishing: add GitHub repository
   `ricemath/ricemath-pauli-rust`, workflow `release.yml`, environment `crates-io`.
2. GitHub, repository settings, Environments: add the environment `crates-io` with required reviewers.
3. A later version: set `version` in `Cargo.toml`, merge, push the tag `v<version>`. The workflow
   `release.yml` runs `cargo test --workspace --locked --release` and `cargo package --locked`, checks the tag against the version, and publishes by trusted publishing (OpenID Connect, short-lived token, no stored secret). Its check job does not run `tools/gate.sh`.

Proof in a copy of the packed folder (step 7 of the row): not run in this row. The session that wrote this
section had no approval to run `cargo package --allow-dirty --offline` or `cargo test --offline` outside
`tools/gate.sh`. Last line of `cargo package --allow-dirty --offline`: not recorded. Last line of
`cargo test --offline` in a copy of `package/ricemath-pauli-0.1.0/` outside the repository: not recorded.
Risk to check first: `capi/` holds its own `Cargo.toml`, and cargo leaves a folder with a `Cargo.toml` out
of a package; then `capi/include/ricemath_pauli.h` is not packed and `tests/sverif.rs` does not compile in
the copy.

## Still open

These points are the section "Not measured or not done in the seed" of `PLAN.md`. They are still open.

- No comparison with Stim, Qiskit or another stabilizer package (not installed, nothing downloaded).
- The method of D9 is checked by the generator (route M) on every valid tableau up to 65 qubits; the tableaux
  of 129 qubits are not synthesized by the generator (time). The Rust rows check the rebuild on all rows.
- Speed is not measured. `is_symplectic` and `Tableau::new` cost `O(n^2 words(n))`; a caller with a known
  valid tableau pays this once.
- The no_std build for `thumbv7em-none-eabihf` is a SKIPPED line in the gate when the target is not
  installed. `cargo test --no-default-features` runs the no_std mode on the host.
- The MSRV (1.85) is declared and kept by clippy's `incompatible_msrv` lint; no 1.85 toolchain build.
- No CI workflow file: adding one is an owner step.
