/* Given native f64 rows, replay registered UDFs through their exported pointers. */
static const char *const functions[] = {"words","tableau_bits_len","tableau_signs_len","synthesis_bound","identity","letter","set_letter","weight","support","product","symplectic_inner_product","commutes","apply_h","apply_s","apply_s_dag","apply_x","apply_y","apply_z","apply_cx","apply_cz","apply_swap","tableau_identity","is_symplectic","tableau_row","apply_gate","apply_circuit","conjugate","compose","inverse","random_clifford","synthesize","parse_pauli","write_pauli","parse_tableau","write_tableau","apply_sqrt_x","apply_sqrt_x_dag","apply_sqrt_y","apply_sqrt_y_dag","conjugate_inverse","random_pauli","random_pauli_nonidentity","apply_cy","apply_iswap","apply_iswap_dag","apply_sqrt_xx","invert_circuit","cancel_inverse_pairs","propagate_pauli","propagate_pauli_back","pauli_to_z_bound","pauli_to_z_circuit","parse_pauli_sparse","write_pauli_sparse","parse_pauli_reversed","write_pauli_reversed","apply_sqrt_xx_dag","apply_sqrt_yy","apply_sqrt_yy_dag","apply_sqrt_zz","apply_sqrt_zz_dag"};
static double inputs[100000], expected_bits[100000];
static XLOPER12 replay_cells[2100000], ranges[8];
static XCHAR replay_digits[100000][21], replay_text[65536];
static size_t cursor, used, range_count, input_count;
static double next_number(void) { if (cursor >= input_count) { ++failures; return 0; } return inputs[cursor++]; }
static XLOPER12 *slice(size_t count, size_t numeric) {
    XLOPER12 *v = &ranges[range_count++]; size_t start = used;
    if (count > input_count - cursor || count > 2100000 - used) { ++failures; count = 0; }
    for (size_t i = 0; i < count; ++i) {
        XLOPER12 *cell = &replay_cells[used]; double value = next_number();
        *cell = (XLOPER12){.val.num = value, .xltype = xltypeNum};
        if (i >= numeric) {
            uint64_t bits = 0; memcpy(&bits, &value, sizeof(bits)); char decimal[24];
            (void)snprintf(decimal, sizeof(decimal), "%llu", (unsigned long long)bits); size_t n = strlen(decimal);
            replay_digits[used][0] = (XCHAR)n; for (size_t j = 0; j < n; ++j) { replay_digits[used][j + 1] = (unsigned char)decimal[j]; }
            *cell = (XLOPER12){.val.str = replay_digits[used], .xltype = xltypeStr};
        } ++used;
    }
    *v = (XLOPER12){.val.array = {replay_cells + start, 1, (int32_t)count}, .xltype = xltypeMulti}; return v; }
static XLOPER12 *replay_pauli(void) {
    size_t n = cursor < input_count ? (size_t)inputs[cursor] : 0; return slice(2 + 2 * ((n + 63) / 64), 2); }
static XLOPER12 *replay_table(void) {
    size_t n = cursor < input_count ? (size_t)inputs[cursor] : 0; return slice(1 + 4 * n * ((n + 63) / 64) + (2 * n + 63) / 64, 1); }
static XLOPER12 *replay_gates(int counted) {
    size_t count = counted != 0 ? (size_t)next_number() : 1; return slice(3 * count, 3 * count); }
static XLOPER12 *replay_string(void) {
    size_t len = (size_t)next_number(); if (len > 65535 || len > input_count - cursor) { ++failures; len = 0; }
    replay_text[0] = (XCHAR)len; for (size_t i = 0; i < len; ++i) { replay_text[i + 1] = (XCHAR)next_number(); }
    XLOPER12 *v = &ranges[range_count++]; *v = (XLOPER12){.val.str = replay_text, .xltype = xltypeStr}; return v; }
static XLOPER12 *blank_words(size_t count) {
    size_t start = used; if (count > 2100000 - used) { ++failures; count = 0; }
    for (size_t i = 0; i < count; ++i) { replay_cells[used++] = (XLOPER12){.xltype = xltypeNum}; }
    XLOPER12 *v = &ranges[range_count++]; *v = (XLOPER12){.val.array = {replay_cells + start, 1, (int32_t)count}, .xltype = xltypeMulti}; return v; }
static XLOPER12 *replay_words(HMODULE dll) { typedef XLOPER12 *(WINAPI *fn)(double); fn call; FARPROC raw = GetProcAddress(dll,"xll_words"); memcpy((void *)&call,(const void *)&raw,sizeof(call)); if (call == NULL) { return NULL; } double n = next_number(); return call(n); }
static XLOPER12 *replay_weight(HMODULE dll) { typedef XLOPER12 *(WINAPI *fn)(XLOPER12 *); fn call; FARPROC raw = GetProcAddress(dll,"xll_weight"); memcpy((void *)&call,(const void *)&raw,sizeof(call)); if (call == NULL) { return NULL; } XLOPER12 *p = replay_pauli(); return call(p); }
static XLOPER12 *replay_support(HMODULE dll) { typedef XLOPER12 *(WINAPI *fn)(XLOPER12 *); fn call; FARPROC raw = GetProcAddress(dll,"xll_support"); memcpy((void *)&call,(const void *)&raw,sizeof(call)); if (call == NULL) { return NULL; } XLOPER12 *p = replay_pauli(); return call(p); }
static XLOPER12 *replay_product(HMODULE dll) { typedef XLOPER12 *(WINAPI *fn)(XLOPER12 *, XLOPER12 *, XLOPER12 *); fn call; FARPROC raw = GetProcAddress(dll,"xll_product"); memcpy((void *)&call,(const void *)&raw,sizeof(call)); if (call == NULL) { return NULL; } XLOPER12 *a = replay_pauli(); XLOPER12 *b = replay_pauli(); return call(a,b,b); }
static XLOPER12 *replay_tableau_bits_len(HMODULE dll) { typedef XLOPER12 *(WINAPI *fn)(double); fn call; FARPROC raw = GetProcAddress(dll,"xll_tableau_bits_len"); memcpy((void *)&call,(const void *)&raw,sizeof(call)); if (call == NULL) { return NULL; } double n = next_number(); return call(n); }
static XLOPER12 *replay_tableau_signs_len(HMODULE dll) { typedef XLOPER12 *(WINAPI *fn)(double); fn call; FARPROC raw = GetProcAddress(dll,"xll_tableau_signs_len"); memcpy((void *)&call,(const void *)&raw,sizeof(call)); if (call == NULL) { return NULL; } double n = next_number(); return call(n); }
static XLOPER12 *replay_synthesis_bound(HMODULE dll) { typedef XLOPER12 *(WINAPI *fn)(double); fn call; FARPROC raw = GetProcAddress(dll,"xll_synthesis_bound"); memcpy((void *)&call,(const void *)&raw,sizeof(call)); if (call == NULL) { return NULL; } double n = next_number(); return call(n); }
static XLOPER12 *replay_pauli_to_z_bound(HMODULE dll) { typedef XLOPER12 *(WINAPI *fn)(double); fn call; FARPROC raw = GetProcAddress(dll,"xll_pauli_to_z_bound"); memcpy((void *)&call,(const void *)&raw,sizeof(call)); if (call == NULL) { return NULL; } double n = next_number(); return call(n); }
static XLOPER12 *replay_symplectic_inner_product(HMODULE dll) { typedef XLOPER12 *(WINAPI *fn)(XLOPER12 *, XLOPER12 *); fn call; FARPROC raw = GetProcAddress(dll,"xll_symplectic_inner_product"); memcpy((void *)&call,(const void *)&raw,sizeof(call)); if (call == NULL) { return NULL; } XLOPER12 *a = replay_pauli(); XLOPER12 *b = replay_pauli(); return call(a,b); }
static XLOPER12 *replay_commutes(HMODULE dll) { typedef XLOPER12 *(WINAPI *fn)(XLOPER12 *, XLOPER12 *); fn call; FARPROC raw = GetProcAddress(dll,"xll_commutes"); memcpy((void *)&call,(const void *)&raw,sizeof(call)); if (call == NULL) { return NULL; } XLOPER12 *a = replay_pauli(); XLOPER12 *b = replay_pauli(); return call(a,b); }
static XLOPER12 *replay_is_symplectic(HMODULE dll) { typedef XLOPER12 *(WINAPI *fn)(double, XLOPER12 *); fn call; FARPROC raw = GetProcAddress(dll,"xll_is_symplectic"); memcpy((void *)&call,(const void *)&raw,sizeof(call)); if (call == NULL) { return NULL; } double n = next_number(); XLOPER12 *b = slice(input_count - cursor, 0); return call(n,b); }
static XLOPER12 *replay_conjugate(HMODULE dll) { typedef XLOPER12 *(WINAPI *fn)(XLOPER12 *, XLOPER12 *, XLOPER12 *); fn call; FARPROC raw = GetProcAddress(dll,"xll_conjugate"); memcpy((void *)&call,(const void *)&raw,sizeof(call)); if (call == NULL) { return NULL; } XLOPER12 *a = replay_table(); XLOPER12 *b = replay_pauli(); return call(a,b,b); }
static XLOPER12 *replay_compose(HMODULE dll) { typedef XLOPER12 *(WINAPI *fn)(XLOPER12 *, XLOPER12 *, XLOPER12 *); fn call; FARPROC raw = GetProcAddress(dll,"xll_compose"); memcpy((void *)&call,(const void *)&raw,sizeof(call)); if (call == NULL) { return NULL; } XLOPER12 *a = replay_table(); XLOPER12 *b = replay_table(); return call(a,b,a); }
static XLOPER12 *replay_inverse(HMODULE dll) { typedef XLOPER12 *(WINAPI *fn)(XLOPER12 *, XLOPER12 *); fn call; FARPROC raw = GetProcAddress(dll,"xll_inverse"); memcpy((void *)&call,(const void *)&raw,sizeof(call)); if (call == NULL) { return NULL; } XLOPER12 *t = replay_table(); return call(t,t); }
static XLOPER12 *replay_conjugate_inverse(HMODULE dll) { typedef XLOPER12 *(WINAPI *fn)(XLOPER12 *, XLOPER12 *, XLOPER12 *, XLOPER12 *); fn call; FARPROC raw = GetProcAddress(dll,"xll_conjugate_inverse"); memcpy((void *)&call,(const void *)&raw,sizeof(call)); if (call == NULL) { return NULL; } XLOPER12 *t = replay_table(); XLOPER12 *p = replay_pauli(); XLOPER12 *w = blank_words(2 * (((size_t)inputs[0] + 63) / 64)); return call(t,p,p,w); }
static XLOPER12 *replay_apply_h(HMODULE dll) { typedef XLOPER12 *(WINAPI *fn)(XLOPER12 *, double); fn call; FARPROC raw = GetProcAddress(dll,"xll_apply_h"); memcpy((void *)&call,(const void *)&raw,sizeof(call)); if (call == NULL) { return NULL; } XLOPER12 *t = replay_table(); double q = next_number(); return call(t,q); }
static XLOPER12 *replay_apply_s(HMODULE dll) { typedef XLOPER12 *(WINAPI *fn)(XLOPER12 *, double); fn call; FARPROC raw = GetProcAddress(dll,"xll_apply_s"); memcpy((void *)&call,(const void *)&raw,sizeof(call)); if (call == NULL) { return NULL; } XLOPER12 *t = replay_table(); double q = next_number(); return call(t,q); }
static XLOPER12 *replay_apply_s_dag(HMODULE dll) { typedef XLOPER12 *(WINAPI *fn)(XLOPER12 *, double); fn call; FARPROC raw = GetProcAddress(dll,"xll_apply_s_dag"); memcpy((void *)&call,(const void *)&raw,sizeof(call)); if (call == NULL) { return NULL; } XLOPER12 *t = replay_table(); double q = next_number(); return call(t,q); }
static XLOPER12 *replay_apply_x(HMODULE dll) { typedef XLOPER12 *(WINAPI *fn)(XLOPER12 *, double); fn call; FARPROC raw = GetProcAddress(dll,"xll_apply_x"); memcpy((void *)&call,(const void *)&raw,sizeof(call)); if (call == NULL) { return NULL; } XLOPER12 *t = replay_table(); double q = next_number(); return call(t,q); }
static XLOPER12 *replay_apply_y(HMODULE dll) { typedef XLOPER12 *(WINAPI *fn)(XLOPER12 *, double); fn call; FARPROC raw = GetProcAddress(dll,"xll_apply_y"); memcpy((void *)&call,(const void *)&raw,sizeof(call)); if (call == NULL) { return NULL; } XLOPER12 *t = replay_table(); double q = next_number(); return call(t,q); }
static XLOPER12 *replay_apply_z(HMODULE dll) { typedef XLOPER12 *(WINAPI *fn)(XLOPER12 *, double); fn call; FARPROC raw = GetProcAddress(dll,"xll_apply_z"); memcpy((void *)&call,(const void *)&raw,sizeof(call)); if (call == NULL) { return NULL; } XLOPER12 *t = replay_table(); double q = next_number(); return call(t,q); }
static XLOPER12 *replay_apply_sqrt_x(HMODULE dll) { typedef XLOPER12 *(WINAPI *fn)(XLOPER12 *, double); fn call; FARPROC raw = GetProcAddress(dll,"xll_apply_sqrt_x"); memcpy((void *)&call,(const void *)&raw,sizeof(call)); if (call == NULL) { return NULL; } XLOPER12 *t = replay_table(); double q = next_number(); return call(t,q); }
static XLOPER12 *replay_apply_sqrt_x_dag(HMODULE dll) { typedef XLOPER12 *(WINAPI *fn)(XLOPER12 *, double); fn call; FARPROC raw = GetProcAddress(dll,"xll_apply_sqrt_x_dag"); memcpy((void *)&call,(const void *)&raw,sizeof(call)); if (call == NULL) { return NULL; } XLOPER12 *t = replay_table(); double q = next_number(); return call(t,q); }
static XLOPER12 *replay_apply_sqrt_y(HMODULE dll) { typedef XLOPER12 *(WINAPI *fn)(XLOPER12 *, double); fn call; FARPROC raw = GetProcAddress(dll,"xll_apply_sqrt_y"); memcpy((void *)&call,(const void *)&raw,sizeof(call)); if (call == NULL) { return NULL; } XLOPER12 *t = replay_table(); double q = next_number(); return call(t,q); }
static XLOPER12 *replay_apply_sqrt_y_dag(HMODULE dll) { typedef XLOPER12 *(WINAPI *fn)(XLOPER12 *, double); fn call; FARPROC raw = GetProcAddress(dll,"xll_apply_sqrt_y_dag"); memcpy((void *)&call,(const void *)&raw,sizeof(call)); if (call == NULL) { return NULL; } XLOPER12 *t = replay_table(); double q = next_number(); return call(t,q); }
static XLOPER12 *replay_apply_cx(HMODULE dll) { typedef XLOPER12 *(WINAPI *fn)(XLOPER12 *, double, double); fn call; FARPROC raw = GetProcAddress(dll,"xll_apply_cx"); memcpy((void *)&call,(const void *)&raw,sizeof(call)); if (call == NULL) { return NULL; } XLOPER12 *t = replay_table(); double a = next_number(); double b = next_number(); return call(t,a,b); }
static XLOPER12 *replay_apply_cz(HMODULE dll) { typedef XLOPER12 *(WINAPI *fn)(XLOPER12 *, double, double); fn call; FARPROC raw = GetProcAddress(dll,"xll_apply_cz"); memcpy((void *)&call,(const void *)&raw,sizeof(call)); if (call == NULL) { return NULL; } XLOPER12 *t = replay_table(); double a = next_number(); double b = next_number(); return call(t,a,b); }
static XLOPER12 *replay_apply_swap(HMODULE dll) { typedef XLOPER12 *(WINAPI *fn)(XLOPER12 *, double, double); fn call; FARPROC raw = GetProcAddress(dll,"xll_apply_swap"); memcpy((void *)&call,(const void *)&raw,sizeof(call)); if (call == NULL) { return NULL; } XLOPER12 *t = replay_table(); double a = next_number(); double b = next_number(); return call(t,a,b); }
static XLOPER12 *replay_apply_cy(HMODULE dll) { typedef XLOPER12 *(WINAPI *fn)(XLOPER12 *, double, double); fn call; FARPROC raw = GetProcAddress(dll,"xll_apply_cy"); memcpy((void *)&call,(const void *)&raw,sizeof(call)); if (call == NULL) { return NULL; } XLOPER12 *t = replay_table(); double a = next_number(); double b = next_number(); return call(t,a,b); }
static XLOPER12 *replay_apply_iswap(HMODULE dll) { typedef XLOPER12 *(WINAPI *fn)(XLOPER12 *, double, double); fn call; FARPROC raw = GetProcAddress(dll,"xll_apply_iswap"); memcpy((void *)&call,(const void *)&raw,sizeof(call)); if (call == NULL) { return NULL; } XLOPER12 *t = replay_table(); double a = next_number(); double b = next_number(); return call(t,a,b); }
static XLOPER12 *replay_apply_iswap_dag(HMODULE dll) { typedef XLOPER12 *(WINAPI *fn)(XLOPER12 *, double, double); fn call; FARPROC raw = GetProcAddress(dll,"xll_apply_iswap_dag"); memcpy((void *)&call,(const void *)&raw,sizeof(call)); if (call == NULL) { return NULL; } XLOPER12 *t = replay_table(); double a = next_number(); double b = next_number(); return call(t,a,b); }
static XLOPER12 *replay_apply_sqrt_xx(HMODULE dll) { typedef XLOPER12 *(WINAPI *fn)(XLOPER12 *, double, double); fn call; FARPROC raw = GetProcAddress(dll,"xll_apply_sqrt_xx"); memcpy((void *)&call,(const void *)&raw,sizeof(call)); if (call == NULL) { return NULL; } XLOPER12 *t = replay_table(); double a = next_number(); double b = next_number(); return call(t,a,b); }
static XLOPER12 *replay_apply_sqrt_xx_dag(HMODULE dll) { typedef XLOPER12 *(WINAPI *fn)(XLOPER12 *, double, double); fn call; FARPROC raw = GetProcAddress(dll,"xll_apply_sqrt_xx_dag"); memcpy((void *)&call,(const void *)&raw,sizeof(call)); if (call == NULL) { return NULL; } XLOPER12 *t = replay_table(); double a = next_number(); double b = next_number(); return call(t,a,b); }
static XLOPER12 *replay_apply_sqrt_yy(HMODULE dll) { typedef XLOPER12 *(WINAPI *fn)(XLOPER12 *, double, double); fn call; FARPROC raw = GetProcAddress(dll,"xll_apply_sqrt_yy"); memcpy((void *)&call,(const void *)&raw,sizeof(call)); if (call == NULL) { return NULL; } XLOPER12 *t = replay_table(); double a = next_number(); double b = next_number(); return call(t,a,b); }
static XLOPER12 *replay_apply_sqrt_yy_dag(HMODULE dll) { typedef XLOPER12 *(WINAPI *fn)(XLOPER12 *, double, double); fn call; FARPROC raw = GetProcAddress(dll,"xll_apply_sqrt_yy_dag"); memcpy((void *)&call,(const void *)&raw,sizeof(call)); if (call == NULL) { return NULL; } XLOPER12 *t = replay_table(); double a = next_number(); double b = next_number(); return call(t,a,b); }
static XLOPER12 *replay_apply_sqrt_zz(HMODULE dll) { typedef XLOPER12 *(WINAPI *fn)(XLOPER12 *, double, double); fn call; FARPROC raw = GetProcAddress(dll,"xll_apply_sqrt_zz"); memcpy((void *)&call,(const void *)&raw,sizeof(call)); if (call == NULL) { return NULL; } XLOPER12 *t = replay_table(); double a = next_number(); double b = next_number(); return call(t,a,b); }
static XLOPER12 *replay_apply_sqrt_zz_dag(HMODULE dll) { typedef XLOPER12 *(WINAPI *fn)(XLOPER12 *, double, double); fn call; FARPROC raw = GetProcAddress(dll,"xll_apply_sqrt_zz_dag"); memcpy((void *)&call,(const void *)&raw,sizeof(call)); if (call == NULL) { return NULL; } XLOPER12 *t = replay_table(); double a = next_number(); double b = next_number(); return call(t,a,b); }
static XLOPER12 *replay_parse_pauli(HMODULE dll) { typedef XLOPER12 *(WINAPI *fn)(XLOPER12 *,XLOPER12 *,XLOPER12 *); fn call; FARPROC raw = GetProcAddress(dll,"xll_parse_pauli"); memcpy((void *)&call,(const void *)&raw,sizeof(call)); if (call == NULL) { return NULL; } XLOPER12 *v = replay_string(); size_t w = (size_t)next_number(); XLOPER12 *x = blank_words(w); XLOPER12 *z = blank_words(w); return call(v,x,z); }
static XLOPER12 *replay_parse_pauli_reversed(HMODULE dll) { typedef XLOPER12 *(WINAPI *fn)(XLOPER12 *,XLOPER12 *,XLOPER12 *); fn call; FARPROC raw = GetProcAddress(dll,"xll_parse_pauli_reversed"); memcpy((void *)&call,(const void *)&raw,sizeof(call)); if (call == NULL) { return NULL; } XLOPER12 *v = replay_string(); size_t w = (size_t)next_number(); XLOPER12 *x = blank_words(w); XLOPER12 *z = blank_words(w); return call(v,x,z); }
static XLOPER12 *replay_parse_pauli_sparse(HMODULE dll) { typedef XLOPER12 *(WINAPI *fn)(XLOPER12 *,double,XLOPER12 *,XLOPER12 *); fn call; FARPROC raw = GetProcAddress(dll,"xll_parse_pauli_sparse"); memcpy((void *)&call,(const void *)&raw,sizeof(call)); if (call == NULL) { return NULL; } XLOPER12 *v = replay_string(); double n = next_number(); size_t w = (size_t)next_number(); XLOPER12 *x = blank_words(w); XLOPER12 *z = blank_words(w); return call(v,n,x,z); }
static XLOPER12 *replay_parse_tableau(HMODULE dll) { typedef XLOPER12 *(WINAPI *fn)(XLOPER12 *,XLOPER12 *,XLOPER12 *); fn call; FARPROC raw = GetProcAddress(dll,"xll_parse_tableau"); memcpy((void *)&call,(const void *)&raw,sizeof(call)); if (call == NULL) { return NULL; } XLOPER12 *v = replay_string(); size_t b = (size_t)next_number(); size_t z = (size_t)next_number(); XLOPER12 *bits = blank_words(b); XLOPER12 *signs = blank_words(z); return call(v,bits,signs); }
static XLOPER12 *replay_write_pauli(HMODULE dll) { typedef XLOPER12 *(WINAPI *fn)(XLOPER12 *, double); fn call; FARPROC raw = GetProcAddress(dll,"xll_write_pauli"); memcpy((void *)&call,(const void *)&raw,sizeof(call)); if (call == NULL) { return NULL; } XLOPER12 *v = replay_pauli(); return call(v,600000); }
static XLOPER12 *replay_write_pauli_sparse(HMODULE dll) { typedef XLOPER12 *(WINAPI *fn)(XLOPER12 *, double); fn call; FARPROC raw = GetProcAddress(dll,"xll_write_pauli_sparse"); memcpy((void *)&call,(const void *)&raw,sizeof(call)); if (call == NULL) { return NULL; } XLOPER12 *v = replay_pauli(); return call(v,600000); }
static XLOPER12 *replay_write_pauli_reversed(HMODULE dll) { typedef XLOPER12 *(WINAPI *fn)(XLOPER12 *, double); fn call; FARPROC raw = GetProcAddress(dll,"xll_write_pauli_reversed"); memcpy((void *)&call,(const void *)&raw,sizeof(call)); if (call == NULL) { return NULL; } XLOPER12 *v = replay_pauli(); return call(v,600000); }
static XLOPER12 *replay_write_tableau(HMODULE dll) { typedef XLOPER12 *(WINAPI *fn)(XLOPER12 *, double); fn call; FARPROC raw = GetProcAddress(dll,"xll_write_tableau"); memcpy((void *)&call,(const void *)&raw,sizeof(call)); if (call == NULL) { return NULL; } XLOPER12 *v = replay_table(); return call(v,600000); }
static XLOPER12 *replay_apply_gate(HMODULE dll) { typedef XLOPER12 *(WINAPI *fn)(XLOPER12 *, XLOPER12 *); fn call; FARPROC raw = GetProcAddress(dll,"xll_apply_gate"); memcpy((void *)&call,(const void *)&raw,sizeof(call)); if (call == NULL) { return NULL; } XLOPER12 *a = replay_table(); XLOPER12 *b = replay_gates(0); return call(a,b); }
static XLOPER12 *replay_apply_circuit(HMODULE dll) { typedef XLOPER12 *(WINAPI *fn)(XLOPER12 *, XLOPER12 *); fn call; FARPROC raw = GetProcAddress(dll,"xll_apply_circuit"); memcpy((void *)&call,(const void *)&raw,sizeof(call)); if (call == NULL) { return NULL; } XLOPER12 *a = replay_table(); XLOPER12 *b = replay_gates(1); return call(a,b); }
static XLOPER12 *replay_propagate_pauli(HMODULE dll) { typedef XLOPER12 *(WINAPI *fn)(XLOPER12 *, XLOPER12 *); fn call; FARPROC raw = GetProcAddress(dll,"xll_propagate_pauli"); memcpy((void *)&call,(const void *)&raw,sizeof(call)); if (call == NULL) { return NULL; } XLOPER12 *a = replay_gates(1); XLOPER12 *b = replay_pauli(); return call(a,b); }
static XLOPER12 *replay_propagate_pauli_back(HMODULE dll) { typedef XLOPER12 *(WINAPI *fn)(XLOPER12 *, XLOPER12 *); fn call; FARPROC raw = GetProcAddress(dll,"xll_propagate_pauli_back"); memcpy((void *)&call,(const void *)&raw,sizeof(call)); if (call == NULL) { return NULL; } XLOPER12 *a = replay_gates(1); XLOPER12 *b = replay_pauli(); return call(a,b); }
static XLOPER12 *replay_invert_circuit(HMODULE dll) { typedef XLOPER12 *(WINAPI *fn)(double, XLOPER12 *, XLOPER12 *); fn call; FARPROC raw = GetProcAddress(dll,"xll_invert_circuit"); memcpy((void *)&call,(const void *)&raw,sizeof(call)); if (call == NULL) { return NULL; } double n = next_number(); XLOPER12 *g = replay_gates(1); return call(n,g,g); }
static XLOPER12 *replay_cancel_inverse_pairs(HMODULE dll) { typedef XLOPER12 *(WINAPI *fn)(double, XLOPER12 *); fn call; FARPROC raw = GetProcAddress(dll,"xll_cancel_inverse_pairs"); memcpy((void *)&call,(const void *)&raw,sizeof(call)); if (call == NULL) { return NULL; } double n = next_number(); XLOPER12 *g = replay_gates(1); return call(n,g); }
static XLOPER12 *replay_synthesize(HMODULE dll) { typedef XLOPER12 *(WINAPI *fn)(XLOPER12 *, XLOPER12 *, double); fn call; FARPROC raw = GetProcAddress(dll,"xll_synthesize"); memcpy((void *)&call,(const void *)&raw,sizeof(call)); if (call == NULL) { return NULL; } XLOPER12 *t = replay_table(); size_t bound = 0; (void)rm_pauli_synthesis_bound((size_t)inputs[0], &bound, NULL); XLOPER12 *g = blank_words(3 * bound); return call(t,t,g); }
static XLOPER12 *replay_pauli_to_z_circuit(HMODULE dll) { typedef XLOPER12 *(WINAPI *fn)(XLOPER12 *, double); fn call; FARPROC raw = GetProcAddress(dll,"xll_pauli_to_z_circuit"); memcpy((void *)&call,(const void *)&raw,sizeof(call)); if (call == NULL) { return NULL; } XLOPER12 *p = replay_pauli(); size_t bound = 0; (void)rm_pauli_pauli_to_z_bound((size_t)inputs[0], &bound, NULL); XLOPER12 *g = blank_words(3 * bound); return call(p,g); }
static XLOPER12 *invoke(HMODULE dll, unsigned index) {
    static XLOPER12 *(*const calls[])(HMODULE) = {
#define UDF(name, id, shape, help) replay_##name,
#include "udf_list.h"
#undef UDF
    }; cursor = 0; used = 0; range_count = 0; return calls[index](dll); }
static size_t decode(const char *field, double *values) {
    size_t count = 0; if (*field == '-' && field[1] == '\0') { return 0; }
    while (*field != '\0' && count < 100000) {
        char *end = NULL; uint64_t word_bits = strtoull(field, &end, 16);
        if (end - field != 16 || (*end != ',' && *end != '\0')) { ++failures; return 0; }
        memcpy(&values[count++], &word_bits, sizeof(word_bits)); field = *end == ',' ? end + 1 : end;
    } return count; }
static int cell_equal(const XLOPER12 *v, double expected, int is_word) {
    uint64_t want = 0; uint64_t got = 0; memcpy(&want,&expected,sizeof(want));
    if (is_word == 0) { if (v->xltype != xltypeNum) { return 0; } memcpy(&got,&v->val.num,sizeof(got)); }
    else if (v->xltype == xltypeNum) { got = (uint64_t)v->val.num; }
    else if (v->xltype == xltypeStr) { char decimal[24]; size_t n = v->val.str[0]; if (n > 20) { return 0; } for (size_t j = 0; j < n; ++j) { decimal[j] = (char)v->val.str[j + 1]; } decimal[n] = '\0'; got = strtoull(decimal,NULL,10); }
    else { return 0; } return want == got; }
static int result_equal(const XLOPER12 *r, size_t count, size_t word_start) {
    if (r == NULL) { return 0; }
    if (r->xltype == xltypeStr) { if (r->val.str[0] != count) { return 0; } for (size_t i = 0; i < count; ++i) { if ((double)r->val.str[i + 1] != expected_bits[i]) { return 0; } } return 1; }
    if (count == 0) { return r->xltype == xltypeErr && r->val.err == xlerrNum; }
    const XLOPER12 *v = r;
    if (r->xltype == xltypeMulti) { if ((size_t)r->val.array.rows * (size_t)r->val.array.columns != count) { return 0; } v = r->val.array.lparray; }
    else if (count != 1) { return 0; }
    for (size_t i = 0; i < count; ++i) { if (!cell_equal(&v[i],expected_bits[i],i >= word_start)) { return 0; } } return 1; }
static size_t word_offset(unsigned f) {
    if (f == 9 || f == 26 || f == 31 || f == 39 || f == 48 || f == 49 || f == 52 || f == 54) { return 2; }
    if ((f >= 12 && f <= 20) || f == 24 || f == 25 || f == 27 || f == 28 || f == 33 || (f >= 35 && f <= 38) || (f >= 42 && f <= 45) || f >= 56) { return 1; } return SIZE_MAX; }
static unsigned successes[udf_count], rows, replayed, skipped, differences;
static unsigned udf_index(unsigned f) { unsigned i = 0; while (i < udf_count && strcmp(names[i] + 4,functions[f]) != 0) { ++i; } return i; }
static void replay_row(HMODULE dll, char *line) {
    char *fields[8]; fields[0] = line; unsigned columns = 1;
    for (char *v = line; *v != '\0'; ++v) { if (*v == '\t' && columns < 8) { *v = '\0'; fields[columns++] = v + 1; } }
    if (columns != 8 || strcmp(fields[0],"R") != 0) { ++differences; return; }
    ++rows; unsigned f = (unsigned)strtoul(fields[2],NULL,10); if (f >= sizeof(functions)/sizeof(functions[0])) { ++differences; return; }
    unsigned index = udf_index(f); if (index == udf_count) { ++skipped; return; }
    input_count = decode(fields[4],inputs); size_t count = decode(fields[5],expected_bits); int status = (int)strtol(fields[6],NULL,10);
    const XLOPER12 *r = invoke(dll,index); int ok = 0;
    if (status == 0) { ok = result_equal(r,count,word_offset(f)); successes[index] += (unsigned)(ok != 0); }
    else { int mapped = (status & 255) == RM_PAULI_INVALID_INPUT || status == 100 ? xlerrNum : xlerrValue; ok = r != NULL && r->xltype == xltypeErr && r->val.err == mapped; }
    ++replayed; if (ok == 0 && ++differences <= 10) { (void)fprintf(stderr,"Replay difference %s: %s, status %d, type %u\n",fields[3],functions[f],status,r == NULL ? 0U : r->xltype); } }
static void coverage(void) {
    for (unsigned f = 0; f < sizeof(functions)/sizeof(functions[0]); ++f) {
        if (f == 4 || f == 5 || f == 6 || f == 21 || f == 23 || f == 29 || f == 40 || f == 41) { continue; }
        unsigned i = udf_index(f); if (i == udf_count || successes[i] == 0) { ++differences; (void)fprintf(stderr,"Missing UDF or valid replay: rm_pauli_%s\n",functions[f]); }
    } }
static int replay(HMODULE dll, const char *path) {
    FILE *file = fopen(path,"rb"); if (file == NULL) { (void)fprintf(stderr,"Missing results file: %s\n",path); return 1; }
    static char line[4000000]; unsigned end_count = 0; int ended = 0;
    while (fgets(line,sizeof(line),file) != NULL) {
        if (ended != 0) { ++differences; break; }
        if (strncmp(line,"END ",4) == 0) { end_count = (unsigned)strtoul(line + 4,NULL,10); ended = 1; } else { replay_row(dll,line); }
    }
    if (ferror(file) != 0) { ++differences; } (void)fclose(file); coverage();
    (void)printf("XLL replay: %u lines, %u replayed, %u unregistered, %u differences\n",rows,replayed,skipped,differences);
    return differences != 0 || ended == 0 || rows != end_count ? 1 : 0; }
