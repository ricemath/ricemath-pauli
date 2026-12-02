package pauli

import (
	"errors"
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
