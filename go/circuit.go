package pauli

// ApplyGate replaces C by G C on n qubits. InvalidInputError names q for single
// gates and gate for two-qubit gates; checks precede mutation.
func ApplyGate[T ~[]uint64](t *Tableau[T], gate Gate) error {
	switch gate.Kind {
	case GateH:
		return ApplyH(t, gate.A)
	case GateS:
		return ApplyS(t, gate.A)
	case GateSDag:
		return ApplySDag(t, gate.A)
	case GateX:
		return ApplyX(t, gate.A)
	case GateY:
		return ApplyY(t, gate.A)
	case GateZ:
		return ApplyZ(t, gate.A)
	case GateCX:
		return ApplyCx(t, gate.A, gate.B)
	case GateCZ:
		return ApplyCz(t, gate.A, gate.B)
	case GateSwap:
		return ApplySwap(t, gate.A, gate.B)
	default:
		return gate.Check(t.n)
	}
}

func checkCircuit(n int, gates []Gate) error {
	for _, g := range gates {
		if err := g.Check(n); err != nil {
			return err
		}
	}
	return nil
}

// ApplyCircuit replaces C by g_last ... g_first C in time order on n qubits.
// InvalidInputError named gate is checked for the entire list before mutation.
func ApplyCircuit[T ~[]uint64](t *Tableau[T], gates []Gate) error {
	if err := checkCircuit(t.n, gates); err != nil {
		return err
	}
	for _, g := range gates {
		if err := ApplyGate(t, g); err != nil {
			return err
		}
	}
	return nil
}

// InvertCircuit writes inverse gates in reverse time order, one slot per gate.
// InvalidInputError named gate precedes SizeMismatchError named out; errors preserve out.
// Input and output storage must not overlap, as with the Rust mutable borrow.
func InvertCircuit(n int, gates, out []Gate) error {
	if err := checkCircuit(n, gates); err != nil {
		return err
	}
	if err := checkSize("out", len(gates), len(out)); err != nil {
		return err
	}
	for i := range out {
		out[i] = gates[len(gates)-1-i].Inverse()
	}
	return nil
}

func gateQubits(g Gate) (int, int) {
	if g.Kind < GateCX {
		return g.A, g.A
	}
	return g.A, g.B
}

func lastShared(gates []Gate, g Gate) int {
	a, b := gateQubits(g)
	for i := len(gates) - 1; i >= 0; i-- {
		c, d := gateQubits(gates[i])
		if a == c || a == d || b == c || b == d {
			return i
		}
	}
	return -1
}

func inversePair(g, h Gate) bool {
	a, b := gateQubits(g)
	c, d := gateQubits(h)
	u, v := gateQubits(g.Inverse())
	return (h.Kind == g.Inverse().Kind && c == u && d == v) || ((g.Kind == GateCZ || g.Kind == GateSwap) && h.Kind == g.Kind && a == d && b == c)
}

// CancelInversePairs removes inverse pairs across disjoint gates in O(gates^2)
// time and returns a gate count. InvalidInputError named gate preserves the input.
func CancelInversePairs(n int, gates []Gate) (int, error) {
	if err := checkCircuit(n, gates); err != nil {
		return 0, err
	}
	kept := 0
	for input := range gates {
		g := gates[input]
		i := lastShared(gates[:kept], g)
		if i >= 0 && inversePair(g, gates[i]) {
			copy(gates[i:kept-1], gates[i+1:kept])
			kept--
		} else {
			gates[kept] = g
			kept++
		}
	}
	return kept, nil
}

// PropagatePauli writes C p C^dagger on n qubits in circuit time order.
// InvalidInputError named gate is checked for every gate before any mutation.
func PropagatePauli[T ~[]uint64](gates []Gate, p *Pauli[T]) error {
	if err := checkCircuit(p.n, gates); err != nil {
		return err
	}
	for _, g := range gates {
		propagateOne(g, p)
	}
	return nil
}

// PropagatePauliBack writes C^dagger p C on n qubits using reversed inverse gates.
// InvalidInputError named gate leaves p unchanged; an empty list preserves p.
func PropagatePauliBack[T ~[]uint64](gates []Gate, p *Pauli[T]) error {
	if err := checkCircuit(p.n, gates); err != nil {
		return err
	}
	for i := len(gates) - 1; i >= 0; i-- {
		propagateOne(gates[i].Inverse(), p)
	}
	return nil
}

func propagateOne[T ~[]uint64](g Gate, p *Pauli[T]) {
	a, b := gateQubits(g)
	xa, za, xb, zb := pairBit(p.x, a), pairBit(p.z, a), pairBit(p.x, b), pairBit(p.z, b)
	var u, v, w, z, flip uint64
	if g.Kind < GateCX {
		rules := [...]func(uint64, uint64) (uint64, uint64, uint64){hRule, sRule, sDagRule, xRule, yRule, zRule}
		u, v, flip = rules[g.Kind](xa, za)
		w, z = u, v
	} else {
		u, v, w, z, flip = pairRule(int(g.Kind-GateCX), xa, za, xb, zb)
	}
	p.x[a/64] ^= (pairBit(p.x, a) ^ u) << uint(a%64)
	p.z[a/64] ^= (pairBit(p.z, a) ^ v) << uint(a%64)
	p.x[b/64] ^= (pairBit(p.x, b) ^ w) << uint(b%64)
	p.z[b/64] ^= (pairBit(p.z, b) ^ z) << uint(b%64)
	p.phase = p.phase.add(uint32((2 * flip) & 2))
}
