/* MATLAB and Octave gateway. Copyright (c) 2026 Kevin J. Rice */
#include "mex.h"
#include "ricemath_cgt.h"
#include <math.h>
#include <stdio.h>
#include <string.h>
#define EXACT 9007199254740992.0
typedef struct {
    const char *name;
    int count;
    mxArray *(*call)(const mxArray **args, size_t i, int prototype);
} Entry;
static mxArray *scalar(mxClassID kind, const void *value, size_t bytes) {
    mxArray *result = mxCreateNumericMatrix(1, 1, kind, mxREAL);
    memcpy(mxGetData(result), value, bytes);
    return result;
}
static double number(const mxArray *arg, size_t i, double low, double high) {
    const double value = mxGetPr(arg)[i];
    if (!isfinite(value) || value != trunc(value) || value < low || value > high) {
        mexErrMsgIdAndTxt("ricemath:cgt:invalid_input", "Expected an exact integer in range");
    }
    return value;
}
static void check_status(int32_t status, const rm_cgt_error_detail *detail) {
    if (status != 0) {
        char identifier[80];
        (void)snprintf(identifier, sizeof(identifier), "ricemath:cgt:%s",
                       rm_cgt_error_kind_name(status));
        mexErrMsgIdAndTxt(identifier, "%s: %s", detail->field, detail->reason);
    }
}
#include "ricemath_cgt_mex_table.h"
static mxArray *evaluate(const Entry *entry, const mxArray **args) {
    mxArray *prototype = entry->call(args, 0, 1);
    const mxArray *shape = args[0];
    const int fields = mxIsStruct(prototype) ? mxGetNumberOfFields(prototype) : 0;
    mxArray *result = mxIsStruct(prototype)
        ? mxCreateStructArray(mxGetNumberOfDimensions(shape), mxGetDimensions(shape), 0, NULL)
        : mxCreateNumericArray(mxGetNumberOfDimensions(shape), mxGetDimensions(shape),
                               mxGetClassID(prototype), mxREAL);
    for (int field = 0; field < fields; ++field) {
        (void)mxAddField(result, mxGetFieldNameByNumber(prototype, field));
    }
    mxDestroyArray(prototype);
    for (size_t i = 0; i < mxGetNumberOfElements(shape); ++i) {
        mxArray *value = entry->call(args, i, 0);
        for (int field = 0; field < fields; ++field) {
            mxSetFieldByNumber(result, (mwIndex)i, field, mxDuplicateArray(mxGetFieldByNumber(value, 0, field)));
        }
        if (!mxIsStruct(value)) {
            const size_t bytes = mxGetElementSize(value);
            memcpy((char *)mxGetData(result) + i * bytes, mxGetData(value), bytes);
        }
        mxDestroyArray(value);
    }
    return result;
}
void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[]) {
    char name[80];
    if (nrhs < 1 || nlhs > 1 || !mxIsChar(prhs[0]) || mxGetString(prhs[0], name, sizeof(name))) {
        mexErrMsgIdAndTxt("ricemath:cgt:invalid_input", "Expected a function name and at most one output");
    }
    if (strcmp(name, "version") == 0 && nrhs == 1) {
        plhs[0] = mxCreateString(rm_cgt_version());
        return;
    }
    if (strcmp(name, "functions") == 0 && nrhs == 1) {
        plhs[0] = mxCreateCellMatrix(sizeof(entries) / sizeof(entries[0]), 1);
        for (size_t i = 0; i < sizeof(entries) / sizeof(entries[0]); ++i) {
            mxSetCell(plhs[0], (mwIndex)i, mxCreateString(entries[i].name));
        }
        return;
    }
    for (size_t i = 0; i < sizeof(entries) / sizeof(entries[0]); ++i) {
        if (strcmp(name, entries[i].name) != 0) { continue; }
        if (nrhs - 1 != entries[i].count) {
            mexErrMsgIdAndTxt("ricemath:cgt:invalid_input", "Wrong argument count");
        }
        for (int j = 1; j < nrhs; ++j) {
            if (!mxIsDouble(prhs[j]) || mxIsComplex(prhs[j]) || mxIsSparse(prhs[j]) ||
                mxGetNumberOfDimensions(prhs[j]) != mxGetNumberOfDimensions(prhs[1]) ||
                memcmp(mxGetDimensions(prhs[j]), mxGetDimensions(prhs[1]),
                       (size_t)mxGetNumberOfDimensions(prhs[1]) * sizeof(mwSize)) != 0) {
                mexErrMsgIdAndTxt("ricemath:cgt:invalid_input", "Expected full real double arrays of equal shape");
            }
        }
        plhs[0] = evaluate(&entries[i], prhs + 1);
        return;
    }
    mexErrMsgIdAndTxt("ricemath:cgt:invalid_input", "Unknown function name");
}
