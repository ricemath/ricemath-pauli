package pauli

import "testing"

func operationReplay(t *testing.T, name string, count, errors int) {
	t.Helper()
	report := replay(t.Errorf, "ops.tsv", function(name), "o", func(r replayRow) (string, error) {
		a := parsedTableau(r.get("a"))
		if name == "conjugate" {
			p := parsePauli(r.get("b"))
			out := parsePauli("+" + string(makeLetters(a.N())))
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
func makeLetters(n int) []byte {
	b := make([]byte, n)
	for i := range b {
		b[i] = 'I'
	}
	return b
}
func TestConjugateReplays(t *testing.T) { operationReplay(t, "conjugate", 1300, 1) }
func TestComposeReplays(t *testing.T)   { operationReplay(t, "compose", 1490, 1) }
func TestComposeTwoSidedIdentityAndClosure(t *testing.T) {
	table := readFixture(nil, "ops.tsv")
	group := map[string]bool{}
	pairs := map[[2]string]bool{}
	checked := 0
	for _, cells := range table.Rows {
		r := replayRow{table, cells}
		if r.get("function") != "compose" || r.get("o") == "ERROR" {
			continue
		}
		a, b := parsedTableau(r.get("a")), parsedTableau(r.get("b"))
		if checked < 100 {
			id, out := identityTableau(a.N()), parsedTableau(r.get("a"))
			for _, pair := range [][2]*Tableau[[]uint64]{{&a, &id}, {&id, &a}} {
				if err := Compose(pair[0], pair[1], &out); err != nil {
					t.Fatal(err)
				}
				if textTableau(out) != r.get("a") {
					t.Fatal("identity")
				}
			}
			checked++
		}
		if a.N() == 1 {
			group[r.get("a")] = true
			pairs[[2]string{r.get("a"), r.get("b")}] = true
			out := identityTableau(1)
			if err := Compose(&a, &b, &out); err != nil {
				t.Fatal(err)
			}
			if textTableau(out) != r.get("o") {
				t.Fatal("closure")
			}
		}
	}
	if checked != 100 || len(group) != 24 || len(pairs) != 576 {
		t.Fatal("coverage")
	}
	for pair := range pairs {
		if !group[pair[0]] || !group[pair[1]] {
			t.Fatal("group")
		}
	}
}

func TestConjugatePreservesProducts(t *testing.T) {
	table := readFixture(nil, "ops.tsv")
	groups := map[string][]Pauli[[]uint64]{}
	for _, cells := range table.Rows {
		r := replayRow{table, cells}
		if r.get("function") == "conjugate" && r.get("o") != "ERROR" {
			groups[r.get("a")] = append(groups[r.get("a")], parsePauli(r.get("b")))
		}
	}
	checked := 0
	for text, inputs := range groups {
		tab := parsedTableau(text)
		for i, p := range inputs {
			q := inputs[(i+1)%len(inputs)]
			pq, cp, cq, lhs, rhs := emptyPauli(tab.N()), emptyPauli(tab.N()), emptyPauli(tab.N()), emptyPauli(tab.N()), emptyPauli(tab.N())
			for _, err := range []error{Product(&p, &q, &pq), Conjugate(&tab, &pq, &lhs), Conjugate(&tab, &p, &cp), Conjugate(&tab, &q, &cq), Product(&cp, &cq, &rhs)} {
				if err != nil {
					t.Fatal(err)
				}
			}
			if pauliText(lhs) != pauliText(rhs) {
				t.Fatal("product")
			}
			checked++
		}
	}
	if checked != 1299 {
		t.Fatal(checked)
	}
}

func emptyPauli(n int) Pauli[[]uint64] {
	return must(PauliIdentity(n, make([]uint64, Words(n)), make([]uint64, Words(n))))
}

func TestComposeConjugateSizeErrorsPreserveOutput(t *testing.T) {
	a, b := identityTableau(1), identityTableau(2)
	for _, tc := range []struct {
		input, out int
		name       string
	}{{2, 1, "p"}, {1, 2, "out"}, {2, 2, "p"}} {
		p, out := emptyPauli(tc.input), emptyPauli(tc.out)
		out.SetPhase(PhaseMinusI)
		out.x[0] = 1
		before := pauliText(out)
		requireSize(t, Conjugate(&a, &p, &out), tc.name, 1, 2)
		if pauliText(out) != before {
			t.Fatal("changed")
		}
	}
	for _, tc := range []struct {
		second *Tableau[[]uint64]
		n      int
		name   string
	}{{&b, 1, "second"}, {&a, 2, "out"}, {&b, 2, "second"}} {
		out := identityTableau(tc.n)
		out.setSign(0, true)
		before := textTableau(out)
		requireSize(t, Compose(&a, tc.second, &out), tc.name, 1, 2)
		if textTableau(out) != before {
			t.Fatal("changed")
		}
	}
}
