//! Boundary checks supporting the equivalence analysis of `u128_of`.

use ricemath_cgt::nimfield;
use ricemath_cgt_capi::{self as capi, RmCgtErrorDetail, RmCgtU128};

#[cfg(test)]
mod common {
    use super::*;

    pub(super) fn halves(value: u128) -> RmCgtU128 {
        let [a, b, c, d, e, f, g, h, i, j, k, l, m, n, o, p] = value.to_le_bytes();
        RmCgtU128 {
            lo: u64::from_le_bytes([a, b, c, d, e, f, g, h]),
            hi: u64::from_le_bytes([i, j, k, l, m, n, o, p]),
        }
    }

    pub(super) fn dirty_detail() -> RmCgtErrorDetail {
        RmCgtErrorDetail {
            code: 99,
            set: 31,
            expected: 99,
            found: 99,
            index: 99,
            expected_value: 99.0,
            found_value: 99.0,
            field: [1; 32],
            reason: [1; 128],
        }
    }

    pub(super) fn success(code: i32, detail: &RmCgtErrorDetail) {
        assert_eq!(code, 0);
        assert_eq!(capi::rm_cgt_error_kind(code), 0);
        // SAFETY: the query returns a static, terminated C string.
        let name = unsafe { core::ffi::CStr::from_ptr(capi::rm_cgt_error_kind_name(code)) };
        assert_eq!(name, c"ok");
        assert_eq!(detail.code, 0);
        assert_eq!(
            (detail.set, detail.expected, detail.found, detail.index),
            (0, 0, 0, 0)
        );
        assert_eq!(detail.expected_value.to_bits(), 0);
        assert_eq!(detail.found_value.to_bits(), 0);
        assert_eq!(detail.field, [0; 32]);
        assert_eq!(detail.reason, [0; 128]);
    }
}

#[test]
fn every_input_bit_reaches_the_core_square() {
    // Given each single input bit, when the C square runs, then both output
    // halves match the core and the caller-owned error detail is cleared.
    for bit in 0..128 {
        let value = 1_u128 << bit;
        let input = common::halves(value);
        let mut out = RmCgtU128 { lo: 99, hi: 99 };
        let mut detail = common::dirty_detail();
        let code = capi::rm_cgt_nim_square_128(input.lo, input.hi, &raw mut out, &raw mut detail);
        common::success(code, &detail);
        assert_eq!(
            out,
            common::halves(nimfield::nim_square_128(value)),
            "bit {bit}"
        );
    }
}

#[test]
fn half_boundaries_and_equal_halves_match_core_product() {
    // Given zero, half boundaries and equal populated halves, when the C
    // product runs, then its exact output bits match the core result.
    for value in [
        0,
        u128::from(u64::MAX),
        1_u128 << 64,
        u128::from(u64::MAX) << 64,
        u128::MAX / 3,
        u128::MAX,
    ] {
        let input = common::halves(value);
        let mut out = RmCgtU128 { lo: 99, hi: 99 };
        let mut detail = common::dirty_detail();
        let code = capi::rm_cgt_nim_product_128(
            input.lo,
            input.hi,
            input.lo,
            input.hi,
            &raw mut out,
            &raw mut detail,
        );
        common::success(code, &detail);
        assert_eq!(out, common::halves(nimfield::nim_product_128(value, value)));
    }
}
