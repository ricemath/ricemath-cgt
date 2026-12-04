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
    int whole;
    mxArray *(*call)(const mxArray **args, size_t i, int prototype);
} Entry;
static mxArray *scalar(mxClassID kind, const void *value, size_t bytes) {
    mxArray *result = mxCreateNumericMatrix(1, 1, kind, mxREAL);
    memcpy(mxGetData(result), value, bytes);
    return result;
}
static double number(const mxArray *arg, size_t i, double low, double high) {
    if (!mxIsDouble(arg) || mxIsComplex(arg) || mxIsSparse(arg) ||
        i >= mxGetNumberOfElements(arg)) {
        mexErrMsgIdAndTxt("ricemath:cgt:invalid_input", "Expected full real doubles");
    }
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
static size_t vector_length(const mxArray *arg) {
    if (!mxIsDouble(arg) || mxIsComplex(arg) || mxIsSparse(arg) ||
        mxGetNumberOfDimensions(arg) != 2 ||
        (mxGetNumberOfElements(arg) != 0 && mxGetM(arg) != 1 && mxGetN(arg) != 1)) {
        mexErrMsgIdAndTxt("ricemath:cgt:invalid_input", "Expected a real vector");
    }
    return mxGetNumberOfElements(arg);
}
static double scalar_number(const mxArray *arg, double low, double high) {
    if (mxGetNumberOfElements(arg) != 1) {
        mexErrMsgIdAndTxt("ricemath:cgt:invalid_input", "Expected a scalar");
    }
    return number(arg, 0, low, high);
}
static size_t buffer_length(uint64_t length) {
    if (length > (uint64_t)PTRDIFF_MAX / sizeof(uint32_t)) {
        mexErrMsgIdAndTxt("ricemath:cgt:invalid_input", "Buffer length exceeds addressable memory");
    }
    return (size_t)length;
}
static char *text(const mxArray *arg) {
    if (!mxIsChar(arg) || mxGetNumberOfDimensions(arg) != 2 || mxGetM(arg) != 1) {
        mexErrMsgIdAndTxt("ricemath:cgt:invalid_input", "Expected a code character row");
    }
    const mxChar *chars = mxGetChars(arg);
    for (size_t j = 0; j < mxGetNumberOfElements(arg); ++j) {
        if (chars[j] == 0) {
            mexErrMsgIdAndTxt("ricemath:cgt:invalid_input", "Expected a code without nulls");
        }
    }
    return mxArrayToString(arg);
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
static mxArray *dispatch(const Entry *entry, int nrhs, const mxArray *prhs[]) {
    if (entry->whole) {
        return entry->call(prhs + 1, 0, 0);
    }
    for (int j = 1; j < nrhs; ++j) {
        if (!mxIsDouble(prhs[j]) || mxIsComplex(prhs[j]) || mxIsSparse(prhs[j]) ||
            mxGetNumberOfDimensions(prhs[j]) != mxGetNumberOfDimensions(prhs[1]) ||
            memcmp(mxGetDimensions(prhs[j]), mxGetDimensions(prhs[1]),
                   (size_t)mxGetNumberOfDimensions(prhs[1]) * sizeof(mwSize)) != 0) {
            mexErrMsgIdAndTxt("ricemath:cgt:invalid_input", "Expected full real double arrays of equal shape");
        }
    }
    return evaluate(entry, prhs + 1);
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
        plhs[0] = dispatch(&entries[i], nrhs, prhs);
        return;
    }
    mexErrMsgIdAndTxt("ricemath:cgt:invalid_input", "Unknown function name");
}
