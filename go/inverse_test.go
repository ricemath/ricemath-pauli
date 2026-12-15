package pauli

import "testing"

func TestInverseReplays(t *testing.T) { operationReplay(t, "inverse") }
func TestConjugateInverseReplays(t *testing.T) {
	report := replay(t, t.Errorf, "tests/data/conjugate_inverse.tsv", all, "out", func(r replayRow) (string, error) {
		a, p := parsedTableau(r.get("tableau")), parsePauli(r.get("pauli"))
		out := emptyPauli(a.N())
		err := ConjugateInverse(&a, &p, &out, make([]uint64, 2*Words(a.N())))
		return pauliText(out), err
	})
	t.Logf("conjugate_inverse: %+v", report)
}
