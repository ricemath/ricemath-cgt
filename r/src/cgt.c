/* .Call layer of the R package ricemath.cgt. One entry point, cgt_call(name, args), that calls the
 * C library of capi/ (header ricemath_cgt.h). Whole numbers above 2^53 cross as decimal text. */
#include <R.h>
#include <Rinternals.h>
#include <R_ext/Rdynload.h>
#include <errno.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include "ricemath_cgt.h"

#define A(i) VECTOR_ELT(args, (i))
#define IS(n) (strcmp(name, (n)) == 0)

static SEXP chr1(const char *s) { return Rf_ScalarString(Rf_mkChar(s)); }

static SEXP named_list(int n, const char *const *names, SEXP *vals)
{
    SEXP out = PROTECT(Rf_allocVector(VECSXP, n));
    SEXP nm = PROTECT(Rf_allocVector(STRSXP, n));
    for (int i = 0; i < n; i++) {
        SET_VECTOR_ELT(out, i, vals[i]);
        SET_STRING_ELT(nm, i, Rf_mkChar(names[i]));
    }
    Rf_setAttrib(out, R_NamesSymbol, nm);
    UNPROTECT(2);
    return out;
}

static SEXP failure(int code, const char *kind, const char *field, const char *reason)
{
    static const char *const names[] = {"code", "kind", "field", "reason", "position"};
    SEXP v[5];
    int pos = code >= 256 ? code / 256 - 1 : -1;
    SEXP out;
    v[0] = PROTECT(Rf_ScalarInteger(code));
    v[1] = PROTECT(chr1(kind));
    v[2] = PROTECT(chr1(field));
    v[3] = PROTECT(chr1(reason));
    v[4] = PROTECT(Rf_ScalarInteger(pos));
    out = PROTECT(named_list(5, names, v));
    Rf_setAttrib(out, R_ClassSymbol, chr1("cgt_failure"));
    UNPROTECT(6);
    return out;
}

static SEXP bad_input(const char *field, const char *reason)
{
    return failure(1, "invalid_input", field, reason);
}

static SEXP library_failure(int32_t code, const rm_cgt_error_detail *d)
{
    return failure(code, rm_cgt_error_kind_name(code), d->field, d->reason);
}

/* ---- decimal text and 64-bit and 128-bit whole numbers ---- */

static int parse_u64(SEXP s, uint64_t *out)
{
    const char *t;
    char *end = NULL;
    if (TYPEOF(s) != STRSXP || Rf_length(s) != 1) return 0;
    t = CHAR(STRING_ELT(s, 0));
    if (t[0] < '0' || t[0] > '9') return 0;
    errno = 0;
    *out = (uint64_t)strtoull(t, &end, 10);
    return errno == 0 && end != t && *end == '\0';
}

static int parse_u128(SEXP s, uint64_t *lo, uint64_t *hi)
{
    const char *t;
    if (TYPEOF(s) != STRSXP || Rf_length(s) != 1) return 0;
    t = CHAR(STRING_ELT(s, 0));
    if (t[0] == '\0') return 0;
    *lo = 0;
    *hi = 0;
    for (; *t != '\0'; t++) {
        uint64_t p0, p1, carry;
        if (*t < '0' || *t > '9') return 0;
        p0 = (*lo & 0xFFFFFFFFu) * 10u + (uint64_t)(*t - '0');
        p1 = (*lo >> 32) * 10u + (p0 >> 32);
        carry = p1 >> 32;
        *lo = (p1 << 32) | (p0 & 0xFFFFFFFFu);
        if (*hi > (UINT64_MAX - carry) / 10u) return 0;
        *hi = *hi * 10u + carry;
    }
    return 1;
}

static SEXP u64_text(uint64_t v)
{
    char buf[32];
    (void)snprintf(buf, sizeof buf, "%llu", (unsigned long long)v);
    return chr1(buf);
}

static SEXP u128_text(rm_cgt_u128 v)
{
    uint32_t limb[4];
    char buf[48];
    int n = 46;
    int nonzero = 1;
    limb[0] = (uint32_t)(v.hi >> 32);
    limb[1] = (uint32_t)(v.hi & 0xFFFFFFFFu);
    limb[2] = (uint32_t)(v.lo >> 32);
    limb[3] = (uint32_t)(v.lo & 0xFFFFFFFFu);
    buf[47] = '\0';
    buf[46] = '0';
    while (nonzero) {
        uint64_t rem = 0;
        nonzero = 0;
        for (int i = 0; i < 4; i++) {
            uint64_t cur = (rem << 32) | limb[i];
            limb[i] = (uint32_t)(cur / 10u);
            rem = cur % 10u;
            if (limb[i] != 0) nonzero = 1;
        }
        buf[n] = (char)('0' + rem);
        if (nonzero) n--;
    }
    return chr1(buf + n);
}

/* ---- dyadic rationals as text "n" or "n/d" with d a power of two ---- */

static int parse_dyadic(SEXP s, rm_cgt_dyadic *out)
{
    const char *t;
    char *end = NULL;
    long long num;
    if (TYPEOF(s) != STRSXP || Rf_length(s) != 1) return 0;
    t = CHAR(STRING_ELT(s, 0));
    errno = 0;
    num = strtoll(t, &end, 10);
    if (errno != 0 || end == t) return 0;
    out->num = (int64_t)num;
    out->exp = 0;
    if (*end == '/') {
        unsigned long long d;
        t = end + 1;
        if (*t < '0' || *t > '9') return 0;
        errno = 0;
        d = strtoull(t, &end, 10);
        if (errno != 0 || d == 0 || (d & (d - 1u)) != 0) return 0;
        while (d > 1u) {
            d >>= 1;
            out->exp++;
        }
    }
    return *end == '\0';
}

static SEXP dyadic_text(rm_cgt_dyadic d)
{
    char buf[64];
    if (d.exp == 0 || d.exp > 63)
        (void)snprintf(buf, sizeof buf, "%lld", (long long)d.num);
    else
        (void)snprintf(buf, sizeof buf, "%lld/%llu", (long long)d.num, 1ULL << d.exp);
    return chr1(buf);
}

/* ---- vectors and results ---- */

static int u64_vec(SEXP s, uint64_t **out, size_t *len)
{
    R_xlen_t n;
    if (TYPEOF(s) != STRSXP) return 0;
    n = XLENGTH(s);
    *len = (size_t)n;
    *out = (uint64_t *)R_alloc((size_t)n + 1, sizeof(uint64_t));
    for (R_xlen_t i = 0; i < n; i++) {
        SEXP one = PROTECT(Rf_ScalarString(STRING_ELT(s, i)));
        int ok = parse_u64(one, *out + i);
        UNPROTECT(1);
        if (!ok) return 0;
    }
    return 1;
}

static int u32_vec(SEXP s, uint32_t **out, size_t *len)
{
    R_xlen_t n;
    const double *x;
    if (TYPEOF(s) != REALSXP) return 0;
    n = XLENGTH(s);
    x = REAL(s);
    *len = (size_t)n;
    *out = (uint32_t *)R_alloc((size_t)n + 1, sizeof(uint32_t));
    for (R_xlen_t i = 0; i < n; i++) {
        if (!(x[i] >= 0 && x[i] <= 4294967295.0) || x[i] != (double)(uint32_t)x[i]) return 0;
        (*out)[i] = (uint32_t)x[i];
    }
    return 1;
}

static int count_arg(SEXP s, size_t *out)
{
    if (TYPEOF(s) != REALSXP || Rf_length(s) != 1) return 0;
    if (!(REAL(s)[0] >= 0 && REAL(s)[0] <= 1e7) || REAL(s)[0] != (double)(size_t)REAL(s)[0]) return 0;
    *out = (size_t)REAL(s)[0];
    return 1;
}

static SEXP u32_result(const uint32_t *v, size_t n)
{
    SEXP out = PROTECT(Rf_allocVector(REALSXP, (R_xlen_t)n));
    for (size_t i = 0; i < n; i++) REAL(out)[i] = (double)v[i];
    UNPROTECT(1);
    return out;
}

static SEXP move_result(rm_cgt_nim_move m)
{
    static const char *const names[] = {"heap", "size"};
    SEXP v[2];
    SEXP out;
    if (!m.found) return R_NilValue;
    v[0] = PROTECT(Rf_ScalarReal((double)m.heap));
    v[1] = PROTECT(u64_text(m.size));
    out = named_list(2, names, v);
    UNPROTECT(2);
    return out;
}

static SEXP pair_result(rm_cgt_pair p)
{
    static const char *const names[] = {"a", "b"};
    SEXP v[2];
    SEXP out;
    if (!p.found) return R_NilValue;
    v[0] = PROTECT(u64_text(p.a));
    v[1] = PROTECT(u64_text(p.b));
    out = named_list(2, names, v);
    UNPROTECT(2);
    return out;
}

static SEXP period_result(rm_cgt_period p)
{
    static const char *const names[] = {"start", "period"};
    SEXP v[2];
    SEXP out;
    if (!p.found) return R_NilValue;
    v[0] = PROTECT(Rf_ScalarReal((double)p.start));
    v[1] = PROTECT(Rf_ScalarReal((double)p.period));
    out = named_list(2, names, v);
    UNPROTECT(2);
    return out;
}

static SEXP wall_result(const rm_cgt_dyadic (*pts)[2], size_t n)
{
    SEXP m = PROTECT(Rf_allocMatrix(STRSXP, (int)n, 2));
    for (size_t i = 0; i < n; i++) {
        SEXP t = PROTECT(dyadic_text(pts[i][0]));
        SEXP v = PROTECT(dyadic_text(pts[i][1]));
        SET_STRING_ELT(m, (R_xlen_t)i, STRING_ELT(t, 0));
        SET_STRING_ELT(m, (R_xlen_t)(i + n), STRING_ELT(v, 0));
        UNPROTECT(2);
    }
    UNPROTECT(1);
    return m;
}

#define BAD(f, r) return bad_input((f), (r))
#define DETAIL rm_cgt_error_detail d
#define RUN(call) do { int32_t code_; memset(&d, 0, sizeof d); code_ = (call); \
    if (code_ != 0) return library_failure(code_, &d); } while (0)

static SEXP unary_u64(const char *name, SEXP args)
{
    uint64_t a, out = 0;
    int32_t flag = 0;
    DETAIL;
    if (!parse_u64(A(0), &a)) BAD("a", "a must be a whole number from 0 to 2^64 - 1");
    if (IS("nim_square")) RUN(rm_cgt_nim_square(a, &out, &d));
    else if (IS("nim_inverse")) RUN(rm_cgt_nim_inverse(a, &out, &d));
    else if (IS("nim_sqrt")) RUN(rm_cgt_nim_sqrt(a, &out, &d));
    else if (IS("nim_trace")) RUN(rm_cgt_nim_trace(a, &out, &d));
    else if (IS("nim_order")) RUN(rm_cgt_nim_order(a, &out, &d));
    else if (IS("lasker_nim_grundy")) RUN(rm_cgt_lasker_nim_grundy(a, &out, &d));
    else {
        RUN(rm_cgt_nim_is_primitive(a, &flag, &d));
        return Rf_ScalarLogical(flag);
    }
    return u64_text(out);
}

static SEXP binary_u64(const char *name, SEXP args)
{
    uint64_t a, b, out = 0;
    int32_t flag = 0;
    rm_cgt_pair pr = {0, 0, 0};
    DETAIL;
    if (!parse_u64(A(0), &a)) BAD("a", "a must be a whole number from 0 to 2^64 - 1");
    if (!parse_u64(A(1), &b)) BAD("b", "b must be a whole number from 0 to 2^64 - 1");
    if (IS("nim_product")) RUN(rm_cgt_nim_product(a, b, &out, &d));
    else if (IS("nim_power")) RUN(rm_cgt_nim_power(a, b, &out, &d));
    else if (IS("nim_discrete_log")) RUN(rm_cgt_nim_discrete_log(a, b, &out, &d));
    else if (IS("is_wythoff_p_position")) {
        RUN(rm_cgt_is_wythoff_p_position(a, b, &flag, &d));
        return Rf_ScalarLogical(flag);
    } else {
        RUN(rm_cgt_wythoff_winning_move(a, b, &pr, &d));
        return pair_result(pr);
    }
    return u64_text(out);
}

static SEXP wide(const char *name, SEXP args)
{
    uint64_t al, ah, bl = 0, bh = 0;
    rm_cgt_u128 out = {0, 0};
    DETAIL;
    if (!parse_u128(A(0), &al, &ah)) BAD("a", "a must be a whole number from 0 to 2^128 - 1");
    if (IS("nim_product_128") || IS("nim_power_128")) {
        if (!parse_u128(A(1), &bl, &bh)) BAD("b", "the second input must be a whole number from 0 to 2^128 - 1");
    }
    if (IS("nim_product_128")) RUN(rm_cgt_nim_product_128(al, ah, bl, bh, &out, &d));
    else if (IS("nim_power_128")) RUN(rm_cgt_nim_power_128(al, ah, bl, bh, &out, &d));
    else if (IS("nim_square_128")) RUN(rm_cgt_nim_square_128(al, ah, &out, &d));
    else RUN(rm_cgt_nim_inverse_128(al, ah, &out, &d));
    return u128_text(out);
}

static SEXP heaps_fn(const char *name, SEXP args)
{
    uint64_t *h;
    size_t n;
    int32_t flag = 0;
    rm_cgt_nim_move mv = {0, 0, 0};
    DETAIL;
    if (!u64_vec(A(0), &h, &n)) BAD("heaps", "heaps must be whole numbers from 0 to 2^64 - 1");
    if (IS("nim_winning_move")) {
        RUN(rm_cgt_nim_winning_move(h, n, &mv, &d));
        return move_result(mv);
    }
    if (IS("staircase_nim_winning_move")) {
        RUN(rm_cgt_staircase_nim_winning_move(h, n, &mv, &d));
        return move_result(mv);
    }
    if (IS("misere_nim_is_p_position")) RUN(rm_cgt_misere_nim_is_p_position(h, n, &flag, &d));
    else if (IS("lasker_nim_is_p_position")) RUN(rm_cgt_lasker_nim_is_p_position(h, n, &flag, &d));
    else {
        double k = Rf_length(A(1)) == 1 && TYPEOF(A(1)) == REALSXP ? REAL(A(1))[0] : -1;
        if (!(k >= 0 && k <= 4294967295.0) || k != (double)(uint32_t)k)
            BAD("k", "k must be a whole number from 0 to 2^32 - 1");
        RUN(rm_cgt_moore_nim_is_p_position(h, n, (uint32_t)k, &flag, &d));
    }
    return Rf_ScalarLogical(flag);
}

static SEXP games(const char *name, SEXP args)
{
    uint32_t *s = NULL;
    size_t n = 0, cap = 0;
    uint32_t *out;
    rm_cgt_period per = {0, 0, 0};
    const char *code = NULL;
    int is_octal = IS("octal_grundy") || IS("octal_period") || IS("hex_grundy");
    DETAIL;
    if (is_octal) {
        if (TYPEOF(A(0)) != STRSXP || Rf_length(A(0)) != 1) BAD("code", "code must be one text value");
        code = CHAR(STRING_ELT(A(0), 0));
    } else if (!u32_vec(A(0), &s, &n)) {
        BAD("set", "set must be whole numbers from 0 to 2^32 - 1");
    }
    if (IS("subtraction_period")) {
        RUN(rm_cgt_subtraction_period(s, n, &per, &d));
        return period_result(per);
    }
    if (!count_arg(A(1), &cap)) BAD("n", "n must be a whole number from 0 to 10000000");
    out = (uint32_t *)R_alloc(cap + 1, sizeof(uint32_t));
    if (IS("subtraction_grundy")) RUN(rm_cgt_subtraction_grundy(s, n, out, cap, &d));
    else if (IS("octal_grundy")) RUN(rm_cgt_octal_grundy(code, out, cap, &d));
    else if (IS("hex_grundy")) RUN(rm_cgt_hex_grundy(code, out, cap, &d));
    else {
        RUN(rm_cgt_octal_period(code, out, cap, &per, &d));
        return period_result(per);
    }
    return u32_result(out, cap);
}

static SEXP surreal(const char *name, SEXP args)
{
    rm_cgt_dyadic x = {0, 0}, y = {0, 0}, r = {0, 0};
    uint64_t u = 0;
    DETAIL;
    if (IS("simplest_between")) {
        int has_lo = Rf_length(A(0)) > 0, has_hi = Rf_length(A(1)) > 0;
        if (has_lo && !parse_dyadic(A(0), &x)) BAD("lo", "lo must be a dyadic rational such as 3/8");
        if (has_hi && !parse_dyadic(A(1), &y)) BAD("hi", "hi must be a dyadic rational such as 3/8");
        RUN(rm_cgt_simplest_between(has_lo, &x, has_hi, &y, &r, &d));
        return dyadic_text(r);
    }
    if (IS("from_sign_expansion")) {
        size_t n;
        int8_t *sg;
        const char *t;
        if (TYPEOF(A(0)) != STRSXP || Rf_length(A(0)) != 1) BAD("signs", "signs must be one text value");
        t = CHAR(STRING_ELT(A(0), 0));
        n = strlen(t);
        sg = (int8_t *)R_alloc(n + 1, 1);
        for (size_t i = 0; i < n; i++) {
            if (t[i] != '+' && t[i] != '-') BAD("signs", "signs may hold only + and -");
            sg[i] = t[i] == '+' ? 1 : -1;
        }
        RUN(rm_cgt_from_sign_expansion(sg, n, &r, &d));
        return dyadic_text(r);
    }
    if (!parse_dyadic(A(0), &x)) BAD("x", "x must be a dyadic rational such as 3/8");
    if (IS("birthday")) {
        RUN(rm_cgt_birthday(&x, &u, &d));
        return u64_text(u);
    }
    if (IS("sign_expansion")) {
        size_t cap, len = 0;
        int8_t *sg;
        char *txt;
        if (!count_arg(A(1), &cap)) BAD("n", "n must be a whole number from 0 to 10000000");
        sg = (int8_t *)R_alloc(cap + 1, 1);
        RUN(rm_cgt_sign_expansion(&x, sg, cap, &len, &d));
        txt = R_alloc(len + 1, 1);
        for (size_t i = 0; i < len; i++) txt[i] = sg[i] > 0 ? '+' : '-';
        txt[len] = '\0';
        return chr1(txt);
    }
    if (IS("canonical_options")) {
        static const char *const names[] = {"left", "right"};
        rm_cgt_options o;
        SEXP v[2];
        SEXP out;
        memset(&o, 0, sizeof o);
        RUN(rm_cgt_canonical_options(&x, &o, &d));
        v[0] = PROTECT(o.has_left ? dyadic_text(o.left) : R_NilValue);
        v[1] = PROTECT(o.has_right ? dyadic_text(o.right) : R_NilValue);
        out = named_list(2, names, v);
        UNPROTECT(2);
        return out;
    }
    {
        static const char *const names[] = {"mast", "temperature", "left", "right"};
        rm_cgt_thermograph *t = (rm_cgt_thermograph *)R_alloc(1, sizeof *t);
        SEXP v[4];
        SEXP out;
        memset(t, 0, sizeof *t);
        RUN(rm_cgt_thermograph_of_number(&x, t, &d));
        v[0] = PROTECT(dyadic_text(t->mast));
        v[1] = PROTECT(dyadic_text(t->temperature));
        v[2] = PROTECT(wall_result((const rm_cgt_dyadic (*)[2])t->left, t->left_len));
        v[3] = PROTECT(wall_result((const rm_cgt_dyadic (*)[2])t->right, t->right_len));
        out = named_list(4, names, v);
        UNPROTECT(4);
        return out;
    }
}

static SEXP hackenbush(const char *name, SEXP args)
{
    uint64_t out = 0;
    DETAIL;
    if (IS("blue_red_string_value")) {
        rm_cgt_dyadic r = {0, 0};
        const char *t;
        size_t n;
        uint8_t *b;
        if (TYPEOF(A(0)) != STRSXP || Rf_length(A(0)) != 1) BAD("blue", "the string must be one text value");
        t = CHAR(STRING_ELT(A(0), 0));
        n = strlen(t);
        b = (uint8_t *)R_alloc(n + 1, 1);
        for (size_t i = 0; i < n; i++) {
            if (t[i] != 'B' && t[i] != 'R') BAD("blue", "the string may hold only B and R");
            b[i] = t[i] == 'B';
        }
        RUN(rm_cgt_blue_red_string_value(b, n, &r, &d));
        return dyadic_text(r);
    } else {
        uint32_t *p;
        size_t n;
        if (!u32_vec(A(0), &p, &n)) BAD("parent", "the edges must be whole numbers from 0 to 2^32 - 1");
        if (IS("green_tree_value")) RUN(rm_cgt_green_tree_value(p, n, &out, &d));
        else RUN(rm_cgt_green_graph_value(p, n, &out, &d));
        return u64_text(out);
    }
}

SEXP cgt_call(SEXP sname, SEXP args)
{
    const char *name = CHAR(STRING_ELT(sname, 0));
    DETAIL;
    uint64_t k;
    rm_cgt_pair pr = {0, 0, 0};
    if (IS("version")) return chr1(rm_cgt_version());
    if (IS("nim_square") || IS("nim_inverse") || IS("nim_sqrt") || IS("nim_trace") || IS("nim_order") ||
        IS("lasker_nim_grundy") || IS("nim_is_primitive"))
        return unary_u64(name, args);
    if (IS("nim_product") || IS("nim_power") || IS("nim_discrete_log") || IS("is_wythoff_p_position") ||
        IS("wythoff_winning_move"))
        return binary_u64(name, args);
    if (IS("nim_product_128") || IS("nim_square_128") || IS("nim_power_128") || IS("nim_inverse_128"))
        return wide(name, args);
    if (IS("nim_winning_move") || IS("misere_nim_is_p_position") || IS("moore_nim_is_p_position") ||
        IS("staircase_nim_winning_move") || IS("lasker_nim_is_p_position"))
        return heaps_fn(name, args);
    if (IS("subtraction_grundy") || IS("subtraction_period") || IS("octal_grundy") || IS("octal_period") ||
        IS("hex_grundy"))
        return games(name, args);
    if (IS("birthday") || IS("simplest_between") || IS("sign_expansion") || IS("from_sign_expansion") ||
        IS("canonical_options") || IS("thermograph_of_number"))
        return surreal(name, args);
    if (IS("blue_red_string_value") || IS("green_tree_value") || IS("green_graph_value"))
        return hackenbush(name, args);
    if (IS("wythoff_pair")) {
        if (!parse_u64(A(0), &k)) BAD("k", "k must be a whole number from 0 to 2^64 - 1");
        RUN(rm_cgt_wythoff_pair(k, &pr, &d));
        return pair_result(pr);
    }
    return bad_input("name", "unknown function");
}

static const R_CallMethodDef call_methods[] = {
    {"cgt_call", (DL_FUNC)&cgt_call, 2},
    {NULL, NULL, 0},
};

void R_init_ricemath_cgt(DllInfo *dll)
{
    R_registerRoutines(dll, NULL, call_methods, NULL, NULL);
    R_useDynamicSymbols(dll, FALSE);
}
