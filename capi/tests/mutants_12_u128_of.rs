//! C power checks across the `u128_of` exponent-half boundary.

use ricemath_cgt::{Error, nimfield};
use ricemath_cgt_capi::{self as capi, RmCgtU128};

#[cfg(test)]
mod common {
    use super::{RmCgtU128, capi};

    pub(super) fn halves(value: u128) -> RmCgtU128 {
        let [a, b, c, d, e, f, g, h, i, j, k, l, m, n, o, p] = value.to_le_bytes();
        RmCgtU128 {
            lo: u64::from_le_bytes([a, b, c, d, e, f, g, h]),
            hi: u64::from_le_bytes([i, j, k, l, m, n, o, p]),
        }
    }

    pub(super) fn success(code: i32, detail: &capi::RmCgtErrorDetail) {
        assert_eq!(code, 0);
        assert_eq!(capi::rm_cgt_error_kind(code), 0);
        // SAFETY: the exported query returns a static, terminated C string.
        let name = unsafe { core::ffi::CStr::from_ptr(capi::rm_cgt_error_kind_name(code)) };
        assert_eq!(name, c"ok");
        assert_eq!(detail.code, 0);
        assert_eq!(
            (detail.set, detail.expected, detail.found, detail.index),
            (0, 0, 0, 0)
        );
        assert_eq!(detail.expected_value.to_bits(), 0);
        assert_eq!(detail.found_value.to_bits(), 0);
        assert!(detail.field.iter().all(|byte| *byte == 0));
        assert!(detail.reason.iter().all(|byte| *byte == 0));
    }
}

#[test]
fn exponent_carry_between_halves_matches_core_power() {
    // Given exponents just below, at and above 2^64 and a base using both
    // halves, when the C export computes powers, then every output bit matches
    // the core and the status, kind, name and cleared detail indicate success.
    let base = (1_u128 << 64) + 3;
    let input = common::halves(base);
    for exponent in [u128::from(u64::MAX), 1_u128 << 64, (1_u128 << 64) + 1] {
        let e = common::halves(exponent);
        let mut out = RmCgtU128 { lo: 99, hi: 99 };
        let mut detail = capi::fault_of(&Error::NoValue { reason: "sentinel" }, &[]).detail();
        let code = capi::rm_cgt_nim_power_128(
            input.lo,
            input.hi,
            e.lo,
            e.hi,
            &raw mut out,
            &raw mut detail,
        );
        common::success(code, &detail);
        assert_eq!(out, common::halves(nimfield::nim_power_128(base, exponent)));
    }
}
