package pauli

const rowDrawLimit = 1000

// RandomClifford samples uniformly from Sp(2n,2) times 4^n signs on n qubits
// from uniform uint64 rng words: projected X_j,Z_j pairs, then signs.
// InvalidInputError names rng after 1000 rejected draws for one row; out resets to I.
func RandomClifford[T ~[]uint64](out *Tableau[T], rng func() uint64) error {
	for j := 0; j < out.n; j++ {
		if !drawRandomRow(out, j, j, rng, false) || !drawRandomRow(out, out.n+j, j, rng, true) {
			out.reset()
			return &InvalidInputError{Name: "rng", Reason: "1000 draws for one row gave no allowed vector"}
		}
	}
	writeRandomMasked(out.signs, lastMask(2*out.n), rng)
	return nil
}

// RandomPauli draws one of 2*4^n Hermitian Pauli strings on n qubits uniformly
// from uniform uint64 rng words: x words, z words, then the low sign bit.
// Padding is cleared; no error is returned for a valid Pauli.
func RandomPauli[T ~[]uint64](out *Pauli[T], rng func() uint64) error {
	writeRandomMasked(out.x, lastMask(out.n), rng)
	writeRandomMasked(out.z, lastMask(out.n), rng)
	out.phase = PhaseFromExponent(uint32(rng()&1) * 2)
	return nil
}

// RandomPauliNonidentity draws one of 2*(4^n-1) Hermitian Pauli strings on n qubits
// uniformly from uniform uint64 rng words. Each attempt draws x then z; accepted
// letters are followed by one sign word. InvalidInputError names rng after 1000
// identity letter draws; out then holds +I^n, and no sign word is consumed.
func RandomPauliNonidentity[T ~[]uint64](out *Pauli[T], rng func() uint64) error {
	for attempt := 0; attempt < rowDrawLimit; attempt++ {
		writeRandomMasked(out.x, lastMask(out.n), rng)
		writeRandomMasked(out.z, lastMask(out.n), rng)
		if Weight(out) != 0 {
			out.phase = PhaseFromExponent(uint32(rng()&1) * 2)
			return nil
		}
	}
	out.phase = PhaseOne
	return &InvalidInputError{Name: "rng", Reason: "1000 draws gave only identity letters"}
}

func writeRandomMasked(dest []uint64, mask uint64, rng func() uint64) {
	for i := range dest {
		dest[i] = rng()
	}
	dest[len(dest)-1] &= mask
}

func randomRowProduct[T ~[]uint64](out *Tableau[T], a, b int) uint8 {
	ax, az := out.rowWords(a)
	bx, bz := out.rowWords(b)
	return symplecticWords(ax, az, bx, bz)
}

func randomXorRow[T ~[]uint64](out *Tableau[T], dst, src int) {
	dx, dz := out.rowWords(dst)
	sx, sz := out.rowWords(src)
	for i := range dx {
		dx[i] ^= sx[i]
		dz[i] ^= sz[i]
	}
}

func drawRandomRow[T ~[]uint64](out *Tableau[T], dst, pairs int, rng func() uint64, zRow bool) bool {
	for attempt := 0; attempt < rowDrawLimit; attempt++ {
		x, z := out.rowWords(dst)
		writeRandomMasked(x, lastMask(out.n), rng)
		writeRandomMasked(z, lastMask(out.n), rng)
		for i := 0; i < pairs; i++ {
			withZ, withX := randomRowProduct(out, dst, out.n+i), randomRowProduct(out, dst, i)
			if withZ == 1 {
				randomXorRow(out, dst, i)
			}
			if withX == 1 {
				randomXorRow(out, dst, out.n+i)
			}
		}
		candidate := Pauli[[]uint64]{out.n, PhaseOne, x, z}
		if (zRow && randomRowProduct(out, pairs, dst) == 1) || (!zRow && Weight(&candidate) != 0) {
			return true
		}
	}
	return false
}
