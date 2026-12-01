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
`PACKAGE_FILE_LIST`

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
