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
			requireError(t, err, &InvalidInputError{"q", "the qubit index must be less than the number of qubits"})
			if textTableau(tab) != r.get("tableau") {
				t.Fatal("mutation on error")
			}
		}
		return textTableau(tab), err
	})
	t.Logf("sqrt gates: %+v", report)
	if report.Rows != 60 || report.ErrorRows != 8 {
		t.Fatal(report)
	}
}
