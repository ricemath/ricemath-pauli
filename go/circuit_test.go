package pauli

import (
	"errors"
	"slices"
	"strings"
	"testing"
)

func TestApplyGateApplyCircuitSynthesizeReplay(t *testing.T) {
	t.Logf("gates: %+v", replay(t, t.Errorf, "gates.tsv", all, "o", func(r replayRow) (string, error) {
		tab := parsedTableau(r.get("tableau"))
		err := ApplyGate(&tab, parseGate(t, r.get("gate")))
		return tab.String(), err
	}))
	maxima := [3]int{}
	t.Logf("tableaux: %+v", replay(t, t.Errorf, "tableaux.tsv", func(r replayRow) bool { return strings.HasPrefix(r.get("id"), "c") }, "tableau", func(r replayRow) (string, error) {
		src := parsedTableau(r.get("tableau"))
		work, rebuilt := identityTableau(src.n), identityTableau(src.n)
		gates := parseCircuit(t, r.get("circuit"))
		for _, g := range gates {
			check(t, ApplyGate(&work, g) == nil, g)
		}
		check(t, ApplyCircuit(&rebuilt, gates) == nil && rebuilt.String() == src.String() && work.String() == rebuilt.String(), r.cells)
		gates = make([]Gate, must(SynthesisBound(src.n)))
		m := must(Synthesize(&src, &work, gates))
		check(t, work.String() == identityTableau(src.n).String() && src.String() == r.get("tableau"), r.cells)
		if src.n <= 2 {
			maxima[src.n] = max(maxima[src.n], m)
		}
		err := ApplyCircuit(&work, gates[:m])
		return work.String(), err
	}))
	check(t, maxima[1] == 5 && maxima[2] == 15, maxima)
}

func TestInvertCircuitCancelInversePairsPropagatePauliToZCircuitReplay(t *testing.T) {
	for _, file := range []string{"circuit_ops", "propagate", "pauli_to_z"} {
		t.Logf("%s: %+v", file, replay(t, t.Errorf, "tests/data/"+file+".tsv", all, "o", func(r replayRow) (string, error) {
			n, name := mustInt(r.get("n")), r.get("function")
			if name == "pauli_to_z_bound" {
				return printed(ToZBound(n))
			}
			if file == "circuit_ops" {
				gates := parseCircuit(t, r.get("circuit"))
				before := slices.Clone(gates)
				out := slices.Repeat([]Gate{NewZ(0)}, len(gates))
				var err error
				if name == "invert_circuit" {
					err = InvertCircuit(n, gates, out)
				} else {
					var m int
					m, err = CancelInversePairs(n, gates)
					out = gates[:m]
				}
				if err != nil {
					check(t, slices.Equal(gates, before) && slices.Equal(out, slices.Repeat([]Gate{NewZ(0)}, len(out))), r.cells)
					return "", err
				}
				check(t, slices.Equal(out, parseCircuit(t, r.get("o"))), r.cells)
				return r.get("o"), nil
			}
			p := parsePauli(r.get("pauli"))
			before := pauliText(p)
			if file == "propagate" {
				apply := PropagatePauli[[]uint64]
				if name == "propagate_pauli_back" {
					apply = PropagatePauliBack[[]uint64]
				}
				err := apply(parseCircuit(t, r.get("circuit")), &p)
				check(t, err == nil || pauliText(p) == before, r.cells)
				return pauliText(p), err
			}
			gates := make([]Gate, must(ToZBound(n)))
			m, target, err := ToZCircuit(&p, gates)
			if err == nil {
				want := strings.Split(r.get("o"), "|")
				check(t, target == mustInt(want[1]) && slices.Equal(gates[:m], parseCircuit(t, want[0])), r.cells)
			}
			return r.get("o"), err
		}))
	}
}

func TestApplyGateErrorNamesAndStorage(t *testing.T) {
	for _, size := range []int{0, 2} {
		requireError(t, InvertCircuit(1, []Gate{NewH(0)}, make([]Gate, size)), &SizeMismatchError{"out", 1, size})
	}
	for _, g := range []Gate{NewS(-1), NewCX(2, 0), NewCZ(0, 2), NewSwap(1, 1), {Kind: GateKind(255)}} {
		tab := identityTableau(2)
		before := tab.String()
		var want *InvalidInputError
		check(t, errors.As(g.Check(2), &want), g)
		if g.Kind < GateCX {
			want.Name = "q"
		}
		requireError(t, InvertCircuit(2, []Gate{g}, nil), g.Check(2))
		requireError(t, ApplyCircuit(&tab, []Gate{NewH(0), g}), g.Check(2))
		check(t, ApplyCircuit(&tab, nil) == nil, g)
		requireError(t, ApplyGate(&tab, g), want)
		check(t, tab.String() == before, g)
	}
}
