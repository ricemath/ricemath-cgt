//! Boundary regressions for the Wythoff, octal and thermograph mutation audit.

#[cfg(test)]
mod common;

use ricemath_cgt::{Dyadic, Error, thermograph, thermograph_of_number};

#[test]
fn scaffold_switch_inside_an_option_interval_is_a_wall_corner() -> Result<(), Error> {
    // H={2|-2} has RW=t-2 until t=2. Thus the left scaffold from
    // [H,-1] switches from -1-t to -2 at t=1, then to -t at t=2.
    // Against the right number -5 it meets RS=-5+t at t=5/2.
    // The additional right option {10|-10} contributes a later breakpoint
    // at t=10 while its scaffold 10 never attains the right minimum.
    let number = |n| thermograph_of_number(Dyadic::from_int(n));
    let hot = thermograph(&[number(2)?], &[number(-2)?])?;
    let later = thermograph(&[number(10)?], &[number(-10)?])?;
    let game = thermograph(&[hot, number(-1)?], &[number(-5)?, later])?;
    let meeting = Dyadic::new(5, 1)?;
    let mast = Dyadic::new(-5, 1)?;
    assert_eq!(game.temperature(), meeting);
    assert_eq!(game.mast(), mast);
    assert_eq!(
        game.left_wall(),
        &[
            [Dyadic::from_int(-1), Dyadic::ZERO],
            [Dyadic::ONE, Dyadic::from_int(-2)],
            [Dyadic::from_int(2), Dyadic::from_int(-2)],
            [meeting, mast],
        ]
    );
    assert_eq!(
        game.right_wall(),
        &[
            [Dyadic::from_int(-1), Dyadic::from_int(-6)],
            [meeting, mast]
        ]
    );
    Ok(())
}

#[test]
fn hexadecimal_mex_crosses_a_bitset_word() -> Result<(), Error> {
    // Given removal of 1..=32 tokens with up to three remaining heaps, every
    // smaller nimber is reachable up to heap size 64 (see the audit proof).
    let mut out = [0_u32; 65];
    ricemath_cgt::octal::hex_grundy("0.ffffffffffffffffffffffffffffffff", &mut out)?;
    for (heap, &value) in out.iter().enumerate() {
        assert_eq!(usize::try_from(value), Ok(heap));
    }
    Ok(())
}
