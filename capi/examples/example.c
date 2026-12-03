/* Example of docs/c-api.md: the Bell circuit on 2 qubits, with fixed-size caller storage. */
#include <stdio.h>
#include <stdint.h>
#include "ricemath_pauli.h"

static void show(const char *label, const rm_pauli_string *p) {
    char text[64];
    size_t len = 0;
    int32_t c = rm_pauli_write_pauli(p, text, sizeof text, &len, NULL);
    printf("%s %d %s\n", label, (int)c, text);
}

int main(void) {
    uint64_t bits[8];
    uint64_t signs[1];
    uint64_t x[3][1];
    uint64_t z[3][1];
    uint64_t wb[8];
    uint64_t ws[1];
    rm_pauli_tableau t = {2, bits, signs};
    rm_pauli_tableau w = {2, wb, ws};
    rm_pauli_string p = {2, x[0], z[0], 0};
    rm_pauli_string q = {2, x[1], z[1], 0};
    rm_pauli_string r = {2, x[2], z[2], 0};
    rm_pauli_gate g[16];
    rm_pauli_error_detail d;
    char text[64];
    size_t nb = 0;
    size_t ns = 0;
    size_t len = 0;
    size_t cnt = 0;
    size_t i;
    int32_t c;
    int32_t cm = 0;
    (void)rm_pauli_tableau_bits_len(2, &nb, NULL); (void)rm_pauli_tableau_signs_len(2, &ns, NULL);
    printf("lengths %zu %zu\n", nb, ns);
    (void)rm_pauli_tableau_identity(&t, NULL); (void)rm_pauli_apply_h(&t, 0, NULL); (void)rm_pauli_apply_cx(&t, 0, 1, NULL);
    (void)rm_pauli_write_tableau(&t, text, sizeof text, &len, NULL); printf("tableau\n%s\n", text);
    (void)rm_pauli_parse_pauli("+XX", 3, &p, 1, NULL); (void)rm_pauli_conjugate(&t, &p, &r, NULL); show("conjugate", &r);
    (void)rm_pauli_parse_pauli("+XY", 3, &p, 1, NULL); (void)rm_pauli_parse_pauli("-iZZ", 4, &q, 1, NULL);
    (void)rm_pauli_product(&p, &q, &r, NULL); show("product", &r);
    (void)rm_pauli_commutes(&p, &q, &cm, NULL); printf("commutes %d\n", (int)cm);
    c = rm_pauli_synthesize(&t, &w, g, 16, &cnt, NULL);
    printf("gates %zu code %d\n", cnt, (int)c);
    for (i = 0; i < cnt; i++) {
        printf("%d %zu %zu\n", (int)g[i].kind, g[i].a, g[i].b);
    }
    c = rm_pauli_apply_h(&t, 2, &d);
    printf("code %d kind %d position %d name %s field %s\n", (int)c, (int)rm_pauli_error_kind(c), (int)(c >> 8),
           rm_pauli_error_kind_name(c), d.field);
    return 0;
}
