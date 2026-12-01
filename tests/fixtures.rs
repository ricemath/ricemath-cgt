//! Checks of the fixture file itself: it holds every function of the plan, value rows and
//! error rows have the right fields, and the hard cases of `PLAN.md` have rows.

#[cfg(test)]
mod common;

use common::Table;

const FUNCTIONS: [&str; 26] = [
    "birthday",
    "blue_red_string_value",
    "canonical_options",
    "from_sign_expansion",
    "green_tree_value",
    "is_wythoff_p_position",
    "misere_nim_is_p_position",
    "moore_nim_is_p_position",
    "nim_inverse",
    "nim_order",
    "nim_power",
    "nim_product",
    "nim_sqrt",
    "nim_square",
    "nim_trace",
    "nim_winning_move",
    "octal_grundy",
    "octal_period",
    "sign_expansion",
    "simplest_between",
    "subtraction_grundy",
    "subtraction_period",
    "thermograph",
    "thermograph_of_number",
    "wythoff_pair",
    "wythoff_winning_move",
];

#[test]
fn the_file_holds_the_plan() {
    let t = Table::read();
    let c = t.col("function");
    let mut v: Vec<&str> = t.rows.iter().map(|r| r[c].as_str()).collect();
    v.sort_unstable();
    v.dedup();
    assert_eq!(v, FUNCTIONS);
}

#[test]
fn value_rows_have_values_and_error_rows_have_none() {
    let t = Table::read();
    let (e, o, x) = (t.col("error"), t.col("o"), t.col("x"));
    for r in &t.rows {
        if r[e] == "-" {
            assert!(r[o] != "-" && !r[o].is_empty(), "{r:?}");
            assert!(r[x] == "-" || r[x] == r[o], "{r:?}");
        } else {
            assert!(r[o] == "-" && r[x] == "-", "{r:?}");
            assert!(
                r[e] == "NoValue" || r[e].starts_with("InvalidInput:"),
                "{r:?}"
            );
        }
    }
}

/// True when `function` has a row whose args are `args` and whose error field is `error`.
fn has(t: &Table, function: &str, args: &str, error: &str) -> bool {
    let (f, a, e) = (t.col("function"), t.col("args"), t.col("error"));
    t.rows
        .iter()
        .any(|r| r[f] == function && r[a] == args && r[e] == error)
}

/// The value of `function` at `args`.
fn value(t: &Table, function: &str, args: &str) -> String {
    let (f, a, o) = (t.col("function"), t.col("args"), t.col("o"));
    t.rows
        .iter()
        .find(|r| r[f] == function && r[a] == args)
        .map_or_else(|| panic!("no row {function} {args}"), |r| r[o].clone())
}

/// The hard cases of `PLAN.md` have rows.
#[test]
fn the_hard_cases_have_rows() {
    let t = Table::read();
    assert!(has(&t, "nim_inverse", "0", "InvalidInput:a"));
    assert!(has(&t, "nim_order", "0", "InvalidInput:a"));
    assert!(has(
        &t,
        "nim_product",
        "18446744073709551615;18446744073709551615",
        "-"
    ));
    assert!(has(&t, "nim_power", "0;0", "-"));
    assert!(has(
        &t,
        "moore_nim_is_p_position",
        "empty;0",
        "InvalidInput:k"
    ));
    assert!(has(&t, "nim_winning_move", "empty", "-"));
    for f in ["subtraction_grundy", "subtraction_period"] {
        assert!(
            t.rows
                .iter()
                .any(|r| r[0] == f && r[3] == "InvalidInput:set"),
            "{f}"
        );
    }
    assert_eq!(value(&t, "octal_period", "0.77;400"), "71;12");
    assert_eq!(value(&t, "octal_period", "0.77;100"), "none");
    assert!(has(&t, "octal_grundy", "0.70;5", "InvalidInput:code"));
    assert!(has(&t, "wythoff_pair", "18446744073709551615", "NoValue"));
    assert!(has(&t, "thermograph", "{-5|5}", "NoValue"));
    assert!(has(&t, "thermograph", "{|5}", "InvalidInput:left"));
    assert!(has(&t, "thermograph", "{5|}", "InvalidInput:right"));
}

/// The hard cases of `PLAN.md` have rows: the errors of the surreal and Hackenbush
/// functions.
#[test]
fn the_hard_error_cases_have_rows() {
    let t = Table::read();
    assert!(has(&t, "from_sign_expansion", "+0+", "InvalidInput:signs"));
    assert!(has(&t, "simplest_between", "3;3", "InvalidInput:hi"));
    assert!(has(
        &t,
        "simplest_between",
        "9223372036854775807;none",
        "NoValue"
    ));
    let f = t.col("function");
    for name in [
        "blue_red_string_value",
        "from_sign_expansion",
        "simplest_between",
    ] {
        assert!(
            t.rows.iter().any(|r| r[f] == name && r[3] == "NoValue"),
            "{name}"
        );
    }
    assert!(has(&t, "green_tree_value", "empty", "-"));
    assert!(has(&t, "blue_red_string_value", "empty", "-"));
}
