package pauli

import (
	"errors"
	"io"
	"slices"
	"strings"
	"testing"
)

func denseParse(s string) (Pauli[[]uint64], error) {
	return ParsePauli(s, make([]uint64, 257), make([]uint64, 257))
}

func writeText(p *Pauli[[]uint64], write func(*Pauli[[]uint64], io.Writer) error) string {
	var b strings.Builder
	must(true, write(p, &b))
	return b.String()
}

func TestParsePauliReplays(t *testing.T) {
	for _, file := range []string{"text.tsv", "../data/reversed_text.tsv", "../data/sparse_text.tsv"} {
		t.Logf("%s: %+v", file, replay(t.Errorf, file, func(r replayRow) bool { return r.get("function") != "parse_tableau" }, "o", func(r replayRow) (string, error) {
			x, z := []uint64{7}, []uint64{9}
			x, z = slices.Repeat(x, 257), slices.Repeat(z, 257)
			parse, write := ParsePauli, WritePauli[[]uint64]
			if file == "../data/reversed_text.tsv" {
				parse, write = ParsePauliReversed, WritePauliReversed[[]uint64]
			}
			if r.get("function") == "parse_pauli_sparse" {
				parse = func(s string, x, z []uint64) (Pauli[[]uint64], error) {
					return ParsePauliSparse(s, mustInt(r.get("n")), x, z)
				}
			}
			if r.get("function") == "write_pauli_sparse" {
				write = WritePauliSparse[[]uint64]
			}
			p, err := parse(r.get("input"), x, z)
			if err != nil {
				if slices.ContainsFunc(x, func(v uint64) bool { return v != 7 }) || slices.ContainsFunc(z, func(v uint64) bool { return v != 9 }) {
					t.Fatal("mutation on error")
				}
				return "", err
			}
			out := writeText(&p, write)
			if strings.HasPrefix(out, "i") {
				out = "+" + out
			}
			return out, nil
		}))
	}
	table := readFixture(t, "paulis.tsv")
	for _, cells := range table.Rows {
		r := replayRow{table, cells}
		for _, col := range []string{"a", "b", "o"} {
			s := r.get(col)
			if len(s) < 2 || !strings.ContainsAny(s[:1], "+-") {
				continue
			}
			p := must(denseParse(s))
			q := must(ParsePauliSparse(writeText(&p, WritePauliSparse[[]uint64]), p.n, make([]uint64, 256), make([]uint64, 256)))
			if writeText(&p, WritePauli[[]uint64]) != s || pauliText(p) != pauliText(q) {
				t.Fatal(s)
			}
		}
	}
	t.Logf("paulis.tsv: %d rows", len(table.Rows))
}

func TestParsePauliErrors(t *testing.T) {
	for _, parse := range []func(string, []uint64, []uint64) (Pauli[[]uint64], error){ParsePauli, ParsePauliReversed} {
		for _, c := range []struct {
			s   string
			pos int
		}{{"", 0}, {"XA", 1}, {"+", 1}, {"-i", 2}, {"Xé", 1}, {strings.Repeat("I", 16385) + "A", 16385}} {
			x, z := []uint64{7}, []uint64{9}
			_, err := parse(c.s, x, z)
			var e *ParseError
			if !errors.As(err, &e) || e.Position != c.pos || x[0] != 7 || z[0] != 9 {
				t.Fatal(c.s, err)
			}
		}
		_, err := parse(strings.Repeat("I", 16385), nil, nil)
		var e *InvalidInputError
		if !errors.As(err, &e) || e.Name != "n" {
			t.Fatal(err)
		}
	}
}
