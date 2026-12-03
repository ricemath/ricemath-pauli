package pauli

// SynthesisBound returns (5 n^2 + 7 n)/2 gates for n qubits.
// InvalidInputError named n rejects counts outside [1,16384].
func SynthesisBound(n int) (int, error) {
	if err := checkQubits(n); err != nil {
		return 0, err
	}
	return (5*n*n + 7*n) / 2, nil
}

type elimination[T ~[]uint64] struct {
	work  *Tableau[T]
	gates []Gate
	m     int
}

func (e *elimination[T]) push(g Gate) {
	// Elimination only constructs valid gates within the proved capacity bound.
	_ = ApplyGate(e.work, g)
	e.gates[e.m] = g
	e.m++
}

func (e *elimination[T]) letter(row, q int) Letter {
	x, z := e.work.rowWords(row)
	return [...]Letter{LetterI, LetterX, LetterZ, LetterY}[pairBit(x, q)+2*pairBit(z, q)]
}

func (e *elimination[T]) stepA(j int) {
	n := e.work.n
	for k := j; k < n; k++ {
		switch e.letter(j, k) {
		case LetterZ:
			e.push(NewH(k))
		case LetterI, LetterX:
		case LetterY:
			e.push(NewS(k))
		}
	}
	p := j
	for p < n && e.letter(j, p) != LetterX {
		p++
	}
	for k := p + 1; k < n; k++ {
		if e.letter(j, k) == LetterX {
			e.push(NewCX(p, k))
		}
	}
	if p != j {
		e.push(NewSwap(j, p))
	}
}

func (e *elimination[T]) stepB(j int) {
	n := e.work.n
	row := n + j
	for k := j + 1; k < n; k++ {
		switch e.letter(row, k) {
		case LetterX:
			e.push(NewH(k))
		case LetterI, LetterZ:
		case LetterY:
			e.push(NewS(k))
			e.push(NewH(k))
		}
	}
	for k := j + 1; k < n; k++ {
		if e.letter(row, k) == LetterZ {
			e.push(NewCX(k, j))
		}
	}
	if e.letter(row, j) == LetterY {
		e.push(NewH(j))
		e.push(NewS(j))
		e.push(NewH(j))
	}
}

func (e *elimination[T]) finish() int {
	n := e.work.n
	for j := 0; j < n; j++ {
		x, z := pairBit(e.work.signs, j), pairBit(e.work.signs, n+j)
		switch {
		case x == 1 && z == 1:
			e.push(NewY(j))
		case x == 1:
			e.push(NewZ(j))
		case z == 1:
			e.push(NewX(j))
		}
	}
	for i, j := 0, e.m-1; i <= j; i, j = i+1, j-1 {
		a, b := e.gates[i], e.gates[j]
		e.gates[i], e.gates[j] = b.Inverse(), a.Inverse()
	}
	return e.m
}

// Synthesize writes m gates building t from identity and leaves identity in work.
// Sizes count qubits and gates. SizeMismatchError named work precedes
// BufferTooSmallError requiring SynthesisBound(n); errors preserve all storage.
// Caller work and gates must not overlap t, as with the Rust mutable borrow.
func Synthesize[A, S ~[]uint64](t *Tableau[A], work *Tableau[S], gates []Gate) (int, error) {
	if err := checkSize("work", t.n, work.n); err != nil {
		return 0, err
	}
	needed, err := SynthesisBound(t.n)
	if err != nil {
		return 0, err
	}
	if len(gates) < needed {
		return 0, &BufferTooSmallError{needed, len(gates)}
	}
	copy(work.bits, t.bits)
	copy(work.signs, t.signs)
	e := elimination[S]{work, gates, 0}
	for j := 0; j < t.n; j++ {
		e.stepA(j)
		e.stepB(j)
	}
	return e.finish(), nil
}

// ToZBound returns 3 n gates for n qubits. InvalidInputError named n rejects
// qubit counts outside [1,16384].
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
	m := 0
	support = NewSupport(p)
	for q, ok := support.Next(); ok; q, ok = support.Next() {
		letter, _ := p.Letter(q)
		switch letter {
		case LetterI, LetterZ:
		case LetterY:
			gates[m] = NewSDag(q)
			gates[m+1] = NewH(q)
			m += 2
		case LetterX:
			gates[m] = NewH(q)
			m++
		}
	}
	support = NewSupport(p)
	_, _ = support.Next()
	for q, ok := support.Next(); ok; q, ok = support.Next() {
		gates[m] = NewCX(q, target)
		m++
	}
	if p.phase == PhaseMinusOne {
		gates[m] = NewX(target)
		m++
	}
	return m, target, nil
}
