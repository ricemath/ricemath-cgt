//! Tests that kill the mutant of `src/nim.rs` line 33 (`mid ^ lo` changed to `mid | lo`).
//!
//! The checks use exact field laws of the nimbers (distributivity over the nim sum, the unit,
//! the inverse), not a copy of the formula under test.

use ricemath_cgt::{nim_inverse, nim_power, nim_product, nim_square};

/// A fixed spread of `u64` values (a simple linear congruential walk).
fn samples() -> Vec<u64> {
    let mut x = 0x9E37_79B9_7F4A_7C15_u64;
    let mut v = vec![0, 1, 2, 3, 7, 9, 255, 256, u64::MAX, 1 << 63, (1 << 32) - 1];
    for _ in 0..40 {
        x = x
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        v.push(x);
    }
    v
}

#[test]
fn product_distributes_over_nim_sum() {
    let s = samples();
    for &a in &s {
        for &b in &s {
            for &c in s.iter().take(20) {
                assert_eq!(
                    nim_product(a, b ^ c),
                    nim_product(a, b) ^ nim_product(a, c),
                    "a={a} b={b} c={c}"
                );
            }
        }
    }
}

#[test]
fn inverse_gives_unit_and_square_is_product() {
    for &a in &samples() {
        assert_eq!(nim_square(a), nim_product(a, a));
        assert_eq!(nim_power(a, 2), nim_square(a));
        if a != 0 {
            let x = nim_inverse(a).unwrap();
            assert_eq!(nim_product(a, x), 1, "a={a}");
        }
    }
}

#[test]
fn product_is_associative() {
    let s = samples();
    for &a in s.iter().take(25) {
        for &b in s.iter().take(25) {
            for &c in s.iter().take(10) {
                assert_eq!(
                    nim_product(nim_product(a, b), c),
                    nim_product(a, nim_product(b, c))
                );
            }
        }
    }
}
