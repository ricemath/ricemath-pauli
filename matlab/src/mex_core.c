/* Stateless scalar MEX gateway. Copyright (c) 2026 Kevin J. Rice */
#include <mex.h>
#include <math.h>
#include <stdio.h>
#include <string.h>
#include "ricemath_pauli.h"

typedef enum { B_SIZE, B_KIND, B_NAME, B_VERSION } binding_kind;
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

static mxArray *evaluate(const binding *entry, const mxArray *input)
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
            if (code != 0) {
                char identifier[80];
                (void)snprintf(identifier, sizeof(identifier), "ricemath:pauli:%s",
                               rm_pauli_error_kind_name(code));
                mexErrMsgIdAndTxt(identifier, "%s: %s", detail.field, detail.reason);
            }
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

void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[])
{
    if (nrhs < 1 || nlhs > 1 || !mxIsChar(prhs[0]) || mxGetM(prhs[0]) != 1) {
        invalid("supply a function name and at most one output");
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
    if (nrhs != (entry->kind == B_VERSION ? 1 : 2)) {
        invalid("wrong number of arguments");
    }
    plhs[0] = entry->kind == B_VERSION ? mxCreateString(rm_pauli_version()) :
        evaluate(entry, prhs[1]);
}
