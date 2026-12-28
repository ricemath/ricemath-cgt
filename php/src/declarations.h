/* Made by tools/gen_php.py from capi/include/ricemath_cgt.h. Do not edit. */
typedef struct rm_cgt_error_detail {
    int32_t code;
    uint32_t set;
    uint64_t expected;
    uint64_t found;
    uint64_t index;
    double expected_value;
    double found_value;
    char field[32];
    char reason[128];
} rm_cgt_error_detail;
typedef struct rm_cgt_dyadic {
    int64_t num;
    uint32_t exp;
} rm_cgt_dyadic;
typedef struct rm_cgt_u128 {
    uint64_t lo;
    uint64_t hi;
} rm_cgt_u128;
typedef struct rm_cgt_pair {
    int32_t found;
    uint64_t a;
    uint64_t b;
} rm_cgt_pair;
typedef struct rm_cgt_nim_move {
    int32_t found;
    size_t heap;
    uint64_t size;
} rm_cgt_nim_move;
typedef struct rm_cgt_period {
    int32_t found;
    size_t start;
    size_t period;
} rm_cgt_period;
typedef struct rm_cgt_options {
    int32_t has_left;
    int32_t has_right;
    rm_cgt_dyadic left;
    rm_cgt_dyadic right;
} rm_cgt_options;
typedef struct rm_cgt_thermograph {
    rm_cgt_dyadic mast;
    rm_cgt_dyadic temperature;
    size_t left_len;
    size_t right_len;
    rm_cgt_dyadic left[32][2];
    rm_cgt_dyadic right[32][2];
} rm_cgt_thermograph;
int32_t rm_cgt_nim_product(uint64_t a, uint64_t b, uint64_t *out, rm_cgt_error_detail *detail);
int32_t rm_cgt_nim_square(uint64_t a, uint64_t *out, rm_cgt_error_detail *detail);
int32_t rm_cgt_nim_power(uint64_t a, uint64_t e, uint64_t *out, rm_cgt_error_detail *detail);
int32_t rm_cgt_nim_inverse(uint64_t a, uint64_t *out, rm_cgt_error_detail *detail);
int32_t rm_cgt_nim_sqrt(uint64_t a, uint64_t *out, rm_cgt_error_detail *detail);
int32_t rm_cgt_nim_trace(uint64_t a, uint64_t *out, rm_cgt_error_detail *detail);
int32_t rm_cgt_nim_order(uint64_t a, uint64_t *out, rm_cgt_error_detail *detail);
int32_t rm_cgt_wythoff_pair(uint64_t k, rm_cgt_pair *out, rm_cgt_error_detail *detail);
int32_t rm_cgt_is_wythoff_p_position(uint64_t a, uint64_t b, int32_t *out, rm_cgt_error_detail *detail);
int32_t rm_cgt_wythoff_winning_move(uint64_t a, uint64_t b, rm_cgt_pair *out, rm_cgt_error_detail *detail);
int32_t rm_cgt_birthday(const rm_cgt_dyadic *x, uint64_t *out, rm_cgt_error_detail *detail);
int32_t rm_cgt_nim_winning_move(const uint64_t *heaps, size_t heaps_len, rm_cgt_nim_move *out, rm_cgt_error_detail *detail);
int32_t rm_cgt_misere_nim_is_p_position(const uint64_t *heaps, size_t heaps_len, int32_t *out, rm_cgt_error_detail *detail);
int32_t rm_cgt_moore_nim_is_p_position(const uint64_t *heaps, size_t heaps_len, uint32_t k, int32_t *out, rm_cgt_error_detail *detail);
int32_t rm_cgt_subtraction_grundy(const uint32_t *set, size_t set_len, uint32_t *out, size_t out_len, rm_cgt_error_detail *detail);
int32_t rm_cgt_subtraction_period(const uint32_t *set, size_t set_len, rm_cgt_period *out, rm_cgt_error_detail *detail);
int32_t rm_cgt_octal_grundy(const char *code, uint32_t *out, size_t out_len, rm_cgt_error_detail *detail);
int32_t rm_cgt_octal_period(const char *code, uint32_t *out, size_t out_len, rm_cgt_period *period, rm_cgt_error_detail *detail);
int32_t rm_cgt_blue_red_string_value(const uint8_t *blue, size_t blue_len, rm_cgt_dyadic *out, rm_cgt_error_detail *detail);
int32_t rm_cgt_green_tree_value(const uint32_t *parent, size_t parent_len, uint64_t *out, rm_cgt_error_detail *detail);
int32_t rm_cgt_simplest_between(int32_t has_lo, const rm_cgt_dyadic *lo, int32_t has_hi, const rm_cgt_dyadic *hi, rm_cgt_dyadic *out, rm_cgt_error_detail *detail);
int32_t rm_cgt_sign_expansion(const rm_cgt_dyadic *x, int8_t *out, size_t out_len, size_t *len, rm_cgt_error_detail *detail);
int32_t rm_cgt_from_sign_expansion(const int8_t *signs, size_t signs_len, rm_cgt_dyadic *out, rm_cgt_error_detail *detail);
int32_t rm_cgt_canonical_options(const rm_cgt_dyadic *x, rm_cgt_options *out, rm_cgt_error_detail *detail);
int32_t rm_cgt_thermograph_of_number(const rm_cgt_dyadic *x, rm_cgt_thermograph *out, rm_cgt_error_detail *detail);
int32_t rm_cgt_green_graph_value(const uint32_t *edges, size_t edges_len, uint64_t *out, rm_cgt_error_detail *detail);
int32_t rm_cgt_nim_discrete_log(uint64_t base, uint64_t a, uint64_t *out, rm_cgt_error_detail *detail);
int32_t rm_cgt_nim_is_primitive(uint64_t a, int32_t *out, rm_cgt_error_detail *detail);
int32_t rm_cgt_nim_product_128(uint64_t a_lo, uint64_t a_hi, uint64_t b_lo, uint64_t b_hi, rm_cgt_u128 *out, rm_cgt_error_detail *detail);
int32_t rm_cgt_nim_square_128(uint64_t a_lo, uint64_t a_hi, rm_cgt_u128 *out, rm_cgt_error_detail *detail);
int32_t rm_cgt_nim_power_128(uint64_t a_lo, uint64_t a_hi, uint64_t e_lo, uint64_t e_hi, rm_cgt_u128 *out, rm_cgt_error_detail *detail);
int32_t rm_cgt_nim_inverse_128(uint64_t a_lo, uint64_t a_hi, rm_cgt_u128 *out, rm_cgt_error_detail *detail);
int32_t rm_cgt_staircase_nim_winning_move(const uint64_t *coins, size_t coins_len, rm_cgt_nim_move *out, rm_cgt_error_detail *detail);
int32_t rm_cgt_lasker_nim_grundy(uint64_t n, uint64_t *out, rm_cgt_error_detail *detail);
int32_t rm_cgt_lasker_nim_is_p_position(const uint64_t *heaps, size_t heaps_len, int32_t *out, rm_cgt_error_detail *detail);
int32_t rm_cgt_hex_grundy(const char *code, uint32_t *out, size_t out_len, rm_cgt_error_detail *detail);
int32_t rm_cgt_error_kind(int32_t code);
const char * rm_cgt_error_kind_name(int32_t code);
const char * rm_cgt_version(void);
