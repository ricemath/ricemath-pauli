package pauli

import (
	"errors"
	"fmt"
	"reflect"
	"strings"
	"testing"
)

func check(t *testing.T, ok bool, args ...any) {
	t.Helper()
	if !ok {
		t.Fatal(args...)
	}
}

func productText(a, b Pauli[[]uint64]) (string, error) {
	out := parsePauli("+" + strings.Repeat("I", a.n))
	err := Product(&a, &b, &out)
	return pauliText(out), err
}

func supportText(t *testing.T, a Pauli[[]uint64]) string {
	s, indices := NewSupport(&a), []string{}
	for q, ok := s.Next(); ok; q, ok = s.Next() {
		indices = append(indices, fmt.Sprint(q))
	}
	_, ok := s.Next()
	self, err := Commutes(&a, &a)
	check(t, !ok && len(indices) == Weight(&a) && self && err == nil, "support/self/exhaustion")
	if len(indices) == 0 {
		return "-"
	}
	return strings.Join(indices, ",")
}

// Given oracle rows, when each function runs, then all results match exactly.
func TestPauliReplays(t *testing.T) {
	for _, c := range []struct {
		file, name   string
		rows, errors int
	}{
		{"paulis.tsv", "product", 666, 3},
		{"paulis.tsv", "commutes", 666, 3},
		{"paulis.tsv", "symplectic_inner_product", 666, 3},
		{"paulis.tsv", "weight", 733, 0},
		{"paulis.tsv", "support", 733, 0},
		{"sizes.tsv", "words", 13, 0},
	} {
		adapters := map[string]func(replayRow) (string, error){
			"words":   func(r replayRow) (string, error) { return fmt.Sprint(Words(r.integer("n"))), nil },
			"weight":  func(r replayRow) (string, error) { a := parsePauli(r.get("a")); return fmt.Sprint(Weight(&a)), nil },
			"support": func(r replayRow) (string, error) { return supportText(t, parsePauli(r.get("a"))), nil },
			"product": func(r replayRow) (string, error) { return productText(parsePauli(r.get("a")), parsePauli(r.get("b"))) },
			"commutes": func(r replayRow) (string, error) {
				a, b := parsePauli(r.get("a")), parsePauli(r.get("b"))
				v, err := Commutes(&a, &b)
				return fmt.Sprint(v), err
			},
			"symplectic_inner_product": func(r replayRow) (string, error) {
				a, b := parsePauli(r.get("a")), parsePauli(r.get("b"))
				v, err := SymplecticInnerProduct(&a, &b)
				return fmt.Sprint(v), err
			},
		}
		r := replay(t, c.file, function(c.name), "o", adapters[c.name])
		check(t, r == (replayReport{c.rows, c.errors, 0}), c.name, r)
		t.Logf("%s: %+v", c.name, r)
	}
	check(t, len(readFixture(t, "paulis.tsv").Rows) == 3464 && len(readFixture(t, "sizes.tsv").Rows) == 43, "counts")
}

// Given fixture pairs, when multiplied, then the commutation, square and associativity laws hold.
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
		check(t, reflect.DeepEqual(ab.x, ba.x) && reflect.DeepEqual(ab.z, ba.z) && ab.phase == ba.phase.add(2*uint32(s)), "commutation", i)
		aaText, _ := productText(a, a)
		aa := parsePauli(aaText)
		check(t, aa.phase == a.phase.Mul(a.phase) && Weight(&aa) == 0, "square", i)
		c := pairs[(i*7+3)%len(pairs)][1]
		if c.n == a.n {
			left, _ := productText(ab, c)
			bcText, _ := productText(b, c)
			right, _ := productText(a, parsePauli(bcText))
			check(t, left == right, "associativity", i)
		}
	}
}

func TestPauliConstructionAndLetter(t *testing.T) {
	p, err := PauliIdentity(16384, make([]uint64, 256), make([]uint64, 256))
	check(t, err == nil && p.N() == 16384, err)
	for _, l := range []Letter{LetterI, LetterX, LetterY, LetterZ} {
		check(t, p.SetLetter(16383, l) == nil, "set")
		got, err := p.Letter(16383)
		check(t, got == l && err == nil && l.String() == string("IXYZ"[l]), l, err)
	}
	p.SetPhase(PhaseI)
	v := p.View()
	check(t, v.Phase() == PhaseI && reflect.DeepEqual(v.X(), p.X()) && reflect.DeepEqual(v.Z(), p.Z()), "view")
	_, err = p.Letter(16384)
	check(t, errors.Is(err, ErrInvalidInput) && errors.Is(p.SetLetter(16384, LetterX), ErrInvalidInput), "range")
}

func TestPauliStorageRules(t *testing.T) {
	for _, c := range []struct {
		n    int
		x, z []uint64
		name string
	}{
		{0, nil, nil, "n"},
		{16385, nil, nil, "n"},
		{65, []uint64{0}, nil, "x"},
		{1, []uint64{0}, nil, "z"},
		{1, []uint64{2}, []uint64{0}, "x"},
		{1, []uint64{0}, []uint64{2}, "x"},
	} {
		_, err := NewPauli(c.n, PhaseOne, c.x, c.z)
		var invalid *InvalidInputError
		var size *SizeMismatchError
		check(t, (errors.As(err, &invalid) && invalid.Name == c.name) || (errors.As(err, &size) && size.Name == c.name), c, err)
	}
	p, err := PauliIdentity(3, []uint64{7}, []uint64{9})
	check(t, err == nil && Weight(&p) == 0, err)
	check(t, p.SetLetter(2, LetterY) == nil && p.SetLetter(0, LetterZ) == nil && p.X()[0] == 4 && p.Z()[0] == 5, "letters")
	a, out := parsePauli("+XX"), parsePauli("+III")
	check(t, errors.Is(Product(&a, &a, &out), ErrSizeMismatch), "out size")
	good, err := NewPauli(1, PhaseOne, []uint64{1}, []uint64{0})
	check(t, err == nil && Weight(&good) == 1, err)
	check(t, Words(0) == 0 && Words(1) == 1 && Words(128) == 2 && lastMask(1) == 1 && lastMask(64) == ^uint64(0) && lastMask(65) == 1 && paddingClear([]uint64{^uint64(0), 1}, 65) && !paddingClear([]uint64{0, 2}, 65), "masks/words")
}
