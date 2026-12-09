package pauli

import "math/bits"

func transformSizes(name string, n, input, out int) error {
	if err := checkSize(name, n, input); err != nil {
		return err
	}
	return checkSize("out", n, out)
}

// Conjugate writes C P C^dagger for t=C on n qubits into caller Pauli words. SizeMismatchError checks p then out, in qubits, before any output changes. Output storage must not overlap inputs, as with the Rust mutable output borrow.
func Conjugate[A, B, S ~[]uint64](t *Tableau[A], p *Pauli[B], out *Pauli[S]) error {
	if err := transformSizes("p", t.n, p.n, out.n); err != nil {
		return err
	}
	out.phase = conjugateWords(t, p, out.x, out.z)
	return nil
}

// Compose writes the tableau of second first, with first running first, on n qubits. SizeMismatchError checks second then out, in qubits, before changing caller words. Output storage must not overlap either input.
func Compose[A, B, S ~[]uint64](first *Tableau[A], second *Tableau[B], out *Tableau[S]) error {
	if err := transformSizes("second", first.n, second.n, out.n); err != nil {
		return err
	}
	for r := 0; r < 2*first.n; r++ {
		p, err := first.Row(r)
		if err != nil {
			return err
		}
		x, z := out.rowWords(r)
		phase, err := conjugateWords(second, &p, x, z)
		if err != nil {
			return err
		}
		out.setSign(r, phase == PhaseMinusOne)
	}
	return nil
}

func conjugateWords[A, B ~[]uint64](t *Tableau[A], p *Pauli[B], x, z []uint64) (Phase, error) {
	clear(x)
	clear(z)
	acc := Pauli[[]uint64]{t.n, p.phase, x, z}
	for i, px := range p.x {
		acc.phase = acc.phase.add(uint32(bits.OnesCount64(px&p.z[i]) & 3))
	}
	for q := 0; q < t.n; q++ {
		for half, source := range [][]uint64{p.x, p.z} {
			if (source[q/64]>>uint(q%64))&1 != 0 {
				r := half*t.n + q
				row, err := t.Row(r)
				if err != nil {
					return PhaseOne, err
				}
				if err := Product(&acc, &row, &acc); err != nil {
					return PhaseOne, err
				}
			}
		}
	}
	return acc.phase, nil
}
