package pauli_test

import (
	"errors"
	"fmt"

	pauli "github.com/ricemath/ricemath-pauli-rust/go"
)

func ExampleWords() {
	// docs:start
	fmt.Printf("words for 0 bits: %d\n", pauli.Words(0))
	// docs:end

	// Output:
	// words for 0 bits: 0
}

func ExampleTableauBitsLen() {
	words, err := pauli.TableauBitsLen(1)
	if err != nil {
		panic(err)
	}
	fmt.Printf("tableau words for 1 qubit: %d\n", words)
	// Output:
	// tableau words for 1 qubit: 4
}

func ExampleRandomClifford() {
	tableau, err := pauli.TableauIdentity(1, make([]uint64, 4), make([]uint64, 1))
	if err != nil {
		panic(err)
	}
	// A fixed stream demonstrates draw order; sampling needs uniform random words.
	words := [...]uint64{1, 0, 0, 1, 0}
	at := 0
	err = pauli.RandomClifford(&tableau, func() uint64 {
		word := words[at]
		at++
		return word
	})
	if err != nil {
		panic(err)
	}
	fmt.Printf("tableau: %s\n", tableau.String())
	// Output:
	// tableau: +X,+Z
}

func ExampleParsePauli() {
	p, err := pauli.ParsePauli("X", make([]uint64, 1), make([]uint64, 1))
	if err != nil {
		panic(err)
	}
	fmt.Printf("qubits: %d, phase exponent: %d, x: %v, z: %v\n", p.N(), p.Phase().Exponent(), p.X(), p.Z())
	// Output:
	// qubits: 1, phase exponent: 0, x: [1], z: [0]
}

func Example_errors() {
	// docs:start
	_, err := pauli.TableauBitsLen(0)
	fmt.Printf("invalid input: %t\n", errors.Is(err, pauli.ErrInvalidInput))
	var detail *pauli.InvalidInputError
	if errors.As(err, &detail) {
		fmt.Printf("input: %s\nreason: %s\n", detail.Name, detail.Reason)
	}
	// docs:end

	// Output:
	// invalid input: true
	// input: n
	// reason: the number of qubits must be 1 to MAX_QUBITS
}
