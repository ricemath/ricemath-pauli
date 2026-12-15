//go:build cgo && ricemath_capi

package paulicgo

/*
#include <stdint.h>
*/
import "C"

import "runtime/cgo"

//export goPauliRandom
func goPauliRandom(handle C.uintptr_t) C.uint64_t {
	return C.uint64_t(cgo.Handle(handle).Value().(func() uint64)())
}
