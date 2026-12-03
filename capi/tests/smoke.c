#include "ricemath_pauli.h"
#include <stdio.h>
#include <string.h>
#include <stddef.h>
#include <stdint.h>

static unsigned checks; static unsigned failures;
static void check(int ok, const char *name) {
    ++checks;
    if (!ok) { (void)printf("FAIL: %s\n", name); ++failures; }
}
#define CHECK(expr) check((expr), #expr)
static void pauli_text(const rm_pauli_string *p, const char *want) {
    char buf[32] = {0}; size_t len = 99;
    CHECK(rm_pauli_write_pauli(p, buf, sizeof buf, &len, NULL) == 0);
    CHECK(strcmp(buf, want) == 0 && len == strlen(want));
}
static void tableau_text(const rm_pauli_tableau *t, const char *want) {
    char buf[32] = {0}; size_t len = 99;
    CHECK(rm_pauli_write_tableau(t, buf, sizeof buf, &len, NULL) == 0);
    CHECK(strcmp(buf, want) == 0 && len == strlen(want));
}
static uint64_t random_word(void *ctx) {
    uint64_t *state = ctx;
    *state ^= *state << 13; *state ^= *state >> 7; *state ^= *state << 17;
    return *state;
}
static void layouts_and_sizes(void) {
    size_t out = 99;
#if SIZE_MAX == UINT64_MAX
    CHECK(sizeof(rm_pauli_string) == 32 && offsetof(rm_pauli_string, n) == 0);
    CHECK(offsetof(rm_pauli_string, x) == 8 && offsetof(rm_pauli_string, z) == 16);
    CHECK(offsetof(rm_pauli_string, phase) == 24 && sizeof(((rm_pauli_string *)0)->phase) == 4);
    CHECK(sizeof(rm_pauli_tableau) == 24 && offsetof(rm_pauli_tableau, n) == 0);
    CHECK(offsetof(rm_pauli_tableau, bits) == 8 && offsetof(rm_pauli_tableau, signs) == 16);
    CHECK(sizeof(rm_pauli_gate) == 24 && offsetof(rm_pauli_gate, kind) == 0);
    CHECK(offsetof(rm_pauli_gate, a) == 8 && offsetof(rm_pauli_gate, b) == 16);
#endif
    CHECK(rm_pauli_words(64, &out, NULL) == 0 && out == 1);
    CHECK(rm_pauli_words(65, &out, NULL) == 0 && out == 2);
    CHECK(rm_pauli_tableau_bits_len(1, &out, NULL) == 0 && out == 4);
    CHECK(rm_pauli_tableau_signs_len(1, &out, NULL) == 0 && out == 1);
    CHECK(rm_pauli_synthesis_bound(1, &out, NULL) == 0 && out == 6);
    CHECK(rm_pauli_tableau_bits_len(0, &out, NULL) == 257 && out == 6);
}
static void strings(void) {
    uint64_t ax[1] = {0}; uint64_t az[1] = {0}; uint64_t bx[1] = {0}; uint64_t bz[1] = {0}; uint64_t ox[1] = {0}; uint64_t oz[1] = {0};
    rm_pauli_string a = {4, ax, az, 0}; rm_pauli_string b = {1, bx, bz, 0}; rm_pauli_string out = {1, ox, oz, 0};
    size_t count = 99; size_t support[3] = {99, 99, 99}; int32_t letter = 99; uint8_t inner = 99;
    char buf[2] = {0};
    CHECK(rm_pauli_parse_pauli("+iXYZI", 6, &a, 1, NULL) == 0 && a.n == 4 && a.phase == 1);
    CHECK(rm_pauli_weight(&a, &count, NULL) == 0 && count == 3);
    CHECK(rm_pauli_support(&a, support, 3, &count, NULL) == 0 && count == 3);
    CHECK(support[0] == 0 && support[1] == 1 && support[2] == 2);
    CHECK(rm_pauli_letter(&a, 1, &letter, NULL) == 0 && letter == RM_PAULI_LETTER_Y);
    pauli_text(&a, "+iXYZI");
    CHECK(rm_pauli_parse_pauli("+X", 2, &a, 1, NULL) == 0);
    CHECK(rm_pauli_parse_pauli("+Z", 2, &b, 1, NULL) == 0);
    CHECK(rm_pauli_product(&a, &b, &out, NULL) == 0); pauli_text(&out, "-iY");
    CHECK(rm_pauli_commutes(&a, &b, &letter, NULL) == 0 && letter == 0);
    CHECK(rm_pauli_symplectic_inner_product(&a, &b, &inner, NULL) == 0 && inner == 1);
    CHECK(rm_pauli_write_pauli(&out, buf, sizeof buf, &count, NULL) == 5);
    CHECK(rm_pauli_parse_pauli("+XY", 3, &b, 1, NULL) == 0);
    CHECK(rm_pauli_product(&a, &b, &out, NULL) == 514);
    CHECK(rm_pauli_parse_pauli("+", 1, &b, 1, NULL) == 4);
    CHECK(rm_pauli_identity(&out, NULL) == 0); pauli_text(&out, "+I");
    CHECK(rm_pauli_set_letter(&out, 0, RM_PAULI_LETTER_X, NULL) == 0); pauli_text(&out, "+X");
}
static void more_calls(rm_pauli_tableau *t, const rm_pauli_string *p, rm_pauli_string *po) {
    uint64_t work[2] = {0}; uint64_t seed = 7; size_t weight = 99;
    CHECK(rm_pauli_tableau_identity(t, NULL) == 0);
    CHECK(rm_pauli_apply_sqrt_x(t, 0, NULL) == 0 && rm_pauli_apply_sqrt_x_dag(t, 0, NULL) == 0);
    CHECK(rm_pauli_apply_sqrt_y(t, 0, NULL) == 0 && rm_pauli_apply_sqrt_y_dag(t, 0, NULL) == 0);
    tableau_text(t, "+X,+Z");
    CHECK(rm_pauli_apply_sqrt_x(t, 1, NULL) == 513 && rm_pauli_apply_sqrt_y_dag(t, 1, NULL) == 513);
    CHECK(rm_pauli_conjugate_inverse(t, p, po, work, 2, NULL) == 0); pauli_text(po, "+X");
    CHECK(rm_pauli_conjugate_inverse(t, p, po, work, 1, NULL) == 5);
    CHECK(rm_pauli_random_pauli(po, random_word, &seed, NULL) == 0);
    CHECK(rm_pauli_random_pauli(po, NULL, NULL, NULL) == 518);
    CHECK(rm_pauli_random_pauli_nonidentity(po, random_word, &seed, NULL) == 0);
    CHECK(rm_pauli_weight(po, &weight, NULL) == 0 && weight == 1);
    CHECK(rm_pauli_random_pauli_nonidentity(po, NULL, NULL, NULL) == 518);
}
static void tableaux(void) {
    uint64_t bits[4] = {0}; uint64_t signs[1] = {0}; uint64_t ob[4] = {0}; uint64_t os[1] = {0}; uint64_t wb[4] = {0}; uint64_t ws[1] = {0};
    uint64_t px[1] = {1}; uint64_t pz[1] = {0}; uint64_t ox[1] = {0}; uint64_t oz[1] = {0}; uint64_t rb[8] = {0}; uint64_t rs[1] = {0}; uint64_t seed = 1;
    rm_pauli_tableau t = {1, bits, signs}; rm_pauli_tableau out = {1, ob, os}; rm_pauli_tableau work = {1, wb, ws}; rm_pauli_tableau random = {2, rb, rs};
    rm_pauli_string p = {1, px, pz, 0}; rm_pauli_string po = {1, ox, oz, 0};
    rm_pauli_gate circuit[2] = {{RM_PAULI_GATE_H, 0, 0}, {RM_PAULI_GATE_S, 0, 0}}; rm_pauli_gate gates[6];
    size_t count = 99; int32_t valid = 99;
    CHECK(rm_pauli_tableau_identity(&t, NULL) == 0); tableau_text(&t, "+X,+Z");
    CHECK(rm_pauli_apply_h(&t, 0, NULL) == 0); tableau_text(&t, "+Z,+X");
    CHECK(rm_pauli_tableau_identity(&t, NULL) == 0);
    CHECK(rm_pauli_apply_circuit(&t, circuit, 2, NULL) == 0); tableau_text(&t, "+Z,+Y");
    CHECK(rm_pauli_parse_tableau("+Z,+X", 5, &t, 4, 1, NULL) == 0);
    CHECK(rm_pauli_inverse(&t, &out, NULL) == 0); tableau_text(&out, "+Z,+X");
    CHECK(rm_pauli_compose(&t, &t, &out, NULL) == 0); tableau_text(&out, "+X,+Z");
    CHECK(rm_pauli_conjugate(&t, &p, &po, NULL) == 0); pauli_text(&po, "+Z");
    CHECK(rm_pauli_tableau_row(&t, 1, &po, NULL) == 0); pauli_text(&po, "+X");
    CHECK(rm_pauli_synthesize(&t, &work, gates, 6, &count, NULL) == 0 && count >= 1 && count <= 6);
    if (count <= 6) {
        CHECK(rm_pauli_tableau_identity(&out, NULL) == 0);
        CHECK(rm_pauli_apply_circuit(&out, gates, count, NULL) == 0); tableau_text(&out, "+Z,+X");
    }
    CHECK(rm_pauli_random_clifford(&random, random_word, &seed, NULL) == 0);
    CHECK(rm_pauli_is_symplectic(2, rb, 8, &valid, NULL) == 0 && valid == 1);
    CHECK(rm_pauli_apply_cx(&random, 0, 1, NULL) == 0);
    CHECK(rm_pauli_apply_h(&t, 1, NULL) == 513);
    CHECK(strcmp(rm_pauli_error_kind_name(513), "invalid_input") == 0);
    CHECK(rm_pauli_apply_cx(&t, 0, 0, NULL) == 1);
    CHECK(rm_pauli_apply_h(NULL, 0, NULL) == 262);
    CHECK(rm_pauli_random_clifford(&random, NULL, NULL, NULL) == 518);
    CHECK(rm_pauli_parse_tableau("+X,+X", 5, &t, 4, 1, NULL) == 3);
    more_calls(&t, &p, &po);
}
static void details(void) {
    uint64_t ax[1] = {0}; uint64_t az[1] = {0}; uint64_t bx[1] = {0}; uint64_t bz[1] = {0}; uint64_t ox[1] = {0}; uint64_t oz[1] = {0};
    rm_pauli_string a = {2, ax, az, 0}; rm_pauli_string b = {3, bx, bz, 0}; rm_pauli_string out = {2, ox, oz, 0};
    rm_pauli_error_detail d; rm_pauli_error_detail zero; int32_t letter = 99; size_t count = 99;
    (void)memset(&zero, 0, sizeof zero);
    CHECK(sizeof(rm_pauli_error_detail) == 208 && offsetof(rm_pauli_error_detail, code) == 0);
    CHECK(offsetof(rm_pauli_error_detail, set) == 4 && offsetof(rm_pauli_error_detail, expected) == 8);
    CHECK(offsetof(rm_pauli_error_detail, found) == 16 && offsetof(rm_pauli_error_detail, index) == 24);
    CHECK(offsetof(rm_pauli_error_detail, expected_value) == 32 && offsetof(rm_pauli_error_detail, found_value) == 40);
    CHECK(offsetof(rm_pauli_error_detail, field) == 48 && offsetof(rm_pauli_error_detail, reason) == 80);
    CHECK(rm_pauli_parse_pauli("+iXYZI", 6, &a, 1, NULL) == 0);
    (void)memset(&d, 0x5A, sizeof d);
    CHECK(rm_pauli_letter(&a, 4, &letter, &d) == 513 && strcmp(d.field, "q") == 0 && d.set == 0);
    CHECK(strcmp(d.reason, "the qubit index must be less than the number of qubits") == 0);
    CHECK(rm_pauli_letter(&a, 4, &letter, NULL) == 513);
    CHECK(rm_pauli_parse_pauli("+XY", 3, &a, 1, NULL) == 0 && rm_pauli_parse_pauli("+XYZ", 4, &b, 1, NULL) == 0);
    CHECK(rm_pauli_product(&a, &b, &out, &d) == 514 && strcmp(d.field, "b") == 0);
    CHECK(d.set == (RM_PAULI_DETAIL_EXPECTED | RM_PAULI_DETAIL_FOUND) && d.expected == 2 && d.found == 3);
    CHECK(rm_pauli_parse_pauli("+x", 2, &a, 1, &d) == 4 && d.set == RM_PAULI_DETAIL_INDEX && d.index == 1);
    (void)memset(&d, 0x5A, sizeof d);
    CHECK(rm_pauli_weight(&a, &count, &d) == 0 && memcmp((const unsigned char *)&d, (const unsigned char *)&zero, sizeof d) == 0);
}
static void more(void) {
    uint64_t bits[8] = {0}; uint64_t signs[1] = {0}; rm_pauli_tableau t = {2, bits, signs};
    rm_pauli_gate cx = {RM_PAULI_GATE_CX, 0, 1}; int32_t code;
    static const char *const names[9] = {"ok", "invalid_input", "size_mismatch", "not_symplectic", "parse",
        "buffer_too_small", "null_pointer", "panic", "unknown_error"};
    for (code = 0; code <= 8; ++code) {
        CHECK(strcmp(rm_pauli_error_kind_name(code), names[code]) == 0);
    }
    CHECK(strcmp(rm_pauli_error_kind_name(99), "unknown") == 0);
    CHECK(rm_pauli_version()[0] != '\0');
    CHECK(rm_pauli_tableau_identity(&t, NULL) == 0);
    CHECK(rm_pauli_apply_s(&t, 0, NULL) == 0 && rm_pauli_apply_s_dag(&t, 0, NULL) == 0);
    CHECK(rm_pauli_apply_x(&t, 0, NULL) == 0 && rm_pauli_apply_y(&t, 0, NULL) == 0 && rm_pauli_apply_z(&t, 0, NULL) == 0);
    CHECK(rm_pauli_apply_cz(&t, 0, 1, NULL) == 0 && rm_pauli_apply_swap(&t, 0, 1, NULL) == 0);
    CHECK(rm_pauli_apply_gate(&t, &cx, NULL) == 0);
    CHECK(rm_pauli_apply_cy(&t, 0, 1, NULL) == 0 && rm_pauli_apply_iswap(&t, 0, 1, NULL) == 0 && rm_pauli_apply_iswap_dag(&t, 0, 1, NULL) == 0);
    CHECK(rm_pauli_apply_sqrt_xx(&t, 0, 1, NULL) == 0 && rm_pauli_apply_sqrt_xx_dag(&t, 0, 1, NULL) == 0);
    CHECK(rm_pauli_apply_sqrt_yy(&t, 0, 1, NULL) == 0 && rm_pauli_apply_sqrt_yy_dag(&t, 0, 1, NULL) == 0);
    CHECK(rm_pauli_apply_sqrt_zz(&t, 0, 1, NULL) == 0 && rm_pauli_apply_sqrt_zz_dag(&t, 0, 1, NULL) == 0);
    CHECK(rm_pauli_apply_cy(&t, 0, 0, NULL) != 0);
    { size_t bound = 99; CHECK(rm_pauli_pauli_to_z_bound(2, &bound, NULL) == 0 && bound == 6); }
}
static void part2(void) {
    uint64_t x[1] = {0}; uint64_t z[1] = {0}; rm_pauli_string p = {2, x, z, 0};
    rm_pauli_gate gates[6] = {{RM_PAULI_GATE_H, 0, 0}, {RM_PAULI_GATE_S, 1, 0}}; rm_pauli_gate out[2];
    char buf[32]; size_t len = 99; size_t count = 99; size_t target = 99; rm_pauli_error_detail d;
    CHECK(rm_pauli_parse_pauli_sparse("-Y0*X1", 6, 2, &p, 1, &d) == 0);
    CHECK(rm_pauli_write_pauli_sparse(&p, buf, sizeof buf, &len, &d) == 0 && strcmp(buf, "-Y0*X1") == 0);
    CHECK(rm_pauli_write_pauli_reversed(&p, buf, sizeof buf, &len, &d) == 0 && strcmp(buf, "-XY") == 0);
    CHECK(rm_pauli_parse_pauli_reversed("-XY", 3, &p, 1, &d) == 0 && x[0] == 3 && z[0] == 1);
    CHECK(rm_pauli_invert_circuit(2, gates, 2, out, 2, &d) == 0 && out[0].kind == RM_PAULI_GATE_S_DAG);
    CHECK(rm_pauli_propagate_pauli(gates, 2, &p, &d) == 0);
    CHECK(rm_pauli_propagate_pauli_back(gates, 2, &p, &d) == 0 && x[0] == 3 && z[0] == 1 && p.phase == 2);
    CHECK(rm_pauli_cancel_inverse_pairs(2, gates, 2, &count, &d) == 0 && count == 2);
    CHECK(rm_pauli_pauli_to_z_circuit(&p, gates, 6, &count, &target, &d) == 0 && target == 0 && count == 5);
    CHECK(rm_pauli_parse_pauli_reversed(NULL, 0, &p, 1, &d) == 262 && d.code == 262);
    CHECK(rm_pauli_propagate_pauli(NULL, 0, &p, &d) == 262 && d.code == 262);
    CHECK(rm_pauli_invert_circuit(2, gates, 2, out, 1, &d) == 1026 && d.expected == 2 && d.found == 1);
    out[1].a = 2; count = 99;
    CHECK(rm_pauli_cancel_inverse_pairs(2, out, 2, &count, &d) == 1 && count == 99 && out[1].a == 2);
    CHECK(rm_pauli_pauli_to_z_circuit(&p, gates, 0, &count, &target, &d) == 5 && d.expected == 6);
}
int main(void) {
    layouts_and_sizes(); strings(); tableaux(); details(); more(); part2();
    (void)printf("%u checks\n", checks);
    return failures == 0 ? 0 : 1;
}
