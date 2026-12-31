/* Standalone Windows registration and UDF checks; no Excel installation needed. */
#include <windows.h> // IWYU pragma: keep
#include <minwindef.h>
#include <libloaderapi.h>
#include <basetsd.h>
#include <stdint.h>
#include <stddef.h>
#include <wchar.h>
#include <stdio.h>
#include <string.h>
#include <winnls.h>
#include <stringapiset.h>
#include <errhandlingapi.h>
#include "xll_abi.h"
#include "ricemath_cgt.h"
static unsigned registrations, failures, frees, coercions;
static void check(int passed, int line, const char *expression) {
    if (!passed) { ++failures; fprintf(stderr, "failed line %d: %s\n", line, expression); }
}
#define CHECK(test) check((test), __LINE__, #test)
static int is_error(const XLOPER12 *value, int32_t error) {
    return value != NULL && value->xltype == xltypeErr && value->val.err == error;
}
static int same_text(const XLOPER12 *value, const wchar_t *text) {
    const SIZE_T length = wcslen(text);
    return value != NULL && value->xltype == xltypeStr && value->val.str != NULL &&
        (SIZE_T)value->val.str[0] == length && wmemcmp(value->val.str + 1, text, length) == 0;
}
__declspec(dllexport) int WINAPI MdCallBack12(int function, int count, XLOPER12 **args, XLOPER12 *result);
int WINAPI MdCallBack12(int function, int count, XLOPER12 **args, XLOPER12 *result) {
    static XCHAR module[] = L"\007harness";
    if (function == xlGetName) { result->xltype = xltypeStr; result->val.str = module; return xlretSuccess; }
    if (function == xlFree) { ++frees; return xlretSuccess; }
    if (function == xlCoerce && count == 2 && args != NULL) {
        ++coercions; *result = *args[0]; return xlretSuccess;
    }
    if (function == xlfRegister && count >= 11 && args != NULL) {
        typedef struct { const wchar_t *procedure, *type, *name, *help; unsigned seen; } Row;
        static Row rows[] = {
#define UDF(name, id, shape, help) {L"xll_" L## #name, TYPE_##shape, L"CGT." L## #id, L##help, 0},
#include "udf_list.h"
#undef UDF
        };
        unsigned matched = 0;
        for (SIZE_T i = 0; i < sizeof(rows) / sizeof(*rows); ++i) {
            Row *row = &rows[i];
            if (!same_text(args[1], row->procedure)) { continue; }
            CHECK(++row->seen == 1); CHECK(same_text(args[2], row->type)); CHECK(same_text(args[3], row->name));
            if (wcscmp(row->type, TYPE_ZERO) == 0) { CHECK(same_text(args[4], L"")); }
            CHECK(same_text(args[6], L"ricemath cgt")); CHECK(same_text(args[9], row->help)); ++matched;
        }
        CHECK(matched == 1); ++registrations; result->xltype = xltypeNum; result->val.num = 1; return xlretSuccess;
    }
    return 1;
}
typedef XLOPER12 *(*SliceUdf)(XLOPER12 *);
typedef XLOPER12 *(*ZeroUdf)(void);
typedef int (*AutoFunction)(void);
typedef XLOPER12 *(*InfoFunction)(XLOPER12 *);
static FARPROC symbol(HMODULE library, const char *name) {
    FARPROC address = GetProcAddress(library, name); CHECK(address != NULL); return address;
}
#define RM_CGT_XLL_REPLAY_IMPLEMENTATION
#include "replay.h"
/* Documentation checks inlined into harness.c so the gate builds one translation unit. */
typedef struct { char lines[4][256]; } DocsExample;
static int docs_format(const XLOPER12 *value, const char *label, char *line, size_t capacity) {
    if (value == NULL) { return 0; }
    int used = snprintf(line, capacity, "%s:", label);
    if (used < 0 || (size_t)used >= capacity) { return 0; }
    if (value->xltype == xltypeErr) {
        const char *error = value->val.err == xlerrNum ? "#NUM!" : "#VALUE!";
        const int n = snprintf(line + used, capacity - (size_t)used, " %s", error);
        return n >= 0 && (size_t)n < capacity - (size_t)used;
    }
    const int multi = value->xltype == xltypeMulti;
    const XLOPER12 *cells = multi ? value->val.array.lparray : value;
    const int32_t count = multi ? value->val.array.columns : 1;
    if (cells == NULL || count < 1 || count > 3 || (multi && value->val.array.rows != 1)) { return 0; }
    for (int32_t i = 0; i < count; ++i) {
        if (cells[i].xltype != xltypeNum) { return 0; }
        const int n = snprintf(line + used, capacity - (size_t)used, " %.12g", cells[i].val.num);
        if (n < 0 || (size_t)n >= capacity - (size_t)used) { return 0; }
        used += n;
    }
    return 1;
}
static int docs_examples(HMODULE library, DocsExample *example) {
    union { FARPROC address; OneUdf one; TwoUdf two; } call;
    XLOPER12 cells[] = {{.val.num = 16, .xltype = xltypeNum}, {.val.num = 3, .xltype = xltypeNum}, {.val.num = 2, .xltype = xltypeNum}};
    XLOPER12 input = range(cells, 1);
    call.address = symbol(library, "xll_nim_product");
    if (call.address == NULL || !docs_format(call.two(&input, &input), "CGT.NIM_PRODUCT(16, 16)", example->lines[0], 256)) { return 0; }
    input = range(cells + 1, 2);
    call.address = symbol(library, "xll_birthday");
    if (call.address == NULL || !docs_format(call.one(&input), "CGT.BIRTHDAY([3, 2])", example->lines[1], 256)) { return 0; }
    cells[0].val.num = 10; input = range(cells, 1);
    call.address = symbol(library, "xll_wythoff_pair");
    if (call.address == NULL || !docs_format(call.one(&input), "CGT.WYTHOFF_PAIR(10)", example->lines[2], 256)) { return 0; }
    cells[0].val.num = 0;
    call.address = symbol(library, "xll_nim_inverse");
    return call.address != NULL && docs_format(call.one(&input), "CGT.NIM_INVERSE(0)", example->lines[3], 256);
}
static int docs_line(FILE *file, char *line, size_t capacity) {
    if (fgets(line, (int)capacity, file) == NULL) { return 0; }
    line[strcspn(line, "\r\n")] = '\0'; return 1;
}
/* Given the guide, when checked, then every registered Excel ID has a table row. */
static int docs_functions(FILE *file) {
    typedef struct { const char *row; unsigned seen; } DocRow;
    DocRow rows[] = {
#define UDF(name, id, shape, help) {"| `CGT." #id "` |", 0},
#include "udf_list.h"
#undef UDF
    };
    char line[2048];
    while (docs_line(file, line, sizeof(line))) {
        for (size_t i = 0; i < sizeof(rows) / sizeof(*rows); ++i) {
            if (strncmp(line, rows[i].row, strlen(rows[i].row)) == 0) { ++rows[i].seen; }
        }
    }
    for (size_t i = 0; i < sizeof(rows) / sizeof(*rows); ++i) {
        if (rows[i].seen != 1) { fprintf(stderr, "XLL docs: expected one function row: %s (found %u)\n", rows[i].row, rows[i].seen); return 0; }
    }
    return !ferror(file);
}
/* Given an edited example, when compared, then report the first differing line. */
static int docs_compare(FILE *file, const DocsExample *example) {
    const char *marker = "<!-- expected output of the XLL harness example -->";
    char line[2048] = {0};
    while (docs_line(file, line, sizeof(line)) && strcmp(line, marker) != 0) { }
    if (strcmp(line, marker) != 0 || !docs_line(file, line, sizeof(line)) || strcmp(line, "```text") != 0) {
        fprintf(stderr, "XLL docs: missing example marker or text block\n"); return 0;
    }
    for (size_t i = 0; i < 4; ++i) {
        if (!docs_line(file, line, sizeof(line))) { line[0] = '\0'; }
        if (strcmp(line, example->lines[i]) != 0) {
            fprintf(stderr, "XLL docs example line %u differs:\n  document: %s\n  harness:  %s\n", (unsigned)i + 1, line, example->lines[i]); return 0;
        }
    }
    if (!docs_line(file, line, sizeof(line)) || strcmp(line, "```") != 0) {
        fprintf(stderr, "XLL docs: expected closing fence after example line 4, found: %s\n", line); return 0;
    }
    return 1;
}
/* Given the repository root, when the harness runs, then the guide matches the XLL. */
static int xll_docs(HMODULE library) {
    DocsExample example = {0};
    if (!docs_examples(library, &example)) { fprintf(stderr, "XLL docs: example UDF failed\n"); return 1; }
    for (size_t i = 0; i < 4; ++i) { puts(example.lines[i]); }
    FILE *file = fopen("docs/excel-xll.md", "r");
    if (file == NULL) { fprintf(stderr, "XLL docs: cannot open docs/excel-xll.md\n"); return 1; }
    const int functions_ok = docs_functions(file);
    const int example_ok = fseek(file, 0, SEEK_SET) == 0 && docs_compare(file, &example);
    const int close_ok = fclose(file) == 0;
    return functions_ok && example_ok && close_ok ? 0 : 1;
}
static void check_binary(TwoUdf call, uint64_t expected) {
    const double inputs[] = {16, -1, 0.5, 18446744073709551616.0};
    for (SIZE_T i = 0; i < 4; ++i) {
        XLOPER12 cell = {.val.num = inputs[i], .xltype = xltypeNum}; XLOPER12 left = {.val.array = {&cell, 1, 1}, .xltype = xltypeMulti};
        const XLOPER12 *result = call(&left, &left); if (i == 0) { CHECK(result->xltype == xltypeNum && result->val.num == (double)expected); } else { CHECK(is_error(result, xlerrNum)); }
    }
}
/* Given integer text, when parsed, then preserve limits and reject non-digit input. */
static void check_integer_text(HMODULE library) {
    union { FARPROC address; OneUdf one; } call = {.address = symbol(library, "xll_lasker_nim_grundy")}; if (call.address == NULL) { return; }
    const wchar_t *const inputs[] = {L"18446744073709551615", L"18446744073709551616", L"-1", L"1.0", L"+1", L"", L" 1"};
    for (SIZE_T i = 0; i < sizeof(inputs) / sizeof(*inputs); ++i) {
        XCHAR buffer[32]; const SIZE_T n = wcslen(inputs[i]); buffer[0] = (XCHAR)n;
        for (SIZE_T j = 0; j < n; ++j) { buffer[j + 1] = inputs[i][j]; }
        XLOPER12 cell = {.val.str = buffer, .xltype = xltypeStr}; XLOPER12 input = range(&cell, 1);
        uint64_t expected = 0; CHECK(rm_cgt_lasker_nim_grundy(UINT64_MAX, &expected, NULL) == 0);
        double bits = 0; memcpy(&bits, &expected, sizeof(bits)); const XLOPER12 *result = call.one(&input); CHECK(i == 0 ? equal_slot(result, bits, 1) : is_error(result, xlerrNum));
    }
    XLOPER12 cell = {.val.num = 9007199254740992.0, .xltype = xltypeNum}; XLOPER12 input = range(&cell, 1); CHECK(is_error(call.one(&input), xlerrNum));
    call.address = symbol(library, "xll_nim_square"); CHECK(is_error(call.one(&input), xlerrNum));
}
/* Given the C version, when the zero-argument UDF runs twice, then its text matches. */
static void check_version(HMODULE library) {
    union { FARPROC address; ZeroUdf call; } entry = {.address = symbol(library, "xll_version")};
    if (entry.address == NULL) { return; }
    wchar_t expected[256] = {0};
    CHECK(MultiByteToWideChar(CP_UTF8, 0, rm_cgt_version(), -1, expected, 256) > 1);
    CHECK(same_text(entry.call(), expected));
    CHECK(same_text(entry.call(), expected));
}
int main(int argc, char **argv) {
    if (argc < 3) { return 2; }
    wchar_t path[1024];
    if (MultiByteToWideChar(CP_UTF8, 0, argv[1], -1, path, 1024) == 0) { return 2; }
    HMODULE library = LoadLibraryW(path);
    if (library == NULL) { fprintf(stderr, "LoadLibrary failed: %lu\n", GetLastError()); return 2; }
    union { FARPROC address; AutoFunction call; SliceUdf slice; TwoUdf two; InfoFunction info; } entry;
    entry.address = symbol(library, "xlAutoOpen"); if (entry.address == NULL) { return 2; }
    CHECK(entry.call() == 1); CHECK(registrations == 37); CHECK(frees == 1);
    check_version(library);
    XLOPER12 cells[3] = {{.val.num = 1, .xltype = xltypeNum}, {.val.num = 0, .xltype = xltypeNum}, {.val.num = 1, .xltype = xltypeNum}};
    XLOPER12 input = {.val.array = {cells, 1, 3}, .xltype = xltypeMulti};
    const uint8_t blue[] = {1, 0, 1}; const uint32_t parent[] = {0, 0, 1}; const uint32_t edges[] = {1, 0};
    rm_cgt_dyadic dyadic = {0}; uint64_t expected = 0;
    entry.address = symbol(library, "xll_blue_red_string_value"); if (entry.address == NULL) { return 2; }
    CHECK(rm_cgt_blue_red_string_value(blue, 3, &dyadic, NULL) == RM_CGT_OK);
    const XLOPER12 *result = entry.slice(&input);
    CHECK(result->xltype == xltypeMulti && result->val.array.rows == 1 && result->val.array.columns == 2);
    if (result->xltype == xltypeMulti && result->val.array.lparray != NULL) {
        CHECK(result->val.array.lparray[0].val.num == (double)dyadic.num); CHECK(result->val.array.lparray[1].val.num == (double)dyadic.exp);
    }
    cells[0].val.num = 2; CHECK(is_error(entry.slice(&input), xlerrNum));
    cells[0] = (XLOPER12){.val.num = 0, .xltype = xltypeNum};
    entry.address = symbol(library, "xll_green_tree_value"); if (entry.address == NULL) { return 2; }
    CHECK(rm_cgt_green_tree_value(parent, 3, &expected, NULL) == RM_CGT_OK);
    result = entry.slice(&input); CHECK(result->xltype == xltypeNum && result->val.num == (double)expected);
    cells[0].val.num = 1; CHECK(is_error(entry.slice(&input), xlerrNum));
    entry.address = symbol(library, "xll_green_graph_value"); if (entry.address == NULL) { return 2; }
    input.val.array.columns = 2;
    CHECK(rm_cgt_green_graph_value(edges, 2, &expected, NULL) == RM_CGT_OK);
    result = entry.slice(&input); CHECK(result->xltype == xltypeNum && result->val.num == (double)expected);
    input.val.array.columns = 3; CHECK(is_error(entry.slice(&input), xlerrNum));
    input.val.array.rows = 513; CHECK(is_error(entry.slice(&input), xlerrNum));
    input.val.array.rows = -1; CHECK(is_error(entry.slice(&input), xlerrNum));
    CHECK(is_error(entry.slice(NULL), xlerrValue));
    entry.address = symbol(library, "xll_nim_product"); if (entry.address == NULL) { return 2; }
    CHECK(rm_cgt_nim_product(16, 16, &expected, NULL) == RM_CGT_OK);
    check_binary(entry.two, expected);
    entry.address = symbol(library, "xlAddInManagerInfo12"); if (entry.address == NULL) { return 2; }
    input.xltype = xltypeNum; input.val.num = 1; CHECK(same_text(entry.info(&input), L"ricemath cgt"));
    entry.address = symbol(library, "xlAutoClose"); if (entry.address == NULL) { return 2; }
    CHECK(entry.call() == 1); CHECK(coercions >= 6); CHECK(frees == coercions + 1);
    check_integer_text(library);
    CHECK(xll_replay(library, argv[2]) == 0);
    CHECK(xll_docs(library) == 0);
    CHECK(FreeLibrary(library) != 0);
    printf("XLL: %u registrations, %u coercions, %u failures\n", registrations, coercions, failures);
    return failures == 0 ? 0 : 1;
}
