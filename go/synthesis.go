package pauli

// SynthesisBound returns (5 n^2 + 7 n)/2 gates; InvalidInputError named n rejects qubit counts outside [1,16384].
func SynthesisBound(n int) (int, error) {
	if err := checkQubits(n); err != nil {
		return 0, err
	}
	return (5*n*n + 7*n) / 2, nil
}

type elimination[T ~[]uint64] struct {
	work  *Tableau[T]
	gates []Gate
}

func (e *elimination[T]) push(g Gate) {
	// Elimination only constructs valid gates within the proved capacity bound.
	_ = ApplyGate(e.work, g)
	e.gates = append(e.gates, g)
}

func (e *elimination[T]) letter(row, q int) Letter {
	x, z := e.work.rowWords(row)
	return [...]Letter{LetterI, LetterX, LetterZ, LetterY}[pairBit(x, q)+2*pairBit(z, q)]
}

// Basis sequences indexed by I, X, Y, Z, for elimination to X, to Z,
// and positive Pauli reduction to Z, respectively.
var basis = [3][4][]GateKind{
	{nil, nil, {GateS}, {GateH}},
	{nil, {GateH}, {GateS, GateH}, nil},
	{nil, {GateH}, {GateSDag, GateH}, nil},
}

func (e *elimination[T]) step(j int) {
	n := e.work.n
	for axis := 0; axis < 2; axis++ {
		row, start, pivot := j, j, j
		if axis == 1 {
			row, start = n+j, j+1
		}
		for k := start; k < n; k++ {
			for _, kind := range basis[axis][e.letter(row, k)] {
				e.push(Gate{Kind: kind, A: k})
			}
		}
		if axis == 0 {
			for e.letter(row, pivot) != LetterX {
				pivot++
			}
		}
		for k := start; k < n; k++ {
			a, b := pivot, k
			if axis == 1 {
				a, b = k, pivot
			}
			if k != pivot && e.letter(row, k) == [...]Letter{LetterX, LetterZ}[axis] {
				e.push(NewCX(a, b))
			}
		}
		if axis == 0 && pivot != j {
			e.push(NewSwap(j, pivot))
		}
	}
	if e.letter(n+j, j) == LetterY {
		e.push(NewH(j))
		e.push(NewS(j))
		e.push(NewH(j))
	}
}

func (e *elimination[T]) finish() int {
	n := e.work.n
	for j := 0; j < n; j++ {
		if sign := pairBit(e.work.signs, j) + 2*pairBit(e.work.signs, n+j); sign != 0 {
			e.push(Gate{Kind: [...]GateKind{GateH, GateZ, GateX, GateY}[sign], A: j})
		}
	}
	for i, j := 0, len(e.gates)-1; i <= j; i, j = i+1, j-1 {
		a, b := e.gates[i], e.gates[j]
		e.gates[i], e.gates[j] = b.Inverse(), a.Inverse()
	}
	return len(e.gates)
}

// Synthesize writes m gates building t from identity and leaves identity in work.
// Sizes count qubits and gates. SizeMismatchError named work precedes
// BufferTooSmallError requiring SynthesisBound(n); errors preserve all storage.
// Caller work and gates must not overlap t, as with the Rust mutable borrow.
func Synthesize[A, S ~[]uint64](t *Tableau[A], work *Tableau[S], gates []Gate) (int, error) {
	if err := checkSize("work", t.n, work.n); err != nil {
		return 0, err
	}
	// Tableau construction has already validated n.
	needed, _ := SynthesisBound(t.n)
	if len(gates) < needed {
		return 0, &BufferTooSmallError{needed, len(gates)}
	}
	copy(work.bits, t.bits)
	copy(work.signs, t.signs)
	e := elimination[S]{work, gates[:0]}
	for j := 0; j < t.n; j++ {
		e.step(j)
	}
	return e.finish(), nil
}

// ToZBound returns 3 n gates; InvalidInputError named n rejects qubit counts outside [1,16384].
func ToZBound(n int) (int, error) {
	if err := checkQubits(n); err != nil {
		return 0, err
	}
	return 3 * n, nil
}

// ToZCircuit writes a circuit with C p C^dagger = +Z_target and returns gate count
// and lowest support qubit. InvalidInputError named p checks Hermitian phase then
// nonidentity; BufferTooSmallError requires 3 Weight(p) gates. Errors preserve gates.
func ToZCircuit[T ~[]uint64](p *Pauli[T], gates []Gate) (int, int, error) {
	if !p.phase.IsReal() {
		return 0, 0, &InvalidInputError{"p", "Pauli is not Hermitian"}
	}
	support := NewSupport(p)
	target, ok := support.Next()
	if !ok {
		return 0, 0, &InvalidInputError{"p", "Pauli is the identity"}
	}
	needed := 3 * Weight(p)
	if len(gates) < needed {
		return 0, 0, &BufferTooSmallError{needed, len(gates)}
	}
	out := gates[:0]
	for q := target; q < p.n; q++ {
		letter, _ := p.Letter(q)
		for _, kind := range basis[2][letter] {
			out = append(out, Gate{Kind: kind, A: q})
		}
	}
	for q, ok := support.Next(); ok; q, ok = support.Next() {
		out = append(out, NewCX(q, target))
	}
	if p.phase == PhaseMinusOne {
		out = append(out, NewX(target))
	}
	return len(out), target, nil
}
