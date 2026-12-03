package pauli

import (
	"errors"
	"io"
	"os"
	"regexp"
	"slices"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-pauli-rust/go/internal/fixture"
)

func TestSynthesisBoundReplay(t *testing.T) {
	r := replay(t.Errorf, "sizes.tsv", function("synthesis_bound"), "o", func(r replayRow) (int, error) { return SynthesisBound(mustInt(r.get("n"))) })
	t.Logf("sizes: %+v", r)
	check(t, r.Rows == 10 && r.ErrorRows == 2, r)
}

func TestSynthesizeReplayAndLargestCounts(t *testing.T) {
	maxima := [3]int{}
	report := replay(t.Errorf, "tableaux.tsv", func(r replayRow) bool { return strings.HasPrefix(r.get("id"), "c") }, "tableau", func(r replayRow) (string, error) {
		src := parsedTableau(r.get("tableau"))
		n := src.n
		work, rebuilt := identityTableau(n), identityTableau(n)
		gates := make([]Gate, must(SynthesisBound(n)))
		m, err := Synthesize(&src, &work, gates)
		if err != nil {
			return "", err
		}
		check(t, m <= len(gates) && work.String() == rebuilt.String() && src.String() == r.get("tableau"), r.get("id"))
		for _, g := range gates[m:] {
			check(t, g == NewH(0), g)
		}
		if n <= 2 {
			maxima[n] = max(maxima[n], m)
		}
		err = ApplyCircuit(&rebuilt, gates[:m])
		return rebuilt.String(), err
	})
	t.Logf("synthesis tableaux: %+v", report)
	check(t, report.Rows == 12112 && report.ErrorRows == 0, report)
	check(t, maxima[1] == 5 && maxima[2] == 15, maxima)
}

func TestSynthesizeErrorsAndIdentityScratch(t *testing.T) {
	src, work := identityTableau(1), identityTableau(2)
	before := work.String()
	gates := make([]Gate, 5)
	for i := range gates {
		gates[i] = NewX(0)
	}
	saved := slices.Clone(gates)
	_, err := Synthesize(&src, &work, gates)
	requireError(t, err, &SizeMismatchError{"work", 1, 2})
	check(t, work.String() == before && slices.Equal(gates, saved), err)
	work = identityTableau(1)
	before = work.String()
	_, err = Synthesize(&src, &work, gates)
	requireError(t, err, &BufferTooSmallError{6, 5})
	check(t, work.String() == before && slices.Equal(gates, saved), err)
	src = identityTableau(2)
	work = identityTableau(2)
	check(t, ApplyCircuit(&work, []Gate{NewH(0), NewY(1)}) == nil, 0)
	gates = make([]Gate, must(SynthesisBound(2)))
	for i := range gates {
		gates[i] = NewSwap(0, 1)
	}
	saved = slices.Clone(gates)
	check(t, must(Synthesize(&src, &work, gates)) == 0 && work.String() == src.String() && slices.Equal(gates, saved), 0)
}

func TestToZBoundToZCircuitReplay(t *testing.T) {
	table := must(fixture.Read("../tests/data/pauli_to_z.tsv"))
	report := replayReport{}
	for _, f := range table.Rows {
		report.Rows++
		n := mustInt(f[1])
		if f[0] == "pauli_to_z_bound" {
			got, err := ToZBound(n)
			if f[3] == "ERROR" {
				report.ErrorRows++
				check(t, err != nil, f)
			} else {
				check(t, err == nil && got == mustInt(f[3]), f)
			}
			continue
		}
		p := parsePauli(f[2])
		gates := make([]Gate, must(ToZBound(n)))
		saved := slices.Clone(gates)
		m, target, err := ToZCircuit(&p, gates)
		if f[3] == "ERROR" {
			report.ErrorRows++
			check(t, err != nil && slices.Equal(gates, saved), f)
			_, _, emptyErr := ToZCircuit(&p, nil)
			var invalid *InvalidInputError
			check(t, errors.As(err, &invalid), f)
			requireError(t, emptyErr, invalid)
			continue
		}
		check(t, err == nil, f, err)
		check(t, slices.Equal(gates[m:], saved[m:]), f)
		short := make([]Gate, 3*Weight(&p)-1)
		before := slices.Clone(short)
		_, _, shortErr := ToZCircuit(&p, short)
		requireError(t, shortErr, &BufferTooSmallError{3 * Weight(&p), len(short)})
		check(t, slices.Equal(short, before), f)
		want := strings.Split(f[3], "|")
		check(t, target == mustInt(want[1]) && slices.Equal(gates[:m], parseCircuit(t, want[0])), f)
		check(t, PropagatePauli(gates[:m], &p) == nil, f)
		expected := emptyPauli(n)
		check(t, expected.SetLetter(target, LetterZ) == nil, f)
		check(t, pauliText(p) == pauliText(expected), f)
	}
	t.Logf("to_z: %+v", report)
	for _, n := range []int{0, 16385} {
		_, err := ToZBound(n)
		check(t, err != nil, n)
	}
}

func TestEveryRustFunctionHasAGoFunction(t *testing.T) {
	ports := map[string]any{
		"words": Words, "weight": Weight[[]uint64], "support": NewSupport[[]uint64], "product": Product[[]uint64, []uint64, []uint64], "symplectic_inner_product": SymplecticInnerProduct[[]uint64, []uint64], "commutes": Commutes[[]uint64, []uint64],
		"tableau_bits_len": TableauBitsLen, "tableau_signs_len": TableauSignsLen, "is_symplectic": IsSymplectic,
		"conjugate": Conjugate[[]uint64, []uint64, []uint64], "compose": Compose[[]uint64, []uint64, []uint64], "inverse": Inverse[[]uint64, []uint64], "conjugate_inverse": ConjugateInverse[[]uint64, []uint64, []uint64],
		"random_clifford": RandomClifford[[]uint64], "random_pauli": RandomPauli[[]uint64], "random_pauli_nonidentity": RandomPauliNonidentity[[]uint64],
		"parse_pauli": ParsePauli, "write_pauli": WritePauli[[]uint64], "parse_pauli_reversed": ParsePauliReversed, "write_pauli_reversed": WritePauliReversed[[]uint64], "parse_pauli_sparse": ParsePauliSparse, "write_pauli_sparse": WritePauliSparse[[]uint64], "parse_tableau": ParseTableau, "write_tableau": WriteTableau[[]uint64],
		"apply_h": ApplyH[[]uint64], "apply_s": ApplyS[[]uint64], "apply_s_dag": ApplySDag[[]uint64], "apply_x": ApplyX[[]uint64], "apply_y": ApplyY[[]uint64], "apply_z": ApplyZ[[]uint64], "apply_sqrt_x": ApplySqrtX[[]uint64], "apply_sqrt_x_dag": ApplySqrtXDag[[]uint64], "apply_sqrt_y": ApplySqrtY[[]uint64], "apply_sqrt_y_dag": ApplySqrtYDag[[]uint64],
		"apply_cx": ApplyCx[[]uint64], "apply_cz": ApplyCz[[]uint64], "apply_swap": ApplySwap[[]uint64], "apply_cy": ApplyCy[[]uint64], "apply_iswap": ApplyIswap[[]uint64], "apply_iswap_dag": ApplyIswapDag[[]uint64], "apply_sqrt_xx": ApplySqrtXx[[]uint64], "apply_sqrt_xx_dag": ApplySqrtXxDag[[]uint64], "apply_sqrt_yy": ApplySqrtYy[[]uint64], "apply_sqrt_yy_dag": ApplySqrtYyDag[[]uint64], "apply_sqrt_zz": ApplySqrtZz[[]uint64], "apply_sqrt_zz_dag": ApplySqrtZzDag[[]uint64],
		"apply_gate": ApplyGate[[]uint64], "apply_circuit": ApplyCircuit[[]uint64], "invert_circuit": InvertCircuit, "cancel_inverse_pairs": CancelInversePairs, "propagate_pauli": PropagatePauli[[]uint64], "propagate_pauli_back": PropagatePauliBack[[]uint64], "synthesis_bound": SynthesisBound, "synthesize": Synthesize[[]uint64, []uint64], "pauli_to_z_bound": ToZBound, "pauli_to_z_circuit": ToZCircuit[[]uint64],
	}
	root := must(os.OpenRoot("../src"))
	defer func() { check(t, root.Close() == nil, "close source root") }()
	seen := map[string]bool{}
	pattern := regexp.MustCompile(`(?m)^pub (?:const )?fn ([a-z_]+)`)
	for _, name := range []string{"circuit", "compose", "inverse", "pauli", "random", "single", "synthesis", "tableau", "tableau_text", "text", "two"} {
		source := must(root.Open(name + ".rs"))
		data := must(io.ReadAll(source))
		check(t, source.Close() == nil, name)
		for _, match := range pattern.FindAllStringSubmatch(strings.SplitN(string(data), "#[cfg(test)]", 2)[0], -1) {
			seen[match[1]] = true
			check(t, ports[match[1]] != nil, match[1])
		}
	}
	for name := range ports {
		check(t, seen[name], name)
	}
	check(t, len(seen) == 56 && len(ports) == 56, len(seen), len(ports))
}
