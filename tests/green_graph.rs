//! Green graph fixture replay and independent route P properties.
#[cfg(test)]
mod common;

use ricemath_cgt::Error;
use ricemath_cgt::hackenbush::{green_graph_value, green_tree_value};

#[test]
fn trees_and_graph_symmetries() {
    for n in 0..=256_u32 {
        let parents: Vec<u32> = (0..n).map(|v| v / 2).collect();
        let edges: Vec<_> = parents.iter().zip(1..).map(|(&p, v)| (p, v)).collect();
        let value = green_graph_value(&edges).unwrap();
        assert_eq!(value, green_tree_value(&parents).unwrap());
        let renamed: Vec<_> = edges
            .iter()
            .rev()
            .map(|&(u, v)| {
                let rename = |x| if x == 0 { 0 } else { 257 - x };
                (rename(v), rename(u))
            })
            .collect();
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
            assert_eq!(
                green_graph_value(&joined).unwrap(),
                green_graph_value(&cycle).unwrap() ^ green_graph_value(&other).unwrap()
            );
            joined.extend([(250, 251), (251, 252), (252, 250), (253, 253)]);
            assert_eq!(
                green_graph_value(&joined).unwrap(),
                green_graph_value(&cycle).unwrap() ^ green_graph_value(&other).unwrap()
            );
            joined.reverse();
            let renamed: Vec<_> = joined.iter().map(|&(u, v)| (v, u)).collect();
            assert_eq!(green_graph_value(&renamed), green_graph_value(&joined));
        }
    }
}

#[test]
fn rejects_invalid_edges_before_discarding_floating_parts() {
    for edges in [vec![(0, 0); 257], vec![(257, 257)], vec![(0, u32::MAX)]] {
        assert!(matches!(
            green_graph_value(&edges),
            Err(Error::InvalidInput { name: "edges", .. })
        ));
    }
}

#[test]
fn replay_green_graph_value() {
    let (mut rows, mut errors, mut independent) = (0, 0, 0);
    for line in include_str!("data/green_graph.tsv").lines() {
        if line.starts_with('#') || line.starts_with("function\t") {
            continue;
        }
        let fields: Vec<_> = line.split('\t').collect();
        let [function, case, args, error, o, x] = fields.as_slice() else {
            panic!("invalid fixture row: {line}");
        };
        assert_eq!(*function, "green_graph_value");
        let edges: Vec<(u32, u32)> = if *args == "empty" {
            vec![]
        } else {
            args.split(',')
                .map(|edge| {
                    let (u, v) = edge.split_once('-').unwrap();
                    (u.parse().unwrap(), v.parse().unwrap())
                })
                .collect()
        };
        let result = green_graph_value(&edges);
        if *error == "-" {
            assert_eq!(result.unwrap().to_string(), *o, "{case}");
            if *x != "-" {
                assert_eq!(o, x, "{case}");
                independent += 1;
            }
        } else {
            let tag = match result.unwrap_err() {
                Error::InvalidInput { name, .. } => format!("InvalidInput:{name}"),
                Error::NoValue { .. } => "NoValue".to_owned(),
                other => panic!("unexpected error: {other}"),
            };
            assert_eq!(tag, *error, "{case}");
            assert_eq!((*o, *x), ("-", "-"));
            errors += 1;
        }
        rows += 1;
    }
    assert_eq!((rows, errors, independent), (45, 2, 42));
}
