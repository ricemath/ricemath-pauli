# Contribute to the Go package

## The Go code is a port

The behaviour comes from the Rust crate and from `spec/` in this repository. A change starts there. Then the Go code follows.

## Test

- In `go/`, run `go test ./...`.
- In the repository root, run `tools/gate.sh`. It checks everything. The last line must be `GATE GREEN`.

## Format and lint

`tools/gate.sh` checks formatting with `gofumpt -l go` and `goimports -l go` from the repository root. Both commands must print nothing. It runs `go vet`, `staticcheck` and `golangci-lint` with the `ricemath_capi` build tag. The rules of `golangci-lint` are in [.golangci.yml](.golangci.yml).

The module has no `require` line and no `go.sum`. Use the standard library only.

## Fixtures

The files in `go/testdata/fixtures` are copies of `tests/fixtures`. The gate checks that they are the same. Do not edit them by hand.

## Problems

Report problems at https://github.com/ricemath/ricemath-pauli/issues.
