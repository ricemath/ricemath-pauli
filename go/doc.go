// Package pauli provides Pauli strings and Clifford tableaux of qubits on caller
// storage. It ports this repository's Rust crate ricemath-pauli: phases are powers
// of i modulo 4, qubit indices start at zero, and storage uses 64-bit words.
// Products, commutation, text conversion, gates, circuits, conjugation,
// composition, inverse, synthesis and uniform random Clifford generation use
// exact bits and integers.
//
// The package is pure Go. It uses the standard library only. It has no cgo
// and needs no other module.
//
// # Types
//
// A [Pauli] is a Pauli string with a [Phase]. A [Tableau] stores a Clifford
// operation. A [Gate] is one step of a circuit. The caller gives the storage
// as slices of uint64, and the constructors share those slices.
//
// # Errors
//
// A function that can fail gives an error as its last result. Each error has a category that
// errors.Is tests: [ErrInvalidInput], [ErrSizeMismatch], [ErrNotSymplectic],
// [ErrParse] and [ErrBufferTooSmall]. Each category has a type that errors.As
// reads, for example [ParseError].
//
// # Examples
//
// The runnable examples in this package show each part of the interface.
// The page https://pkg.go.dev/ricemath.com/pauli lists them.
package pauli
