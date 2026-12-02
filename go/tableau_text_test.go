package pauli

import (
	"errors"
	"io"
	"slices"
	"strings"
	"testing"
)

func TestParseTableauReplays(t *testing.T) {
	report := replay(t.Errorf, "text.tsv", function("parse_tableau"), "o", func(r replayRow) (string, error) {
		tab, err := ParseTableau(r.get("input"), make([]uint64, 1024), make([]uint64, 8))
		if err != nil {
			return "", err
		}
		return tab.String(), nil
	})
	t.Logf("parse_tableau: %+v", report)
	if report.Rows != 58 || report.ErrorRows != 13 {
		t.Fatal(report)
	}
}

func TestWriteDisplayAndRoundTrip(t *testing.T) {
	table := readFixture(t, "tableaux.tsv")
	count := 0
	for _, cells := range table.Rows {
		r := replayRow{table, cells}
		if r.get("symplectic") != "true" {
			continue
		}
		n, b, s := rawTableau(r.get("tableau"))
		tab := must(NewTableau(n, b, s))
		var out strings.Builder
		if err := WriteTableau(&tab, &out); err != nil {
			t.Fatal(err)
		}
		if out.String() != r.get("tableau") || tab.String() != out.String() {
			t.Fatal("writer mismatch")
		}
		got := must(ParseTableau(out.String(), make([]uint64, len(b)), make([]uint64, len(s))))
		if !slices.Equal(got.bits, b) || !slices.Equal(got.signs, s) {
			t.Fatal("round trip mismatch")
		}
		count++
	}
	t.Logf("tableaux round trip: rows=%d total=%d", count, len(table.Rows))
	if count != 12124 || len(table.Rows) != 12256 {
		t.Fatal(count)
	}
}

func TestTableauErrorsAndCheckOrder(t *testing.T) {
	for _, tc := range []struct {
		text string
		pos  int
	}{
		{"", 0},
		{"+", 1},
		{",+Z", 0},
		{"+X,", 3},
		{"+X,,+Z", 3},
		{"+X,+ZZ", 5},
		{"+XX,+Z", 6},
		{"+X, Z", 3},
		{"+X,+é", 4},
		{"+X", 2},
		{"+iX,+Z", 1},
		{"-iX,+Z", 1},
		{"iX,+Z", 0},
	} {
		b, s := []uint64{7, 7, 7, 7}, []uint64{7}
		_, err := ParseTableau(tc.text, b, s)
		var pe *ParseError
		if !errors.As(err, &pe) || pe.Position != tc.pos {
			t.Fatalf("%q: %v", tc.text, err)
		}
		if !slices.Equal(b, []uint64{7, 7, 7, 7}) || s[0] != 7 {
			t.Fatal("changed on parse error")
		}
		_, err = ParseTableau(tc.text, nil, nil)
		if !errors.As(err, &pe) {
			t.Fatal(err)
		}
	}
	for _, tc := range []struct {
		text                string
		b, s, needed, found int
	}{
		{"+X,+Z", 3, 1, 4, 3}, {"+X,+Z", 4, 0, 1, 0}, {"+X,+X", 0, 0, 4, 0},
	} {
		_, err := ParseTableau(tc.text, make([]uint64, tc.b), make([]uint64, tc.s))
		var be *BufferTooSmallError
		if !errors.As(err, &be) || be.Needed != tc.needed || be.Found != tc.found {
			t.Fatal(err)
		}
	}
	_, err := ParseTableau("+X,+X", make([]uint64, 4), make([]uint64, 1))
	if !errors.Is(err, ErrNotSymplectic) {
		t.Fatal(err)
	}
}

func TestOptionalSignsAndStoragePrefixes(t *testing.T) {
	b, s := []uint64{0, 0, 0, 0, 99, 99, 99}, []uint64{0, 99, 99}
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
