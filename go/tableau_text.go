package pauli

import (
	"io"
	"strings"
)

func tableauRowStart(row string) int {
	if len(row) > 0 && (row[0] == '+' || row[0] == '-') {
		return 1
	}
	return 0
}

func tableauTextShape(s string) (int, error) {
	n, rows, offset := 0, 0, 0
	for row := range strings.SplitSeq(s, ",") {
		start := tableauRowStart(row)
		letters := row[start:]
		if len(letters) == 0 {
			return 0, &ParseError{Position: offset + start, Reason: "empty row"}
		}
		if q := strings.IndexFunc(letters, func(c rune) bool { return !strings.ContainsRune("IXYZ", c) }); q >= 0 {
			return 0, &ParseError{Position: offset + start + q, Reason: "expected an I, X, Y or Z letter"}
		}
		if rows == 0 {
			n = len(letters)
		} else if len(letters) != n {
			return 0, &ParseError{Position: offset + start + min(n, len(letters)), Reason: "row length differs from the first row"}
		}
		rows++
		offset += len(row) + 1
	}
	if rows != 2*n {
		return 0, &ParseError{Position: len(s), Reason: "expected 2 n rows"}
	}
	return n, nil
}

// ParseTableau parses 2n comma-separated Hermitian rows of n letters, qubit 0 first.
// Each row has optional + or -; bits and signs are uint64 word buffers whose used
// prefixes are shared with the result. Checks ParseError byte positions first,
// InvalidInputError for n next, BufferTooSmallError for bits then signs, and
// NotSymplecticError last. Text and capacity errors leave buffers unchanged.
func ParseTableau(s string, bits, signs []uint64) (Tableau[[]uint64], error) {
	n, err := tableauTextShape(s)
	if err != nil {
		return Tableau[[]uint64]{}, err
	}
	size, err := TableauBitsLen(n)
	if err != nil {
		return Tableau[[]uint64]{}, err
	}
	slen := Words(2 * n)
	if len(bits) < size {
		return Tableau[[]uint64]{}, &BufferTooSmallError{Needed: size, Found: len(bits)}
	}
	if len(signs) < slen {
		return Tableau[[]uint64]{}, &BufferTooSmallError{Needed: slen, Found: len(signs)}
	}
	bits, signs = bits[:size], signs[:slen]
	clear(bits)
	clear(signs)
	t := Tableau[[]uint64]{n, bits, signs}
	for r, row := range strings.Split(s, ",") {
		t.setSign(r, row[0] == '-')
		x, z := t.rowWords(r)
		p := Pauli[[]uint64]{n, PhaseOne, x, z}
		for q, letter := range []byte(row[tableauRowStart(row):]) {
			// Shape validation already checked every letter and qubit.
			_ = p.SetLetter(q, Letter(strings.IndexByte("IXYZ", letter)))
		}
	}
	return NewTableau(n, bits, signs)
}

// WriteTableau writes 2n signed rows of n letters, separated by commas, qubit 0
// first, for a tableau of n qubits. It propagates sink errors, including short writes.
func WriteTableau[T ~[]uint64](t *Tableau[T], w io.Writer) error {
	var one [1]byte
	write := func(c byte) error {
		one[0] = c
		n, err := w.Write(one[:])
		if err == nil && n != 1 {
			return io.ErrShortWrite
		}
		return err
	}
	for r := 0; r < 2*t.n; r++ {
		if r != 0 {
			if err := write(','); err != nil {
				return err
			}
		}
		sign := byte('+')
		if (t.signs[r/64]>>uint(r%64))&1 != 0 {
			sign = '-'
		}
		if err := write(sign); err != nil {
			return err
		}
		x, z := t.rowWords(r)
		for q := 0; q < t.n; q++ {
			a, b := (x[q/64]>>uint(q%64))&1, (z[q/64]>>uint(q%64))&1
			if err := write("IXZY"[a+2*b]); err != nil {
				return err
			}
		}
	}
	return nil
}

// String returns 2n signed Pauli rows of n qubits in canonical text; no errors.
func (t Tableau[T]) String() string {
	var out strings.Builder
	// A strings.Builder always accepts the complete write without error.
	_ = WriteTableau(&t, &out)
	return out.String()
}
