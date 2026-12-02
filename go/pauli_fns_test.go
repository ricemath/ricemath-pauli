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
	out, _ := PauliIdentity(a.n, make([]uint64, Words(a.n)), make([]uint64, Words(a.n)))
	err := Product(&a, &b, &out)
	return pauliText(out), err
}

func supportText(a Pauli[[]uint64]) string {
	s, indices := NewSupport(&a), []string{}
	for q, ok := s.Next(); ok; q, ok = s.Next() {
		indices = append(indices, fmt.Sprint(q))
	}
	if len(indices) == 0 {
		return "-"
	}
	return strings.Join(indices, ",")
}

// Given the oracle, when each function runs, then all 3464 rows match exactly.
func TestPauliReplays(t *testing.T) {
	for _, name := range []string{"product", "commutes", "symplectic_inner_product", "weight", "support"} {
		r := replay(t, "paulis.tsv", function(name), "o", func(row replayRow) (string, error) {
			a := parsePauli(row.get("a"))
			if name == "weight" {
				return fmt.Sprint(Weight(&a)), nil
			}
			if name == "support" {
				return supportText(a), nil
			}
			b := parsePauli(row.get("b"))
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
		want := map[string]replayReport{"product": {666, 3, 0}, "commutes": {666, 3, 0}, "symplectic_inner_product": {666, 3, 0}, "weight": {733, 0, 0}, "support": {733, 0, 0}}
		check(t, r == want[name], name, r)
		t.Logf("%s: %+v", name, r)
	}
}

func TestWordsReplay(t *testing.T) {
	r := replay(t, "sizes.tsv", function("words"), "o", func(r replayRow) (string, error) { return fmt.Sprint(Words(r.integer("n"))), nil })
	check(t, r == replayReport{13, 0, 0}, r)
	t.Logf("words: %+v", r)
	check(t, len(readFixture(t, "paulis.tsv").Rows) == 3464 && len(readFixture(t, "sizes.tsv").Rows) == 43, "counts")
}

// Given fixture pairs, when multiplied, then the group laws and support/self-commutation hold.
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
	for _, cells := range table.Rows {
		r := replayRow{table, cells}
		if function("weight")(r) {
			a := parsePauli(r.get("a"))
			s, count := NewSupport(&a), 0
			for _, ok := s.Next(); ok; _, ok = s.Next() {
				count++
			}
			self, err := Commutes(&a, &a)
			check(t, count == Weight(&a) && self && err == nil, "support/self")
			_, ok := s.Next()
			check(t, !ok, "fused")
		}
	}
}

func TestPauliConstructionAndLetter(t *testing.T) {
	for _, n := range []int{1, 64, 65, 16384} {
		p, err := PauliIdentity(n, make([]uint64, Words(n)), make([]uint64, Words(n)))
		check(t, err == nil && p.N() == n, err)
		for _, l := range []Letter{LetterI, LetterX, LetterY, LetterZ} {
			check(t, p.SetLetter(n-1, l) == nil, "set")
			got, err := p.Letter(n - 1)
			check(t, got == l && err == nil && l.String() == string("IXYZ"[l]), l, err)
		}
		p.SetPhase(PhaseI)
		v := p.View()
		check(t, v.Phase() == PhaseI && reflect.DeepEqual(v.X(), p.X()) && reflect.DeepEqual(v.Z(), p.Z()), "view")
		_, err = p.Letter(n)
		check(t, errors.Is(err, ErrInvalidInput) && errors.Is(p.SetLetter(n, LetterX), ErrInvalidInput), "range")
	}
}

func TestPauliStorageRules(t *testing.T) {
	for _, c := range []struct {
		n    int
		x, z []uint64
		want error
	}{
		{0, nil, nil, &InvalidInputError{"n", "the number of qubits must be 1 to MAX_QUBITS"}},
		{16385, nil, nil, &InvalidInputError{"n", "the number of qubits must be 1 to MAX_QUBITS"}},
		{65, []uint64{0}, nil, &SizeMismatchError{"x", 2, 1}},
		{1, []uint64{0}, nil, &SizeMismatchError{"z", 1, 0}},
		{1, []uint64{2}, []uint64{0}, &InvalidInputError{"x", "a bit at or above the number of qubits is set"}},
		{1, []uint64{0}, []uint64{2}, &InvalidInputError{"x", "a bit at or above the number of qubits is set"}},
	} {
		_, err := NewPauli(c.n, PhaseOne, c.x, c.z)
		check(t, reflect.DeepEqual(err, c.want), err, c.want)
	}
	p, err := PauliIdentity(3, []uint64{7}, []uint64{9})
	check(t, err == nil && Weight(&p) == 0, err)
	check(t, p.SetLetter(2, LetterY) == nil && p.SetLetter(0, LetterZ) == nil, "set")
	check(t, p.X()[0] == 4 && p.Z()[0] == 5, "words")
	a, out := parsePauli("+XX"), parsePauli("+III")
	check(t, errors.Is(Product(&a, &a, &out), ErrSizeMismatch), "out size")
	good, err := NewPauli(1, PhaseOne, []uint64{1}, []uint64{0})
	check(t, err == nil && Weight(&good) == 1, err)
}

func TestPauliMasksAndWords(t *testing.T) {
	check(t, Words(0) == 0 && Words(1) == 1 && Words(128) == 2 && lastMask(1) == 1 && lastMask(64) == ^uint64(0) && lastMask(65) == 1 && paddingClear([]uint64{^uint64(0), 1}, 65) && !paddingClear([]uint64{0, 2}, 65), "masks/words")
}
