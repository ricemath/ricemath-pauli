# Platforms

## Release CI: how to run

The workflow `.github/workflows/release-ci.yml` (name `release-ci`) checks a release on platforms that
the local boxes cannot run. The local gate `tools/gate.sh` stays the check of every change.

**Triggers.** The workflow runs only on a pushed version tag `v*`, or on a start by hand. It never runs on
a branch push or on a pull request. To start it by hand, use the Actions page of the repository, or run:

```sh
gh workflow run release-ci.yml --ref <branch>
```

**Jobs and runners.**

- `gate` on `ubuntu-latest`: runs `cargo fetch --locked`, then `tools/gate.sh`. The last line must be
  `GATE GREEN`. A gate step whose tool the runner lacks is reported as SKIPPED.
- `native` on three runners: `macos-latest` (Apple arm64), `windows-latest` (x86_64 MSVC) and
  `ubuntu-24.04-arm` (Linux aarch64). Each runs `cargo test --release --locked --workspace` and the C
  smoke test. On Windows the C smoke test is compiled with `cl`.
- `emulated` on `ubuntu-latest`: runs `cross test` of the root crate for `s390x-unknown-linux-gnu`
  (big-endian) and `riscv64gc-unknown-linux-gnu`. It uses cross-rs, which runs the tests under QEMU user
  emulation inside its Docker images.

The C smoke test builds the package `ricemath-pauli-capi` and runs `capi/tests/smoke.c`. These steps are
skipped while that file does not exist. A skipped step is not a passed C test.

**Cost.** In a private repository, the runner minutes of the macOS, Windows and arm runners count against
the account.

**Results.** The result table of each run is added to this page by hand after the run.
