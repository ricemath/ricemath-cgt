//! C caller checks for the disjoint halves used by `u128_of`.

use core::ptr::null_mut;
use ricemath_cgt::nimfield;
use ricemath_cgt_capi::{self as capi, RmCgtU128};

#[cfg(test)]
mod common {
    use super::RmCgtU128;

    pub(super) fn assert_halves(actual: RmCgtU128, expected: u128) {
        let bytes = expected.to_le_bytes();
        let [a, b, c, d, e, f, g, h, i, j, k, l, m, n, o, p] = bytes;
        assert_eq!(actual.lo, u64::from_le_bytes([a, b, c, d, e, f, g, h]));
        assert_eq!(actual.hi, u64::from_le_bytes([i, j, k, l, m, n, o, p]));
    }
}

#[test]
fn half_boundaries_match_core_through_exported_product() {
    // Given values on both sides of the half boundary and at both type bounds,
    // when C multiplies by one, then both output halves match the core result.
    for value in [0, u128::from(u64::MAX), 1_u128 << 64, u128::MAX] {
        let bytes = value.to_le_bytes();
        let [a, b, c, d, e, f, g, h, i, j, k, l, m, n, o, p] = bytes;
        let lo = u64::from_le_bytes([a, b, c, d, e, f, g, h]);
        let hi = u64::from_le_bytes([i, j, k, l, m, n, o, p]);
        let mut out = RmCgtU128 { lo: 7, hi: 7 };
        let code = capi::rm_cgt_nim_product_128(lo, hi, 1, 0, &raw mut out, null_mut());
        assert_eq!(code, capi::RM_CGT_OK);
        assert_eq!(capi::rm_cgt_error_kind(code), 0);
        common::assert_halves(out, nimfield::nim_product_128(value, 1));
    }
}
