package pauli

import (
	"errors"
	"testing"
)

// Given all four phases, when multiplied and conjugated, then the Rust group laws hold.
func TestPhaseGroupLaws(t *testing.T) {
	all := [...]Phase{PhaseOne, PhaseI, PhaseMinusOne, PhaseMinusI}
	for i, a := range all {
		if a.Exponent() != uint8(i) || a.Mul(a.Conj()) != PhaseOne || a.IsReal() != (i%2 == 0) {
			t.Fatalf("phase %d: exponent, conjugate or reality", i)
		}
		for j, b := range all {
			if a.Mul(b) != all[(i+j)%4] || a.Mul(b) != b.Mul(a) {
				t.Fatalf("product %d, %d", i, j)
			}
		}
	}
	var zero Phase
	if PhaseFromExponent(^uint32(0)) != PhaseMinusI || zero != PhaseOne || PhaseMinusI.add(^uint32(0)) != PhaseMinusOne {
		t.Fatal("maximum exponent, default or modular addition")
	}
}

func TestPhaseSharedChecks(t *testing.T) {
	for _, n := range []int{-1, 0, 16385} {
		want := &InvalidInputError{Name: "n", Reason: "the number of qubits must be 1 to MAX_QUBITS"}
		var got *InvalidInputError
		if !errors.As(checkQubits(n), &got) || *got != *want {
			t.Fatalf("checkQubits(%d): %v", n, got)
		}
	}
	if checkQubits(1) != nil || checkQubits(16384) != nil || checkQubit("q", 2, 3) != nil || checkSize("x", 2, 2) != nil {
		t.Fatal("valid shared check")
	}
	for _, q := range []int{-1, 3} {
		var got *InvalidInputError
		if !errors.As(checkQubit("q", q, 3), &got) || got.Name != "q" || got.Reason != "the qubit index must be less than the number of qubits" {
			t.Fatalf("checkQubit(%d): %v", q, got)
		}
	}
	var size *SizeMismatchError
	if !errors.As(checkSize("x", 2, 3), &size) || *size != (SizeMismatchError{Name: "x", Expected: 2, Found: 3}) {
		t.Fatalf("checkSize: %v", size)
	}
}
