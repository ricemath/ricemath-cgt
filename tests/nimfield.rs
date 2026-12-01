//! Fixture replay and route P laws for nimber field functions.

#[cfg(test)]
mod common;

use ricemath_cgt::Error;
use ricemath_cgt::nim::{nim_power, nim_product, nim_square};
use ricemath_cgt::nimfield::{nim_order, nim_sqrt, nim_trace};

#[test]
fn replay_nim_sqrt() {
    let r = common::replay("nim_sqrt", |a| Ok(common::one(nim_sqrt(common::int(a[0])))));
    assert_eq!((r.rows, r.error_rows), (54, 0));
}

#[test]
fn replay_nim_trace() {
    let r = common::replay("nim_trace", |a| {
        Ok(common::one(nim_trace(common::int(a[0]))))
    });
    assert_eq!((r.rows, r.error_rows), (54, 0));
}

#[test]
fn replay_nim_order() {
    let r = common::replay("nim_order", |a| {
        nim_order(common::int(a[0])).map(common::one)
    });
    assert_eq!((r.rows, r.error_rows), (54, 1));
}

/// Deterministic full-width inputs without a random-number dependency.
fn next_value(state: &mut u64) -> u64 {
    *state ^= *state << 13;
    *state ^= *state >> 7;
    *state ^= *state << 17;
    *state
}

#[test]
fn square_root_laws() {
    let mut state = 0x9E37_79B9_7F4A_7C15;
    for _ in 0..40 {
        let a = next_value(&mut state);
        let b = next_value(&mut state);
        assert_eq!(nim_square(nim_sqrt(a)), a);
        assert_eq!(
            nim_sqrt(nim_product(a, b)),
            nim_product(nim_sqrt(a), nim_sqrt(b))
        );
    }
    for a in [0, 1, 1_u64 << 63, u64::MAX] {
        assert_eq!(nim_square(nim_sqrt(a)), a);
    }
}

#[test]
fn trace_laws() {
    let mut state = 0xD1B5_4A32_D192_ED03;
    for _ in 0..40 {
        let a = next_value(&mut state);
        let b = next_value(&mut state);
        assert_eq!(nim_trace(a ^ b), nim_trace(a) ^ nim_trace(b));
        assert_eq!(nim_trace(nim_square(a)), nim_trace(a));
        assert!(nim_trace(a) <= 1);
    }
    assert_eq!(nim_trace(1), 0);
    assert_eq!(nim_trace(0), 0);
    for a in [1_u64 << 63, u64::MAX] {
        assert!(nim_trace(a) <= 1);
    }
}

#[test]
fn multiplicative_order_laws() -> Result<(), Error> {
    let mut state = 0x94D0_49BB_1331_11EB;
    for _ in 0..40 {
        let a = next_value(&mut state);
        let order = nim_order(a)?;
        assert_eq!(nim_power(a, order), 1);
        assert_eq!(u64::MAX % order, 0);
        // No prime factor can be removed from the least positive exponent.
        for p in [3, 5, 17, 257, 641, 65_537, 6_700_417] {
            if order % p == 0 {
                assert_ne!(nim_power(a, order / p), 1);
            }
        }
    }
    assert_eq!(nim_order(2), Ok(3));
    assert_eq!(nim_order(1), Ok(1));
    for a in 1..256 {
        let order = nim_order(a)?;
        assert_eq!(255 % order, 0);
        assert_eq!(nim_power(a, order), 1);
    }
    for a in [1_u64 << 63, u64::MAX] {
        let order = nim_order(a)?;
        assert_eq!(nim_power(a, order), 1);
        assert_eq!(u64::MAX % order, 0);
    }
    Ok(())
}

#[test]
fn zero_has_no_multiplicative_order() {
    assert!(matches!(
        nim_order(0),
        Err(Error::InvalidInput { name: "a", .. })
    ));
}
