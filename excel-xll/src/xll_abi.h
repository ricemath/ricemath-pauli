#ifndef RICEMATH_XLL_ABI_H
#define RICEMATH_XLL_ABI_H
#include <stddef.h>
#include <stdint.h>
#include <windows.h>
/* Own declarations of public Excel C API facts; 64-bit Windows only.
 * The largest union member occupies 24 bytes, aligned to 8. The 4-byte
 * type follows at 24; trailing alignment rounds the whole value to 32. */
typedef uint16_t XCHAR;
typedef struct XLOPER12 XLOPER12;
struct XLOPER12 {
    union {
        double num;
        XCHAR *str;
        int32_t err;
        int32_t w;
        struct { XLOPER12 *lparray; int32_t rows; int32_t columns; } array;
        unsigned char padding[24];
    } val;
    uint32_t xltype;
};
_Static_assert(sizeof(void *) == 8, "64-bit Windows required");
_Static_assert(sizeof(XLOPER12) == 32, "Excel value size");
_Static_assert(offsetof(XLOPER12, xltype) == 24, "Excel type offset");
enum { xltypeNum = 1, xltypeStr = 2, xltypeErr = 16, xltypeMulti = 64,
       xltypeMissing = 128, xltypeNil = 256, xltypeInt = 2048,
       xlerrValue = 15, xlerrNum = 36, xlretSuccess = 0,
       xlSpecial = 0x4000, xlFree = xlSpecial, xlCoerce = xlSpecial | 2,
       xlGetName = xlSpecial | 9, xlfRegister = 149 };
typedef int (WINAPI *excel_callback)(int, XLOPER12 *, int, XLOPER12 **);
#endif
