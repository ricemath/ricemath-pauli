package pauli

import "math/bits"

// Letter encodes I=(0,0), X=(1,0), Y=(1,1), Z=(0,1); dimensionless, no errors.
type Letter int

// Letter constants encode the dimensionless bit pairs; no errors.
const (
	LetterI Letter = iota // LetterI is identity (0,0); dimensionless, no errors.
	LetterX               // LetterX is X (1,0); dimensionless, no errors.
	LetterY               // LetterY is Y (1,1); dimensionless, no errors.
	LetterZ               // LetterZ is Z (0,1); dimensionless, no errors.
)

// String returns I, X, Y or Z; dimensionless, invalid values return "?".
func (l Letter) String() string {
	if l < LetterI || l > LetterZ {
		return "?"
	}
	return string("IXYZ"[l])
}

// Pauli represents i^(k+|x&z|) X^x Z^z on caller-owned words; n counts qubits.
// Construct with NewPauli or PauliIdentity for checked sizes and padding.
// Caller storage must retain its size and zero padding for the value's lifetime.
type Pauli[T ~[]uint64] struct {
	n     int
	phase Phase
	x, z  T
}

// Words returns ceil(n/64) in words for a nonnegative bit count; no errors.
func Words(n int) int { return n/64 + min(n%64, 1) }

func lastMask(n int) uint64 {
	if n%64 == 0 {
		return ^uint64(0)
	}
	return (uint64(1) << uint(n%64)) - 1
}
func paddingClear(w []uint64, n int) bool { return len(w) == 0 || w[len(w)-1] & ^lastMask(n) == 0 }
func pauliSizes(n, x, z int) error {
	if err := checkQubits(n); err != nil {
		return err
	}
	if err := checkSize("x", Words(n), x); err != nil {
		return err
	}
	return checkSize("z", Words(n), z)
}

// NewPauli constructs i^phase times n letters; n is qubits and buffers are words.
// Checks n, x length, z length, padding in order; errors are InvalidInputError or SizeMismatchError.
func NewPauli[T ~[]uint64](n int, phase Phase, x, z T) (Pauli[T], error) {
	if err := pauliSizes(n, len(x), len(z)); err != nil {
		return Pauli[T]{}, err
	}
	if !paddingClear(x, n) || !paddingClear(z, n) {
		return Pauli[T]{}, &InvalidInputError{Name: "x", Reason: "a bit at or above the number of qubits is set"}
	}
	return Pauli[T]{n, phase, x, z}, nil
}

// PauliIdentity clears caller words to +I^n; n counts qubits.
// Checks n then x/z lengths before writing; errors match NewPauli except padding is cleared.
//
//nolint:revive // The required public API matches the task specification.
func PauliIdentity[T ~[]uint64](n int, x, z T) (Pauli[T], error) {
	if err := pauliSizes(n, len(x), len(z)); err != nil {
		return Pauli[T]{}, err
	}
	clear(x)
	clear(z)
	return Pauli[T]{n, PhaseOne, x, z}, nil
}

// N returns n in qubits; no errors.
func (p Pauli[T]) N() int { return p.n }

// Phase returns the factor i^k, dimensionless; no errors.
func (p Pauli[T]) Phase() Phase { return p.phase }

// X returns ceil(n/64) x words; no errors. Preserve padding when modifying storage.
func (p Pauli[T]) X() []uint64 { return p.x }

// Z returns ceil(n/64) z words; no errors. Preserve padding when modifying storage.
func (p Pauli[T]) Z() []uint64 { return p.z }

// View borrows the same words and copies n and phase; no errors, units unchanged.
func (p Pauli[T]) View() Pauli[[]uint64] { return Pauli[[]uint64]{p.n, p.phase, p.x, p.z} }

// SetPhase replaces i^k without changing letters; dimensionless, no errors.
func (p *Pauli[T]) SetPhase(phase Phase) { p.phase = phase }

// Letter decodes (x_q,z_q) at a qubit index; InvalidInputError names q outside [0,n).
func (p Pauli[T]) Letter(q int) (Letter, error) {
	if err := checkQubit("q", q, p.n); err != nil {
		return LetterI, err
	}
	return Letter([]int{0, 1, 3, 2}[((p.x[q/64]>>uint(q%64))&1)+2*((p.z[q/64]>>uint(q%64))&1)]), nil
}

// SetLetter replaces (x_q,z_q), preserving phase; q is a qubit index.
// InvalidInputError names q outside [0,n), or letter outside I..Z; checks precede writes.
func (p *Pauli[T]) SetLetter(q int, l Letter) error {
	if err := checkQubit("q", q, p.n); err != nil {
		return err
	}
	if l < LetterI || l > LetterZ {
		return &InvalidInputError{Name: "letter", Reason: "unknown Pauli letter"}
	}
	v := []uint64{0, 1, 3, 2}[l]
	w, b := q/64, uint(q%64)
	p.x[w] = (p.x[w] & ^(uint64(1) << b)) | ((v & 1) << b)
	p.z[w] = (p.z[w] & ^(uint64(1) << b)) | ((v >> 1) << b)
	return nil
}

// Weight returns |x OR z| in qubits, ignoring phase; no errors.
func Weight[T ~[]uint64](p *Pauli[T]) int {
	sum := 0
	for i, x := range p.x {
		sum += bits.OnesCount64(x | p.z[i])
	}
	return sum
}

// Support iterates nonidentity qubit indices in ascending order, without allocation; no errors.
type Support[T ~[]uint64] struct {
	x, z    T
	word    int
	pending uint64
}

// NewSupport selects bits of x OR z; indices count qubits, no errors.
func NewSupport[T ~[]uint64](p *Pauli[T]) Support[T] { return Support[T]{p.x, p.z, 0, p.x[0] | p.z[0]} }

// Next returns the next occupied qubit and true, or (0,false) forever at exhaustion; no errors.
func (s *Support[T]) Next() (int, bool) {
	for s.pending == 0 {
		if s.word >= len(s.x)-1 {
			s.word = len(s.x)
			return 0, false
		}
		s.word++
		s.pending = s.x[s.word] | s.z[s.word]
	}
	q := s.word*64 + bits.TrailingZeros64(s.pending)
	s.pending &= s.pending - 1
	return q, true
}

// Product writes out=a*b with x=ax XOR bx, z=az XOR bz and phase
// ka+kb+|ax&az|+|bx&bz|+2|az&bx|-|x&z| mod 4 (dimensionless).
// SizeMismatchError checks b then out qubit counts before writes. Output must not alias inputs.
func Product[A, B, C ~[]uint64](a *Pauli[A], b *Pauli[B], out *Pauli[C]) error {
	if err := checkSize("b", a.n, b.n); err != nil {
		return err
	}
	if err := checkSize("out", a.n, out.n); err != nil {
		return err
	}
	phase := a.phase.Mul(b.phase)
	copy(out.x, a.x)
	copy(out.z, a.z)
	g := 0
	for i, ax := range out.x {
		az, bx, bz := out.z[i], b.x[i], b.z[i]
		x, z := ax^bx, az^bz
		g += bits.OnesCount64(ax&az) + bits.OnesCount64(bx&bz) + 2*bits.OnesCount64(az&bx) - bits.OnesCount64(x&z)
		out.x[i], out.z[i] = x, z
	}
	out.phase = phase.add(uint32((g%4 + 4) % 4))
	return nil
}

// SymplecticInnerProduct returns (|ax&bz|+|az&bx|) mod 2, dimensionless.
// SizeMismatchError names b when qubit counts differ; phases are ignored.
func SymplecticInnerProduct[A, B ~[]uint64](a *Pauli[A], b *Pauli[B]) (uint8, error) {
	if err := checkSize("b", a.n, b.n); err != nil {
		return 0, err
	}
	s := 0
	for i, x := range a.x {
		s ^= bits.OnesCount64((x&b.z[i])^(a.z[i]&b.x[i])) & 1
	}
	return uint8(s), nil
}

// Commutes reports a*b=b*a (symplectic parity zero), dimensionless.
// SizeMismatchError names b when qubit counts differ.
func Commutes[A, B ~[]uint64](a *Pauli[A], b *Pauli[B]) (bool, error) {
	s, err := SymplecticInnerProduct(a, b)
	return s == 0, err
}
