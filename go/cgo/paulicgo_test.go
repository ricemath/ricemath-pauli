//go:build cgo

package paulicgo

import (
	"errors"
	"fmt"
	"slices"
	"strconv"
	"strings"
	"sync"
	"testing"

	pauli "github.com/ricemath/ricemath-pauli-rust/go"
	"github.com/ricemath/ricemath-pauli-rust/go/internal/fixture"
)

type (
	tableau = pauli.Tableau[[]uint64]
	pstring = pauli.Pauli[[]uint64]
)

// impl lists the functions that both packages have, so one table-driven test runs against each.
type impl struct {
	words                           func(int) int
	bitsLen, signsLen               func(int) (int, error)
	isSymplectic                    func(int, []uint64) (bool, error)
	gate                            func(*tableau, pauli.Gate) error
	conjugate                       func(*tableau, *pstring, *pstring) error
	compose                         func(*tableau, *tableau, *tableau) error
	inverse                         func(*tableau, *tableau) error
	product                         func(*pstring, *pstring, *pstring) error
	commutes                        func(*pstring, *pstring) (bool, error)
	inner                           func(*pstring, *pstring) (uint8, error)
	weight                          func(*pstring) int
	circuit                         func(*tableau, []pauli.Gate) error
	single                          [6]func(*tableau, int) error
	double                          [3]func(*tableau, int, int) error
}

var (
	pure = impl{pauli.Words, pauli.TableauBitsLen, pauli.TableauSignsLen, pauli.IsSymplectic, pauli.ApplyGate[[]uint64],
		pauli.Conjugate[[]uint64, []uint64, []uint64], pauli.Compose[[]uint64, []uint64, []uint64], pauli.Inverse[[]uint64, []uint64],
		pauli.Product[[]uint64, []uint64, []uint64], pauli.Commutes[[]uint64, []uint64], pauli.SymplecticInnerProduct[[]uint64, []uint64],
		pauli.Weight[[]uint64], pauli.ApplyCircuit[[]uint64],
		[6]func(*tableau, int) error{pauli.ApplyH[[]uint64], pauli.ApplyS[[]uint64], pauli.ApplySDag[[]uint64], pauli.ApplyX[[]uint64], pauli.ApplyY[[]uint64], pauli.ApplyZ[[]uint64]},
		[3]func(*tableau, int, int) error{pauli.ApplyCx[[]uint64], pauli.ApplyCz[[]uint64], pauli.ApplySwap[[]uint64]}}
	viaC = impl{Words, TableauBitsLen, TableauSignsLen, IsSymplectic, ApplyGate[[]uint64],
		Conjugate[[]uint64, []uint64, []uint64], Compose[[]uint64, []uint64, []uint64], Inverse[[]uint64, []uint64],
		Product[[]uint64, []uint64, []uint64], Commutes[[]uint64, []uint64], SymplecticInnerProduct[[]uint64, []uint64],
		Weight[[]uint64], ApplyCircuit[[]uint64],
		[6]func(*tableau, int) error{ApplyH[[]uint64], ApplyS[[]uint64], ApplySDag[[]uint64], ApplyX[[]uint64], ApplyY[[]uint64], ApplyZ[[]uint64]},
		[3]func(*tableau, int, int) error{ApplyCx[[]uint64], ApplyCz[[]uint64], ApplySwap[[]uint64]}}
)

type row struct {
	t *fixture.Table
	c []string
}

func (r row) get(col string) string { return r.c[r.t.Col(col)] }

func must[V any](v V, err error) V {
	if err != nil {
		panic(err)
	}
	return v
}

func fixtureRows(t testing.TB, file string, keep func(row) bool) []row {
	t.Helper()
	table, err := fixture.Read("../../tests/fixtures/" + file)
	if err != nil {
		t.Fatal(err)
	}
	var out []row
	for _, c := range table.Rows {
		if r := (row{table, c}); keep(r) {
			out = append(out, r)
		}
	}
	return out
}

func parsePauli(text string) pstring {
	exp := 0
	for k, sign := range []string{"+", "+i", "-", "-i"} {
		if strings.HasPrefix(text, sign) && !strings.HasPrefix(text[len(sign):], "i") {
			exp = k
		}
	}
	letters := strings.TrimLeft(text, "+-i")
	w := pauli.Words(len(letters))
	x, z := make([]uint64, w), make([]uint64, w)
	for q, l := range []byte(letters) {
		i := strings.IndexByte("IXZY", l)
		x[q/64] |= uint64(i&1) << (q % 64)
		z[q/64] |= uint64(i>>1) << (q % 64)
	}
	return must(pauli.NewPauli(len(letters), pauli.PhaseFromExponent(uint32(exp)), x, z))
}

func pauliText(p pstring) string {
	out := []byte([]string{"+", "+i", "-", "-i"}[p.Phase().Exponent()])
	for q := 0; q < p.N(); q++ {
		out = append(out, "IXZY"[(p.X()[q/64]>>(q%64))&1+2*((p.Z()[q/64]>>(q%64))&1)])
	}
	return string(out)
}

func rawTableau(text string) (int, []uint64, []uint64) {
	rows := strings.Split(text, ",")
	n := len(rows) / 2
	w := pauli.Words(n)
	bits, signs := make([]uint64, 4*n*w), make([]uint64, pauli.Words(2*n))
	for r, rt := range rows {
		p := parsePauli(rt)
		copy(bits[2*w*r:], p.X())
		copy(bits[2*w*r+w:], p.Z())
		if p.Phase() == pauli.PhaseMinusOne {
			signs[r/64] |= 1 << (r % 64)
		}
	}
	return n, bits, signs
}

func parseTableau(text string) tableau { return must(pauli.NewTableau(rawTableau(text))) }

func identity(n int) tableau {
	return must(pauli.TableauIdentity(n, make([]uint64, must(pauli.TableauBitsLen(n))), make([]uint64, must(pauli.TableauSignsLen(n)))))
}

func tableauText(t tableau) string {
	rows := make([]string, 2*t.N())
	for r := range rows {
		rows[r] = pauliText(must(t.Row(r)))
	}
	return strings.Join(rows, ",")
}

func emptyPauli(n int) pstring {
	return must(pauli.PauliIdentity(n, make([]uint64, pauli.Words(n)), make([]uint64, pauli.Words(n))))
}

func parseGate(text string) pauli.Gate {
	f := strings.Fields(text)
	g := pauli.Gate{Kind: pauli.GateKind(slices.Index([]string{"H", "S", "SDG", "X", "Y", "Z", "CX", "CZ", "SWAP"}, f[0]))}
	g.A = must(strconv.Atoi(f[1]))
	if len(f) > 2 {
		g.B = must(strconv.Atoi(f[2]))
	}
	return g
}

func sameError(a, b error) bool {
	if fmt.Sprintf("%T", a) != fmt.Sprintf("%T", b) {
		return false
	}
	var ia, ib *pauli.InvalidInputError
	var sa, sb *pauli.SizeMismatchError
	if errors.As(a, &ia) && errors.As(b, &ib) {
		return ia.Name == ib.Name
	}
	if errors.As(a, &sa) && errors.As(b, &sb) {
		return *sa == *sb
	}
	return true
}

// agree runs both functions on each selected row. Values are exact text, so the tolerance is 0: equal
// text is the bound. An ERROR row needs an error of the same type and input name from both functions.
func agree(t *testing.T, file, col string, keep func(row) bool, goFn, cgoFn func(row) (string, error)) {
	t.Helper()
	count, same, errorRows := 0, 0, 0
	for _, r := range fixtureRows(t, file, keep) {
		count++
		want := r.get(col)
		gv, ge := goFn(r)
		cv, ce := cgoFn(r)
		switch {
		case want == "ERROR":
			errorRows++
			if ge == nil || ce == nil || !sameError(ge, ce) {
				t.Errorf("%s %v: go error %v, cgo error %v", file, r.c, ge, ce)
			}
		case ge != nil || ce != nil || gv != want || cv != want:
			t.Errorf("%s %.200v: want %s, go %s (%v), cgo %s (%v)", file, r.c, want, gv, ge, cv, ce)
		}
		if gv == cv {
			same++
		}
	}
	if count == 0 {
		t.Fatalf("%s: no row selected", file)
	}
	t.Logf("%s: %d rows, %d error rows, %d rows with equal bits", file, count, errorRows, same)
}

func named(names ...string) func(row) bool {
	return func(r row) bool { return slices.Contains(names, r.get("function")) }
}

func sizeRow(f func(impl) func(int) (int, error)) func(impl) func(row) (string, error) {
	return func(m impl) func(row) (string, error) {
		return func(r row) (string, error) {
			v, err := f(m)(must(strconv.Atoi(r.get("n"))))
			return strconv.Itoa(v), err
		}
	}
}

func TestSizesAgree(t *testing.T) {
	words := func(m impl) func(int) (int, error) { return func(n int) (int, error) { return m.words(n), nil } }
	for name, f := range map[string]func(impl) func(int) (int, error){
		"words":            words,
		"tableau_bits_len": func(m impl) func(int) (int, error) { return m.bitsLen },
		"tableau_signs_len": func(m impl) func(int) (int, error) { return m.signsLen },
	} {
		run := sizeRow(f)
		agree(t, "sizes.tsv", "o", named(name), run(pure), run(viaC))
	}
}

func gateRow(m impl) func(row) (string, error) {
	return func(r row) (string, error) {
		tab := parseTableau(r.get("tableau"))
		err := m.gate(&tab, parseGate(r.get("gate")))
		return tableauText(tab), err
	}
}

// TestGatesAgree also runs the single wrappers (ApplyH and the like) against ApplyGate of the pure package.
func TestGatesAgree(t *testing.T) {
	all := func(row) bool { return true }
	agree(t, "gates.tsv", "o", all, gateRow(pure), gateRow(viaC))
	agree(t, "gates.tsv", "o", all, gateRow(pure), func(r row) (string, error) {
		tab, g := parseTableau(r.get("tableau")), parseGate(r.get("gate"))
		err := g.Check(tab.N())
		if err == nil && g.Kind < pauli.GateCX {
			err = viaC.single[g.Kind](&tab, g.A)
		} else if err == nil {
			err = viaC.double[g.Kind-pauli.GateCX](&tab, g.A, g.B)
		}
		return tableauText(tab), err
	})
	agree(t, "gates.tsv", "o", all, gateRow(pure), func(r row) (string, error) {
		tab := parseTableau(r.get("tableau"))
		err := viaC.circuit(&tab, []pauli.Gate{parseGate(r.get("gate"))})
		return tableauText(tab), err
	})
}

func opsRow(m impl, name string) func(row) (string, error) {
	return func(r row) (string, error) {
		a := parseTableau(r.get("a"))
		out := identity(a.N())
		switch name {
		case "conjugate":
			p, res := parsePauli(r.get("b")), emptyPauli(a.N())
			err := m.conjugate(&a, &p, &res)
			return pauliText(res), err
		case "inverse":
			err := m.inverse(&a, &out)
			return tableauText(out), err
		}
		b := parseTableau(r.get("b"))
		err := m.compose(&a, &b, &out)
		return tableauText(out), err
	}
}

func TestOpsAgree(t *testing.T) {
	for _, name := range []string{"conjugate", "compose", "inverse"} {
		agree(t, "ops.tsv", "o", named(name), opsRow(pure, name), opsRow(viaC, name))
	}
}

func paulisRow(m impl, name string) func(row) (string, error) {
	return func(r row) (string, error) {
		a, b := parsePauli(r.get("a")), pstring{}
		if r.get("b") != "-" {
			b = parsePauli(r.get("b"))
		}
		switch name {
		case "product":
			out := emptyPauli(a.N())
			err := m.product(&a, &b, &out)
			return pauliText(out), err
		case "commutes":
			v, err := m.commutes(&a, &b)
			return fmt.Sprint(v), err
		case "weight":
			return strconv.Itoa(m.weight(&a)), nil
		}
		v, err := m.inner(&a, &b)
		return strconv.Itoa(int(v)), err
	}
}

func TestPaulisAgree(t *testing.T) {
	for _, name := range []string{"product", "commutes", "symplectic_inner_product", "weight"} {
		keep := func(r row) bool { return r.get("function") == name && (name == "weight" || r.get("b") != "-") }
		agree(t, "paulis.tsv", "o", keep, paulisRow(pure, name), paulisRow(viaC, name))
	}
}

func TestIsSymplecticAgrees(t *testing.T) {
	run := func(m impl) func(row) (string, error) {
		return func(r row) (string, error) {
			n, bits, _ := rawTableau(r.get("tableau"))
			v, err := m.isSymplectic(n, bits)
			return fmt.Sprint(v), err
		}
	}
	agree(t, "tableaux.tsv", "symplectic", func(row) bool { return true }, run(pure), run(viaC))
}

// Given 8 goroutines with different valid and invalid inputs, when they call at once, then each gets
// the value or the error of its own call.
func TestConcurrentCalls(t *testing.T) {
	var wg sync.WaitGroup
	for g := 0; g < 8; g++ {
		wg.Add(1)
		go func() {
			defer wg.Done()
			n := g + 2
			c, p := identity(n), identity(n)
			for i := 0; i < 200; i++ {
				if err := ApplyH(&c, i%n); err != nil || pauli.ApplyH(&p, i%n) != nil || !slices.Equal(c.Bits(), p.Bits()) || !slices.Equal(c.Signs(), p.Signs()) {
					t.Errorf("goroutine %d step %d: valid call %v", g, i, err)
					return
				}
				var bad *pauli.InvalidInputError
				if err := ApplyS(&c, n+g); !errors.As(err, &bad) || bad.Name != "q" {
					t.Errorf("goroutine %d: invalid qubit gave %v", g, err)
				}
				q, out := emptyPauli(n+1), emptyPauli(n)
				var size *pauli.SizeMismatchError
				if err := Conjugate(&c, &q, &out); !errors.As(err, &size) || size.Name != "p" || size.Expected != n || size.Found != n+1 {
					t.Errorf("goroutine %d: size mismatch gave %v", g, err)
				}
			}
		}()
	}
	wg.Wait()
}

func benchGate(b *testing.B, f func(*tableau, pauli.Gate) error) {
	r := fixtureRows(b, "gates.tsv", func(r row) bool { return r.get("o") != "ERROR" })[0]
	tab, g := parseTableau(r.get("tableau")), parseGate(r.get("gate"))
	b.ResetTimer()
	for b.Loop() {
		if err := f(&tab, g); err != nil {
			b.Fatal(err)
		}
	}
}

func benchWords(b *testing.B, f func(int) int) {
	n := must(strconv.Atoi(fixtureRows(b, "sizes.tsv", func(r row) bool { return r.get("function") == "words" && r.get("o") != "ERROR" })[0].get("n")))
	b.ResetTimer()
	for b.Loop() {
		if f(n) < 0 {
			b.Fatal("negative")
		}
	}
}

func BenchmarkApplyGateGo(b *testing.B)   { benchGate(b, pure.gate) }
func BenchmarkApplyGateCgo(b *testing.B)  { benchGate(b, viaC.gate) }
func BenchmarkWordsGo(b *testing.B)       { benchWords(b, pure.words) }
func BenchmarkWordsCgo(b *testing.B)      { benchWords(b, viaC.words) }
