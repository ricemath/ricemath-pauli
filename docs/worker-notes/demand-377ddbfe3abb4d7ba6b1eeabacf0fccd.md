Plan: add go/cgo (doc.go, paulicgo.go, paulicgo_test.go) over the C header, and update docs/go.md.
Wrappers copy Go slices into C memory per call (cgo pointer rules), map C error detail to pauli error types.
Tests replay sizes, gates, ops, paulis fixtures for cgo vs pure Go; 8-goroutine test; 4 benchmarks.
- Read header, errors, fixtures; now writing code. Go is at ~/.local/go/bin.
