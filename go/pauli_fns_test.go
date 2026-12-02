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

func productText(a, b testPauli) (string, error) {
	out := parsePauli("+" + strings.Repeat("I", a.n))
	err := Product(&a, &b, &out)
	return pauliText(out), err
}

func productPauli(a, b testPauli) testPauli { text, _ := productText(a, b); return parsePauli(text) }

func supportText(t *testing.T, a testPauli) string {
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
	adapters := map[string]func(replayRow) (string, error){
		"words":                    func(r replayRow) (string, error) { return fmt.Sprint(Words(r.integer("n"))), nil },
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
		r := replay(t.Errorf, file, function(name), "o", run)
		check(t, r.WorstError == 0, name, r)
		t.Logf("%s: %+v", name, r)
	}
	check(t, len(readFixture(t, "paulis.tsv").Rows) == 3464 && len(readFixture(t, "sizes.tsv").Rows) == 43, "counts")
}

// Given fixture pairs, when multiplied, then the commutation, square and associativity laws hold.
func TestPauliGroupLaws(t *testing.T) {
	table := readFixture(t, "paulis.tsv")
	pairs := [][2]testPauli{}
	for _, cells := range table.Rows {
		r := replayRow{table, cells}
		if function("product")(r) && r.get("o") != "ERROR" {
			pairs = append(pairs, [2]testPauli{parsePauli(r.get("a")), parsePauli(r.get("b"))})
		}
	}
	for i, pair := range pairs {
		a, b := pair[0], pair[1]
		ab, ba := productPauli(a, b), productPauli(b, a)
		s, _ := SymplecticInnerProduct(&a, &b)
		check(t, reflect.DeepEqual(ab.x, ba.x) && reflect.DeepEqual(ab.z, ba.z) && ab.phase == ba.phase.add(2*uint32(s)), "commutation", i)
		aa := productPauli(a, a)
		check(t, aa.phase == a.phase.Mul(a.phase) && Weight(&aa) == 0, "square", i)
		c := pairs[(i*7+3)%len(pairs)][1]
		if c.n == a.n {
			check(t, reflect.DeepEqual(productPauli(ab, c), productPauli(a, productPauli(b, c))), "associativity", i)
		}
	}
}

func constructionError(n int, x, z []uint64) error { _, err := NewPauli(n, PhaseOne, x, z); return err }

func TestPauliConstructionAndLetter(t *testing.T) {
	check(t, reflect.DeepEqual(constructionError(0, nil, nil), &InvalidInputError{"n", "the number of qubits must be 1 to MAX_QUBITS"}), "zero n")
	check(t, reflect.DeepEqual(constructionError(16385, nil, nil), &InvalidInputError{"n", "the number of qubits must be 1 to MAX_QUBITS"}), "large n")
	check(t, reflect.DeepEqual(constructionError(65, []uint64{0}, nil), &SizeMismatchError{"x", 2, 1}), "x size")
	check(t, reflect.DeepEqual(constructionError(1, []uint64{0}, nil), &SizeMismatchError{"z", 1, 0}), "z size")
	check(t, reflect.DeepEqual(constructionError(1, []uint64{2}, []uint64{0}), &InvalidInputError{"x", "a bit at or above the number of qubits is set"}), "x padding")
	check(t, reflect.DeepEqual(constructionError(1, []uint64{0}, []uint64{2}), &InvalidInputError{"x", "a bit at or above the number of qubits is set"}), "z padding")
	check(t, constructionError(16384, make([]uint64, 256), make([]uint64, 256)) == nil && constructionError(1, []uint64{1}, []uint64{0}) == nil, "valid construction")
	p, err := PauliIdentity(3, []uint64{7}, []uint64{9})
	check(t, err == nil && p.N() == 3 && Weight(&p) == 0, err)
	for _, l := range []Letter{LetterI, LetterX, LetterY, LetterZ} {
		check(t, p.SetLetter(2, l) == nil, "set")
		got, err := p.Letter(2)
		check(t, err == nil && got == l && l.String() == string("IXYZ"[l]), l, err)
	}
	p.SetPhase(PhaseI)
	v := p.View()
	check(t, v.Phase() == PhaseI && reflect.DeepEqual(v.X(), p.X()) && reflect.DeepEqual(v.Z(), p.Z()), "view")
	check(t, p.SetLetter(2, LetterY) == nil && p.SetLetter(0, LetterZ) == nil && p.X()[0] == 4 && p.Z()[0] == 5, "words")
	_, err = p.Letter(3)
	check(t, errors.Is(err, ErrInvalidInput) && errors.Is(p.SetLetter(3, LetterX), ErrInvalidInput), "range")
	a, out := parsePauli("+XX"), parsePauli("+III")
	check(t, errors.Is(Product(&a, &a, &out), ErrSizeMismatch), "out size")
	check(t, Words(0) == 0 && Words(1) == 1 && Words(128) == 2 && lastMask(1) == 1 && lastMask(64) == ^uint64(0) && lastMask(65) == 1 && paddingClear([]uint64{^uint64(0), 1}, 65) && !paddingClear([]uint64{0, 2}, 65), "masks/words")
	gates := readFixture(t, "gates.tsv")
	row := replayRow{gates, gates.Rows[0]}
	check(t, all(row) && gateNamed(strings.Fields(row.get("gate"))[0])(row) && len(parseCircuit(t, "H 0;CX 0 1")) == 2 && len(parseCircuit(t, "-")) == 0 && tableauText([]testPauli{p, p}) == pauliText(p)+","+pauliText(p), "replay helpers")
}
