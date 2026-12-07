package pauli

import (
	"errors"
	"strconv"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-pauli-rust/go/internal/fixture"
)

func fixtureGate(t *testing.T, text string) Gate {
	t.Helper()
	fields := strings.Fields(text)
	q := func(i int) int {
		v, err := strconv.Atoi(fields[i])
		if err != nil {
			t.Fatal(err)
		}
		return v
	}
	single := map[string]func(int) Gate{"H": NewH, "S": NewS, "SDG": NewSDag, "X": NewX, "Y": NewY, "Z": NewZ}
	if makeGate, ok := single[fields[0]]; ok {
		return makeGate(q(1))
	}
	pair := map[string]func(int, int) Gate{"CX": NewCX, "CZ": NewCZ, "SWAP": NewSwap}
	makeGate, ok := pair[fields[0]]
	if !ok {
		t.Fatalf("unknown fixture gate %q", text)
	}
	return makeGate(q(1), q(2))
}

// Given the gate oracle, when constructed and checked, then every row has its expected validity.
func TestGateFixtureReplay(t *testing.T) {
	table, err := fixture.Read("../tests/fixtures/gates.tsv")
	if err != nil {
		t.Fatal(err)
	}
	errorsSeen := 0
	for i, row := range table.Rows {
		g := fixtureGate(t, row[table.Col("gate")])
		n := len(strings.Split(row[table.Col("tableau")], ",")) / 2
		err := g.Check(n)
		wantError := row[table.Col("o")] == "ERROR"
		if (err != nil) != wantError || (err != nil && !errors.Is(err, ErrInvalidInput)) {
			t.Fatalf("row %d: %v, expected error %v", i, err, wantError)
		}
		if wantError {
			errorsSeen++
		}
		if g.Inverse().Inverse() != g {
			t.Fatalf("row %d: inverse changed indices", i)
		}
	}
	if len(table.Rows) != 21476 || errorsSeen == 0 {
		t.Fatal("incomplete replay")
	}
	t.Logf("replay gates.tsv: %d rows, %d error rows, 0 failed", len(table.Rows), errorsSeen)
}

func TestGateChecksAndInverse(t *testing.T) {
	cases := []struct {
		gate   Gate
		n      int
		reason string
	}{
		{NewH(2), 3, ""},
		{NewH(3), 3, "the qubit index must be less than the number of qubits"},
		{NewSwap(0, 2), 3, ""},
		{NewCZ(0, 3), 3, "the qubit index must be less than the number of qubits"},
		{NewCX(3, 0), 3, "the qubit index must be less than the number of qubits"},
		{NewCX(1, 1), 3, "the two qubits of a two-qubit gate must differ"},
		{NewCZ(3, 3), 3, "the qubit index must be less than the number of qubits"},
		{NewH(-1), 3, "the qubit index must be less than the number of qubits"},
		{NewS(0), 0, "the qubit index must be less than the number of qubits"},
		{NewX(16384), 16385, ""},
		{NewCX(0, -1), 3, "the qubit index must be less than the number of qubits"},
		{NewSwap(0, 0), 3, "the two qubits of a two-qubit gate must differ"},
		{Gate{Kind: GateKind(255)}, 3, "unknown gate kind"},
	}
	for _, tc := range cases {
		err := tc.gate.Check(tc.n)
		if tc.reason == "" {
			if err != nil {
				t.Fatal(err)
			}
			continue
		}
		var got *InvalidInputError
		if !errors.As(err, &got) || got.Name != "gate" || got.Reason != tc.reason {
			t.Fatalf("%+v: %v", tc, err)
		}
	}
	if NewSDag(4).Inverse() != NewS(4) || NewS(4).Inverse() != NewSDag(4) || NewCX(0, 1).Inverse() != NewCX(0, 1) || NewY(0).Inverse() != NewY(0) {
		t.Fatal("inverse")
	}
	for i, g := range []Gate{NewH(2), NewS(2), NewSDag(2), NewX(2), NewY(2), NewZ(2), NewCX(2, 1), NewCZ(2, 1), NewSwap(2, 1)} {
		if g.Kind != GateKind(i) || g.A != 2 || (i >= 6 && g.B != 1) {
			t.Fatalf("constructor %d: %+v", i, g)
		}
	}
}
