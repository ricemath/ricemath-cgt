/* Native Excel entry points over the C library. */
#include <windows.h> // IWYU pragma: keep
#include <minwindef.h>
#include <libloaderapi.h>
#include <basetsd.h>
#include <winnls.h>
#include <stringapiset.h>
#include <stdint.h>
#include <wchar.h>
#include <inttypes.h>
#include <stdio.h>
#include "xll_abi.h"
#include "ricemath_cgt.h"
typedef int (WINAPI *ExcelCallback)(int, int, XLOPER12 **, XLOPER12 *);
static ExcelCallback callback;
static _Thread_local XLOPER12 output;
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
    static _Thread_local XCHAR buffer[24];
    if (value > UINT64_C(9007199254740991)) {
        char ascii[24]; const int n = snprintf(ascii, sizeof(ascii), "%" PRIu64, value); buffer[0] = (XCHAR)n;
        for (int i = 0; i < n; ++i) { buffer[i + 1] = (XCHAR)ascii[i]; }
        output = (XLOPER12){.val.str = buffer, .xltype = xltypeStr}; return &output;
    }
    output.xltype = xltypeNum; output.val.num = (double)value; return &output;
}
static int integer(double value, uint64_t *out) {
    if (!(value >= 0 && value < 18446744073709551616.0)) { return 0; }
    *out = (uint64_t)value; return (double)*out == value;
}
static XLOPER12 text(const wchar_t *value, XCHAR *buffer) {
    const SIZE_T length = wcslen(value);
    if (length > 255) { const XLOPER12 error = {.val.err = xlerrValue, .xltype = xltypeErr}; return error; }
    for (SIZE_T i = 0; i < length; ++i) { buffer[i + 1] = value[i]; }
    buffer[0] = (XCHAR)length;
    const XLOPER12 result = {.val.str = buffer, .xltype = xltypeStr}; return result;
}
typedef enum { BLUE, TREE, GRAPH } SliceShape;
static int32_t read_cells(const XLOPER12 *multi, SliceShape shape, uint32_t *values, uint8_t *blue, SIZE_T *length) {
    if (multi->xltype != xltypeMulti || multi->val.array.rows < 0 || multi->val.array.columns < 0 ||
        multi->val.array.rows > 512 || multi->val.array.columns > 512 || multi->val.array.lparray == NULL) { return RM_CGT_INVALID_INPUT; }
    *length = (SIZE_T)multi->val.array.rows * (SIZE_T)multi->val.array.columns;
    if (*length > (shape == GRAPH ? 512U : 256U)) { return RM_CGT_INVALID_INPUT; }
    if (shape == GRAPH && multi->val.array.columns != 2) { return RM_CGT_INVALID_INPUT; }
    for (SIZE_T i = 0; i < *length && i < 512; ++i) {
        const XLOPER12 *cell = &multi->val.array.lparray[i]; uint64_t value = 0;
        if (cell->xltype != xltypeNum || !integer(cell->val.num, &value)) { return RM_CGT_INVALID_INPUT; }
        if (value > (shape == BLUE ? 1U : 256U)) { return RM_CGT_INVALID_INPUT; }
        values[i] = (uint32_t)value; blue[i] = (uint8_t)value;
    }
    return RM_CGT_OK;
}
static void put_dyadic(rm_cgt_dyadic value);
static XLOPER12 *finish_result(int32_t status);
static _Thread_local SIZE_T written;
static XLOPER12 *slice(XLOPER12 *input, SliceShape shape) {
    XLOPER12 multi = {0}; XLOPER12 type = {.val.w = xltypeMulti, .xltype = xltypeInt};
    XLOPER12 *args[] = {input, &type};
    if (input == NULL || Excel12v(xlCoerce, &multi, 2, args) != xlretSuccess) { return failure(RM_CGT_UNKNOWN_ERROR); }
    uint32_t values[512] = {0}; uint8_t blue[512] = {0}; SIZE_T length = 0;
    int32_t code = read_cells(&multi, shape, values, blue, &length);
    XLOPER12 *to_free[] = {&multi}; (void)Excel12v(xlFree, NULL, 1, to_free);
    if (code != RM_CGT_OK) { return failure(code); }
    uint64_t nimber = 0; rm_cgt_dyadic dyadic = {0};
    if (shape == BLUE) {
        code = rm_cgt_blue_red_string_value(blue, length, &dyadic, NULL);
        if (code != RM_CGT_OK) { return failure(code); }
        written = 0; put_dyadic(dyadic); return finish_result(code);
    }
    code = shape == TREE ? rm_cgt_green_tree_value(values, length, &nimber, NULL) : rm_cgt_green_graph_value(values, length, &nimber, NULL);
    return code == RM_CGT_OK ? number(nimber) : failure(code);
}
typedef enum {
#define UDF(name, id, shape, help) OP_##name,
#include "udf_list.h"
#undef UDF
} Operation;
typedef struct { uint64_t v[8192]; SIZE_T n; } Input;
static _Thread_local XLOPER12 results[8192];
static _Thread_local XCHAR digits[8192][24];
/* Kind 1 is unsigned, 2 signed, 3 dyadic, 4 optional dyadic, 0 checked word. */
static int numeric_integer(double x, int signed_value, uint64_t *value) {
    if (!(x >= (signed_value ? -9007199254740991.0 : 0.0) && x <= 9007199254740991.0)) { return 0; }
    if (signed_value) { const int64_t v = (int64_t)x; *value = (uint64_t)v; return (double)v == x; } return integer(x, value);
}
static int digit_integer(const XLOPER12 *cell, int signed_value, uint64_t *value) {
    if (cell->xltype == xltypeNum) { return numeric_integer(cell->val.num, signed_value, value); }
    if (cell->xltype != xltypeStr || cell->val.str == NULL) { return 0; }
    const XCHAR *s = cell->val.str; const SIZE_T n = (SIZE_T)s[0];
    const int negative = n > 0 && s[1] == L'-';
    if (n == 0 || n > 20 || (negative && (!signed_value || n == 1))) { return 0; }
    uint64_t limit = UINT64_MAX; if (signed_value) { limit = negative ? (UINT64_C(1) << 63) : INT64_MAX; }
    uint64_t v = 0;
    for (SIZE_T i = negative ? 2U : 1U; i <= n; ++i) {
        if (s[i] < L'0' || s[i] > L'9') { return 0; }
        const uint64_t d = (uint64_t)(s[i] - L'0'); if (v > (limit - d) / 10) { return 0; } v = v * 10 + d;
    }
    *value = negative ? UINT64_C(0) - v : v; return 1;
}
static int code_values(const XLOPER12 *cell, Input *out) {
    const XCHAR *code = cell->val.str; if (code == NULL) { return 0; }
    out->n = (SIZE_T)code[0]; if (out->n > 8192) { return 0; }
    for (SIZE_T i = 0; i < out->n; ++i) { out->v[i] = (uint64_t)code[i + 1]; } return 1;
}
static int decode_cells(XLOPER12 multi, int kind, Input *out) {
    int ok = multi.xltype == xltypeMulti && multi.val.array.rows >= 0 && multi.val.array.columns >= 0 &&
        multi.val.array.rows <= 8192 && multi.val.array.columns <= 8192;
    out->n = ok ? (SIZE_T)multi.val.array.rows * (SIZE_T)multi.val.array.columns : 0;
    ok = ok && out->n <= 8192 && (out->n == 0 || multi.val.array.lparray != NULL);
    if (ok && kind == 5 && out->n == 1) {
        const XLOPER12 *cell = &multi.val.array.lparray[0];
        if (cell->xltype == xltypeStr) { return code_values(cell, out); }
    }
    for (SIZE_T i = 0; ok && i < out->n; ++i) {
        const int sign = kind == 2 || (kind == 3 && i == 0) || (kind == 4 && i == 1);
        ok = digit_integer(&multi.val.array.lparray[i], sign, &out->v[i]);
        if (kind == 0 || (kind == 3 && i != 0) || (kind == 4 && i != 1)) { ok = ok && out->v[i] <= UINT32_MAX; }
    }
    return ok;
}
static int input_values(XLOPER12 *input, int kind, Input *out) {
    if (input == NULL) { return 0; }
    XLOPER12 multi = {0}; XLOPER12 type = {.val.w = xltypeMulti, .xltype = xltypeInt}; XLOPER12 *args[] = {input, &type};
    if (Excel12v(xlCoerce, &multi, 2, args) != xlretSuccess) { return 0; }
    const int ok = decode_cells(multi, kind, out);
    XLOPER12 *release[] = {&multi}; (void)Excel12v(xlFree, NULL, 1, release); return ok;
}
static void put_number(double value) { results[written++] = (XLOPER12){.val.num = value, .xltype = xltypeNum}; }
static void put_integer(uint64_t value, int sign) {
    const int64_t signed_value = (int64_t)value;
    if ((!sign && value <= UINT64_C(9007199254740991)) || (sign && signed_value >= -INT64_C(9007199254740991) && signed_value <= INT64_C(9007199254740991))) {
        put_number(sign ? (double)signed_value : (double)value); return;
    }
    char buffer[24]; const int n = sign ? snprintf(buffer, sizeof(buffer), "%" PRId64, signed_value) : snprintf(buffer, sizeof(buffer), "%" PRIu64, value);
    digits[written][0] = (XCHAR)n; for (int i = 0; i < n; ++i) { digits[written][i + 1] = (XCHAR)buffer[i]; }
    results[written] = (XLOPER12){.val.str = digits[written], .xltype = xltypeStr}; ++written;
}
static void put_dyadic(rm_cgt_dyadic value) { put_integer((uint64_t)value.num, 1); put_number(value.exp); }
static XLOPER12 *finish_result(int32_t status) {
    if (status != 0) { return failure(status); }
    if (written == 1) { output = results[0]; return &output; }
    output = (XLOPER12){.val.array = {results, 1, (int32_t)written}, .xltype = xltypeMulti}; return &output;
}
static int32_t nim_call(Operation op, const Input *a, const Input *b) {
    uint64_t value = 0; int32_t flag = 0; int32_t status = 0;
    const rm_cgt_u128 x = {a->v[0], a->v[1]}; const rm_cgt_u128 y = {b->v[0], b->v[1]}; rm_cgt_u128 wide = {0};
    if (a->n != (op >= OP_nim_product_128 ? 2U : 1U)) { return RM_CGT_INVALID_INPUT; }
    switch (op) {
#define UNARY(name) case OP_##name: status = rm_cgt_##name(a->v[0], &value, NULL); break
#define BINARY(name) case OP_##name: if (b->n != 1) { return RM_CGT_INVALID_INPUT; } status = rm_cgt_##name(a->v[0], b->v[0], &value, NULL); break
        UNARY(nim_square); UNARY(nim_inverse); UNARY(nim_sqrt); UNARY(nim_trace); UNARY(nim_order);
        BINARY(nim_product); BINARY(nim_power); BINARY(nim_discrete_log);
        case OP_nim_is_primitive: status = rm_cgt_nim_is_primitive(a->v[0], &flag, NULL); put_number(flag); return status;
        case OP_nim_product_128: if (b->n != 2) { return RM_CGT_INVALID_INPUT; } status = rm_cgt_nim_product_128(x.lo, x.hi, y.lo, y.hi, &wide, NULL); break;
        case OP_nim_power_128: if (b->n != 2) { return RM_CGT_INVALID_INPUT; } status = rm_cgt_nim_power_128(x.lo, x.hi, y.lo, y.hi, &wide, NULL); break;
        case OP_nim_square_128: status = rm_cgt_nim_square_128(x.lo, x.hi, &wide, NULL); break;
        case OP_nim_inverse_128: status = rm_cgt_nim_inverse_128(x.lo, x.hi, &wide, NULL); break;
        default: return RM_CGT_UNKNOWN_ERROR;
    }
    if (op >= OP_nim_product_128) { put_integer(wide.lo, 0); put_integer(wide.hi, 0); } else { put_integer(value, 0); } return status; }
static int32_t position_call(Operation op, const Input *a, uint32_t count) {
    int32_t status = 0; int32_t flag = 0; rm_cgt_nim_move move = {0}; uint64_t value = 0;
    switch (op) {
        case OP_nim_winning_move: status = rm_cgt_nim_winning_move(a->v, a->n, &move, NULL); break;
        case OP_staircase_nim_winning_move: status = rm_cgt_staircase_nim_winning_move(a->v, a->n, &move, NULL); break;
        case OP_misere_nim_is_p_position: status = rm_cgt_misere_nim_is_p_position(a->v, a->n, &flag, NULL); put_number(flag); return status;
        case OP_moore_nim_is_p_position: status = rm_cgt_moore_nim_is_p_position(a->v, a->n, count, &flag, NULL); put_number(flag); return status;
        case OP_lasker_nim_is_p_position: status = rm_cgt_lasker_nim_is_p_position(a->v, a->n, &flag, NULL); put_number(flag); return status;
        default: if (a->n != 1) { return RM_CGT_INVALID_INPUT; } status = rm_cgt_lasker_nim_grundy(a->v[0], &value, NULL); put_integer(value, 0); return status;
    }
    put_number(move.found); put_number((double)move.heap); put_integer(move.size, 0); return status; }
static int32_t game_call(Operation op, const Input *a, uint32_t count) {
    uint32_t set[8192] = {0}; uint32_t values[8192] = {0}; char code[8193] = {0}; rm_cgt_period period = {0}; int32_t status = 0;
    if (count > 8189) { return RM_CGT_INVALID_INPUT; }
    for (SIZE_T i = 0; i < a->n; ++i) { set[i] = (uint32_t)a->v[i]; if ((a->v[i] == 0 || a->v[i] > 127) && op != OP_subtraction_grundy && op != OP_subtraction_period) { return RM_CGT_INVALID_INPUT; } code[i] = (char)a->v[i]; }
    switch (op) {
        case OP_octal_grundy: status = rm_cgt_octal_grundy(code, values, count, NULL); break;
        case OP_octal_period: status = rm_cgt_octal_period(code, values, count, &period, NULL); put_number(period.found); put_number((double)period.start); put_number((double)period.period); break;
        case OP_hex_grundy: status = rm_cgt_hex_grundy(code, values, count, NULL); break;
        case OP_subtraction_grundy: status = rm_cgt_subtraction_grundy(set, a->n, values, count, NULL); break;
        default: status = rm_cgt_subtraction_period(set, a->n, &period, NULL); put_number((double)period.start); put_number((double)period.period); return status;
    }
    for (SIZE_T i = 0; i < count; ++i) { put_number(values[i]); } return status; }
static int signs_values(const Input *a, int8_t *signs) {
    for (SIZE_T i = 0; i < a->n; ++i) { const int64_t sign = (int64_t)a->v[i]; if (sign < -1 || sign > 1) { return 0; } signs[i] = (int8_t)sign; } return 1;
}
static int32_t surreal_call(Operation op, const Input *a, const Input *b, uint32_t count) {
    const SIZE_T offset = op == OP_simplest_between ? 1U : 0U;
    const rm_cgt_dyadic x = {(int64_t)a->v[offset], (uint32_t)a->v[offset + 1]}; const rm_cgt_dyadic y = {(int64_t)b->v[1], (uint32_t)b->v[2]};
    rm_cgt_dyadic value = {0}; rm_cgt_options options = {0}; int32_t status = 0; uint64_t birthday = 0;
    if (op != OP_from_sign_expansion && a->n != offset + 2) { return RM_CGT_INVALID_INPUT; }
    if (op == OP_birthday) { status = rm_cgt_birthday(&x, &birthday, NULL); put_integer(birthday, 0); return status; }
    if (op == OP_simplest_between) { if (b->n != 3 || a->v[0] > 1 || b->v[0] > 1) { return RM_CGT_INVALID_INPUT; } status = rm_cgt_simplest_between((int32_t)a->v[0], &x, (int32_t)b->v[0], &y, &value, NULL); }
    else if (op == OP_canonical_options) { status = rm_cgt_canonical_options(&x, &options, NULL); put_number(options.has_left); put_number(options.has_right); put_dyadic(options.left); put_dyadic(options.right); return status; }
    else {
        int8_t signs[8192] = {0}; SIZE_T length = 0; if (count > 8192) { return RM_CGT_INVALID_INPUT; }
        if (op == OP_sign_expansion) { status = rm_cgt_sign_expansion(&x, signs, count, &length, NULL); for (SIZE_T i = 0; i < length; ++i) { put_number(signs[i]); } return status; }
        if (!signs_values(a, signs)) { return RM_CGT_INVALID_INPUT; }
        status = rm_cgt_from_sign_expansion(signs, a->n, &value, NULL);
    }
    put_dyadic(value); return status; }
static int32_t graph_call(const Input *a) {
    if (a->n != 2) { return RM_CGT_INVALID_INPUT; }
    const rm_cgt_dyadic x = {(int64_t)a->v[0], (uint32_t)a->v[1]}; rm_cgt_thermograph graph = {0};
    const int32_t status = rm_cgt_thermograph_of_number(&x, &graph, NULL);
    put_dyadic(graph.mast); put_dyadic(graph.temperature); put_number((double)graph.left_len); put_number((double)graph.right_len);
    for (SIZE_T i = 0; i < graph.left_len; ++i) { put_dyadic(graph.left[i][0]); put_dyadic(graph.left[i][1]); }
    for (SIZE_T i = 0; i < graph.right_len; ++i) { put_dyadic(graph.right[i][0]); put_dyadic(graph.right[i][1]); } return status; }
static int32_t wythoff_call(Operation op, const Input *a, const Input *b) {
    if (a->n != 1 || (op != OP_wythoff_pair && b->n != 1)) { return RM_CGT_INVALID_INPUT; }
    rm_cgt_pair value = {0}; int32_t flag = 0; int32_t status = 0;
    if (op == OP_wythoff_pair) { status = rm_cgt_wythoff_pair(a->v[0], &value, NULL); }
    else if (op == OP_is_wythoff_p_position) { status = rm_cgt_is_wythoff_p_position(a->v[0], b->v[0], &flag, NULL); put_number(flag); return status; }
    else { status = rm_cgt_wythoff_winning_move(a->v[0], b->v[0], &value, NULL); put_number(value.found); }
    put_integer(value.a, 0); put_integer(value.b, 0); return status; }
static XLOPER12 *dispatch(Operation op, XLOPER12 *first, XLOPER12 *second, double length) {
    Input a = {0}; Input b = {0}; uint64_t count = 0; int kind = 1;
    if (op >= OP_octal_grundy && op <= OP_subtraction_period) { kind = op <= OP_hex_grundy ? 5 : 0; }
    if (op >= OP_birthday && op <= OP_thermograph_of_number) { kind = 3; if (op == OP_simplest_between) { kind = 4; } if (op == OP_from_sign_expansion) { kind = 2; } }
    written = 0;
    if (!integer(length, &count) || count > UINT32_MAX || !input_values(first, kind, &a) || (second != NULL && !input_values(second, kind, &b))) { return failure(RM_CGT_INVALID_INPUT); }
    int32_t status = 0;
    if (op <= OP_nim_inverse_128) { status = nim_call(op, &a, &b); }
    else if (op <= OP_lasker_nim_is_p_position) { status = position_call(op, &a, (uint32_t)count); }
    else if (op <= OP_subtraction_period) { status = game_call(op, &a, (uint32_t)count); }
    else if (op < OP_thermograph_of_number) { status = surreal_call(op, &a, &b, (uint32_t)count); }
    else if (op == OP_thermograph_of_number) { status = graph_call(&a); }
    else { status = wythoff_call(op, &a, &b); }
    return finish_result(status);
}
static XLOPER12 *version_text(void) {
    static _Thread_local XCHAR buffer[257];
    const int length = MultiByteToWideChar(CP_UTF8, 0, rm_cgt_version(), -1, buffer + 1, 256);
    if (length <= 1) { return failure(RM_CGT_UNKNOWN_ERROR); }
    buffer[0] = (XCHAR)(length - 1);
    output = (XLOPER12){.val.str = buffer, .xltype = xltypeStr}; return &output;
}
#define DECL_ZERO(name) __declspec(dllexport) XLOPER12 *xll_##name(void)
#define DECL_BLUE(name) __declspec(dllexport) XLOPER12 *xll_##name(XLOPER12 *input)
#define DECL_TREE(name) DECL_BLUE(name)
#define DECL_GRAPH(name) DECL_BLUE(name)
#define DECL_ONE(name) __declspec(dllexport) XLOPER12 *xll_##name(XLOPER12 *input)
#define DECL_TWO(name) __declspec(dllexport) XLOPER12 *xll_##name(XLOPER12 *input, XLOPER12 *other)
#define DECL_COUNT(name) __declspec(dllexport) XLOPER12 *xll_##name(XLOPER12 *input, double count)
#define UDF(name, id, shape, help) DECL_##shape(name);
#include "udf_list.h"
#undef UDF
#define CALL_ZERO(name) version_text()
#define CALL_BLUE(name) slice(input, BLUE)
#define CALL_TREE(name) slice(input, TREE)
#define CALL_GRAPH(name) slice(input, GRAPH)
#define CALL_ONE(name) dispatch(OP_##name, input, NULL, 0)
#define CALL_TWO(name) dispatch(OP_##name, input, other, 0)
#define CALL_COUNT(name) dispatch(OP_##name, input, NULL, count)
#define UDF(name, id, shape, help) DECL_##shape(name) { return CALL_##shape(name); }
#include "udf_list.h"
#undef UDF
__declspec(dllexport) int xlAutoOpen(void);
__declspec(dllexport) int xlAutoClose(void);
__declspec(dllexport) XLOPER12 *xlAddInManagerInfo12(const XLOPER12 *action);
static int registration(const XLOPER12 *module, const wchar_t *procedure, const wchar_t *type, const wchar_t *name, const wchar_t *help) {
    const wchar_t *arguments = L"range";
    if (wcscmp(type, TYPE_ZERO) == 0) { arguments = L""; }
    if (wcscmp(type, TYPE_TWO) == 0) { arguments = L"a,b"; }
    if (wcscmp(type, TYPE_COUNT) == 0) { arguments = L"range,count"; }
    XCHAR buffers[10][256];
    XLOPER12 fields[] = {*module, text(procedure, buffers[0]), text(type, buffers[1]), text(name, buffers[2]),
        text(arguments, buffers[3]), {.val.num = 1, .xltype = xltypeNum},
        text(L"ricemath cgt", buffers[4]), text(L"", buffers[5]), text(L"", buffers[6]), text(help, buffers[7]),
        text(help, buffers[8]), text(help, buffers[9])};
    XLOPER12 *args[12]; for (SIZE_T i = 0; i < 12; ++i) { args[i] = &fields[i]; }
    XLOPER12 result = {0};
    return Excel12v(xlfRegister, &result, 12, args) == xlretSuccess && result.xltype == xltypeNum;
}
int xlAutoOpen(void) {
    const HMODULE module = GetModuleHandleW(NULL);
    union { FARPROC address; ExcelCallback call; } entry = {.address = NULL};
    if (module != NULL) { entry.address = GetProcAddress(module, "MdCallBack12"); }
    callback = entry.call; if (callback == NULL) { return 0; }
    XLOPER12 name = {0}; if (Excel12v(xlGetName, &name, 0, NULL) != xlretSuccess) { return 0; }
    typedef struct { const wchar_t *procedure, *type, *name, *help; } Registration;
    static const Registration rows[] = {
#define UDF(function, id, shape, help) {L"xll_" L## #function, TYPE_##shape, L"CGT." L## #id, L##help},
#include "udf_list.h"
#undef UDF
    };
    int ok = 1;
    for (SIZE_T i = 0; i < sizeof(rows) / sizeof(*rows); ++i) { if (!registration(&name, rows[i].procedure, rows[i].type, rows[i].name, rows[i].help)) { ok = 0; } }
    XLOPER12 *args[] = {&name}; (void)Excel12v(xlFree, NULL, 1, args); return ok;
}
int xlAutoClose(void) { return 1; }
XLOPER12 *xlAddInManagerInfo12(const XLOPER12 *action) {
    static _Thread_local XCHAR buffer[256];
    if (action == NULL || action->xltype != xltypeNum || action->val.num != 1) { return failure(RM_CGT_UNKNOWN_ERROR); }
    output = text(L"ricemath cgt", buffer); return &output;
}
