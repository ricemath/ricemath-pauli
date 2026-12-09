package pauli

import (
	"io"
	"strconv"
	"strings"
)

func pauliPrefix(s string) (phase Phase, width int) {
	for k, prefix := range []string{"+i", "-i", "+", "-", "i"} {
		if strings.HasPrefix(s, prefix) {
			return []Phase{PhaseI, PhaseMinusI, PhaseOne, PhaseMinusOne, PhaseI}[k], len(prefix)
		}
	}
	return PhaseOne, 0
}

func denseFactors(s string, start, n int, visit func(byte, int)) error {
	if start == 0 && (s == "" || !strings.ContainsRune("IXYZ", rune(s[0]))) {
		return &ParseError{Position: 0, Reason: "a Pauli string starts with a sign or a letter I, X, Y or Z"}
	}
	for q := 0; q < n; q++ {
		if strings.IndexByte("IXYZ", s[start+q]) < 0 {
			return &ParseError{Position: start + q, Reason: "a Pauli letter is I, X, Y or Z"}
		}
		visit(s[start+q], q)
	}
	if n == 0 {
		return &ParseError{Position: start, Reason: "a Pauli string needs at least one letter"}
	}
	return nil
}

// ParsePauli parses i^k times n qubit letters, zero first; ParseError, InvalidInputError(n), BufferTooSmallError precede writes.
func ParsePauli(s string, x, z []uint64) (Pauli[[]uint64], error) { return parseText(s, 0, x, z, 0) }

// ParsePauliReversed parses i^k times n qubit letters, zero last; ParseError, InvalidInputError(n), BufferTooSmallError precede writes.
func ParsePauliReversed(s string, x, z []uint64) (Pauli[[]uint64], error) {
	return parseText(s, 0, x, z, 1)
}

// ParsePauliSparse parses i^k times ascending XYZ qubit indices or I; InvalidInputError(n), ParseError, BufferTooSmallError precede writes.
func ParsePauliSparse(s string, n int, x, z []uint64) (Pauli[[]uint64], error) {
	return parseText(s, n, x, z, 2)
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
		if factor == "" || !strings.ContainsRune("XYZ", rune(factor[0])) {
			return bad(at)
		}
		if len(factor) == 1 {
			return bad(at + 1)
		}
		q := 0
		for offset := 1; offset < len(factor); offset++ {
			digit := factor[offset]
			if digit < '0' || digit > '9' || (offset > 1 && factor[1] == '0') {
				return bad(at + offset)
			}
			q = q*10 + int(digit-'0')
			if q >= n {
				return bad(at + offset)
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

func parseText(s string, n int, x, z []uint64, mode int) (Pauli[[]uint64], error) {
	zero := Pauli[[]uint64]{}
	phase, start := pauliPrefix(s)
	factors := denseFactors
	if mode == 2 {
		if err := checkQubits(n); err != nil {
			return zero, err
		}
		factors = sparseFactors
	} else {
		n = len(s) - start
	}
	if err := factors(s, start, n, func(byte, int) {}); err != nil {
		return zero, err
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
	// The first pass validated all factors; only the used words change.
	err := factors(s, start, n, func(letter byte, q int) {
		if mode == 1 {
			q = n - 1 - q
		}
		bits := strings.IndexByte("IXZY", letter)
		x[q/64] |= uint64(bits&1) << uint(q%64)
		z[q/64] |= uint64((bits>>1)&1) << uint(q%64)
	})
	return Pauli[[]uint64]{n, phase, x, z}, err
}

func pauliWrite(w io.Writer, s string) error {
	n, err := io.WriteString(w, s)
	if err == nil && n != len(s) {
		return io.ErrShortWrite
	}
	return err
}

func writePauliText[T ~[]uint64](p *Pauli[T], w io.Writer, mode int) error {
	sign := [3][4]string{{"+", "+i", "-", "-i"}, {"+", "i", "-", "-i"}, {"+", "+i", "-", "-i"}}[mode][p.phase.Exponent()]
	if err := pauliWrite(w, sign); err != nil {
		return err
	}
	separator := ""
	for i := 0; i < p.n; i++ {
		q := i
		if mode == 1 {
			q = p.n - 1 - i
		}
		letter := "IXZY"[pairBit(p.x, q)+2*pairBit(p.z, q)]
		text := string(letter)
		if mode == 2 && letter == 'I' {
			continue
		}
		if mode == 2 {
			text = separator + text + strconv.Itoa(q)
			separator = "*"
		}
		if err := pauliWrite(w, text); err != nil {
			return err
		}
	}
	if mode == 2 && separator == "" {
		return pauliWrite(w, "I")
	}
	return nil
}

// WritePauli writes i^k as +,+i,-,-i and n letters, qubit zero first; propagates sink errors and short writes.
func WritePauli[T ~[]uint64](p *Pauli[T], w io.Writer) error { return writePauliText(p, w, 0) }

// WritePauliReversed writes i^k as +,i,-,-i and n letters, qubit zero last; propagates sink errors and short writes.
func WritePauliReversed[T ~[]uint64](p *Pauli[T], w io.Writer) error { return writePauliText(p, w, 1) }

// WritePauliSparse writes i^k and ascending nonidentity qubit indices, or I; propagates sink errors and short writes.
func WritePauliSparse[T ~[]uint64](p *Pauli[T], w io.Writer) error { return writePauliText(p, w, 2) }
