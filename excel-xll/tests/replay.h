#ifndef RM_CGT_XLL_REPLAY_H
#define RM_CGT_XLL_REPLAY_H
#include <windows.h> // IWYU pragma: keep
#include <minwindef.h>
#include <libloaderapi.h>
#include <stdio.h>
#include "xll_abi.h"
int xll_replay(HMODULE library, const char *path);
#ifdef RM_CGT_XLL_REPLAY_IMPLEMENTATION
/* Replay native result slots through exported Excel entry points. */
#include <inttypes.h>
#include <errno.h>
#include <stdlib.h>
#include <string.h>
#include <wchar.h>
#include <winnls.h>
#include <stringapiset.h>
#include "ricemath_cgt.h"
typedef XLOPER12 *(*ZeroUdf)(void);
typedef XLOPER12 *(*OneUdf)(XLOPER12 *);
typedef XLOPER12 *(*TwoUdf)(XLOPER12 *, XLOPER12 *);
typedef XLOPER12 *(*CountUdf)(XLOPER12 *, double);
static XLOPER12 operand(double value, int raw, XCHAR *buffer) {
    if (!raw) { const XLOPER12 cell = {.val.num = value, .xltype = xltypeNum}; return cell; }
    uint64_t bits = 0; memcpy(&bits, &value, sizeof(bits));
    char digits[32]; const int length = (raw == 2 ? snprintf(digits, sizeof(digits), "%" PRId64, (int64_t)bits) : snprintf(digits, sizeof(digits), "%" PRIu64, bits));
    buffer[0] = (XCHAR)length; for (int i = 0; i < length; ++i) { buffer[i + 1] = (XCHAR)digits[i]; }
    const XLOPER12 cell = {.val.str = buffer, .xltype = xltypeStr}; return cell; }
static size_t slots(char *text, double *values) {
    size_t count = 0; char *next = NULL;
    if (strcmp(text, "-") == 0) { return 0; }
    for (const char *part = strtok_r(text, ",", &next); part != NULL && count < 8192; part = strtok_r(NULL, ",", &next)) {
        char *end = NULL; const uint64_t bits = strtoull(part, &end, 16);
        if (strlen(part) != 16 || *end != '\0') { return 8193; }
        memcpy(&values[count++], &bits, sizeof(bits));
    }
    return count; }
static XLOPER12 range(XLOPER12 *cells, size_t count) { const XLOPER12 result = {.val.array = {cells, 1, (int32_t)count}, .xltype = xltypeMulti}; return result; }
static int input_raw(unsigned id, size_t i) {
    const int dyadic = id == 27 || id == 29 || id == 31 || id == 32;
    if ((dyadic && i == 0) || (id == 28 && (i == 1 || i == 4))) { return 2; }
    return (id >= 3 && id <= 21 && id != 18) || id >= 34 || (id == 18 && i > 0);
}
static XLOPER12 *invoke(HMODULE library, const char *name, unsigned id, double *args, size_t count) {
    char symbol_name[128]; (void)snprintf(symbol_name, sizeof(symbol_name), "xll_%s", name);
    union { FARPROC address; OneUdf one; TwoUdf two; CountUdf sized; } call = {.address = GetProcAddress(library, symbol_name)};
    if (call.address == NULL) { return NULL; }
    static XLOPER12 cells[8192]; static XCHAR buffers[8192][32];
    for (size_t i = 0; i < count; ++i) {
        const int raw = input_raw(id, i);
        cells[i] = operand(args[i], raw, buffers[i]);
    }
    static XLOPER12 first; static XLOPER12 second; first = range(cells, count);
    if (id == 2) { first.val.array.rows = (int32_t)(count / 2); first.val.array.columns = 2; }
    if (id == 3 || id == 5 || id == 10 || id == 35 || id == 36 || id == 12 || id == 14 || id == 28) {
        size_t split = 1; if (id == 28) { split = 3; } if (id == 12 || id == 14) { split = 2; }
        first = range(cells, split); second = range(cells + split, count - split); return call.two(&first, &second);
    }
    if (id == 18 || (id >= 22 && id <= 25)) {
        first = range(cells + 1, count - 1); return call.sized(&first, args[0]);
    }
    if (id == 29) { first = range(cells, 2); return call.sized(&first, args[2]); }
    return call.one(&first); }
static int raw_output(unsigned id, size_t i) {
    if (id == 0 || id == 28 || id == 30) { return i == 0 ? 2 : 0; }
    if (id == 31) { return i == 2 || i == 4 ? 2 : 0; }
    if (id == 32) { return (i < 4 || i >= 6) && i % 2 == 0 ? 2 : 0; }
    return id == 1 || id == 2 || (id >= 3 && id <= 15 && id != 11) || id == 20 || id == 27 || id == 34 || ((id == 16 || id == 19) && i == 2) || (id == 36 && i > 0);
}
static int numeric_slot(double x, int raw, uint64_t wanted) { uint64_t actual = 0; if (raw) { if (!(x >= -9007199254740991.0 && x <= 9007199254740991.0) || (raw == 1 && x < 0)) { return 0; } const int64_t value = (int64_t)x; if ((double)value != x) { return 0; } actual = (uint64_t)value; } else { memcpy(&actual, &x, sizeof(actual)); } return actual == wanted; }
static int equal_slot(const XLOPER12 *cell, double expected, int raw) {
    uint64_t actual = 0; uint64_t wanted = 0; memcpy(&wanted, &expected, sizeof(wanted));
    if (cell->xltype == xltypeNum) { return numeric_slot(cell->val.num, raw, wanted); }
    if (raw == 0 || cell->xltype != xltypeStr || cell->val.str == NULL || cell->val.str[0] > 21) { return 0; }
    char digits[32] = {0}; for (size_t i = 0; i < (size_t)cell->val.str[0]; ++i) { digits[i] = (char)cell->val.str[i + 1]; }
    if (raw == 1 && digits[0] == '-') { return 0; } char *end = NULL; errno = 0; actual = raw == 2 ? (uint64_t)strtoll(digits, &end, 10) : strtoull(digits, &end, 10); return errno == 0 && end != digits && *end == '\0' && actual == wanted;
}
static const char *const required[] = {
#define UDF(name, id, shape, help) #name,
#include "udf_list.h"
#undef UDF
};
#define UDF_COUNT (sizeof(required) / sizeof(*required))
static unsigned valid_rows[UDF_COUNT];
static size_t row_index(const char *name) { for (size_t i = 0; i < UDF_COUNT; ++i) { if (strcmp(name, required[i]) == 0) { return i; } } return UDF_COUNT; }
static int coverage(HMODULE library) {
    FILE *header = fopen("capi/include/ricemath_cgt.h", "r"); if (header == NULL) { return 1; }
    char line[1024]; unsigned missing = 0;
    while (fgets(line, sizeof(line), header) != NULL) {
        if (strncmp(line, "int32_t rm_cgt_", 15) != 0) { continue; }
        char *end = strchr(line + 15, '('); if (end == NULL) { ++missing; continue; } *end = '\0';
        if (strcmp(line + 15, "error_kind") == 0) { continue; }
        if (row_index(line + 15) == UDF_COUNT) { fprintf(stderr, "missing UDF row: rm_cgt_%s\n", line + 15); ++missing; }
    }
    (void)fclose(header);
    for (size_t i = 0; i < UDF_COUNT; ++i) { char name[128]; (void)snprintf(name, sizeof(name), "xll_%s", required[i]); if (GetProcAddress(library, name) == NULL) { fprintf(stderr, "missing export: %s\n", name); ++missing; } }
    return missing != 0; }
static int compare_result(const XLOPER12 *result, unsigned id, int32_t status, const double *expected, size_t count) {
    if (status != 0) { const int32_t error = (status % 256 == 1 || status % 256 == 2) ? xlerrNum : xlerrValue; return result->xltype == xltypeErr && result->val.err == error; }
    if (result->xltype != xltypeMulti) { return count == 1 && equal_slot(result, expected[0], raw_output(id, 0)); }
    if (result->val.array.rows != 1 || result->val.array.columns != (int32_t)count) { return 0; }
    if (count != 0 && result->val.array.lparray == NULL) { return 0; }
    for (size_t i = 0; i < count; ++i) { if (!equal_slot(&result->val.array.lparray[i], expected[i], raw_output(id, i))) { return 0; } } return 1;
}
static int replay_row(HMODULE library, char **fields) {
    static double args[8192]; static double expected[8192];
    const size_t na = slots(fields[4], args); const size_t ne = slots(fields[5], expected);
    if (na > 8192 || ne > 8192) { return 0; }
    const size_t index = row_index(fields[2]); const unsigned id = (unsigned)strtoul(fields[1], NULL, 10);
    if (index == UDF_COUNT) { return -1; }
    if (id != index + (index > 32 ? 1U : 0U)) { return 0; }
    const XLOPER12 *result = invoke(library, fields[2], id, args, na); if (result == NULL) { return 0; }
    const int32_t status = (int32_t)strtol(fields[6], NULL, 10);
    const int same = compare_result(result, id, status, expected, ne); if (same && status == 0) { ++valid_rows[index]; } return same;
}
/* Given the C version, when the zero-argument UDF runs twice, then its text matches. */
static int replay_version(HMODULE library) {
    union { FARPROC address; ZeroUdf call; } entry = {.address = GetProcAddress(library, "xll_version")};
    wchar_t expected[256] = {0};
    const int length = MultiByteToWideChar(CP_UTF8, 0, rm_cgt_version(), -1, expected, 256);
    const size_t index = row_index("version");
    if (entry.address == NULL || length <= 1 || index == UDF_COUNT) { return 0; }
    for (unsigned i = 0; i < 2; ++i) {
        const XLOPER12 *result = entry.call();
        if (result == NULL || result->xltype != xltypeStr || result->val.str == NULL ||
            result->val.str[0] != length - 1 || wmemcmp(result->val.str + 1, expected, (size_t)(length - 1)) != 0) { return 0; }
    }
    ++valid_rows[index]; return 1;
}
static int replay(HMODULE library, const char *path) {
    FILE *stream = fopen(path, "r"); if (stream == NULL) { fprintf(stderr, "missing results: %s\n", path); return 1; }
    static char line[300000]; unsigned rows = 0; unsigned skipped = 0; unsigned differences = 0; unsigned end_count = 0; int ended = 0;
    while (fgets(line, sizeof(line), stream) != NULL) {
        if (strncmp(line, "END ", 4) == 0) { end_count = (unsigned)strtoul(line + 4, NULL, 10); ended = 1; break; }
        char *fields[9]; char *next = NULL; size_t n = 0;
        for (char *part = strtok_r(line, "\t\r\n", &next); part != NULL && n < 9; part = strtok_r(NULL, "\t\r\n", &next)) { fields[n++] = part; }
        ++rows; const int same = n == 8 && strcmp(fields[0], "R") == 0 ? replay_row(library, fields) : 0;
        if (same < 0) { ++skipped; continue; }
        if (!same && ++differences <= 10) { fprintf(stderr, "replay difference at row %u\n", rows); }
    }
    (void)fclose(stream);
    if (!replay_version(library)) { fprintf(stderr, "version replay differs\n"); ++differences; }
    for (size_t i = 0; i < UDF_COUNT; ++i) { if (valid_rows[i] == 0) { fprintf(stderr, "no valid replay: %s\n", required[i]); ++differences; } }
    printf("XLL replay: %u rows, %u skipped, %u differences\n", rows, skipped, differences);
    return differences != 0 || !ended || rows != end_count; }
int xll_replay(HMODULE library, const char *path) { const int missing = coverage(library); return replay(library, path) || missing; }
#endif
#endif
