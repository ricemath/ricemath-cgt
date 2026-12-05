//! C square checks across the `u128_of` half boundary.

use ricemath_cgt::nimfield;
use ricemath_cgt_capi::{self as capi, RmCgtErrorDetail, RmCgtU128};

fn halves(value: u128) -> (u64, u64) {
    let [a, b, c, d, e, f, g, h, i, j, k, l, m, n, o, p] = value.to_le_bytes();
    (
        u64::from_le_bytes([a, b, c, d, e, f, g, h]),
        u64::from_le_bytes([i, j, k, l, m, n, o, p]),
    )
}

#[test]
fn square_matches_core_for_each_bit_and_boundary() {
    // Given each single bit and values near 2^64, when the C square runs,
    // then both output halves equal the core result and the code is zero.
    let mut values: Vec<u128> = (0..128).map(|b| 1u128 << b).collect();
    values.extend([0, u128::from(u64::MAX), 1 << 64, (1 << 64) + 1, u128::MAX]);
    for v in values {
        let mut out = RmCgtU128 { lo: 7, hi: 7 };
        let mut detail = RmCgtErrorDetail {
            code: 0,
            set: 0,
            expected: 0,
            found: 0,
            index: 0,
            expected_value: 0.0,
            found_value: 0.0,
            field: [0; 32],
            reason: [0; 128],
        };
        let (lo, hi) = halves(v);
        let code = capi::rm_cgt_nim_square_128(lo, hi, &raw mut out, &raw mut detail);
        assert_eq!(code, 0);
        assert_eq!((out.lo, out.hi), halves(nimfield::nim_square_128(v)));
    }
}
