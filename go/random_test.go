package pauli

import (
	"errors"
	"slices"
	"strconv"
	"strings"
	"testing"
)

func splitmixWords(seed uint64) func() uint64 {
	return func() uint64 {
		seed += 0x9e3779b97f4a7c15
		z := seed
		z = (z ^ (z >> 30)) * 0xbf58476d1ce4e5b9
		z = (z ^ (z >> 27)) * 0x94d049bb133111eb
		return z ^ (z >> 31)
	}
}

func TestRandomPauliReplay(t *testing.T) {
	report := replay(t.Errorf, "../data/random_pauli.tsv", all, "text", func(r replayRow) (string, error) {
		n := must(strconv.Atoi(r.get("n")))
		p := must(PauliIdentity(n, make([]uint64, Words(n)), make([]uint64, Words(n))))
		fields := strings.Split(r.get("words_hex"), ",")
		at := 0
		rng := func() uint64 { v := must(strconv.ParseUint(fields[at], 16, 64)); at++; return v }
		var err error
		if r.get("function") == "random_pauli" {
			err = RandomPauli(&p, rng)
		} else {
			err = RandomPauliNonidentity(&p, rng)
		}
		if at != len(fields) {
			t.Fatal("draw order", at, len(fields))
		}
		if strings.HasPrefix(r.get("text"), "ERR|") {
			var ie *InvalidInputError
			if !errors.As(err, &ie) || ie.Name != "rng" {
				t.Fatal(err)
			}
			return "ERR|" + pauliText(p), nil
		}
		return pauliText(p), err
	})
	t.Logf("random pauli: %+v", report)
	if report.Rows != 50 {
		t.Fatal(report)
	}
}

func TestRandomCliffordUniform(t *testing.T) {
	table := readFixture(t, "tableaux.tsv")
	for _, tc := range []struct {
		prefix           string
		n, bins, samples int
		seed             uint64
		limit            float64
	}{
		{"c1-", 1, 24, 24000, 1, 60}, {"c2-", 2, 11520, 1152000, 2, 12430},
	} {
		t.Run(tc.prefix, func(t *testing.T) {
			index := make(map[string]int, tc.bins)
			for _, cells := range table.Rows {
				r := replayRow{table, cells}
				if strings.HasPrefix(r.get("id"), tc.prefix) {
					index[r.get("tableau")] = len(index)
				}
			}
			if len(index) != tc.bins {
				t.Fatal(len(index))
			}
			counts := make([]int, tc.bins)
			tab := identityTableau(tc.n)
			rng := splitmixWords(tc.seed)
			for i := 0; i < tc.samples; i++ {
				if err := RandomClifford(&tab, rng); err != nil {
					t.Fatal(err)
				}
				slot, ok := index[tab.String()]
				if !ok {
					t.Fatal("not a fixture tableau", tab.String())
				}
				counts[slot]++
			}
			expected := float64(tc.samples) / float64(tc.bins)
			chi := 0.0
			for _, c := range counts {
				if c == 0 {
					t.Fatal("missed bin")
				}
				delta := float64(c) - expected
				chi += delta * delta / expected
			}
			t.Logf("%s: samples=%d bins=%d chi=%f", tc.prefix, tc.samples, tc.bins, chi)
			if chi >= tc.limit {
				t.Fatal(chi)
			}
		})
	}
}

func TestRandomCliffordLargerNSymplecticAndSameSeed(t *testing.T) {
	for _, tc := range []struct {
		n    int
		seed uint64
	}{{1, 11}, {2, 22}, {3, 33}, {10, 1010}, {65, 6565}} {
		n := tc.n
		a, b := identityTableau(n), identityTableau(n)
		ra, rb := splitmixWords(tc.seed), splitmixWords(tc.seed)
		for i := 0; i < 20; i++ {
			if err := RandomClifford(&a, ra); err != nil {
				t.Fatal(err)
			}
			if err := RandomClifford(&b, rb); err != nil {
				t.Fatal(err)
			}
			if !must(IsSymplectic(n, a.bits)) || a.String() != b.String() {
				t.Fatal("symplectic or reproducibility", n, i)
			}
		}
	}
}

func TestRandomZeroRNGResetsToIdentity(t *testing.T) {
	for _, n := range []int{1, 3, 65} {
		tab := identityTableau(n)
		rng := splitmixWords(7)
		if err := RandomClifford(&tab, rng); err != nil {
			t.Fatal(err)
		}
		calls := 0
		zero := func() uint64 { calls++; return 0 }
		err := RandomClifford(&tab, zero)
		var ie *InvalidInputError
		if !errors.As(err, &ie) || ie.Name != "rng" || ie.Reason != "1000 draws for one row gave no allowed vector" || tab.String() != identityTableau(n).String() || calls != 2000*Words(n) {
			t.Fatal(err, calls)
		}
		p := must(PauliIdentity(n, make([]uint64, Words(n)), make([]uint64, Words(n))))
		p.SetPhase(PhaseMinusOne)
		calls = 0
		err = RandomPauliNonidentity(&p, zero)
		if !errors.As(err, &ie) || ie.Name != "rng" || p.phase != PhaseOne || calls != 2000*Words(n) {
			t.Fatal(err, calls)
		}
	}
}

func TestRandomRedrawsRejectedRow(t *testing.T) {
	for _, words := range [][]uint64{{0, 0, 11, 12, 2, 3, 5}, {1, 0, 1, 0, 0, 1, 0}} {
		tab := identityTableau(1)
		at := 0
		rng := func() uint64 { v := words[at]; at++; return v }
		if err := RandomClifford(&tab, rng); err != nil {
			t.Fatal(err)
		}
		if at != len(words) || !slices.Equal(tab.bits, identityTableau(1).bits) || tab.signs[0] != words[len(words)-1]&3 {
			t.Fatal(tab, at)
		}
	}
}
