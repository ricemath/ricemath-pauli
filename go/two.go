package pauli

func pairBit(words []uint64, q int) uint64 { return (words[q/64] >> uint(q%64)) & 1 }
func pairSet(words []uint64, q int, v uint64) {
	shift := uint(q % 64)
	words[q/64] = (words[q/64] &^ (uint64(1) << shift)) | (v << shift)
}

func pairRows[T ~[]uint64](t *Tableau[T], a, b int, rule func(uint64, uint64, uint64, uint64) (uint64, uint64, uint64, uint64, uint64)) error {
	if err := NewCX(a, b).Check(t.n); err != nil {
		return err
	}
	for r := 0; r < 2*t.n; r++ {
		x, z := t.rowWords(r)
		xa, za, xb, zb, flip := rule(pairBit(x, a), pairBit(z, a), pairBit(x, b), pairBit(z, b))
		pairSet(x, a, xa)
		pairSet(z, a, za)
		pairSet(x, b, xb)
		pairSet(z, b, zb)
		t.signs[r/64] ^= flip << uint(r%64)
	}
	return nil
}

// ApplyCx conjugates by CX: xt ^= xc, zc ^= zt, s ^= xc zt (xt XOR zc XOR 1). control and target count qubits; InvalidInputError named gate checks indices then inequality before mutation.
func ApplyCx[T ~[]uint64](t *Tableau[T], control, target int) error {
	return pairRows(t, control, target, cxPair)
}

func cxPair(xa, za, xb, zb uint64) (uint64, uint64, uint64, uint64, uint64) {
	return xa, za ^ zb, xb ^ xa, zb, xa & zb & (xb ^ za ^ 1)
}

// ApplyCz conjugates by CZ: za ^= xb, zb ^= xa, s ^= xa xb (za XOR zb). a,b count qubits; InvalidInputError named gate checks indices then inequality before mutation.
func ApplyCz[T ~[]uint64](t *Tableau[T], a, b int) error { return pairRows(t, a, b, czPair) }

func czPair(xa, za, xb, zb uint64) (uint64, uint64, uint64, uint64, uint64) {
	return xa, za ^ xb, xb, zb ^ xa, xa & xb & (za ^ zb)
}

// ApplySwap conjugates by SWAP: (xa,za) <-> (xb,zb), preserving signs. a,b count qubits; InvalidInputError named gate checks indices then inequality before mutation.
func ApplySwap[T ~[]uint64](t *Tableau[T], a, b int) error { return pairRows(t, a, b, swapPair) }

func swapPair(xa, za, xb, zb uint64) (uint64, uint64, uint64, uint64, uint64) {
	return xb, zb, xa, za, 0
}

// ApplyCy conjugates by CY: xt ^= xc, zt ^= xc, zc ^= xt XOR zt; s ^= xc (xt XOR zt) (xt XOR zc). control,target count qubits; InvalidInputError named gate checks indices then inequality before mutation.
func ApplyCy[T ~[]uint64](t *Tableau[T], control, target int) error {
	return pairRows(t, control, target, cyPair)
}

func cyPair(xa, za, xb, zb uint64) (uint64, uint64, uint64, uint64, uint64) {
	return xa, za ^ xb ^ zb, xb ^ xa, zb ^ xa, xa & (xb ^ zb) & (xb ^ za)
}

func iswapPair(xa, za, xb, zb, dag uint64) (uint64, uint64, uint64, uint64, uint64) {
	p := xa ^ xb
	return xb, zb ^ p, xa, za ^ p, p & ((xa & (za ^ dag)) ^ (xb & (zb ^ dag)))
}

// ApplyIswap conjugates by ISWAP: exchange x bits and exchange z bits XOR (xa XOR xb). Sign flips by (xa XOR xb)((xa za) XOR (xb zb)); qubit indices a,b give InvalidInputError named gate before mutation.
func ApplyIswap[T ~[]uint64](t *Tableau[T], a, b int) error {
	return pairRows(t, a, b, func(xa, za, xb, zb uint64) (uint64, uint64, uint64, uint64, uint64) {
		return iswapPair(xa, za, xb, zb, 0)
	})
}

// ApplyIswapDag conjugates by ISWAP^-1, using the ISWAP bit rule with za,zb complemented in its sign formula. a,b count qubits; InvalidInputError named gate checks indices then inequality before mutation.
func ApplyIswapDag[T ~[]uint64](t *Tableau[T], a, b int) error {
	return pairRows(t, a, b, func(xa, za, xb, zb uint64) (uint64, uint64, uint64, uint64, uint64) {
		return iswapPair(xa, za, xb, zb, 1)
	})
}

// ApplySqrtXx conjugates by U=((1+i)I+(1-i)XX)/2: anticommuting rows become i R XX. a,b count qubits; InvalidInputError named gate checks indices then inequality before mutation.
func ApplySqrtXx[T ~[]uint64](t *Tableau[T], a, b int) error { return pairRows(t, a, b, sqrtXxPair) }

func sqrtXxPair(xa, za, xb, zb uint64) (uint64, uint64, uint64, uint64, uint64) {
	if za^zb == 0 {
		return xa, za, xb, zb, 0
	}
	na, nb := xa^1, xb^1
	phase := 9 + xa*za + xb*zb + 2*(za+zb) - na*za - nb*zb
	return na, za, nb, zb, (phase >> 1) & 1
}

// ApplySqrtXxDag conjugates by U^-1, U=((1+i)I+(1-i)XX)/2, using U then X on both qubits. a,b count qubits; InvalidInputError named gate checks indices then inequality before mutation.
func ApplySqrtXxDag[T ~[]uint64](t *Tableau[T], a, b int) error {
	return pairSequence(t, a, b, ApplySqrtXx[T], pairSingle(ApplyX[T]))
}

// pairSequence preserves time order and stops at the first error.
func pairSequence[T ~[]uint64](t *Tableau[T], a, b int, steps ...func(*Tableau[T], int, int) error) error {
	for _, step := range steps {
		if err := step(t, a, b); err != nil {
			return err
		}
	}
	return nil
}

func pairSingle[T ~[]uint64](f func(*Tableau[T], int) error) func(*Tableau[T], int, int) error {
	return func(t *Tableau[T], a, b int) error {
		if err := f(t, a); err != nil {
			return err
		}
		return f(t, b)
	}
}

// ApplySqrtYy conjugates by U=((1+i)I+(1-i)YY)/2 through S^dagger, sqrt(XX), S. a,b count qubits; InvalidInputError named gate checks indices then inequality before mutation.
func ApplySqrtYy[T ~[]uint64](t *Tableau[T], a, b int) error {
	return pairSequence(t, a, b, pairCheck[T], pairSingle(ApplySDag[T]), ApplySqrtXx[T], pairSingle(ApplyS[T]))
}

// ApplySqrtYyDag conjugates by U^-1, U=((1+i)I+(1-i)YY)/2, using U then Y on both qubits. a,b count qubits; InvalidInputError named gate checks indices then inequality before mutation.
func ApplySqrtYyDag[T ~[]uint64](t *Tableau[T], a, b int) error {
	return pairSequence(t, a, b, ApplySqrtYy[T], pairSingle(ApplyY[T]))
}

// ApplySqrtZz conjugates by U=((1+i)I+(1-i)ZZ)/2 through H, sqrt(XX), H. a,b count qubits; InvalidInputError named gate checks indices then inequality before mutation.
func ApplySqrtZz[T ~[]uint64](t *Tableau[T], a, b int) error {
	return pairSequence(t, a, b, pairCheck[T], pairSingle(ApplyH[T]), ApplySqrtXx[T], pairSingle(ApplyH[T]))
}

// ApplySqrtZzDag conjugates by U^-1, U=((1+i)I+(1-i)ZZ)/2, using U then Z on both qubits. a,b count qubits; InvalidInputError named gate checks indices then inequality before mutation.
func ApplySqrtZzDag[T ~[]uint64](t *Tableau[T], a, b int) error {
	return pairSequence(t, a, b, ApplySqrtZz[T], pairSingle(ApplyZ[T]))
}

func pairCheck[T ~[]uint64](t *Tableau[T], a, b int) error { return NewCX(a, b).Check(t.n) }
