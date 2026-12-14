package pauli

import (
	"cmp"
	"errors"
	"fmt"
	"reflect"
	"strconv"
	"strings"
	"testing"
)

// errEqual compares the pointed-to values of two error pointers of the same type.
func errEqual(a, b error) bool {
	va, vb := reflect.ValueOf(a), reflect.ValueOf(b)
	if va.Kind() != reflect.Pointer || vb.Kind() != reflect.Pointer || va.IsNil() || vb.IsNil() {
		return false
	}
	return reflect.DeepEqual(va.Elem().Interface(), vb.Elem().Interface())
}

func errsEqual(got, want []error) bool {
	for i := range got {
		if !errEqual(got[i], want[i]) {
			return false
		}
	}
	return true
}

func check(t *testing.T, ok bool, args ...any) {
	if !ok {
		t.Fatal(args...)
	}
}

func productText(a, b Pauli[[]uint64]) (string, error) {
	out := parsePauli("+" + strings.Repeat("I", a.n))
	err := Product(&a, &b, &out)
	return pauliText(out), err
}

var productPauli = func(a, b Pauli[[]uint64]) Pauli[[]uint64] {
	text, err := productText(a, b)
	if err != nil {
		panic(err)
	}
	return parsePauli(text)
}

func supportText(t *testing.T, a Pauli[[]uint64]) string {
	s, indices := NewSupport(&a), []string{}
	for q, ok := s.Next(); ok; q, ok = s.Next() {
		indices = append(indices, fmt.Sprint(q))
	}
	self, err := Commutes(&a, &a)
	check(t, len(indices) == Weight(&a) && self && err == nil, "support/self/exhaustion")
	return cmp.Or(strings.Join(indices, ","), "-")
}

func TestPauliReplays(t *testing.T) {
	adapters := map[string]func(replayRow) (string, error){
		"words":                    func(r replayRow) (string, error) { return fmt.Sprint(Words(must(strconv.Atoi(r.get("n"))))), nil },
		"weight":                   func(r replayRow) (string, error) { a := parsePauli(r.get("a")); return fmt.Sprint(Weight(&a)), nil },
		"support":                  func(r replayRow) (string, error) { return supportText(t, parsePauli(r.get("a"))), nil },
		"product":                  func(r replayRow) (string, error) { return productText(parsePauli(r.get("a")), parsePauli(r.get("b"))) },
		"commutes":                 pairReplay(Commutes[[]uint64, []uint64]),
		"symplectic_inner_product": pairReplay(SymplecticInnerProduct[[]uint64, []uint64]),
	}
	for name, run := range adapters {
		file := "paulis.tsv"
		if name == "words" {
			file = "sizes.tsv"
		}
		r := replay(t, t.Errorf, file, function(name), "o", run)
		t.Logf("%s: %+v", name, r)
	}
	check(t, len(readFixture(t, "paulis.tsv").Rows) == 3464 && len(readFixture(t, "sizes.tsv").Rows) == 43, "counts")
	var messages []string
	r := replay(t, func(f string, a ...any) { messages = append(messages, fmt.Sprintf(f, a...)) }, "sizes.tsv", function("words"), "o", func(row replayRow) (float64, error) {
		return float64(must(strconv.Atoi(row.get("o")))) * (1 + 1e-6), nil
	})
	check(t, len(messages) == 1 && strings.HasPrefix(messages[0], "failed rows") && r.WorstError == 1, messages, r)
}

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
		ab, ba := productPauli(a, b), productPauli(b, a)
		s, spErr := SymplecticInnerProduct(&a, &b)
		check(t, spErr == nil, "symplectic", i)
		check(t, reflect.DeepEqual(ab.x, ba.x) && reflect.DeepEqual(ab.z, ba.z) && ab.phase == ba.phase.add(2*uint32(s)), "commutation", i)
		check(t, pauliText(productPauli(a, a)) == []string{"+", "+i", "-", "-i"}[a.phase.Mul(a.phase).Exponent()]+strings.Repeat("I", a.n), "square", i)
		c := pairs[(i*7+3)%len(pairs)][1]
		if c.n == a.n {
			check(t, reflect.DeepEqual(productPauli(ab, c), productPauli(a, productPauli(b, c))), "associativity", i)
		}
	}
}

func constructionError(n int, x, z []uint64) error { _, err := NewPauli(n, PhaseOne, x, z); return err }

func TestPauliConstructionAndLetter(t *testing.T) {
	check(t, errsEqual([]error{constructionError(0, nil, nil), constructionError(16385, nil, nil)}, []error{&InvalidInputError{"n", "the number of qubits must be 1 to MAX_QUBITS"}, &InvalidInputError{"n", "the number of qubits must be 1 to MAX_QUBITS"}}), "constructor checks")
	check(t, errsEqual([]error{constructionError(65, []uint64{0}, nil), constructionError(1, []uint64{0}, nil)}, []error{&SizeMismatchError{"x", 2, 1}, &SizeMismatchError{"z", 1, 0}}), "constructor checks")
	check(t, errsEqual([]error{constructionError(1, []uint64{2}, []uint64{0}), constructionError(1, []uint64{0}, []uint64{2})}, []error{&InvalidInputError{"x", "a bit at or above the number of qubits is set"}, &InvalidInputError{"x", "a bit at or above the number of qubits is set"}}), "constructor checks")
	check(t, constructionError(16384, make([]uint64, 256), make([]uint64, 256)) == nil && constructionError(1, []uint64{1}, []uint64{0}) == nil, "valid construction")
	p, idErr := PauliIdentity(3, []uint64{7}, []uint64{9})
	check(t, idErr == nil, "identity")
	for _, l := range []Letter{LetterI, LetterX, LetterY, LetterZ} {
		check(t, p.SetLetter(2, l) == nil, "set")
		got, err := p.Letter(2)
		check(t, err == nil && got == l && l.String() == string("IXYZ"[l]), l, err)
	}
	p.SetPhase(PhaseI)
	check(t, p.View().Phase() == PhaseI && reflect.DeepEqual(p.View().X(), p.X()) && reflect.DeepEqual(p.View().Z(), p.Z()), "view")
	check(t, p.N() == 3 && p.SetLetter(2, LetterY) == nil && p.SetLetter(0, LetterZ) == nil && p.X()[0] == 4 && p.Z()[0] == 5, "words")
	_, err := p.Letter(3)
	check(t, errors.Is(err, ErrInvalidInput) && errors.Is(p.SetLetter(3, LetterX), ErrInvalidInput), "range")
	a, out := parsePauli("+XX"), parsePauli("+III")
	check(t, errors.Is(Product(&a, &a, &out), ErrSizeMismatch), "out size")
	check(t, [3]int{Words(0), Words(1), Words(128)} == [3]int{0, 1, 2} && [3]uint64{lastMask(1), lastMask(64), lastMask(65)} == [3]uint64{1, ^uint64(0), 1} && paddingClear([]uint64{^uint64(0), 1}, 65) && !paddingClear([]uint64{0, 2}, 65), "masks/words")
	gates := readFixture(t, "gates.tsv")
	row := replayRow{gates, gates.Rows[0]}
	check(t, all(row) && gateNamed(strings.Fields(row.get("gate"))[0])(row) && len(parseCircuit(t, "H 0;CX 0 1")) == 2 && len(parseCircuit(t, "-")) == 0 && tableauText([]Pauli[[]uint64]{p, p}) == pauliText(p)+","+pauliText(p), "replay helpers")
}
