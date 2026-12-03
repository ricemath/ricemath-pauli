package pauli

import (
	"errors"
	"slices"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-pauli-rust/go/internal/fixture"
)

func TestApplyGateReplay(t *testing.T) {
	r := replay(t.Errorf, "gates.tsv", all, "o", func(r replayRow) (string, error) {
		tab := parsedTableau(r.get("tableau"))
		err := ApplyGate(&tab, parseGate(t, r.get("gate")))
		return tab.String(), err
	})
	t.Logf("gates: %+v", r)
	check(t, r.Rows == 10256 && r.ErrorRows == 8, r)
}

func TestApplyCircuitReplayAndOrder(t *testing.T) {
	r := replay(t.Errorf, "tableaux.tsv", func(r replayRow) bool { return strings.HasPrefix(r.get("id"), "c") }, "tableau", func(r replayRow) (string, error) {
		n := mustInt(r.get("n"))
		a, b := identityTableau(n), identityTableau(n)
		gates := parseCircuit(t, r.get("circuit"))
		err := ApplyCircuit(&a, gates)
		for _, g := range gates {
			check(t, ApplyGate(&b, g) == nil, g)
		}
		check(t, a.String() == b.String(), r.get("id"))
		return a.String(), err
	})
	t.Logf("tableaux: %+v", r)
	check(t, r.Rows == 12112 && r.ErrorRows == 0, r)
}

func TestApplyGateAndApplyCircuitErrors(t *testing.T) {
	for _, n := range []int{1, 2, 64, 65, 129} {
		tab := identityTableau(n)
		before := tab.String()
		for _, gates := range [][]Gate{{NewH(n)}, {NewH(0), NewS(0), NewH(n)}, {NewCX(0, 0), NewH(n)}} {
			var invalid *InvalidInputError
			err := ApplyCircuit(&tab, gates)
			check(t, errors.As(err, &invalid) && invalid.Name == "gate", err)
			check(t, tab.String() == before, n)
		}
		requireError(t, ApplyGate(&tab, NewH(n)), &InvalidInputError{"q", "the qubit index must be less than the number of qubits"})
		check(t, tab.String() == before, n)
		check(t, ApplyCircuit(&tab, nil) == nil, n)
		check(t, ApplyGate(&tab, NewH(0)) == nil, n)
		before = tab.String()
		check(t, ApplyCircuit(&tab, nil) == nil && tab.String() == before, n)
	}
}

func TestInvertCircuitCancelInversePairsReplay(t *testing.T) {
	table := must(fixture.Read("../tests/data/circuit_ops.tsv"))
	report := replayReport{}
	for _, f := range table.Rows {
		report.Rows++
		n := mustInt(f[1])
		gates := parseCircuit(t, f[2])
		before := slices.Clone(gates)
		out := make([]Gate, len(gates))
		for i := range out {
			out[i] = NewZ(0)
		}
		saved := slices.Clone(out)
		var err error
		var got []Gate
		if f[0] == "invert_circuit" {
			err = InvertCircuit(n, gates, out)
			got = out
		} else {
			var m int
			m, err = CancelInversePairs(n, gates)
			got = gates[:m]
		}
		if f[3] == "ERROR" {
			report.ErrorRows++
			var want error
			for _, g := range before {
				if want = g.Check(n); want != nil {
					break
				}
			}
			check(t, err != nil && err.Error() == want.Error(), f)
			check(t, slices.Equal(gates, before) && slices.Equal(out, saved), f)
		} else {
			check(t, err == nil && slices.Equal(got, parseCircuit(t, f[3])), f, err)
		}
	}
	t.Logf("circuit_ops: %+v", report)
	check(t, report.Rows == 60, report)
}

func TestInvertCircuitValidationOrder(t *testing.T) {
	for _, size := range []int{0, 2} {
		out := make([]Gate, size)
		for i := range out {
			out[i] = NewY(0)
		}
		before := slices.Clone(out)
		requireError(t, InvertCircuit(1, []Gate{NewH(0)}, out), &SizeMismatchError{"out", 1, size})
		requireError(t, InvertCircuit(1, []Gate{NewH(1)}, out), &InvalidInputError{"gate", "the qubit index must be less than the number of qubits"})
		check(t, slices.Equal(out, before), out)
	}
	check(t, InvertCircuit(0, nil, nil) == nil, 0)
	check(t, must(CancelInversePairs(0, nil)) == 0, 0)
}

func TestCancelInversePairsRoundtripAndIdempotence(t *testing.T) {
	table := readFixture(t, "tableaux.tsv")
	count := 0
	for _, f := range table.Rows {
		r := replayRow{table, f}
		if !strings.HasPrefix(r.get("id"), "c") {
			continue
		}
		count++
		if (count-1)%97 != 0 || mustInt(r.get("n")) > 4 {
			continue
		}
		gates := parseCircuit(t, r.get("circuit"))
		tab := parsedTableau(r.get("tableau"))
		before := tab.String()
		inverse := make([]Gate, len(gates))
		check(t, InvertCircuit(tab.n, gates, inverse) == nil, r.cells)
		check(t, ApplyCircuit(&tab, gates) == nil, r.cells)
		after := tab.String()
		check(t, ApplyCircuit(&tab, inverse) == nil && tab.String() == before, r.cells)
		reduced := slices.Clone(gates)
		m := must(CancelInversePairs(tab.n, reduced))
		reduced = reduced[:m]
		once := slices.Clone(reduced)
		check(t, must(CancelInversePairs(tab.n, reduced)) == m && slices.Equal(reduced, once), r.cells)
		check(t, ApplyCircuit(&tab, reduced) == nil && tab.String() == after, r.cells)
	}
}

func TestPropagatePauliPropagatePauliBackReplay(t *testing.T) {
	table := must(fixture.Read("../tests/data/propagate.tsv"))
	report := replayReport{}
	for _, f := range table.Rows {
		report.Rows++
		for shift := uint32(0); shift < 4; shift++ {
			p := parsePauli(f[3])
			p.phase = p.phase.add(shift)
			before := pauliText(p)
			gates := parseCircuit(t, f[2])
			var err error
			if f[0] == "propagate_pauli" {
				err = PropagatePauli(gates, &p)
			} else {
				err = PropagatePauliBack(gates, &p)
			}
			if f[4] == "ERROR" {
				check(t, err != nil && pauliText(p) == before, f)
				if shift == 0 {
					report.ErrorRows++
				}
			} else {
				want := parsePauli(f[4])
				want.phase = want.phase.add(shift)
				check(t, err == nil && pauliText(p) == pauliText(want), f, err)
			}
		}
	}
	t.Logf("propagate: %+v", report)
}

func TestPropagatePauliTableauEquivalenceAndRoundtrip(t *testing.T) {
	table := readFixture(t, "tableaux.tsv")
	count := 0
	for _, f := range table.Rows {
		r := replayRow{table, f}
		if !strings.HasPrefix(r.get("id"), "c") {
			continue
		}
		count++
		if (count-1)%97 != 0 {
			continue
		}
		n := mustInt(r.get("n"))
		gates := parseCircuit(t, r.get("circuit"))
		tab := identityTableau(n)
		check(t, ApplyCircuit(&tab, gates) == nil, r.get("id"))
		for _, phase := range []Phase{PhaseOne, PhaseI, PhaseMinusOne, PhaseMinusI} {
			p := emptyPauli(n)
			for q := 0; q < n; q++ {
				check(t, p.SetLetter(q, []Letter{LetterX, LetterY, LetterZ, LetterI}[q%4]) == nil, q)
			}
			p.SetPhase(phase)
			before := pauliText(p)
			want := emptyPauli(n)
			check(t, Conjugate(&tab, &p, &want) == nil, n)
			weight := Weight(&p)
			check(t, PropagatePauli(gates, &p) == nil && pauliText(p) == pauliText(want), r.get("id"), phase)
			check(t, PropagatePauliBack(gates, &p) == nil && pauliText(p) == before, r.get("id"), phase)
			if n > 1 {
				check(t, PropagatePauli([]Gate{NewSwap(0, n-1)}, &p) == nil && Weight(&p) == weight, n)
			}
		}
	}
}

func TestApplyGateErrorNamesAndStorage(t *testing.T) {
	for _, tc := range []struct {
		g            Gate
		name, reason string
	}{
		{NewS(-1), "q", "the qubit index must be less than the number of qubits"},
		{NewCX(2, 0), "gate", "the qubit index must be less than the number of qubits"},
		{NewCZ(0, 2), "gate", "the qubit index must be less than the number of qubits"},
		{NewSwap(1, 1), "gate", "the two qubits of a two-qubit gate must differ"},
		{Gate{Kind: GateKind(255)}, "gate", "unknown gate kind"},
	} {
		tab := identityTableau(2)
		before := tab.String()
		requireError(t, ApplyGate(&tab, tc.g), &InvalidInputError{tc.name, tc.reason})
		check(t, tab.String() == before, tc)
	}
}
