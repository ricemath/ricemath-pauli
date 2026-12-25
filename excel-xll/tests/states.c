/* Given the C library as reference, each element and state UDF must give its values, and an invalid input must give an Excel error.
 * These nine functions have no row in the fixture results, so this file is their replay test. */
#define ST_N 2U
#define ST_BITS 8U
#define ST_SIGNS 1U
#define ST_LEN (1U + ST_BITS + ST_SIGNS)
typedef struct { uint64_t bits[ST_BITS]; uint64_t signs[ST_SIGNS]; rm_pauli_tableau t; } st_state;
static void st_cells(XLOPER12 *cells, const uint64_t *words, size_t count) { for (size_t i = 0; i < count; ++i) { cells[i] = (XLOPER12){.val.num = (double)words[i], .xltype = xltypeNum}; } }
static XLOPER12 st_range(XLOPER12 *cells, size_t count) { return (XLOPER12){.val.array = {cells, 1, (int32_t)count}, .xltype = xltypeMulti}; }
/* Flatten a state to the range layout: n, bits, signs. */
static void st_flat(const st_state *s, uint64_t *out) { out[0] = ST_N; for (size_t i = 0; i < ST_BITS; ++i) { out[1 + i] = s->bits[i]; } for (size_t i = 0; i < ST_SIGNS; ++i) { out[1 + ST_BITS + i] = s->signs[i]; } }
static void st_make(st_state *s, int bell) { memset(s, 0, sizeof(*s)); s->t = (rm_pauli_tableau){ST_N, s->bits, s->signs};
    check(rm_pauli_zero_state(&s->t, NULL) == 0);
    if (bell != 0) { rm_pauli_gate g[2] = {{RM_PAULI_GATE_H, 0, 0}, {RM_PAULI_GATE_CX, 0, 1}}; check(rm_pauli_state_apply_circuit(&s->t, g, 2, NULL) == 0); } }
static int st_same(const XLOPER12 *r, const uint64_t *want, size_t count) { if (r == NULL || r->xltype != xltypeMulti || (size_t)r->val.array.rows * (size_t)r->val.array.columns != count) { return 0; }
    for (size_t i = 0; i < count; ++i) { const XLOPER12 *c = &r->val.array.lparray[i]; if (c->xltype != xltypeNum || c->val.num != (double)want[i]) { return 0; } } return 1; }
static int st_error(const XLOPER12 *r) { return r != NULL && r->xltype == xltypeErr && r->val.err == xlerrNum; }
static int st_number(const XLOPER12 *r, int32_t want) { return r != NULL && r->xltype == xltypeNum && r->val.num == (double)want; }
static void *st_fn(HMODULE dll, const char *name) { void *p = NULL; FARPROC raw = GetProcAddress(dll, name); memcpy(&p, (const void *)&raw, sizeof(p)); check(p != NULL); return p; }
static void st_measure(HMODULE dll, const char *name, int mode) { /* mode 0 measure_z, 1 measure_pauli, 2 reset_z */
    typedef XLOPER12 *(WINAPI *zfn)(XLOPER12 *, double, double); typedef XLOPER12 *(WINAPI *pfn)(XLOPER12 *, XLOPER12 *, double);
    for (int bit = 0; bit < 2; ++bit) {
        st_make(&(st_state){0}, 0);
        st_state s; st_make(&s, 1); uint64_t flat[ST_LEN]; st_flat(&s, flat); XLOPER12 cells[ST_LEN]; st_cells(cells, flat, ST_LEN); XLOPER12 range = st_range(cells, ST_LEN);
        uint64_t pw[4] = {ST_N, 0, 0, 2}; XLOPER12 pc[4]; st_cells(pc, pw, 4); XLOPER12 pr = st_range(pc, 4); rm_pauli_string p = {ST_N, &pw[2], &pw[3], 0};
        uint64_t work[8]; int32_t outcome = -1; int32_t random = -1; int32_t code;
        if (mode == 0) { code = rm_pauli_measure_z(&s.t, 0, bit, work, 8, &outcome, &random, NULL); }
        else if (mode == 1) { code = rm_pauli_measure_pauli(&s.t, &p, bit, work, 8, &outcome, &random, NULL); }
        else { code = rm_pauli_reset_z(&s.t, 0, bit, work, 8, &outcome, &random, NULL); }
        check(code == 0);
        const XLOPER12 *r = mode == 1 ? ((pfn)st_fn(dll, name))(&range, &pr, bit) : ((zfn)st_fn(dll, name))(&range, 0, bit);
        uint64_t want[3 + ST_LEN - 1]; want[0] = (uint64_t)outcome; want[1] = (uint64_t)random; st_flat(&s, &want[2]);
        check(st_same(r, want, 2 + ST_LEN));
        /* Invalid input: random bit 2 and a missing range. */
        check(st_error(mode == 1 ? ((pfn)st_fn(dll, name))(&range, &pr, 2) : ((zfn)st_fn(dll, name))(&range, 0, 2)));
        if (mode != 1) { check(st_error(((zfn)st_fn(dll, name))(&range, 9, 0))); }
        XLOPER12 none = {0}; check(st_error(mode == 1 ? ((pfn)st_fn(dll, name))(&none, &pr, 0) : ((zfn)st_fn(dll, name))(&none, 0, 0)));
    } }
static int states_check(HMODULE dll) {
    const unsigned before = failures;
    st_state bell; st_make(&bell, 1); st_state zero; st_make(&zero, 0);
    uint64_t fb[ST_LEN]; uint64_t fz[ST_LEN]; st_flat(&bell, fb); st_flat(&zero, fz);
    XLOPER12 bc[ST_LEN]; XLOPER12 zc[ST_LEN]; st_cells(bc, fb, ST_LEN); st_cells(zc, fz, ST_LEN); XLOPER12 br = st_range(bc, ST_LEN); XLOPER12 zr = st_range(zc, ST_LEN);
    typedef XLOPER12 *(WINAPI *f_ident)(double); typedef XLOPER12 *(WINAPI *f_row)(XLOPER12 *, double); typedef XLOPER12 *(WINAPI *f_letter)(XLOPER12 *, double, double);
    typedef XLOPER12 *(WINAPI *f_two)(XLOPER12 *, XLOPER12 *); typedef XLOPER12 *(WINAPI *f_one)(XLOPER12 *);
    /* tableau_identity */
    st_state id; memset(&id, 0, sizeof(id)); id.t = (rm_pauli_tableau){ST_N, id.bits, id.signs}; check(rm_pauli_tableau_identity(&id.t, NULL) == 0);
    uint64_t fi[ST_LEN]; st_flat(&id, fi); check(st_same(((f_ident)st_fn(dll, "xll_tableau_identity"))(ST_N), fi, ST_LEN));
    check(st_error(((f_ident)st_fn(dll, "xll_tableau_identity"))(-1))); check(st_error(((f_ident)st_fn(dll, "xll_tableau_identity"))(0)));
    /* tableau_row */
    for (size_t row = 0; row < 2 * ST_N; ++row) { uint64_t px[1] = {0}; uint64_t pz[1] = {0}; rm_pauli_string p = {ST_N, px, pz, 0};
        check(rm_pauli_tableau_row(&bell.t, row, &p, NULL) == 0); uint64_t want[4] = {ST_N, p.phase, px[0], pz[0]};
        check(st_same(((f_row)st_fn(dll, "xll_tableau_row"))(&br, (double)row), want, 4)); }
    check(st_error(((f_row)st_fn(dll, "xll_tableau_row"))(&br, 4))); check(st_error(((f_row)st_fn(dll, "xll_tableau_row"))(&br, -1)));
    /* set_letter */
    uint64_t pw[4] = {ST_N, 0, 0, 0}; XLOPER12 pc[4]; st_cells(pc, pw, 4); XLOPER12 pr = st_range(pc, 4);
    uint64_t sx[1] = {0}; uint64_t sz[1] = {0}; rm_pauli_string sp = {ST_N, sx, sz, 0}; check(rm_pauli_set_letter(&sp, 1, RM_PAULI_LETTER_Y, NULL) == 0);
    uint64_t want_letter[4] = {ST_N, sp.phase, sx[0], sz[0]}; check(st_same(((f_letter)st_fn(dll, "xll_set_letter"))(&pr, 1, RM_PAULI_LETTER_Y), want_letter, 4));
    check(st_error(((f_letter)st_fn(dll, "xll_set_letter"))(&pr, 2, 1))); check(st_error(((f_letter)st_fn(dll, "xll_set_letter"))(&pr, 0, 4)));
    /* measure_z, reset_z, measure_pauli */
    st_measure(dll, "xll_measure_z", 0); st_measure(dll, "xll_measure_pauli", 1); st_measure(dll, "xll_reset_z", 2);
    /* expectation: XX, ZZ and ZI on the Bell state */
    const uint64_t probes[3][4] = {{ST_N, 0, 3, 0}, {ST_N, 0, 0, 3}, {ST_N, 0, 0, 1}};
    for (unsigned k = 0; k < 3; ++k) { XLOPER12 c[4]; st_cells(c, probes[k], 4); XLOPER12 r = st_range(c, 4); uint64_t x = probes[k][2]; uint64_t z = probes[k][3];
        rm_pauli_string p = {ST_N, &x, &z, 0}; uint64_t work[8]; int32_t want = 99; check(rm_pauli_expectation(&bell.t, &p, work, 8, &want, NULL) == 0);
        check(st_number(((f_two)st_fn(dll, "xll_expectation"))(&br, &r), want)); }
    check(st_number(((f_two)st_fn(dll, "xll_expectation"))(&br, &pr), 1));
    XLOPER12 wrong = st_range(pc, 3); check(st_error(((f_two)st_fn(dll, "xll_expectation"))(&br, &wrong)));
    /* stabilizer_canonical_form */
    uint64_t rows[4] = {0}; uint64_t signs[1] = {0}; check(rm_pauli_stabilizer_canonical_form(&bell.t, rows, 4, signs, 1, NULL) == 0);
    uint64_t canon[5] = {rows[0], rows[1], rows[2], rows[3], signs[0]}; check(st_same(((f_one)st_fn(dll, "xll_stabilizer_canonical_form"))(&br), canon, 5));
    check(st_error(((f_one)st_fn(dll, "xll_stabilizer_canonical_form"))(&wrong)));
    /* states_equal */
    check(st_number(((f_two)st_fn(dll, "xll_states_equal"))(&br, &br), 1)); check(st_number(((f_two)st_fn(dll, "xll_states_equal"))(&br, &zr), 0));
    check(st_error(((f_two)st_fn(dll, "xll_states_equal"))(&br, &wrong)));
    return failures == before ? 0 : 1; }
