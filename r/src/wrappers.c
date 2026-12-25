/* .Call wrappers over ricemath_pauli.h. All memory is from R_alloc, and an R
 * condition is raised only after the library call has returned. */
#include <R.h>
#include <Rinternals.h>
#include <R_ext/Rdynload.h>
#include <R_ext/Random.h>
#include <string.h>
#include "ricemath_pauli.h"

#define MAXW (RM_PAULI_MAX_QUBITS / 64)

static void fail(int32_t code, const rm_pauli_error_detail *d) {
    SEXP ns = PROTECT(R_FindNamespace(PROTECT(Rf_mkString("ricemathpauli"))));
    SEXP call = PROTECT(Rf_lang5(Rf_install(".pauli_stop"),
        PROTECT(Rf_ScalarInteger(code)),
        PROTECT(Rf_mkString(rm_pauli_error_kind_name(code))),
        PROTECT(Rf_mkString(d ? d->field : "")),
        PROTECT(Rf_mkString(d ? d->reason : ""))));
    Rf_eval(call, ns);
    Rf_error("ricemath-pauli error code %d", (int)code);
}
#define CHECK(expr) do { memset(&d, 0, sizeof d); int32_t rc_ = (expr); if (rc_ != 0) fail(rc_, &d); } while (0)

/* A whole number from 0, held exactly by a double. */
static size_t num(SEXP s) {
    double v;
    if ((!Rf_isReal(s) && !Rf_isInteger(s)) || Rf_length(s) != 1) Rf_error("expected one whole number");
    v = Rf_asReal(s);
    if (!R_FINITE(v) || v < 0 || v > 4294967295.0 || v != (double)(size_t)v) Rf_error("expected one whole number from 0");
    return (size_t)v;
}
static const char *str(SEXP s) {
    if (!Rf_isString(s) || Rf_length(s) != 1 || STRING_ELT(s, 0) == NA_STRING) Rf_error("expected one string");
    return Rf_translateCharUTF8(STRING_ELT(s, 0));
}
static size_t clamp(size_t n) { return n < 1 ? 1 : n > RM_PAULI_MAX_QUBITS ? RM_PAULI_MAX_QUBITS : n; }
static uint64_t *words(size_t len) {
    uint64_t *w = (uint64_t *)R_alloc(len ? len : 1, sizeof *w);
    memset(w, 0, (len ? len : 1) * sizeof *w);
    return w;
}
/* Storage for n qubits; the library rejects an n that is out of range. */
static rm_pauli_string new_pauli(size_t n) {
    rm_pauli_string p = {n, words((clamp(n) + 63) / 64), words((clamp(n) + 63) / 64), 0};
    return p;
}
static rm_pauli_tableau new_tableau(size_t n) {
    size_t c = clamp(n);
    rm_pauli_tableau t = {n, words(4 * c * ((c + 63) / 64)), words((2 * c + 63) / 64)};
    return t;
}
typedef int32_t (*parse_fn)(const char *, size_t, rm_pauli_string *, size_t, rm_pauli_error_detail *);
static rm_pauli_string parsed(SEXP s, parse_fn parse) {
    rm_pauli_error_detail d;
    const char *text = str(s);
    rm_pauli_string p = {0, words(MAXW), words(MAXW), 0};
    CHECK(parse(text, strlen(text), &p, MAXW, &d));
    return p;
}
static rm_pauli_string get_pauli(SEXP s) { return parsed(s, rm_pauli_parse_pauli); }
static rm_pauli_tableau get_tableau(SEXP s) {
    rm_pauli_error_detail d;
    const char *text = str(s);
    size_t len = strlen(text), commas = 0, i, c;
    rm_pauli_tableau t;
    for (i = 0; i < len; i++) commas += text[i] == ',';
    c = clamp(commas / 2 + 2);
    t = new_tableau(c);
    CHECK(rm_pauli_parse_tableau(text, len, &t, 4 * c * ((c + 63) / 64), (2 * c + 63) / 64, &d));
    return t;
}
typedef int32_t (*write_fn)(const rm_pauli_string *, char *, size_t, size_t *, rm_pauli_error_detail *);
static SEXP written(const rm_pauli_string *p, write_fn write, size_t cap) {
    rm_pauli_error_detail d;
    char *buf = R_alloc(cap, 1);
    size_t len = 0;
    CHECK(write(p, buf, cap, &len, &d));
    return Rf_mkString(buf);
}
static SEXP put_pauli(const rm_pauli_string *p) { return written(p, rm_pauli_write_pauli, p->n + 3); }
static SEXP put_tableau(const rm_pauli_tableau *t) {
    rm_pauli_error_detail d;
    size_t cap = 2 * t->n * (t->n + 2) + 1, len = 0;
    char *buf = R_alloc(cap, 1);
    CHECK(rm_pauli_write_tableau(t, buf, cap, &len, &d));
    return Rf_mkString(buf);
}
/* Gates come as three equal-length integer vectors made by the R code. */
static rm_pauli_gate *get_gates(SEXP kind, SEXP a, SEXP b, size_t *count) {
    R_xlen_t i, m = Rf_xlength(kind);
    rm_pauli_gate *g = (rm_pauli_gate *)R_alloc(m ? (size_t)m : 1, sizeof *g);
    for (i = 0; i < m; i++) {
        g[i].kind = INTEGER(kind)[i];
        g[i].a = (size_t)INTEGER(a)[i];
        g[i].b = (size_t)INTEGER(b)[i];
    }
    *count = (size_t)m;
    return g;
}
/* list(kind, a, b) */
static SEXP put_gates(const rm_pauli_gate *g, size_t m) {
    SEXP out = PROTECT(Rf_allocVector(VECSXP, 3));
    size_t i;
    int k;
    for (k = 0; k < 3; k++) SET_VECTOR_ELT(out, k, Rf_allocVector(INTSXP, (R_xlen_t)m));
    for (i = 0; i < m; i++) {
        INTEGER(VECTOR_ELT(out, 0))[i] = g[i].kind;
        INTEGER(VECTOR_ELT(out, 1))[i] = (int)g[i].a;
        INTEGER(VECTOR_ELT(out, 2))[i] = (int)g[i].b;
    }
    UNPROTECT(1);
    return out;
}

#define SIZE_FN(name) static SEXP r_##name(SEXP n) { rm_pauli_error_detail d; size_t out = 0; \
    CHECK(rm_pauli_##name(num(n), &out, &d)); return Rf_ScalarReal((double)out); }
SIZE_FN(words) SIZE_FN(tableau_bits_len) SIZE_FN(tableau_signs_len) SIZE_FN(synthesis_bound) SIZE_FN(pauli_to_z_bound)

static SEXP r_pauli_identity(SEXP n) {
    rm_pauli_error_detail d;
    rm_pauli_string p = new_pauli(num(n));
    CHECK(rm_pauli_identity(&p, &d));
    return put_pauli(&p);
}
static SEXP r_letter(SEXP s, SEXP q) {
    rm_pauli_error_detail d;
    static const char *names[] = {"I", "X", "Y", "Z"};
    rm_pauli_string p = get_pauli(s);
    int32_t out = 0;
    CHECK(rm_pauli_letter(&p, num(q), &out, &d));
    return Rf_mkString(names[out & 3]);
}
static SEXP r_set_letter(SEXP s, SEXP q, SEXP letter) {
    rm_pauli_error_detail d;
    rm_pauli_string p = get_pauli(s);
    CHECK(rm_pauli_set_letter(&p, num(q), (int32_t)Rf_asInteger(letter), &d));
    return put_pauli(&p);
}
static SEXP r_weight(SEXP s) {
    rm_pauli_error_detail d;
    rm_pauli_string p = get_pauli(s);
    size_t out = 0;
    CHECK(rm_pauli_weight(&p, &out, &d));
    return Rf_ScalarInteger((int)out);
}
static SEXP r_support(SEXP s) {
    rm_pauli_error_detail d;
    rm_pauli_string p = get_pauli(s);
    size_t *q = (size_t *)R_alloc(p.n, sizeof *q), count = 0, i;
    SEXP out;
    CHECK(rm_pauli_support(&p, q, p.n, &count, &d));
    out = Rf_allocVector(INTSXP, (R_xlen_t)count);
    for (i = 0; i < count; i++) INTEGER(out)[i] = (int)q[i];
    return out;
}
static SEXP r_product(SEXP a, SEXP b) {
    rm_pauli_error_detail d;
    rm_pauli_string x = get_pauli(a), y = get_pauli(b), out = new_pauli(x.n);
    CHECK(rm_pauli_product(&x, &y, &out, &d));
    return put_pauli(&out);
}
static SEXP r_symplectic_inner_product(SEXP a, SEXP b) {
    rm_pauli_error_detail d;
    rm_pauli_string x = get_pauli(a), y = get_pauli(b);
    uint8_t out = 0;
    CHECK(rm_pauli_symplectic_inner_product(&x, &y, &out, &d));
    return Rf_ScalarInteger(out);
}
static SEXP r_commutes(SEXP a, SEXP b) {
    rm_pauli_error_detail d;
    rm_pauli_string x = get_pauli(a), y = get_pauli(b);
    int32_t out = 0;
    CHECK(rm_pauli_commutes(&x, &y, &out, &d));
    return Rf_ScalarLogical(out != 0);
}
#define GATE1(name) static SEXP r_##name(SEXP s, SEXP q) { rm_pauli_error_detail d; rm_pauli_tableau t = get_tableau(s); \
    CHECK(rm_pauli_##name(&t, num(q), &d)); return put_tableau(&t); }
#define GATE2(name) static SEXP r_##name(SEXP s, SEXP a, SEXP b) { rm_pauli_error_detail d; rm_pauli_tableau t = get_tableau(s); \
    CHECK(rm_pauli_##name(&t, num(a), num(b), &d)); return put_tableau(&t); }
GATE1(apply_h) GATE1(apply_s) GATE1(apply_s_dag) GATE1(apply_x) GATE1(apply_y) GATE1(apply_z)
GATE1(apply_sqrt_x) GATE1(apply_sqrt_x_dag) GATE1(apply_sqrt_y) GATE1(apply_sqrt_y_dag)
GATE2(apply_cx) GATE2(apply_cy) GATE2(apply_cz) GATE2(apply_swap) GATE2(apply_iswap) GATE2(apply_iswap_dag)
GATE2(apply_sqrt_xx) GATE2(apply_sqrt_xx_dag) GATE2(apply_sqrt_yy) GATE2(apply_sqrt_yy_dag)
GATE2(apply_sqrt_zz) GATE2(apply_sqrt_zz_dag)

static SEXP r_tableau_identity(SEXP n) {
    rm_pauli_error_detail d;
    rm_pauli_tableau t = new_tableau(num(n));
    CHECK(rm_pauli_tableau_identity(&t, &d));
    return put_tableau(&t);
}
/* bits: an integer 2n by 2n matrix of 0 and 1; row r is n x bits, then n z bits. */
static SEXP r_is_symplectic(SEXP n_, SEXP m) {
    rm_pauli_error_detail d;
    size_t n = num(n_), c = clamp(n), w = (c + 63) / 64, len = 4 * c * w, r, q;
    uint64_t *bits = words(len);
    int32_t out = 0;
    if (n == c)
        for (r = 0; r < 2 * n; r++)
            for (q = 0; q < n; q++) {
                if (INTEGER(m)[r + 2 * n * q]) bits[2 * w * r + q / 64] |= (uint64_t)1 << (q % 64);
                if (INTEGER(m)[r + 2 * n * (n + q)]) bits[2 * w * r + w + q / 64] |= (uint64_t)1 << (q % 64);
            }
    CHECK(rm_pauli_is_symplectic(n, bits, len, &out, &d));
    return Rf_ScalarLogical(out != 0);
}
static SEXP r_tableau_row(SEXP s, SEXP r) {
    rm_pauli_error_detail d;
    rm_pauli_tableau t = get_tableau(s);
    rm_pauli_string out = new_pauli(t.n);
    CHECK(rm_pauli_tableau_row(&t, num(r), &out, &d));
    return put_pauli(&out);
}
static SEXP r_apply_gate(SEXP s, SEXP k, SEXP a, SEXP b) {
    rm_pauli_error_detail d;
    rm_pauli_tableau t = get_tableau(s);
    size_t m;
    rm_pauli_gate *g = get_gates(k, a, b, &m);
    CHECK(rm_pauli_apply_gate(&t, g, &d));
    return put_tableau(&t);
}
static SEXP r_apply_circuit(SEXP s, SEXP k, SEXP a, SEXP b) {
    rm_pauli_error_detail d;
    rm_pauli_tableau t = get_tableau(s);
    size_t m;
    rm_pauli_gate *g = get_gates(k, a, b, &m);
    CHECK(rm_pauli_apply_circuit(&t, g, m, &d));
    return put_tableau(&t);
}
static SEXP r_conjugate(SEXP s, SEXP ps) {
    rm_pauli_error_detail d;
    rm_pauli_tableau t = get_tableau(s);
    rm_pauli_string p = get_pauli(ps), out = new_pauli(p.n);
    CHECK(rm_pauli_conjugate(&t, &p, &out, &d));
    return put_pauli(&out);
}
static SEXP r_conjugate_inverse(SEXP s, SEXP ps) {
    rm_pauli_error_detail d;
    rm_pauli_tableau t = get_tableau(s);
    rm_pauli_string p = get_pauli(ps), out = new_pauli(p.n);
    size_t len = 2 * ((t.n + 63) / 64);
    CHECK(rm_pauli_conjugate_inverse(&t, &p, &out, words(len), len, &d));
    return put_pauli(&out);
}
static SEXP r_compose(SEXP a, SEXP b) {
    rm_pauli_error_detail d;
    rm_pauli_tableau x = get_tableau(a), y = get_tableau(b), out = new_tableau(x.n);
    CHECK(rm_pauli_compose(&x, &y, &out, &d));
    return put_tableau(&out);
}
static SEXP r_inverse(SEXP a) {
    rm_pauli_error_detail d;
    rm_pauli_tableau x = get_tableau(a), out = new_tableau(x.n);
    CHECK(rm_pauli_inverse(&x, &out, &d));
    return put_tableau(&out);
}
/* R's generator; 16 bits from each of four draws. It does not unwind. */
static uint64_t rng(void *ctx) {
    uint64_t w = 0;
    int i;
    (void)ctx;
    for (i = 0; i < 4; i++) w = (w << 16) | ((uint64_t)(unif_rand() * 65536.0) & 0xffff);
    return w;
}
static SEXP r_random_clifford(SEXP n) {
    rm_pauli_error_detail d;
    rm_pauli_tableau t = new_tableau(num(n));
    int32_t rc;
    memset(&d, 0, sizeof d);
    GetRNGstate();
    rc = rm_pauli_random_clifford(&t, rng, NULL, &d);
    PutRNGstate();
    if (rc != 0) fail(rc, &d);
    return put_tableau(&t);
}
#define RANDOM_PAULI(name) static SEXP r_##name(SEXP n) { rm_pauli_error_detail d; rm_pauli_string p = new_pauli(num(n)); \
    int32_t rc; memset(&d, 0, sizeof d); GetRNGstate(); rc = rm_pauli_##name(&p, rng, NULL, &d); PutRNGstate(); \
    if (rc != 0) fail(rc, &d); return put_pauli(&p); }
RANDOM_PAULI(random_pauli) RANDOM_PAULI(random_pauli_nonidentity)

static SEXP r_synthesize(SEXP s) {
    rm_pauli_error_detail d;
    rm_pauli_tableau t = get_tableau(s), work = new_tableau(t.n);
    size_t cap = 0, count = 0;
    rm_pauli_gate *g;
    CHECK(rm_pauli_synthesis_bound(t.n, &cap, &d));
    g = (rm_pauli_gate *)R_alloc(cap, sizeof *g);
    CHECK(rm_pauli_synthesize(&t, &work, g, cap, &count, &d));
    return put_gates(g, count);
}
static SEXP r_parse_pauli(SEXP s) { rm_pauli_string p = get_pauli(s); return put_pauli(&p); }
static SEXP r_parse_pauli_reversed(SEXP s) { rm_pauli_string p = parsed(s, rm_pauli_parse_pauli_reversed); return put_pauli(&p); }
static SEXP r_parse_pauli_sparse(SEXP s, SEXP n) {
    rm_pauli_error_detail d;
    const char *text = str(s);
    rm_pauli_string p = new_pauli(num(n));
    CHECK(rm_pauli_parse_pauli_sparse(text, strlen(text), p.n, &p, (clamp(p.n) + 63) / 64, &d));
    return put_pauli(&p);
}
static SEXP r_write_pauli_sparse(SEXP s) { rm_pauli_string p = get_pauli(s); return written(&p, rm_pauli_write_pauli_sparse, 8 * p.n + 16); }
static SEXP r_write_pauli_reversed(SEXP s) { rm_pauli_string p = get_pauli(s); return written(&p, rm_pauli_write_pauli_reversed, p.n + 3); }
static SEXP r_parse_tableau(SEXP s) { rm_pauli_tableau t = get_tableau(s); return put_tableau(&t); }
static SEXP r_invert_circuit(SEXP n, SEXP k, SEXP a, SEXP b) {
    rm_pauli_error_detail d;
    size_t m;
    rm_pauli_gate *g = get_gates(k, a, b, &m), *out = (rm_pauli_gate *)R_alloc(m ? m : 1, sizeof *out);
    CHECK(rm_pauli_invert_circuit(num(n), g, m, out, m, &d));
    return put_gates(out, m);
}
static SEXP r_cancel_inverse_pairs(SEXP n, SEXP k, SEXP a, SEXP b) {
    rm_pauli_error_detail d;
    size_t m, count = 0;
    rm_pauli_gate *g = get_gates(k, a, b, &m);
    CHECK(rm_pauli_cancel_inverse_pairs(num(n), g, m, &count, &d));
    return put_gates(g, count);
}
#define PROPAGATE(name) static SEXP r_##name(SEXP k, SEXP a, SEXP b, SEXP s) { rm_pauli_error_detail d; size_t m; \
    rm_pauli_gate *g = get_gates(k, a, b, &m); rm_pauli_string p = get_pauli(s); \
    CHECK(rm_pauli_##name(g, m, &p, &d)); return put_pauli(&p); }
PROPAGATE(propagate_pauli) PROPAGATE(propagate_pauli_back)

static SEXP r_pauli_to_z_circuit(SEXP s) {
    rm_pauli_error_detail d;
    rm_pauli_string p = get_pauli(s);
    size_t cap = 0, count = 0, target = 0;
    rm_pauli_gate *g;
    SEXP out, gates;
    CHECK(rm_pauli_pauli_to_z_bound(p.n, &cap, &d));
    g = (rm_pauli_gate *)R_alloc(cap ? cap : 1, sizeof *g);
    CHECK(rm_pauli_pauli_to_z_circuit(&p, g, cap, &count, &target, &d));
    out = PROTECT(Rf_allocVector(VECSXP, 2));
    gates = put_gates(g, count);
    SET_VECTOR_ELT(out, 0, gates);
    SET_VECTOR_ELT(out, 1, Rf_ScalarInteger((int)target));
    UNPROTECT(1);
    return out;
}

/* A random bit is 0 or 1. */
static int32_t bit(SEXP s) {
    double v;
    if ((!Rf_isReal(s) && !Rf_isInteger(s) && !Rf_isLogical(s)) || Rf_length(s) != 1) Rf_error("expected 0 or 1");
    v = Rf_asReal(s);
    if (v != 0 && v != 1) Rf_error("expected 0 or 1");
    return (int32_t)v;
}
static uint64_t *state_work(size_t n) {
    rm_pauli_error_detail d;
    size_t len = 0;
    CHECK(rm_pauli_state_work_len(clamp(n), &len, &d));
    return words(len);
}
static SEXP put_measurement(const rm_pauli_tableau *t, int32_t outcome, int32_t random) {
    SEXP out = PROTECT(Rf_allocVector(VECSXP, 3));
    SET_VECTOR_ELT(out, 0, Rf_ScalarInteger(outcome != 0));
    SET_VECTOR_ELT(out, 1, Rf_ScalarLogical(random != 0));
    SET_VECTOR_ELT(out, 2, put_tableau(t));
    UNPROTECT(1);
    return out;
}
#define MEASURE_Z(name) static SEXP r_##name(SEXP s, SEXP q, SEXP rb) { rm_pauli_error_detail d; \
    rm_pauli_tableau t = get_tableau(s); int32_t o = 0, r = 0; uint64_t *w = state_work(t.n); size_t wl; \
    CHECK(rm_pauli_state_work_len(clamp(t.n), &wl, &d)); \
    CHECK(rm_pauli_##name(&t, num(q), bit(rb), w, wl, &o, &r, &d)); return put_measurement(&t, o, r); }
MEASURE_Z(measure_z) MEASURE_Z(reset_z)
static SEXP r_measure_pauli(SEXP s, SEXP ps, SEXP rb) {
    rm_pauli_error_detail d;
    rm_pauli_tableau t = get_tableau(s);
    rm_pauli_string p = get_pauli(ps);
    int32_t o = 0, r = 0;
    uint64_t *w = state_work(t.n);
    size_t wl;
    CHECK(rm_pauli_state_work_len(clamp(t.n), &wl, &d));
    CHECK(rm_pauli_measure_pauli(&t, &p, bit(rb), w, wl, &o, &r, &d));
    return put_measurement(&t, o, r);
}
static SEXP r_expectation(SEXP s, SEXP ps) {
    rm_pauli_error_detail d;
    rm_pauli_tableau t = get_tableau(s);
    rm_pauli_string p = get_pauli(ps);
    int32_t out = 0;
    uint64_t *w = state_work(t.n);
    size_t wl;
    CHECK(rm_pauli_state_work_len(clamp(t.n), &wl, &d));
    CHECK(rm_pauli_expectation(&t, &p, w, wl, &out, &d));
    return Rf_ScalarInteger(out);
}
static SEXP r_states_equal(SEXP a, SEXP b) {
    rm_pauli_error_detail d;
    rm_pauli_tableau x = get_tableau(a), y = get_tableau(b);
    int32_t out = 0;
    uint64_t *w = state_work(x.n);
    size_t wl;
    CHECK(rm_pauli_state_work_len(clamp(x.n), &wl, &d));
    CHECK(rm_pauli_states_equal(&x, &y, w, wl, &out, &d));
    return Rf_ScalarLogical(out != 0);
}
/* The n stabilizer rows of the canonical form, each as a signed Pauli string. */
static SEXP r_stabilizer_canonical_form(SEXP s) {
    rm_pauli_error_detail d;
    rm_pauli_tableau t = get_tableau(s);
    size_t c = clamp(t.n), w = (c + 63) / 64, rl = 0, i;
    uint64_t *rows, *signs;
    SEXP out;
    CHECK(rm_pauli_canonical_rows_len(c, &rl, &d));
    rows = words(rl);
    signs = words(w);
    CHECK(rm_pauli_stabilizer_canonical_form(&t, rows, rl, signs, w, &d));
    out = PROTECT(Rf_allocVector(STRSXP, (R_xlen_t)t.n));
    for (i = 0; i < t.n; i++) {
        rm_pauli_string p = {t.n, rows + i * 2 * w, rows + i * 2 * w + w, ((signs[i / 64] >> (i % 64)) & 1) ? 2u : 0u};
        SET_STRING_ELT(out, (R_xlen_t)i, STRING_ELT(put_pauli(&p), 0));
    }
    UNPROTECT(1);
    return out;
}
static SEXP r_error_kind(SEXP code) { return Rf_ScalarInteger(rm_pauli_error_kind(Rf_asInteger(code))); }
static SEXP r_error_kind_name(SEXP code) { return Rf_mkString(rm_pauli_error_kind_name(Rf_asInteger(code))); }
static SEXP r_version(void) { return Rf_mkString(rm_pauli_version()); }

#define E(name, args) {"r_" #name, (DL_FUNC)&r_##name, args}
static const R_CallMethodDef calls[] = {
    E(words, 1), E(tableau_bits_len, 1), E(tableau_signs_len, 1), E(synthesis_bound, 1), E(pauli_to_z_bound, 1),
    E(pauli_identity, 1), E(letter, 2), E(set_letter, 3), E(weight, 1), E(support, 1), E(product, 2),
    E(symplectic_inner_product, 2), E(commutes, 2),
    E(apply_h, 2), E(apply_s, 2), E(apply_s_dag, 2), E(apply_x, 2), E(apply_y, 2), E(apply_z, 2),
    E(apply_sqrt_x, 2), E(apply_sqrt_x_dag, 2), E(apply_sqrt_y, 2), E(apply_sqrt_y_dag, 2),
    E(apply_cx, 3), E(apply_cy, 3), E(apply_cz, 3), E(apply_swap, 3), E(apply_iswap, 3), E(apply_iswap_dag, 3),
    E(apply_sqrt_xx, 3), E(apply_sqrt_xx_dag, 3), E(apply_sqrt_yy, 3), E(apply_sqrt_yy_dag, 3),
    E(apply_sqrt_zz, 3), E(apply_sqrt_zz_dag, 3),
    E(tableau_identity, 1), E(is_symplectic, 2), E(tableau_row, 2), E(apply_gate, 4), E(apply_circuit, 4),
    E(conjugate, 2), E(conjugate_inverse, 2), E(compose, 2), E(inverse, 1),
    E(random_clifford, 1), E(random_pauli, 1), E(random_pauli_nonidentity, 1), E(synthesize, 1),
    E(parse_pauli, 1), E(parse_pauli_reversed, 1), E(parse_pauli_sparse, 2), E(write_pauli_sparse, 1),
    E(write_pauli_reversed, 1), E(parse_tableau, 1),
    E(invert_circuit, 4), E(cancel_inverse_pairs, 4), E(propagate_pauli, 4), E(propagate_pauli_back, 4),
    E(measure_z, 3), E(reset_z, 3), E(measure_pauli, 3), E(expectation, 2), E(states_equal, 2),
    E(stabilizer_canonical_form, 1), E(pauli_to_z_circuit, 1), E(error_kind, 1), E(error_kind_name, 1), E(version, 0),
    {NULL, NULL, 0}};

void R_init_ricemathpauli(DllInfo *dll) {
    R_registerRoutines(dll, NULL, calls, NULL, NULL);
    R_useDynamicSymbols(dll, FALSE);
}
