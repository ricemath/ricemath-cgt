//! Observable boundary regressions for the second mutation audit.
#[cfg(test)]
mod common;

use ricemath_cgt::Error;
use ricemath_cgt::hackenbush::green_graph_value;
use ricemath_cgt::octal::hex_grundy;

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
fn hexadecimal_letter_preserves_the_single_heap_move_bit() -> Result<(), Error> {
    // Given code `0.a`, removing one token may leave one or three heaps.
    // When heaps of size 0, 1, 2 are evaluated, only size 2 has a move:
    // it leaves a singleton with no moves, so its mex is 1.
    let mut values = [99; 3];
    hex_grundy("0.a", &mut values)?;
    assert_eq!(values, [0, 0, 1]);
    Ok(())
}
