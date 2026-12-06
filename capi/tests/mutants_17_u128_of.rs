//! Mixed-half C product checks supporting the `u128_of` equivalence proof.

use ricemath_cgt::{Error, nimfield};
use ricemath_cgt_capi::{self as capi, RmCgtU128};

#[cfg(test)]
mod common {
    pub(super) fn halves(value: u128) -> super::RmCgtU128 {
        let [a, b, c, d, e, f, g, h, i, j, k, l, m, n, o, p] = value.to_le_bytes();
        super::RmCgtU128 {
            lo: u64::from_le_bytes([a, b, c, d, e, f, g, h]),
            hi: u64::from_le_bytes([i, j, k, l, m, n, o, p]),
        }
    }
}

#[test]
fn mixed_half_products_match_core_and_clear_detail() {
    // Given mixed bits at the half boundary and at both integer limits,
    // when both C product operands use those bits, then the result matches
    // the core and every status and detail field reports success.
    let boundary = u128::from(u64::MAX);
    for (a, b) in [
        (boundary, boundary + 1),
        (boundary + 2, boundary),
        (u128::MAX, boundary + 2),
        (u128::MAX - 1, u128::MAX),
        (0, u128::MAX),
    ] {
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
        assert_eq!(out, common::halves(nimfield::nim_product_128(a, b)));
        assert_eq!(code, 0);
        assert_eq!(capi::rm_cgt_error_kind(code), code & 255);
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
