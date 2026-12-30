//! The plain calls and their results do not change: `tests/data/plain_api.tsv` has each call and its result.
//! `{:?}` of a value is its exact text, so the file proves the same results on each machine. The gate runs
//! this test on each processor it has. After a wanted change run it with `WRITE_PINS=1`.

// not here: error_kind: a function of the C library only; `capi/` tests it
// not here: error_kind_name: a function of the C library only; `capi/` tests it
// not here: version: the Rust crate has the constant `VERSION`, tested in `src/lib.rs`

use core::fmt::Debug;
use ricemath_cgt::hackenbush::green_graph_value;
use ricemath_cgt::nimfield::{
    nim_discrete_log, nim_inverse_128, nim_is_primitive, nim_power_128, nim_product_128,
    nim_square_128,
};
use ricemath_cgt::nimpos::{
    lasker_nim_grundy, lasker_nim_is_p_position, staircase_nim_winning_move,
};
use ricemath_cgt::octal::hex_grundy;
use ricemath_cgt::*;
use std::collections::BTreeMap;

/// The call as text, and its result. A buffer that the call fills is a part of the result.
macro_rules! pins {
    ($($call:expr;)+) => { [$((stringify!($call), text(&$call))),+] };
}

fn text(value: &impl Debug) -> String {
    format!("{value:?}")
}

/// Runs a call that fills `out`, and returns both.
fn with<T: Clone, R>(out: &[T], call: impl FnOnce(&mut [T]) -> R) -> (R, Vec<T>) {
    let mut out = out.to_vec();
    (call(&mut out), out)
}

/// A dyadic number `n / 2^e`.
fn d(n: i64, e: u32) -> Dyadic {
    Dyadic::new(n, e).unwrap()
}

fn table(text: &str) -> BTreeMap<String, String> {
    text.lines()
        .filter_map(|line| line.split_once('\t'))
        .map(|(call, result)| (call.to_string(), result.to_string()))
        .collect()
}

/// The calls of `old` that are absent or have another result in `new`. A new call is not a change.
fn changes(old: &str, new: &str) -> Vec<String> {
    let new = table(new);
    table(old)
        .into_iter()
        .filter(|(call, result)| new.get(call) != Some(result))
        .map(|(call, result)| format!("{call}: was {result}, is {:?}", new.get(&call)))
        .collect()
}

fn nim_calls() -> Vec<(&'static str, String)> {
    pins! {
        nim_product(0x1234_5678_9abc_def1, 0x0fed_cba9_8765_4321);
        nim_product(3, 7);
        nim_product(u64::MAX, u64::MAX - 12345);
        nim_square(0xdead_beef_cafe_f00d);
        nim_square(7);
        nim_power(0x1357_9bdf_0246_8ace, 1_000_003);
        nim_power(5, 0);
        nim_inverse(0x1357_9bdf_0246_8ace);
        nim_inverse(0);
        nim_sqrt(0xdead_beef_cafe_f00d);
        nim_trace(0xdead_beef_cafe_f00d);
        nim_order(0x1357_9bdf_0246_8ace);
        nim_order(0);
        nim_discrete_log(2, 0x1357);
        nim_discrete_log(0, 5);
        nim_is_primitive(2);
        nim_is_primitive(0x1357_9bdf_0246_8ace);
        nim_product_128(0x1234_5678_9abc_def1_2345_6789_abcd_ef01, 0x0fed_cba9_8765_4321_1357);
        nim_square_128(0xdead_beef_cafe_f00d_0123_4567_89ab_cdef);
        nim_power_128(0x1357_9bdf_0246_8ace_1111, 987_654_321);
        nim_inverse_128(0xdead_beef_cafe_f00d_0123_4567_89ab_cdef);
        nim_inverse_128(0);
    }
    .to_vec()
}

fn position_calls() -> Vec<(&'static str, String)> {
    pins! {
        nim_winning_move(&[3, 5, 7, 11]);
        nim_winning_move(&[1, 2, 3]);
        nim_winning_move(&[u64::MAX, 12_345_678_901_234]);
        misere_nim_is_p_position(&[1, 1, 1]);
        misere_nim_is_p_position(&[2, 3, 1]);
        moore_nim_is_p_position(&[3, 5, 7, 11], 2);
        moore_nim_is_p_position(&[3, 5], 0);
        staircase_nim_winning_move(&[3, 5, 7, 11]);
        staircase_nim_winning_move(&[0, 4, 0, 9, 2]);
        lasker_nim_grundy(1000);
        lasker_nim_grundy(987_654_321);
        lasker_nim_is_p_position(&[3, 5, 6]);
        lasker_nim_is_p_position(&[13, 21, 34]);
        is_wythoff_p_position(1, 2);
        is_wythoff_p_position(1_000_003, 1_618_035);
        wythoff_pair(0);
        wythoff_pair(12_345_678);
        wythoff_pair(u64::MAX);
        wythoff_winning_move(7, 12);
        wythoff_winning_move(1_000_003, 2_000_029);
    }
    .to_vec()
}

fn table_calls() -> Vec<(&'static str, String)> {
    pins! {
        with(&[0; 24], |out| octal_grundy("0.77", out));
        with(&[0; 40], |out| octal_grundy("0.137", out));
        with(&[0; 40], |out| octal_grundy("0.07", out));
        with(&[0; 4], |out| octal_grundy("0.xyz", out));
        with(&[0; 400], |out| octal_period("0.137", out));
        with(&[0; 400], |out| octal_period("0.6", out));
        with(&[0; 40], |out| hex_grundy("0.4F", out));
        with(&[0; 30], |out| subtraction_grundy(&[2, 5, 7], out));
        with(&[0; 5], |out| subtraction_grundy(&[1, 3, 4], out));
        subtraction_period(&[2, 5, 7]);
        subtraction_period(&[1, 3, 4, 9, 11]);
        subtraction_period(&[]);
        green_tree_value(&[0, 0, 1, 1, 2]);
        green_tree_value(&[0, 5]);
        green_graph_value(&[(0, 1), (1, 2), (2, 0), (2, 3)]);
        green_graph_value(&[(0, 1), (0, 1), (1, 2)]);
    }
    .to_vec()
}

fn surreal_calls() -> Vec<(&'static str, String)> {
    pins! {
        blue_red_string_value(&[true, true, false, true]);
        blue_red_string_value(&[false, true, true, false, false]);
        blue_red_string_value(&[true; 70]);
        birthday(d(-37, 4));
        birthday(d(5, 0));
        simplest_between(Some(d(1, 3)), Some(d(3, 3)));
        simplest_between(None, Some(d(-5, 1)));
        simplest_between(Some(d(2, 0)), Some(d(1, 0)));
        with(&[0_i8; 16], |out| sign_expansion(d(-37, 4), out));
        with(&[0_i8; 2], |out| sign_expansion(d(5, 3), out));
        from_sign_expansion(&[1, 1, -1, 1, -1]);
        from_sign_expansion(&[1, 2]);
        canonical_options(d(-37, 4));
        canonical_options(d(6, 0));
        d(7, 3).numerator();
        d(7, 3).exponent();
        d(6, 3);
        d(-7, 3).floor();
        d(7, 3).is_integer();
        Dyadic::from_int(-9).checked_add(d(5, 3));
        d(i64::MAX, 0).checked_add(d(1, 0));
        d(3, 4).checked_sub(d(11, 5));
        d(-5, 2).checked_neg();
        d(5, 2).checked_half();
        d(5, 2).try_add(d(1, 2));
        d(5, 2).try_sub(d(9, 3));
        d(5, 2).try_neg();
        d(i64::MAX, 0).try_half();
        Dyadic::new(1, 200);
    }
    .to_vec()
}

fn heat_calls() -> Vec<(&'static str, String)> {
    let a = thermograph_of_number(d(3, 2)).unwrap();
    let b = thermograph_of_number(d(-5, 1)).unwrap();
    pins! {
        thermograph_of_number(d(3, 2));
        thermograph_of_number(d(-5, 1));
        thermograph(&[a], &[b]);
        thermograph(&[b], &[a]);
        thermograph(&[], &[a]);
        a.mast();
        thermograph(&[a], &[b]).map(|t| t.temperature());
        thermograph(&[a], &[b]).map(|t| t.left_wall().to_vec());
        thermograph(&[a], &[b]).map(|t| t.right_wall().to_vec());
        MAX_POINTS;
    }
    .to_vec()
}

fn calls() -> String {
    let mut out = String::new();
    let all = [
        nim_calls(),
        position_calls(),
        table_calls(),
        surreal_calls(),
        heat_calls(),
    ];
    for (call, result) in all.concat() {
        let call: Vec<&str> = call.split_whitespace().collect();
        out += &(call.join(" ") + "\t" + &result + "\n");
    }
    out
}

#[test]
fn the_plain_calls_and_their_bits_are_unchanged() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data/plain_api.tsv");
    if std::env::var_os("WRITE_PINS").is_some() {
        std::fs::write(path, calls()).unwrap();
    }
    let changed = changes(&std::fs::read_to_string(path).unwrap(), &calls());
    assert!(changed.is_empty(), "{}", changed.join("\n"));
}

#[test]
fn a_changed_or_absent_call_is_named() {
    assert_eq!(
        changes("f(1.0)\t2.0\n", "f(1.0)\t2.0\ng(1.0)\t3.0\n"),
        [""; 0]
    );
    for new in ["f(1.0)\t2.0000000000000004\n", ""] {
        assert!(changes("f(1.0)\t2.0\n", new)[0].starts_with("f(1.0): was 2.0"));
    }
}
