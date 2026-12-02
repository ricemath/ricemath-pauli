package pauli

import (
	"fmt"
	"slices"
	"strconv"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-pauli-rust/go/internal/fixture"
)

type replayRow struct {
	table *fixture.Table
	cells []string
}

func (r replayRow) get(column string) string { return r.cells[r.table.Col(column)] }

func must[V any](value V, err error) V {
	if err != nil {
		panic(err)
	}
	return value
}
func (r replayRow) integer(column string) int { return must(strconv.Atoi(r.get(column))) }
func readFixture(_ interface{ Fatal(...any) }, file string) *fixture.Table {
	return must(fixture.Read("../tests/fixtures/" + file))
}

func parsePauli(text string) Pauli[[]uint64] {
	letters, phase := phaseText(text)
	p := Pauli[[]uint64]{len(letters), phase, make([]uint64, (len(letters)+63)/64), make([]uint64, (len(letters)+63)/64)}
	for q := range letters {
		x, z := phaseBits(letters[q])
		p.x[q/64] |= uint64(x) << uint(q%64)
		p.z[q/64] |= uint64(z) << uint(q%64)
	}
	return p
}

func pauliText[T ~[]uint64](p Pauli[T]) string {
	var out strings.Builder
	out.WriteString([]string{"+", "+i", "-", "-i"}[p.phase.Exponent()])
	for q := 0; q < p.n; q++ {
		x, z := (p.x[q/64]>>uint(q%64))&1, (p.z[q/64]>>uint(q%64))&1
		out.WriteByte("IXZY"[x+2*z])
	}
	return out.String()
}

func tableauText[T ~[]uint64](rows []Pauli[T]) string {
	text := make([]string, len(rows))
	for i, row := range rows {
		text[i] = pauliText(row)
	}
	return strings.Join(text, ",")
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
	return func(r replayRow) bool { return slices.Contains(names, strings.Split(r.get("gate"), " ")[0]) }
}
func all(replayRow) bool { return true }

// Exact comparison has no numeric tolerance: WorstError is zero or one (text mismatch).
type (
	replayReport  struct{ Rows, ErrorRows, WorstError int }
	replayTesting interface {
		Fatal(...any)
		Errorf(string, ...any)
	}
)

// replay adapts any argument shape; ERROR requires an error, all other text is exact.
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
		t.Errorf("failed rows: %s: %d of %d\n%s", file, len(failed), report.Rows, strings.Join(failed[:min(len(failed), 20)], "\n"))
	}
	return report
}

func pairReplay[V any](f func(*Pauli[[]uint64], *Pauli[[]uint64]) (V, error)) func(replayRow) (string, error) {
	return func(r replayRow) (string, error) {
		a, b := parsePauli(r.get("a")), parsePauli(r.get("b"))
		v, err := f(&a, &b)
		return fmt.Sprint(v), err
	}
}

type replayCapture struct{ messages []string }

func (c *replayCapture) Fatal(args ...any) { panic(fmt.Sprint(args...)) }
func (c *replayCapture) Errorf(f string, args ...any) {
	c.messages = append(c.messages, fmt.Sprintf(f, args...))
}

// Given a perturbed oracle result, replay rejects it with one failed-rows report.
func TestReplayGuard(t *testing.T) {
	c := &replayCapture{}
	r := replay(c, "sizes.tsv", function("words"), "o", func(row replayRow) (float64, error) {
		v, _ := strconv.ParseFloat(row.get("o"), 64)
		return v * (1 + 1e-6), nil
	})
	check(t, len(c.messages) == 1 && strings.HasPrefix(c.messages[0], "failed rows") && r.WorstError == 1, c, r)
}
