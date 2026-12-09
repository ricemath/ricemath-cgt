//! C square and power checks on inputs with bits in both halves, supporting
//! the `u128_of` equivalence record in `docs/mutants/capi-21-u128-of.md`.

use ricemath_cgt::nimfield;
use ricemath_cgt_capi::{self as capi, RmCgtU128};

/// Split a value into C halves through its bytes, not through the join formula.
fn halves(value: u128) -> RmCgtU128 {
    let [a, b, c, d, e, f, g, h, i, j, k, l, m, n, o, p] = value.to_le_bytes();
    RmCgtU128 {
        lo: u64::from_le_bytes([a, b, c, d, e, f, g, h]),
        hi: u64::from_le_bytes([i, j, k, l, m, n, o, p]),
    }
}

fn kind_name(code: i32) -> &'static core::ffi::CStr {
    // SAFETY: the exported query returns a static, terminated C string.
    unsafe { core::ffi::CStr::from_ptr(capi::rm_cgt_error_kind_name(code)) }
}

const INPUTS: [u128; 7] = [
    0,
    3,
    u128::MAX,
    (1 << 64) | 1,
    (u128::MAX << 64) | 7,
    0x0123_4567_89ab_cdef_fedc_ba98_7654_3210,
    1 << 127,
];

#[test]
fn both_half_square_matches_core() {
    // Given a value with bits in the low half, the high half or both, when
    // the C square runs, then its halves equal the core square and the code,
    // kind and kind name are ok.
    for x in INPUTS {
        let hx = halves(x);
        let mut out = RmCgtU128 { lo: 9, hi: 9 };
        let code = capi::rm_cgt_nim_square_128(hx.lo, hx.hi, &raw mut out, core::ptr::null_mut());
        assert_eq!(code, capi::RM_CGT_OK);
        assert_eq!(capi::rm_cgt_error_kind(code), capi::RM_CGT_OK);
        assert_eq!(kind_name(code), c"ok");
        assert_eq!(out, halves(nimfield::nim_square_128(x)));
    }
}

#[test]
fn both_half_power_matches_core() {
    // Given a base and an exponent with bits in both halves, when the C power
    // runs, then its halves equal the core power and the code is ok.
    let exponents = [0, 1, 2, (1 << 64) | 3, u128::MAX];
    for x in INPUTS {
        let hx = halves(x);
        for e in exponents {
            let he = halves(e);
            let mut out = RmCgtU128 { lo: 9, hi: 9 };
            let code = capi::rm_cgt_nim_power_128(
                hx.lo,
                hx.hi,
                he.lo,
                he.hi,
                &raw mut out,
                core::ptr::null_mut(),
            );
            assert_eq!(code, capi::RM_CGT_OK);
            assert_eq!(out, halves(nimfield::nim_power_128(x, e)));
        }
    }
}
