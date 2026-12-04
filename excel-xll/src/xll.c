/* Native Excel entry points over the C library. */
#include <windows.h> // IWYU pragma: keep
#include <minwindef.h>
#include <libloaderapi.h>
#include <stddef.h>
#include <stdint.h>
#include <wchar.h>
#include "xll_abi.h"
#include "ricemath_cgt.h"
typedef int (WINAPI *ExcelCallback)(int, int, XLOPER12 **, XLOPER12 *);
static ExcelCallback callback;
static _Thread_local XLOPER12 output;
static _Thread_local XLOPER12 pair[2];
static int Excel12v(int function, XLOPER12 *result, int count, XLOPER12 **args) {
    return callback == NULL ? 1 : callback(function, count, args, result);
}
static XLOPER12 *failure(int32_t code) {
    const int32_t kind = rm_cgt_error_kind(code);
    output.xltype = xltypeErr;
    output.val.err = kind == RM_CGT_INVALID_INPUT || kind == RM_CGT_NO_VALUE ? xlerrNum : xlerrValue;
    return &output;
}
static XLOPER12 *number(uint64_t value) {
    output.xltype = xltypeNum; output.val.num = (double)value; return &output;
}
static int integer(double value, uint64_t *out) {
    if (!(value >= 0 && value < 18446744073709551616.0)) { return 0; }
    *out = (uint64_t)value; return (double)*out == value;
}
static XLOPER12 text(const wchar_t *value, XCHAR *buffer) {
    const size_t length = wcslen(value);
    if (length > 255) { const XLOPER12 error = {.val.err = xlerrValue, .xltype = xltypeErr}; return error; }
    for (size_t i = 0; i < length; ++i) { buffer[i + 1] = value[i]; }
    buffer[0] = (XCHAR)length;
    const XLOPER12 result = {.val.str = buffer, .xltype = xltypeStr}; return result;
}
typedef enum { BLUE, TREE, GRAPH } SliceShape;
static int32_t read_cells(const XLOPER12 *multi, SliceShape shape, uint32_t *values, uint8_t *blue, size_t *length) {
    if (multi->xltype != xltypeMulti || multi->val.array.rows <= 0 || multi->val.array.columns <= 0 ||
        multi->val.array.rows > 512 || multi->val.array.columns > 512 || multi->val.array.lparray == NULL) { return RM_CGT_INVALID_INPUT; }
    *length = (size_t)multi->val.array.rows * (size_t)multi->val.array.columns;
    if (*length > (shape == GRAPH ? 512U : 256U)) { return RM_CGT_INVALID_INPUT; }
    if (shape == GRAPH && multi->val.array.columns != 2) { return RM_CGT_INVALID_INPUT; }
    for (size_t i = 0; i < *length && i < 512; ++i) {
        const XLOPER12 *cell = &multi->val.array.lparray[i]; uint64_t value = 0;
        if (cell->xltype != xltypeNum || !integer(cell->val.num, &value)) { return RM_CGT_INVALID_INPUT; }
        if (value > (shape == BLUE ? 1U : 256U)) { return RM_CGT_INVALID_INPUT; }
        values[i] = (uint32_t)value; blue[i] = (uint8_t)value;
    }
    return RM_CGT_OK;
}
static XLOPER12 *slice(XLOPER12 *input, SliceShape shape) {
    XLOPER12 multi = {0}; XLOPER12 type = {.val.w = xltypeMulti, .xltype = xltypeInt};
    XLOPER12 *args[] = {input, &type};
    if (input == NULL || Excel12v(xlCoerce, &multi, 2, args) != xlretSuccess) { return failure(RM_CGT_UNKNOWN_ERROR); }
    uint32_t values[512] = {0}; uint8_t blue[512] = {0}; size_t length = 0;
    int32_t code = read_cells(&multi, shape, values, blue, &length);
    XLOPER12 *to_free[] = {&multi}; (void)Excel12v(xlFree, NULL, 1, to_free);
    if (code != RM_CGT_OK) { return failure(code); }
    uint64_t nimber = 0; rm_cgt_dyadic dyadic = {0};
    if (shape == BLUE) {
        code = rm_cgt_blue_red_string_value(blue, length, &dyadic, NULL);
        if (code != RM_CGT_OK) { return failure(code); }
        pair[0].xltype = xltypeNum; pair[0].val.num = (double)dyadic.num;
        pair[1].xltype = xltypeNum; pair[1].val.num = (double)dyadic.exp;
        output.xltype = xltypeMulti; output.val.array.lparray = pair; output.val.array.rows = 1; output.val.array.columns = 2; return &output;
    }
    code = shape == TREE ? rm_cgt_green_tree_value(values, length, &nimber, NULL) : rm_cgt_green_graph_value(values, length, &nimber, NULL);
    return code == RM_CGT_OK ? number(nimber) : failure(code);
}
static XLOPER12 *binary(double a, double b) {
    uint64_t left = 0; uint64_t right = 0; uint64_t value = 0;
    if (!integer(a, &left) || !integer(b, &right)) { return failure(RM_CGT_INVALID_INPUT); }
    const int32_t code = rm_cgt_nim_product(left, right, &value, NULL);
    return code == RM_CGT_OK ? number(value) : failure(code);
}
#define DECL_BLUE(name) __declspec(dllexport) XLOPER12 *xll_##name(XLOPER12 *input)
#define DECL_TREE(name) DECL_BLUE(name)
#define DECL_GRAPH(name) DECL_BLUE(name)
#define DECL_BINARY(name) __declspec(dllexport) XLOPER12 *xll_##name(double a, double b)
#define UDF(name, id, shape, help) DECL_##shape(name);
#include "udf_list.h"
#undef UDF
#define CALL_BLUE slice(input, BLUE)
#define CALL_TREE slice(input, TREE)
#define CALL_GRAPH slice(input, GRAPH)
#define CALL_BINARY binary(a, b)
#define UDF(name, id, shape, help) DECL_##shape(name) { return CALL_##shape; }
#include "udf_list.h"
#undef UDF
__declspec(dllexport) int xlAutoOpen(void);
__declspec(dllexport) int xlAutoClose(void);
__declspec(dllexport) XLOPER12 *xlAddInManagerInfo12(const XLOPER12 *action);
static int registration(const XLOPER12 *module, const wchar_t *procedure, const wchar_t *type, const wchar_t *name, const wchar_t *help) {
    XCHAR buffers[10][256];
    XLOPER12 fields[] = {*module, text(procedure, buffers[0]), text(type, buffers[1]), text(name, buffers[2]),
        text(wcscmp(type, TYPE_BINARY) == 0 ? L"a,b" : L"range", buffers[3]), {.val.num = 1, .xltype = xltypeNum},
        text(L"ricemath cgt", buffers[4]), text(L"", buffers[5]), text(L"", buffers[6]), text(help, buffers[7]),
        text(help, buffers[8]), text(help, buffers[9])};
    XLOPER12 *args[12]; for (size_t i = 0; i < 12; ++i) { args[i] = &fields[i]; }
    XLOPER12 result = {0};
    return Excel12v(xlfRegister, &result, 12, args) == xlretSuccess && result.xltype == xltypeNum;
}
int xlAutoOpen(void) {
    const HMODULE module = GetModuleHandleW(NULL);
    union { FARPROC address; ExcelCallback call; } entry = {.address = NULL};
    if (module != NULL) { entry.address = GetProcAddress(module, "MdCallBack12"); }
    callback = entry.call; if (callback == NULL) { return 0; }
    XLOPER12 name = {0}; if (Excel12v(xlGetName, &name, 0, NULL) != xlretSuccess) { return 0; }
    int ok = 1;
#define UDF(function, id, shape, help) if (!registration(&name, L"xll_" L## #function, TYPE_##shape, L"CGT." L## #id, L##help)) { ok = 0; }
#include "udf_list.h"
#undef UDF
    XLOPER12 *args[] = {&name}; (void)Excel12v(xlFree, NULL, 1, args); return ok;
}
int xlAutoClose(void) { return 1; }
XLOPER12 *xlAddInManagerInfo12(const XLOPER12 *action) {
    static _Thread_local XCHAR buffer[256];
    if (action == NULL || action->xltype != xltypeNum || action->val.num != 1) { return failure(RM_CGT_UNKNOWN_ERROR); }
    output = text(L"ricemath cgt", buffer); return &output;
}
