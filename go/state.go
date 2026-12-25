package pauli

import "math/bits"

// State is a stabilizer state: a Tableau whose rows 0..n are destabilizers and rows n..2n stabilizers.
type State[T ~[]uint64] struct{ t Tableau[T] }

// Measurement is the result of a measurement. Outcome true is the eigenvalue -1; Random is true when the outcome was not fixed by the state.
type Measurement struct{ Outcome, Random bool }

// StateFromTableau wraps a tableau as a state; no errors.
func StateFromTableau[T ~[]uint64](t Tableau[T]) State[T] { return State[T]{t} }

// N returns the number of qubits; no errors.
func (s State[T]) N() int { return s.t.n }

// Tableau returns the tableau of the state on shared storage; no errors.
func (s State[T]) Tableau() Tableau[T] { return s.t }

// ZeroState writes the state |0...0> on n qubits into caller storage. InvalidInputError names n; SizeMismatchError checks bits then signs before any write.
func ZeroState[T ~[]uint64](n int, b, s T) (State[T], error) {
	t, err := TableauIdentity(n, b, s)
	return State[T]{t}, err
}

// StateWorkLen returns 4 Words(n), in uint64 words, for the work slice; InvalidInputError names n.
func StateWorkLen(n int) (int, error) {
	if err := checkQubits(n); err != nil {
		return 0, err
	}
	return 4 * Words(n), nil
}

// CanonicalRowsLen returns 2 n Words(n), in uint64 words, for the rows of StabilizerCanonicalForm; InvalidInputError names n. The signs need Words(n) words.
func CanonicalRowsLen(n int) (int, error) {
	if err := checkQubits(n); err != nil {
		return 0, err
	}
	return 2 * n * Words(n), nil
}

// ApplyStateGate applies a gate to the state. InvalidInputError names the qubit or gate, before any change.
func ApplyStateGate[T ~[]uint64](s *State[T], gate Gate) error { return ApplyGate(&s.t, gate) }

// ApplyStateCircuit applies the gates in time order. InvalidInputError names gate; the whole list is checked before any change.
func ApplyStateCircuit[T ~[]uint64](s *State[T], gates []Gate) error {
	return ApplyCircuit(&s.t, gates)
}

// mulWordsAssign sets a = a*b on x and z words and returns the phase exponent of the product, 0 to 3.
func mulWordsAssign(ax, az, bx, bz []uint64) uint32 {
	g := 0
	for i := range ax {
		a1, a2, b1, b2 := ax[i], az[i], bx[i], bz[i]
		x, z := a1^b1, a2^b2
		g += bits.OnesCount64(a1&a2) + bits.OnesCount64(b1&b2) + 2*bits.OnesCount64(a2&b1) - bits.OnesCount64(x&z)
		ax[i], az[i] = x, z
	}
	return uint32((g%4 + 4) % 4)
}

func (s *State[T]) signBit(r int) uint32 { return uint32((s.t.signs[r/64] >> uint(r%64)) & 1) } //nolint:gosec // The value is masked to one bit.

func halves(work []uint64, w int) (x, z []uint64) { return work[:w], work[w : 2*w] }

func (s *State[T]) mulRow(a, b int, work []uint64) {
	w := Words(s.t.n)
	wx, wz := halves(work, w)
	bx, bz := s.t.rowWords(b)
	copy(wx, bx)
	copy(wz, bz)
	k := 2*s.signBit(a) + 2*s.signBit(b)
	ax, az := s.t.rowWords(a)
	g := mulWordsAssign(ax, az, wx, wz)
	s.t.setSign(a, (k+g)%4 >= 2)
}

func checkStateWork(n int, work []uint64) error {
	if need := 4 * Words(n); len(work) < need {
		return &BufferTooSmallError{Needed: need, Found: len(work)}
	}
	return nil
}

func checkStatePauli[P ~[]uint64](n int, p *Pauli[P], work []uint64) (bool, error) {
	if err := checkSize("pauli", n, p.n); err != nil {
		return false, err
	}
	if p.phase.Exponent()%2 != 0 {
		return false, &InvalidInputError{Name: "pauli", Reason: "the Pauli string must be Hermitian (phase +1 or -1)"}
	}
	if err := checkStateWork(n, work); err != nil {
		return false, err
	}
	return p.phase.Exponent() == 2, nil
}

func (s *State[T]) anticommutes(r int, px, pz []uint64) bool {
	rx, rz := s.t.rowWords(r)
	return symplecticWords(rx, rz, px, pz) == 1
}

func (s *State[T]) fixedOutcome(px, pz []uint64, pMinus bool, work []uint64) bool {
	n := s.t.n
	ax, az := halves(work, Words(n))
	clear(ax)
	clear(az)
	k := uint32(0)
	for i := 0; i < n; i++ {
		if s.anticommutes(i, px, pz) {
			sx, sz := s.t.rowWords(n + i)
			k += 2*s.signBit(n+i) + mulWordsAssign(ax, az, sx, sz)
		}
	}
	return (k%4 >= 2) != pMinus
}

func (s *State[T]) measureWords(px, pz []uint64, pMinus, randomBit bool, work []uint64) Measurement {
	n := s.t.n
	pivot := -1
	for r := n; r < 2*n && pivot < 0; r++ {
		if s.anticommutes(r, px, pz) {
			pivot = r
		}
	}
	if pivot < 0 {
		return Measurement{Outcome: s.fixedOutcome(px, pz, pMinus, work)}
	}
	for r := 0; r < 2*n; r++ {
		if r != pivot && r != pivot-n && s.anticommutes(r, px, pz) {
			s.mulRow(r, pivot, work)
		}
	}
	wx, wz := halves(work, Words(n))
	sx, sz := s.t.rowWords(pivot)
	copy(wx, sx)
	copy(wz, sz)
	sign := s.signBit(pivot) == 1
	dx, dz := s.t.rowWords(pivot - n)
	copy(dx, wx)
	copy(dz, wz)
	s.t.setSign(pivot-n, sign)
	copy(sx, px)
	copy(sz, pz)
	s.t.setSign(pivot, pMinus != randomBit)
	return Measurement{Outcome: randomBit, Random: true}
}

// MeasureZ measures qubit in the Z basis. A random outcome copies randomBit. InvalidInputError names qubit; BufferTooSmallError names work (needs StateWorkLen words). Inputs are checked before any write.
func MeasureZ[T ~[]uint64](s *State[T], qubit int, randomBit bool, work []uint64) (Measurement, error) {
	n := s.t.n
	if err := checkQubit("qubit", qubit, n); err != nil {
		return Measurement{}, err
	}
	if err := checkStateWork(n, work); err != nil {
		return Measurement{}, err
	}
	w := Words(n)
	px, pz := halves(work[2*w:], w)
	clear(px)
	clear(pz)
	pz[qubit/64] = 1 << uint(qubit%64)
	return s.measureWords(px, pz, false, randomBit, work[:2*w]), nil
}

// MeasurePauli measures a Hermitian Pauli string (phase +1 or -1). SizeMismatchError names pauli; InvalidInputError names pauli for an imaginary phase; BufferTooSmallError names work. Inputs are checked before any write.
func MeasurePauli[T, P ~[]uint64](s *State[T], p *Pauli[P], randomBit bool, work []uint64) (Measurement, error) {
	minus, err := checkStatePauli(s.t.n, p, work)
	if err != nil {
		return Measurement{}, err
	}
	return s.measureWords(p.x, p.z, minus, randomBit, work), nil
}

// Expectation returns the expectation of a Hermitian Pauli string: -1, 0 or 1. The state does not change. Errors as for MeasurePauli.
func Expectation[T, P ~[]uint64](s *State[T], p *Pauli[P], work []uint64) (int8, error) {
	minus, err := checkStatePauli(s.t.n, p, work)
	if err != nil {
		return 0, err
	}
	n := s.t.n
	for r := n; r < 2*n; r++ {
		if s.anticommutes(r, p.x, p.z) {
			return 0, nil
		}
	}
	if s.fixedOutcome(p.x, p.z, minus, work) {
		return -1, nil
	}
	return 1, nil
}

// ResetZ measures qubit in the Z basis and applies X when the outcome is -1. Errors as for MeasureZ.
func ResetZ[T ~[]uint64](s *State[T], qubit int, randomBit bool, work []uint64) (Measurement, error) {
	m, err := MeasureZ(s, qubit, randomBit, work)
	if err != nil {
		return m, err
	}
	if m.Outcome {
		err = ApplyGate(&s.t, Gate{Kind: GateX, A: qubit})
	}
	return m, err
}

func columnBit(rows []uint64, w, r, c, n int) bool {
	word, bit := c/64, uint(c%64)
	if c >= n {
		word, bit = w+(c-n)/64, uint((c-n)%64)
	}
	return (rows[2*w*r+word]>>bit)&1 == 1
}

func signAt(signs []uint64, i int) uint32 { return uint32((signs[i/64] >> uint(i%64)) & 1) } //nolint:gosec // The value is masked to one bit.
func flipSign(signs []uint64, i int)      { signs[i/64] ^= 1 << uint(i%64) }

// StabilizerCanonicalForm writes the reduced row echelon form of the n stabilizers: rows (2 n Words(n) words, x then z per row) and signs (Words(n) words, one bit per row). SizeMismatchError names rows then signs; inputs are checked before any write. The form is unique for a state.
func StabilizerCanonicalForm[T ~[]uint64](s *State[T], rows, signs []uint64) error {
	n, w := s.t.n, Words(s.t.n)
	if err := checkSize("rows", 2*n*w, len(rows)); err != nil {
		return err
	}
	if err := checkSize("signs", w, len(signs)); err != nil {
		return err
	}
	copy(rows, s.t.bits[2*w*n:])
	clear(signs)
	for i := 0; i < n; i++ {
		if s.signBit(n+i) == 1 {
			flipSign(signs, i)
		}
	}
	r := 0
	for c := 0; c < 2*n; c++ {
		p := -1
		for i := r; i < n && p < 0; i++ {
			if columnBit(rows, w, i, c, n) {
				p = i
			}
		}
		if p < 0 {
			continue
		}
		if p != r {
			for k := 0; k < 2*w; k++ {
				rows[2*w*r+k], rows[2*w*p+k] = rows[2*w*p+k], rows[2*w*r+k]
			}
			if signAt(signs, r) != signAt(signs, p) {
				flipSign(signs, r)
				flipSign(signs, p)
			}
		}
		for i := 0; i < n; i++ {
			if i != r && columnBit(rows, w, i, c, n) {
				ra, rb := rows[2*w*i:2*w*(i+1)], rows[2*w*r:2*w*(r+1)]
				sa, sb := signAt(signs, i), signAt(signs, r)
				g := mulWordsAssign(ra[:w], ra[w:], rb[:w], rb[w:])
				if ((2*(sa+sb)+g)%4 >= 2) != (sa == 1) {
					flipSign(signs, i)
				}
			}
		}
		r++
	}
	return nil
}

// StatesEqual reports whether a and b are the same state: each stabilizer of a has expectation +1 in b. SizeMismatchError names b; BufferTooSmallError names work. Neither state changes.
func StatesEqual[A, B ~[]uint64](a *State[A], b *State[B], work []uint64) (bool, error) {
	n := a.t.n
	if err := checkSize("b", n, b.t.n); err != nil {
		return false, err
	}
	if err := checkStateWork(n, work); err != nil {
		return false, err
	}
	for i := n; i < 2*n; i++ {
		sx, sz := a.t.rowWords(i)
		for r := n; r < 2*n; r++ {
			if b.anticommutes(r, sx, sz) {
				return false, nil
			}
		}
		if b.fixedOutcome(sx, sz, a.signBit(i) == 1, work[:2*Words(n)]) {
			return false, nil
		}
	}
	return true, nil
}
