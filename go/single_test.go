package pauli

import (
	"errors"
	"strconv"
	"strings"
	"testing"
)

type singleFunc func(*Tableau[[]uint64], int) error

var singleFuncs = map[string]singleFunc{
	"H": ApplyH[[]uint64], "S": ApplyS[[]uint64], "SDG": ApplySDag[[]uint64],
	"X": ApplyX[[]uint64], "Y": ApplyY[[]uint64], "Z": ApplyZ[[]uint64],
	"apply_sqrt_x": ApplySqrtX[[]uint64], "apply_sqrt_x_dag": ApplySqrtXDag[[]uint64],
	"apply_sqrt_y": ApplySqrtY[[]uint64], "apply_sqrt_y_dag": ApplySqrtYDag[[]uint64],
}

func runSingles(text string, q int, names ...string) string {
	tab := parsedTableau(text)
	for _, name := range names {
		if err := singleFuncs[name](&tab, q); err != nil {
			panic(err)
		}
	}
	return textTableau(tab)
}

func TestApplyHApplySApplySDagApplyXSingleQubitGatesReplay(t *testing.T) {
	report := replay(t.Errorf, "gates.tsv", gateNamed("H", "S", "SDG", "X", "Y", "Z"), "o", func(r replayRow) (string, error) {
		tab := parsedTableau(r.get("tableau"))
		fields := strings.Fields(r.get("gate"))
		err := singleFuncs[fields[0]](&tab, must(strconv.Atoi(fields[1])))
		return textTableau(tab), err
	})
	t.Logf("single gates: %+v", report)
	if report.Rows != 5908 || report.ErrorRows != 4 {
		t.Fatal(report)
	}
}

func TestApplySqrtXApplySqrtXDagApplySqrtYApplySqrtYDagRowsMatch(t *testing.T) {
	report := replay(t.Errorf, "../data/sqrt_gates.tsv", all, "o", func(r replayRow) (string, error) {
		tab := parsedTableau(r.get("tableau"))
		err := singleFuncs[r.get("function")](&tab, must(strconv.Atoi(r.get("q"))))
		if err != nil {
			var ie *InvalidInputError
			if !errors.As(err, &ie) || ie.Name != "q" || textTableau(tab) != r.get("tableau") {
				t.Fatal(err)
			}
		}
		return textTableau(tab), err
	})
	t.Logf("sqrt gates: %+v", report)
	if report.Rows != 60 || report.ErrorRows != 8 {
		t.Fatal(report)
	}
}

func TestSingleQubitGroupLawsAndInvalidQubits(t *testing.T) {
	table := readFixture(t, "tableaux.tsv")
	count := 0
	for _, cells := range table.Rows {
		r := replayRow{table, cells}
		if r.get("symplectic") != "true" {
			continue
		}
		text := r.get("tableau")
		tab := parsedTableau(text)
		for q := 0; q < tab.n; q++ {
			for _, pair := range [][2]string{{"H", "H"}, {"S", "SDG"}, {"SDG", "S"}, {"X", "X"}, {"Y", "Y"}, {"Z", "Z"}} {
				if runSingles(text, q, pair[:]...) != text {
					t.Fatal(pair, text)
				}
			}
			if runSingles(text, q, "S", "S") != runSingles(text, q, "Z") || runSingles(text, q, "H", "S", "S", "H") != runSingles(text, q, "X") {
				t.Fatal("group law")
			}
		}
		for _, q := range []int{tab.n, int(^uint(0) >> 1), -1} {
			for _, f := range singleFuncs {
				var ie *InvalidInputError
				if err := f(&tab, q); !errors.As(err, &ie) || ie.Name != "q" || textTableau(tab) != text {
					t.Fatal("invalid qubit changed tableau", err)
				}
			}
		}
		count++
		if count == 200 {
			break
		}
	}
	if count != 200 {
		t.Fatal(count)
	}
}

func TestSqrtGateIdentitiesAndOneQubitSympyCircuitsReplay(t *testing.T) {
	table := readFixture(t, "tableaux.tsv")
	count := 0
	for _, cells := range table.Rows {
		r := replayRow{table, cells}
		if !strings.HasPrefix(r.get("id"), "c1-") {
			continue
		}
		text := r.get("tableau")
		for _, law := range []struct{ a, b []string }{
			{[]string{"apply_sqrt_x"}, []string{"H", "S", "H"}},
			{[]string{"apply_sqrt_x_dag"}, []string{"H", "SDG", "H"}},
			{[]string{"apply_sqrt_y"}, []string{"H", "X"}},
			{[]string{"apply_sqrt_y_dag"}, []string{"X", "H"}},
			{[]string{"apply_sqrt_x", "apply_sqrt_x_dag"}, nil},
			{[]string{"apply_sqrt_x_dag", "apply_sqrt_x"}, nil},
			{[]string{"apply_sqrt_y", "apply_sqrt_y_dag"}, nil},
			{[]string{"apply_sqrt_y_dag", "apply_sqrt_y"}, nil},
		} {
			if runSingles(text, 0, law.a...) != runSingles(text, 0, law.b...) {
				t.Fatal(law)
			}
		}
		tab := identityTableau(1)
		if r.get("circuit") != "-" {
			for _, g := range strings.Split(r.get("circuit"), ";") {
				f := strings.Fields(g)
				if err := singleFuncs[f[0]](&tab, must(strconv.Atoi(f[1]))); err != nil {
					t.Fatal(err)
				}
			}
		}
		if textTableau(tab) != text {
			t.Fatal("sympy circuit", r.get("id"))
		}
		count++
	}
	t.Logf("one-qubit sympy and sqrt identities: rows=%d", count)
	if count != 24 {
		t.Fatal(count)
	}
}
