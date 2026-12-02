package pauli

import (
	"fmt"
	"strconv"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-pauli-rust/go/internal/fixture"
)

type replayRow struct {
	table *fixture.Table
	cells []string
}

func (r replayRow) get(column string) string {
	i := r.table.Col(column)
	if i < 0 {
		panic("missing column: " + column)
	}
	return r.cells[i]
}
func (r replayRow) integer(column string) int {
	v, err := strconv.Atoi(r.get(column))
	if err != nil {
		panic(err)
	}
	return v
}
func readFixture(t interface{ Fatal(...any) }, file string) *fixture.Table {
	table, err := fixture.Read("../tests/fixtures/" + file)
	if err != nil {
		t.Fatal(err)
	}
	return table
}

// parsePauli decodes fixture signs and letters independently of the package constructors.
func parsePauli(text string) Pauli[[]uint64] {
	cut := strings.IndexAny(text, "IXYZ")
	if cut < 0 {
		panic("no Pauli letter")
	}
	sign, letters := text[:cut], text[cut:]
	phases := map[string]Phase{"+": PhaseOne, "+i": PhaseI, "-": PhaseMinusOne, "-i": PhaseMinusI}
	phase, ok := phases[sign]
	if !ok {
		panic("bad sign")
	}
	p := Pauli[[]uint64]{len(letters), phase, make([]uint64, (len(letters)+63)/64), make([]uint64, (len(letters)+63)/64)}
	for q, c := range letters {
		v := strings.IndexRune("IXZY", c)
		if v < 0 {
			panic("bad letter")
		}
		p.x[q/64] |= uint64(v&1) << uint(q%64)
		p.z[q/64] |= uint64(v>>1) << uint(q%64)
	}
	return p
}

// pauliText writes the exact phase and bits independently of Letter and text APIs.
func pauliText[T ~[]uint64](p Pauli[T]) string {
	var out strings.Builder
	out.WriteString([]string{"+", "+i", "-", "-i"}[p.phase.Exponent()])
	for q := 0; q < p.n; q++ {
		x, z := (p.x[q/64]>>uint(q%64))&1, (p.z[q/64]>>uint(q%64))&1
		out.WriteByte("IXZY"[x+2*z])
	}
	return out.String()
}

// Fixture tableaux retain invalid symplectic rows, using the Rust row-major layout.
type fixtureTableau struct {
	n           int
	bits, signs []uint64
}

func parseTableau(text string) fixtureTableau {
	rows := strings.Split(text, ",")
	n := parsePauli(rows[0]).n
	if len(rows) != 2*n {
		panic("not 2n rows")
	}
	w := (n + 63) / 64
	out := fixtureTableau{n, make([]uint64, 4*n*w), make([]uint64, (2*n+63)/64)}
	for i, row := range rows {
		p := parsePauli(row)
		if p.n != n || !p.phase.IsReal() {
			panic("bad tableau row")
		}
		copy(out.bits[2*i*w:], p.x)
		copy(out.bits[(2*i+1)*w:], p.z)
		if p.phase == PhaseMinusOne {
			out.signs[i/64] |= uint64(1) << uint(i%64)
		}
	}
	return out
}
func tableauText(p fixtureTableau) string {
	rows := make([]string, 2*p.n)
	w := (p.n + 63) / 64
	for i := range rows {
		phase := PhaseOne
		if (p.signs[i/64]>>uint(i%64))&1 != 0 {
			phase = PhaseMinusOne
		}
		rows[i] = pauliText(Pauli[[]uint64]{p.n, phase, p.bits[2*i*w : (2*i+1)*w], p.bits[(2*i+1)*w : (2*i+2)*w]})
	}
	return strings.Join(rows, ",")
}
func parseGate(t *testing.T, text string) Gate { return fixtureGate(t, text) }
func parseCircuit(t *testing.T, text string) []Gate {
	if text == "-" {
		return nil
	}
	parts := strings.Split(text, ";")
	out := make([]Gate, len(parts))
	for i, p := range parts {
		out[i] = parseGate(t, p)
	}
	return out
}
func function(name string) func(replayRow) bool {
	return func(r replayRow) bool { return r.get("function") == name }
}
func gateNamed(names ...string) func(replayRow) bool {
	return func(r replayRow) bool {
		name := strings.Split(r.get("gate"), " ")[0]
		for _, n := range names {
			if n == name {
				return true
			}
		}
		return false
	}
}
func all(replayRow) bool { return true }

// Exact comparison has no numeric tolerance: WorstError is zero or one (text mismatch).
type replayReport struct{ Rows, ErrorRows, WorstError int }
type replayTesting interface {
	Fatal(...any)
	Errorf(string, ...any)
}

// replay accepts any argument shape through a row adapter and any printable result type.
// ERROR requires an error; every other result must match exactly. All failures are collected.
func replay[V any](t replayTesting, file string, keep func(replayRow) bool, expected string, f func(replayRow) (V, error)) replayReport {
	table := readFixture(t, file)
	report := replayReport{}
	failed := []string{}
	for _, cells := range table.Rows {
		r := replayRow{table, cells}
		if !keep(r) {
			continue
		}
		report.Rows++
		want := r.get(expected)
		got, err := f(r)
		ok := err == nil && fmt.Sprint(got) == want
		if want == "ERROR" {
			report.ErrorRows++
			ok = err != nil
		}
		if !ok {
			report.WorstError = 1
			failed = append(failed, fmt.Sprintf("%.300s => %.200v (%v)", strings.Join(cells, " | "), got, err))
		}
	}
	if report.Rows == 0 {
		failed = append(failed, "no row selected")
	}
	if len(failed) > 0 {
		count := len(failed)
		if count > 20 {
			failed = failed[:20]
		}
		t.Errorf("failed rows: %s: %d of %d\n%s", file, count, report.Rows, strings.Join(failed, "\n"))
	}
	return report
}

type replayCapture struct{ messages []string }

func (c *replayCapture) Fatal(args ...any) { panic(fmt.Sprint(args...)) }
func (c *replayCapture) Errorf(f string, args ...any) {
	c.messages = append(c.messages, fmt.Sprintf(f, args...))
}

// Given wrong, missing and erroneous outputs, when replayed, then one failed-rows message reports them.
func TestReplayGuard(t *testing.T) {
	for _, which := range []string{"numeric", "error", "empty"} {
		c := &replayCapture{}
		keep := function("words")
		if which == "empty" {
			keep = function("absent")
		}
		r := replay(c, "sizes.tsv", keep, "o", func(row replayRow) (string, error) {
			if which == "error" {
				return "", ErrInvalidInput
			}
			v, _ := strconv.ParseFloat(row.get("o"), 64)
			return strconv.FormatFloat(v*(1+1e-6), 'g', -1, 64), nil
		})
		if len(c.messages) != 1 || !strings.HasPrefix(c.messages[0], "failed rows") || (which != "empty" && r.WorstError != 1) {
			t.Fatal(c, r)
		}
	}
	table := readFixture(t, "ops.tsv")
	for _, cells := range table.Rows {
		r := replayRow{table, cells}
		for _, col := range []string{"a", "o"} {
			if r.get(col) != "ERROR" {
				if got := tableauText(parseTableau(r.get(col))); got != r.get(col) {
					t.Fatal("tableau roundtrip")
				}
			}
		}
	}
	gates := readFixture(t, "gates.tsv")
	row := replayRow{gates, gates.Rows[0]}
	if !all(row) || !gateNamed(strings.Fields(row.get("gate"))[0])(row) || gateNamed("absent")(row) || len(parseCircuit(t, "-")) != 0 || len(parseCircuit(t, "H 0;CX 0 1")) != 2 {
		t.Fatal("selectors/circuit")
	}
}
