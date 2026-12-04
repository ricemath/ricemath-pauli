#include "xll_abi.h"
#include "ricemath_pauli.h"
#include <math.h>
#include <stddef.h>
#include <stdint.h>
#include <windows.h>
#include <string.h>

static excel_callback excel;
static _Thread_local XLOPER12 result, cells[RM_PAULI_MAX_QUBITS];
static _Thread_local XCHAR digits[512][21];
static XLOPER12 *error(int32_t code) {
    result = (XLOPER12){.val.err = rm_pauli_error_kind(code) == RM_PAULI_INVALID_INPUT ? xlerrNum : xlerrValue, .xltype = xltypeErr};
    return &result;
}
static int integer(double v, double max) { return v >= 0 && v <= max && floor(v) == v; }
static int word(const XLOPER12 *v, uint64_t *out) {
    if (v->xltype == xltypeNum && integer(v->val.num, 9007199254740991.0)) { *out = (uint64_t)v->val.num; return 1; }
    if (v->xltype != xltypeStr || v->val.str == NULL) { return 0; }
    const size_t n = v->val.str[0];
    if (n == 0 || n > 20) { return 0; }
    uint64_t value = 0;
    for (size_t i = 1; i <= n; ++i) {
        const unsigned c = v->val.str[i];
        if (c < '0' || c > '9' || value > (UINT64_MAX - (c - '0')) / 10) { return 0; }
        value = value * 10 + (c - '0');
    }
    *out = value; return 1;
}
static int32_t pauli(XLOPER12 *input, rm_pauli_string *p, uint64_t *storage) {
    XLOPER12 multi = {0}; XLOPER12 kind = {.val.w = xltypeMulti, .xltype = xltypeInt};
    XLOPER12 *args[] = {input, &kind};
    if (input == NULL || excel == NULL || excel(xlCoerce, &multi, 2, args) != xlretSuccess) { return RM_PAULI_INVALID_INPUT; }
    int32_t code = RM_PAULI_INVALID_INPUT;
    if ((multi.xltype & 0x0FFFU) == xltypeMulti && multi.val.array.lparray != NULL && multi.val.array.rows > 0 && multi.val.array.columns > 0) {
        const size_t len = (size_t)multi.val.array.rows * (size_t)multi.val.array.columns;
        const XLOPER12 *v = multi.val.array.lparray;
        uint64_t n = 0; uint64_t phase = 0;
        if (len >= 2 && word(&v[0], &n) && n > 0 && n <= RM_PAULI_MAX_QUBITS && word(&v[1], &phase) && phase < 4) {
            const size_t w = ((size_t)n + 63) / 64;
            if (len == 2 + 2 * w) {
                code = 0;
                for (size_t i = 0; i < 2 * w; ++i) { if (!word(&v[2 + i], &storage[i])) { code = RM_PAULI_INVALID_INPUT; break; } }
                *p = (rm_pauli_string){(size_t)n, storage, storage + w, (uint32_t)phase};
            }
        }
    }
    XLOPER12 *release[] = {&multi};
    (void)excel(xlFree, NULL, 1, release);
    return code;
}
static XLOPER12 *number(size_t value) { result = (XLOPER12){.val.num = (double)value, .xltype = xltypeNum}; return &result; }
static XLOPER12 *array(size_t rows, size_t columns) {
    if (rows == 0) { return error(RM_PAULI_INVALID_INPUT); }
    result = (XLOPER12){.val.array = {cells, (int32_t)rows, (int32_t)columns}, .xltype = xltypeMulti}; return &result;
}
static void output_word(size_t i, uint64_t value) {
    cells[i] = (XLOPER12){.val.num = (double)value, .xltype = xltypeNum};
    if (value <= UINT64_C(9007199254740991)) { return; }
    XCHAR reverse[20]; size_t n = 0;
    do { reverse[n++] = (XCHAR)('0' + value % 10); value /= 10; } while (value != 0);
    digits[i - 2][0] = (XCHAR)n;
    for (size_t j = 0; j < n; ++j) { digits[i - 2][j + 1] = reverse[n - j - 1]; }
    cells[i] = (XLOPER12){.val.str = digits[i - 2], .xltype = xltypeStr};
}
static XLOPER12 *size_call(double n) {
    if (!integer(n, 16777216)) { return error(RM_PAULI_INVALID_INPUT); }
    size_t out = 0; const int32_t code = rm_pauli_words((size_t)n, &out, NULL);
    return code == 0 ? number(out) : error(code);
}
static XLOPER12 *unary_call(XLOPER12 *input, int support) {
    uint64_t storage[512]; rm_pauli_string p = {0}; size_t out = 0; size_t indices[RM_PAULI_MAX_QUBITS];
    int32_t code = pauli(input, &p, storage);
    if (code == 0) { code = support != 0 ? rm_pauli_support(&p, indices, RM_PAULI_MAX_QUBITS, &out, NULL) : rm_pauli_weight(&p, &out, NULL); }
    if (code != 0) { return error(code); }
    if (support == 0) { return number(out); }
    for (size_t i = 0; i < out; ++i) { cells[i] = (XLOPER12){.val.num = (double)indices[i], .xltype = xltypeNum}; }
    return array(out, 1);
}
static XLOPER12 *ternary_call(XLOPER12 *a, XLOPER12 *b, XLOPER12 *out) {
    uint64_t sa[512];
    // cppcheck-suppress variableScope ; The view retains sb until the core call.
    uint64_t sb[512];
    // cppcheck-suppress variableScope ; The output view retains so until serialization.
    uint64_t so[512]; rm_pauli_string pa = {0}; rm_pauli_string pb = {0}; rm_pauli_string po = {0};
    int32_t code = pauli(a, &pa, sa);
    if (code == 0) { code = pauli(b, &pb, sb); }
    if (code == 0) { code = pauli(out, &po, so); }
    if (code == 0) { code = rm_pauli_product(&pa, &pb, &po, NULL); }
    if (code != 0) { return error(code); }
    const size_t w = (po.n + 63) / 64;
    output_word(0, po.n); output_word(1, po.phase);
    for (size_t i = 0; i < w; ++i) { output_word(2 + i, po.x[i]); output_word(2 + w + i, po.z[i]); }
    return array(1, 2 + 2 * w);
}
#define size(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double n); XLOPER12 *WINAPI xll_##name(double n) { return size_call(n); }
#define unary(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(XLOPER12 *p); XLOPER12 *WINAPI xll_##name(XLOPER12 *p) { return unary_call(p, strcmp(#name, "support") == 0); }
#define ternary(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(XLOPER12 *a, XLOPER12 *b, XLOPER12 *out); XLOPER12 *WINAPI xll_##name(XLOPER12 *a, XLOPER12 *b, XLOPER12 *out) { return ternary_call(a, b, out); }
#define UDF(name, id, shape, help) shape(name)
#include "udf_list.h"
#undef UDF
static XLOPER12 text(const char *s, XCHAR *buf) {
    const size_t n = strlen(s); buf[0] = (XCHAR)n;
    for (size_t i = 0; i < n; ++i) { buf[i + 1] = (unsigned char)s[i]; }
    return (XLOPER12){.val.str = buf, .xltype = xltypeStr};
}
__declspec(dllexport) int WINAPI xlAutoOpen(void);
__declspec(dllexport) int WINAPI xlAutoClose(void);
__declspec(dllexport) XLOPER12 *WINAPI xlAddInManagerInfo12(const XLOPER12 *action);
int WINAPI xlAutoOpen(void) {
    FARPROC callback = GetProcAddress(GetModuleHandleW(NULL), "MdCallBack12");
    memcpy((void *)&excel, (const void *)&callback, sizeof(excel));
    if (excel == NULL) { return 0; }
    XLOPER12 module = {0}; XLOPER12 registered = {0};
    if (excel(xlGetName, &module, 0, NULL) != xlretSuccess) { return 0; }
    int ok = 1;
#define type_size "QB$"
#define type_unary "QQ$"
#define type_ternary "QQQQ$"
#define UDF(name, id, shape, help) { \
    const char *strings[] = {"xll_" #name, type_##shape, "PAULI." #id, #name, "ricemath pauli", "", "", help}; \
    XCHAR buffers[8][256]; XLOPER12 values[8]; XLOPER12 macro = {.val.num = 1, .xltype = xltypeNum}; \
    for (size_t i = 0; i < 8; ++i) { values[i] = text(strings[i], buffers[i]); } \
    XLOPER12 *args[] = {&module, &values[0], &values[1], &values[2], &values[3], &macro, &values[4], &values[5], &values[6], &values[7]}; \
    if (excel(xlfRegister, &registered, 10, args) != xlretSuccess || registered.xltype == xltypeErr) { ok = 0; } }
#include "udf_list.h"
#undef UDF
    XLOPER12 *release[] = {&module}; (void)excel(xlFree, NULL, 1, release);
    return ok;
}
int WINAPI xlAutoClose(void) { return 1; }
XLOPER12 *WINAPI xlAddInManagerInfo12(const XLOPER12 *action) {
    static _Thread_local XCHAR title[32];
    if (action == NULL || action->xltype != xltypeNum || action->val.num != 1) { return error(RM_PAULI_PARSE); }
    result = text("ricemath pauli", title); return &result;
}
