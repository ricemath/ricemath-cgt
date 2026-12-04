//! Regression tests for flat graph inputs and the C 128-bit halves.

use core::ffi::{CStr, c_char};
use core::ptr::{null, null_mut};
use ricemath_cgt::{Error, hackenbush, nimfield};
use ricemath_cgt_capi::{self as capi, RmCgtErrorDetail, RmCgtU128};

#[cfg(test)]
mod common {
    use super::*;

    pub(super) fn dirty_detail() -> RmCgtErrorDetail {
        RmCgtErrorDetail {
            code: 99,
            set: 31,
            expected: 9,
            found: 9,
            index: 9,
            expected_value: 9.0,
            found_value: 9.0,
            field: [1; 32],
            reason: [1; 128],
        }
    }

    fn text(bytes: &[c_char], expected: &str) {
        let actual: Vec<_> = bytes
            .iter()
            .map(|b| u8::from_ne_bytes(b.to_ne_bytes()))
            .collect();
        let end = expected.len();
        assert_eq!(actual.get(..end), Some(expected.as_bytes()));
        assert!(actual.iter().skip(end).all(|b| *b == 0));
        assert!(actual.len() > end);
    }

    pub(super) fn detail(d: &RmCgtErrorDetail, code: i32, field: &str, reason: &str) {
        assert_eq!(d.code, code);
        assert_eq!((d.set, d.expected, d.found, d.index), (0, 0, 0, 0));
        assert_eq!(d.expected_value.to_bits(), 0);
        assert_eq!(d.found_value.to_bits(), 0);
        text(&d.field, field);
        text(&d.reason, reason);
    }
}

use common::{detail, dirty_detail};

#[test]
fn flat_graph_values_match_core_at_inclusive_limit() {
    // Given empty, grounded, cyclic, floating and maximum-size graphs, when
    // called through C, then results and reset details match the core.
    let limit: Vec<_> = (0..256).map(|i| (i, i + 1)).collect();
    let cases: &[&[(u32, u32)]] = &[
        &[],
        &[(0, 1)],
        &[(0, 1), (1, 2), (2, 3)],
        &[(0, 1), (1, 2), (2, 0)],
        &[(1, 2), (2, 3)],
        &[(0, 1), (0, 1), (1, 1)],
        &limit,
    ];
    for pairs in cases {
        let flat: Vec<_> = pairs.iter().flat_map(|&(u, v)| [u, v]).collect();
        let expected = hackenbush::green_graph_value(pairs);
        let mut out = u64::MAX;
        let mut d = dirty_detail();
        let code =
            capi::rm_cgt_green_graph_value(flat.as_ptr(), flat.len(), &raw mut out, &raw mut d);
        assert_eq!(code, 0, "{pairs:?}");
        assert_eq!(Ok(out), expected, "{pairs:?}");
        detail(&d, 0, "", "");
    }
}

#[test]
fn flat_graph_rejects_odd_and_oversized_lengths() {
    // Given lengths on both sides of the bounds, when the C adapter checks
    // endpoints, then it reports edges and preserves the scalar output.
    for len in [1, 3, 511, 513, 514] {
        let flat = vec![0_u32; len];
        let mut out = u64::MAX;
        let mut d = dirty_detail();
        let code = capi::rm_cgt_green_graph_value(flat.as_ptr(), len, &raw mut out, &raw mut d);
        assert_eq!(code, 257, "length {len}");
        assert_eq!(capi::rm_cgt_error_kind(code), 1);
        assert_eq!(out, u64::MAX);
        detail(
            &d,
            257,
            "edges",
            "at most 256 pairs of vertex labels at most 256",
        );
    }
}

#[test]
fn flat_graph_label_errors_match_core_and_nulls_keep_output() {
    for pair in [(0, 257), (257, 0), (0, u32::MAX)] {
        let expected = hackenbush::green_graph_value(&[pair]);
        assert!(matches!(expected, Err(Error::InvalidInput { .. })));
        let Err(Error::InvalidInput { name, reason }) = expected else {
            return;
        };
        let flat = [pair.0, pair.1];
        let mut out = u64::MAX;
        let mut d = dirty_detail();
        assert_eq!(
            capi::rm_cgt_green_graph_value(flat.as_ptr(), flat.len(), &raw mut out, &raw mut d,),
            257
        );
        assert_eq!(out, u64::MAX);
        detail(&d, 257, name, reason);
    }
    let mut out = u64::MAX;
    let mut d = dirty_detail();
    assert_eq!(
        capi::rm_cgt_green_graph_value(null(), 0, &raw mut out, &raw mut d),
        259
    );
    assert_eq!(out, u64::MAX);
    detail(&d, 259, "edges", "the pointer is null");
    assert_eq!(
        capi::rm_cgt_green_graph_value([0, 1].as_ptr(), 2, null_mut(), &raw mut d),
        771
    );
    detail(&d, 771, "out", "the pointer is null");
}

#[test]
fn all_error_kinds_decode_full_codes() {
    for (kind, name) in [
        (0, "ok"),
        (1, "invalid_input"),
        (2, "no_value"),
        (3, "null_pointer"),
        (4, "panic"),
        (5, "unknown_error"),
        (255, "unknown"),
    ] {
        for high in [0, 256, 1024] {
            let code = high + kind;
            assert_eq!(capi::rm_cgt_error_kind(code), kind);
            // SAFETY: the exported query returns a static, terminated C string.
            let actual = unsafe { CStr::from_ptr(capi::rm_cgt_error_kind_name(code)) };
            assert_eq!(actual.to_bytes(), name.as_bytes());
        }
    }
}

fn halves(value: u128) -> RmCgtU128 {
    let bytes = value.to_le_bytes();
    let (low, high) = bytes.split_at(8);
    RmCgtU128 {
        lo: u64::from_le_bytes(low.try_into().unwrap_or([0; 8])),
        hi: u64::from_le_bytes(high.try_into().unwrap_or([0; 8])),
    }
}

#[test]
fn u128_inputs_preserve_both_halves_through_c_exports() {
    // Given distinct bit patterns in both halves, when each C arithmetic export
    // runs, then its output bits agree with the core for the same integer.
    for value in [0, 1, 1_u128 << 64, (1_u128 << 127) + 3, u128::MAX] {
        let a = halves(value);
        let mut out = RmCgtU128 { lo: 9, hi: 9 };
        let mut d = dirty_detail();
        assert_eq!(
            capi::rm_cgt_nim_square_128(a.lo, a.hi, &raw mut out, &raw mut d),
            0
        );
        assert_eq!(out, halves(nimfield::nim_square_128(value)));
        detail(&d, 0, "", "");
        let b_value = (1_u128 << 64) + 7;
        let b = halves(b_value);
        assert_eq!(
            capi::rm_cgt_nim_product_128(a.lo, a.hi, b.lo, b.hi, &raw mut out, null_mut()),
            0
        );
        assert_eq!(out, halves(nimfield::nim_product_128(value, b_value)));
        for exponent in [0, 1, (1_u128 << 64) + 1] {
            let e = halves(exponent);
            assert_eq!(
                capi::rm_cgt_nim_power_128(a.lo, a.hi, e.lo, e.hi, &raw mut out, null_mut()),
                0
            );
            assert_eq!(out, halves(nimfield::nim_power_128(value, exponent)));
        }
    }
}
