//! C product checks for every bit on both sides of the `u128_of` half boundary.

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
fn product_preserves_each_input_bit_and_half_boundaries() {
    // Given each bit and values around 2^64, when either C product input carries
    // that value, then both output halves match the core and all status fields
    // report success, including clearing a previously populated error detail.
    let boundaries = [
        0,
        u128::from(u64::MAX),
        (1_u128 << 64) + 1,
        u128::MAX,
    ];
    for value in (0..128).map(|bit| 1_u128 << bit).chain(boundaries) {
        for (a, b) in [(value, 1), (1, value)] {
            let left = common::halves(a);
            let right = common::halves(b);
            let mut out = RmCgtU128 { lo: 99, hi: 99 };
            let mut detail = capi::fault_of(
                &Error::InvalidInput {
                    name: "sentinel",
                    reason: "sentinel",
                },
                &["sentinel"],
            )
            .detail();
            let code = capi::rm_cgt_nim_product_128(
                left.lo,
                left.hi,
                right.lo,
                right.hi,
                &raw mut out,
                &raw mut detail,
            );
            common::success(code, &detail);
            assert_eq!(out, common::halves(nimfield::nim_product_128(a, b)));
        }
    }
}
