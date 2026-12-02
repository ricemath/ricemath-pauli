package pauli

import (
	"io"
	"strconv"
	"strings"
)

func pauliPrefix(s string) (Phase, int) {
	phase, start := PhaseOne, 0
	if len(s) > 0 && (s[0] == '+' || s[0] == '-') {
		start = 1
		if s[0] == '-' {
			phase = PhaseMinusOne
		}
	}
	if start < len(s) && s[start] == 'i' {
		phase = phase.Mul(PhaseI)
		start++
	}
	return phase, start
}

func textLetter(b byte) (uint64, uint64, bool) {
	switch b {
	case 'I':
		return 0, 0, true
	case 'X':
		return 1, 0, true
	case 'Y':
		return 1, 1, true
	case 'Z':
		return 0, 1, true
	}
	return 0, 0, false
}

func parseDense(s string, x, z []uint64, reversed bool) (Pauli[[]uint64], error) {
	phase, start := pauliPrefix(s)
	zero := Pauli[[]uint64]{}
	if start == 0 && (len(s) == 0 || !strings.ContainsRune("IXYZ", rune(s[0]))) {
		return zero, &ParseError{Position: 0, Reason: "a Pauli string starts with a sign or a letter I, X, Y or Z"}
	}
	for i := start; i < len(s); i++ {
		if _, _, ok := textLetter(s[i]); !ok {
			return zero, &ParseError{Position: i, Reason: "a Pauli letter is I, X, Y or Z"}
		}
	}
	n := len(s) - start
	if n == 0 {
		return zero, &ParseError{Position: start, Reason: "a Pauli string needs at least one letter"}
	}
	if err := checkQubits(n); err != nil {
		return zero, err
	}
	w, found := Words(n), min(len(x), len(z))
	if found < w {
		return zero, &BufferTooSmallError{Needed: w, Found: found}
	}
	x, z = x[:w], z[:w]
	clear(x)
	clear(z)
	for q := 0; q < n; q++ {
		at := start + q
		if reversed {
			at = len(s) - 1 - q
		}
		a, b, _ := textLetter(s[at])
		x[q/64] |= a << uint(q%64)
		z[q/64] |= b << uint(q%64)
	}
	return NewPauli(n, phase, x, z)
}

// ParsePauli parses i^k times n letters, qubit zero first, into uint64 buffer prefixes.
// ParseError precedes InvalidInputError named n, then BufferTooSmallError; errors preserve storage.
func ParsePauli(s string, x, z []uint64) (Pauli[[]uint64], error) { return parseDense(s, x, z, false) }

// ParsePauliReversed parses i^k times n letters, qubit zero last, into uint64 buffer prefixes.
// ParseError precedes InvalidInputError named n, then BufferTooSmallError; errors preserve storage.
func ParsePauliReversed(s string, x, z []uint64) (Pauli[[]uint64], error) {
	return parseDense(s, x, z, true)
}

func sparseFactors(s string, at, n int, visit func(byte, int)) error {
	bad := func(pos int) error {
		return &ParseError{Position: pos, Reason: "expected I or ascending XYZ indices joined by *"}
	}
	if at < len(s) && s[at] == 'I' {
		if at+1 == len(s) {
			return nil
		}
		return bad(at + 1)
	}
	previous := -1
	for factor := range strings.SplitSeq(s[at:], "*") {
		if len(factor) == 0 || !strings.ContainsRune("XYZ", rune(factor[0])) {
			return bad(at)
		}
		if len(factor) == 1 {
			return bad(at + 1)
		}
		q := 0
		for offset := 1; offset < len(factor); offset++ {
			digit := factor[offset]
			position := at + offset
			if digit < '0' || digit > '9' || (offset > 1 && factor[1] == '0') {
				return bad(position)
			}
			q = q*10 + int(digit-'0')
			if q >= n {
				return bad(position)
			}
		}
		if q <= previous {
			return bad(at + 1)
		}
		visit(factor[0], q)
		previous = q
		at += len(factor) + 1
	}
	return nil
}

// ParsePauliSparse parses i^k times ascending XYZ factors indexed in qubits, or I.
// Checks InvalidInputError named n, ParseError byte positions, then BufferTooSmallError before writes.
func ParsePauliSparse(s string, n int, x, z []uint64) (Pauli[[]uint64], error) {
	zero := Pauli[[]uint64]{}
	if err := checkQubits(n); err != nil {
		return zero, err
	}
	phase, start := pauliPrefix(s)
	if err := sparseFactors(s, start, n, func(byte, int) {}); err != nil {
		return zero, err
	}
	w, found := Words(n), min(len(x), len(z))
	if found < w {
		return zero, &BufferTooSmallError{Needed: w, Found: found}
	}
	x, z = x[:w], z[:w]
	clear(x)
	clear(z)
	err := sparseFactors(s, start, n, func(letter byte, q int) {
		a, b, _ := textLetter(letter)
		x[q/64] |= a << uint(q%64)
		z[q/64] |= b << uint(q%64)
	})
	if err != nil {
		return zero, err
	}
	return NewPauli(n, phase, x, z)
}

func pauliWrite(w io.Writer, s string) error {
	n, err := io.WriteString(w, s)
	if err == nil && n != len(s) {
		return io.ErrShortWrite
	}
	return err
}

func writeDense[T ~[]uint64](p *Pauli[T], w io.Writer, reversed bool) error {
	signs := [4]string{"+", "+i", "-", "-i"}
	if reversed {
		signs[1] = "i"
	}
	if err := pauliWrite(w, signs[p.phase.Exponent()]); err != nil {
		return err
	}
	for i := 0; i < p.n; i++ {
		q := i
		if reversed {
			q = p.n - 1 - i
		}
		letter, err := p.Letter(q)
		if err != nil {
			return err
		}
		if err := pauliWrite(w, letter.String()); err != nil {
			return err
		}
	}
	return nil
}

// WritePauli writes i^k as +,+i,-,-i and n letters, qubit zero first; propagates sink errors and short writes.
func WritePauli[T ~[]uint64](p *Pauli[T], w io.Writer) error { return writeDense(p, w, false) }

// WritePauliReversed writes i^k as +,i,-,-i and n letters, qubit zero last; propagates sink errors and short writes.
func WritePauliReversed[T ~[]uint64](p *Pauli[T], w io.Writer) error { return writeDense(p, w, true) }

// WritePauliSparse writes i^k and ascending nonidentity qubit indices, or I; propagates sink errors and short writes.
func WritePauliSparse[T ~[]uint64](p *Pauli[T], w io.Writer) error {
	if err := pauliWrite(w, [4]string{"+", "+i", "-", "-i"}[p.phase.Exponent()]); err != nil {
		return err
	}
	separator := ""
	support := NewSupport(p)
	for q, ok := support.Next(); ok; q, ok = support.Next() {
		letter, err := p.Letter(q)
		if err != nil {
			return err
		}
		if err := pauliWrite(w, separator+letter.String()+strconv.Itoa(q)); err != nil {
			return err
		}
		separator = "*"
	}
	if separator == "" {
		return pauliWrite(w, "I")
	}
	return nil
}
