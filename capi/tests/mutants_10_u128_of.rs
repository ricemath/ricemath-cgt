//! C boundary checks supporting the `u128_of` and `copy_text` mutation analysis.

use ricemath_cgt::{Error, nimfield};
use ricemath_cgt_capi::{self as capi, RmCgtU128};

#[cfg(test)]
mod common {
    use core::ffi::c_char;

    pub(super) fn text(bytes: &[c_char], expected: &str) {
        let actual: Vec<_> = bytes
            .iter()
            .map(|byte| u8::from_ne_bytes(byte.to_ne_bytes()))
            .collect();
        assert_eq!(actual.get(..expected.len()), Some(expected.as_bytes()));
        assert!(actual.len() > expected.len());
        assert!(actual.iter().skip(expected.len()).all(|byte| *byte == 0));
    }
}

#[test]
fn highest_exponent_bit_matches_core_power() {
    // Given the top exponent bit and populated input halves, when C computes
    // the power, then the result matches the core and its detail is cleared.
    let value = (1_u128 << 127) + 1;
    let exponent = 1_u128 << 127;
    let mut out = RmCgtU128 { lo: 99, hi: 99 };
    let mut detail = capi::fault_of(&Error::NoValue { reason: "sentinel" }, &[]).detail();
    let code = capi::rm_cgt_nim_power_128(
        1,
        1_u64 << 63,
        0,
        1_u64 << 63,
        &raw mut out,
        &raw mut detail,
    );
    assert_eq!(code, 0);
    assert_eq!(capi::rm_cgt_error_kind(code), 0);
    // SAFETY: the exported query returns a static, terminated C string.
    let name = unsafe { core::ffi::CStr::from_ptr(capi::rm_cgt_error_kind_name(code)) };
    assert_eq!(name, c"ok");
    let [a, b, c, d, e, f, g, h, i, j, k, l, m, n, o, p] =
        nimfield::nim_power_128(value, exponent).to_le_bytes();
    assert_eq!(out.lo, u64::from_le_bytes([a, b, c, d, e, f, g, h]));
    assert_eq!(out.hi, u64::from_le_bytes([i, j, k, l, m, n, o, p]));
    assert_eq!(detail.code, 0);
    assert_eq!(
        (detail.set, detail.expected, detail.found, detail.index),
        (0, 0, 0, 0)
    );
    assert_eq!(detail.expected_value.to_bits(), 0);
    assert_eq!(detail.found_value.to_bits(), 0);
    common::text(&detail.field, "");
    common::text(&detail.reason, "");
}

#[test]
fn error_text_truncates_three_and_four_byte_characters() {
    // Given a UTF-8 character spanning the last payload byte, when a core
    // fault becomes a C detail, then all partial bytes and the terminator are zero.
    const FIELD_PREFIX: &str = "123456789012345678901234567890";
    const REASON_PREFIX: &str = concat!(
        "123456789012345678901234567890",
        "123456789012345678901234567890",
        "123456789012345678901234567890",
        "123456789012345678901234567890123456"
    );
    for (field, reason) in [
        (
            concat!("123456789012345678901234567890", "€"),
            concat!(
                "123456789012345678901234567890",
                "123456789012345678901234567890",
                "123456789012345678901234567890",
                "123456789012345678901234567890123456",
                "€"
            ),
        ),
        (
            concat!("123456789012345678901234567890", "🦀"),
            concat!(
                "123456789012345678901234567890",
                "123456789012345678901234567890",
                "123456789012345678901234567890",
                "123456789012345678901234567890123456",
                "🦀"
            ),
        ),
    ] {
        let detail = capi::fault_of(
            &Error::InvalidInput {
                name: field,
                reason,
            },
            &[field],
        )
        .detail();
        assert_eq!(detail.code, 257);
        assert_eq!(capi::rm_cgt_error_kind(detail.code), 1);
        common::text(&detail.field, FIELD_PREFIX);
        common::text(&detail.reason, REASON_PREFIX);
    }
}
