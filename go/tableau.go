package pauli

import "math/bits"

// Tableau holds C X_j C^dagger and C Z_j C^dagger for n qubits on caller storage.
// Rows use 2 Words(n) uint64 words; signs use one bit per row. Constructors validate storage.
// As with Pauli, callers must preserve invariants when accessing the shared slices.
type Tableau[T ~[]uint64] struct {
	n           int
	bits, signs T
}

// TableauBitsLen returns 4 n Words(n), in uint64 words; InvalidInputError names n outside [1,16384].
func TableauBitsLen(n int) (int, error) {
	if err := checkQubits(n); err != nil {
		return 0, err
	}
	return 4 * n * Words(n), nil
}

// TableauSignsLen returns Words(2 n), in uint64 words; InvalidInputError names n outside [1,16384].
func TableauSignsLen(n int) (int, error) {
	if err := checkQubits(n); err != nil {
		return 0, err
	}
	return Words(2 * n), nil
}

func tableauStorage(n int, b, s []uint64, withSigns bool) error {
	size, err := TableauBitsLen(n)
	if err != nil {
		return err
	}
	if err := checkSize("bits", size, len(b)); err != nil {
		return err
	}
	w := Words(n)
	for start := 0; start < len(b); start += w {
		if !paddingClear(b[start:start+w], n) {
			return &InvalidInputError{Name: "bits", Reason: "a bit at or above the number of qubits is set"}
		}
	}
	if withSigns {
		if err := checkSize("signs", Words(2*n), len(s)); err != nil {
			return err
		}
		if !paddingClear(s, 2*n) {
			return &InvalidInputError{Name: "signs", Reason: "a bit at or above 2 n is set"}
		}
	}
	return nil
}

func symplecticWords(ax, az, bx, bz []uint64) (parity uint8) {
	for i, x := range ax {
		parity ^= uint8(bits.OnesCount64((x&bz[i])^(az[i]&bx[i])) & 1)
	}
	return parity
}

// IsSymplectic checks <row r,row s> = 1 exactly for s=r+n, r<n, using qubit rows.
// InvalidInputError names n or padding bits; SizeMismatchError names bits. Invalid matrices return false, nil.
func IsSymplectic(n int, b []uint64) (bool, error) {
	if err := tableauStorage(n, b, nil, false); err != nil {
		return false, err
	}
	w := Words(n)
	for r := 0; r < 2*n; r++ {
		a := b[2*w*r : 2*w*(r+1)]
		for s := r + 1; s < 2*n; s++ {
			row := b[2*w*s : 2*w*(s+1)]
			want := uint8(0)
			if r < n && s == r+n {
				want = 1
			}
			if symplecticWords(a[:w], a[w:], row[:w], row[w:]) != want {
				return false, nil
			}
		}
	}
	return true, nil
}

// NewTableau validates 2 n symplectic rows for n qubits without copying uint64 storage.
// Errors are InvalidInputError (n, bits, signs), SizeMismatchError (bits, signs), or NotSymplecticError, in that order.
func NewTableau[T ~[]uint64](n int, b, s T) (Tableau[T], error) {
	if err := tableauStorage(n, b, s, true); err != nil {
		return Tableau[T]{}, err
	}
	ok, err := IsSymplectic(n, b)
	if err != nil {
		return Tableau[T]{}, err
	}
	if !ok {
		return Tableau[T]{}, &NotSymplecticError{}
	}
	return Tableau[T]{n, b, s}, nil
}

// TableauIdentity writes C=I on n qubits into caller uint64 storage, clearing all prior bits.
// InvalidInputError names n; SizeMismatchError checks bits then signs before any output changes.
func TableauIdentity[T ~[]uint64](n int, b, s T) (Tableau[T], error) {
	size, err := TableauBitsLen(n)
	if err != nil {
		return Tableau[T]{}, err
	}
	if err := checkSize("bits", size, len(b)); err != nil {
		return Tableau[T]{}, err
	}
	if err := checkSize("signs", Words(2*n), len(s)); err != nil {
		return Tableau[T]{}, err
	}
	t := Tableau[T]{n, b, s}
	t.reset()
	return t, nil
}

// N returns n in qubits, with 2 n generator rows; no errors.
func (t Tableau[T]) N() int { return t.n }

// Bits returns 4 n Words(n) shared uint64 words: x then z for each row; no errors.
func (t Tableau[T]) Bits() []uint64 { return t.bits }

// Signs returns Words(2 n) shared uint64 words; bit r equals 1 for row phase -1; no errors.
func (t Tableau[T]) Signs() []uint64 { return t.signs }

// View returns the same 2 n rows on shared []uint64 storage, without copying; no errors.
func (t Tableau[T]) View() Tableau[[]uint64] { return Tableau[[]uint64]{t.n, t.bits, t.signs} }

// Row returns C X_r C^dagger (r<n) or C Z_(r-n) C^dagger, on shared word storage.
// The zero-based row index must be in [0,2 n); otherwise InvalidInputError names r.
func (t Tableau[T]) Row(r int) (Pauli[[]uint64], error) {
	if err := checkQubit("r", r, 2*t.n); err != nil {
		return Pauli[[]uint64]{}, err
	}
	x, z := t.rowWords(r)
	phase := PhaseOne
	if t.sign(r) {
		phase = PhaseMinusOne
	}
	return NewPauli(t.n, phase, x, z)
}

func (t Tableau[T]) rowWords(r int) ([]uint64, []uint64) {
	w := Words(t.n)
	row := t.bits[2*w*r : 2*w*(r+1)]
	return row[:w], row[w:]
}
func (t Tableau[T]) sign(r int) bool { return (t.signs[r/64]>>uint(r%64))&1 != 0 }
func (t *Tableau[T]) setSign(r int, minus bool) {
	mask := uint64(1) << uint(r%64)
	t.signs[r/64] &= ^mask
	if minus {
		t.signs[r/64] |= mask
	}
}

func (t *Tableau[T]) reset() {
	clear(t.bits)
	clear(t.signs)
	for j := 0; j < t.n; j++ {
		x, _ := t.rowWords(j)
		_, z := t.rowWords(t.n + j)
		x[j/64] = 1 << uint(j%64)
		z[j/64] = 1 << uint(j%64)
	}
}
