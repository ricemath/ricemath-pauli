package pauli

import (
	"errors"
	"fmt"
	"math"
	"os"
	"path/filepath"
	"reflect"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-pauli-rust/go/internal/fixture"
)

func TestVersionAndModule(t *testing.T) {
	cargo, err := os.ReadFile("../Cargo.toml")
	if err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(string(cargo), "version = \""+Version+"\"") {
		t.Fatal("version differs from Cargo.toml")
	}
	mod, err := os.ReadFile("go.mod")
	if err != nil {
		t.Fatal(err)
	}
	if string(mod) != "module github.com/ricemath/ricemath-pauli-rust/go\n\ngo 1.24\n" {
		t.Fatalf("unexpected module: %s", mod)
	}
	if _, err := os.Stat("go.sum"); !errors.Is(err, os.ErrNotExist) {
		t.Fatalf("go.sum: %v", err)
	}
}

func TestErrors(t *testing.T) {
	sentinels := []error{ErrInvalidInput, ErrSizeMismatch, ErrNotSymplectic, ErrParse, ErrBufferTooSmall}
	cases := []struct {
		err  error
		text string
	}{
		{&InvalidInputError{Name: "q", Reason: "r"}, "invalid input q: r"},
		{&SizeMismatchError{Name: "x", Expected: 1, Found: 2}, "size of x is 2, expected 1"},
		{&NotSymplecticError{}, "the tableau is not symplectic"},
		{&ParseError{Position: 3, Reason: "r"}, "parse error at byte 3: r"},
		{&BufferTooSmallError{Needed: 5, Found: 4}, "output slice has length 4, needs 5"},
	}
	for i, tc := range cases {
		wrapped := fmt.Errorf("wrapped: %w", tc.err)
		if tc.err.Error() != tc.text {
			t.Errorf("text: %s", tc.err)
		}
		for j, sentinel := range sentinels {
			if errors.Is(wrapped, sentinel) != (i == j) {
				t.Errorf("sentinel %d for %T", j, tc.err)
			}
		}
		target := reflect.New(reflect.TypeOf(tc.err))
		if !errors.As(wrapped, target.Interface()) || !reflect.DeepEqual(target.Elem().Interface(), tc.err) {
			t.Errorf("As lost fields for %T", tc.err)
		}
	}
}

func TestFixtures(t *testing.T) {
	cases := []struct {
		name, header string
		rows         int
	}{
		{"gates", "gate\ttableau\to\troute", 21476},
		{"ops", "function\ta\tb\to\troute", 3629},
		{"paulis", "function\tn\ta\tb\to\troute", 3464},
		{"sizes", "function\tn\to\troute", 43},
		{"tableaux", "id\tn\tcircuit\ttableau\tsymplectic\troute", 12256},
		{"text", "function\tinput\to\troute", 109},
	}
	for _, tc := range cases {
		table, err := fixture.Read("../tests/fixtures/" + tc.name + ".tsv")
		if err != nil {
			t.Fatal(err)
		}
		if len(table.Rows) != tc.rows || strings.Join(table.Columns, "\t") != tc.header {
			t.Errorf("%s: rows/header differ", tc.name)
		}
		for i, col := range table.Columns {
			if table.Col(col) != i {
				t.Errorf("column %s", col)
			}
		}
		if table.Col("absent") != -1 {
			t.Fatal("absent column found")
		}
	}
}

func TestReaderEdges(t *testing.T) {
	path := filepath.Join(t.TempDir(), "fixture.tsv")
	for _, text := range []string{"a\tb\nmissing\n", "a\tb\n1\t2\t3\n", "# comment\n"} {
		if err := os.WriteFile(path, []byte(text), 0o600); err != nil {
			t.Fatal(err)
		}
		if _, err := fixture.Read(path); err == nil {
			t.Fatalf("accepted malformed table %q", text)
		}
	}
	text := "# comment\r\na\tb\r\n# skipped\r\n" + strings.Repeat("x", 150000) + "\t\r\n"
	if err := os.WriteFile(path, []byte(text), 0o600); err != nil {
		t.Fatal(err)
	}
	table, err := fixture.Read(path)
	if err != nil || len(table.Rows) != 1 || table.Rows[0][1] != "" {
		t.Fatalf("long row and empty field: %v", err)
	}
	if _, err := fixture.Read(path + ".missing"); err == nil {
		t.Fatal("missing file accepted")
	}
}

func TestFloatFields(t *testing.T) {
	for _, field := range []string{"-", "nan", "inf", "-inf", "1.25", "bad"} {
		v, ok, err := fixture.Float(field)
		switch field {
		case "-":
			if ok || err != nil {
				t.Fatal("missing value")
			}
		case "nan":
			if !ok || err != nil || !math.IsNaN(v) {
				t.Fatal("nan")
			}
		case "inf", "-inf":
			sign := 1
			if field == "-inf" {
				sign = -1
			}
			if !ok || err != nil || !math.IsInf(v, sign) {
				t.Fatal(field)
			}
		case "1.25":
			if !ok || err != nil || v != 1.25 {
				t.Fatal("finite")
			}
		case "bad":
			if err == nil {
				t.Fatal("invalid value accepted")
			}
		}
	}
}

func TestFloatLists(t *testing.T) {
	values, err := fixture.Floats("1.25;inf;-inf;nan", ";")
	if err != nil || len(values) != 4 || values[0] != 1.25 || !math.IsInf(values[1], 1) || !math.IsInf(values[2], -1) || !math.IsNaN(values[3]) {
		t.Fatalf("list: %v, %v", values, err)
	}
	if values, err := fixture.Floats("-", ","); err != nil || len(values) != 0 {
		t.Fatal("missing list")
	}
	for _, field := range []string{"1,bad", "1,-", ""} {
		if _, err := fixture.Floats(field, ","); err == nil {
			t.Fatalf("accepted list %q", field)
		}
	}
}
