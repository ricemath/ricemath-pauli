// Package paulicgo is an optional package that calls the Rust code itself through the C library of capi/.
//
// It needs cgo, a C compiler and the static library target/release/libricemath_pauli_capi.a, which
// "cargo build --release -p ricemath-pauli-capi" builds. With CGO_ENABLED=0 only this comment is built.
//
// This package is for tests in a clone of this repository. First run
// "cargo build --release -p ricemath-pauli-capi" at the repository root.
// Then run "go test -tags ricemath_capi ./cgo/..." in go/.
// It does not work from the module cache. Without the ricemath_capi tag,
// only this package comment is built.
//
// The pure Go package pauli is the default: use this package only when the exact Rust results are needed.
//
// The package uses the types of package pauli (Pauli, Tableau, Gate and the error types) and has the names
// and signatures of these functions of pauli: Words, TableauBitsLen, TableauSignsLen, IsSymplectic, ApplyH,
// ApplyS, ApplySDag, ApplyX, ApplyY, ApplyZ, ApplyCx, ApplyCz, ApplySwap, ApplyGate, ApplyCircuit,
// Conjugate, Compose, Inverse, Product, Commutes, SymplecticInnerProduct and Weight. Words and Weight
// return 0 if the library reports an error. The status of the C library maps to the error types of pauli
// with the fields of the error record. Every call copies its slices to C memory and back on success, so
// calls are safe from many goroutines and a failed call leaves its outputs unchanged.
//
// These functions stay in the pure Go package only in this version: the constructors and accessors of
// Pauli and Tableau, Letter and SetLetter, Support, ConjugateInverse, InvertCircuit, CancelInversePairs,
// PropagatePauli, PropagatePauliBack, the other gates (ApplySqrtX and the like), the text forms, random
// sampling and synthesis.
package paulicgo
