//! Boundary regressions for the Wythoff, octal and thermograph mutation audit.

#[cfg(test)]
mod common;

use ricemath_cgt::{Dyadic, Error, thermograph, thermograph_of_number};

#[test]
fn meeting_between_nonzero_breakpoints_uses_elapsed_time() -> Result<(), Error> {
    // Given H={4|0}, its left wall is 4-t until t=2.
    // For {5|H}, LS=5-t and RS=4 meet at t=1 with value 4.
    let number = |n| thermograph_of_number(Dyadic::from_int(n));
    let hot = thermograph(&[number(4)?], &[number(0)?])?;
    let game = thermograph(&[number(5)?], &[hot])?;
    assert_eq!(game.temperature(), Dyadic::ONE);
    assert_eq!(game.mast(), Dyadic::from_int(4));
    assert_eq!(
        game.left_wall(),
        &[
            [Dyadic::from_int(-1), Dyadic::from_int(6)],
            [Dyadic::ONE, Dyadic::from_int(4)],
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
