package pauli

import (
	"errors"
	"testing"
)

func requireSize(t *testing.T, err error, name string, expected, found int) {
	t.Helper()
	var e *SizeMismatchError
	if !errors.As(err, &e) || e.Name != name || e.Expected != expected || e.Found != found {
		t.Fatalf("size error: %v", err)
	}
}

func requireInvalid(t *testing.T, err error, name string) {
	t.Helper()
	var e *InvalidInputError
	if !errors.As(err, &e) || e.Name != name {
		t.Fatalf("invalid input %s: %v", name, err)
	}
}

func operationReplay(t *testing.T, name string, count, errors int) {
	t.Helper()
	report := replay(t.Errorf, "ops.tsv", function(name), "o", func(r replayRow) (string, error) {
		a := parsedTableau(r.get("a"))
		if name == "conjugate" {
			p := parsePauli(r.get("b"))
			out := emptyPauli(a.N())
			err := Conjugate(&a, &p, &out)
			if r.get("o") == "ERROR" {
				requireSize(t, err, "p", a.N(), p.N())
			}
			return pauliText(out), err
		}
		out := identityTableau(a.N())
		if name == "inverse" {
			err := Inverse(&a, &out)
			return textTableau(out), err
		}
		b := parsedTableau(r.get("b"))
		err := Compose(&a, &b, &out)
		if r.get("o") == "ERROR" {
			requireSize(t, err, "second", a.N(), b.N())
		}
		return textTableau(out), err
	})
	t.Logf("%s: %+v", name, report)
	if report.Rows != count || report.ErrorRows != errors {
		t.Fatal(report)
	}
}
func TestConjugateReplays(t *testing.T) { operationReplay(t, "conjugate", 1300, 1) }
func TestComposeReplays(t *testing.T)   { operationReplay(t, "compose", 1490, 1) }
func emptyPauli(n int) Pauli[[]uint64] {
	return must(PauliIdentity(n, make([]uint64, Words(n)), make([]uint64, Words(n))))
}
