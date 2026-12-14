package pauli

import (
	"errors"
	"io"
	"strings"
	"testing"
)

func writeText(p *Pauli[[]uint64], write func(*Pauli[[]uint64], io.Writer) error) string {
	var b strings.Builder
	must(true, write(p, &b))
	return b.String()
}

func TestParsePauliReplays(t *testing.T) {
	for _, file := range []string{"text.tsv", "tests/data/reversed_text.tsv", "tests/data/sparse_text.tsv"} {
		t.Logf("%s: %+v", file, replay(t, t.Errorf, file, func(r replayRow) bool { return r.get("function") != "parse_tableau" }, "o", func(r replayRow) (string, error) {
			x, z := make([]uint64, 257), make([]uint64, 257)
			parse, write := ParsePauli, WritePauli[[]uint64]
			if file == "tests/data/reversed_text.tsv" {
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
				return "", err
			}
			out := writeText(&p, write)
			if strings.HasPrefix(out, "i") {
				out = "+" + out
			}
			return out, nil
		}))
	}
	t.Logf("paulis.tsv: %+v", replay(t, t.Errorf, "paulis.tsv", all, "a", func(r replayRow) (string, error) {
		for _, col := range []string{"a", "b", "o"} {
			s := r.get(col)
			if len(s) > 1 && strings.ContainsAny(s[:1], "+-") {
				p := must(ParsePauli(s, make([]uint64, 257), make([]uint64, 257)))
				if writeText(&p, WritePauli[[]uint64]) != s {
					t.Fatal(s)
				}
			}
		}
		return r.get("a"), nil
	}))
}

func TestParsePauliErrors(t *testing.T) {
	x, z := []uint64{7}, []uint64{9}
	_, err := ParsePauli(strings.Repeat("I", 16385), x, z)
	var e *InvalidInputError
	if !errors.As(err, &e) || e.Name != "n" || x[0] != 7 || z[0] != 9 {
		t.Fatal(err)
	}
}
