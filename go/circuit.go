package pauli

// ApplyGate replaces C by G C on n qubits; InvalidInputError names q for single gates and gate for two-qubit gates, before mutation.
func ApplyGate[T ~[]uint64](t *Tableau[T], gate Gate) error {
	if gate.Kind < GateCX {
		return single(t, gate.A, circuitRules[gate.Kind])
	}
	if gate.Kind <= GateSwap {
		return pairRows(t, gate.A, gate.B, int(gate.Kind-GateCX))
	}
	return gate.Check(t.n)
}

var circuitRules = [...]func(uint64, uint64) (uint64, uint64, uint64){hRule, sRule, sDagRule, xRule, yRule, zRule}

func runCircuit(n int, gates []Gate, back bool, apply func(Gate)) error {
	for _, g := range gates {
		if err := g.Check(n); err != nil {
			return err
		}
	}
	for i := 0; apply != nil && i < len(gates); i++ {
		g := gates[i]
		if back {
			g = gates[len(gates)-1-i].Inverse()
		}
		apply(g)
	}
	return nil
}

// ApplyCircuit replaces C by g_last ... g_first C on n qubits; InvalidInputError named gate checks the entire list before mutation.
func ApplyCircuit[T ~[]uint64](t *Tableau[T], gates []Gate) error {
	var applyErr error
	err := runCircuit(t.n, gates, false, func(g Gate) {
		if e := ApplyGate(t, g); e != nil && applyErr == nil {
			applyErr = e
		}
	})
	if err != nil {
		return err
	}
	return applyErr
}

// InvertCircuit writes reversed inverse gates, one slot per gate; InvalidInputError named gate precedes SizeMismatchError named out and errors preserve out.
// Input and output storage must not overlap, as with the Rust mutable borrow.
func InvertCircuit(n int, gates, out []Gate) error {
	if err := runCircuit(n, gates, false, nil); err != nil {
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

func gateQubits(g Gate) (a, b int) {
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
	return (h.Kind == g.Inverse().Kind && c == a && d == b) || ((g.Kind == GateCZ || g.Kind == GateSwap) && h.Kind == g.Kind && a == d && b == c)
}

// CancelInversePairs removes inverse pairs across disjoint gates in O(gates^2) time and returns a gate count; InvalidInputError named gate preserves input.
func CancelInversePairs(n int, gates []Gate) (int, error) {
	if err := runCircuit(n, gates, false, nil); err != nil {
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

// PropagatePauli writes C p C^dagger on n qubits; InvalidInputError named gate checks every gate before mutation.
func PropagatePauli[T ~[]uint64](gates []Gate, p *Pauli[T]) error {
	return runCircuit(p.n, gates, false, func(g Gate) { propagateOne(g, p) })
}

// PropagatePauliBack writes C^dagger p C on n qubits with reversed inverse gates; InvalidInputError named gate leaves p unchanged.
func PropagatePauliBack[T ~[]uint64](gates []Gate, p *Pauli[T]) error {
	return runCircuit(p.n, gates, true, func(g Gate) { propagateOne(g, p) })
}

func propagateOne[T ~[]uint64](g Gate, p *Pauli[T]) {
	a, b := gateQubits(g)
	xa, za, xb, zb := pairBit(p.x, a), pairBit(p.z, a), pairBit(p.x, b), pairBit(p.z, b)
	var u, v, w, z, flip uint64
	if g.Kind < GateCX {
		u, v, flip = circuitRules[g.Kind](xa, za)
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
