package pauli

import (
	"errors"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-pauli-rust/go/internal/fixture"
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

// Given oracle products, when their phase factors are combined, then the exact output sign agrees.
func TestPhaseFixtureReplay(t *testing.T) {
	table, err := fixture.Read("../tests/fixtures/paulis.tsv")
	if err != nil {
		t.Fatal(err)
	}
	count := 0
	for i, row := range table.Rows {
		if row[table.Col("function")] != "product" || row[table.Col("o")] == "ERROR" {
			continue
		}
		a, ka := phaseText(row[table.Col("a")])
		b, kb := phaseText(row[table.Col("b")])
		_, want := phaseText(row[table.Col("o")])
		got := ka.Mul(kb)
		for j := range a {
			ax, az := phaseBits(a[j])
			bx, bz := phaseBits(b[j])
			// D4: Y=iXZ and ZX=-XZ determine the local product phase.
			d := ax*az + bx*bz + 2*az*bx - (ax^bx)*(az^bz)
			got = got.add(d + 4)
		}
		if got != want {
			t.Fatalf("product row %d: phase %d, want %d", i, got, want)
		}
		count++
	}
	if count == 0 {
		t.Fatal("no products replayed")
	}
	t.Logf("replay paulis.tsv product phases: %d rows, 0 failed", count)
}

func phaseText(text string) (string, Phase) {
	for k, sign := range []string{"+", "+i", "-", "-i"} {
		if strings.HasPrefix(text, sign) && !strings.HasPrefix(text[len(sign):], "i") {
			return text[len(sign):], PhaseFromExponent(uint32(k))
		}
	}
	panic("invalid fixture sign")
}

func phaseBits(letter byte) (uint32, uint32) {
	switch letter {
	case 'I':
		return 0, 0
	case 'X':
		return 1, 0
	case 'Y':
		return 1, 1
	case 'Z':
		return 0, 1
	default:
		panic("invalid fixture letter")
	}
}
