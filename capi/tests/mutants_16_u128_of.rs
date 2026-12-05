//! C input-half boundary checks supporting the `u128_of` equivalence analysis.

use ricemath_cgt::{Error, nimfield};
use ricemath_cgt_capi::{self as capi, RmCgtU128};

#[cfg(test)]
mod common {
    pub(super) fn joined(value: super::RmCgtU128) -> u128 {
        let [a, b, c, d, e, f, g, h] = value.lo.to_le_bytes();
        let [i, j, k, l, m, n, o, p] = value.hi.to_le_bytes();
        u128::from_le_bytes([a, b, c, d, e, f, g, h, i, j, k, l, m, n, o, p])
    }
}

#[test]
fn mixed_halves_and_boundaries_square_like_core() {
    // Given zero, full halves, and matching or complementary bit patterns,
    // when the C export squares them, then every output bit matches the core
    // and the status and caller-owned error detail report success.
    const ALTERNATING: u64 = 0xAAAA_AAAA_AAAA_AAAA;
    for (lo, hi) in [
        (0, 0),
        (u64::MAX, 0),
        (0, u64::MAX),
        (u64::MAX, u64::MAX),
        (ALTERNATING, ALTERNATING),
        (ALTERNATING, !ALTERNATING),
        (!ALTERNATING, ALTERNATING),
        (1_u64 << 63, 1),
        (1, 1_u64 << 63),
    ] {
        let input = RmCgtU128 { lo, hi };
        let mut out = RmCgtU128 { lo: 99, hi: 99 };
        let mut detail = capi::fault_of(
            &Error::InvalidInput {
                name: "sentinel",
                reason: "sentinel",
            },
            &["sentinel"],
        )
        .detail();
        let code = capi::rm_cgt_nim_square_128(lo, hi, &raw mut out, &raw mut detail);
        assert_eq!(
            common::joined(out),
            nimfield::nim_square_128(common::joined(input))
        );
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
