//! SVERIF check: the crate against the fresh oracle points of `tests/sverif/generated/fresh_points.tsv`.
//! The crate is exact integer arithmetic, so each comparison is an equality of exact text.

use ricemath_cgt::{
    is_wythoff_p_position, nim_inverse, nim_order, nim_power, nim_product, nim_sqrt, nim_square,
    nim_trace, nim_winning_move, wythoff_pair, wythoff_winning_move,
};

const POINTS: &str = include_str!("sverif/generated/fresh_points.tsv");

fn nums(s: &str) -> Vec<u64> {
    s.split([';', ','])
        .map(|x| x.parse().expect("integer"))
        .collect()
}

fn pair(p: Option<(u64, u64)>) -> String {
    p.map_or("none".to_string(), |(a, b)| format!("{a};{b}"))
}

fn got(function: &str, args: &str) -> String {
    let n = nums(args);
    match function {
        "nim_product" => nim_product(n[0], n[1]).to_string(),
        "nim_square" => nim_square(n[0]).to_string(),
        "nim_power" => nim_power(n[0], n[1]).to_string(),
        "nim_inverse" => nim_inverse(n[0]).map_or("error".into(), |v| v.to_string()),
        "nim_sqrt" => nim_sqrt(n[0]).to_string(),
        "nim_trace" => nim_trace(n[0]).to_string(),
        "nim_order" => nim_order(n[0]).map_or("error".into(), |v| v.to_string()),
        "wythoff_pair" => {
            wythoff_pair(n[0]).map_or("error:NoValue".into(), |(a, b)| format!("{a};{b}"))
        }
        "is_wythoff_p_position" => is_wythoff_p_position(n[0], n[1]).to_string(),
        "wythoff_winning_move" => pair(wythoff_winning_move(n[0], n[1])),
        "nim_winning_move" => pair(nim_winning_move(&n).map(|(i, v)| (i as u64, v))),
        other => panic!("unknown function {other}"),
    }
}

fn run(function: &str) -> usize {
    let mut seen = 0;
    let mut bad = Vec::new();
    for line in POINTS.lines().filter(|l| !l.starts_with('#')) {
        let c: Vec<&str> = line.split('\t').collect();
        if c[0] != function {
            continue;
        }
        seen += 1;
        let g = got(c[0], c[1]);
        if g != c[2] {
            bad.push(format!("{}({}): oracle {} crate {}", c[0], c[1], c[2], g));
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
    seen
}

#[test]
fn header_names_generator_and_mpmath() {
    let first = POINTS.lines().next().unwrap();
    assert!(first.starts_with("# generator: tools/sverif/fresh_points.py "));
    assert!(first.contains(" mpmath "));
}

#[test]
fn fresh_nim_functions_match_oracle() {
    for f in [
        "nim_product",
        "nim_square",
        "nim_power",
        "nim_inverse",
        "nim_sqrt",
        "nim_trace",
        "nim_order",
    ] {
        assert!(run(f) >= 3, "{f}: fewer than 3 fresh points");
    }
}

#[test]
fn fresh_wythoff_functions_match_oracle() {
    for f in [
        "wythoff_pair",
        "is_wythoff_p_position",
        "wythoff_winning_move",
    ] {
        assert!(run(f) >= 3, "{f}: fewer than 3 fresh points");
    }
}

#[test]
fn fresh_nim_winning_move_matches_oracle_outcome() {
    // The crate returns (heap index, new size); the oracle states the same move form.
    assert!(run("nim_winning_move") >= 3);
}

#[test]
fn nim_inverse_of_zero_is_an_error() {
    assert!(nim_inverse(0).is_err());
}

#[test]
fn nim_inverse_is_a_right_inverse() {
    for a in [1u64, 2, 3, 255, 65_537, u64::MAX] {
        assert_eq!(nim_product(a, nim_inverse(a).unwrap()), 1);
    }
}

#[test]
fn wythoff_pair_past_u64_is_an_error() {
    assert!(wythoff_pair(u64::MAX).is_err());
}

/// Every D5, D6 and D7 row of the report holds a result and a non-empty evidence text.
#[test]
fn report_rows_d5_d6_d7_have_result_and_evidence() {
    let report = include_str!("../docs/sverif/report.md");
    let mut seen = 0;
    for line in report.lines() {
        let cells: Vec<&str> = line.split('|').map(str::trim).collect();
        let id = cells.get(1).copied().unwrap_or("");
        if !(id.starts_with("D5.") || id.starts_with("D6.") || id.starts_with("D7.")) {
            continue;
        }
        seen += 1;
        let result = cells.get(2).copied().unwrap_or("");
        let evidence = cells.get(3).copied().unwrap_or("");
        assert!(
            ["yes", "no", "S"].contains(&result),
            "{id}: result {result}"
        );
        assert!(!evidence.is_empty(), "{id}: no evidence");
    }
    assert_eq!(seen, 23, "rows D5.1-11, D6.1-6, D7.1-6");
}
