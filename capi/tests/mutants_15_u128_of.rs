//! C square checks across the `u128_of` half boundary.

use ricemath_cgt::nimfield;
use ricemath_cgt_capi::{self as capi, RmCgtErrorDetail, RmCgtU128};

#[test]
fn square_matches_core_for_each_bit_and_boundary() {
    // Given each single bit and values near 2^64, when the C square runs,
    // then both output halves equal the core result and the code is zero.
    let mut values: Vec<u128> = (0..128).map(|b| 1u128 << b).collect();
    values.extend([
        0,
        u128::from(u64::MAX),
        1u128 << 64,
        (1u128 << 64) + 1,
        u128::MAX,
    ]);
    for v in values {
        let mut out = RmCgtU128 { lo: 7, hi: 7 };
        // SAFETY: a zeroed plain-data struct is a valid detail value.
        let mut detail: RmCgtErrorDetail = unsafe { core::mem::zeroed() };
        let code =
            capi::rm_cgt_nim_square_128(v as u64, (v >> 64) as u64, &raw mut out, &raw mut detail);
        assert_eq!(code, 0);
        let want = nimfield::nim_square_128(v);
        assert_eq!((out.lo, out.hi), (want as u64, (want >> 64) as u64));
    }
}
