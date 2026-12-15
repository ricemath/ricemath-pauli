package pauli

import (
	"errors"
	"strconv"
	"strings"
	"testing"
)

func rawTableau(text string) (n int, x, z []uint64) {
	rows := strings.Split(text, ",")
	n = len(rows) / 2
	b, s := make([]uint64, 4*n*Words(n)), make([]uint64, Words(2*n))
	for r, text := range rows {
		p := parsePauli(text)
		copy(b[2*Words(n)*r:], p.x)
		copy(b[(2*r+1)*Words(n):], p.z)
		s[r/64] |= uint64(p.phase.Exponent()/2) << uint(r%64)
	}
	return n, b, s
}
func parsedTableau(text string) Tableau[[]uint64] { return must(NewTableau(rawTableau(text))) }
func identityTableau(n int) Tableau[[]uint64] {
	return must(TableauIdentity(n, make([]uint64, must(TableauBitsLen(n))), make([]uint64, must(TableauSignsLen(n)))))
}

func textTableau(t Tableau[[]uint64]) string {
	rows := make([]Pauli[[]uint64], 2*t.N())
	for r := range rows {
		rows[r] = must(t.Row(r))
	}
	return tableauText(rows)
}

func TestIsSymplecticTableauReplays(t *testing.T) {
	report := replay(t, t.Errorf, "tableaux.tsv", all, "symplectic", func(r replayRow) (string, error) {
		n, b, s := rawTableau(r.get("tableau"))
		ok, err := IsSymplectic(n, b)
		tab, buildErr := NewTableau(n, b, s)
		if ok && buildErr == nil && textTableau(tab.View()) != r.get("tableau") {
			t.Error("rows changed")
		}
		if !ok && errors.Is(buildErr, ErrNotSymplectic) {
			buildErr = nil
		}
		return printed(ok, errors.Join(err, buildErr))
	})
	t.Logf("IsSymplectic and NewTableau: %+v", report)
}

func TestTableauSizesReplay(t *testing.T) {
	for name, f := range map[string]func(int) (int, error){"tableau_bits_len": TableauBitsLen, "tableau_signs_len": TableauSignsLen} {
		report := replay(t, t.Errorf, "sizes.tsv", function(name), "o", func(r replayRow) (string, error) {
			v, err := f(must(strconv.Atoi(r.get("n"))))
			if r.get("o") == "ERROR" {
				requireError(t, err, &InvalidInputError{"n", "the number of qubits must be 1 to MAX_QUBITS"})
			}
			return printed(v, err)
		})
		t.Logf("%s: %+v", name, report)
	}
}
