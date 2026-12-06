/* Document check: the example of docs/excel-xll.md and the Excel ids it names must equal the XLL. */
#include "xll_abi.h"
#include <stdio.h>
#include <string.h>

#define DOCS_MARKER "<!-- expected output of the XLL harness example -->"
#define DOCS_MAX 262144U
#define DOCS_LINE 128U
typedef XLOPER12 *(WINAPI *docs_unary)(XLOPER12 *);
typedef XLOPER12 *(WINAPI *docs_single)(XLOPER12 *, double);
typedef XLOPER12 *(WINAPI *docs_size)(double);
static char doc_text[DOCS_MAX];

/* Write one Excel value as text, numbers with 12 significant digits. */
static void docs_format(const XLOPER12 *v, char *out, size_t cap) {
    size_t len = 0;
    out[0] = '\0';
    if (v == NULL) { (void)snprintf(out, cap, "(null)"); return; }
    if (v->xltype == xltypeNum) { (void)snprintf(out, cap, "%.12g", v->val.num); return; }
    if (v->xltype == xltypeErr) { (void)snprintf(out, cap, "%s", v->val.err == xlerrNum ? "#NUM!" : "#VALUE!"); return; }
    if (v->xltype == xltypeStr) {
        for (size_t i = 0; i < v->val.str[0] && len + 1 < cap; ++i) { out[len++] = (char)v->val.str[i + 1]; }
        out[len] = '\0';
        return;
    }
    if (v->xltype != xltypeMulti) { (void)snprintf(out, cap, "(type %u)", (unsigned)v->xltype); return; }
    for (int r = 0; r < v->val.array.rows; ++r) {
        for (int c = 0; c < v->val.array.columns; ++c) {
            char cell[40];
            docs_format(&v->val.array.lparray[r * v->val.array.columns + c], cell, sizeof(cell));
            const char *sep = c == 0 ? (r == 0 ? "" : ";") : ",";
            const int put = snprintf(out + len, cap - len, "%s%s", sep, cell);
            if (put < 0 || (size_t)put >= cap - len) { return; }
            len += (size_t)put;
        }
    }
}

/* Build the example lines through the exported UDFs. */
static size_t docs_lines(HMODULE dll, char lines[][DOCS_LINE]) {
    docs_size bits_len; docs_size words; docs_unary weight; docs_single apply_h;
    FARPROC raw = GetProcAddress(dll, "xll_tableau_bits_len"); memcpy((void *)&bits_len, (const void *)&raw, sizeof(bits_len));
    raw = GetProcAddress(dll, "xll_words"); memcpy((void *)&words, (const void *)&raw, sizeof(words));
    raw = GetProcAddress(dll, "xll_weight"); memcpy((void *)&weight, (const void *)&raw, sizeof(weight));
    raw = GetProcAddress(dll, "xll_apply_h"); memcpy((void *)&apply_h, (const void *)&raw, sizeof(apply_h));
    if (bits_len == NULL || words == NULL || weight == NULL || apply_h == NULL) { return 0; }
    XLOPER12 a[4] = {{.val.num = 2, .xltype = xltypeNum}, {.xltype = xltypeNum},
                     {.val.num = 1, .xltype = xltypeNum}, {.val.num = 2, .xltype = xltypeNum}};
    XLOPER12 identity[6] = {{.val.num = 1, .xltype = xltypeNum}, {.val.num = 1, .xltype = xltypeNum},
                           {.xltype = xltypeNum}, {.xltype = xltypeNum},
                           {.val.num = 1, .xltype = xltypeNum}, {.xltype = xltypeNum}};
    XLOPER12 pa = {.val.array = {a, 2, 2}, .xltype = xltypeMulti};
    XLOPER12 tableau = {.val.array = {identity, 1, 6}, .xltype = xltypeMulti};
    char res[64];
    docs_format(bits_len(2), res, sizeof(res));
    (void)snprintf(lines[0], DOCS_LINE, "PAULI.TABLEAU_BITS_LEN(2) = %s", res);
    docs_format(weight(&pa), res, sizeof(res));
    (void)snprintf(lines[1], DOCS_LINE, "PAULI.WEIGHT({2,0;1,2}) = %s", res);
    docs_format(apply_h(&tableau, 0), res, sizeof(res));
    (void)snprintf(lines[2], DOCS_LINE, "PAULI.APPLY_H({1,1,0,0,1,0},0) = %s", res);
    docs_format(words(-1), res, sizeof(res));
    (void)snprintf(lines[3], DOCS_LINE, "PAULI.WORDS(-1) = %s", res);
    return 4;
}

/* Given the document text, find an id in full, not as the prefix of a longer id. */
static int docs_names(const char *id) {
    const size_t n = strlen(id);
    for (const char *p = strstr(doc_text, id); p != NULL; p = strstr(p + 1, id)) {
        const char next = p[n];
        if (!((next >= 'A' && next <= 'Z') || (next >= '0' && next <= '9') || next == '_')) { return 1; }
    }
    return 0;
}

/* Compare the example block after the marker; print the first differing line. */
static int docs_compare(const char *lines, size_t count) {
    const char *p = strstr(doc_text, DOCS_MARKER);
    if (p != NULL) { p = strchr(p, '\n'); }
    if (p != NULL) { p = strchr(p + 1, '\n'); }
    if (p == NULL) { (void)fprintf(stderr, "docs: marker or example block missing\n"); return 1; }
    ++p;
    for (size_t i = 0; i < count; ++i) {
        const char *end = strchr(p, '\n');
        const size_t len = end == NULL ? strlen(p) : (size_t)(end - p);
        if (len != strlen(&lines[i * DOCS_LINE]) || strncmp(p, &lines[i * DOCS_LINE], len) != 0) {
            (void)fprintf(stderr, "docs: line %u differs\n  expected: %s\n  document: %.*s\n", (unsigned)(i + 1), &lines[i * DOCS_LINE], (int)len, p);
            return 1;
        }
        if (end == NULL) { return i + 1 == count ? 0 : 1; }
        p = end + 1;
    }
    if (strncmp(p, "```", 3) != 0) { (void)fprintf(stderr, "docs: extra line after the example: %.40s\n", p); return 1; }
    return 0;
}

/* Given the gate's working folder, check the document against the XLL; 0 when equal. */
static int docs_check(HMODULE dll) {
    static const char *const docs_ids[] = {
#define UDF(name, id, shape, help) "PAULI." #id,
#include "udf_list.h"
#undef UDF
    };
    FILE *f = fopen("docs/excel-xll.md", "rb");
    if (f == NULL) { (void)fprintf(stderr, "docs: docs/excel-xll.md cannot be read\n"); return 1; }
    const size_t got = fread(doc_text, 1, DOCS_MAX - 1U, f);
    (void)fclose(f);
    doc_text[got] = '\0';
    int bad = 0;
    for (size_t i = 0; i < sizeof(docs_ids) / sizeof(docs_ids[0]); ++i) {
        if (!docs_names(docs_ids[i])) { (void)fprintf(stderr, "docs: id %s is not named\n", docs_ids[i]); bad = 1; }
    }
    char lines[4][DOCS_LINE];
    const size_t count = docs_lines(dll, lines);
    if (count == 0) { return 1; }
    for (size_t i = 0; i < count; ++i) { (void)printf("%s\n", lines[i]); }
    return docs_compare(&lines[0][0], count) != 0 || bad != 0;
}

/* Given an XLL path, when built separately, run the same document check as the harness. */
#if __INCLUDE_LEVEL__ == 0
int main(int argc, char **argv) {
    if (argc != 2) { (void)fprintf(stderr, "usage: docs.exe XLL\n"); return 1; }
    HMODULE dll = LoadLibraryA(argv[1]);
    if (dll == NULL) { (void)fprintf(stderr, "docs: XLL cannot be loaded\n"); return 1; }
    const int bad = docs_check(dll);
    (void)FreeLibrary(dll);
    return bad;
}
#endif
