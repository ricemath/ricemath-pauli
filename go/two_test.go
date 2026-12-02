package pauli

import (
	"errors"
	"os"
	"strconv"
	"strings"
	"testing"
)

func mustInt(s string) int { return must(strconv.Atoi(s)) }

var pairFuncs = map[string]func(*Tableau[[]uint64], int, int) error{
	"CX": ApplyCx[[]uint64], "CZ": ApplyCz[[]uint64], "SWAP": ApplySwap[[]uint64],
	"apply_cy": ApplyCy[[]uint64], "apply_iswap": ApplyIswap[[]uint64], "apply_iswap_dag": ApplyIswapDag[[]uint64],
	"apply_sqrt_xx": ApplySqrtXx[[]uint64], "apply_sqrt_xx_dag": ApplySqrtXxDag[[]uint64],
	"apply_sqrt_yy": ApplySqrtYy[[]uint64], "apply_sqrt_yy_dag": ApplySqrtYyDag[[]uint64],
	"apply_sqrt_zz": ApplySqrtZz[[]uint64], "apply_sqrt_zz_dag": ApplySqrtZzDag[[]uint64],
}

func applyTextGate(tab *Tableau[[]uint64], text string) error {
	f := strings.Fields(text)
	a := mustInt(f[1])
	if len(f) == 2 {
		return singleFuncs[f[0]](tab, a)
	}
	return pairFuncs[f[0]](tab, a, mustInt(f[2]))
}

func TestApplyCxApplyCzApplySwapApplyCyApplyIswapApplyIswapDagApplySqrtXxApplySqrtXxDagApplySqrtYyReplay(t *testing.T) {
	for _, file := range []string{"gates.tsv", "../data/two_more.tsv", "../data/sqrt_pp.tsv"} {
		keep := all
		if file == "gates.tsv" {
			keep = gateNamed("CX", "CZ", "SWAP")
		}
		t.Logf("%s: %+v", file, replay(t.Errorf, file, keep, "o", func(r replayRow) (string, error) {
			tab := parsedTableau(r.get("tableau"))
			var err error
			if file == "gates.tsv" {
				err = applyTextGate(&tab, r.get("gate"))
			} else {
				err = pairFuncs[r.get("function")](&tab, mustInt(r.get("a")), mustInt(r.get("b")))
			}
			if err == nil && file == "../data/sqrt_pp.tsv" {
				checkSqrtReference(t, r)
			}
			if err != nil {
				var e *InvalidInputError
				if !errors.As(err, &e) || e.Name != "gate" || textTableau(tab) != r.get("tableau") {
					t.Fatal("error or mutation", err)
				}
			}
			return textTableau(tab), err
		}))
	}
	t.Logf("tableaux exact circuits: %+v", replay(t.Errorf, "tableaux.tsv", func(r replayRow) bool {
		return strings.Contains(r.get("route"), "S") && r.get("symplectic") == "true" && mustInt(r.get("n")) >= 2 && strings.ContainsAny(r.get("circuit"), "CW")
	}, "tableau", func(r replayRow) (string, error) {
		tab := identityTableau(mustInt(r.get("n")))
		for _, g := range strings.Split(r.get("circuit"), ";") {
			if err := applyTextGate(&tab, g); err != nil {
				return "", err
			}
		}
		return textTableau(tab), nil
	}))
}

func pairAfter(start string, name string, a, b int) string {
	tab := parsedTableau(start)
	must(true, pairFuncs[name](&tab, a, b))
	return textTableau(tab)
}

func checkPairLaws(t *testing.T, start string, a, b int) {
	for _, name := range []string{"CX", "CZ", "SWAP", "apply_cy"} {
		if pairAfter(pairAfter(start, name, a, b), name, a, b) != start {
			t.Fatal("involution", name)
		}
	}
	if pairAfter(start, "CZ", a, b) != pairAfter(start, "CZ", b, a) {
		t.Fatal("CZ symmetry")
	}
	three := pairAfter(pairAfter(pairAfter(start, "CX", a, b), "CX", b, a), "CX", a, b)
	if three != pairAfter(start, "SWAP", a, b) {
		t.Fatal("swap decomposition")
	}
	if pairAfter(pairAfter(start, "apply_iswap", a, b), "apply_iswap_dag", a, b) != start {
		t.Fatal("iswap inverse")
	}
	for _, axis := range []string{"x", "y", "z"} {
		name := "apply_sqrt_" + axis + axis
		out := pairAfter(start, name, a, b)
		if pairAfter(out, name+"_dag", a, b) != start || out != pairAfter(start, name, b, a) {
			t.Fatal("sqrt inverse/symmetry")
		}
		tab := parsedTableau(start)
		must(true, singleFuncs[strings.ToUpper(axis)](&tab, a))
		must(true, singleFuncs[strings.ToUpper(axis)](&tab, b))
		if pairAfter(out, name, a, b) != textTableau(tab) {
			t.Fatal("sqrt square")
		}
	}
}

func TestApplyCxGroupLawsAndWordBoundaryLaws(t *testing.T) {
	table := readFixture(t, "tableaux.tsv")
	count := 0
	boundaries := map[int]bool{64: false, 65: false, 129: false}
	for _, cells := range table.Rows {
		r := replayRow{table, cells}
		n := mustInt(r.get("n"))
		if r.get("symplectic") != "true" || n < 2 {
			continue
		}
		start := r.get("tableau")
		if count < 200 {
			for a := 0; a < n; a++ {
				for b := 0; b < n; b++ {
					if a != b {
						checkPairLaws(t, start, a, b)
					}
				}
			}
			count++
		}
		if done, ok := boundaries[n]; ok && !done {
			for _, p := range [][2]int{{0, n - 1}, {n - 1, 0}, {63, n - 1}} {
				if p[0] != p[1] {
					checkPairLaws(t, start, p[0], p[1])
				}
			}
			boundaries[n] = true
		}
	}
	if count != 200 || !boundaries[64] || !boundaries[65] || !boundaries[129] {
		t.Fatal("missing cases")
	}
	t.Logf("tableaux.tsv: %d rows scanned; 200 group-law inputs and 3 word boundaries", len(table.Rows))
}

func TestApplyCyEqualsHeaderListsAndIdentities(t *testing.T) {
	data := string(must(os.ReadFile("../tests/data/two_more.tsv")))
	table := readFixture(t, "tableaux.tsv")
	count := 0
	for _, cells := range table.Rows {
		r := replayRow{table, cells}
		if !strings.HasPrefix(r.get("id"), "c2-") {
			continue
		}
		count++
		if (count-1)%192 != 0 {
			continue
		}
		start := r.get("tableau")
		for _, p := range [][2]int{{0, 1}, {1, 0}} {
			a, b := p[0], p[1]
			if pairAfter(pairAfter(start, "apply_iswap", a, b), "apply_iswap_dag", a, b) != start {
				t.Fatal("iswap inverse")
			}
			if pairAfter(pairAfter(start, "apply_cy", a, b), "apply_cy", a, b) != start {
				t.Fatal("CY square")
			}
			tab := parsedTableau(start)
			must(true, ApplySDag(&tab, b))
			must(true, ApplyCx(&tab, a, b))
			must(true, ApplyS(&tab, b))
			if pairAfter(start, "apply_cy", a, b) != textTableau(tab) {
				t.Fatal("CY decomposition")
			}
		}
		for _, name := range []string{"apply_cy", "apply_iswap", "apply_iswap_dag"} {
			prefix := "# equal: " + name + " "
			var list string
			for _, line := range strings.Split(data, "\n") {
				if strings.HasPrefix(line, prefix) {
					list = strings.TrimPrefix(line, prefix)
				}
			}
			if list == "" {
				t.Fatal("missing list", name)
			}
			tab := parsedTableau(start)
			for _, g := range strings.Split(list, ";") {
				must(true, applyTextGate(&tab, g))
			}
			if pairAfter(start, name, 0, 1) != textTableau(tab) {
				t.Fatal("header list", name)
			}
			out := pairAfter(start, name, 0, 1)
			if name == "apply_cy" {
				out = pairAfter(out, name, 0, 1)
			} else {
				for range 3 {
					out = pairAfter(out, name, 0, 1)
				}
			}
			if out != start {
				t.Fatal("order", name)
			}
		}
	}
	if count != 11520 {
		t.Fatal(count)
	}
}

func TestApplyCxInvalidGatesLeaveTableauUnchanged(t *testing.T) {
	for _, n := range []int{1, 2, 64, 65, 129} {
		tab := identityTableau(n)
		start := textTableau(tab)
		for _, p := range [][2]int{{0, 0}, {n - 1, n - 1}, {0, n}, {n, 0}, {-1, 0}, {0, -1}, {1 << 40, 0}, {0, 1 << 40}} {
			for _, f := range pairFuncs {
				err := f(&tab, p[0], p[1])
				var e *InvalidInputError
				if !errors.As(err, &e) || e.Name != "gate" || textTableau(tab) != start {
					t.Fatal("invalid gate changed tableau", err)
				}
			}
		}
	}
}

func checkSqrtReference(t *testing.T, r replayRow) {
	name, start := r.get("function"), r.get("tableau")
	a, b := mustInt(r.get("a")), mustInt(r.get("b"))
	inverse := name + "_dag"
	if strings.HasSuffix(name, "_dag") {
		inverse = strings.TrimSuffix(name, "_dag")
	}
	out := pairAfter(start, name, a, b)
	if out != pairAfter(start, name, b, a) || pairAfter(out, inverse, a, b) != start {
		t.Fatal("reference symmetry/inverse", name)
	}
	tab := parsedTableau(start)
	axis := strings.ToUpper(strings.TrimPrefix(name, "apply_sqrt_")[:1])
	must(true, singleFuncs[axis](&tab, a))
	must(true, singleFuncs[axis](&tab, b))
	if pairAfter(out, name, a, b) != textTableau(tab) {
		t.Fatal("reference square", name)
	}
}
