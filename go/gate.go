package pauli

// GateKind identifies a Clifford operation, dimensionless; validation uses Gate.Check.
type GateKind uint8

const (
	// GateH exchanges X and Z and sends Y to -Y; no indices or errors.
	GateH GateKind = iota
	// GateS is diag(1,i), sending X to Y; no indices or errors.
	GateS
	// GateSDag is diag(1,-i), sending X to -Y; no indices or errors.
	GateSDag
	// GateX conjugates Z and Y to their negatives; no indices or errors.
	GateX
	// GateY conjugates X and Z to their negatives; no indices or errors.
	GateY
	// GateZ conjugates X and Y to their negatives; no indices or errors.
	GateZ
	// GateCX sends X_a to X_a X_b and Z_b to Z_a Z_b; no indices or errors.
	GateCX
	// GateCZ sends X_a to X_a Z_b and X_b to Z_a X_b; no indices or errors.
	GateCZ
	// GateSwap exchanges qubits a and b; no indices or errors.
	GateSwap
)

// Gate describes G in tableau composition G C. Indices are zero-based qubits.
// Constructors preserve indices; Check returns InvalidInputError for invalid gates.
type Gate struct {
	// Kind selects the conjugation rule G P G^dagger, dimensionless.
	Kind GateKind
	// A is the qubit, or the first qubit (CX control), in qubit-index units.
	A int
	// B is the second qubit (CX target), in qubit-index units; ignored for single gates.
	B int
}

// NewH returns H(q): X -> Z, Z -> X; q is a qubit index, unchecked, no errors.
func NewH(q int) Gate { return Gate{Kind: GateH, A: q} }

// NewS returns S(q)=diag(1,i); q is a qubit index, unchecked, no errors.
func NewS(q int) Gate { return Gate{Kind: GateS, A: q} }

// NewSDag returns S(q)^dagger=diag(1,-i); q is a qubit index, unchecked, no errors.
func NewSDag(q int) Gate { return Gate{Kind: GateSDag, A: q} }

// NewX returns Pauli X(q): Z -> -Z; q is a qubit index, unchecked, no errors.
func NewX(q int) Gate { return Gate{Kind: GateX, A: q} }

// NewY returns Pauli Y(q): X -> -X, Z -> -Z; q is a qubit index, unchecked, no errors.
func NewY(q int) Gate { return Gate{Kind: GateY, A: q} }

// NewZ returns Pauli Z(q): X -> -X; q is a qubit index, unchecked, no errors.
func NewZ(q int) Gate { return Gate{Kind: GateZ, A: q} }

// NewCX returns controlled X: X_a -> X_a X_b; a,b are qubit indices, unchecked, no errors.
func NewCX(a, b int) Gate { return Gate{Kind: GateCX, A: a, B: b} }

// NewCZ returns controlled Z: X_a -> X_a Z_b; a,b are qubit indices, unchecked, no errors.
func NewCZ(a, b int) Gate { return Gate{Kind: GateCZ, A: a, B: b} }

// NewSwap returns the exchange a <-> b; a,b are qubit indices, unchecked, no errors.
func NewSwap(a, b int) Gate { return Gate{Kind: GateSwap, A: a, B: b} }

// Check requires indices in [0,n), and a != b for two-qubit gates; n counts qubits.
// It returns InvalidInputError named "gate" for a bad kind or index, checking A,
// then B, then equality. It checks indices only, without imposing a maximum n.
func (g Gate) Check(n int) error {
	if g.Kind > GateSwap {
		return &InvalidInputError{Name: "gate", Reason: "unknown gate kind"}
	}
	if err := checkQubit("gate", g.A, n); err != nil {
		return err
	}
	if g.Kind >= GateCX {
		if err := checkQubit("gate", g.B, n); err != nil {
			return err
		}
		if g.A == g.B {
			return &InvalidInputError{Name: "gate", Reason: "the two qubits of a two-qubit gate must differ"}
		}
	}
	return nil
}

// Inverse returns G^-1: S and SDag exchange, all other kinds are unchanged.
// Qubit indices are preserved without validation; there are no errors.
func (g Gate) Inverse() Gate {
	switch g.Kind {
	case GateS:
		g.Kind = GateSDag
	case GateSDag:
		g.Kind = GateS
	case GateH, GateX, GateY, GateZ, GateCX, GateCZ, GateSwap:
		return g
	}
	return g
}
