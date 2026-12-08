//! Contracts behind the equivalent mutants of the seventh mutation review
//! (`docs/mutants/7-wythoff-nimfield.md`). Each test checks a result that a user can see,
//! against exact mathematics, at the places where the listed mutants change the code.

use ricemath_cgt::nimfield::{nim_discrete_log, nim_product_128, nim_square_128};
use ricemath_cgt::octal::hex_grundy;
use ricemath_cgt::{
    Dyadic, from_sign_expansion, is_wythoff_p_position, nim_order, nim_power, nim_product,
    sign_expansion, wythoff_pair, wythoff_winning_move,
};

/// True when `a = floor(k * phi)`, that is `2a - k <= sqrt(5 k^2) < 2a + 2 - k`, tested with
/// squares in exact integer arithmetic.
fn is_floor_k_phi(k: u64, a: u64) -> bool {
    let (k, a) = (u128::from(k), u128::from(a));
    let five = 5 * k * k;
    let Some(low) = (2 * a).checked_sub(k) else {
        return false;
    };
    let high = low + 2;
    low * low <= five && high * high > five
}

#[test]
fn wythoff_pair_is_exact_floor_at_square_boundaries() {
    // Given indexes where 5 k^2 is next to a perfect square (Pell solutions of
    // x^2 - 5 k^2 = +-1 and +-4) and a range of small and large indexes, when the pair is
    // computed, then a_k is exactly floor(k phi) and b_k = a_k + k.
    let mut indexes: Vec<u64> = (0..=600).collect();
    // k = Fibonacci numbers: 5 F^2 +- 4 is a square, the closest case for the square root.
    let (mut f0, mut f1) = (1_u64, 1_u64);
    while f1 < (1 << 62) {
        indexes.extend([f1 - 1, f1, f1 + 1]);
        (f0, f1) = (f1, f0 + f1);
    }
    indexes.extend([(1 << 62) - 1, 1 << 62, 7_000_000_000_000_000_000]);
    for k in indexes {
        let (a, b) = wythoff_pair(k).expect("pair fits u64");
        assert!(is_floor_k_phi(k, a), "k = {k}, a = {a}");
        assert_eq!(b - a, k);
    }
}

#[test]
fn wythoff_winning_move_takes_the_largest_total() {
    // Given every N-position with heaps up to 40, when a winning move is chosen, then it is a
    // legal move to a P-position, and no other legal move to a P-position leaves more
    // tokens, or the same total with a larger first heap.
    for a in 0..=40_u64 {
        for b in 0..=40_u64 {
            let got = wythoff_winning_move(a, b);
            if is_wythoff_p_position(a, b) {
                assert_eq!(got, None);
                continue;
            }
            let mut best: Option<(u64, u64)> = None;
            for x in 0..=a {
                for y in 0..=b {
                    let legal = (x, y) != (a, b) && (x == a || y == b || a - x == b - y);
                    if legal && is_wythoff_p_position(x, y) {
                        let better = best.is_none_or(|(u, v)| (x + y, x) > (u + v, u));
                        if better {
                            best = Some((x, y));
                        }
                    }
                }
            }
            assert_eq!(got, best, "a = {a}, b = {b}");
        }
    }
}

#[test]
fn nim_product_128_with_two_pow_64_is_a_shift() {
    // Given F = 2^64 and x, y < F, when multiplied, then x (x) F = x * F (an ordinary
    // product with a Fermat 2-power), so (x F) (x) y = (x (x) y) F and the low half is 0.
    let samples = [1_u64, 2, 3, 0xff, 0x1234_5678_9abc_def0, u64::MAX, 1 << 63];
    for &x in &samples {
        for &y in &samples {
            let high = u128::from(x) << 64;
            assert_eq!(nim_product_128(high, 1), high);
            assert_eq!(
                nim_product_128(high, u128::from(y)),
                u128::from(nim_product(x, y)) << 64
            );
            let mixed = high | u128::from(y);
            assert_eq!(nim_square_128(mixed), nim_product_128(mixed, mixed));
        }
    }
}

#[test]
fn nim_discrete_log_inverts_nim_power() {
    // Given bases with orders that use every prime factor of 2^64 - 1, when the log of
    // base^e is taken, then it returns e modulo the order of the base.
    for base in [2_u64, 3, 16, 0x8000_0000_0000_0001, u64::MAX] {
        let order = nim_order(base).expect("nonzero base");
        for e in [0_u64, 1, 2, 6_700_416, 6_700_417, 1 << 40, u64::MAX - 1] {
            let e = e % order;
            assert_eq!(nim_discrete_log(base, nim_power(base, e)), Ok(e));
        }
    }
}

#[test]
fn sign_expansion_of_zero_and_signs_of_zero() {
    // Given 0, when encoded into an empty buffer, then the length is 0; given a sign 0,
    // when decoded, then the input is rejected; given only +1 or only -1 signs, then the
    // result is the signed count.
    assert_eq!(sign_expansion(Dyadic::ZERO, &mut []), Ok(0));
    assert!(from_sign_expansion(&[0]).is_err());
    assert!(from_sign_expansion(&[1, 0]).is_err());
    assert_eq!(from_sign_expansion(&[1, 1, 1]), Dyadic::new(3, 0));
    assert_eq!(from_sign_expansion(&[-1, -1]), Dyadic::new(-2, 0));
    let mut out = [0_i8; 3];
    assert_eq!(
        sign_expansion(Dyadic::new(-3, 0).expect("fits"), &mut out),
        Ok(3)
    );
    assert_eq!(out, [-1, -1, -1]);
}

#[test]
fn hex_digit_values_keep_their_bits() {
    // Given a code that differs only in one hexadecimal digit, when evaluated, then the
    // values depend only on the bits 1, 2, 4 and 8 of that digit: '9' and the letters
    // give different games, and the digit and the same bits in a letter agree.
    let mut nine = [0_u32; 24];
    let mut three = [0_u32; 24];
    let mut b = [0_u32; 24];
    hex_grundy("0.9", &mut nine).expect("valid code");
    hex_grundy("0.3", &mut three).expect("valid code");
    hex_grundy("0.b", &mut b).expect("valid code");
    assert_ne!(nine, three);
    assert_ne!(nine, b);
    // Bit 1 alone removes a whole heap of one token: only n = 1 has a move, so the values
    // are 0, 1, then 0.
    let mut one = [0_u32; 4];
    hex_grundy("0.1", &mut one).expect("valid code");
    assert_eq!(one, [0, 1, 0, 0]);
}
