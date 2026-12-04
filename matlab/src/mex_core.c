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
static mxArray *form(const char *name, int nrhs, const mxArray *args[], rm_pauli_error_detail *fault) {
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
        if (nlhs < 2) {
            char identifier[80];
            (void)snprintf(identifier, sizeof(identifier), "ricemath:pauli:%s",
                           rm_pauli_error_kind_name(fault.code));
            mexErrMsgIdAndTxt(identifier, "%s: %s", fault.field, fault.reason);
        }
    }
}
