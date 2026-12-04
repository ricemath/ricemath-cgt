/* Documentation checks included by harness.c so the gate uses the same build. */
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
