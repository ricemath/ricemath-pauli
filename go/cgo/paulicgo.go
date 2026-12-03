//go:build cgo

package paulicgo

/*
#cgo CFLAGS: -I${SRCDIR}/../../capi/include
#cgo LDFLAGS: ${SRCDIR}/../../target/release/libricemath_pauli_capi.a -ldl -lpthread -lm
#include <stdlib.h>
#include "ricemath_pauli.h"
*/
import "C"

import (
	"errors"
	"fmt"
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
