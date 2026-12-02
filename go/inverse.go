package pauli

func bitOfInverse[T ~[]uint64](t *Tableau[T], r, q int, xHalf bool) bool {
	i, row, offset := r%t.n, q, 0
	if xHalf {
		row += t.n
	}
	if r < t.n {
		offset = Words(t.n)
	}
	base := 2*Words(t.n)*row + offset
	return (t.bits[base+i/64]>>uint(i%64))&1 != 0
}

func writeInverseRow[A, S ~[]uint64](t *Tableau[A], out *Tableau[S], r int) {
	x, z := out.rowWords(r)
	clear(x)
	clear(z)
	for q := 0; q < t.n; q++ {
		if bitOfInverse(t, r, q, true) {
			x[q/64] |= 1 << uint(q%64)
		}
		if bitOfInverse(t, r, q, false) {
			z[q/64] |= 1 << uint(q%64)
		}
	}
}

// Inverse writes C^-1 for t=C on n qubits, using the symplectic transpose and corrected signs.
// SizeMismatchError names out (qubits) before any caller words change. Output must not overlap t.
func Inverse[A, S ~[]uint64](t *Tableau[A], out *Tableau[S]) error {
	if err := checkSize("out", t.n, out.n); err != nil {
		return err
	}
	for r := 0; r < 2*t.n; r++ {
		x, z := out.rowWords(r)
		clear(x)
		clear(z)
		k := uint32(0)
		for q := 0; q < t.n; q++ {
			if bitOfInverse(t, r, q, true) && bitOfInverse(t, r, q, false) {
				k++
			}
		}
		for j := 0; j < t.n; j++ {
			for half := 0; half < 2; half++ {
				if bitOfInverse(t, r, j, half == 0) {
					src := half*t.n + j
					rx, rz := t.rowWords(src)
					k += mulWordsAssign(x, z, rx, rz)
					if t.sign(src) {
						k += 2
					}
				}
			}
		}
		out.setSign(r, k%4 == 2)
		writeInverseRow(t, out, r)
	}
	return nil
}

// ConjugateInverse writes C^dagger P C on n qubits, using at least 2 Words(n) scratch words.
// SizeMismatchError checks p then out (qubits); BufferTooSmallError checks work (uint64 words).
// Errors precede output changes. Output and scratch storage must not overlap each other or inputs.
func ConjugateInverse[A, B, S ~[]uint64](t *Tableau[A], p *Pauli[B], out *Pauli[S], work []uint64) error {
	if err := checkSize("p", t.n, p.n); err != nil {
		return err
	}
	if err := checkSize("out", t.n, out.n); err != nil {
		return err
	}
	w := Words(t.n)
	if len(work) < 2*w {
		return &BufferTooSmallError{Needed: 2 * w, Found: len(work)}
	}
	clear(out.x)
	clear(out.z)
	for j := 0; j < t.n; j++ {
		xx, xz := t.rowWords(j)
		zx, zz := t.rowWords(t.n + j)
		out.x[j/64] |= uint64(symplecticWords(p.x, p.z, zx, zz)) << uint(j%64)
		out.z[j/64] |= uint64(symplecticWords(p.x, p.z, xx, xz)) << uint(j%64)
	}
	out.phase = PhaseOne
	phase := conjugateWords(t, out, work[:w], work[w:])
	out.phase = PhaseFromExponent(uint32(p.phase.Exponent()) + 4 - uint32(phase.Exponent()))
	return nil
}
