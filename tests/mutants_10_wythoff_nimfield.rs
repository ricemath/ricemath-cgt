//! Boundary checks for places named in `docs/mutants/10-wythoff-nimfield.md`.
//!
//! The reference values come from the rules of the games and from exact mathematics.

use ricemath_cgt::nimfield::nim_discrete_log;
use ricemath_cgt::nimpos::staircase_nim_winning_move;
use ricemath_cgt::octal::hex_grundy;
use ricemath_cgt::surreal::{from_sign_expansion, sign_expansion};
use ricemath_cgt::{Dyadic, nim_power};

#[test]
fn staircase_no_move_when_odd_steps_sum_to_zero() {
    // Odd-step coins 3 and 3 have nim sum 0: a P-position, so no winning move.
    assert_eq!(staircase_nim_winning_move(&[3, 5, 3]), None);
    assert_eq!(staircase_nim_winning_move(&[]), None);
    // Removing 1 coin from step 0 leaves odd-step sum 1 ^ 1 = 0.
    assert_eq!(staircase_nim_winning_move(&[2, 0, 1]), Some((0, 1)));
}

#[test]
fn hex_grundy_small_code() {
    let mut a = [0; 3];
    hex_grundy("4.0", &mut a).unwrap();
    assert_eq!(a, [0, 0, 1]);
}

#[test]
fn sign_expansion_of_zero_is_empty_and_round_trips() {
    let mut out = [0_i8; 4];
    assert_eq!(sign_expansion(Dyadic::ZERO, &mut out), Ok(0));
    assert_eq!(from_sign_expansion(&[]), Ok(Dyadic::ZERO));
    assert_eq!(from_sign_expansion(&[1]), Ok(Dyadic::ONE));
    assert_eq!(sign_expansion(Dyadic::ONE, &mut out), Ok(1));
    assert_eq!(out.first(), Some(&1));
    assert!(from_sign_expansion(&[1, 0]).is_err());
}

#[test]
fn nim_power_and_log_stop_at_zero_exponent() {
    // Exponent zero gives 1 and the loops end.
    assert_eq!(nim_power(5, 0), 1);
    assert_eq!(nim_discrete_log(2, 3), Ok(2));
    assert_eq!(nim_discrete_log(7, 1), Ok(0));
}
