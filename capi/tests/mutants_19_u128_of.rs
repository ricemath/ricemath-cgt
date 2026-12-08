//! Single-half C product and zero-inverse checks supporting the `u128_of`
//! equivalence record in `docs/mutants/capi-19-u128-of.md`.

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
fn low_only_times_high_only_product_matches_core() {
    // Given one factor with bits only in the low half and one with bits only
    // in the high half, when the C product runs in both orders, then both
    // output halves equal the core result and the code is ok.
    let low_only = [1, 2, u128::from(u64::MAX)];
    let high_only = [1 << 64, 3 << 64, u128::MAX << 64];
    for a in low_only {
        for b in high_only {
            for (x, y) in [(a, b), (b, a)] {
                let (hx, hy) = (halves(x), halves(y));
                let mut out = RmCgtU128 { lo: 7, hi: 7 };
                let code = capi::rm_cgt_nim_product_128(
                    hx.lo,
                    hx.hi,
                    hy.lo,
                    hy.hi,
                    &raw mut out,
                    core::ptr::null_mut(),
                );
                assert_eq!(code, capi::RM_CGT_OK);
                assert_eq!(capi::rm_cgt_error_kind(code), capi::RM_CGT_OK);
                assert_eq!(kind_name(code), c"ok");
                assert_eq!(out, halves(nimfield::nim_product_128(x, y)));
            }
        }
    }
}

#[test]
fn zero_halves_inverse_is_invalid_input() {
    // Given both halves zero, when the C inverse runs, then the code has the
    // invalid-input kind and name, as the core error, and the output is not written.
    assert!(nimfield::nim_inverse_128(0).is_err());
    let mut out = RmCgtU128 { lo: 7, hi: 7 };
    let code = capi::rm_cgt_nim_inverse_128(0, 0, &raw mut out, core::ptr::null_mut());
    assert_ne!(code, capi::RM_CGT_OK);
    assert_eq!(capi::rm_cgt_error_kind(code), capi::RM_CGT_INVALID_INPUT);
    assert_eq!(code & 255, capi::RM_CGT_INVALID_INPUT);
    assert_eq!(kind_name(code), c"invalid_input");
    assert_eq!(out, RmCgtU128 { lo: 7, hi: 7 });
}
