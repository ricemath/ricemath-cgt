//! Green graph fixture replay and independent route P properties.
#[cfg(test)]
mod common;

use ricemath_cgt::hackenbush::{green_graph_value, green_tree_value};
use ricemath_cgt::Error;

#[test]
fn trees_and_graph_symmetries() {
    for n in 0..=256_u32 {
        let parents: Vec<u32> = (0..n).map(|v| v / 2).collect();
        let edges: Vec<_> = parents.iter().zip(1..).map(|(&p, v)| (p, v)).collect();
        let value = green_graph_value(&edges).unwrap();
        assert_eq!(value, green_tree_value(&parents).unwrap());
        let renamed: Vec<_> = edges.iter().rev().map(|&(u, v)| {
            let rename = |x| if x == 0 { 0 } else { 257 - x };
            (rename(v), rename(u))
        }).collect();
        assert_eq!(green_graph_value(&renamed).unwrap(), value);
    }
    for n in 1..=6_u32 {
        let cycle: Vec<_> = (0..n).map(|v| (v, (v + 1) % n)).collect();
        for m in 1..=6_u32 {
            let other: Vec<_> = (0..m).map(|v| (v, (v + 1) % m)).collect();
            let mut joined = cycle.clone();
            joined.extend(other.iter().map(|&(u, v)| {
                let shift = |x| if x == 0 { 0 } else { x + n };
                (shift(u), shift(v))
            }));
            assert_eq!(green_graph_value(&joined).unwrap(),
                green_graph_value(&cycle).unwrap() ^ green_graph_value(&other).unwrap());
            joined.extend([(250, 251), (251, 252), (252, 250), (253, 253)]);
            assert_eq!(green_graph_value(&joined).unwrap(), green_graph_value(&cycle).unwrap()
                ^ green_graph_value(&other).unwrap());
            joined.reverse();
            let renamed: Vec<_> = joined.iter().map(|&(u, v)| (v, u)).collect();
            assert_eq!(green_graph_value(&renamed), green_graph_value(&joined));
        }
    }
}

#[test]
fn rejects_invalid_edges_before_discarding_floating_parts() {
    for edges in [vec![(0, 0); 257], vec![(257, 257)], vec![(0, u32::MAX)]] {
        assert!(matches!(green_graph_value(&edges),
            Err(Error::InvalidInput { name: "edges", .. })));
    }
}
