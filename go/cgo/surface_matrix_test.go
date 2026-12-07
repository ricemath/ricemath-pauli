//go:build cgo

package paulicgo

import (
	"os"
	"strconv"
	"strings"
	"testing"
	"time"

	pauli "github.com/ricemath/ricemath-pauli-rust/go"
)

// Parse, compute and write go through the C library only; the Go core is not called for results.
func matrixPauli(t *testing.T, s string) pstring {
	t.Helper()
	w := pauli.Words(len(s))
	p, err := ParsePauli(s, make([]uint64, w), make([]uint64, w))
	if err != nil {
		t.Fatalf("parse %q: %v", s, err)
	}
	return p
}

func matrixTableau(t *testing.T, s string) tableau {
	t.Helper()
	n := len(strings.TrimLeft(strings.Split(s, ",")[0], "+-"))
	tab, err := ParseTableau(s, make([]uint64, must(TableauBitsLen(n))), make([]uint64, must(TableauSignsLen(n))))
	if err != nil {
		t.Fatalf("parse %q: %v", s, err)
	}
	return tab
}

func matrixPauliText(t *testing.T, p *pstring) string {
	t.Helper()
	var b strings.Builder
	if err := WritePauli(p, &b); err != nil {
		t.Fatal(err)
	}
	return b.String()
}

func matrixTableauText(t *testing.T, tab *tableau) string {
	t.Helper()
	var b strings.Builder
	if err := WriteTableau(tab, &b); err != nil {
		t.Fatal(err)
	}
	return b.String()
}

func matrixRunPauli(t *testing.T, f []string, n int) (got string, ok bool, err error) {
	t.Helper()
	switch f[0] {
	case "product":
		a, b, o := matrixPauli(t, f[2]), matrixPauli(t, f[3]), emptyPauli(n)
		err = Product(&a, &b, &o)
		got = matrixPauliText(t, &o)
	case "commutes":
		a, b := matrixPauli(t, f[2]), matrixPauli(t, f[3])
		var c bool
		c, err = Commutes(&a, &b)
		got = strconv.FormatBool(c)
	case "symplectic_inner_product":
		a, b := matrixPauli(t, f[2]), matrixPauli(t, f[3])
		var v uint8
		v, err = SymplecticInnerProduct(&a, &b)
		got = strconv.Itoa(int(v))
	case "weight":
		a := matrixPauli(t, f[2])
		got = strconv.Itoa(Weight(&a))
	case "parse_pauli":
		a := matrixPauli(t, f[2])
		got = matrixPauliText(t, &a)
	case "synthesis_bound":
		var v int
		v, err = SynthesisBound(n)
		got = strconv.Itoa(v)
	default:
		return "", false, nil
	}
	return got, true, err
}

func matrixRunTableau(t *testing.T, f []string, n int) (got string, ok bool, err error) {
	t.Helper()
	switch f[0] {
	case "conjugate":
		tab, p, o := matrixTableau(t, f[2]), matrixPauli(t, f[3]), emptyPauli(n)
		err = Conjugate(&tab, &p, &o)
		got = matrixPauliText(t, &o)
	case "compose":
		a, b, o := matrixTableau(t, f[2]), matrixTableau(t, f[3]), identity(n)
		err = Compose(&a, &b, &o)
		got = matrixTableauText(t, &o)
	case "inverse":
		a, o := matrixTableau(t, f[2]), identity(n)
		err = Inverse(&a, &o)
		got = matrixTableauText(t, &o)
	case "apply_circuit":
		parts := strings.Split(f[2], ";")
		gates := make([]pauli.Gate, 0, len(parts))
		for _, g := range parts {
			gates = append(gates, parseGate(g))
		}
		o := identity(n)
		err = ApplyCircuit(&o, gates)
		got = matrixTableauText(t, &o)
	default:
		return "", false, nil
	}
	return got, true, err
}

func matrixRun(t *testing.T, f []string) string {
	t.Helper()
	n := must(strconv.Atoi(f[1]))
	got, ok, err := matrixRunPauli(t, f, n)
	if !ok {
		got, ok, err = matrixRunTableau(t, f, n)
	}
	if !ok {
		t.Fatalf("unknown operation %q", f[0])
	}
	if err != nil {
		t.Fatalf("%v: %v", f, err)
	}
	return got
}

// Given surface_matrix.tsv, when the Go cgo surface runs every row, then each result is the text of column o.
func TestSurfaceMatrixGoCgoMatchesExactly(t *testing.T) {
	start := time.Now()
	data, err := os.ReadFile("../../tools/sverif/generated/surface_matrix.tsv")
	if err != nil {
		t.Fatal(err)
	}
	text := string(data)
	if !strings.HasPrefix(text, "# generator: tools/sverif/surface_matrix.py ") {
		t.Fatal("generator header missing")
	}
	count := 0
	for _, line := range strings.Split(strings.TrimRight(text, "\n"), "\n") {
		if strings.HasPrefix(line, "#") || line == "function\tn\ta\tb\to" {
			continue
		}
		f := strings.Split(line, "\t")
		if got := matrixRun(t, f); got != f[4] {
			t.Errorf("%s: got %q want %q", line, got, f[4])
		}
		count++
	}
	if count != 500 {
		t.Fatalf("rows: %d, want 500", count)
	}
	if time.Since(start) > time.Minute {
		t.Fatal("over one minute")
	}
}
