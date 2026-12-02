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
	for _, n := range []int{-1, 0, 16385, int(^uint(0) >> 1)} {
		_, err := TableauBitsLen(n)
		requireInvalid(t, err, "n")
		_, err = TableauSignsLen(n)
		requireInvalid(t, err, "n")
	}
}

func TestTableauIdentityRowsAndSizes(t *testing.T) {
	for _, n := range []int{1, 63, 64, 65, 200} {
		b, s := make([]uint64, must(TableauBitsLen(n))), make([]uint64, must(TableauSignsLen(n)))
		for i := range b {
			b[i] = ^uint64(0)
		}
		for i := range s {
			s[i] = ^uint64(0)
		}
		tab := must(TableauIdentity(n, b, s))
		if !must(IsSymplectic(n, tab.Bits())) || tab.N() != n {
			t.Fatal(n)
		}
		for r := 0; r < 2*n; r++ {
			p := must(tab.Row(r))
			want := strings.Repeat("I", n)
			letter := "X"
			if r >= n {
				letter = "Z"
			}
			want = "+" + want[:r%n] + letter + want[r%n+1:]
			if pauliText(p) != want {
				t.Fatal(r)
			}
		}
		_, err := tab.Row(2 * n)
		requireInvalid(t, err, "r")
		_, err = tab.Row(-1)
		requireInvalid(t, err, "r")
		tab.setSign(2*n-1, true)
		if must(tab.Row(2*n-1)).Phase() != PhaseMinusOne {
			t.Fatal("sign")
		}
		tab.bits[0] = 0
		tab.reset()
		if tab.Signs()[0] != 0 || tab.Bits()[0] != 1 || &tab.View().Bits()[0] != &b[0] {
			t.Fatal("storage")
		}
	}
}

func TestTableauNewChecks(t *testing.T) {
	id := identityTableau(1)
	for _, tc := range []struct {
		b, s []uint64
		name string
		size bool
	}{
		{[]uint64{1, 0, 0, 3}, []uint64{}, "bits", false},
		{id.Bits(), []uint64{4}, "signs", false},
		{id.Bits()[:3], []uint64{0}, "bits", true},
		{id.Bits(), []uint64{0, 0}, "signs", true},
	} {
		_, err := NewTableau(1, tc.b, tc.s)
		if tc.size {
			var e *SizeMismatchError
			if !errors.As(err, &e) || e.Name != tc.name {
				t.Fatal(err)
			}
		} else {
			requireInvalid(t, err, tc.name)
		}
	}
	_, err := NewTableau(1, []uint64{1, 0, 1, 0}, []uint64{0})
	if !errors.Is(err, ErrNotSymplectic) {
		t.Fatal(err)
	}
	_, err = IsSymplectic(0, nil)
	requireInvalid(t, err, "n")
	_, err = TableauIdentity(1, []uint64{}, []uint64{})
	requireSize(t, err, "bits", 4, 0)
	_, err = TableauIdentity(1, id.Bits(), []uint64{})
	requireSize(t, err, "signs", 1, 0)
}

func TestTableauGroupOrdersAndEmptyCircuit(t *testing.T) {
	table := readFixture(nil, "tableaux.tsv")
	groups := []map[string]bool{{}, {}}
	for _, cells := range table.Rows {
		r := replayRow{table, cells}
		for i, prefix := range []string{"c1-", "c2-"} {
			if strings.HasPrefix(r.get("id"), prefix) {
				text := r.get("tableau")
				if groups[i][text] {
					t.Fatal("duplicate")
				}
				groups[i][text] = true
			}
		}
		if r.get("circuit") == "-" && strings.HasPrefix(r.get("id"), "c") {
			if textTableau(identityTableau(must(strconv.Atoi(r.get("n"))))) != r.get("tableau") {
				t.Fatal("identity")
			}
		}
	}
	if len(groups[0]) != 24 || len(groups[1]) != 11520 {
		t.Fatal("group orders")
	}
}

func requireSuccess(t *testing.T, err error) {
	t.Helper()
	if err != nil {
		t.Fatal(err)
	}
}
