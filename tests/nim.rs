//! Tests of the nimber arithmetic (seed): the replay of every fixture row and the route P
//! field laws.

#[cfg(test)]
mod common;

use common::{int, one};
use ricemath_cgt::Error;
use ricemath_cgt::nim::{nim_inverse, nim_power, nim_product, nim_square};

#[test]
fn replay_nim_product() {
    let r = common::replay("nim_product", |a| {
        Ok(one(nim_product(int(a[0]), int(a[1]))))
    });
    assert_eq!((r.rows, r.error_rows), (248, 0));
}

#[test]
fn replay_nim_square() {
    let r = common::replay("nim_square", |a| Ok(one(nim_square(int(a[0])))));
    assert_eq!((r.rows, r.error_rows), (49, 0));
}

#[test]
fn replay_nim_power() {
    let r = common::replay("nim_power", |a| Ok(one(nim_power(int(a[0]), int(a[1])))));
    assert_eq!((r.rows, r.error_rows), (90, 0));
}

#[test]
fn replay_nim_inverse() {
    let r = common::replay("nim_inverse", |a| nim_inverse(int(a[0])).map(one));
    assert_eq!((r.rows, r.error_rows), (49, 1));
}

/// A fixed sequence of 64-bit values (an xorshift generator), so the laws are checked on
/// many values without a dependency.
fn values(seed: u64, n: usize) -> Vec<u64> {
    let mut x = seed;
    (0..n)
        .map(|_| {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            x
        })
        .collect()
}

/// Route P: the field laws (commutative, associative, distributive over the nim sum, the
/// unit, the inverse) and the Frobenius map.
#[test]
fn field_laws() {
    let v = values(0x9E37_79B9_7F4A_7C15, 60);
    for w in v.windows(3) {
        let (a, b, c) = (w[0], w[1], w[2]);
        assert_eq!(nim_product(a, b), nim_product(b, a));
        assert_eq!(
            nim_product(nim_product(a, b), c),
            nim_product(a, nim_product(b, c))
        );
        assert_eq!(nim_product(a, b ^ c), nim_product(a, b) ^ nim_product(a, c));
        assert_eq!(nim_product(a, 1), a);
        assert_eq!(nim_square(a ^ b), nim_square(a) ^ nim_square(b));
        assert_eq!(nim_product(a, nim_inverse(a).unwrap()), 1);
        assert_eq!(nim_power(a, u64::MAX), 1);
    }
    assert!(matches!(
        nim_inverse(0),
        Err(Error::InvalidInput { name: "a", .. })
    ));
}

/// Route P: each set of the nimbers below `2^(2^k)` is closed under the product, and a
/// product of distinct Fermat 2-powers is their ordinary product.
#[test]
fn subfields_and_fermat_powers() {
    for k in 0..6_u32 {
        let top = 1_u64 << (1_u32 << k);
        for w in values(u64::from(k) + 7, 40).windows(2) {
            let (a, b) = (w[0] % top, w[1] % top);
            assert!(nim_product(a, b) < top, "k = {k}");
        }
    }
    let fermat: Vec<u64> = (0..6_u32).map(|k| 1_u64 << (1_u32 << k)).collect();
    for (i, &f) in fermat.iter().enumerate() {
        for &g in &fermat[i + 1..] {
            assert_eq!(nim_product(f, g), f * g);
        }
        assert_eq!(nim_square(f), f + f / 2);
    }
}

/// Route P: the power laws `a^(m + n) = a^m (x) a^n` and `a^(m n) = (a^m)^n`.
#[test]
fn power_laws() {
    let v = values(12_345, 20);
    for w in v.windows(3) {
        let (a, m, n) = (w[0], w[1] % 1_000_003, w[2] % 1_000_003);
        assert_eq!(
            nim_power(a, m + n),
            nim_product(nim_power(a, m), nim_power(a, n))
        );
        assert_eq!(nim_power(a, m * n), nim_power(nim_power(a, m), n));
    }
    assert_eq!(nim_power(0, 5), 0);
}
