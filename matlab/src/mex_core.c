/* Stateless MEX gateway. Copyright (c) 2026 Kevin J. Rice */
#include <mex.h>
#include <math.h>
#include <stdio.h>
#include <string.h>
#include "ricemath_pauli.h"

typedef enum { B_SIZE, B_KIND, B_NAME, B_VERSION, B_FORM } binding_kind;
typedef struct {
    const char *name;
    binding_kind kind;
    int32_t (*call)(size_t, size_t *, rm_pauli_error_detail *);
} binding;
#include "ricemath_pauli_mex_table.h"

static void invalid(const char *reason)
{
    mexErrMsgIdAndTxt("ricemath:pauli:invalid_input", "%s", reason);
}

static const binding *lookup(const char *name)
{
    for (size_t i = 0; i < sizeof(bindings) / sizeof(bindings[0]); ++i) {
        if (strcmp(name, bindings[i].name) == 0) {
            return &bindings[i];
        }
    }
    invalid("unknown function name");
    return NULL;
}

static mxArray *functions(void)
{
    const size_t count = sizeof(bindings) / sizeof(bindings[0]);
    mxArray *result = mxCreateCellMatrix(1, (mwSize)count);
    for (size_t i = 0; i < count; ++i) {
        mxSetCell(result, (mwIndex)i, mxCreateString(bindings[i].name));
    }
    return result;
}

static void checked(int32_t code, const rm_pauli_error_detail *detail,
                    rm_pauli_error_detail *fault) {
    if (code != 0 && fault->code == 0) { *fault = *detail; }
}
static mxArray *error_detail(const rm_pauli_error_detail *fault) {
    if (fault->code == 0) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
    const char *names[] = {"status", "kind_name", "field", "reason", "expected", "found",
                           "index", "expected_value", "found_value"};
    mxArray *out = mxCreateStructMatrix(1, 1, 4, names);
    mxSetField(out, 0, "status", mxCreateDoubleScalar((double)fault->code));
    mxSetField(out, 0, "kind_name", mxCreateString(rm_pauli_error_kind_name(fault->code)));
    mxSetField(out, 0, "field", mxCreateString(fault->field));
    mxSetField(out, 0, "reason", mxCreateString(fault->reason));
    const double values[] = {(double)fault->expected, (double)fault->found,
        (double)fault->index, fault->expected_value, fault->found_value};
    for (unsigned i = 0; i < 5; ++i) {
        if ((fault->set & (1u << i)) != 0) {
            mxAddField(out, names[i + 4]);
            mxSetField(out, 0, names[i + 4], mxCreateDoubleScalar(values[i]));
        }
    }
    return out;
}
static mxArray *evaluate(const binding *entry, const mxArray *input, rm_pauli_error_detail *fault)
{
    if (!mxIsDouble(input) || mxIsComplex(input) || mxIsSparse(input)) {
        invalid("input must be a full real double array");
    }
    const size_t count = mxGetNumberOfElements(input);
    const int text = entry->kind == B_NAME;
    mxArray *result = text ? mxCreateCellArray(mxGetNumberOfDimensions(input),
                                              mxGetDimensions(input)) :
        mxCreateNumericArray(mxGetNumberOfDimensions(input), mxGetDimensions(input),
                             mxDOUBLE_CLASS, mxREAL);
    for (size_t i = 0; i < count; ++i) {
        const double value = mxGetPr(input)[i];
        const double minimum = entry->kind == B_SIZE ? 0.0 : (double)INT32_MIN;
        const double maximum = entry->kind == B_SIZE ? fmin(9007199254740991.0, (double)SIZE_MAX) :
            (double)INT32_MAX;
        if (!isfinite(value) || value < minimum || value > maximum || floor(value) != value) {
            invalid("input must be an integer in the supported range");
        }
        if (entry->kind == B_SIZE) {
            size_t out = 0;
            rm_pauli_error_detail detail = {0};
            const int32_t code = entry->call((size_t)value, &out, &detail);
            checked(code, &detail, fault);
            if (code != 0) { break; }
            mxGetPr(result)[i] = (double)out;
        } else if (text) {
            mxSetCell(result, (mwIndex)i, mxCreateString(rm_pauli_error_kind_name((int32_t)value)));
        } else {
            mxGetPr(result)[i] = (double)rm_pauli_error_kind((int32_t)value);
        }
    }
    if (text && count == 1) {
        mxArray *scalar = mxDuplicateArray(mxGetCell(result, 0));
        mxDestroyArray(result);
        return scalar;
    }
    return result;
}

static double integer(const mxArray *value, double maximum) {
    if (value == NULL || !mxIsNumeric(value) || mxIsComplex(value) || mxIsSparse(value) ||
        mxGetNumberOfElements(value) != 1) { invalid("expected a real integer scalar"); }
    const double number = mxGetScalar(value);
    if (!isfinite(number) || number < 0 || number > maximum || floor(number) != number) {
        invalid("integer is outside the supported range");
    }
    return number;
}
static size_t qubits(const mxArray *value) {
    const size_t n = (size_t)integer(value, RM_PAULI_MAX_QUBITS);
    if (n == 0) { invalid("n must be positive"); }
    return n;
}
static size_t vector_len(const mxArray *value) {
    if (value == NULL || !mxIsNumeric(value) || mxIsComplex(value) || mxIsSparse(value) ||
        mxGetNumberOfDimensions(value) != 2 ||
        (mxGetNumberOfElements(value) != 0 && mxGetM(value) != 1 && mxGetN(value) != 1)) {
        invalid("expected a full real vector");
    }
    return mxGetNumberOfElements(value);
}
static mxArray *words(const mxArray *input, size_t count) {
    if (input != NULL && vector_len(input) != count) {
        mexErrMsgIdAndTxt("ricemath:pauli:size_mismatch", "incorrect word vector length");
    }
    mxArray *out = mxCreateNumericMatrix((mwSize)count, 1, mxUINT64_CLASS, mxREAL);
    uint64_t *data = mxGetData(out);
    if (input != NULL) {
        if (mxIsUint64(input)) { memcpy(data, mxGetData(input), count * sizeof(*data)); }
        else {
            if (!mxIsDouble(input)) { invalid("words must be uint64 or exact doubles"); }
            for (size_t i = 0; i < count; ++i) {
                const double value = mxGetPr(input)[i];
                if (!isfinite(value) || value < 0 || value > 9007199254740991.0 ||
                    floor(value) != value) { invalid("word must be an exact unsigned integer"); }
                data[i] = (uint64_t)value;
            }
        }
    }
    return out;
}
static const mxArray *field(const mxArray *input, const char *name) {
    if (!mxIsStruct(input) || mxGetNumberOfElements(input) != 1 ||
        mxGetField(input, 0, name) == NULL) { invalid("missing scalar struct field"); }
    return mxGetField(input, 0, name);
}
static mxArray *storage(const mxArray *input, size_t n, int tableau) {
    const char *names[] = {"n", tableau ? "bits" : "x", tableau ? "signs" : "z", "phase"};
    mxArray *out = mxCreateStructMatrix(1, 1, tableau ? 3 : 4, names);
    const size_t w = (n + 63) / 64;
    mxSetField(out, 0, "n", mxCreateDoubleScalar((double)n));
    for (int i = 1; i <= 2; ++i) {
        const size_t table_count = i == 1 ? 4 * n * w : (2 * n + 63) / 64;
        const size_t count = tableau ? table_count : w;
        mxSetField(out, 0, names[i], words(input == NULL ? NULL : field(input, names[i]), count));
    }
    if (!tableau) {
        const double phase = input == NULL ? 0 : integer(field(input, "phase"), 3);
        mxSetField(out, 0, "phase", mxCreateDoubleScalar(phase));
    }
    return out;
}
static rm_pauli_tableau tableau_view(const mxArray *value) {
    return (rm_pauli_tableau){qubits(field(value, "n")),
        mxGetData(field(value, "bits")), mxGetData(field(value, "signs"))};
}
static rm_pauli_string pauli_view(const mxArray *value) {
    return (rm_pauli_string){qubits(field(value, "n")), mxGetData(field(value, "x")),
        mxGetData(field(value, "z")), (uint32_t)integer(field(value, "phase"), 3)};
}
static rm_pauli_gate *gates_in(const mxArray *input, size_t *count) {
    const size_t len = vector_len(input);
    if (!mxIsDouble(input) || len % 3 != 0) { invalid("gates require double (kind,a,b) triples"); }
    *count = len / 3;
    rm_pauli_gate *gates = mxCalloc(*count + 1, sizeof(*gates));
    for (size_t i = 0; i < *count; ++i) {
        double parts[3];
        for (size_t j = 0; j < 3; ++j) {
            parts[j] = mxGetPr(input)[3 * i + j];
            if (!isfinite(parts[j]) || parts[j] < 0 || parts[j] > INT32_MAX ||
                floor(parts[j]) != parts[j]) { invalid("invalid gate integer"); }
        }
        gates[i] = (rm_pauli_gate){(int32_t)parts[0], (size_t)parts[1], (size_t)parts[2]};
    }
    return gates;
}
static mxArray *gates_out(const rm_pauli_gate *gates, size_t count) {
    mxArray *out = mxCreateDoubleMatrix((mwSize)(3 * count), 1, mxREAL);
    for (size_t i = 0; i < count; ++i) {
        mxGetPr(out)[3 * i] = (double)gates[i].kind;
        mxGetPr(out)[3 * i + 1] = (double)gates[i].a;
        mxGetPr(out)[3 * i + 2] = (double)gates[i].b;
    }
    return out;
}
typedef struct { mxArray *handle; int failed; } random_context;
static uint64_t random_word(void *opaque) {
    random_context *ctx = opaque;
    if (ctx->failed) { return 0; }
    mxArray *out = NULL;
    mxArray *failure = mexCallMATLABWithTrap(1, &out, 1, &ctx->handle, "feval");
    uint64_t word = 0;
    if (failure != NULL || out == NULL || !mxIsUint64(out) ||
        mxGetNumberOfElements(out) != 1 || mxIsComplex(out) || mxIsSparse(out)) {
        ctx->failed = 1;
    } else { word = *(const uint64_t *)mxGetData(out); }
    if (failure != NULL) { mxDestroyArray(failure); }
    if (out != NULL) { mxDestroyArray(out); }
    return word;
}
static mxArray *random_form(const char *name, const mxArray *n_arg, const mxArray *rng, rm_pauli_error_detail *fault) {
    const int is_tableau = strcmp(name, "random_clifford") == 0;
    mxArray *out = storage(NULL, qubits(n_arg), is_tableau);
    random_context ctx = {mxDuplicateArray(rng), 0};
    rm_pauli_error_detail detail = {0};
    int32_t code;
    if (is_tableau) {
        rm_pauli_tableau t = tableau_view(out);
        code = rm_pauli_random_clifford(&t, random_word, &ctx, &detail);
    } else {
        rm_pauli_string p = pauli_view(out);
        code = strcmp(name, "random_pauli") == 0 ?
            rm_pauli_random_pauli(&p, random_word, &ctx, &detail) :
            rm_pauli_random_pauli_nonidentity(&p, random_word, &ctx, &detail);
        *mxGetPr(mxGetField(out, 0, "phase")) = (double)p.phase;
    }
    mxDestroyArray(ctx.handle);
    if (ctx.failed) { mexErrMsgIdAndTxt("ricemath:pauli:callback", "rng failed"); }
    checked(code, &detail, fault); return out;
}
static mxArray *circuit_form(const char *name, const mxArray *first, const mxArray *second, rm_pauli_error_detail *fault) {
    size_t count = 0;
    const int propagate = strncmp(name, "propagate_", 10) == 0;
    rm_pauli_gate *gates = gates_in(propagate ? first : second, &count);
    rm_pauli_error_detail detail = {0};
    int32_t code;
    mxArray *out;
    if (propagate || strcmp(name, "apply_circuit") == 0) {
        const mxArray *input = propagate ? second : first;
        out = storage(input, qubits(field(input, "n")), !propagate);
        if (propagate) {
            rm_pauli_string p = pauli_view(out);
            code = strcmp(name, "propagate_pauli") == 0 ?
                rm_pauli_propagate_pauli(gates, count, &p, &detail) :
                rm_pauli_propagate_pauli_back(gates, count, &p, &detail);
            *mxGetPr(mxGetField(out, 0, "phase")) = (double)p.phase;
        } else {
            rm_pauli_tableau t = tableau_view(out);
            code = rm_pauli_apply_circuit(&t, gates, count, &detail);
        }
    } else {
        const size_t n = qubits(first);
        if (strcmp(name, "invert_circuit") == 0) {
            rm_pauli_gate *inverse = mxCalloc(count + 1, sizeof(*inverse));
            code = rm_pauli_invert_circuit(n, gates, count, inverse, count, &detail);
            out = gates_out(inverse, count);
            mxFree(inverse);
        } else {
            size_t written = 0;
            code = rm_pauli_cancel_inverse_pairs(n, gates, count, &written, &detail);
            out = gates_out(gates, written);
        }
    }
    mxFree(gates);
    checked(code, &detail, fault); return out;
}
static mxArray *buffer_form(const char *name, const mxArray *input, rm_pauli_error_detail *fault) {
    const int synthesis = strcmp(name, "synthesize") == 0;
    const size_t n = qubits(field(input, "n"));
    mxArray *source = storage(input, n, synthesis);
    size_t bound = 0;
    size_t count = 0;
    size_t target = 0;
    rm_pauli_error_detail detail = {0};
    checked(synthesis ? rm_pauli_synthesis_bound(n, &bound, &detail) :
            rm_pauli_pauli_to_z_bound(n, &bound, &detail), &detail, fault);
    rm_pauli_gate *gates = mxCalloc(bound + 1, sizeof(*gates));
    int32_t code;
    if (synthesis) {
        rm_pauli_tableau t = tableau_view(source);
        mxArray *scratch = storage(NULL, n, 1);
        rm_pauli_tableau work = tableau_view(scratch);
        code = rm_pauli_synthesize(&t, &work, gates, bound, &count, &detail);
        mxDestroyArray(scratch);
    } else {
        rm_pauli_string p = pauli_view(source);
        code = rm_pauli_pauli_to_z_circuit(&p, gates, bound, &count, &target, &detail);
    }
    mxArray *out = gates_out(gates, count);
    mxFree(gates); mxDestroyArray(source);
    checked(code, &detail, fault);
    if (!synthesis) {
        const char *names[] = {"gates", "target"};
        mxArray *result = mxCreateStructMatrix(1, 1, 2, names);
        mxSetField(result, 0, "gates", out);
        mxSetField(result, 0, "target", mxCreateDoubleScalar((double)target));
        return result;
    }
    return out;
}

typedef int32_t (*gate1_fn)(rm_pauli_tableau *, size_t, rm_pauli_error_detail *);
typedef int32_t (*gate2_fn)(rm_pauli_tableau *, size_t, size_t, rm_pauli_error_detail *);
typedef struct { const char *name; gate1_fn call; } gate1_entry;
typedef struct { const char *name; gate2_fn call; } gate2_entry;
static const gate1_entry gate1_table[] = {
    {"apply_h", rm_pauli_apply_h}, {"apply_s", rm_pauli_apply_s},
    {"apply_s_dag", rm_pauli_apply_s_dag}, {"apply_x", rm_pauli_apply_x},
    {"apply_y", rm_pauli_apply_y}, {"apply_z", rm_pauli_apply_z},
    {"apply_sqrt_x", rm_pauli_apply_sqrt_x}, {"apply_sqrt_x_dag", rm_pauli_apply_sqrt_x_dag},
    {"apply_sqrt_y", rm_pauli_apply_sqrt_y}, {"apply_sqrt_y_dag", rm_pauli_apply_sqrt_y_dag},
};
static const gate2_entry gate2_table[] = {
    {"apply_swap", rm_pauli_apply_swap},
    {"apply_cx", rm_pauli_apply_cx}, {"apply_cz", rm_pauli_apply_cz},
    {"apply_cy", rm_pauli_apply_cy}, {"apply_iswap", rm_pauli_apply_iswap},
    {"apply_iswap_dag", rm_pauli_apply_iswap_dag}, {"apply_sqrt_xx", rm_pauli_apply_sqrt_xx},
    {"apply_sqrt_xx_dag", rm_pauli_apply_sqrt_xx_dag}, {"apply_sqrt_yy", rm_pauli_apply_sqrt_yy},
    {"apply_sqrt_yy_dag", rm_pauli_apply_sqrt_yy_dag}, {"apply_sqrt_zz", rm_pauli_apply_sqrt_zz},
    {"apply_sqrt_zz_dag", rm_pauli_apply_sqrt_zz_dag},
};
/* A tableau copy from a struct input; the caller destroys it. */
static mxArray *tableau_copy(const mxArray *input) {
    return storage(input, qubits(field(input, "n")), 1);
}
static mxArray *gate_form(const char *name, int nrhs, const mxArray *args[], rm_pauli_error_detail *fault,
                          int *handled) {
    rm_pauli_error_detail detail = {0};
    *handled = 1;
    for (size_t i = 0; i < sizeof(gate1_table) / sizeof(gate1_table[0]); ++i) {
        if (strcmp(name, gate1_table[i].name) == 0) {
            if (nrhs != 3) { invalid("wrong number of arguments"); }
            mxArray *out = tableau_copy(args[1]);
            rm_pauli_tableau t = tableau_view(out);
            const int32_t code = gate1_table[i].call(&t, (size_t)integer(args[2], 4294967295.0), &detail);
            checked(code, &detail, fault); return out;
        }
    }
    for (size_t i = 0; i < sizeof(gate2_table) / sizeof(gate2_table[0]); ++i) {
        if (strcmp(name, gate2_table[i].name) == 0) {
            if (nrhs != 4) { invalid("wrong number of arguments"); }
            mxArray *out = tableau_copy(args[1]);
            rm_pauli_tableau t = tableau_view(out);
            const int32_t code = gate2_table[i].call(&t, (size_t)integer(args[2], 4294967295.0),
                                       (size_t)integer(args[3], 4294967295.0), &detail);
            checked(code, &detail, fault); return out;
        }
    }
    *handled = 0;
    return NULL;
}
static mxArray *measurement(const char *name, int nrhs, const mxArray *args[], rm_pauli_error_detail *fault) {
    const int by_pauli = strcmp(name, "measure_pauli") == 0;
    if (nrhs != 4) { invalid("wrong number of arguments"); }
    mxArray *state = tableau_copy(args[1]);
    mxArray *pauli = by_pauli ? storage(args[2], qubits(field(args[2], "n")), 0) : NULL;
    rm_pauli_tableau t = tableau_view(state);
    const int32_t bit = (int32_t)integer(args[3], 1);
    size_t len = 0;
    rm_pauli_error_detail detail = {0};
    int32_t outcome = 0;
    int32_t random = 0;
    int32_t code = rm_pauli_state_work_len(t.n, &len, &detail);
    uint64_t *work = mxCalloc(len + 1, sizeof(*work));
    if (code == 0) {
        if (by_pauli) {
            rm_pauli_string p = pauli_view(pauli);
            code = rm_pauli_measure_pauli(&t, &p, bit, work, len, &outcome, &random, &detail);
        } else {
            const size_t q = (size_t)integer(args[2], 4294967295.0);
            code = strcmp(name, "measure_z") == 0 ?
                rm_pauli_measure_z(&t, q, bit, work, len, &outcome, &random, &detail) :
                rm_pauli_reset_z(&t, q, bit, work, len, &outcome, &random, &detail);
        }
    }
    mxFree(work);
    if (pauli != NULL) { mxDestroyArray(pauli); }
    checked(code, &detail, fault);
    const char *names[] = {"outcome", "random", "state"};
    mxArray *result = mxCreateStructMatrix(1, 1, 3, names);
    mxSetField(result, 0, "outcome", mxCreateDoubleScalar((double)outcome));
    mxSetField(result, 0, "random", mxCreateDoubleScalar((double)random));
    mxSetField(result, 0, "state", state);
    return result;
}
static mxArray *canonical_form(int nrhs, const mxArray *args[], rm_pauli_error_detail *fault) {
    rm_pauli_error_detail detail = {0};

    if (nrhs != 2) { invalid("wrong number of arguments"); }
    mxArray *state = tableau_copy(args[1]);
    rm_pauli_tableau t = tableau_view(state);
    size_t rows_len = 0;
    const size_t signs_len = (t.n + 63) / 64;
    int32_t code = rm_pauli_canonical_rows_len(t.n, &rows_len, &detail);
    mxArray *rows = words(NULL, rows_len), *signs = words(NULL, signs_len);
    if (code == 0) {
        code = rm_pauli_stabilizer_canonical_form(&t, mxGetData(rows), rows_len, mxGetData(signs),
                                                  signs_len, &detail);
    }
    mxDestroyArray(state); checked(code, &detail, fault);
    const char *names[] = {"rows", "signs"};
    mxArray *result = mxCreateStructMatrix(1, 1, 2, names);
    mxSetField(result, 0, "rows", rows); mxSetField(result, 0, "signs", signs);
    return result;
}
static mxArray *expectation_form(const char *name, int nrhs, const mxArray *args[], rm_pauli_error_detail *fault) {
    rm_pauli_error_detail detail = {0};

    if (nrhs != 3) { invalid("wrong number of arguments"); }
    const int equal = strcmp(name, "states_equal") == 0;
    mxArray *a = tableau_copy(args[1]);
    mxArray *b = equal ? tableau_copy(args[2]) : storage(args[2], qubits(field(args[2], "n")), 0);
    rm_pauli_tableau t = tableau_view(a);
    size_t len = 0;
    int32_t out = 0;
    int32_t code = rm_pauli_state_work_len(t.n, &len, &detail);
    uint64_t *work = mxCalloc(len + 1, sizeof(*work));
    if (code == 0 && equal) {
        rm_pauli_tableau u = tableau_view(b);
        code = rm_pauli_states_equal(&t, &u, work, len, &out, &detail);
    } else if (code == 0) {
        rm_pauli_string p = pauli_view(b);
        code = rm_pauli_expectation(&t, &p, work, len, &out, &detail);
    }
    mxFree(work); mxDestroyArray(a); mxDestroyArray(b);
    checked(code, &detail, fault); return mxCreateDoubleScalar((double)out);
}
static mxArray *state_form(const char *name, int nrhs, const mxArray *args[], rm_pauli_error_detail *fault,
                           int *handled) {
    rm_pauli_error_detail detail = {0};
    *handled = 1;
    if (strcmp(name, "zero_state") == 0) {
        if (nrhs != 2) { invalid("wrong number of arguments"); }
        mxArray *out = storage(NULL, qubits(args[1]), 1);
        rm_pauli_tableau t = tableau_view(out);
        checked(rm_pauli_zero_state(&t, &detail), &detail, fault); return out;
    }
    if (strcmp(name, "state_apply_gate") == 0) {
        if (nrhs != 3) { invalid("wrong number of arguments"); }
        size_t count = 0;
        rm_pauli_gate *gate = gates_in(args[2], &count);
        mxArray *out = tableau_copy(args[1]);
        rm_pauli_tableau t = tableau_view(out);
        if (count != 1) { invalid("supply one gate as a (kind,a,b) triple"); }
        checked(rm_pauli_state_apply_gate(&t, gate, &detail), &detail, fault);
        mxFree(gate); return out;
    }
    if (strcmp(name, "measure_z") == 0 || strcmp(name, "reset_z") == 0 ||
        strcmp(name, "measure_pauli") == 0) { return measurement(name, nrhs, args, fault); }
    if (strcmp(name, "stabilizer_canonical_form") == 0) { return canonical_form(nrhs, args, fault); }
    if (strcmp(name, "expectation") == 0 || strcmp(name, "states_equal") == 0) {
        return expectation_form(name, nrhs, args, fault);
    }
    *handled = 0;
    return NULL;
}
static char *text_in(const mxArray *value, size_t *len) {
    if (value == NULL || !mxIsChar(value) || mxGetNumberOfDimensions(value) != 2 ||
        (mxGetNumberOfElements(value) != 0 && mxGetM(value) != 1)) {
        invalid("expected a character row vector");
    }
    *len = mxGetNumberOfElements(value);
    char *text = mxCalloc(*len + 1, 1);
    if (mxGetString(value, text, (mwSize)(*len + 1)) != 0) { mxFree(text); invalid("text is not ASCII"); }
    return text;
}
static mxArray *letter_form(const char *name, int nrhs, const mxArray *args[], rm_pauli_error_detail *fault) {
    rm_pauli_error_detail detail = {0};
    const int set = strcmp(name, "set_letter") == 0;
    if (nrhs != (set ? 4 : 3)) { invalid("wrong number of arguments"); }
    mxArray *out = storage(args[1], qubits(field(args[1], "n")), 0);
    rm_pauli_string p = pauli_view(out);
    const size_t q = (size_t)integer(args[2], 4294967295.0);
    int32_t value = 0;
    int32_t code;
    if (set) { code = rm_pauli_set_letter(&p, q, (int32_t)integer(args[3], INT32_MAX), &detail); }
    else { code = rm_pauli_letter(&p, q, &value, &detail); }
    *mxGetPr(mxGetField(out, 0, "phase")) = (double)p.phase;
    if (set) { checked(code, &detail, fault); return out; }
    mxDestroyArray(out);
    checked(code, &detail, fault); return mxCreateDoubleScalar((double)value);
}
static mxArray *write_form(const char *name, int nrhs, const mxArray *args[], rm_pauli_error_detail *fault) {
    rm_pauli_error_detail detail = {0};
    if (nrhs != 2) { invalid("wrong number of arguments"); }
    mxArray *src = storage(args[1], qubits(field(args[1], "n")), 0);
    rm_pauli_string p = pauli_view(src);
    const size_t cap = 10 * p.n + 16;
    char *buf = mxCalloc(cap, 1);
    size_t len = 0;
    const int32_t code = strcmp(name, "write_pauli_sparse") == 0 ?
        rm_pauli_write_pauli_sparse(&p, buf, cap, &len, &detail) :
        rm_pauli_write_pauli_reversed(&p, buf, cap, &len, &detail);
    mxArray *out = mxCreateString(buf);
    mxFree(buf); mxDestroyArray(src);
    checked(code, &detail, fault); return out;
}
static mxArray *parse_form(const char *name, int nrhs, const mxArray *args[], rm_pauli_error_detail *fault) {
    rm_pauli_error_detail detail = {0};
    const int sparse = strcmp(name, "parse_pauli_sparse") == 0;
    if (nrhs != (sparse ? 3 : 2)) { invalid("wrong number of arguments"); }
    size_t len = 0;
    char *text = text_in(args[1], &len);
    const size_t n = sparse ? qubits(args[2]) : len + 1;
    const size_t w = (n + 63) / 64;
    uint64_t *x = mxCalloc(w, sizeof(*x));
    uint64_t *z = mxCalloc(w, sizeof(*z));
    rm_pauli_string p = {n, x, z, 0};
    int32_t code = 0;
    if (sparse) {
        code = rm_pauli_parse_pauli_sparse(text, len, n, &p, w, &detail);
    } else if (strcmp(name, "parse_pauli") == 0) {
        code = rm_pauli_parse_pauli(text, len, &p, w, &detail);
    } else {
        code = rm_pauli_parse_pauli_reversed(text, len, &p, w, &detail);
    }
    mxArray *out = mxCreateDoubleMatrix(0, 0, mxREAL);
    if (code == 0) {
        mxDestroyArray(out);
        out = storage(NULL, p.n, 0);
        const size_t used = (p.n + 63) / 64;
        memcpy(mxGetData(mxGetField(out, 0, "x")), x, used * sizeof(*x));
        memcpy(mxGetData(mxGetField(out, 0, "z")), z, used * sizeof(*z));
        *mxGetPr(mxGetField(out, 0, "phase")) = (double)p.phase;
    }
    mxFree(text); mxFree(x); mxFree(z);
    checked(code, &detail, fault); return out;
}
static mxArray *text_form(const char *name, int nrhs, const mxArray *args[], rm_pauli_error_detail *fault,
                          int *handled) {
    *handled = 1;
    if (strcmp(name, "letter") == 0 || strcmp(name, "set_letter") == 0) {
        return letter_form(name, nrhs, args, fault);
    }
    if (strncmp(name, "write_pauli_", 12) == 0) { return write_form(name, nrhs, args, fault); }
    if (strcmp(name, "parse_pauli") == 0 || strncmp(name, "parse_pauli_", 12) == 0) { return parse_form(name, nrhs, args, fault); }
    *handled = 0;
    return NULL;
}
static mxArray *pauli_pair_form(const char *name, int nrhs, const mxArray *args[], rm_pauli_error_detail *fault) {
    rm_pauli_error_detail detail = {0};
    const int unary = strcmp(name, "weight") == 0;
    if (nrhs != (unary ? 2 : 3)) { invalid("wrong number of arguments"); }
    mxArray *a_data = storage(args[1], qubits(field(args[1], "n")), 0);
    mxArray *b_data = unary ? NULL : storage(args[2], qubits(field(args[2], "n")), 0);
    rm_pauli_string a = pauli_view(a_data);
    mxArray *out = NULL;
    int32_t code = 0;
    if (unary) {
        size_t count = 0;
        code = rm_pauli_weight(&a, &count, &detail);
        out = mxCreateDoubleScalar((double)count);
    } else {
        rm_pauli_string b = pauli_view(b_data);
        if (strcmp(name, "product") == 0) {
            out = storage(NULL, a.n, 0);
            rm_pauli_string r = pauli_view(out);
            code = rm_pauli_product(&a, &b, &r, &detail);
            *mxGetPr(mxGetField(out, 0, "phase")) = (double)r.phase;
        } else if (strcmp(name, "commutes") == 0) {
            int32_t flag = 0;
            code = rm_pauli_commutes(&a, &b, &flag, &detail);
            out = mxCreateDoubleScalar((double)flag);
        } else {
            uint8_t bit = 0;
            code = rm_pauli_symplectic_inner_product(&a, &b, &bit, &detail);
            out = mxCreateDoubleScalar((double)bit);
        }
    }
    mxDestroyArray(a_data);
    if (b_data != NULL) { mxDestroyArray(b_data); }
    checked(code, &detail, fault); return out;
}
static mxArray *parse_tableau_form(int nrhs, const mxArray *args[], rm_pauli_error_detail *fault) {
    rm_pauli_error_detail detail = {0};
    /* parse_tableau: n is the number of letters of the first row. */
    if (nrhs != 2) { invalid("wrong number of arguments"); }
    size_t len = 0;
    char *text = text_in(args[1], &len);
    size_t n = 0;
    for (size_t i = 0; i < len && text[i] != ','; ++i) {
        if (text[i] != '+' && text[i] != '-') { ++n; }
    }
    if (n < 1) { n = 1; }
    if (n > RM_PAULI_MAX_QUBITS) { n = RM_PAULI_MAX_QUBITS; }
    mxArray *out = storage(NULL, n, 1);
    rm_pauli_tableau t = tableau_view(out);
    const size_t bits_len = mxGetNumberOfElements(mxGetField(out, 0, "bits"));
    const size_t signs_len = mxGetNumberOfElements(mxGetField(out, 0, "signs"));
    const int32_t code = rm_pauli_parse_tableau(text, len, &t, bits_len, signs_len, &detail);
    mxFree(text);
    if (code == 0 && t.n != n) { invalid("parsed tableau size differs from the first row"); }
    checked(code, &detail, fault); return out;
}

static mxArray *tableau_text_form(const char *name, int nrhs, const mxArray *args[], rm_pauli_error_detail *fault) {
    rm_pauli_error_detail detail = {0};
    if (strcmp(name, "tableau_identity") == 0) {
        if (nrhs != 2) { invalid("wrong number of arguments"); }
        mxArray *out = storage(NULL, qubits(args[1]), 1);
        rm_pauli_tableau t = tableau_view(out);
        checked(rm_pauli_tableau_identity(&t, &detail), &detail, fault); return out;
    }
    if (strcmp(name, "compose") == 0) {
        if (nrhs != 3) { invalid("wrong number of arguments"); }
        mxArray *first = tableau_copy(args[1]);
        mxArray *second = tableau_copy(args[2]);
        mxArray *out = storage(NULL, qubits(field(args[1], "n")), 1);
        rm_pauli_tableau f = tableau_view(first);
        rm_pauli_tableau s = tableau_view(second);
        rm_pauli_tableau t = tableau_view(out);
        const int32_t code = rm_pauli_compose(&f, &s, &t, &detail);
        mxDestroyArray(first); mxDestroyArray(second);
        checked(code, &detail, fault); return out;
    }
    if (strcmp(name, "inverse") == 0) {
        if (nrhs != 2) { invalid("wrong number of arguments"); }
        mxArray *src = tableau_copy(args[1]);
        mxArray *out = storage(NULL, qubits(field(args[1], "n")), 1);
        rm_pauli_tableau f = tableau_view(src);
        rm_pauli_tableau t = tableau_view(out);
        const int32_t code = rm_pauli_inverse(&f, &t, &detail);
        mxDestroyArray(src);
        checked(code, &detail, fault); return out;
    }
    if (strcmp(name, "write_tableau") == 0) {
        if (nrhs != 2) { invalid("wrong number of arguments"); }
        mxArray *src = tableau_copy(args[1]);
        rm_pauli_tableau t = tableau_view(src);
        const size_t cap = 2 * t.n * (t.n + 2) + 16;
        char *buf = mxCalloc(cap, 1);
        size_t len = 0;
        const int32_t code = rm_pauli_write_tableau(&t, buf, cap, &len, &detail);
        mxArray *out = mxCreateString(buf);
        mxFree(buf); mxDestroyArray(src);
        checked(code, &detail, fault); return out;
    }
    return parse_tableau_form(nrhs, args, fault);
}
static mxArray *support_form(int nrhs, const mxArray *args[], rm_pauli_error_detail *fault) {
    if (nrhs != 2) { invalid("wrong number of arguments"); }
    mxArray *src = storage(args[1], qubits(field(args[1], "n")), 0);
    rm_pauli_string p = pauli_view(src);
    size_t *indices = mxCalloc(p.n, sizeof(*indices));
    size_t count = 0;
    rm_pauli_error_detail detail = {0};
    const int32_t code = rm_pauli_support(&p, indices, p.n, &count, &detail);
    mxArray *out = mxCreateDoubleMatrix((mwSize)count, 1, mxREAL);
    for (size_t i = 0; i < count; ++i) { mxGetPr(out)[i] = (double)indices[i]; }
    mxFree(indices); mxDestroyArray(src);
    checked(code, &detail, fault); return out;
}
static mxArray *tableau_row_form(int nrhs, const mxArray *args[], rm_pauli_error_detail *fault) {
    if (nrhs != 3) { invalid("wrong number of arguments"); }
    mxArray *src = tableau_copy(args[1]);
    rm_pauli_tableau t = tableau_view(src);
    const size_t row = (size_t)integer(args[2], 4294967295.0);
    mxArray *out = storage(NULL, t.n, 0);
    rm_pauli_string p = pauli_view(out);
    rm_pauli_error_detail detail = {0};
    const int32_t code = rm_pauli_tableau_row(&t, row, &p, &detail);
    *mxGetPr(mxGetField(out, 0, "phase")) = (double)p.phase;
    mxDestroyArray(src);
    checked(code, &detail, fault); return out;
}
static mxArray *extra_form(const char *name, int nrhs, const mxArray *args[], rm_pauli_error_detail *fault,
                           int *handled) {
    *handled = 1;
    if (strcmp(name, "support") == 0) { return support_form(nrhs, args, fault); }
    if (strcmp(name, "tableau_row") == 0) { return tableau_row_form(nrhs, args, fault); }
    if (strcmp(name, "weight") == 0 || strcmp(name, "product") == 0 || strcmp(name, "commutes") == 0 ||
        strcmp(name, "symplectic_inner_product") == 0) { return pauli_pair_form(name, nrhs, args, fault); }
    if (strcmp(name, "tableau_identity") == 0 || strcmp(name, "compose") == 0 ||
        strcmp(name, "write_tableau") == 0 || strcmp(name, "parse_tableau") == 0 ||
        strcmp(name, "inverse") == 0) {
        return tableau_text_form(name, nrhs, args, fault);
    }
    *handled = 0;
    return NULL;
}
static mxArray *form(const char *name, int nrhs, const mxArray *args[], rm_pauli_error_detail *fault) {
    int handled = 0;
    mxArray *special = gate_form(name, nrhs, args, fault, &handled);
    if (handled) { return special; }
    special = state_form(name, nrhs, args, fault, &handled);
    if (handled) { return special; }
    special = text_form(name, nrhs, args, fault, &handled);
    if (handled) { return special; }
    special = extra_form(name, nrhs, args, fault, &handled);
    if (handled) { return special; }
    const int unary = strcmp(name, "synthesize") == 0 || strcmp(name, "pauli_to_z_circuit") == 0;
    if (nrhs != (unary ? 2 : 3)) { invalid("wrong number of arguments"); }
    if (unary) { return buffer_form(name, args[1], fault); }
    if (strncmp(name, "random_", 7) == 0) { return random_form(name, args[1], args[2], fault); }
    if (strcmp(name, "is_symplectic") == 0) {
        const size_t n = qubits(args[1]);
        const size_t len = vector_len(args[2]);
        mxArray *bits = words(args[2], len);
        int32_t result = 0;
        rm_pauli_error_detail detail = {0};
        const int32_t code = rm_pauli_is_symplectic(n, mxGetData(bits), len, &result, &detail);
        mxDestroyArray(bits);
        checked(code, &detail, fault); return mxCreateDoubleScalar((double)result);
    }
    if (strcmp(name, "conjugate") == 0) {
        mxArray *t_data = storage(args[1], qubits(field(args[1], "n")), 1);
        mxArray *p_data = storage(args[2], qubits(field(args[2], "n")), 0);
        mxArray *out = storage(NULL, qubits(field(args[2], "n")), 0);
        rm_pauli_tableau t = tableau_view(t_data);
        rm_pauli_string p = pauli_view(p_data);
        rm_pauli_string result = pauli_view(out);
        rm_pauli_error_detail detail = {0};
        const int32_t code = rm_pauli_conjugate(&t, &p, &result, &detail);
        mxDestroyArray(t_data); mxDestroyArray(p_data);
        checked(code, &detail, fault);
        *mxGetPr(mxGetField(out, 0, "phase")) = (double)result.phase; return out;
    }
    if (strcmp(name, "conjugate_inverse") == 0) {
        mxArray *t_data = storage(args[1], qubits(field(args[1], "n")), 1);
        mxArray *p_data = storage(args[2], qubits(field(args[2], "n")), 0);
        mxArray *out = storage(NULL, qubits(field(args[1], "n")), 0);
        rm_pauli_tableau t = tableau_view(t_data);
        rm_pauli_string p = pauli_view(p_data);
        rm_pauli_string result = pauli_view(out);
        const size_t len = 2 * ((t.n + 63) / 64);
        uint64_t *work = mxCalloc(len, sizeof(*work));
        rm_pauli_error_detail detail = {0};
        const int32_t code = rm_pauli_conjugate_inverse(&t, &p, &result, work, len, &detail);
        mxFree(work); mxDestroyArray(t_data); mxDestroyArray(p_data);
        checked(code, &detail, fault);
        *mxGetPr(mxGetField(out, 0, "phase")) = (double)result.phase; return out;
    }
    return circuit_form(name, args[1], args[2], fault);
}

void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[])
{
    if (nrhs < 1 || nlhs > 2 || !mxIsChar(prhs[0]) || mxGetM(prhs[0]) != 1) {
        invalid("supply a function name and at most two outputs");
    }
    char name[80];
    if (mxGetString(prhs[0], name, sizeof(name)) != 0) {
        invalid("function name is too long");
    }
    if (strcmp(name, "functions") == 0) {
        if (nrhs != 1) { invalid("functions takes no arguments"); }
        plhs[0] = functions();
        return;
    }
    const binding *entry = lookup(name);
    if (entry == NULL) { return; }
    rm_pauli_error_detail fault = {0};
    if (entry->kind == B_FORM) { plhs[0] = form(name, nrhs, prhs, &fault); }
    else {
        if (nrhs != (entry->kind == B_VERSION ? 1 : 2)) {
            invalid("wrong number of arguments");
        }
        plhs[0] = entry->kind == B_VERSION ? mxCreateString(rm_pauli_version()) :
            evaluate(entry, prhs[1], &fault);
    }
    if (nlhs > 1) { plhs[1] = error_detail(&fault); }
    if (fault.code != 0) {
        mxDestroyArray(plhs[0]);
        plhs[0] = mxCreateDoubleMatrix(0, 0, mxREAL);

    }
}
