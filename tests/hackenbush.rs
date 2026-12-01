//! Tests of Blue-Red Hackenbush strings and Green Hackenbush trees: fixture replay and route P.

#[cfg(test)]
mod common;

use ricemath_cgt::hackenbush::{blue_red_string_value, green_tree_value};
use ricemath_cgt::{Dyadic, Error};

#[test]
fn replay_blue_red_string_value() {
    let r = common::replay("blue_red_string_value", |a| {
        blue_red_string_value(&common::colors(a[0])).map(common::one)
    });
    assert_eq!((r.rows, r.error_rows), (45, 2));
}

#[test]
fn replay_green_tree_value() {
    let r = common::replay("green_tree_value", |a| {
        green_tree_value(&common::list::<u32>(a[0])).map(common::one)
    });
    assert_eq!((r.rows, r.error_rows), (33, 3));
}

/// Route P: `n` blue edges are the integer `n`, and `n` red edges are `-n` (`n = 0..40`).
#[test]
fn single_colour_is_plus_or_minus_n() {
    for n in 0_usize..40 {
        let n_i = i64::try_from(n).unwrap();
        let blue = vec![true; n];
        let red = vec![false; n];
        assert_eq!(blue_red_string_value(&blue).unwrap(), Dyadic::from_int(n_i));
        assert_eq!(
            blue_red_string_value(&red).unwrap(),
            Dyadic::from_int(n_i.checked_neg().unwrap())
        );
    }
}

/// One Blue-Red string of `len` edges from a fixed mix of the seed (no fixture values).
fn colours_from(seed: u32, len: usize) -> Vec<bool> {
    (0..len)
        .map(|i| {
            let bit = u32::try_from(i).unwrap().wrapping_add(seed);
            (bit.wrapping_mul(bit).wrapping_add(bit / 3)) % 2 == 1
        })
        .collect()
}

/// Route P: swapping blue and red negates the value, on 20 strings.
#[test]
fn colour_swap_negates_the_value() {
    for k in 0_u32..20 {
        let len = usize::try_from(k % 12).unwrap() + 1;
        let edges = colours_from(k, len);
        let swapped: Vec<bool> = edges.iter().map(|edge| !edge).collect();
        let value = blue_red_string_value(&edges).unwrap();
        let flipped = blue_red_string_value(&swapped).unwrap();
        assert_eq!(flipped, value.try_neg().unwrap(), "seed {k}");
    }
}

/// Route P: the three short strings of the row (`BR`, `BRR`, `BBR`).
#[test]
fn short_strings_match_berlekamp() {
    assert_eq!(
        blue_red_string_value(&[true, false]).unwrap(),
        Dyadic::new(1, 1).unwrap()
    );
    assert_eq!(
        blue_red_string_value(&[true, false, false]).unwrap(),
        Dyadic::new(1, 2).unwrap()
    );
    assert_eq!(
        blue_red_string_value(&[true, true, false]).unwrap(),
        Dyadic::new(3, 1).unwrap()
    );
}

/// Route P: an exponent above 62 does not fit a `Dyadic` (`B` then 63 red edges).
#[test]
fn exponent_above_62_is_no_value() {
    let mut edges = vec![false; 64];
    edges[0] = true;
    assert!(matches!(
        blue_red_string_value(&edges),
        Err(Error::NoValue { .. })
    ));
}

/// A stalk of `n` green edges: `parent = [0, 1, .., n - 1]`.
fn stalk(n: u32) -> Vec<u32> {
    (0..n).collect()
}

/// Two stalks of lengths `a` and `b` joined only at the ground.
fn two_stalks(a: u32, b: u32) -> Vec<u32> {
    let mut parent: Vec<u32> = (0..a).collect();
    if b > 0 {
        parent.push(0);
        for k in 1..b {
            parent.push(a.checked_add(k).unwrap());
        }
    }
    parent
}

/// Route P: a green stalk of `n` edges is the nimber `n` (`n` up to the 256-edge limit).
#[test]
fn green_stalk_is_its_length() {
    for n in 0_u32..=256 {
        assert_eq!(
            green_tree_value(&stalk(n)).unwrap(),
            u64::from(n),
            "stalk {n}"
        );
    }
}

/// Route P: `n` green edges on the ground (a star) have nimber `n mod 2`.
#[test]
fn green_ground_edges_are_parity() {
    for n in 0_u32..=256 {
        let parent = vec![0_u32; usize::try_from(n).unwrap()];
        assert_eq!(
            green_tree_value(&parent).unwrap(),
            u64::from(n % 2),
            "star {n}"
        );
    }
}

/// Route P: two green stalks on the ground have the nim sum of their lengths.
#[test]
fn green_two_stalks_are_nim_sum() {
    for a in 0_u32..24 {
        for b in 0_u32..24 {
            assert_eq!(
                green_tree_value(&two_stalks(a, b)).unwrap(),
                u64::from(a) ^ u64::from(b),
                "a={a} b={b}"
            );
        }
    }
    let edges = [
        (0_u32, 256),
        (256, 0),
        (128, 128),
        (1, 255),
        (255, 1),
        (7, 249),
    ];
    for (a, b) in edges {
        assert_eq!(
            green_tree_value(&two_stalks(a, b)).unwrap(),
            u64::from(a) ^ u64::from(b),
            "a={a} b={b}"
        );
    }
}

/// Route P: a parent index at or above its vertex, and 257 edges, are `InvalidInput`.
#[test]
fn green_bad_parent_is_invalid_input() {
    let bad: [&[u32]; 5] = [&[1], &[0, 2], &[0, 1, 3], &[0, 3, 1], &[5]];
    for parent in bad {
        assert!(
            matches!(
                green_tree_value(parent),
                Err(Error::InvalidInput { name: "parent", .. })
            ),
            "{parent:?}"
        );
    }
    let too_many = vec![0_u32; 257];
    assert!(matches!(
        green_tree_value(&too_many),
        Err(Error::InvalidInput { name: "parent", .. })
    ));
}
