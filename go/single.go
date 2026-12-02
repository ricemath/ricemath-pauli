package pauli

func updateSingle[T ~[]uint64](t *Tableau[T], q int, rule func(uint64, uint64) (uint64, uint64, uint64)) error {
	if err := checkQubit("q", q, t.n); err != nil {
		return err
	}
	word, shift := q/64, uint(q%64)
	mask := uint64(1) << shift
	for r := 0; r < 2*t.n; r++ {
		x, z := t.rowWords(r)
		a, b, flip := rule((x[word]>>shift)&1, (z[word]>>shift)&1)
		x[word] = (x[word] &^ mask) | (a << shift)
		z[word] = (z[word] &^ mask) | (b << shift)
		t.signs[r/64] ^= flip << uint(r%64)
	}
	return nil
}

// ApplyH conjugates rows by H: (x,z,s) -> (z,x,s XOR xz). Qubit q outside [0,n) returns InvalidInputError before mutation.
func ApplyH[T ~[]uint64](t *Tableau[T], q int) error { return updateSingle(t, q, hRule) }

// ApplyS conjugates rows by S: (x,z,s) -> (x,z XOR x,s XOR xz). Qubit q outside [0,n) returns InvalidInputError before mutation.
func ApplyS[T ~[]uint64](t *Tableau[T], q int) error { return updateSingle(t, q, sRule) }

// ApplySDag conjugates rows by S^dagger: (x,z,s) -> (x,z XOR x,s XOR x(1-z)). Qubit q outside [0,n) returns InvalidInputError before mutation.
func ApplySDag[T ~[]uint64](t *Tableau[T], q int) error { return updateSingle(t, q, sDagRule) }

// ApplyX conjugates rows by X: s -> s XOR z, leaving letters unchanged. Qubit q outside [0,n) returns InvalidInputError before mutation.
func ApplyX[T ~[]uint64](t *Tableau[T], q int) error { return updateSingle(t, q, xRule) }

// ApplyY conjugates rows by Y: s -> s XOR x XOR z, leaving letters unchanged. Qubit q outside [0,n) returns InvalidInputError before mutation.
func ApplyY[T ~[]uint64](t *Tableau[T], q int) error { return updateSingle(t, q, yRule) }

// ApplyZ conjugates rows by Z: s -> s XOR x, leaving letters unchanged. Qubit q outside [0,n) returns InvalidInputError before mutation.
func ApplyZ[T ~[]uint64](t *Tableau[T], q int) error { return updateSingle(t, q, zRule) }

// ApplySqrtX conjugates by sqrt(X): (x,z,s) -> (x XOR z,z,s XOR (1-x)z). Qubit q outside [0,n) returns InvalidInputError before mutation.
func ApplySqrtX[T ~[]uint64](t *Tableau[T], q int) error { return updateSingle(t, q, sqrtXRule) }

// ApplySqrtXDag conjugates by sqrt(X)^dagger: (x,z,s) -> (x XOR z,z,s XOR xz). Qubit q outside [0,n) returns InvalidInputError before mutation.
func ApplySqrtXDag[T ~[]uint64](t *Tableau[T], q int) error {
	return updateSingle(t, q, sqrtXDagRule)
}

// ApplySqrtY conjugates by sqrt(Y): (x,z,s) -> (z,x,s XOR x(1-z)). Qubit q outside [0,n) returns InvalidInputError before mutation.
func ApplySqrtY[T ~[]uint64](t *Tableau[T], q int) error { return updateSingle(t, q, sqrtYRule) }

// ApplySqrtYDag conjugates by sqrt(Y)^dagger: (x,z,s) -> (z,x,s XOR (1-x)z). Qubit q outside [0,n) returns InvalidInputError before mutation.
func ApplySqrtYDag[T ~[]uint64](t *Tableau[T], q int) error {
	return updateSingle(t, q, sqrtYDagRule)
}

func hRule(a, b uint64) (uint64, uint64, uint64)        { return b, a, a & b }
func sRule(a, b uint64) (uint64, uint64, uint64)        { return a, b ^ a, a & b }
func sDagRule(a, b uint64) (uint64, uint64, uint64)     { return a, b ^ a, a & (b ^ 1) }
func xRule(a, b uint64) (uint64, uint64, uint64)        { return a, b, b }
func yRule(a, b uint64) (uint64, uint64, uint64)        { return a, b, a ^ b }
func zRule(a, b uint64) (uint64, uint64, uint64)        { return a, b, a }
func sqrtXRule(a, b uint64) (uint64, uint64, uint64)    { return a ^ b, b, (a ^ 1) & b }
func sqrtXDagRule(a, b uint64) (uint64, uint64, uint64) { return a ^ b, b, a & b }
func sqrtYRule(a, b uint64) (uint64, uint64, uint64)    { return b, a, a & (b ^ 1) }
func sqrtYDagRule(a, b uint64) (uint64, uint64, uint64) { return b, a, (a ^ 1) & b }
