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
	t.Logf("text.tsv: %+v", replay(t.Errorf, "text.tsv", function("parse_pauli"), "o", func(r replayRow) (string, error) {
		p, err := denseParse(r.get("input"))
		if err != nil {
			return "", err
		}
		return writeText(&p, WritePauli[[]uint64]), nil
	}))
	for _, file := range []string{"../data/reversed_text.tsv", "../data/sparse_text.tsv"} {
		t.Logf("%s: %+v", file, replay(t.Errorf, file, all, "o", func(r replayRow) (string, error) {
			s := r.get("input")
			x, z := make([]uint64, 257), make([]uint64, 257)
			for i := range x {
				x[i], z[i] = 7, 7
			}
			var p Pauli[[]uint64]
			var err error
			switch r.get("function") {
			case "parse_pauli_reversed":
				p, err = ParsePauliReversed(s, x, z)
				if err == nil {
                    letters,phase:=phaseText(r.get("o"));body:=[]byte(letters)
                    slices.Reverse(body)
                    want:=[]string{"+","+i","-","-i"}[phase.Exponent()]+string(body)
                    if pauliText(p)!=want {t.Fatal("reversed qubit order")}
					out := writeText(&p, WritePauliReversed[[]uint64])
					q := must(ParsePauliReversed(out, make([]uint64, 257), make([]uint64, 257)))
					if pauliText(q) != pauliText(p) {
						t.Fatal("reversed round trip")
					}
					if strings.HasPrefix(out, "i") {
						out = "+" + out
					}
					return out, nil
				}
			case "parse_pauli_sparse":
				p, err = ParsePauliSparse(s, mustInt(r.get("n")), x, z)
			case "write_pauli_sparse":
				p, err = ParsePauli(s, x, z)
				if err == nil {
					return writeText(&p, WritePauliSparse[[]uint64]), nil
				}
			}
			if err != nil {
				for i := range x {
					if x[i] != 7 || z[i] != 7 {
						t.Fatal("changed on error")
					}
				}
				return "", err
			}
			for i := Words(p.n); i < len(x); i++ {
				if x[i] != 7 || z[i] != 7 {
					t.Fatal("changed tail")
				}
			}
			return writeText(&p, WritePauli[[]uint64]), nil
		}))
	}
}

func TestWritePauliMatchesProductRowsAndSparseRoundTrip(t *testing.T) {
	table := readFixture(t, "paulis.tsv")
	for _, cells := range table.Rows {
		r := replayRow{table, cells}
		for _, col := range []string{"a", "b", "o"} {
			s := r.get(col)
			if len(s) < 2 || !strings.ContainsAny(s[:1], "+-") {
				continue
			}
			p := must(denseParse(s))
			if got := writeText(&p, WritePauli[[]uint64]); got != s {
				t.Fatalf("%s != %s", got, s)
			}
			sparse := writeText(&p, WritePauliSparse[[]uint64])
			q := must(ParsePauliSparse(sparse, p.n, make([]uint64, 256), make([]uint64, 256)))
			if pauliText(p) != pauliText(q) {
				t.Fatal("sparse round trip")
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
			x, z := []uint64{7, 7, 7}, []uint64{9, 9, 9}
			_, err := parse(c.s, x, z)
			var e *ParseError
			if !errors.As(err, &e) || e.Position != c.pos {
				t.Fatalf("%q: %v", c.s, err)
			}
			if !slices.Equal(x, []uint64{7, 7, 7}) || !slices.Equal(z, []uint64{9, 9, 9}) {
				t.Fatal("mutation")
			}
		}
		_, err := parse(strings.Repeat("I", 16385), nil, nil)
		var invalid *InvalidInputError
		if !errors.As(err, &invalid) || invalid.Name != "n" {
			t.Fatal(err)
		}
		for _, size := range [][2]int{{0, 2}, {2, 0}, {1, 2}, {2, 1}} {
			x, z := []uint64{7, 7}, []uint64{7, 7}
			_, err = parse(strings.Repeat("I", 65), x[:size[0]], z[:size[1]])
			var e *BufferTooSmallError
			if !errors.As(err, &e) || e.Needed != 2 || e.Found != min(size[0], size[1]) || x[0] != 7 || z[0] != 7 {
				t.Fatal(err)
			}
		}
	}
	x, z := []uint64{7, 7, 7}, []uint64{7, 7, 7}
	p := must(ParsePauli("-Z", x, z))
	if p.n != 1 || p.phase.Exponent() != 2 || !slices.Equal(x, []uint64{0, 7, 7}) || !slices.Equal(z, []uint64{1, 7, 7}) {
		t.Fatal("prefix storage")
	}
}

func TestSparseErrorOrderAndPositions(t *testing.T) {
	for _, c := range []struct {
		s      string
		n, pos int
	}{{"", 1, 0}, {"-i", 1, 2}, {"X01", 2, 2}, {"X0*X0", 2, 4}, {"X5*X3", 6, 4}, {"X64", 64, 2}, {"X0*", 1, 3}, {"Xé", 1, 1}} {
		_, err := ParsePauliSparse(c.s, c.n, nil, nil)
		var e *ParseError
		if !errors.As(err, &e) || e.Position != c.pos {
			t.Fatalf("%s: %v", c.s, err)
		}
	}
	for _, n := range []int{0, 16385} {
		_, err := ParsePauliSparse("?", n, nil, nil)
		var e *InvalidInputError
		if !errors.As(err, &e) || e.Name != "n" {
			t.Fatal(err)
		}
	}
	for _, size := range [][2]int{{0, 2}, {2, 0}, {1, 2}, {2, 1}} {
		x, z := []uint64{7, 7}, []uint64{7, 7}
		_, err := ParsePauliSparse("X64", 65, x[:size[0]], z[:size[1]])
		var e *BufferTooSmallError
		if !errors.As(err, &e) || e.Needed != 2 || e.Found != min(size[0], size[1]) || x[0] != 7 || z[0] != 7 {
			t.Fatal(err)
		}
	}
}

type shortPauliWriter struct{}

func (shortPauliWriter) Write([]byte) (int, error) { return 0, nil }
func TestPauliWritersPropagateSinkErrors(t *testing.T) {
	p := must(denseParse("+iXYZ"))
	reader, writer := io.Pipe()
	must(true, reader.Close())
	defer func() { must(true, writer.Close()) }()
	for _, write := range []func(*Pauli[[]uint64], io.Writer) error{WritePauli[[]uint64], WritePauliSparse[[]uint64], WritePauliReversed[[]uint64]} {
		if err := write(&p, writer); !errors.Is(err, io.ErrClosedPipe) {
			t.Fatal(err)
		}
		if err := write(&p, shortPauliWriter{}); !errors.Is(err, io.ErrShortWrite) {
			t.Fatal(err)
		}
	}
}
