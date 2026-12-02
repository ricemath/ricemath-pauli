package pauli

// Phase represents i^k, with dimensionless k modulo four; it has no errors.
// The zero value is +1. Use PhaseFromExponent to reduce an arbitrary exponent.
type Phase uint8

const (
	// PhaseOne is i^0 = +1, dimensionless; no errors.
	PhaseOne Phase = iota
	// PhaseI is i^1 = +i, dimensionless; no errors.
	PhaseI
	// PhaseMinusOne is i^2 = -1, dimensionless; no errors.
	PhaseMinusOne
	// PhaseMinusI is i^3 = -i, dimensionless; no errors.
	PhaseMinusI
)

// PhaseFromExponent returns i^(k mod 4); k is dimensionless, with no errors.
func PhaseFromExponent(k uint32) Phase { return Phase(k % 4) }

// Exponent returns the dimensionless k in [0,4) for i^k; no errors.
func (p Phase) Exponent() uint8 { return uint8(p) % 4 }

// IsReal reports k mod 2 = 0 for i^k; k is dimensionless, with no errors.
func (p Phase) IsReal() bool { return p.Exponent()&1 == 0 }

// Conj returns i^(-k mod 4); k is dimensionless, with no errors.
func (p Phase) Conj() Phase { return Phase((4 - p.Exponent()) % 4) }

// Mul returns i^(k+j mod 4) for p=i^k and rhs=i^j; dimensionless, no errors.
func (p Phase) Mul(rhs Phase) Phase { return p.add(uint32(rhs.Exponent())) }

func (p Phase) add(d uint32) Phase {
	return PhaseFromExponent(uint32(p.Exponent()) + (d % 4))
}

func checkQubits(n int) error {
	if n >= 1 && n <= 16384 {
		return nil
	}
	return &InvalidInputError{Name: "n", Reason: "the number of qubits must be 1 to MAX_QUBITS"}
}

func checkQubit(name string, q, n int) error {
	if q >= 0 && q < n {
		return nil
	}
	return &InvalidInputError{Name: name, Reason: "the qubit index must be less than the number of qubits"}
}

func checkSize(name string, expected, found int) error {
	if expected == found {
		return nil
	}
	return &SizeMismatchError{Name: name, Expected: expected, Found: found}
}
