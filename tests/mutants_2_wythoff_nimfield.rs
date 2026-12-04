//! Observable boundary regressions for the second mutation audit.
#[cfg(test)]
mod common;

use ricemath_cgt::Error;
use ricemath_cgt::hackenbush::green_graph_value;

#[test]
fn graph_rejects_either_invalid_endpoint_before_traversal() {
    // Given one invalid label, when evaluated, then validation names `edges`,
    // including an invalid label in a component disconnected from ground.
    for invalid in [257, 258, u32::MAX] {
        for edges in [
            &[(0, invalid)][..],
            &[(invalid, 0)],
            &[(1, invalid)],
            &[(invalid, 1)],
            &[(invalid, invalid)],
            &[(0, 256), (1, invalid)],
        ] {
            assert!(matches!(
                green_graph_value(edges),
                Err(Error::InvalidInput { name: "edges", .. })
            ));
        }
    }
}

#[test]
fn graph_accepts_the_last_label_in_either_endpoint() {
    // Given a boundary-labelled stem and loop, when either edge is cut,
    // then the options have values 0 and 1, so the graph has mex 2.
    for edges in [
        &[(0, 256)][..],
        &[(256, 0)],
        &[(0, 256), (1, 256)],
        &[(256, 1), (256, 0)],
    ] {
        assert_eq!(
            green_graph_value(edges),
            Ok(u64::try_from(edges.len()).unwrap())
        );
    }
    assert_eq!(green_graph_value(&[(256, 256), (256, 0)]), Ok(2));
    assert_eq!(green_graph_value(&[(1, 256), (256, 256)]), Ok(0));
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
