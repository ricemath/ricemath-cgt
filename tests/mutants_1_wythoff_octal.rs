//! Boundary regressions for the Wythoff, octal and thermograph mutation audit.

#[cfg(test)]
mod common;

use ricemath_cgt::{Dyadic, Error, thermograph, thermograph_of_number};

#[test]
fn meeting_between_nonzero_breakpoints_uses_elapsed_time() -> Result<(), Error> {
    // Given H={4|0}, its right wall is t until 2, then the mast 2.
    // For {3|H}, LS=3-t and RS=2t meet at t=1 with value 2.
    let number = |n| thermograph_of_number(Dyadic::from_int(n));
    let hot = thermograph(&[number(4)?], &[number(0)?])?;
    let game = thermograph(&[number(3)?], &[hot])?;
    assert_eq!(game.temperature(), Dyadic::ONE);
    assert_eq!(game.mast(), Dyadic::from_int(2));
    assert_eq!(
        game.left_wall(),
        &[
            [Dyadic::from_int(-1), Dyadic::from_int(4)],
            [Dyadic::ONE, Dyadic::from_int(2)],
        ]
    );
    Ok(())
}
