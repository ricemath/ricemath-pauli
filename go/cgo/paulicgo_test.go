//go:build cgo && ricemath_capi

package paulicgo

import (
	"errors"
	"fmt"
	"io"
	"slices"
	"strconv"
	"strings"
	"sync"
	"testing"

	pauli "ricemath.com/pauli"
	"ricemath.com/pauli/internal/fixture"
)

type (
	tableau = pauli.Tableau[[]uint64]
	pstring = pauli.Pauli[[]uint64]
)

// impl lists the functions that both packages have, so one table-driven test runs against each.
type impl struct {
	words             func(int) int
	bitsLen, signsLen func(int) (int, error)
	isSymplectic      func(int, []uint64) (bool, error)
	gate              func(*tableau, pauli.Gate) error
	conjugate         func(*tableau, *pstring, *pstring) error
	compose           func(*tableau, *tableau, *tableau) error
	inverse           func(*tableau, *tableau) error
	product           func(*pstring, *pstring, *pstring) error
	commutes          func(*pstring, *pstring) (bool, error)
	inner             func(*pstring, *pstring) (uint8, error)
	weight            func(*pstring) int
	circuit           func(*tableau, []pauli.Gate) error
	single            [6]func(*tableau, int) error
	double            [3]func(*tableau, int, int) error
}

var (
	pure = impl{
		pauli.Words,
		pauli.TableauBitsLen,
		pauli.TableauSignsLen,
		pauli.IsSymplectic,
		pauli.ApplyGate[[]uint64],
		pauli.Conjugate[[]uint64, []uint64, []uint64],
		pauli.Compose[[]uint64, []uint64, []uint64],
		pauli.Inverse[[]uint64, []uint64],
		pauli.Product[[]uint64, []uint64, []uint64],
		pauli.Commutes[[]uint64, []uint64],
		pauli.SymplecticInnerProduct[[]uint64, []uint64],
		pauli.Weight[[]uint64],
		pauli.ApplyCircuit[[]uint64],
		[6]func(*tableau, int) error{
			pauli.ApplyH[[]uint64], pauli.ApplyS[[]uint64], pauli.ApplySDag[[]uint64],
			pauli.ApplyX[[]uint64], pauli.ApplyY[[]uint64], pauli.ApplyZ[[]uint64],
		},
		[3]func(*tableau, int, int) error{pauli.ApplyCx[[]uint64], pauli.ApplyCz[[]uint64], pauli.ApplySwap[[]uint64]},
	}
	viaC = impl{
		Words,
		TableauBitsLen,
		TableauSignsLen,
		IsSymplectic,
		ApplyGate[[]uint64],
		Conjugate[[]uint64, []uint64, []uint64],
		Compose[[]uint64, []uint64, []uint64],
		Inverse[[]uint64, []uint64],
		Product[[]uint64, []uint64, []uint64],
		Commutes[[]uint64, []uint64],
		SymplecticInnerProduct[[]uint64, []uint64],
		Weight[[]uint64],
		ApplyCircuit[[]uint64],
		[6]func(*tableau, int) error{
			ApplyH[[]uint64], ApplyS[[]uint64], ApplySDag[[]uint64],
			ApplyX[[]uint64], ApplyY[[]uint64], ApplyZ[[]uint64],
		},
		[3]func(*tableau, int, int) error{ApplyCx[[]uint64], ApplyCz[[]uint64], ApplySwap[[]uint64]},
	}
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
	var table *fixture.Table
 var err error
 if file == "gates.tsv" || file == "paulis.tsv" {
  table, err = fixture.Read("../testdata/fixtures/" + file)
 } else {
  if !strings.HasPrefix(file, "tests/data/") {
   file = "tests/fixtures/" + file
  }
  table, err = fixture.Parse(repoFile(t, file))
 }
	if err != nil {
		t.Fatal(err)
	}
	var out []row
	for _, c := range table.Rows {
		r := row{table, c}
		if keep(r) {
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
		z[q/64] |= uint64(i&2) >> 1 << (q % 64)
	}
	return must(pauli.NewPauli(len(letters), pauli.PhaseFromExponent(uint32(exp)), x, z))
}

func bit(words []uint64, q int) uint64 {
	shifted := words[q/64] >> (q % 64)
	return shifted & 1
}

func pauliText(p pstring) string {
	out := []byte([]string{"+", "+i", "-", "-i"}[p.Phase().Exponent()])
	for q := 0; q < p.N(); q++ {
		out = append(out, "IXZY"[bit(p.X(), q)+2*bit(p.Z(), q)])
	}
	return string(out)
}

func rawTableau(text string) (n int, bits, signs []uint64) {
	rows := strings.Split(text, ",")
	n = len(rows) / 2
	w := pauli.Words(n)
	bits, signs = make([]uint64, 4*n*w), make([]uint64, pauli.Words(2*n))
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
	kinds := map[string]pauli.GateKind{
		"H": pauli.GateH, "S": pauli.GateS, "SDG": pauli.GateSDag, "X": pauli.GateX, "Y": pauli.GateY,
		"Z": pauli.GateZ, "CX": pauli.GateCX, "CZ": pauli.GateCZ, "SWAP": pauli.GateSwap,
	}
	g := pauli.Gate{Kind: kinds[f[0]]}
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

func sizeRow(m *impl, name string) func(row) (string, error) {
	return func(r row) (string, error) {
		n := must(strconv.Atoi(r.get("n")))
		switch name {
		case "words":
			return strconv.Itoa(m.words(n)), nil
		case "tableau_bits_len":
			v, err := m.bitsLen(n)
			return strconv.Itoa(v), err
		}
		v, err := m.signsLen(n)
		return strconv.Itoa(v), err
	}
}

func TestSizesAgree(t *testing.T) {
	for _, name := range []string{"words", "tableau_bits_len", "tableau_signs_len"} {
		agree(t, "sizes.tsv", "o", named(name), sizeRow(&pure, name), sizeRow(&viaC, name))
	}
}

func gateRow(m *impl) func(row) (string, error) {
	return func(r row) (string, error) {
		tab := parseTableau(r.get("tableau"))
		err := m.gate(&tab, parseGate(r.get("gate")))
		return tableauText(tab), err
	}
}

// TestGatesAgree also runs the single wrappers (ApplyH and the like) against ApplyGate of the pure package.
func TestGatesAgree(t *testing.T) {
	all := func(row) bool { return true }
	agree(t, "gates.tsv", "o", all, gateRow(&pure), gateRow(&viaC))
	agree(t, "gates.tsv", "o", all, gateRow(&pure), func(r row) (string, error) {
		tab, g := parseTableau(r.get("tableau")), parseGate(r.get("gate"))
		var err error
		if g.Kind < pauli.GateCX {
			err = viaC.single[g.Kind](&tab, g.A)
		} else {
			err = viaC.double[g.Kind-pauli.GateCX](&tab, g.A, g.B)
		}
		return tableauText(tab), err
	})
	circuitRow := func(m *impl) func(row) (string, error) {
		return func(r row) (string, error) {
			tab := parseTableau(r.get("tableau"))
			err := m.circuit(&tab, []pauli.Gate{parseGate(r.get("gate"))})
			return tableauText(tab), err
		}
	}
	agree(t, "gates.tsv", "o", all, circuitRow(&pure), circuitRow(&viaC))
}

func opsRow(m *impl, name string) func(row) (string, error) {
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
		agree(t, "ops.tsv", "o", named(name), opsRow(&pure, name), opsRow(&viaC, name))
	}
}

func paulisRow(m *impl, name string) func(row) (string, error) {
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
		agree(t, "paulis.tsv", "o", keep, paulisRow(&pure, name), paulisRow(&viaC, name))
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

func BenchmarkApplyGateGo(b *testing.B) { benchGate(b, pure.gate) }

func BenchmarkApplyGateCgo(b *testing.B) { benchGate(b, viaC.gate) }

func BenchmarkWordsGo(b *testing.B) { benchWords(b, pure.words) }

func BenchmarkWordsCgo(b *testing.B) { benchWords(b, viaC.words) }

// Given generated text and tableau rows, when cgo parses and writes, then text and caller storage agree exactly.
func TestAddedTextAndSynthesis(t *testing.T) {
	for _, r := range fixtureRows(t, "text.tsv", func(r row) bool { return r.get("o") != "ERROR" }) {
		if r.get("function") == "parse_tableau" {
			bits, signs := make([]uint64, 1024), make([]uint64, 64)
			v := must(ParseTableau(r.get("input"), bits, signs))
			var b strings.Builder
			err := WriteTableau(&v, &b)
			failIf(t, err != nil || b.String() != r.get("o") || &v.Bits()[0] != &bits[0], err, b.String())
		} else {
			x, z := make([]uint64, 257), make([]uint64, 257)
			v := must(ParsePauli(r.get("input"), x, z))
			var b strings.Builder
			err := WritePauli(&v, &b)
			failIf(t, err != nil || b.String() != r.get("o") || &v.X()[0] != &x[0], err, b.String())
		}
	}
	for _, r := range fixtureRows(t, "tableaux.tsv", func(r row) bool { return r.get("symplectic") == "true" && must(strconv.Atoi(r.get("n"))) <= 3 }) {
		v := parseTableau(r.get("tableau"))
		work := identity(v.N())
		gates := make([]pauli.Gate, must(SynthesisBound(v.N())))
		count := must(Synthesize(&v, &work, gates))
		rebuilt := identity(v.N())
		err := ApplyCircuit(&rebuilt, gates[:count])
		failIf(t, err != nil || tableauText(rebuilt) != tableauText(v), err, r.c)
	}
}

// Given short outputs or bad text, when added cgo calls fail, then typed errors preserve every caller buffer.
func TestAddedErrorsPreserveStorage(t *testing.T) {
	x, z := []uint64{7}, []uint64{9}
	for _, parse := range []func(string, []uint64, []uint64) (pstring, error){ParsePauli, ParsePauliReversed, func(s string, x, z []uint64) (pstring, error) { return ParsePauliSparse(s, 3, x, z) }} {
		_, err := parse("?", x, z)
		var bad *pauli.ParseError
		failIf(t, !errors.As(err, &bad) || x[0] != 7 || z[0] != 9, err, x, z)
	}
	v, work := identity(2), identity(2)
	failIf(t, ApplyH(&work, 0) != nil, "ApplyH")
	before := tableauText(work)
	gates := []pauli.Gate{pauli.NewZ(1)}
	_, err := Synthesize(&v, &work, gates)
	var small *pauli.BufferTooSmallError
	failIf(t, !errors.As(err, &small) || small.Needed != must(SynthesisBound(2)) || tableauText(work) != before || gates[0] != pauli.NewZ(1), err, work, gates)
	_, err = SynthesisBound(0)
	var invalid *pauli.InvalidInputError
	failIf(t, !errors.As(err, &invalid) || invalid.Name != "n", err)
	p := parsePauli("-XYZ")
	out := []int{99}
	_, err = Support(&p, out)
	failIf(t, !errors.As(err, &small) || out[0] != 99, err, out)
}

// Given extension fixtures, when each gate wrapper runs, then exact tableau text and invalid-input errors agree.
func TestAddedGateFixtures(t *testing.T) {
	single := map[string]func(*tableau, int) error{"apply_sqrt_x": ApplySqrtX[[]uint64], "apply_sqrt_x_dag": ApplySqrtXDag[[]uint64], "apply_sqrt_y": ApplySqrtY[[]uint64], "apply_sqrt_y_dag": ApplySqrtYDag[[]uint64]}
	pair := map[string]func(*tableau, int, int) error{"apply_cy": ApplyCy[[]uint64], "apply_iswap": ApplyIswap[[]uint64], "apply_iswap_dag": ApplyIswapDag[[]uint64], "apply_sqrt_xx": ApplySqrtXx[[]uint64], "apply_sqrt_xx_dag": ApplySqrtXxDag[[]uint64], "apply_sqrt_yy": ApplySqrtYy[[]uint64], "apply_sqrt_yy_dag": ApplySqrtYyDag[[]uint64], "apply_sqrt_zz": ApplySqrtZz[[]uint64], "apply_sqrt_zz_dag": ApplySqrtZzDag[[]uint64]}
	for _, file := range []string{"sqrt_gates", "sqrt_pp", "two_more"} {
		for _, r := range fixtureRows(t, "tests/data/"+file+".tsv", func(row) bool { return true }) {
			v := parseTableau(r.get("tableau"))
			before := tableauText(v)
			var err error
			if f, ok := single[r.get("function")]; ok {
				err = f(&v, must(strconv.Atoi(r.get("q"))))
			} else {
				err = pair[r.get("function")](&v, must(strconv.Atoi(r.get("a"))), must(strconv.Atoi(r.get("b"))))
			}
			if r.get("o") == "ERROR" {
				var bad *pauli.InvalidInputError
				failIf(t, !errors.As(err, &bad) || tableauText(v) != before, file, err)
			} else if err != nil || tableauText(v) != r.get("o") {
				t.Fatal(file, err, r.c)
			}
		}
	}
}

func circuit(s string) []pauli.Gate {
	if s == "-" {
		return nil
	}
	out := []pauli.Gate{}
	for _, g := range strings.Split(s, ";") {
		out = append(out, parseGate(g))
	}
	return out
}

// Given circuit and conjugation fixtures, when cgo transforms them, then gates, phases and errors match exactly.
func TestAddedCircuitFixtures(t *testing.T) {
	for _, file := range []string{"circuit_ops", "propagate", "pauli_to_z", "conjugate_inverse"} {
		for _, r := range fixtureRows(t, "tests/data/"+file+".tsv", func(row) bool { return true }) {
			n := must(strconv.Atoi(r.get("n")))
			var err error
			expected := r.get("function")
			switch file {
			case "circuit_ops":
				gates := circuit(r.get("circuit"))
				out := make([]pauli.Gate, len(gates))
				if expected == "invert_circuit" {
					err = InvertCircuit(n, gates, out)
				} else {
					out = slices.Clone(gates)
					var count int
					count, err = CancelInversePairs(n, out)
					out = out[:count]
				}
				failIf(t, err == nil && !slices.Equal(out, circuit(r.get("o"))), file, r.c, out)
			case "propagate":
				err = checkPropagation(t, r)
			case "pauli_to_z":
				err = checkToZ(t, r, n)
			case "conjugate_inverse":
				tab := parseTableau(r.get("tableau"))
				p := parsePauli(r.get("pauli"))
				out := emptyPauli(n)
				err = ConjugateInverse(&tab, &p, &out, make([]uint64, must(TableauBitsLen(n))+must(TableauSignsLen(n))))
				failIf(t, err == nil && pauliText(out) != r.get("out"), r.c, pauliText(out))
			}
			col := "o"
			if file == "conjugate_inverse" {
				col = "out"
			}
			if r.get(col) == "ERROR" {
				var bad *pauli.InvalidInputError
				var size *pauli.SizeMismatchError
				failIf(t, !errors.As(err, &bad) && !errors.As(err, &size), file, err)
			} else if err != nil {
				t.Fatal(file, err)
			}
		}
	}
}

// Given sparse/reversed fixtures, when both parser and writer wrappers run, then their canonical text is exact.
func TestAddedTextVariants(t *testing.T) {
	for _, file := range []string{"sparse_text", "reversed_text"} {
		for _, r := range fixtureRows(t, "tests/data/"+file+".tsv", func(row) bool { return true }) {
			x, z := make([]uint64, 257), make([]uint64, 257)
			n := must(strconv.Atoi(r.get("n")))
			var p pstring
			var err error
			var b strings.Builder
			switch r.get("function") {
			case "parse_pauli_sparse":
				p, err = ParsePauliSparse(r.get("input"), n, x, z)
				if err == nil {
					err = WritePauli(&p, &b)
				}
			case "parse_pauli_reversed":
				p, err = ParsePauliReversed(r.get("input"), x, z)
				if err == nil {
					err = WritePauliReversed(&p, &b)
				}
			case "write_pauli_sparse":
				p = parsePauli(r.get("input"))
				err = WritePauliSparse(&p, &b)
			case "write_pauli_reversed":
				p = parsePauli(r.get("input"))
				err = WritePauliReversed(&p, &b)
			default:
				t.Fatal(r.c)
			}
			if r.get("o") == "ERROR" {
				var bad *pauli.ParseError
				var invalid *pauli.InvalidInputError
				failIf(t, !errors.As(err, &bad) && !errors.As(err, &invalid), r.c, err)
			} else if err != nil || strings.TrimPrefix(b.String(), "+") != strings.TrimPrefix(r.get("o"), "+") {
				t.Fatal(r.c, err, b.String())
			}
		}
	}
}

// Given recorded random words, when C requests them through cgo, then draw order and exact output agree.
func TestAddedRandom(t *testing.T) {
	for _, r := range fixtureRows(t, "tests/data/random_pauli.tsv", func(row) bool { return true }) {
		p := emptyPauli(must(strconv.Atoi(r.get("n"))))
		before := pauliText(p)
		fields := strings.Split(r.get("words_hex"), ",")
		at := 0
		rng := func() uint64 { v := must(strconv.ParseUint(fields[at], 16, 64)); at++; return v }
		f := RandomPauli[[]uint64]
		if r.get("function") == "random_pauli_nonidentity" {
			f = RandomPauliNonidentity[[]uint64]
		}
		err := f(&p, rng)
		failIf(t, at != len(fields), "draw order", at, len(fields))
		if strings.HasPrefix(r.get("text"), "ERR|") {
			var bad *pauli.InvalidInputError
			failIf(t, !errors.As(err, &bad) || pauliText(p) != before, err, p)
		} else if err != nil || pauliText(p) != r.get("text") {
			t.Fatal(r.c, err, p)
		}
	}
	for _, n := range []int{1, 3} {
		v, w := identity(n), identity(n)
		stream := func() func() uint64 {
			var s uint64 = 12
			return func() uint64 { s ^= s << 13; s ^= s >> 7; s ^= s << 17; return s }
		}
		err := RandomClifford(&v, stream())
		failIf(t, err != nil, err)
		err = pauli.RandomClifford(&w, stream())
		failIf(t, err != nil || tableauText(v) != tableauText(w), err)
		before := tableauText(v)
		var bad *pauli.InvalidInputError
		if err := RandomClifford(&v, func() uint64 { return 0 }); !errors.As(err, &bad) || tableauText(v) != before {
			t.Fatal(err)
		}
	}
}

// Given caller buffers, when constructors, support and row operations run, then storage stays shared and failures are typed.
func TestAddedStorageOperations(t *testing.T) {
	x, z := []uint64{9}, []uint64{9}
	p := must(PauliIdentity(3, x, z))
	failIf(t, x[0] != 0 || z[0] != 0 || &p.X()[0] != &x[0], p)
	err := SetLetter(&p, 1, pauli.LetterY)
	failIf(t, err != nil || must(Letter(&p, 1)) != pauli.LetterY, err)
	support := []int{99, 98}
	count, err := Support(&p, support)
	failIf(t, err != nil || count != 1 || support[0] != 1 || support[1] != 98, err, support)
	var bad *pauli.InvalidInputError
	err = SetLetter(&p, 3, pauli.LetterX)
	failIf(t, !errors.As(err, &bad) || must(Letter(&p, 1)) != pauli.LetterY, err)
}

// Given tableau caller storage, when identity and row wrappers run, then storage and error behavior agree.
func TestAddedTableauStorage(t *testing.T) {
	p := emptyPauli(3)
	var bad *pauli.InvalidInputError

	bits, signs := make([]uint64, 12), []uint64{99}
	v := must(TableauIdentity(3, bits, signs))
	failIf(t, &v.Bits()[0] != &bits[0] || tableauText(v) != tableauText(identity(3)), v)
	err := TableauRow(&v, 0, &p)
	failIf(t, err != nil || pauliText(p) != pauliText(must(v.Row(0))), err)
	before := pauliText(p)
	err = TableauRow(&v, 6, &p)
	failIf(t, !errors.As(err, &bad) || pauliText(p) != before, err)
	var size *pauli.SizeMismatchError
	_, err = PauliIdentity(65, p.X(), p.Z())
	failIf(t, !errors.As(err, &size) || pauliText(p) != before, err)
	_, err = TableauIdentity(2, bits, signs)
	failIf(t, !errors.As(err, &size), err)
}

func checkPropagation(t *testing.T, r row) error {
	t.Helper()
	p := parsePauli(r.get("pauli"))
	before := pauliText(p)
	f := PropagatePauli[[]uint64]
	if r.get("function") == "propagate_pauli_back" {
		f = PropagatePauliBack[[]uint64]
	}
	err := f(circuit(r.get("circuit")), &p)
	failIf(t, err == nil && pauliText(p) != r.get("o") || err != nil && pauliText(p) != before, r.c, err)
	return err
}

func checkToZ(t *testing.T, r row, n int) error {
	t.Helper()
	if r.get("function") == "pauli_to_z_bound" {
		bound, err := ToZBound(n)
		failIf(t, err == nil && strconv.Itoa(bound) != r.get("o"), r.c, bound)
		return err
	}
	p := parsePauli(r.get("pauli"))
	gates := make([]pauli.Gate, must(ToZBound(n)))
	count, target, err := ToZCircuit(&p, gates)
	if err == nil {
		want := strings.Split(r.get("o"), "|")
		failIf(t, target != must(strconv.Atoi(want[1])) || !slices.Equal(gates[:count], circuit(want[0])), r.c)
	}
	return err
}

// Given invalid text and failing writers, when C-backed text calls fail, then errors and caller buffers are retained.
func TestAddedTextFailureEdges(t *testing.T) {
	bits, signs := []uint64{7, 8, 9, 10}, []uint64{11}
	_, err := ParseTableau("+X,?Z", bits, signs)
	var parse *pauli.ParseError
	if !errors.As(err, &parse) || !slices.Equal(bits, []uint64{7, 8, 9, 10}) || signs[0] != 11 {
		t.Fatal(err, bits, signs)
	}
	p := parsePauli("-XYZ")
	before := pauliText(p)
	var invalid *pauli.InvalidInputError
	for _, letter := range []pauli.Letter{-1, 4, pauli.Letter(uint64(1) << 32)} {
		letterErr := SetLetter(&p, 0, letter)
		failIf(t, !errors.As(letterErr, &invalid) || pauliText(p) != before, letterErr)
	}
	for _, f := range []func(*pstring, io.Writer) error{WritePauli[[]uint64], WritePauliSparse[[]uint64], WritePauliReversed[[]uint64]} {
		if werr := f(&p, shortWriter{}); !errors.Is(werr, io.ErrShortWrite) {
			t.Fatal(werr)
		}
	}
	err = RandomPauli(&p, nil)
	failIf(t, !errors.As(err, &invalid) || pauliText(p) != before, err)
}

type shortWriter struct{}

func (shortWriter) Write([]byte) (int, error) { return 0, nil }

func failIf(t testing.TB, bad bool, args ...any) {
	t.Helper()
	if bad {
		t.Fatal(args...)
	}
}
