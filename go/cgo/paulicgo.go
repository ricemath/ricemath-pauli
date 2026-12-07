//go:build cgo

package paulicgo

/*
#cgo CFLAGS: -I${SRCDIR}/../../capi/include
#cgo LDFLAGS: ${SRCDIR}/../../target/release/libricemath_pauli_capi.a -ldl -lpthread -lm
#include <stdlib.h>
#include "ricemath_pauli.h"
extern uint64_t goPauliRandom(uintptr_t handle);
static uint64_t random_word(void *ctx) { return goPauliRandom(*(uintptr_t *)ctx); }
static int32_t random_tableau(rm_pauli_tableau *out, uintptr_t h, rm_pauli_error_detail *d) {
    return rm_pauli_random_clifford(out, random_word, &h, d);
}
static int32_t random_string(rm_pauli_string *out, uintptr_t h, int nonidentity, rm_pauli_error_detail *d) {
    if (nonidentity) return rm_pauli_random_pauli_nonidentity(out, random_word, &h, d);
    return rm_pauli_random_pauli(out, random_word, &h, d);
}
*/
import "C"

import (
	"errors"
	"fmt"
	"io"
	"runtime/cgo"
	"unsafe"

	pauli "github.com/ricemath/ricemath-pauli-rust/go"
)

type (
	detail = C.rm_pauli_error_detail
	tab    = C.rm_pauli_tableau
	str    = C.rm_pauli_string
	status = C.int32_t
)

// arena owns the C memory of one call. Go slices are copied in, because C must not hold Go pointers.
type arena []unsafe.Pointer

func (a *arena) alloc(size int) unsafe.Pointer {
	p := C.malloc(C.size_t(max(size, 1)))
	*a = append(*a, p)
	return p
}

func (a *arena) free() {
	for _, p := range *a {
		C.free(p)
	}
}

func (a *arena) words(src []uint64) *C.uint64_t {
	p := a.alloc(8 * len(src))
	copy(unsafe.Slice((*uint64)(p), len(src)), src)
	return (*C.uint64_t)(p)
}

func goWords(p *C.uint64_t, dst []uint64) {
	copy(dst, unsafe.Slice((*uint64)(unsafe.Pointer(p)), len(dst)))
}

func loadPauli[T ~[]uint64](a *arena, p *pauli.Pauli[T]) *str {
	s := (*str)(a.alloc(int(unsafe.Sizeof(str{}))))
	*s = str{n: C.size_t(p.N()), x: a.words(p.X()), z: a.words(p.Z()), phase: C.uint32_t(p.Phase().Exponent())}
	return s
}

func storePauli[T ~[]uint64](s *str, out *pauli.Pauli[T]) {
	goWords(s.x, out.X())
	goWords(s.z, out.Z())
	out.SetPhase(pauli.PhaseFromExponent(uint32(s.phase)))
}

func loadTableau[T ~[]uint64](a *arena, t *pauli.Tableau[T]) *tab {
	c := (*tab)(a.alloc(int(unsafe.Sizeof(tab{}))))
	*c = tab{n: C.size_t(t.N()), bits: a.words(t.Bits()), signs: a.words(t.Signs())}
	return c
}

func storeTableau[T ~[]uint64](c *tab, t *pauli.Tableau[T]) {
	goWords(c.bits, t.Bits())
	goWords(c.signs, t.Signs())
}

// convert maps a status and its detail record to the error types of package pauli.
func convert(code status, d *detail) error {
	field, reason := C.GoString(&d.field[0]), C.GoString(&d.reason[0])
	switch C.rm_pauli_error_kind(code) {
	case C.RM_PAULI_INVALID_INPUT:
		return &pauli.InvalidInputError{Name: field, Reason: reason}
	case C.RM_PAULI_SIZE_MISMATCH:
		return &pauli.SizeMismatchError{Name: field, Expected: int(d.expected), Found: int(d.found)}
	case C.RM_PAULI_NOT_SYMPLECTIC:
		return &pauli.NotSymplecticError{}
	case C.RM_PAULI_PARSE:
		return &pauli.ParseError{Position: int(d.index), Reason: reason}
	case C.RM_PAULI_BUFFER_TOO_SMALL:
		return &pauli.BufferTooSmallError{Needed: int(d.expected), Found: int(d.found)}
	}
	return fmt.Errorf("pauli cgo: %s (code %d): %s", C.GoString(C.rm_pauli_error_kind_name(code)), int(code), reason)
}

// call runs f with a fresh arena and detail record; store runs only on success.
func call(f func(a *arena, d *detail) (status, func())) error {
	var a arena
	defer a.free()
	var d detail
	code, store := f(&a, &d)
	if code != 0 {
		return convert(code, &d)
	}
	if store != nil {
		store()
	}
	return nil
}

// scalar runs a C function with one scalar output of type V.
func scalar[V any](f func(out *V, d *detail) status) (V, error) {
	var out V
	var d detail
	if code := f(&out, &d); code != 0 {
		var zero V
		return zero, convert(code, &d)
	}
	return out, nil
}

func sized(n int, f func(C.size_t, *C.size_t, *detail) status) (int, error) {
	v, err := scalar(func(out *C.size_t, d *detail) status { return f(C.size_t(n), out, d) })
	return int(v), err
}

// Words is pauli.Words from the Rust library; it returns 0 if the library reports an error.
func Words(n int) int {
	v, _ := sized(n, func(n C.size_t, o *C.size_t, d *detail) status { return C.rm_pauli_words(n, o, d) })
	return v
}

// TableauBitsLen is pauli.TableauBitsLen from the Rust library.
func TableauBitsLen(n int) (int, error) {
	return sized(n, func(n C.size_t, o *C.size_t, d *detail) status { return C.rm_pauli_tableau_bits_len(n, o, d) })
}

// TableauSignsLen is pauli.TableauSignsLen from the Rust library.
func TableauSignsLen(n int) (int, error) {
	return sized(n, func(n C.size_t, o *C.size_t, d *detail) status { return C.rm_pauli_tableau_signs_len(n, o, d) })
}

// IsSymplectic is pauli.IsSymplectic from the Rust library.
func IsSymplectic(n int, b []uint64) (bool, error) {
	var a arena
	defer a.free()
	v, err := scalar(func(out *C.int32_t, d *detail) status {
		return C.rm_pauli_is_symplectic(C.size_t(n), a.words(b), C.size_t(len(b)), out, d)
	})
	return v != 0, err
}

func onTableau[T ~[]uint64](t *pauli.Tableau[T], f func(*tab, *detail) status) error {
	return call(func(a *arena, d *detail) (status, func()) {
		c := loadTableau(a, t)
		return f(c, d), func() { storeTableau(c, t) }
	})
}

func onQubit[T ~[]uint64](t *pauli.Tableau[T], q int, f func(*tab, C.size_t, *detail) status) error {
	return onTableau(t, func(c *tab, d *detail) status { return f(c, C.size_t(q), d) })
}

func onPair[T ~[]uint64](t *pauli.Tableau[T], a, b int, f func(*tab, C.size_t, C.size_t, *detail) status) error {
	return onTableau(t, func(c *tab, d *detail) status { return f(c, C.size_t(a), C.size_t(b), d) })
}

// ApplyH is pauli.ApplyH from the Rust library.
func ApplyH[T ~[]uint64](t *pauli.Tableau[T], q int) error {
	return onQubit(t, q, func(c *tab, q C.size_t, d *detail) status { return C.rm_pauli_apply_h(c, q, d) })
}

// ApplyS is pauli.ApplyS from the Rust library.
func ApplyS[T ~[]uint64](t *pauli.Tableau[T], q int) error {
	return onQubit(t, q, func(c *tab, q C.size_t, d *detail) status { return C.rm_pauli_apply_s(c, q, d) })
}

// ApplySDag is pauli.ApplySDag from the Rust library.
func ApplySDag[T ~[]uint64](t *pauli.Tableau[T], q int) error {
	return onQubit(t, q, func(c *tab, q C.size_t, d *detail) status { return C.rm_pauli_apply_s_dag(c, q, d) })
}

// ApplyX is pauli.ApplyX from the Rust library.
func ApplyX[T ~[]uint64](t *pauli.Tableau[T], q int) error {
	return onQubit(t, q, func(c *tab, q C.size_t, d *detail) status { return C.rm_pauli_apply_x(c, q, d) })
}

// ApplyY is pauli.ApplyY from the Rust library.
func ApplyY[T ~[]uint64](t *pauli.Tableau[T], q int) error {
	return onQubit(t, q, func(c *tab, q C.size_t, d *detail) status { return C.rm_pauli_apply_y(c, q, d) })
}

// ApplyZ is pauli.ApplyZ from the Rust library.
func ApplyZ[T ~[]uint64](t *pauli.Tableau[T], q int) error {
	return onQubit(t, q, func(c *tab, q C.size_t, d *detail) status { return C.rm_pauli_apply_z(c, q, d) })
}

// ApplyCx is pauli.ApplyCx from the Rust library.
func ApplyCx[T ~[]uint64](t *pauli.Tableau[T], control, target int) error {
	return onPair(t, control, target, func(c *tab, a, b C.size_t, d *detail) status { return C.rm_pauli_apply_cx(c, a, b, d) })
}

// ApplyCz is pauli.ApplyCz from the Rust library.
func ApplyCz[T ~[]uint64](t *pauli.Tableau[T], a, b int) error {
	return onPair(t, a, b, func(c *tab, a, b C.size_t, d *detail) status { return C.rm_pauli_apply_cz(c, a, b, d) })
}

// ApplySwap is pauli.ApplySwap from the Rust library.
func ApplySwap[T ~[]uint64](t *pauli.Tableau[T], a, b int) error {
	return onPair(t, a, b, func(c *tab, a, b C.size_t, d *detail) status { return C.rm_pauli_apply_swap(c, a, b, d) })
}

func cGate(g pauli.Gate) C.rm_pauli_gate {
	return C.rm_pauli_gate{kind: C.int32_t(g.Kind), a: C.size_t(g.A), b: C.size_t(g.B)}
}

// ApplyGate is pauli.ApplyGate from the Rust library.
func ApplyGate[T ~[]uint64](t *pauli.Tableau[T], gate pauli.Gate) error {
	g := cGate(gate)
	err := onTableau(t, func(c *tab, d *detail) status { return C.rm_pauli_apply_gate(c, &g, d) })
	// The C library names the input gate; package pauli names q for a single-qubit gate.
	var bad *pauli.InvalidInputError
	if errors.As(err, &bad) && gate.Kind < pauli.GateCX && bad.Name == "gate" {
		bad.Name = "q"
	}
	return err
}

// ApplyCircuit is pauli.ApplyCircuit from the Rust library.
func ApplyCircuit[T ~[]uint64](t *pauli.Tableau[T], gates []pauli.Gate) error {
	list := make([]C.rm_pauli_gate, len(gates)+1) // One spare entry keeps the pointer valid for an empty circuit.
	for i, g := range gates {
		list[i] = cGate(g)
	}
	return onTableau(t, func(c *tab, d *detail) status {
		return C.rm_pauli_apply_circuit(c, &list[0], C.size_t(len(gates)), d)
	})
}

// Conjugate is pauli.Conjugate from the Rust library.
func Conjugate[A, B, S ~[]uint64](t *pauli.Tableau[A], p *pauli.Pauli[B], out *pauli.Pauli[S]) error {
	return call(func(a *arena, d *detail) (status, func()) {
		ct, cp, co := loadTableau(a, t), loadPauli(a, p), loadPauli(a, out)
		return C.rm_pauli_conjugate(ct, cp, co, d), func() { storePauli(co, out) }
	})
}

// Compose is pauli.Compose from the Rust library.
func Compose[A, B, S ~[]uint64](first *pauli.Tableau[A], second *pauli.Tableau[B], out *pauli.Tableau[S]) error {
	return call(func(a *arena, d *detail) (status, func()) {
		c1, c2, co := loadTableau(a, first), loadTableau(a, second), loadTableau(a, out)
		return C.rm_pauli_compose(c1, c2, co, d), func() { storeTableau(co, out) }
	})
}

// Inverse is pauli.Inverse from the Rust library.
func Inverse[A, S ~[]uint64](t *pauli.Tableau[A], out *pauli.Tableau[S]) error {
	return call(func(a *arena, d *detail) (status, func()) {
		ct, co := loadTableau(a, t), loadTableau(a, out)
		return C.rm_pauli_inverse(ct, co, d), func() { storeTableau(co, out) }
	})
}

// Product is pauli.Product from the Rust library.
func Product[A, B, S ~[]uint64](x *pauli.Pauli[A], y *pauli.Pauli[B], out *pauli.Pauli[S]) error {
	return call(func(a *arena, d *detail) (status, func()) {
		cx, cy, co := loadPauli(a, x), loadPauli(a, y), loadPauli(a, out)
		return C.rm_pauli_product(cx, cy, co, d), func() { storePauli(co, out) }
	})
}

func pairScalar[V any, A, B ~[]uint64](x *pauli.Pauli[A], y *pauli.Pauli[B], f func(*str, *str, *V, *detail) status) (V, error) {
	var a arena
	defer a.free()
	cx, cy := loadPauli(&a, x), loadPauli(&a, y)
	return scalar(func(out *V, d *detail) status { return f(cx, cy, out, d) })
}

// Commutes is pauli.Commutes from the Rust library.
func Commutes[A, B ~[]uint64](x *pauli.Pauli[A], y *pauli.Pauli[B]) (bool, error) {
	v, err := pairScalar(x, y, func(a, b *str, o *C.int32_t, d *detail) status { return C.rm_pauli_commutes(a, b, o, d) })
	return v != 0, err
}

// SymplecticInnerProduct is pauli.SymplecticInnerProduct from the Rust library.
func SymplecticInnerProduct[A, B ~[]uint64](x *pauli.Pauli[A], y *pauli.Pauli[B]) (uint8, error) {
	v, err := pairScalar(x, y, func(a, b *str, o *C.uint8_t, d *detail) status {
		return C.rm_pauli_symplectic_inner_product(a, b, o, d)
	})
	return uint8(v), err
}

// Weight is pauli.Weight from the Rust library; it returns 0 if the library reports an error.
func Weight[T ~[]uint64](p *pauli.Pauli[T]) int {
	var a arena
	defer a.free()
	cp := loadPauli(&a, p)
	v, _ := scalar(func(out *C.size_t, d *detail) status { return C.rm_pauli_weight(cp, out, d) })
	return int(v)
}

// SynthesisBound returns the Rust synthesis capacity bound.
func SynthesisBound(n int) (int, error) {
	return sized(n, func(n C.size_t, o *C.size_t, d *detail) status { return C.rm_pauli_synthesis_bound(n, o, d) })
}

// ToZBound returns the Rust Pauli-to-Z capacity bound.
func ToZBound(n int) (int, error) {
	return sized(n, func(n C.size_t, o *C.size_t, d *detail) status { return C.rm_pauli_pauli_to_z_bound(n, o, d) })
}

func loadGates(a *arena, gates []pauli.Gate) *C.rm_pauli_gate {
	p := (*C.rm_pauli_gate)(a.alloc(len(gates) * int(unsafe.Sizeof(C.rm_pauli_gate{}))))
	for i, g := range gates {
		unsafe.Slice(p, len(gates))[i] = cGate(g)
	}
	return p
}

func storeGates(p *C.rm_pauli_gate, gates []pauli.Gate) {
	for i, g := range unsafe.Slice(p, len(gates)) {
		gates[i] = pauli.Gate{Kind: pauli.GateKind(g.kind), A: int(g.a), B: int(g.b)}
	}
}

// Synthesize builds t, writes only the used gates, and leaves identity in work. Errors preserve storage.
func Synthesize[A, S ~[]uint64](t *pauli.Tableau[A], work *pauli.Tableau[S], gates []pauli.Gate) (int, error) {
	var count C.size_t
	err := call(func(a *arena, d *detail) (status, func()) {
		ct, cw, cg := loadTableau(a, t), loadTableau(a, work), loadGates(a, gates)
		return C.rm_pauli_synthesize(ct, cw, cg, C.size_t(len(gates)), &count, d), func() { storeTableau(cw, work); storeGates(cg, gates[:int(count)]) }
	})
	return int(count), err
}

// ToZCircuit writes a circuit reducing p to a signed single Z. Errors preserve gates.
func ToZCircuit[T ~[]uint64](p *pauli.Pauli[T], gates []pauli.Gate) (int, int, error) {
	var count, target C.size_t
	err := call(func(a *arena, d *detail) (status, func()) {
		cp, cg := loadPauli(a, p), loadGates(a, gates)
		return C.rm_pauli_pauli_to_z_circuit(cp, cg, C.size_t(len(gates)), &count, &target, d), func() { storeGates(cg, gates[:int(count)]) }
	})
	return int(count), int(target), err
}

// Support writes ascending supported qubit indices into out. Errors preserve out.
func Support[T ~[]uint64](p *pauli.Pauli[T], out []int) (int, error) {
	var count C.size_t
	err := call(func(a *arena, d *detail) (status, func()) {
		cp := loadPauli(a, p)
		co := (*C.size_t)(a.alloc(len(out) * int(unsafe.Sizeof(C.size_t(0)))))
		return C.rm_pauli_support(cp, co, C.size_t(len(out)), &count, d), func() {
			for i, v := range unsafe.Slice(co, int(count)) {
				out[i] = int(v)
			}
		}
	})
	return int(count), err
}

// Letter reads the letter at q through C.
func Letter[T ~[]uint64](p *pauli.Pauli[T], q int) (pauli.Letter, error) {
	var a arena
	defer a.free()
	cp := loadPauli(&a, p)
	v, err := scalar(func(o *C.int32_t, d *detail) status { return C.rm_pauli_letter(cp, C.size_t(q), o, d) })
	return pauli.Letter(v), err
}

// SetLetter updates one letter; errors preserve p.
func SetLetter[T ~[]uint64](p *pauli.Pauli[T], q int, letter pauli.Letter) error {
	code := C.int32_t(letter)
	if pauli.Letter(code) != letter {
		code = -1
	}
	return call(func(a *arena, d *detail) (status, func()) {
		cp := loadPauli(a, p)
		return C.rm_pauli_set_letter(cp, C.size_t(q), code, d), func() { storePauli(cp, p) }
	})
}

// TableauRow copies row r into out, preserving out on error.
func TableauRow[A, S ~[]uint64](t *pauli.Tableau[A], r int, out *pauli.Pauli[S]) error {
	return call(func(a *arena, d *detail) (status, func()) {
		ct, co := loadTableau(a, t), loadPauli(a, out)
		return C.rm_pauli_tableau_row(ct, C.size_t(r), co, d), func() { storePauli(co, out) }
	})
}

func sameWords(x, z []uint64) error {
	if len(x) != len(z) {
		return &pauli.SizeMismatchError{Name: "z", Expected: len(x), Found: len(z)}
	}
	return nil
}

func parseString(s string, n int, x, z []uint64, f func(*C.char, C.size_t, *str, C.size_t, *detail) status) (pauli.Pauli[[]uint64], error) {
	if err := sameWords(x, z); err != nil {
		return pauli.Pauli[[]uint64]{}, err
	}
	var out pauli.Pauli[[]uint64]
	err := call(func(a *arena, d *detail) (status, func()) {
		cp := &str{n: C.size_t(n), x: a.words(x), z: a.words(z)}
		text := (*C.char)(a.alloc(len(s) + 1))
		copy(unsafe.Slice((*byte)(unsafe.Pointer(text)), len(s)), s)
		return f(text, C.size_t(len(s)), cp, C.size_t(len(x)), d), func() {
			w := Words(int(cp.n))
			goWords(cp.x, x)
			goWords(cp.z, z)
			out, _ = pauli.NewPauli(int(cp.n), pauli.PhaseFromExponent(uint32(cp.phase)), x[:w], z[:w])
		}
	})
	return out, err
}

// ParsePauli parses dense text into caller storage; errors preserve it.
func ParsePauli(s string, x, z []uint64) (pauli.Pauli[[]uint64], error) {
	return parseString(s, 0, x, z, func(s *C.char, l C.size_t, p *str, w C.size_t, d *detail) status {
		return C.rm_pauli_parse_pauli(s, l, p, w, d)
	})
}

// ParsePauliReversed parses reversed dense text into caller storage.
func ParsePauliReversed(s string, x, z []uint64) (pauli.Pauli[[]uint64], error) {
	return parseString(s, 0, x, z, func(s *C.char, l C.size_t, p *str, w C.size_t, d *detail) status {
		return C.rm_pauli_parse_pauli_reversed(s, l, p, w, d)
	})
}

// ParsePauliSparse parses sparse text at n qubits into caller storage.
func ParsePauliSparse(s string, n int, x, z []uint64) (pauli.Pauli[[]uint64], error) {
	return parseString(s, n, x, z, func(s *C.char, l C.size_t, p *str, w C.size_t, d *detail) status {
		return C.rm_pauli_parse_pauli_sparse(s, l, C.size_t(n), p, w, d)
	})
}

// ParseTableau parses tableau text into caller storage; errors preserve it.
func ParseTableau(s string, bits, signs []uint64) (pauli.Tableau[[]uint64], error) {
	var out pauli.Tableau[[]uint64]
	err := call(func(a *arena, d *detail) (status, func()) {
		ct := &tab{bits: a.words(bits), signs: a.words(signs)}
		text := (*C.char)(a.alloc(len(s) + 1))
		copy(unsafe.Slice((*byte)(unsafe.Pointer(text)), len(s)), s)
		return C.rm_pauli_parse_tableau(text, C.size_t(len(s)), ct, C.size_t(len(bits)), C.size_t(len(signs)), d), func() {
			n := int(ct.n)
			goWords(ct.bits, bits)
			goWords(ct.signs, signs)
			bl, _ := TableauBitsLen(n)
			sl, _ := TableauSignsLen(n)
			out, _ = pauli.NewTableau(n, bits[:bl], signs[:sl])
		}
	})
	return out, err
}

func writeText(w io.Writer, f func(*C.char, C.size_t, *C.size_t, *detail) status) error {
	var a arena
	defer a.free()
	var d detail
	var length C.size_t
	buf := (*C.char)(a.alloc(1))
	code := f(buf, 0, &length, &d)
	if C.rm_pauli_error_kind(code) != C.RM_PAULI_BUFFER_TOO_SMALL {
		return convert(code, &d)
	}
	capacity := int(d.expected)
	buf = (*C.char)(a.alloc(capacity))
	if code = f(buf, C.size_t(capacity), &length, &d); code != 0 {
		return convert(code, &d)
	}
	data := C.GoBytes(unsafe.Pointer(buf), C.int(length))
	n, err := w.Write(data)
	if err == nil && n != len(data) {
		return io.ErrShortWrite
	}
	return err
}

// WritePauli writes C-formatted text to w, propagating writer errors.
func WritePauli[T ~[]uint64](p *pauli.Pauli[T], w io.Writer) error {
	var a arena
	defer a.free()
	cp := loadPauli(&a, p)
	return writeText(w, func(b *C.char, l C.size_t, n *C.size_t, d *detail) status {
		return C.rm_pauli_write_pauli(cp, b, l, n, d)
	})
}

// WritePauliSparse writes C-formatted text to w, propagating writer errors.
func WritePauliSparse[T ~[]uint64](p *pauli.Pauli[T], w io.Writer) error {
	var a arena
	defer a.free()
	cp := loadPauli(&a, p)
	return writeText(w, func(b *C.char, l C.size_t, n *C.size_t, d *detail) status {
		return C.rm_pauli_write_pauli_sparse(cp, b, l, n, d)
	})
}

// WritePauliReversed writes C-formatted text to w, propagating writer errors.
func WritePauliReversed[T ~[]uint64](p *pauli.Pauli[T], w io.Writer) error {
	var a arena
	defer a.free()
	cp := loadPauli(&a, p)
	return writeText(w, func(b *C.char, l C.size_t, n *C.size_t, d *detail) status {
		return C.rm_pauli_write_pauli_reversed(cp, b, l, n, d)
	})
}

// WriteTableau writes C-formatted text to w, propagating writer errors.
func WriteTableau[T ~[]uint64](p *pauli.Tableau[T], w io.Writer) error {
	var a arena
	defer a.free()
	cp := loadTableau(&a, p)
	return writeText(w, func(b *C.char, l C.size_t, n *C.size_t, d *detail) status {
		return C.rm_pauli_write_tableau(cp, b, l, n, d)
	})
}

// ApplySqrtX applies the corresponding Rust gate.
func ApplySqrtX[T ~[]uint64](t *pauli.Tableau[T], q int) error {
	return onQubit(t, q, func(c *tab, q C.size_t, d *detail) status { return C.rm_pauli_apply_sqrt_x(c, q, d) })
}

// ApplySqrtXDag applies the corresponding Rust gate.
func ApplySqrtXDag[T ~[]uint64](t *pauli.Tableau[T], q int) error {
	return onQubit(t, q, func(c *tab, q C.size_t, d *detail) status { return C.rm_pauli_apply_sqrt_x_dag(c, q, d) })
}

// ApplySqrtY applies the corresponding Rust gate.
func ApplySqrtY[T ~[]uint64](t *pauli.Tableau[T], q int) error {
	return onQubit(t, q, func(c *tab, q C.size_t, d *detail) status { return C.rm_pauli_apply_sqrt_y(c, q, d) })
}

// ApplySqrtYDag applies the corresponding Rust gate.
func ApplySqrtYDag[T ~[]uint64](t *pauli.Tableau[T], q int) error {
	return onQubit(t, q, func(c *tab, q C.size_t, d *detail) status { return C.rm_pauli_apply_sqrt_y_dag(c, q, d) })
}

// ApplyCy applies the corresponding Rust gate.
func ApplyCy[T ~[]uint64](t *pauli.Tableau[T], a, b int) error {
	return onPair(t, a, b, func(c *tab, a, b C.size_t, d *detail) status { return C.rm_pauli_apply_cy(c, a, b, d) })
}

// ApplyIswap applies the corresponding Rust gate.
func ApplyIswap[T ~[]uint64](t *pauli.Tableau[T], a, b int) error {
	return onPair(t, a, b, func(c *tab, a, b C.size_t, d *detail) status { return C.rm_pauli_apply_iswap(c, a, b, d) })
}

// ApplyIswapDag applies the corresponding Rust gate.
func ApplyIswapDag[T ~[]uint64](t *pauli.Tableau[T], a, b int) error {
	return onPair(t, a, b, func(c *tab, a, b C.size_t, d *detail) status { return C.rm_pauli_apply_iswap_dag(c, a, b, d) })
}

// ApplySqrtXx applies the corresponding Rust gate.
func ApplySqrtXx[T ~[]uint64](t *pauli.Tableau[T], a, b int) error {
	return onPair(t, a, b, func(c *tab, a, b C.size_t, d *detail) status { return C.rm_pauli_apply_sqrt_xx(c, a, b, d) })
}

// ApplySqrtXxDag applies the corresponding Rust gate.
func ApplySqrtXxDag[T ~[]uint64](t *pauli.Tableau[T], a, b int) error {
	return onPair(t, a, b, func(c *tab, a, b C.size_t, d *detail) status { return C.rm_pauli_apply_sqrt_xx_dag(c, a, b, d) })
}

// ApplySqrtYy applies the corresponding Rust gate.
func ApplySqrtYy[T ~[]uint64](t *pauli.Tableau[T], a, b int) error {
	return onPair(t, a, b, func(c *tab, a, b C.size_t, d *detail) status { return C.rm_pauli_apply_sqrt_yy(c, a, b, d) })
}

// ApplySqrtYyDag applies the corresponding Rust gate.
func ApplySqrtYyDag[T ~[]uint64](t *pauli.Tableau[T], a, b int) error {
	return onPair(t, a, b, func(c *tab, a, b C.size_t, d *detail) status { return C.rm_pauli_apply_sqrt_yy_dag(c, a, b, d) })
}

// ApplySqrtZz applies the corresponding Rust gate.
func ApplySqrtZz[T ~[]uint64](t *pauli.Tableau[T], a, b int) error {
	return onPair(t, a, b, func(c *tab, a, b C.size_t, d *detail) status { return C.rm_pauli_apply_sqrt_zz(c, a, b, d) })
}

// ApplySqrtZzDag applies the corresponding Rust gate.
func ApplySqrtZzDag[T ~[]uint64](t *pauli.Tableau[T], a, b int) error {
	return onPair(t, a, b, func(c *tab, a, b C.size_t, d *detail) status { return C.rm_pauli_apply_sqrt_zz_dag(c, a, b, d) })
}

// ConjugateInverse applies the inverse tableau using caller scratch; errors preserve outputs.
func ConjugateInverse[A, B, S ~[]uint64](t *pauli.Tableau[A], p *pauli.Pauli[B], out *pauli.Pauli[S], work []uint64) error {
	return call(func(a *arena, d *detail) (status, func()) {
		ct, cp, co, cw := loadTableau(a, t), loadPauli(a, p), loadPauli(a, out), a.words(work)
		return C.rm_pauli_conjugate_inverse(ct, cp, co, cw, C.size_t(len(work)), d), func() { storePauli(co, out); goWords(cw, work) }
	})
}

// InvertCircuit writes the reversed inverse circuit into out; errors preserve out.
func InvertCircuit(n int, gates, out []pauli.Gate) error {
	return call(func(a *arena, d *detail) (status, func()) {
		cg, co := loadGates(a, gates), loadGates(a, out)
		return C.rm_pauli_invert_circuit(C.size_t(n), cg, C.size_t(len(gates)), co, C.size_t(len(out)), d), func() { storeGates(co, out[:len(gates)]) }
	})
}

// CancelInversePairs reduces gates in place and returns the retained count.
func CancelInversePairs(n int, gates []pauli.Gate) (int, error) {
	var count C.size_t
	err := call(func(a *arena, d *detail) (status, func()) {
		cg := loadGates(a, gates)
		return C.rm_pauli_cancel_inverse_pairs(C.size_t(n), cg, C.size_t(len(gates)), &count, d), func() { storeGates(cg, gates[:int(count)]) }
	})
	return int(count), err
}

// PropagatePauli conjugates p by gates in time order; errors preserve p.
func PropagatePauli[T ~[]uint64](gates []pauli.Gate, p *pauli.Pauli[T]) error {
	return call(func(a *arena, d *detail) (status, func()) {
		cp, cg := loadPauli(a, p), loadGates(a, gates)
		return C.rm_pauli_propagate_pauli(cg, C.size_t(len(gates)), cp, d), func() { storePauli(cp, p) }
	})
}

// PropagatePauliBack conjugates p by the inverse circuit; errors preserve p.
func PropagatePauliBack[T ~[]uint64](gates []pauli.Gate, p *pauli.Pauli[T]) error {
	return call(func(a *arena, d *detail) (status, func()) {
		cp, cg := loadPauli(a, p), loadGates(a, gates)
		return C.rm_pauli_propagate_pauli_back(cg, C.size_t(len(gates)), cp, d), func() { storePauli(cp, p) }
	})
}

// RandomClifford draws using the caller's synchronous word source. Errors preserve out.
func RandomClifford[T ~[]uint64](out *pauli.Tableau[T], rng func() uint64) error {
	if rng == nil {
		return &pauli.InvalidInputError{Name: "rng", Reason: "null pointer"}
	}
	h := cgo.NewHandle(rng)
	defer h.Delete()
	return onTableau(out, func(c *tab, d *detail) status { return C.random_tableau(c, C.uintptr_t(h), d) })
}

func randomPauli[T ~[]uint64](out *pauli.Pauli[T], rng func() uint64, nonidentity C.int) error {
	if rng == nil {
		return &pauli.InvalidInputError{Name: "rng", Reason: "null pointer"}
	}
	h := cgo.NewHandle(rng)
	defer h.Delete()
	return call(func(a *arena, d *detail) (status, func()) {
		co := loadPauli(a, out)
		return C.random_string(co, C.uintptr_t(h), nonidentity, d), func() { storePauli(co, out) }
	})
}

// RandomPauli draws a Hermitian Pauli using the caller's word source.
func RandomPauli[T ~[]uint64](out *pauli.Pauli[T], rng func() uint64) error {
	return randomPauli(out, rng, 0)
}

// RandomPauliNonidentity rejects identity draws; errors preserve out.
func RandomPauliNonidentity[T ~[]uint64](out *pauli.Pauli[T], rng func() uint64) error {
	return randomPauli(out, rng, 1)
}

// PauliIdentity initializes caller storage via C.
func PauliIdentity[T ~[]uint64](n int, x, z T) (pauli.Pauli[T], error) {
	if _, err := SynthesisBound(n); err != nil {
		return pauli.Pauli[T]{}, err
	}
	for _, v := range []struct {
		name  string
		found int
	}{{"x", len(x)}, {"z", len(z)}} {
		if v.found != Words(n) {
			return pauli.Pauli[T]{}, &pauli.SizeMismatchError{Name: v.name, Expected: Words(n), Found: v.found}
		}
	}
	err := call(func(a *arena, d *detail) (status, func()) {
		co := &str{n: C.size_t(n), x: a.words(x), z: a.words(z)}
		return C.rm_pauli_identity(co, d), func() { goWords(co.x, x); goWords(co.z, z) }
	})
	if err != nil {
		return pauli.Pauli[T]{}, err
	}
	return pauli.NewPauli(n, pauli.PhaseOne, x, z)
}

// TableauIdentity initializes caller storage via C.
func TableauIdentity[T ~[]uint64](n int, bits, signs T) (pauli.Tableau[T], error) {
	bl, err := TableauBitsLen(n)
	if err != nil {
		return pauli.Tableau[T]{}, err
	}
	sl, _ := TableauSignsLen(n)
	for _, v := range []struct {
		name          string
		needed, found int
	}{{"bits", bl, len(bits)}, {"signs", sl, len(signs)}} {
		if v.found != v.needed {
			return pauli.Tableau[T]{}, &pauli.SizeMismatchError{Name: v.name, Expected: v.needed, Found: v.found}
		}
	}
	err = call(func(a *arena, d *detail) (status, func()) {
		co := &tab{n: C.size_t(n), bits: a.words(bits), signs: a.words(signs)}
		return C.rm_pauli_tableau_identity(co, d), func() { goWords(co.bits, bits); goWords(co.signs, signs) }
	})
	if err != nil {
		return pauli.Tableau[T]{}, err
	}
	return pauli.NewTableau(n, bits, signs)
}
