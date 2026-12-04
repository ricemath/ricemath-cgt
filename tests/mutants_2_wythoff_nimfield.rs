//! Observable boundary regressions for the second mutation audit.
#[cfg(test)]
mod common;

use ricemath_cgt::Error;
use ricemath_cgt::hackenbush::green_graph_value;

#[test]
fn graph_rejects_either_invalid_endpoint_before_traversal() {
    // Given one invalid label, when evaluated, then validation names `edges`,
    // including an invalid label in a component disconnected from ground.
    for edges in [&[(0, 257)][..], &[(257, 0)], &[(1, 257)], &[(257, 1)]] {
        assert!(matches!(
            green_graph_value(edges),
            Err(Error::InvalidInput { name: "edges", .. })
        ));
    }
    assert_eq!(green_graph_value(&[(0, 256)]), Ok(1));
}

#[test]
fn zero_sign_expansion_writes_no_signs() -> Result<(), Error> {
    // Given zero and spare output, when encoded, then no sign is written.
    let mut signs = [7; 2];
    assert_eq!(
        ricemath_cgt::sign_expansion(ricemath_cgt::Dyadic::ZERO, &mut signs)?,
        0
    );
    assert_eq!(signs, [7; 2]);
    Ok(())
}
