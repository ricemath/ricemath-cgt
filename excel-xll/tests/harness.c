/* Standalone Windows registration and UDF checks; no Excel installation needed. */
#include <windows.h>
#include <stdio.h>
#include <string.h>
#include "xll_abi.h"
#include "ricemath_cgt.h"
static unsigned registrations, failures, frees, coercions;
#define CHECK(test) do { if (!(test)) { ++failures; fprintf(stderr, "failed line %d: %s\n", __LINE__, #test); } } while (0)
static int same_text(const XLOPER12 *value, const wchar_t *text) {
    const size_t length = wcslen(text);
    return value != NULL && value->xltype == xltypeStr && value->val.str != NULL &&
        (size_t)value->val.str[0] == length && wmemcmp(value->val.str + 1, text, length) == 0;
}
__declspec(dllexport) int WINAPI MdCallBack12(int function, XLOPER12 *result, int count, XLOPER12 **args);
int WINAPI MdCallBack12(int function, XLOPER12 *result, int count, XLOPER12 **args) {
    static XCHAR module[] = L"\007harness";
    if (function == xlGetName) { result->xltype = xltypeStr; result->val.str = module; return xlretSuccess; }
    if (function == xlFree) { ++frees; return xlretSuccess; }
    if (function == xlCoerce && count == 2 && args != NULL) {
        ++coercions; *result = *args[0]; return xlretSuccess;
    }
    if (function == xlfRegister && count >= 11 && args != NULL) {
        unsigned matched = 0;
#define UDF(name, id, shape, help) if (same_text(args[1], L"xll_" L## #name)) { static unsigned seen; CHECK(++seen == 1); CHECK(same_text(args[2], TYPE_##shape)); CHECK(same_text(args[3], L"CGT." L## #id)); CHECK(same_text(args[6], L"ricemath cgt")); CHECK(same_text(args[9], L##help)); ++matched; }
#include "udf_list.h"
#undef UDF
        CHECK(matched == 1); ++registrations; result->xltype = xltypeNum; result->val.num = 1; return xlretSuccess;
    }
    return 1;
}
typedef XLOPER12 *(*SliceUdf)(XLOPER12 *);
typedef XLOPER12 *(*BinaryUdf)(double, double);
typedef int (*AutoFunction)(void);
typedef XLOPER12 *(*InfoFunction)(XLOPER12 *);
static FARPROC symbol(HMODULE library, const char *name) {
    FARPROC address = GetProcAddress(library, name); CHECK(address != NULL); return address;
}
int main(int argc, char **argv) {
    if (argc < 2) { return 2; }
    wchar_t path[1024];
    if (MultiByteToWideChar(CP_UTF8, 0, argv[1], -1, path, 1024) == 0) { return 2; }
    HMODULE library = LoadLibraryW(path);
    if (library == NULL) { fprintf(stderr, "LoadLibrary failed: %lu\n", GetLastError()); return 2; }
    union { FARPROC address; AutoFunction call; SliceUdf slice; BinaryUdf binary; InfoFunction info; } entry;
    entry.address = symbol(library, "xlAutoOpen"); if (entry.address == NULL) { return 2; }
    CHECK(entry.call() == 1); CHECK(registrations == 4); CHECK(frees == 1);
    XLOPER12 cells[3] = {{.val.num = 1, .xltype = xltypeNum}, {.val.num = 0, .xltype = xltypeNum}, {.val.num = 1, .xltype = xltypeNum}};
    XLOPER12 input = {.val.array = {cells, 1, 3}, .xltype = xltypeMulti};
    const uint8_t blue[] = {1, 0, 1}; const uint32_t parent[] = {0, 0, 1}, edges[] = {1, 0};
    rm_cgt_dyadic dyadic = {0}; uint64_t expected = 0;
    entry.address = symbol(library, "xll_blue_red_string_value"); if (entry.address == NULL) { return 2; }
    CHECK(rm_cgt_blue_red_string_value(blue, 3, &dyadic, NULL) == RM_CGT_OK);
    const XLOPER12 *result = entry.slice(&input);
    CHECK(result->xltype == xltypeMulti && result->val.array.rows == 1 && result->val.array.columns == 2);
    if (result->xltype == xltypeMulti && result->val.array.lparray != NULL) {
        CHECK(result->val.array.lparray[0].val.num == (double)dyadic.num); CHECK(result->val.array.lparray[1].val.num == (double)dyadic.exp);
    }
    cells[0].val.num = 2; CHECK(entry.slice(&input)->val.err == xlerrNum);
    cells[0] = (XLOPER12){.val.num = 0, .xltype = xltypeNum};
    entry.address = symbol(library, "xll_green_tree_value"); if (entry.address == NULL) { return 2; }
    CHECK(rm_cgt_green_tree_value(parent, 3, &expected, NULL) == RM_CGT_OK);
    result = entry.slice(&input); CHECK(result->xltype == xltypeNum && result->val.num == (double)expected);
    cells[0].val.num = 1; CHECK(entry.slice(&input)->val.err == xlerrNum);
    entry.address = symbol(library, "xll_green_graph_value"); if (entry.address == NULL) { return 2; }
    input.val.array.columns = 2;
    CHECK(rm_cgt_green_graph_value(edges, 2, &expected, NULL) == RM_CGT_OK);
    result = entry.slice(&input); CHECK(result->xltype == xltypeNum && result->val.num == (double)expected);
    input.val.array.columns = 3; CHECK(entry.slice(&input)->val.err == xlerrNum);
    entry.address = symbol(library, "xll_nim_product"); if (entry.address == NULL) { return 2; }
    CHECK(rm_cgt_nim_product(16, 16, &expected, NULL) == RM_CGT_OK);
    result = entry.binary(16, 16); CHECK(result->xltype == xltypeNum && result->val.num == (double)expected);
    CHECK(entry.binary(-1, 2)->val.err == xlerrNum); CHECK(entry.binary(0.5, 2)->val.err == xlerrNum);
    CHECK(entry.binary(18446744073709551616.0, 2)->val.err == xlerrNum);
    entry.address = symbol(library, "xlAddInManagerInfo12"); if (entry.address == NULL) { return 2; }
    input.xltype = xltypeNum; input.val.num = 1; CHECK(same_text(entry.info(&input), L"ricemath cgt"));
    entry.address = symbol(library, "xlAutoClose"); if (entry.address == NULL) { return 2; }
    CHECK(entry.call() == 1); CHECK(coercions >= 6); CHECK(frees == coercions + 1);
    CHECK(FreeLibrary(library) != 0);
    printf("XLL: %u registrations, %u coercions, %u failures\n", registrations, coercions, failures);
    return failures == 0 ? 0 : 1;
}
