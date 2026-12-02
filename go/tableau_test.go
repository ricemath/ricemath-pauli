package pauli

import (
	"errors"
	"strconv"
	"strings"
	"testing"
)

func rawTableau(text string) (int, []uint64, []uint64) {
	rows := strings.Split(text, ",")
	n := len(rows) / 2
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
	for _, construct := range []bool{false, true} {
		report := replay(t.Errorf, "tableaux.tsv", all, "symplectic", func(r replayRow) (string, error) {
			n, b, s := rawTableau(r.get("tableau"))
			if !construct {
				return printed(IsSymplectic(n, b))
			}
			tab, err := NewTableau(n, b, s)
			if errors.Is(err, ErrNotSymplectic) {
				return "false", nil
			}
			if err != nil {
				return "", err
			}
			if textTableau(tab.View()) != r.get("tableau") {
				t.Error("rows changed")
			}
			return "true", nil
		})
		t.Logf("construct=%v: %+v", construct, report)
		if report.Rows != 12256 || report.ErrorRows != 0 {
			t.Fatal(report)
		}
	}
}

func TestTableauSizesReplay(t *testing.T) {
	for _, tc := range []struct {
		name string
		f    func(int) (int, error)
	}{{"tableau_bits_len", TableauBitsLen}, {"tableau_signs_len", TableauSignsLen}} {
		report := replay(t.Errorf, "sizes.tsv", function(tc.name), "o", func(r replayRow) (string, error) {
			v, err := tc.f(must(strconv.Atoi(r.get("n"))))
			if r.get("o") == "ERROR" {
				requireInvalid(t, err, "n")
			}
			return printed(v, err)
		})
		t.Logf("%s: %+v", tc.name, report)
		if report.Rows != 10 || report.ErrorRows != 2 {
			t.Fatal(report)
		}
	}
}
