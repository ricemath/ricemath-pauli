// Package pauli provides Pauli strings and Clifford tableaux of qubits on caller
// storage. It ports this repository's Rust crate ricemath-pauli: phases are powers
// of i modulo 4, qubit indices start at zero, and storage uses 64-bit words.
// Products, commutation, text conversion, gates, circuits, conjugation,
// composition, inverse, synthesis and uniform random Clifford generation use
// exact bits and integers.
package pauli

// Version is the version of the Rust crate ported by this package.
const Version = "0.1.1"
