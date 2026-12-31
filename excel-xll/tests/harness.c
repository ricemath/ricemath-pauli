#include <stddef.h>
#include "xll_abi.h"
#include "ricemath_pauli.h"
#include <stdio.h>
#include <stdlib.h>
#include <stdint.h>
#include <minwindef.h>
#include <winnt.h>
#include <libloaderapi.h>
#include <stringapiset.h>
#include <winnls.h>
#include <errhandlingapi.h>
#include <string.h>

#define UDF(name, id, shape, help) udf_index_##name,
enum {
#include "udf_list.h"
    udf_count
};
#undef UDF
static unsigned seen[udf_count], failures;
static XCHAR host_name[] = {8, 't', 'e', 's', 't', '.', 'x', 'l', 'l'};
static const char *const names[] = {
#define UDF(name, id, shape, help) "xll_" #name,
#include "udf_list.h"
#undef UDF
};
static const char *const ids[] = {
#define UDF(name, id, shape, help) "PAULI." #id,
#include "udf_list.h"
#undef UDF
};
static const char *const types[] = {
#define UDF(name, id, shape, help) #shape,
#include "udf_list.h"
#undef UDF
};
static const char *expected_type(const char *shape) {
    static const char *const pairs[][2] = {{"metadata","Q$"},{"size","QB$"},{"unary","QQ$"},{"ternary","QQQQ$"},{"pair","QQQ$"},{"single","QQB$"},{"two","QQBB$"},{"symplectic","QBQ$"},{"parse","QQQQ$"},{"sparse","QQBQQ$"},{"parse_table","QQQQ$"},{"write","QQB$"},{"inverse","QQQ$"},{"conjugate_inverse","QQQQQ$"},{"circuit","QQQ$"},{"invert","QBQQ$"},{"cancel","QBQ$"},{"synth","QQQQ$"},{"to_z","QQQ$"},{"ident","QB$"},{"pident","QB$"},{"lget","QQB$"},{"row","QQB$"},{"letter","QQBB$"},{"measure","QQBB$"},{"measure_p","QQQB$"},{"expect","QQQ$"},{"canon","QQ$"},{"equal","QQQ$"}};
    for (size_t i = 0; i < sizeof(pairs)/sizeof(pairs[0]); ++i) { if (strcmp(shape,pairs[i][0]) == 0) { return pairs[i][1]; } } return "";
}
static void check(int ok) { if (!ok) { ++failures; } }
static int same(const XLOPER12 *v, const char *s) {
    const size_t n = strlen(s);
    if (v->xltype != xltypeStr || v->val.str == NULL || v->val.str[0] != n) { return 0; }
    for (size_t i = 0; i < n; ++i) { if (v->val.str[i + 1] != (unsigned char)s[i]) { return 0; } }
    return 1;
}
__declspec(dllexport) int WINAPI MdCallBack12(int fn, XLOPER12 *out, int count, XLOPER12 **args);
int WINAPI MdCallBack12(int fn, XLOPER12 *out, int count, XLOPER12 **args) {
    if (fn == xlGetName) { *out = (XLOPER12){.val.str = host_name, .xltype = xltypeStr}; }
    else if (fn == xlFree) { return xlretSuccess; }
    else if (fn == xlCoerce && count == 2) { *out = *args[0]; }
    else if (fn == xlfRegister && count == 10) {
        unsigned i = 0;
        while (i < udf_count && !same(args[1], names[i])) { ++i; }
        check(i < udf_count);
        if (i < udf_count) { ++seen[i]; check(same(args[2], expected_type(types[i])) && same(args[3], ids[i])); }
        check(same(args[6], "ricemath pauli"));
        *out = (XLOPER12){.val.num = 1, .xltype = xltypeNum};
    } else { return 1; }
    return xlretSuccess;
}
typedef XLOPER12 * (WINAPI *unary_fn)(XLOPER12 *);
typedef XLOPER12 * (WINAPI *product_fn)(XLOPER12 *, XLOPER12 *, XLOPER12 *);
/* Given exact wide words and malformed ranges, each shape preserves bits or returns an Excel error. */
static void edges(unary_fn weight, unary_fn support, product_fn product) {
    XLOPER12 v[4] = {{.val.num = 64, .xltype = xltypeNum}, {.xltype = xltypeNum},
                    {.xltype = xltypeNum}, {.xltype = xltypeNum}};
    XLOPER12 identity = {.val.array = {v, 1, 4}, .xltype = xltypeMulti};
    const XLOPER12 *r = support(&identity); check(r->xltype == xltypeErr && r->val.err == xlerrNum);
    XLOPER12 wide[4]; memcpy(wide, v, sizeof(wide));
    char decimal[24]; XCHAR text[24];
    (void)snprintf(decimal, sizeof(decimal), "%llu", (unsigned long long)(UINT64_C(1) << 63));
    text[0] = (XCHAR)strlen(decimal);
    for (size_t i = 0; i < text[0]; ++i) { text[i + 1] = (unsigned char)decimal[i]; }
    wide[2] = (XLOPER12){.val.str = text, .xltype = xltypeStr};
    XLOPER12 input = {.val.array = {wide, 2, 2}, .xltype = xltypeMulti};
    r = product(&input, &identity, &identity);
    check(r->xltype == xltypeMulti);
    if (r->xltype == xltypeMulti) { check(same(&r->val.array.lparray[2], decimal)); }
    wide[2] = (XLOPER12){.val.num = 9007199254740992.0, .xltype = xltypeNum};
    r = weight(&input); check(r->xltype == xltypeErr && r->val.err == xlerrNum);
    input.val.array.columns = 1;
    r = weight(&input); check(r->xltype == xltypeErr && r->val.err == xlerrNum);
    v[0].val.num = 1;
    wide[0].val.num = 2; wide[2].val.num = 0; input.val.array.columns = 2;
    r = product(&input, &identity, &identity); check(r->xltype == xltypeErr && r->val.err == xlerrValue);
    v[1].val.num = 4;
    r = weight(&identity); check(r->xltype == xltypeErr && r->val.err == xlerrNum);
}
#include "replay.h"
/* docs.c shares this translation unit; preserve its existing clang-only stub. */
#if defined(__clang__) && !defined(__CPPCHECK__)
static int docs_check(HMODULE dll) { (void)dll; return 0; }
#else
#include "docs.c"
#endif
#include "states.h"
int main(int argc, char **argv) {
    if (argc < 3) { return 1; }
    WCHAR path[1024];
    if (MultiByteToWideChar(CP_UTF8, 0, argv[1], -1, path, 1024) == 0) { return 1; }
    HMODULE dll = LoadLibraryW(path);
    if (dll == NULL) { (void)fprintf(stderr, "XLL load failed: %lu\n", GetLastError()); return 1; }
    typedef int (WINAPI *open_fn)(void);
    typedef XLOPER12 * (WINAPI *version_fn)(void);
    typedef XLOPER12 * (WINAPI *words_fn)(double);
    open_fn open; FARPROC raw_open = GetProcAddress(dll, "xlAutoOpen");
    memcpy((void *)&open, (const void *)&raw_open, sizeof(open));
    words_fn words; FARPROC raw_words = GetProcAddress(dll, "xll_words");
    memcpy((void *)&words, (const void *)&raw_words, sizeof(words));
    unary_fn weight; FARPROC raw_weight = GetProcAddress(dll, "xll_weight");
    memcpy((void *)&weight, (const void *)&raw_weight, sizeof(weight));
    unary_fn support; FARPROC raw_support = GetProcAddress(dll, "xll_support");
    memcpy((void *)&support, (const void *)&raw_support, sizeof(support));
    product_fn product; FARPROC raw_product = GetProcAddress(dll, "xll_product");
    memcpy((void *)&product, (const void *)&raw_product, sizeof(product));
    if (open == NULL || words == NULL || weight == NULL || support == NULL || product == NULL) { return 1; }
    check(open() == 1);
    /* Given the loaded C library, when VERSION is called, then it returns its exact text. */
    version_fn version; FARPROC raw_version = GetProcAddress(dll, "xll_version");
    memcpy((void *)&version, (const void *)&raw_version, sizeof(version));
    check(version != NULL);
    if (version != NULL) {
        check(same(version(), rm_pauli_version()));
        (void)words(65);
        check(same(version(), rm_pauli_version()));
    }
    edges(weight, support, product);
    for (unsigned i = 0; i < udf_count; ++i) { check(seen[i] == 1); }
    size_t expected = 0; size_t indices[2] = {0}; size_t count = 0;
    uint64_t x = 1; uint64_t z = 2; uint64_t ox = 0; uint64_t oz = 0;
    rm_pauli_string p = {2, &x, &z, 0}; rm_pauli_string out = {2, &ox, &oz, 0};
    XLOPER12 cells[4] = {{.val.num = 2, .xltype = xltypeNum}, {.xltype = xltypeNum},
                        {.val.num = 1, .xltype = xltypeNum}, {.val.num = 2, .xltype = xltypeNum}};
    XLOPER12 range = {.val.array = {cells, 2, 2}, .xltype = xltypeMulti};
    check(rm_pauli_words(65, &expected, NULL) == 0);
    check(words(65)->val.num == (double)expected);
    check(words(-1)->xltype == xltypeErr && words(-1)->val.err == xlerrNum);
    check(rm_pauli_weight(&p, &expected, NULL) == 0);
    check(weight(&range)->val.num == (double)expected);
    check(rm_pauli_support(&p, indices, 2, &count, NULL) == 0);
    const XLOPER12 *r = support(&range);
    check(r->xltype == xltypeMulti && r->val.array.rows == (int)count);
    if (r->xltype == xltypeMulti && r->val.array.rows == (int)count) {
        for (size_t i = 0; i < count; ++i) { check(r->val.array.lparray[i].val.num == (double)indices[i]); }
    }
    check(rm_pauli_product(&p, &p, &out, NULL) == 0);
    r = product(&range, &range, &range);
    check(r->xltype == xltypeMulti && r->val.array.columns == 4);
    if (r->xltype == xltypeMulti && r->val.array.columns == 4) {
        check(r->val.array.lparray[1].val.num == out.phase);
        check(r->val.array.lparray[2].val.num == (double)ox && r->val.array.lparray[3].val.num == (double)oz);
    }
    cells[0].val.num = 0;
    r = weight(&range); check(r->xltype == xltypeErr && r->val.err == xlerrNum);
    r = support(&range); check(r->xltype == xltypeErr && r->val.err == xlerrNum);
    check(product(&range, &range, &range)->val.err == xlerrNum);
    check(replay(dll, argv[2]) == 0);
    check(docs_check(dll) == 0);
    check(states_check(dll) == 0);
    (void)printf("XLL registration and UDFs: %u failures\n", failures);
    (void)FreeLibrary(dll);
    return failures == 0 ? 0 : 1;
}
