//! Mixed-half C square, power and inverse checks supporting the `u128_of`
//! equivalence record in `docs/mutants/capi-18-u128-of.md`.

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

/// Values with bits on both sides of the half boundary and at the limits.
fn samples() -> [u128; 6] {
    let boundary = u128::from(u64::MAX);
    [
        1,
        boundary,
        boundary + 1,
        boundary + 2,
        u128::MAX - 1,
        u128::MAX,
    ]
}

fn assert_ok(code: i32) {
    assert_eq!(code, 0);
    assert_eq!(capi::rm_cgt_error_kind(code), 0);
    // SAFETY: the exported query returns a static, terminated C string.
    let name = unsafe { core::ffi::CStr::from_ptr(capi::rm_cgt_error_kind_name(code)) };
    assert_eq!(name, c"ok");
}

#[test]
fn mixed_half_square_matches_core() {
    // Given values with bits in both halves, when the C square runs,
    // then both output halves equal the core result and the code is ok.
    for a in samples() {
        let h = halves(a);
        let mut out = RmCgtU128 { lo: 7, hi: 7 };
        let code = capi::rm_cgt_nim_square_128(h.lo, h.hi, &raw mut out, core::ptr::null_mut());
        assert_ok(code);
        assert_eq!(out, halves(nimfield::nim_square_128(a)));
    }
}

#[test]
fn mixed_half_power_matches_core() {
    // Given mixed-half bases and short exponents with a high-half bit,
    // when the C power runs, then the output equals the core result.
    let exponents = [0, 1, 3, 1 << 64, (1 << 64) | 2];
    for a in samples() {
        for e in exponents {
            let (ha, he) = (halves(a), halves(e));
            let mut out = RmCgtU128 { lo: 7, hi: 7 };
            let code = capi::rm_cgt_nim_power_128(
                ha.lo,
                ha.hi,
                he.lo,
                he.hi,
                &raw mut out,
                core::ptr::null_mut(),
            );
            assert_ok(code);
            assert_eq!(out, halves(nimfield::nim_power_128(a, e)));
        }
    }
}

#[test]
fn mixed_half_inverse_matches_core() {
    // Given nonzero mixed-half values, when the C inverse runs, then the
    // output equals the core inverse and its C product with the input is one.
    for a in samples() {
        let h = halves(a);
        let mut out = RmCgtU128 { lo: 7, hi: 7 };
        let code = capi::rm_cgt_nim_inverse_128(h.lo, h.hi, &raw mut out, core::ptr::null_mut());
        assert_ok(code);
        assert_eq!(Ok(out), nimfield::nim_inverse_128(a).map(halves));
        let mut one = RmCgtU128 { lo: 7, hi: 7 };
        let code = capi::rm_cgt_nim_product_128(
            h.lo,
            h.hi,
            out.lo,
            out.hi,
            &raw mut one,
            core::ptr::null_mut(),
        );
        assert_ok(code);
        assert_eq!(one, halves(1));
    }
}
