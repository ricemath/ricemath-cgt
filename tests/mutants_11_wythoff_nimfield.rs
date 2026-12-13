//! Boundary checks for places named in `docs/mutants/11-wythoff-nimfield.md`.
//!
//! The reference values come from the rules of the games and from exact mathematics.

use ricemath_cgt::nimfield::{nim_inverse_128, nim_product_128, nim_square_128};
use ricemath_cgt::nimpos::staircase_nim_winning_move;
use ricemath_cgt::surreal::{from_sign_expansion, sign_expansion};
use ricemath_cgt::wythoff::{is_wythoff_p_position, wythoff_winning_move};
use ricemath_cgt::{nim_inverse, nim_product, nim_square};

const SAMPLES: [u64; 5] = [
    0xFFFF_FFFF_FFFF_FFFF,
    0x0123_4567_89AB_CDEF,
    0xF0F0_F0F0_0F0F_0F0F,
    0x8000_0000_0000_0001,
    0x0000_FFFF_0000_FFFF,
];

#[test]
fn nim_product_has_field_laws_on_overlapping_halves() {
    assert_eq!(nim_product(16, 16), 24);
    for &a in &SAMPLES {
        assert_eq!(nim_product(a, nim_inverse(a).unwrap()), 1);
        assert_eq!(nim_square(a), nim_product(a, a));
        for &b in &SAMPLES {
            assert_eq!(nim_product(a, b), nim_product(b, a));
            for &c in &SAMPLES {
                assert_eq!(
                    nim_product(a, b ^ c),
                    nim_product(a, b) ^ nim_product(a, c)
                );
            }
        }
    }
}

#[test]
fn nim_128_has_field_laws_with_both_halves_set() {
    let v: Vec<u128> = SAMPLES
        .iter()
        .zip(SAMPLES.iter().rev())
        .map(|(&h, &l)| (u128::from(h) << 64) | u128::from(l))
        .collect();
    for &a in &v {
        assert_eq!(nim_product_128(a, nim_inverse_128(a).unwrap()), 1);
        assert_eq!(nim_square_128(a), nim_product_128(a, a));
        for &b in &v {
            assert_eq!(nim_product_128(a, b), nim_product_128(b, a));
            for &c in &v {
                assert_eq!(
                    nim_product_128(a, b ^ c),
                    nim_product_128(a, b) ^ nim_product_128(a, c)
                );
            }
        }
    }
}

#[test]
fn staircase_moves_on_even_and_odd_indexes() {
    // Odd-step sum is 1 ^ 3 = 2; the coin at index 1 gives 2 coins to raise coin 0 from 1 to 3.
    assert_eq!(staircase_nim_winning_move(&[1, 2, 3]), Some((1, 2)));
    // Sum 4 ^ 1 = 5 and 4 ^ 5 = 1 < 4: remove 3 coins from index 0.
    assert_eq!(staircase_nim_winning_move(&[4, 0, 1]), Some((0, 3)));
}

#[test]
fn sign_expansion_of_minus_one_round_trips() {
    let mut out = [0_i8; 4];
    assert_eq!(from_sign_expansion(&[-1]).map(|x| x.numerator()), Ok(-1));
    let x = from_sign_expansion(&[-1]).unwrap();
    assert_eq!(sign_expansion(x, &mut out), Ok(1));
    assert_eq!(out.first(), Some(&-1));
    assert!(from_sign_expansion(&[1, -1, 0]).is_err());
}

#[test]
fn wythoff_small_positions() {
    assert!(is_wythoff_p_position(1, 2));
    assert!(is_wythoff_p_position(3, 5));
    assert!(!is_wythoff_p_position(2, 2));
    assert_eq!(wythoff_winning_move(3, 4), Some((1, 2)));
    assert_eq!(wythoff_winning_move(1, 2), None);
    let (x, y) = wythoff_winning_move(2, 2).unwrap();
    assert!(is_wythoff_p_position(x, y) && x <= 2 && y <= 2 && (x, y) != (2, 2));
}
