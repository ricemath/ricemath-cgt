/* Exact C library results; build and output are documented in docs/c-api.md. */
#include "ricemath_cgt.h"
#include <inttypes.h>
#include <stdio.h>

int main(void)
{
    uint64_t scalar = 0;
    const uint32_t set[] = {1, 2};
    uint32_t values[400] = {0};
    const uint8_t blue[] = {1, 0, 1};
    const rm_cgt_dyadic lo = {1, 2};
    const rm_cgt_dyadic hi = {3, 2};
    const rm_cgt_dyadic three = {3, 0};
    rm_cgt_dyadic dyadic = {0, 0};
    rm_cgt_pair pair = {0, 0, 0};
    rm_cgt_period period = {0, 0, 0};
    rm_cgt_thermograph graph = {0};
    rm_cgt_error_detail detail = {0};
    int32_t code = 0;
    if (rm_cgt_nim_product(16, 16, &scalar, NULL) != 0) { return 1; }
    (void)printf("nim_product(16, 16): %" PRIu64 "\n", scalar);
    if (rm_cgt_nim_inverse(2, &scalar, NULL) != 0) { return 1; }
    (void)printf("nim_inverse(2): %" PRIu64 "\n", scalar);
    if (rm_cgt_subtraction_grundy(set, 2, values, 8, NULL) != 0) { return 1; }
    (void)printf("subtraction_grundy({1, 2}):");
    for (size_t i = 0; i < 8; ++i) { (void)printf(" %" PRIu32, values[i]); }
    (void)printf("\n");
    if (rm_cgt_octal_period("0.77", values, 400, &period, NULL) != 0 ||
        period.found != 1) { return 1; }
    (void)printf("octal_period(0.77): %zu %zu\n", period.start, period.period);
    if (rm_cgt_wythoff_pair(10, &pair, NULL) != 0) { return 1; }
    (void)printf("wythoff_pair(10): %" PRIu64 " %" PRIu64 "\n", pair.a, pair.b);
    if (rm_cgt_blue_red_string_value(blue, 3, &dyadic, NULL) != 0) { return 1; }
    (void)printf("blue_red_string_value({1, 0, 1}): %" PRId64 "/2^%" PRIu32 "\n",
                 dyadic.num, dyadic.exp);
    if (rm_cgt_simplest_between(1, &lo, 1, &hi, &dyadic, NULL) != 0) { return 1; }
    (void)printf("simplest_between(1/4, 3/4): %" PRId64 "/2^%" PRIu32 "\n",
                 dyadic.num, dyadic.exp);
    if (rm_cgt_thermograph_of_number(&hi, &graph, NULL) != 0) { return 1; }
    (void)printf("thermograph_of_number(3/4): mast %" PRId64 "/2^%" PRIu32
                 " temperature %" PRId64 "/2^%" PRIu32 "\n",
                 graph.mast.num, graph.mast.exp,
                 graph.temperature.num, graph.temperature.exp);
    code = rm_cgt_simplest_between(1, &three, 1, &three, &dyadic, &detail);
    (void)printf("error: code %" PRId32 " kind %" PRId32 " %s position %" PRId32 " (%s)\n",
                 code, rm_cgt_error_kind(code), rm_cgt_error_kind_name(code),
                 code / 256 - 1, detail.field);
    return code == 1025 ? 0 : 1;
}
