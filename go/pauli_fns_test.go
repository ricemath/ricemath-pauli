package pauli

import (
	"errors"
	"fmt"
	"strings"
	"testing"
)

func productText(a, b Pauli[[]uint64]) (string, error) {
	out, _ := PauliIdentity(a.N(), make([]uint64, Words(a.N())), make([]uint64, Words(a.N())))
	err := Product(&a, &b, &out)
	return pauliText(out), err
}

// Given generated rows, when the six functions run, then all exact outputs and errors agree.
func TestPauliReplays(t *testing.T) {
	for _, name := range []string{"product", "commutes", "symplectic_inner_product", "weight", "support"} {
		t.Run(name, func(t *testing.T) {
			report := replay(t, "paulis.tsv", function(name), "o", func(r replayRow) (string, error) {
				a := parsePauli(r.get("a"))
				if name == "weight" {
					return fmt.Sprint(Weight(&a)), nil
				}
				if name == "support" {
					s, indices := NewSupport(&a), []string{}
					for q, ok := s.Next(); ok; q, ok = s.Next() {
						indices = append(indices, fmt.Sprint(q))
					}
					if len(indices) == 0 {
						return "-", nil
					}
					return strings.Join(indices, ","), nil
				}
				b := parsePauli(r.get("b"))
				if name == "product" {
					return productText(a, b)
				}
				if name == "commutes" {
					v, err := Commutes(&a, &b)
					return fmt.Sprint(v), err
				}
				v, err := SymplecticInnerProduct(&a, &b)
				return fmt.Sprint(v), err
			})
			want, bad := 666, 3
			if name == "weight" || name == "support" {
				want, bad = 733, 0
			}
			if report.Rows != want || report.ErrorRows != bad || report.WorstError != 0 {
				t.Fatal(report)
			}
			t.Logf("%s: %+v", name, report)
		})
	}
}

func TestWordsReplay(t *testing.T) {
	r := replay(t, "sizes.tsv", function("words"), "o", func(r replayRow) (string, error) { return fmt.Sprint(Words(r.integer("n"))), nil })
	if r.Rows != 13 || r.ErrorRows != 0 {
		t.Fatal(r)
	}
	t.Logf("words: %+v", r)
	if len(readFixture(t, "paulis.tsv").Rows) != 3464 || len(readFixture(t, "sizes.tsv").Rows) != 43 {
		t.Fatal("fixture counts")
	}
}

// Given valid pairs, when multiplied, then commutation, squares and associativity hold.
func TestPauliGroupLaws(t *testing.T) {
	table := readFixture(t, "paulis.tsv")
	pairs := [][2]Pauli[[]uint64]{}
	for _, cells := range table.Rows {
		r := replayRow{table, cells}
		if function("product")(r) && r.get("o") != "ERROR" {
			pairs = append(pairs, [2]Pauli[[]uint64]{parsePauli(r.get("a")), parsePauli(r.get("b"))})
		}
	}
	for i, pair := range pairs {
		a, b := pair[0], pair[1]
		abText, _ := productText(a, b)
		baText, _ := productText(b, a)
		ab, ba := parsePauli(abText), parsePauli(baText)
		s, _ := SymplecticInnerProduct(&a, &b)
		if !equalWords(ab.x, ba.x) || !equalWords(ab.z, ba.z) || ab.phase != ba.phase.add(2*uint32(s)) {
			t.Fatal("commutation", i)
		}
		aaText, _ := productText(a, a)
		aa := parsePauli(aaText)
		if aa.phase != a.phase.Mul(a.phase) || Weight(&aa) != 0 {
			t.Fatal("square", i)
		}
		c := pairs[(i*7+3)%len(pairs)][1]
		if c.n == a.n {
			left, _ := productText(ab, c)
			bcText, _ := productText(b, c)
			right, _ := productText(a, parsePauli(bcText))
			if left != right {
				t.Fatal("associativity", i)
			}
		}
		support, count := NewSupport(&a), 0
		for _, ok := support.Next(); ok; _, ok = support.Next() {
			count++
		}
		self, err := Commutes(&a, &a)
		if count != Weight(&a) || !self || err != nil {
			t.Fatal("support/self")
		}
	}
}

func equalWords(a, b []uint64) bool { return fmt.Sprint(a) == fmt.Sprint(b) }

func TestPauliConstructionAndLetter(t *testing.T) {
	for _, n := range []int{1, 64, 65, 16384} {
		p, err := PauliIdentity(n, make([]uint64, Words(n)), make([]uint64, Words(n)))
		if err != nil || p.N() != n {
			t.Fatal(err)
		}
		for _, l := range []Letter{LetterI, LetterX, LetterY, LetterZ} {
			if err := p.SetLetter(n-1, l); err != nil {
				t.Fatal(err)
			}
			got, err := p.Letter(n - 1)
			if got != l || err != nil || l.String() != string("IXYZ"[int(l)]) {
				t.Fatal(l, err)
			}
		}
		p.SetPhase(PhaseI)
		v := p.View()
		if v.Phase() != PhaseI || !equalWords(v.X(), p.X()) || !equalWords(v.Z(), p.Z()) {
			t.Fatal("view")
		}
		if _, err := p.Letter(n); !errors.Is(err, ErrInvalidInput) {
			t.Fatal(err)
		}
		if err := p.SetLetter(-1, LetterI); !errors.Is(err, ErrInvalidInput) {
			t.Fatal(err)
		}
	}
	for _, c := range []struct {
		n    int
		x, z []uint64
		name string
	}{{0, nil, nil, "n"}, {16385, nil, nil, "n"}, {65, []uint64{0}, nil, "x"}, {1, []uint64{0}, nil, "z"}, {1, []uint64{2}, []uint64{0}, "x"}, {1, []uint64{0}, []uint64{2}, "x"}} {
		_, err := NewPauli(c.n, PhaseOne, c.x, c.z)
		var invalid *InvalidInputError
		var size *SizeMismatchError
		if errors.As(err, &invalid) {
			if invalid.Name != c.name {
				t.Fatal(err)
			}
		} else if !errors.As(err, &size) || size.Name != c.name {
			t.Fatal(err)
		}
	}
	p, err := PauliIdentity(3, []uint64{7}, []uint64{9})
	if err != nil || Weight(&p) != 0 {
		t.Fatal(err)
	}
	_ = p.SetLetter(2, LetterY)
	_ = p.SetLetter(0, LetterZ)
	if p.X()[0] != 4 || p.Z()[0] != 5 {
		t.Fatal(p)
	}
	out := parsePauli("+III")
	a := parsePauli("+XX")
	if err := Product(&a, &a, &out); !errors.Is(err, ErrSizeMismatch) {
		t.Fatal(err)
	}
}

func TestPauliMasksAndWords(t *testing.T) {
	if Words(0) != 0 || Words(1) != 1 || Words(128) != 2 || lastMask(1) != 1 || lastMask(64) != ^uint64(0) || lastMask(65) != 1 || !paddingClear([]uint64{^uint64(0), 1}, 65) || paddingClear([]uint64{0, 2}, 65) {
		t.Fatal("masks/words")
	}
}
