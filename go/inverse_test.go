package pauli

import (
	"errors"
	"strings"
	"testing"
)

func TestInverseReplays(t *testing.T) { operationReplay(t, "inverse", 839, 0) }
func TestInverseTwiceIsTableau(t *testing.T) {
	table := readFixture(nil, "ops.tsv")
	checked := 0
	for _, cells := range table.Rows {
		r := replayRow{table, cells}
		if r.get("function") != "inverse" {
			continue
		}
		a := parsedTableau(r.get("a"))
		out, twice := identityTableau(a.N()), identityTableau(a.N())
		if err := Inverse(&a, &out); err != nil {
			t.Fatal(err)
		}
		if err := Inverse(&out, &twice); err != nil {
			t.Fatal(err)
		}
		if textTableau(twice) != r.get("a") {
			t.Fatal("double inverse")
		}
		checked++
	}
	if checked != 839 {
		t.Fatal(checked)
	}
}

func TestInverseIdentityAndOneQubitGroup(t *testing.T) {
	for _, n := range []int{1, 64, 65} {
		id, out := identityTableau(n), identityTableau(n)
		if err := Inverse(&id, &out); err != nil {
			t.Fatal(err)
		}
		if textTableau(id) != textTableau(out) {
			t.Fatal(n)
		}
	}
	table := readFixture(nil, "tableaux.tsv")
	originals, inverses := map[string]bool{}, map[string]bool{}
	for _, cells := range table.Rows {
		r := replayRow{table, cells}
		if !strings.HasPrefix(r.get("id"), "c1-") {
			continue
		}
		a, out := parsedTableau(r.get("tableau")), identityTableau(1)
		if err := Inverse(&a, &out); err != nil {
			t.Fatal(err)
		}
		originals[r.get("tableau")] = true
		inverses[textTableau(out)] = true
	}
	if len(originals) != 24 || len(inverses) != 24 {
		t.Fatal("count")
	}
	for text := range inverses {
		if !originals[text] {
			t.Fatal(text)
		}
	}
}

func TestConjugateInverseReplays(t *testing.T) {
	report := replay(t.Errorf, "../data/conjugate_inverse.tsv", all, "out", func(r replayRow) (string, error) {
		a, p := parsedTableau(r.get("tableau")), parsePauli(r.get("pauli"))
		out := emptyPauli(a.N())
		err := ConjugateInverse(&a, &p, &out, make([]uint64, 2*Words(a.N())))
		return pauliText(out), err
	})
	t.Logf("conjugate_inverse: %+v", report)
	if report.Rows != 45 {
		t.Fatal(report)
	}
}

func TestInverseSizeMismatchIsRejected(t *testing.T) {
	for _, pair := range [][2]int{{1, 2}, {64, 65}} {
		a, out := identityTableau(pair[0]), identityTableau(pair[1])
		before := textTableau(out)
		requireSize(t, Inverse(&a, &out), "out", pair[0], pair[1])
		if textTableau(out) != before {
			t.Fatal("changed")
		}
	}
}

func TestConjugateInverseErrorsPreserveOutput(t *testing.T) {
	a := identityTableau(1)
	for _, tc := range []struct {
		p, out, w int
		name      string
	}{{2, 1, 0, "p"}, {1, 2, 0, "out"}, {1, 1, 1, ""}} {
		p, out := emptyPauli(tc.p), emptyPauli(tc.out)
		out.SetPhase(PhaseMinusI)
		out.x[0] = 1
		before := pauliText(out)
		err := ConjugateInverse(&a, &p, &out, make([]uint64, tc.w))
		if tc.name != "" {
			requireSize(t, err, tc.name, 1, 2)
		} else {
			var e *BufferTooSmallError
			if !errors.As(err, &e) || e.Needed != 2 || e.Found != 1 {
				t.Fatal(err)
			}
		}
		if pauliText(out) != before {
			t.Fatal("changed")
		}
	}
}
