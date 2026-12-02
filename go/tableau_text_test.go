package pauli

import (
	"errors"
	"io"
	"strings"
	"testing"
)

func TestParseTableauReplays(t *testing.T) {
	t.Logf("text: %+v", replay(t.Errorf, "text.tsv", function("parse_tableau"), "o", func(r replayRow) (string, error) {
		tab, err := ParseTableau(r.get("input"), make([]uint64, 1024), make([]uint64, 8))
		return tab.String(), err
	}))
	t.Logf("tableaux: %+v", replay(t.Errorf, "tableaux.tsv", all, "symplectic", func(r replayRow) (bool, error) {
		n, b, s := rawTableau(r.get("tableau"))
		tab, err := ParseTableau(r.get("tableau"), make([]uint64, len(b)), make([]uint64, len(s)))
		if err != nil {
			requireError(t, err, &NotSymplecticError{})
			return false, nil
		}
		var out strings.Builder
		must(0, WriteTableau(&tab, &out))
		if out.String() != r.get("tableau") || tab.String() != out.String() || tab.N() != n {
			t.Fatal("round trip")
		}
		return true, nil
	}))
}

func TestTableauErrorsAndCheckOrder(t *testing.T) {
	for _, tc := range []struct {
		text string
		pos  int
	}{{"", 0}, {"+", 1}, {",+Z", 0}, {"+X,", 3}, {"+X,,+Z", 3}, {"+X,+ZZ", 5}, {"+XX,+Z", 6}, {"+X, Z", 3}, {"+X,+é", 4}, {"+X", 2}, {"+iX,+Z", 1}, {"-iX,+Z", 1}, {"iX,+Z", 0}} {
		b, s := []uint64{7, 7, 7, 7}, []uint64{7}
		_, err := ParseTableau(tc.text, b, s)
		var pe *ParseError
		if !errors.As(err, &pe) || pe.Position != tc.pos || b[0] != 7 || b[3] != 7 || s[0] != 7 {
			t.Fatal(tc, err)
		}
		_, err = ParseTableau(tc.text, nil, nil)
		requireError(t, err, pe)
	}
	for _, tc := range []struct {
		text                string
		b, s, needed, found int
	}{{"+X,+Z", 3, 1, 4, 3}, {"+X,+Z", 4, 0, 1, 0}, {"+X,+X", 0, 0, 4, 0}} {
		_, err := ParseTableau(tc.text, make([]uint64, tc.b), make([]uint64, tc.s))
		requireError(t, err, &BufferTooSmallError{tc.needed, tc.found})
	}
}

func TestOptionalSignsAndStoragePrefixes(t *testing.T) {
	b, s := []uint64{0, 0, 0, 0, 99}, []uint64{0, 99}
	tab := must(ParseTableau("Z,-X", b, s))
	if tab.String() != "+Z,-X" || len(tab.bits) != 4 || len(tab.signs) != 1 || b[4] != 99 || s[1] != 99 {
		t.Fatal(tab)
	}
}

type limitedSink struct{ remaining int }

func (s *limitedSink) Write(p []byte) (int, error) {
	if len(p) > s.remaining {
		return 0, io.ErrClosedPipe
	}
	s.remaining -= len(p)
	return len(p), nil
}

func TestWriterPropagatesSinkErrors(t *testing.T) {
	tab := identityTableau(1)
	for limit := 0; limit <= 5; limit++ {
		err := WriteTableau(&tab, &limitedSink{limit})
		if (limit < 5 && !errors.Is(err, io.ErrClosedPipe)) || (limit == 5 && err != nil) {
			t.Fatal(limit, err)
		}
	}
}
