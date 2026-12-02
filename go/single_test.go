package pauli

import (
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

func TestApplyHApplySApplySDagApplyXApplySqrtXApplySqrtXDagApplySqrtYApplySqrtYDagReplay(t *testing.T) {
	for _, file := range []string{"gates.tsv", "../data/sqrt_gates.tsv"} {
		keep := all
		if file == "gates.tsv" {
			keep = gateNamed("H", "S", "SDG", "X", "Y", "Z")
		}
		t.Logf("%s: %+v", file, replay(t.Errorf, file, keep, "o", func(r replayRow) (string, error) {
			tab := parsedTableau(r.get("tableau"))
			var name, q string
			if file == "gates.tsv" {
				fields := strings.Fields(r.get("gate"))
				name, q = fields[0], fields[1]
			} else {
				name, q = r.get("function"), r.get("q")
			}
			err := singleFuncs[name](&tab, must(strconv.Atoi(q)))
			if err != nil {
				requireError(t, err, &InvalidInputError{"q", "the qubit index must be less than the number of qubits"})
				if textTableau(tab) != r.get("tableau") {
					t.Fatal("mutation on error")
				}
			}
			return textTableau(tab), err
		}))
	}
}
