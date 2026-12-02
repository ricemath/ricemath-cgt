//! Exact replay and route P laws for the 128-bit nimber field.
#[cfg(test)]
mod common;
use ricemath_cgt::Error;
use ricemath_cgt::nimfield::{nim_inverse_128, nim_power_128, nim_product_128, nim_square_128};

#[test]
fn field_laws() -> Result<(), Box<dyn core::error::Error>> {
    let f = 1_u128 << 64;
    assert_eq!(nim_product_128(f, f), 3_u128 << 63);
    assert_eq!(nim_power_128(0, 0), 1);
    let mut a = u128::MAX;
    for _ in 0..16 {
        let b = a.rotate_left(37);
        assert_eq!(nim_product_128(a, b), nim_product_128(b, a));
        assert_eq!(nim_square_128(a), nim_product_128(a, a));
        if a != 0 {
            assert_eq!(nim_power_128(a, u128::MAX), 1);
            assert_eq!(nim_product_128(a, nim_inverse_128(a)?), 1);
        }
        let low = u64::try_from(a & u128::from(u64::MAX))?;
        assert_eq!(nim_product_128(u128::from(low), u128::from(low ^ 7)),
            u128::from(ricemath_cgt::nim_product(low, low ^ 7)));
        a = a.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
    }
    Ok(())
}
