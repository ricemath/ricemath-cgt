//! Contracts behind the equivalent mutants of the sixth mutation review (`docs/mutants/6-wythoff-nimfield.md`).

#[cfg(test)]
mod common;

use ricemath_cgt::nimfield::{nim_product_128, nim_square_128};
use ricemath_cgt::nimpos::staircase_nim_winning_move;
use ricemath_cgt::octal::hex_grundy;
use ricemath_cgt::{Dyadic, from_sign_expansion, octal_grundy, sign_expansion, wythoff_pair};

#[test]
fn wythoff_pairs_increase_in_both_coordinates() {
    // Given consecutive Wythoff pairs, when compared, then both coordinates grow,
    // so ordering candidates by sum or by product gives the same order.
    let mut previous = wythoff_pair(0).unwrap();
    assert_eq!(previous, (0, 0));
    for k in 1..5000 {
        let pair = wythoff_pair(k).unwrap();
        assert!(pair.0 > previous.0 && pair.1 > previous.1, "k = {k}");
        assert!(pair.0 <= pair.1, "k = {k}");
        previous = pair;
    }
}

#[test]
fn staircase_moves_are_nonzero_and_reach_zero_sum() {
    // Given every board of four steps with up to five coins on a step, when a
    // winning move exists, then it moves at least one coin and leaves sum zero.
    let sum = |coins: &[u64]| coins.iter().step_by(2).fold(0, |a, &c| a ^ c);
    for code in 0..6_u64.pow(4) {
        let mut coins = [code % 6, code / 6 % 6, code / 36 % 6, code / 216];
        let Some((i, count)) = staircase_nim_winning_move(&coins) else {
            assert_eq!(sum(&coins), 0, "{coins:?}");
            continue;
        };
        assert!(count > 0 && count <= coins[i], "{coins:?}");
        coins[i] -= count;
        if i > 0 {
            coins[i - 1] += count;
        }
        assert_eq!(sum(&coins), 0, "{coins:?}");
    }
}

#[test]
fn sign_expansions_round_trip() {
    // Given every sign string of length at most ten, when decoded and encoded
    // again, then the same signs come back.
    for len in 0..=10_u32 {
        for bits in 0..1_u32 << len {
            let signs: Vec<i8> = (0..len)
                .map(|j| if bits >> j & 1 == 1 { 1 } else { -1 })
                .collect();
            let x = from_sign_expansion(&signs).unwrap();
            let mut out = [0_i8; 10];
            let n = sign_expansion(x, &mut out).unwrap();
            assert_eq!(&out[..n], &signs[..], "{x:?}");
        }
    }
    assert_eq!(from_sign_expansion(&[]), Ok(Dyadic::ZERO));
}

#[test]
fn product_128_halves_do_not_overlap() {
    // Given nimbers below 2^64, when multiplied in the 128-bit field, then the
    // product stays below 2^64 (a subfield), and a square equals a self product.
    let samples = [
        1_u128,
        2,
        3,
        0xdead_beef,
        u128::from(u64::MAX),
        1 << 64,
        (1 << 64) | 5,
    ];
    for &a in &samples {
        assert_eq!(nim_square_128(a), nim_product_128(a, a), "{a:#x}");
        for &b in &samples {
            if a >> 64 == 0 && b >> 64 == 0 {
                assert_eq!(nim_product_128(a, b) >> 64, 0, "{a:#x} {b:#x}");
            }
        }
    }
    let top = u128::MAX;
    assert_eq!(nim_square_128(top), nim_product_128(top, top));
}

#[test]
fn hex_digits_below_eight_match_octal_codes() {
    // Given codes whose digits are all below eight, when read as hexadecimal
    // and as octal, then both give the same Grundy values.
    for code in ["0.77", "0.07", "0.137", "0.4", "0.6", "0.51"] {
        let (mut hex, mut oct) = ([0; 40], [0; 40]);
        hex_grundy(code, &mut hex).unwrap();
        octal_grundy(code, &mut oct).unwrap();
        assert_eq!(hex, oct, "{code}");
    }
}
