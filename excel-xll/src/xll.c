#include <stddef.h>
#include "xll_abi.h"
#include "ricemath_pauli.h"
#include <math.h>
#include <stdint.h>
#include <minwindef.h>
#include <libloaderapi.h>
#include <string.h>
#include <stdlib.h>

static excel_callback excel;
static _Thread_local XLOPER12 result, cells[RM_PAULI_MAX_QUBITS];
static _Thread_local XCHAR digits[RM_PAULI_MAX_QUBITS][21];
static XLOPER12 *error(int32_t code) {
    result = (XLOPER12){.val.err = rm_pauli_error_kind(code) == RM_PAULI_INVALID_INPUT ? xlerrNum : xlerrValue, .xltype = xltypeErr};
    return &result; }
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
    *out = value; return 1; }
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
    return code; }
static XLOPER12 *number(size_t value) { result = (XLOPER12){.val.num = (double)value, .xltype = xltypeNum}; return &result; }
static XLOPER12 *array(size_t rows, size_t columns) {
    if (rows == 0 || columns == 0) { return error(RM_PAULI_INVALID_INPUT); }
    result = (XLOPER12){.val.array = {cells, (int32_t)rows, (int32_t)columns}, .xltype = xltypeMulti}; return &result; }
static void output_word(size_t i, uint64_t value) {
    cells[i] = (XLOPER12){.val.num = (double)value, .xltype = xltypeNum};
    if (value <= UINT64_C(9007199254740991)) { return; }
    XCHAR reverse[20]; size_t n = 0;
    do { reverse[n++] = (XCHAR)('0' + value % 10); value /= 10; } while (value != 0);
    digits[i][0] = (XCHAR)n;
    for (size_t j = 0; j < n; ++j) { digits[i][j + 1] = reverse[n - j - 1]; }
    cells[i] = (XLOPER12){.val.str = digits[i], .xltype = xltypeStr}; }
static XLOPER12 *size_call(double n, int32_t (*fn)(size_t, size_t *, rm_pauli_error_detail *)) {
    if (!integer(n, 16777216)) { return error(RM_PAULI_INVALID_INPUT); }
    size_t out = 0; const int32_t code = fn((size_t)n, &out, NULL);
    return code == 0 ? number(out) : error(code); }
static XLOPER12 *unary_call(XLOPER12 *input, int support) {
    uint64_t storage[512]; rm_pauli_string p = {0}; size_t out = 0; size_t indices[RM_PAULI_MAX_QUBITS];
    int32_t code = pauli(input, &p, storage);
    if (code == 0) { code = support != 0 ? rm_pauli_support(&p, indices, RM_PAULI_MAX_QUBITS, &out, NULL) : rm_pauli_weight(&p, &out, NULL); }
    if (code != 0) { return error(code); }
    if (support == 0) { return number(out); }
    for (size_t i = 0; i < out; ++i) { cells[i] = (XLOPER12){.val.num = (double)indices[i], .xltype = xltypeNum}; }
    return array(out, 1); }
static XLOPER12 *ternary_call(XLOPER12 *a, XLOPER12 *b, XLOPER12 *out) {
    uint64_t sa[512]; rm_pauli_string pa = {0};
    int32_t code = pauli(a, &pa, sa);
    if (code != 0) { return error(code); }
    uint64_t sb[512]; rm_pauli_string pb = {0};
    code = pauli(b, &pb, sb);
    if (code != 0) { return error(code); }
    uint64_t so[512]; rm_pauli_string po = {0};
    code = pauli(out, &po, so);
    if (code == 0) { code = rm_pauli_product(&pa, &pb, &po, NULL); }
    if (code != 0) { return error(code); }
    const size_t w = (po.n + 63) / 64;
    output_word(0, po.n); output_word(1, po.phase);
    for (size_t i = 0; i < w; ++i) { output_word(2 + i, po.x[i]); output_word(2 + w + i, po.z[i]); }
    return array(1, 2 + 2 * w); }
/* Coercions are copied before xlFree; each slot belongs to the calling thread. */
static _Thread_local uint64_t *slots[4];
static _Thread_local size_t capacities[4], lengths[4];
static int32_t copy_range(const XLOPER12 *multi, unsigned slot) { if ((multi->xltype & 0x0FFFU) != xltypeMulti || multi->val.array.lparray == NULL || multi->val.array.rows <= 0 || multi->val.array.columns < 0) { return RM_PAULI_INVALID_INPUT; }
    size_t n = (size_t)multi->val.array.rows * (size_t)multi->val.array.columns; if (n > 16778242) { return RM_PAULI_INVALID_INPUT; }
    if (capacities[slot] < n) { uint64_t *v = realloc(slots[slot], n * sizeof(*v)); if (v == NULL) { return RM_PAULI_INVALID_INPUT; } slots[slot] = v; capacities[slot] = n; }
    lengths[slot] = n; for (size_t i = 0; i < n; ++i) { if (!word(&multi->val.array.lparray[i], &slots[slot][i])) { return RM_PAULI_INVALID_INPUT; } } return 0; }
static int32_t range(XLOPER12 *input, unsigned slot) { XLOPER12 multi = {0}; XLOPER12 kind = {.val.w = xltypeMulti, .xltype = xltypeInt}; XLOPER12 *args[] = {input, &kind};
    if (input == NULL || excel == NULL || excel(xlCoerce, &multi, 2, args) != xlretSuccess) { return RM_PAULI_INVALID_INPUT; }
    int32_t code = copy_range(&multi, slot); XLOPER12 *release[] = {&multi}; (void)excel(xlFree, NULL, 1, release); return code; }
static int32_t table(XLOPER12 *input, unsigned slot, rm_pauli_tableau *t) { int32_t code = range(input, slot); if (code != 0) { return code; }
    size_t bl = 0;
    size_t sl = 0; uint64_t n = slots[slot][0]; if (n > RM_PAULI_MAX_QUBITS) { return RM_PAULI_INVALID_INPUT; }
    code = rm_pauli_tableau_bits_len((size_t)n, &bl, NULL); if (code != 0) { return code; }
    code = rm_pauli_tableau_signs_len((size_t)n, &sl, NULL); if (code != 0) { return code; }
    if (lengths[slot] != 1 + bl + sl) { return RM_PAULI_SIZE_MISMATCH; }
    *t = (rm_pauli_tableau){(size_t)n, slots[slot] + 1, slots[slot] + 1 + bl}; return 0; }
static XLOPER12 *put_table(const rm_pauli_tableau *t) { const size_t bl = 4 * t->n * ((t->n + 63) / 64);
    const size_t sl = (2 * t->n + 63) / 64;
    if (1 + bl + sl > RM_PAULI_MAX_QUBITS) { return error(RM_PAULI_INVALID_INPUT); }
    output_word(0, t->n); for (size_t i = 0; i < bl; ++i) { output_word(1 + i, t->bits[i]); }
    for (size_t i = 0; i < sl; ++i) { output_word(1 + bl + i, t->signs[i]); } return array(1, 1 + bl + sl); }
static XLOPER12 *put_pauli(const rm_pauli_string *p) { const size_t w = (p->n + 63) / 64; output_word(0, p->n); output_word(1, p->phase);
    for (size_t i = 0; i < w; ++i) { output_word(2 + i, p->x[i]); output_word(2 + w + i, p->z[i]); } return array(1, 2 + 2 * w); }
static XLOPER12 *pair_call(XLOPER12 *a, XLOPER12 *b, int commutes) { uint64_t storage[2][512]; rm_pauli_string pa = {0};
    rm_pauli_string pb = {0}; int32_t out = 0; uint8_t bit = 0;
    int32_t code = pauli(a, &pa, storage[0]); if (code == 0) { code = pauli(b, &pb, storage[1]); }
    if (code == 0) { code = commutes != 0 ? rm_pauli_commutes(&pa, &pb, &out, NULL) : rm_pauli_symplectic_inner_product(&pa, &pb, &bit, NULL); }
    return code != 0 ? error(code) : number(commutes != 0 ? (size_t)out : bit); }
static XLOPER12 *symplectic_call(double n, XLOPER12 *bits) { if (!integer(n, RM_PAULI_MAX_QUBITS)) { return error(RM_PAULI_INVALID_INPUT); }
    int32_t out = 0;
    int32_t code = range(bits, 0); if (code == 0) { code = rm_pauli_is_symplectic((size_t)n, slots[0], lengths[0], &out, NULL); }
    return code != 0 ? error(code) : number((size_t)out); }
static XLOPER12 *transform(XLOPER12 *a, XLOPER12 *b, XLOPER12 *o, XLOPER12 *work, int mode) { rm_pauli_tableau t = {0};
    rm_pauli_tableau second = {0};
    rm_pauli_tableau out = {0}; uint64_t storage[2][512]; rm_pauli_string p = {0};
    rm_pauli_string po = {0};
    int32_t code = table(a, 0, &t); if (code != 0) { return error(code); }
    if (mode == 1 || mode == 2) {
        code = table(o, 2, &out); if (code == 0 && mode == 1) { code = table(b, 1, &second); }
        if (code == 0) { code = mode == 1 ? rm_pauli_compose(&t, &second, &out, NULL) : rm_pauli_inverse(&t, &out, NULL); }
        return code != 0 ? error(code) : put_table(&out);
    }
    code = pauli(b, &p, storage[0]); if (code == 0) { code = pauli(o, &po, storage[1]); }
    if (code == 0 && mode == 3) { code = range(work, 3); }
    if (code == 0) { code = mode == 3 ? rm_pauli_conjugate_inverse(&t, &p, &po, slots[3], lengths[3], NULL) : rm_pauli_conjugate(&t, &p, &po, NULL); }
    return code != 0 ? error(code) : put_pauli(&po); }
static XLOPER12 *single_call(XLOPER12 *input, double q, int32_t (*fn)(rm_pauli_tableau *, size_t, rm_pauli_error_detail *)) { if (!integer(q, 16777216)) { return error(RM_PAULI_INVALID_INPUT); } rm_pauli_tableau t = {0};
    int32_t code = table(input, 0, &t); if (code == 0) { code = fn(&t, (size_t)q, NULL); } return code != 0 ? error(code) : put_table(&t); }
static XLOPER12 *two_call(XLOPER12 *input, double a, double b, int32_t (*fn)(rm_pauli_tableau *, size_t, size_t, rm_pauli_error_detail *)) { if (!integer(a, 16777216) || !integer(b, 16777216)) { return error(RM_PAULI_INVALID_INPUT); } rm_pauli_tableau t = {0};
    int32_t code = table(input, 0, &t); if (code == 0) { code = fn(&t, (size_t)a, (size_t)b, NULL); } return code != 0 ? error(code) : put_table(&t); }
static _Thread_local char text_buffer[600000];
static int32_t input_text(const XLOPER12 *v, size_t *len) { if (v == NULL || v->xltype != xltypeStr || v->val.str == NULL) { return RM_PAULI_INVALID_INPUT; }
    *len = v->val.str[0]; for (size_t i = 0; i < *len; ++i) { if (v->val.str[i + 1] > 127) { return RM_PAULI_PARSE; } text_buffer[i] = (char)v->val.str[i + 1]; } return 0; }
static XLOPER12 *parse_call(const XLOPER12 *v, double n, double capacity, double signs, int mode) { if (!integer(capacity, 16777216) || !integer(signs, 512) || !integer(n, RM_PAULI_MAX_QUBITS)) { return error(RM_PAULI_INVALID_INPUT); }
    size_t len = 0; int32_t code = input_text(v, &len); if (code != 0) { return error(code); }
    uint64_t *x = calloc((size_t)capacity + 1, sizeof(*x));
    uint64_t *z = calloc((size_t)signs + (size_t)capacity + 1, sizeof(*z));
    if (x == NULL || z == NULL) { free(x); free(z); return error(RM_PAULI_INVALID_INPUT); }
    rm_pauli_string p = {0, x, z, 0}; rm_pauli_tableau t = {0, x, z};
    switch (mode) {
    case 0: code = rm_pauli_parse_pauli(text_buffer, len, &p, (size_t)capacity, NULL); break;
    case 1: code = rm_pauli_parse_pauli_reversed(text_buffer, len, &p, (size_t)capacity, NULL); break;
    case 2: code = rm_pauli_parse_pauli_sparse(text_buffer, len, (size_t)n, &p, (size_t)capacity, NULL); break;
    default: code = rm_pauli_parse_tableau(text_buffer, len, &t, (size_t)capacity, (size_t)signs, NULL); break;
    }
    XLOPER12 *r = error(code); if (code == 0) { r = mode == 3 ? put_table(&t) : put_pauli(&p); } free(x); free(z); return r; }
static XLOPER12 *write_call(XLOPER12 *v, double capacity, int mode) { if (!integer(capacity, sizeof(text_buffer))) { return error(RM_PAULI_INVALID_INPUT); }
    uint64_t sp[512]; rm_pauli_string p = {0}; rm_pauli_tableau t = {0}; size_t len = 0;
    int32_t code = mode == 3 ? table(v, 0, &t) : pauli(v, &p, sp);
    if (code != 0) { return error(code); }
    switch (mode) {
    case 0: code = rm_pauli_write_pauli(&p, text_buffer, (size_t)capacity, &len, NULL); break;
    case 1: code = rm_pauli_write_pauli_reversed(&p, text_buffer, (size_t)capacity, &len, NULL); break;
    case 2: code = rm_pauli_write_pauli_sparse(&p, text_buffer, (size_t)capacity, &len, NULL); break;
    default: code = rm_pauli_write_tableau(&t, text_buffer, (size_t)capacity, &len, NULL); break;
    }
    static _Thread_local XCHAR output[32768]; if (code != 0) { return error(code); } if (len > 32767) { return error(RM_PAULI_INVALID_INPUT); }
    output[0] = (XCHAR)len; for (size_t i = 0; i < len; ++i) { output[i + 1] = (unsigned char)text_buffer[i]; }
    result = (XLOPER12){.val.str = output, .xltype = xltypeStr}; return &result; }
static _Thread_local rm_pauli_gate gate_storage[2][RM_PAULI_MAX_QUBITS];
static int32_t gate_range(XLOPER12 *v, unsigned slot, size_t *count) { int32_t code = range(v, slot); if (code != 0) { return code; } if (lengths[slot] % 3 != 0) { return RM_PAULI_SIZE_MISMATCH; }
    *count = lengths[slot] / 3; if (*count > RM_PAULI_MAX_QUBITS) { return RM_PAULI_INVALID_INPUT; }
    for (size_t i = 0; i < *count; ++i) { const uint64_t *g = slots[slot] + 3 * i; if (g[0] > INT32_MAX || g[1] > 16777216 || g[2] > 16777216) { return RM_PAULI_INVALID_INPUT; } gate_storage[slot][i] = (rm_pauli_gate){(int32_t)g[0], (size_t)g[1], (size_t)g[2]}; } return 0; }
static XLOPER12 *put_gates(const rm_pauli_gate *g, size_t count, unsigned prefix, size_t target) { if (3 * count + prefix > RM_PAULI_MAX_QUBITS) { return error(RM_PAULI_INVALID_INPUT); } if (prefix != 0) { output_word(0, count); } if (prefix == 2) { output_word(1, target); }
    for (size_t i = 0; i < count; ++i) { output_word(prefix + 3 * i, (uint64_t)g[i].kind); output_word(prefix + 3 * i + 1, g[i].a); output_word(prefix + 3 * i + 2, g[i].b); } return array(1, 3 * count + prefix); }
static XLOPER12 *circuit_call(XLOPER12 *a, XLOPER12 *b, int mode) { const int on_table = mode < 2 || mode >= 4; size_t count = 0; int32_t code = gate_range(on_table != 0 ? b : a, 1, &count); rm_pauli_tableau t = {0}; rm_pauli_string p = {0}; static _Thread_local uint64_t sp[512];
    if (code == 0) { code = on_table != 0 ? table(a, 0, &t) : pauli(b, &p, sp); }
    if (code != 0) { return error(code); }
    switch (mode) {
    case 0: code = count == 1 ? rm_pauli_apply_gate(&t, gate_storage[1], NULL) : RM_PAULI_INVALID_INPUT; break;
    case 1: code = rm_pauli_apply_circuit(&t, gate_storage[1], count, NULL); break;
    case 4: code = count == 1 ? rm_pauli_state_apply_gate(&t, gate_storage[1], NULL) : RM_PAULI_INVALID_INPUT; break;
    case 5: code = rm_pauli_state_apply_circuit(&t, gate_storage[1], count, NULL); break;
    case 2: code = rm_pauli_propagate_pauli(gate_storage[1], count, &p, NULL); break;
    default: code = rm_pauli_propagate_pauli_back(gate_storage[1], count, &p, NULL); break;
    } if (code != 0) { return error(code); } return on_table != 0 ? put_table(&t) : put_pauli(&p); }
static XLOPER12 *circuit_edit(double n, XLOPER12 *v, XLOPER12 *out, int invert) { if (!integer(n, RM_PAULI_MAX_QUBITS)) { return error(RM_PAULI_INVALID_INPUT); } size_t count = 0;
    size_t capacity = 0;
    int32_t code = gate_range(v, 0, &count); if (code == 0 && invert != 0) { code = gate_range(out, 1, &capacity); }
    if (code == 0) { code = invert != 0 ? rm_pauli_invert_circuit((size_t)n, gate_storage[0], count, gate_storage[1], capacity, NULL) : rm_pauli_cancel_inverse_pairs((size_t)n, gate_storage[0], count, &count, NULL); }
    return code != 0 ? error(code) : put_gates(gate_storage[invert != 0 ? 1 : 0], count, invert != 0 ? 0U : 1U, 0); }
static XLOPER12 *synth_call(XLOPER12 *v, XLOPER12 *work, double capacity, int to_z) { if (!integer(capacity, RM_PAULI_MAX_QUBITS)) { return error(RM_PAULI_INVALID_INPUT); } size_t count = 0;
    size_t target = 0; int32_t code;
    if (to_z != 0) { uint64_t sp[512]; rm_pauli_string p = {0}; code = pauli(v, &p, sp); if (code == 0) { code = rm_pauli_pauli_to_z_circuit(&p, gate_storage[0], (size_t)capacity, &count, &target, NULL); } }
    else { rm_pauli_tableau t = {0};
    rm_pauli_tableau w = {0}; code = table(v, 0, &t); if (code == 0) { code = table(work, 1, &w); } if (code == 0) { code = rm_pauli_synthesize(&t, &w, gate_storage[0], (size_t)capacity, &count, NULL); } }
    return code != 0 ? error(code) : put_gates(gate_storage[0], count, to_z != 0 ? 2U : 1U, target); }
static XLOPER12 *parse_storage(const XLOPER12 *v, double n, XLOPER12 *x, XLOPER12 *z, int mode) { int32_t code = range(x,2); if (code == 0) { code = range(z,3); } if (code != 0) { return error(code); }
    if (mode != 3 && lengths[2] != lengths[3]) { return error(RM_PAULI_SIZE_MISMATCH); } return parse_call(v,n,(double)lengths[2],mode == 3 ? (double)lengths[3] : 0,mode); }
static XLOPER12 *synth_storage(XLOPER12 *v, XLOPER12 *work, XLOPER12 *gates, int to_z) { int32_t code = range(gates,2); if (code != 0) { return error(code); } if (lengths[2] % 3 != 0) { return error(RM_PAULI_SIZE_MISMATCH); } return synth_call(v,work,(double)lengths[2] / 3.0,to_z); }
/* State and element functions. Work memory is made inside the call, so callers pass no work range. */
static int32_t scratch(unsigned slot, size_t n) { if (capacities[slot] < n) { uint64_t *v = realloc(slots[slot], n * sizeof(*v)); if (v == NULL) { return RM_PAULI_INVALID_INPUT; } slots[slot] = v; capacities[slot] = n; }
    lengths[slot] = n; return 0; }
static int32_t work_for(size_t n) { size_t len = 0; int32_t code = rm_pauli_state_work_len(n, &len, NULL); return code != 0 ? code : scratch(3, len); }
static XLOPER12 *signed_number(int32_t value) { result = (XLOPER12){.val.num = (double)value, .xltype = xltypeNum}; return &result; }
static XLOPER12 *ident_call(double n, int zero) { if (!integer(n, RM_PAULI_MAX_QUBITS)) { return error(RM_PAULI_INVALID_INPUT); } size_t bl = 0; size_t sl = 0;
    int32_t code = rm_pauli_tableau_bits_len((size_t)n, &bl, NULL); if (code == 0) { code = rm_pauli_tableau_signs_len((size_t)n, &sl, NULL); } if (code == 0) { code = scratch(0, 1 + bl + sl); }
    if (code != 0) { return error(code); }
    for (size_t i = 0; i < 1 + bl + sl; ++i) { slots[0][i] = 0; }
    rm_pauli_tableau t = {(size_t)n, slots[0] + 1, slots[0] + 1 + bl}; code = zero != 0 ? rm_pauli_zero_state(&t, NULL) : rm_pauli_tableau_identity(&t, NULL); return code != 0 ? error(code) : put_table(&t); }
static XLOPER12 *row_call(XLOPER12 *input, double r) { if (!integer(r, 16777216)) { return error(RM_PAULI_INVALID_INPUT); } rm_pauli_tableau t = {0}; uint64_t so[512];
    int32_t code = table(input, 0, &t); if (code != 0) { return error(code); }
    const size_t w = (t.n + 63) / 64; rm_pauli_string po = {t.n, so, so + w, 0};
    code = rm_pauli_tableau_row(&t, (size_t)r, &po, NULL); return code != 0 ? error(code) : put_pauli(&po); }
static XLOPER12 *letter_call(XLOPER12 *input, double q, double letter) { if (!integer(q, 16777216) || !integer(letter, 255)) { return error(RM_PAULI_INVALID_INPUT); } uint64_t sp[512]; rm_pauli_string p = {0};
    int32_t code = pauli(input, &p, sp); if (code == 0) { code = rm_pauli_set_letter(&p, (size_t)q, (int32_t)letter, NULL); } return code != 0 ? error(code) : put_pauli(&p); }
static XLOPER12 *pident_call(double n) { if (!integer(n, RM_PAULI_MAX_QUBITS)) { return error(RM_PAULI_INVALID_INPUT); } uint64_t so[512]; const size_t w = ((size_t)n + 63) / 64;
    for (size_t i = 0; i < 2 * w; ++i) { so[i] = 0; } rm_pauli_string p = {(size_t)n, so, so + w, 0}; const int32_t code = rm_pauli_identity(&p, NULL); return code != 0 ? error(code) : put_pauli(&p); }
static XLOPER12 *lget_call(XLOPER12 *input, double q) { if (!integer(q, 16777216)) { return error(RM_PAULI_INVALID_INPUT); } uint64_t sp[512]; rm_pauli_string p = {0}; int32_t out = 0;
    int32_t code = pauli(input, &p, sp); if (code == 0) { code = rm_pauli_letter(&p, (size_t)q, &out, NULL); } return code != 0 ? error(code) : signed_number(out); }
static XLOPER12 *put_measured(int32_t outcome, int32_t random, const rm_pauli_tableau *t) { const size_t bl = 4 * t->n * ((t->n + 63) / 64); const size_t sl = (2 * t->n + 63) / 64;
    if (3 + bl + sl > RM_PAULI_MAX_QUBITS) { return error(RM_PAULI_INVALID_INPUT); }
    output_word(0, (uint64_t)outcome); output_word(1, (uint64_t)random); output_word(2, t->n);
    for (size_t i = 0; i < bl; ++i) { output_word(3 + i, t->bits[i]); } for (size_t i = 0; i < sl; ++i) { output_word(3 + bl + i, t->signs[i]); } return array(1, 3 + bl + sl); }
/* mode 0 measure_z, 1 measure_pauli, 2 reset_z; result row is outcome, random, then the tableau range. */
static XLOPER12 *measure_call(XLOPER12 *input, XLOPER12 *pin, double q, double bit, int mode) { if (!integer(bit, 1) || (mode != 1 && !integer(q, 16777216))) { return error(RM_PAULI_INVALID_INPUT); }
    rm_pauli_tableau t = {0}; rm_pauli_string p = {0}; static _Thread_local uint64_t sp[512]; int32_t outcome = 0; int32_t random = 0;
    int32_t code = table(input, 0, &t); if (code == 0 && mode == 1) { code = pauli(pin, &p, sp); } if (code == 0) { code = work_for(t.n); }
    if (code == 0) { const int32_t b = (int32_t)bit; const size_t k = (size_t)q;
        if (mode == 0) { code = rm_pauli_measure_z(&t, k, b, slots[3], lengths[3], &outcome, &random, NULL); }
        else if (mode == 1) { code = rm_pauli_measure_pauli(&t, &p, b, slots[3], lengths[3], &outcome, &random, NULL); }
        else { code = rm_pauli_reset_z(&t, k, b, slots[3], lengths[3], &outcome, &random, NULL); } }
    return code != 0 ? error(code) : put_measured(outcome, random, &t); }
static XLOPER12 *expect_call(XLOPER12 *input, XLOPER12 *pin) { rm_pauli_tableau t = {0}; rm_pauli_string p = {0}; static _Thread_local uint64_t sp[512]; int32_t out = 0;
    int32_t code = table(input, 0, &t); if (code == 0) { code = pauli(pin, &p, sp); } if (code == 0) { code = work_for(t.n); }
    if (code == 0) { code = rm_pauli_expectation(&t, &p, slots[3], lengths[3], &out, NULL); } return code != 0 ? error(code) : signed_number(out); }
static XLOPER12 *canon_call(XLOPER12 *input) { rm_pauli_tableau t = {0}; size_t rl = 0; int32_t code = table(input, 0, &t); if (code == 0) { code = rm_pauli_canonical_rows_len(t.n, &rl, NULL); }
    const size_t sl = (t.n + 63) / 64; if (code == 0) { code = scratch(1, rl + sl); }
    if (code == 0) { code = rm_pauli_stabilizer_canonical_form(&t, slots[1], rl, slots[1] + rl, sl, NULL); }
    if (code != 0) { return error(code); } if (rl + sl > RM_PAULI_MAX_QUBITS) { return error(RM_PAULI_INVALID_INPUT); }
    for (size_t i = 0; i < rl + sl; ++i) { output_word(i, slots[1][i]); } return array(1, rl + sl); }
static XLOPER12 *equal_call(XLOPER12 *a, XLOPER12 *b) { rm_pauli_tableau ta = {0}; rm_pauli_tableau tb = {0}; int32_t out = 0;
    int32_t code = table(a, 0, &ta); if (code == 0) { code = table(b, 1, &tb); } if (code == 0) { code = work_for(ta.n); }
    if (code == 0) { code = rm_pauli_states_equal(&ta, &tb, slots[3], lengths[3], &out, NULL); } return code != 0 ? error(code) : signed_number(out); }
static XLOPER12 *version_call(void) {
    const char *value = rm_pauli_version();
    const size_t len = strlen(value);
    static _Thread_local XCHAR output[32768];
    if (len > 32767) { return error(RM_PAULI_INVALID_INPUT); }
    output[0] = (XCHAR)len;
    for (size_t i = 0; i < len; ++i) { output[i + 1] = (unsigned char)value[i]; }
    result = (XLOPER12){.val.str = output, .xltype = xltypeStr};
    return &result;
}
#define EXPORT(name, signature, call) __declspec(dllexport) XLOPER12 *WINAPI xll_##name signature; XLOPER12 *WINAPI xll_##name signature { return call; }
#define metadata(name) EXPORT(name, (void), version_call())
#define size(name) EXPORT(name, (double n), size_call(n, rm_pauli_##name))
#define unary(name) EXPORT(name, (XLOPER12 *p), unary_call(p, strcmp(#name, "support") == 0))
#define ternary(name) EXPORT(name, (XLOPER12 *a, XLOPER12 *b, XLOPER12 *out), strcmp(#name, "product") == 0 ? ternary_call(a,b,out) : transform(a,b,out,NULL,strcmp(#name,"compose") == 0 ? 1 : 0))
#define pair(name) EXPORT(name, (XLOPER12 *a, XLOPER12 *b), pair_call(a,b,strcmp(#name,"commutes") == 0))
#define single(name) EXPORT(name, (XLOPER12 *t, double q), single_call(t,q,rm_pauli_##name))
#define two(name) EXPORT(name, (XLOPER12 *t, double a, double b), two_call(t,a,b,rm_pauli_##name))
#define symplectic(name) EXPORT(name, (double n, XLOPER12 *bits), symplectic_call(n,bits))
#define inverse(name) EXPORT(name, (XLOPER12 *t, XLOPER12 *out), transform(t,NULL,out,NULL,2))
#define conjugate_inverse(name) EXPORT(name, (XLOPER12 *t, XLOPER12 *p, XLOPER12 *out, XLOPER12 *work), transform(t,p,out,work,3))
#define parse(name) EXPORT(name, (const XLOPER12 *v, XLOPER12 *x, XLOPER12 *z), parse_storage(v,0,x,z,strcmp(#name,"parse_pauli") == 0 ? 0 : 1))
#define sparse(name) EXPORT(name, (const XLOPER12 *v, double n, XLOPER12 *x, XLOPER12 *z), parse_storage(v,n,x,z,2))
#define parse_table(name) EXPORT(name, (const XLOPER12 *v, XLOPER12 *bits, XLOPER12 *signs), parse_storage(v,0,bits,signs,3))
#define write(name) EXPORT(name, (XLOPER12 *v, double w), write_call(v,w,strcmp(#name,"write_tableau") == 0 ? 3 : strcmp(#name,"write_pauli_sparse") == 0 ? 2 : strcmp(#name,"write_pauli_reversed") == 0 ? 1 : 0))
#define circuit(name) EXPORT(name, (XLOPER12 *a, XLOPER12 *b), circuit_call(a,b,strcmp(#name,"apply_gate") == 0 ? 0 : strcmp(#name,"apply_circuit") == 0 ? 1 : strcmp(#name,"propagate_pauli") == 0 ? 2 : strcmp(#name,"propagate_pauli_back") == 0 ? 3 : strcmp(#name,"state_apply_gate") == 0 ? 4 : 5))
#define invert(name) EXPORT(name, (double n, XLOPER12 *g, XLOPER12 *out), circuit_edit(n,g,out,1))
#define cancel(name) EXPORT(name, (double n, XLOPER12 *g), circuit_edit(n,g,NULL,0))
#define synth(name) EXPORT(name, (XLOPER12 *t, XLOPER12 *work, XLOPER12 *gates), synth_storage(t,work,gates,0))
#define to_z(name) EXPORT(name, (XLOPER12 *p, XLOPER12 *gates), synth_storage(p,NULL,gates,1))
#define ident(name) EXPORT(name, (double n), ident_call(n, strcmp(#name,"zero_state") == 0))
#define pident(name) EXPORT(name, (double n), pident_call(n))
#define lget(name) EXPORT(name, (XLOPER12 *p, double q), lget_call(p,q))
#define row(name) EXPORT(name, (XLOPER12 *t, double r), row_call(t,r))
#define letter(name) EXPORT(name, (XLOPER12 *p, double q, double letter), letter_call(p,q,letter))
#define measure(name) EXPORT(name, (XLOPER12 *t, double q, double bit), measure_call(t,NULL,q,bit,strcmp(#name,"reset_z") == 0 ? 2 : 0))
#define measure_p(name) EXPORT(name, (XLOPER12 *t, XLOPER12 *p, double bit), measure_call(t,p,0,bit,1))
#define expect(name) EXPORT(name, (XLOPER12 *t, XLOPER12 *p), expect_call(t,p))
#define canon(name) EXPORT(name, (XLOPER12 *t), canon_call(t))
#define equal(name) EXPORT(name, (XLOPER12 *a, XLOPER12 *b), equal_call(a,b))
#define UDF(name, id, shape, help) shape(name)
#include "udf_list.h"
#undef UDF
static XLOPER12 text(const char *s, XCHAR *buf) { const size_t n = strlen(s); buf[0] = (XCHAR)n;
    for (size_t i = 0; i < n; ++i) { buf[i + 1] = (unsigned char)s[i]; }
    return (XLOPER12){.val.str = buf, .xltype = xltypeStr}; }
__declspec(dllexport) int WINAPI xlAutoOpen(void);
__declspec(dllexport) int WINAPI xlAutoClose(void);
__declspec(dllexport) XLOPER12 *WINAPI xlAddInManagerInfo12(const XLOPER12 *action);
static int register_one(XLOPER12 *module, const char *const *strings) { XCHAR buffers[8][256]; XLOPER12 values[8]; XLOPER12 macro = {.val.num = 1, .xltype = xltypeNum}; XLOPER12 registered = {0};
    for (size_t i = 0; i < 8; ++i) { values[i] = text(strings[i], buffers[i]); }
    XLOPER12 *args[] = {module, &values[0], &values[1], &values[2], &values[3], &macro, &values[4], &values[5], &values[6], &values[7]};
    return excel(xlfRegister, &registered, 10, args) == xlretSuccess && registered.xltype != xltypeErr; }
static int register_shape(XLOPER12 *module, const char *name, const char *id, const char *shape, const char *help) { static const char *const shapes[][3] = {{"metadata","Q$",""},{"size","QB$","n"},{"unary","QQ$","p"},{"ternary","QQQQ$","a,b,out"},{"pair","QQQ$","a,b"},{"single","QQB$","t,q"},{"two","QQBB$","t,a,b"},{"symplectic","QBQ$","n,bits"},{"parse","QQQQ$","s,x,z"},{"sparse","QQBQQ$","s,n,x,z"},{"parse_table","QQQQ$","s,bits,signs"},{"write","QQB$","p,bytes"},{"inverse","QQQ$","t,out"},{"conjugate_inverse","QQQQQ$","t,p,out,work"},{"circuit","QQQ$","a,b"},{"invert","QBQQ$","n,gates,out"},{"cancel","QBQ$","n,gates"},{"synth","QQQQ$","t,work,gates"},{"to_z","QQQ$","p,gates"},{"ident","QB$","n"},{"pident","QB$","n"},{"lget","QQB$","p,q"},{"row","QQB$","t,r"},{"letter","QQBB$","p,q,letter"},{"measure","QQBB$","t,q,bit"},{"measure_p","QQQB$","t,p,bit"},{"expect","QQQ$","t,p"},{"canon","QQ$","t"},{"equal","QQQ$","a,b"}};
    for (size_t i = 0; i < sizeof(shapes)/sizeof(shapes[0]); ++i) { if (strcmp(shape,shapes[i][0]) == 0) { const char *strings[] = {name,shapes[i][1],id,shapes[i][2],"ricemath pauli","","",help}; return register_one(module,strings); } } return 0; }
int WINAPI xlAutoOpen(void) {
    FARPROC callback = GetProcAddress(GetModuleHandleW(NULL), "MdCallBack12");
    memcpy((void *)&excel, (const void *)&callback, sizeof(excel));
    if (excel == NULL) { return 0; }
    XLOPER12 module = {0};
    if (excel(xlGetName, &module, 0, NULL) != xlretSuccess) { return 0; }
    int ok = 1;
#define UDF(name, id, shape, help) ok &= register_shape(&module,"xll_" #name,"PAULI." #id,#shape,help);
#include "udf_list.h"
#undef UDF
    XLOPER12 *release[] = {&module}; (void)excel(xlFree, NULL, 1, release);
    return ok; }
int WINAPI xlAutoClose(void) { return 1; }
XLOPER12 *WINAPI xlAddInManagerInfo12(const XLOPER12 *action) {
    static _Thread_local XCHAR title[32];
    if (action == NULL || action->xltype != xltypeNum || action->val.num != 1) { return error(RM_PAULI_PARSE); }
    result = text("ricemath pauli", title); return &result; }
