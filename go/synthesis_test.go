package pauli

import (
	"io"
	"os"
	"regexp"
	"strings"
	"testing"
)

func TestEveryRustFunctionHasAGoFunction(t *testing.T) {
	src, work := identityTableau(1), identityTableau(2)
	_, err := Synthesize(&src, &work, nil)
	requireError(t, err, &SizeMismatchError{"work", 1, 2})
	work = identityTableau(1)
	_, err = Synthesize(&src, &work, nil)
	requireError(t, err, &BufferTooSmallError{6, 0})
	check(t, work.String() == src.String(), err)
	gates := [6]Gate{NewZ(0)}
	check(t, ApplyGate(&work, NewH(0)) == nil && must(Synthesize(&src, &work, gates[:])) == 0 && work.String() == src.String() && gates == [6]Gate{NewZ(0)}, "identity scratch and gates")
	t.Logf("sizes: %+v", replay(t.Errorf, "sizes.tsv", function("synthesis_bound"), "o", func(r replayRow) (int, error) { return SynthesisBound(mustInt(r.get("n"))) }))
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
	check(t, len(seen) == 56 && len(ports) == 56, len(seen), len(ports))
}
