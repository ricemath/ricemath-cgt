//! Boundary contracts for the fourth mutation review.

#[cfg(test)]
mod common;

use ricemath_cgt::nimfield::{nim_discrete_log, nim_product_128, nim_square_128};
use ricemath_cgt::nimpos::staircase_nim_winning_move;
use ricemath_cgt::{Dyadic, Error, from_sign_expansion, nim_product, sign_expansion};

#[test]
fn zero_sign_path_and_invalid_zero_sign() {
    // Given zero and a sentinel buffer, when encoding, then no slot changes;
    // when decoding a zero sign, then validation rejects it before traversal.
    let mut out = [7; 1];
    assert_eq!(sign_expansion(Dyadic::ZERO, &mut out), Ok(0));
    assert_eq!(out, [7]);
    assert_eq!(from_sign_expansion(&[]), Ok(Dyadic::ZERO));
    assert!(matches!(
        from_sign_expansion(&[1, 0, -1]),
        Err(Error::InvalidInput { name: "signs", .. })
    ));
}

#[test]
fn staircase_zero_sum_and_exact_transfer() {
    // Given equal active heaps, when choosing a move, then none exists;
    // given one coin on the intervening step, then moving exactly it wins.
    assert_eq!(staircase_nim_winning_move(&[1, u64::MAX, 1]), None);
    assert_eq!(staircase_nim_winning_move(&[0, 1, 1]), Some((1, 1)));
    assert_eq!(staircase_nim_winning_move(&[0, 0, 1]), Some((2, 1)));
}

#[test]
fn field_products_cancel_overlapping_low_bits() {
    // Given F = 2^64 and F*F = F xor 2^63, distributivity implies
    // (F xor 2^63)*F = (F xor 2^63) xor (2^63*F).
    let f = 1_u128 << 64;
    let half = 1_u128 << 63;
    assert_eq!(nim_product(2, 3), 1); // mex{0, 2, 3}.
    assert_eq!(nim_product_128(f ^ half, f), f ^ half ^ (half << 64));
    // Squaring is additive in characteristic two; the low halves cancel.
    assert_eq!(nim_square_128(f ^ 1), (f ^ half) ^ 1);
}

#[test]
fn logarithm_wraps_the_small_prime_cycle() {
    // Given the field {0,1,2,3}, when taking logs to base two, then
    // the cycle 1,2,3 has the reduced exponents 0,1,2.
    for (target, exponent) in [(1, 0), (2, 1), (3, 2)] {
        assert_eq!(nim_discrete_log(2, target), Ok(exponent));
    }
}
