//! Mutation review 8: checks at the places named in `docs/mutants/8-wythoff-nimfield.md`.
//!
//! Each MISSED mutant of this review is equivalent; these tests check the results at those
//! places by game rules and field laws, not by the formulas of the code.

use ricemath_cgt::nimfield::{nim_power_128, nim_product_128, nim_square_128};
use ricemath_cgt::nimpos::staircase_nim_winning_move;
use ricemath_cgt::surreal::{birthday, from_sign_expansion, sign_expansion};

fn odd_step_xor(coins: &[u64]) -> u64 {
    coins.iter().step_by(2).fold(0, |a, &c| a ^ c)
}

// Apply the staircase move `(i, k)`: take `k` coins from step `i`, move them one step down.
fn apply(coins: &[u64], i: usize, k: u64) -> Vec<u64> {
    let mut next = coins.to_vec();
    next[i] -= k;
    if i > 0 {
        next[i - 1] += k;
    }
    next
}

#[test]
fn staircase_move_is_legal_and_reaches_a_p_position() {
    // Given every staircase of 3 steps with up to 7 coins per step, when a winning move is
    // asked for, then None comes exactly for a zero xor of the odd steps, and otherwise the
    // move is legal and its result has a zero xor.
    for a in 0..8_u64 {
        for b in 0..8_u64 {
            for c in 0..8_u64 {
                let coins = [a, b, c];
                match staircase_nim_winning_move(&coins) {
                    None => assert_eq!(odd_step_xor(&coins), 0, "{coins:?}"),
                    Some((i, k)) => {
                        assert!(k >= 1 && k <= coins[i], "{coins:?} -> ({i}, {k})");
                        assert_eq!(odd_step_xor(&apply(&coins, i, k)), 0, "{coins:?}");
                    }
                }
            }
        }
    }
}

#[test]
fn nim_square_128_equals_product_with_itself() {
    // Given nimbers with bits in both 64-bit halves, when squared, then the square equals the
    // nim product of the nimber with itself, and squaring is additive (Frobenius map).
    let values: [u128; 8] = [
        1,
        2,
        u128::from(u64::MAX),
        1 << 64,
        (1 << 64) | 1,
        u128::MAX,
        (u128::MAX >> 1) ^ 0x5555,
        (3 << 100) | (7 << 40) | 9,
    ];
    for &a in &values {
        assert_eq!(nim_square_128(a), nim_product_128(a, a), "{a:#x}");
        for &b in &values {
            assert_eq!(nim_square_128(a ^ b), nim_square_128(a) ^ nim_square_128(b));
            assert_eq!(nim_product_128(a, b), nim_product_128(b, a));
        }
    }
}

#[test]
fn nim_power_128_counts_exponents() {
    // Given a nimber with bits in both halves, when raised to small exponents, then the powers
    // follow a^(m + n) = a^m (x) a^n and a^0 = 1.
    let a: u128 = (1 << 127) | (1 << 64) | 5;
    assert_eq!(nim_power_128(a, 0), 1);
    assert_eq!(nim_power_128(a, 1), a);
    for m in 0..6_u128 {
        for n in 0..6_u128 {
            assert_eq!(
                nim_power_128(a, m + n),
                nim_product_128(nim_power_128(a, m), nim_power_128(a, n))
            );
        }
    }
}

#[test]
fn sign_expansions_round_trip_and_reject_zero_signs() {
    // Given every sign sequence up to length 6, when it is read and written again, then the
    // written prefix gives the same number, its length is the birthday, and an entry 0 is
    // rejected.
    for len in 0..=6_usize {
        for mask in 0..(1_u32 << len) {
            let signs: Vec<i8> = (0..len)
                .map(|bit| if mask >> bit & 1 == 1 { 1 } else { -1 })
                .collect();
            let x = from_sign_expansion(&signs).expect("valid signs");
            let mut out = [0_i8; 8];
            let n = sign_expansion(x, &mut out).expect("buffer is long enough");
            assert_eq!(u64::try_from(n).ok(), Some(birthday(x)));
            assert_eq!(from_sign_expansion(&out[..n]).expect("valid signs"), x);
            let mut bad = signs.clone();
            bad.push(0);
            assert!(from_sign_expansion(&bad).is_err());
        }
    }
}
