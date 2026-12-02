package pauli

import "math/bits"

// Conjugate writes C P C^dagger for t=C on n qubits into caller Pauli words.
// SizeMismatchError checks p then out, in qubits, before any output changes.
// Output storage must not overlap inputs, as with the Rust mutable output borrow.
func Conjugate[A, B, S ~[]uint64](t *Tableau[A], p *Pauli[B], out *Pauli[S]) error {
	if err := checkSize("p", t.n, p.n); err != nil {
		return err
	}
	if err := checkSize("out", t.n, out.n); err != nil {
		return err
	}
	out.phase = conjugateWords(t, p, out.x, out.z)
	return nil
}

// Compose writes the tableau of second first, with first running first, on n qubits.
// SizeMismatchError checks second then out, in qubits, before changing caller words.
// Output storage must not overlap either input.
func Compose[A, B, S ~[]uint64](first *Tableau[A], second *Tableau[B], out *Tableau[S]) error {
	if err := checkSize("second", first.n, second.n); err != nil {
		return err
	}
	if err := checkSize("out", first.n, out.n); err != nil {
		return err
	}
	for r := 0; r < 2*first.n; r++ {
		p, err := first.Row(r)
		if err != nil {
			return err
		}
		x, z := out.rowWords(r)
		phase := conjugateWords(second, &p, x, z)
		out.setSign(r, phase == PhaseMinusOne)
	}
	return nil
}

func mulWordsAssign(x, z, bx, bz []uint64) uint32 {
	g := 0
	for i, ax := range x {
		az := z[i]
		nx, nz := ax^bx[i], az^bz[i]
		g += bits.OnesCount64(ax&az) + bits.OnesCount64(bx[i]&bz[i]) + 2*bits.OnesCount64(az&bx[i]) - bits.OnesCount64(nx&nz)
		x[i], z[i] = nx, nz
	}
	return uint32((g%4 + 4) % 4)
}

func conjugateWords[A, B ~[]uint64](t *Tableau[A], p *Pauli[B], x, z []uint64) Phase {
	clear(x)
	clear(z)
	overlap := 0
	for i, px := range p.x {
		overlap += bits.OnesCount64(px & p.z[i])
	}
	phase := p.phase.add(uint32(overlap))
	for q := 0; q < t.n; q++ {
		for half, source := range [][]uint64{p.x, p.z} {
			if (source[q/64]>>uint(q%64))&1 != 0 {
				r := half*t.n + q
				rx, rz := t.rowWords(r)
				phase = phase.add(mulWordsAssign(x, z, rx, rz))
				if t.sign(r) {
					phase = phase.add(2)
				}
			}
		}
	}
	return phase
}
