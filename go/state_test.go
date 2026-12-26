package pauli

import (
	"errors"
	"strings"
	"testing"
)

type stateStore struct {
	n                 int
	bits, signs, work []uint64
}

func newStateStore(t *testing.T, n int, gates []Gate) (*stateStore, State[[]uint64]) {
	t.Helper()
	nb, err := TableauBitsLen(n)
	if err != nil {
		t.Fatal(err)
	}
	ns, err := TableauSignsLen(n)
	if err != nil {
		t.Fatal(err)
	}
	nw, err := StateWorkLen(n)
	if err != nil {
		t.Fatal(err)
	}
	o := &stateStore{n, make([]uint64, nb), make([]uint64, ns), make([]uint64, nw)}
	s, err := ZeroState(n, o.bits, o.signs)
	if err != nil {
		t.Fatal(err)
	}
	if err := ApplyStateCircuit(&s, gates); err != nil {
		t.Fatal(err)
	}
	return o, s
}

func stabText(_ State[[]uint64], n, i int, rows, signs []uint64) string {
	w := Words(n)
	out := []byte("+")
	if signs[i/64]>>uint(i%64)&1 == 1 {
		out[0] = '-'
	}
	for q := 0; q < n; q++ {
		x, z := rows[2*w*i+q/64]>>uint(q%64)&1, rows[2*w*i+w+q/64]>>uint(q%64)&1
		out = append(out, "IXZY"[x+2*z])
	}
	return string(out)
}

func checkGroup(t *testing.T, s State[[]uint64], n int, group []string, line string) {
	t.Helper()
	ok, err := IsSymplectic(n, s.Tableau().Bits())
	if err != nil || !ok {
		t.Fatalf("%s: not symplectic", line)
	}
	for i := 0; i < n; i++ {
		row := must(s.Tableau().Row(n + i))
		if txt := pauliText(row); !strings.Contains(","+strings.Join(group, ",")+",", ","+strings.Replace(txt, "+i", "?", 1)+",") {
			t.Fatalf("%s: stabilizer %s", line, txt)
		}
	}
	rl, err := CanonicalRowsLen(n)
	if err != nil {
		t.Fatal(err)
	}
	rows, signs := make([]uint64, rl), make([]uint64, Words(n))
	if err := StabilizerCanonicalForm(&s, rows, signs); err != nil {
		t.Fatal(err)
	}
	for i := 0; i < n; i++ {
		if txt := stabText(s, n, i, rows, signs); !strings.Contains(","+strings.Join(group, ",")+",", ","+txt+",") {
			t.Fatalf("%s: canonical %s", line, txt)
		}
	}
}

func TestStateReplayDenseVectors(t *testing.T) {
	count := 0
	for _, line := range strings.Split(string(repoFile(t, "tests/data/state_measure.tsv")), "\n") {
		if line == "" || strings.HasPrefix(line, "#") {
			continue
		}
		f := strings.Split(line, "\t")
		n := must(atoi(f[1]))
		var gates []Gate
		if f[2] != "-" {
			gates = parseCircuit(t, f[2])
		}
		o, s := newStateStore(t, n, gates)
		group := strings.Split(f[8], ",")
		want := Measurement{f[5] == "1", f[6] == "1"}
		bit := f[4] == "1"
		switch f[0] {
		case "z", "reset":
			var m Measurement
			var err error
			q := strings.Index(f[3][1:], "Z")
			if f[0] == "reset" {
				q = must(atoi(f[3]))
				m, err = ResetZ(&s, q, bit, o.work)
			} else {
				m, err = MeasureZ(&s, q, bit, o.work)
			}
			if err != nil || m != want {
				t.Fatalf("%v: got %v %v", f, m, err)
			}
		case "pauli":
			p := parsePauli(f[3])
			before, err := Expectation(&s, &p, o.work)
			m, err2 := MeasurePauli(&s, &p, bit, o.work)
			if err != nil || err2 != nil || m != want || (before == 0) != m.Random {
				t.Fatalf("%v: got %v %v %v", f, m, err, err2)
			}
		case "expect":
			p := parsePauli(f[3])
			e, err := Expectation(&s, &p, o.work)
			if err != nil || int(e) != must(atoi(f[5])) {
				t.Fatalf("%v: got %v %v", f, e, err)
			}
			continue
		}
		checkGroup(t, s, n, group, strings.Join(f, " "))
		count++
	}
	if count != 1281 {
		t.Fatalf("rows %d", count)
	}
}

func atoi(s string) (int, error) {
	v := 0
	neg := strings.HasPrefix(s, "-")
	for _, c := range strings.TrimPrefix(s, "-") {
		if c < '0' || c > '9' {
			return 0, errors.New("not a number")
		}
		v = v*10 + int(c-'0')
	}
	if neg {
		v = -v
	}
	return v, nil
}

func TestStateBellEqualAndErrors(t *testing.T) {
	bellGates := []Gate{NewH(0), NewCX(0, 1)}
	oa, a := newStateStore(t, 2, bellGates)
	_, b := newStateStore(t, 2, bellGates)
	_, z := newStateStore(t, 2, nil)
	if eq, err := StatesEqual(&a, &b, oa.work); err != nil || !eq {
		t.Fatal("bell states differ", err)
	}
	if eq, err := StatesEqual(&a, &z, oa.work); err != nil || eq {
		t.Fatal("bell equals zero", err)
	}
	rows, signs := make([]uint64, must(CanonicalRowsLen(2))), make([]uint64, 1)
	if err := StabilizerCanonicalForm(&a, rows, signs); err != nil || stabText(a, 2, 0, rows, signs) != "+XX" || stabText(a, 2, 1, rows, signs) != "+ZZ" {
		t.Fatal("bell canonical form", err)
	}
	// Invalid input: qubit out of range, short work, wrong Pauli size; nothing changes.
	before := append([]uint64(nil), oa.bits...)
	if _, err := MeasureZ(&a, 2, false, oa.work); !errors.Is(err, ErrInvalidInput) {
		t.Fatalf("qubit: %v", err)
	}
	if _, err := MeasureZ(&a, 0, false, oa.work[:1]); !errors.Is(err, ErrBufferTooSmall) {
		t.Fatalf("work: %v", err)
	}
	p := parsePauli("+XXX")
	if _, err := Expectation(&a, &p, oa.work); !errors.Is(err, ErrSizeMismatch) {
		t.Fatalf("pauli: %v", err)
	}
	im := parsePauli("+iXX")
	if _, err := MeasurePauli(&a, &im, false, oa.work); !errors.Is(err, ErrInvalidInput) {
		t.Fatalf("phase: %v", err)
	}
	if _, err := StateWorkLen(0); !errors.Is(err, ErrInvalidInput) {
		t.Fatal("n=0")
	}
	for i := range before {
		if before[i] != oa.bits[i] {
			t.Fatal("state changed after an error")
		}
	}
}
