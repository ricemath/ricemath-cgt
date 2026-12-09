//! C inverse checks on single-half inputs, supporting the `u128_of`
//! equivalence record in `docs/mutants/capi-20-u128-of.md`.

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

#[test]
fn single_half_inverse_matches_core_and_round_trips() {
    // Given a nonzero value with bits in only one half, when the C inverse
    // runs, then its halves equal the core inverse, the code is ok, and the
    // C product of the value and its inverse is one.
    let inputs = [
        1,
        2,
        u128::from(u64::MAX),
        1 << 64,
        5 << 64,
        u128::MAX << 64,
        u128::MAX,
    ];
    for x in inputs {
        let hx = halves(x);
        let mut inv = RmCgtU128 { lo: 9, hi: 9 };
        let code = capi::rm_cgt_nim_inverse_128(hx.lo, hx.hi, &raw mut inv, core::ptr::null_mut());
        assert_eq!(code, capi::RM_CGT_OK);
        assert_eq!(capi::rm_cgt_error_kind(code), capi::RM_CGT_OK);
        assert_eq!(kind_name(code), c"ok");
        let expected = nimfield::nim_inverse_128(x).expect("nonzero value has an inverse");
        assert_eq!(inv, halves(expected));
        let mut one = RmCgtU128 { lo: 9, hi: 9 };
        let code = capi::rm_cgt_nim_product_128(
            hx.lo,
            hx.hi,
            inv.lo,
            inv.hi,
            &raw mut one,
            core::ptr::null_mut(),
        );
        assert_eq!(code, capi::RM_CGT_OK);
        assert_eq!(one, halves(1));
    }
}
