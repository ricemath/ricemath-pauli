package pauli

import (
	"strconv"
	"strings"
	"testing"
)

func TestRandomPauliReplay(t *testing.T) {
	t.Logf("random pauli: %+v", replay(t.Errorf, "../data/random_pauli.tsv", all, "text", func(r replayRow) (string, error) {
		n := must(strconv.Atoi(r.get("n")))
		p := emptyPauli(n)
		fields := strings.Split(r.get("words_hex"), ",")
		at := 0
		rng := func() uint64 { v := must(strconv.ParseUint(fields[at], 16, 64)); at++; return v }
		err := map[string]func(*Pauli[[]uint64], func() uint64) error{
			"random_pauli": RandomPauli[[]uint64], "random_pauli_nonidentity": RandomPauliNonidentity[[]uint64],
		}[r.get("function")](&p, rng)
		if at != len(fields) {
			t.Fatal("draw order", at, len(fields))
		}
		if strings.HasPrefix(r.get("text"), "ERR|") {
			requireError(t, err, &InvalidInputError{"rng", "1000 draws gave only identity letters"})
			return "ERR|" + pauliText(p), nil
		}
		return pauliText(p), err
	}))
}

func TestRandomZeroRNGResetsToIdentity(t *testing.T) {
	for _, n := range []int{1, 3, 65} {
		tab := identityTableau(n)
		must(0, ApplyH(&tab, 0))
		calls := 0
		err := RandomClifford(&tab, func() uint64 { calls++; return 0 })
		requireError(t, err, &InvalidInputError{"rng", "1000 draws for one row gave no allowed vector"})
		if tab.String() != identityTableau(n).String() || calls != 2000*Words(n) {
			t.Fatal(tab, calls)
		}
	}
}
