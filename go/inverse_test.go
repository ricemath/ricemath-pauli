package pauli

import "testing"

func TestInverseReplays(t *testing.T) { operationReplay(t, "inverse", 839, 0) }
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
