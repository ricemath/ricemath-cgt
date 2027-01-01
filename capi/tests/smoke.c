/* C99 checks of the public ABI, results, full status codes and output preservation. */
#include "ricemath_cgt.h"
#include <stdio.h>
#include <string.h>

static int failures = 0;
static unsigned int checks = 0;
static void check(int ok, const char *text)
{
    ++checks;
    if (!ok) {
        (void)fprintf(stderr, "FAILED: %s\n", text);
        failures = 1;
    }
}
#define CHECK(x) check((x), #x)

static void valid_calls(void)
{
    uint64_t scalar = 0;
    int32_t boolean = 0;
    const uint64_t heaps[] = {1, 2};
    const uint32_t set[] = {1};
    const uint32_t parent[] = {0};
    const uint8_t blue[] = {1, 0};
    const uint32_t edges[] = {0, 1, 1, 2, 2, 0};
    uint32_t values[400] = {0};
    int8_t signs[8] = {0};
    size_t len = 0;
    const rm_cgt_dyadic zero = {0, 0};
    const rm_cgt_dyadic large_integer = {INT64_C(9007199254740993), 0};
    const rm_cgt_dyadic number = {-39, 3};
    rm_cgt_dyadic dyadic = {0, 0};
    rm_cgt_pair pair = {0, 0, 0};
    rm_cgt_nim_move move = {0, 0, 0};
    rm_cgt_period period = {0, 0, 0};
    rm_cgt_options options = {0, 0, {0, 0}, {0, 0}};
    rm_cgt_thermograph graph = {0};
    CHECK(rm_cgt_staircase_nim_winning_move(heaps, 2, &move, NULL) == 0);
    CHECK(move.found == 1 && move.heap == 0 && move.size == 1);
    CHECK(rm_cgt_lasker_nim_grundy(3, &scalar, NULL) == 0); CHECK(scalar == 4);
    CHECK(rm_cgt_lasker_nim_is_p_position(heaps, 0, &boolean, NULL) == 0); CHECK(boolean == 1);
    CHECK(rm_cgt_hex_grundy("0.1", values, 2, NULL) == 0); CHECK(values[1] == 1);
    CHECK(rm_cgt_nim_product(2, 3, &scalar, NULL) == 0); CHECK(scalar == 1);
    CHECK(rm_cgt_nim_square(2, &scalar, NULL) == 0); CHECK(scalar == 3);
    CHECK(rm_cgt_nim_power(2, 3, &scalar, NULL) == 0); CHECK(scalar == 1);
    CHECK(rm_cgt_nim_inverse(2, &scalar, NULL) == 0); CHECK(scalar == 3);
    CHECK(rm_cgt_nim_sqrt(3, &scalar, NULL) == 0); CHECK(scalar == 2);
    CHECK(rm_cgt_nim_trace(0, &scalar, NULL) == 0); CHECK(scalar == 0);
    CHECK(rm_cgt_nim_order(2, &scalar, NULL) == 0); CHECK(scalar == 3);
    CHECK(rm_cgt_wythoff_pair(1, &pair, NULL) == 0);
    CHECK(pair.found == 1 && pair.a == 1 && pair.b == 2);
    CHECK(rm_cgt_is_wythoff_p_position(1, 2, &boolean, NULL) == 0); CHECK(boolean == 1);
    CHECK(rm_cgt_wythoff_winning_move(1, 2, &pair, NULL) == 0); CHECK(pair.found == 0);
    CHECK(rm_cgt_birthday(&zero, &scalar, NULL) == 0); CHECK(scalar == 0);
    /* Integer and dyadic inputs never pass through a floating conversion. */
    CHECK(rm_cgt_birthday(&large_integer, &scalar, NULL) == 0);
    CHECK(scalar == UINT64_C(9007199254740993));
    CHECK(rm_cgt_nim_winning_move(heaps, 2, &move, NULL) == 0);
    CHECK(move.found == 1 && move.heap == 1 && move.size == 1);
    CHECK(rm_cgt_misere_nim_is_p_position(heaps, 2, &boolean, NULL) == 0);
    CHECK(rm_cgt_moore_nim_is_p_position(heaps, 2, 1, &boolean, NULL) == 0);
    CHECK(rm_cgt_subtraction_grundy(set, 1, values, 400, NULL) == 0);
    CHECK(rm_cgt_subtraction_period(set, 1, &period, NULL) == 0);
    CHECK(rm_cgt_octal_grundy("0.77", values, 400, NULL) == 0);
    CHECK(rm_cgt_octal_period("0.77", values, 400, &period, NULL) == 0);
    CHECK(period.found == 1 && period.start == 71 && period.period == 12);
    CHECK(rm_cgt_blue_red_string_value(blue, 2, &dyadic, NULL) == 0);
    CHECK(rm_cgt_green_tree_value(parent, 1, &scalar, NULL) == 0);
    CHECK(rm_cgt_green_graph_value(edges, 6, &scalar, NULL) == 0); CHECK(scalar == 1);
    CHECK(rm_cgt_green_graph_value(edges, 5, &scalar, NULL) == 257); CHECK(scalar == 1);
    CHECK(rm_cgt_green_graph_value(NULL, 0, &scalar, NULL) == 259);
    CHECK(rm_cgt_simplest_between(0, &zero, 0, &zero, &dyadic, NULL) == 0);
    CHECK(dyadic.num == 0 && dyadic.exp == 0);
    CHECK(rm_cgt_sign_expansion(&number, signs, 8, &len, NULL) == 0);
    CHECK(len == 8 && signs[5] == 1);
    CHECK(rm_cgt_from_sign_expansion(signs, len, &dyadic, NULL) == 0);
    CHECK(dyadic.num == number.num && dyadic.exp == number.exp);
    CHECK(rm_cgt_canonical_options(&zero, &options, NULL) == 0);
    CHECK(options.has_left == 0 && options.has_right == 0);
    CHECK(rm_cgt_thermograph_of_number(&zero, &graph, NULL) == 0); CHECK(graph.left_len == 1);
}

static void invalid_calls(void)
{
    uint64_t scalar = 42;
    int32_t boolean = 42;
    const uint64_t heaps[] = {1, 2};
    const uint8_t blue[] = {2};
    uint32_t values[400] = {0};
    int8_t signs[8] = {0};
    size_t len = 42;
    const rm_cgt_dyadic bad = {1, 63};
    const rm_cgt_dyadic three = {3, 0};
    const rm_cgt_dyadic number = {-39, 3};
    rm_cgt_dyadic dyadic = {42, 1};
    rm_cgt_pair pair = {42, 43, 44};
    CHECK(rm_cgt_nim_inverse(0, &scalar, NULL) == 257); CHECK(scalar == 42);
    CHECK(rm_cgt_wythoff_pair(UINT64_MAX, &pair, NULL) == 2);
    CHECK(pair.found == 42 && pair.a == 43 && pair.b == 44);
    CHECK(rm_cgt_moore_nim_is_p_position(heaps, 2, 0, &boolean, NULL) == 769); CHECK(boolean == 42);
    CHECK(rm_cgt_octal_grundy("0.8", values, 400, NULL) == 257);
    CHECK(rm_cgt_blue_red_string_value(blue, 1, &dyadic, NULL) == 257);
    CHECK(dyadic.num == 42 && dyadic.exp == 1);
    CHECK(rm_cgt_birthday(&bad, &scalar, NULL) == 257); CHECK(scalar == 42);
    CHECK(rm_cgt_simplest_between(1, &three, 1, &three, &dyadic, NULL) == 1025);
    CHECK(dyadic.num == 42 && dyadic.exp == 1);
    CHECK(rm_cgt_simplest_between(2, &three, 0, &three, &dyadic, NULL) == 257);
    CHECK(dyadic.num == 42 && dyadic.exp == 1);
    CHECK(rm_cgt_simplest_between(0, &three, 2, &three, &dyadic, NULL) == 769);
    CHECK(dyadic.num == 42 && dyadic.exp == 1);
    CHECK(rm_cgt_sign_expansion(&number, signs, 7, &len, NULL) == 513); CHECK(len == 42);
    CHECK(rm_cgt_nim_product(2, 3, NULL, NULL) == 771);
    CHECK(rm_cgt_misere_nim_is_p_position(NULL, 0, &boolean, NULL) == 259); CHECK(boolean == 42);
    CHECK(rm_cgt_subtraction_grundy(values, 0, NULL, 0, NULL) == 771);
    CHECK(rm_cgt_octal_period("0.77", values, 400, NULL, NULL) == 1027);
    CHECK(rm_cgt_sign_expansion(&number, signs, 8, NULL, NULL) == 1027);
    CHECK(rm_cgt_simplest_between(0, NULL, 0, &three, &dyadic, NULL) == 515);
    CHECK(dyadic.num == 42 && dyadic.exp == 1);
    CHECK(rm_cgt_simplest_between(0, &three, 0, NULL, &dyadic, NULL) == 1027);
    CHECK(dyadic.num == 42 && dyadic.exp == 1);
    CHECK(rm_cgt_simplest_between(0, &three, 0, &three, NULL, NULL) == 1283);
}

/* Buffer contract. For sign_expansion, out_len must be at least birthday(x); a shorter buffer
 * (including length 0) gives status 513 (InvalidInput, position of out), writes nothing, and leaves
 * len unchanged. For the Grundy calls out_len is the count of values wanted: any count (including
 * 0) succeeds and exactly out_len entries are written. A longer buffer is never written past the
 * length written. Canaries around each caller buffer must survive. */
#define PAD 4
#define CANARY32 0xA5A5A5A5u
#define CANARY8 ((int8_t)0x5A)

static int guard32(const uint32_t *raw, size_t n, size_t used)
{
    size_t i;
    for (i = 0; i < PAD; ++i) {
        if (raw[i] != CANARY32) {
            return 0;
        }
    }
    for (i = PAD + used; i < PAD + n + PAD; ++i) {
        if (raw[i] != CANARY32) {
            return 0;
        }
    }
    return 1;
}

static void fill32(uint32_t *raw, size_t count)
{
    size_t i;
    for (i = 0; i < count; ++i) {
        raw[i] = CANARY32;
    }
}

static void grundy_buffers(size_t n)
{
    const uint32_t set[] = {1, 2};
    uint32_t raw[PAD + 8 + PAD];
    rm_cgt_period period;
    fill32(raw, PAD + 8 + PAD);
    CHECK(rm_cgt_subtraction_grundy(set, 2, raw + PAD, n, NULL) == 0);
    CHECK(guard32(raw, 8, n));
    fill32(raw, PAD + 8 + PAD);
    CHECK(rm_cgt_octal_grundy("0.77", raw + PAD, n, NULL) == 0);
    CHECK(guard32(raw, 8, n));
    fill32(raw, PAD + 8 + PAD);
    CHECK(rm_cgt_hex_grundy("0.1", raw + PAD, n, NULL) == 0);
    CHECK(guard32(raw, 8, n));
    fill32(raw, PAD + 8 + PAD);
    period.found = -7;
    period.start = 13;
    period.period = 17;
    CHECK(rm_cgt_octal_period("0.77", raw + PAD, n, &period, NULL) == 0);
    CHECK(period.found == 0);
    CHECK(guard32(raw, 8, n));
}

static int guard8(const int8_t *raw, size_t from, size_t to)
{
    size_t i;
    for (i = from; i < to; ++i) {
        if (raw[i] != CANARY8) {
            return 0;
        }
    }
    return 1;
}

static int all_signs(const int8_t *signs, size_t count)
{
    size_t i;
    for (i = 0; i < count; ++i) {
        if (signs[i] != 1 && signs[i] != -1) {
            return 0;
        }
    }
    return 1;
}

static void sign_buffer(size_t buf_len)
{
    const rm_cgt_dyadic number = {-39, 3};
    int8_t sraw[PAD + 12 + PAD];
    size_t len = 42;
    size_t i;
    int32_t code;
    for (i = 0; i < PAD + 12 + PAD; ++i) {
        sraw[i] = CANARY8;
    }
    code = rm_cgt_sign_expansion(&number, sraw + PAD, buf_len, &len, NULL);
    CHECK(guard8(sraw, 0, PAD));
    if (buf_len >= 8) {
        CHECK(guard8(sraw, PAD + 8, PAD + 12 + PAD));
        CHECK(code == 0);
        CHECK(len == 8);
        CHECK(all_signs(sraw + PAD, 8));
    } else {
        CHECK(guard8(sraw, PAD, PAD + 12 + PAD));
        CHECK(code == 513);
        CHECK(len == 42);
    }
}

static void buffer_contract(void)
{
    /* length fields: exact (8), longer (12) and short (7, 0) buffers */
    static const size_t lens[] = {8, 12, 7, 0};
    size_t n;
    for (n = 0; n <= 8; n += 4) {
        grundy_buffers(n);
    }
    for (n = 0; n < 4; ++n) {
        sign_buffer(lens[n]);
    }
}

static void error_details(void)
{
    rm_cgt_error_detail detail;
    const char zero[128] = {0};
    uint64_t out = 42;
    CHECK(sizeof(rm_cgt_error_detail) == 208);
    CHECK(offsetof(rm_cgt_error_detail, code) == 0);
    CHECK(offsetof(rm_cgt_error_detail, set) == 4);
    CHECK(offsetof(rm_cgt_error_detail, expected) == 8);
    CHECK(offsetof(rm_cgt_error_detail, found) == 16);
    CHECK(offsetof(rm_cgt_error_detail, index) == 24);
    CHECK(offsetof(rm_cgt_error_detail, expected_value) == 32);
    CHECK(offsetof(rm_cgt_error_detail, found_value) == 40);
    CHECK(offsetof(rm_cgt_error_detail, field) == 48);
    CHECK(offsetof(rm_cgt_error_detail, reason) == 80);
    CHECK(rm_cgt_nim_inverse(0, &out, &detail) == 257);
    CHECK(detail.code == 257 && detail.set == 0);
    CHECK(strcmp(detail.field, "a") == 0);
    CHECK(detail.reason[0] != '\0');
    CHECK(rm_cgt_nim_inverse(2, &out, &detail) == 0);
    CHECK(detail.code == 0 && detail.set == 0);
    CHECK(detail.expected == 0 && detail.found == 0 && detail.index == 0);
    CHECK(detail.expected_value == 0.0 && detail.found_value == 0.0);
    CHECK(memcmp(detail.field, zero, sizeof(detail.field)) == 0);
    CHECK(memcmp(detail.reason, zero, sizeof(detail.reason)) == 0);
}

int main(void)
{
    if (sizeof(void *) == 8) {
        CHECK(sizeof(rm_cgt_dyadic) == 16); CHECK(sizeof(rm_cgt_pair) == 24);
        CHECK(sizeof(rm_cgt_nim_move) == 24); CHECK(sizeof(rm_cgt_period) == 24);
        CHECK(sizeof(rm_cgt_options) == 40); CHECK(sizeof(rm_cgt_thermograph) == 2096);
    }
    if (failures == 0) { valid_calls(); }
    invalid_calls();
    error_details();
    buffer_contract();
    CHECK(rm_cgt_error_kind(769) == 1);
    CHECK(strcmp(rm_cgt_error_kind_name(0), "ok") == 0);
    CHECK(strcmp(rm_cgt_error_kind_name(769), "invalid_input") == 0);
    CHECK(strcmp(rm_cgt_error_kind_name(2), "no_value") == 0);
    CHECK(strcmp(rm_cgt_error_kind_name(771), "null_pointer") == 0);
    CHECK(strcmp(rm_cgt_error_kind_name(4), "panic") == 0);
    CHECK(strcmp(rm_cgt_error_kind_name(5), "unknown_error") == 0);
    CHECK(strcmp(rm_cgt_error_kind_name(99), "unknown") == 0);
    CHECK(rm_cgt_version()[0] != '\0');
    (void)printf("%u checks\n", checks);
    return failures;
}
