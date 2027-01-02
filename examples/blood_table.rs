//! Prints the comparison table of the Blood port: one line for each case with the function name,
//! the inputs, and the result computed by this library. It reads no file and holds no result.
//!
//! Line: `NAME<TAB>INPUTS<TAB>RESULT`. Integers are decimal, a list uses `,` (`-` for an empty list),
//! the arguments are joined with `;`. A result is the value, `none`, `true` or `false`, or
//! `error:` and the text of the error. The last lines give one row for each kind of error.

use core::fmt::Write as _;
use std::io::Write as _;

use ricemath_cgt::hackenbush::{blue_red_string_value, green_graph_value, green_tree_value};
use ricemath_cgt::nimfield::{
    nim_discrete_log, nim_inverse_128, nim_is_primitive, nim_order, nim_power_128, nim_product_128,
    nim_sqrt, nim_square_128, nim_trace,
};
use ricemath_cgt::nimpos::{
    lasker_nim_grundy, lasker_nim_is_p_position, staircase_nim_winning_move,
};
use ricemath_cgt::octal::{hex_grundy, octal_grundy, octal_period};
use ricemath_cgt::surreal::{
    birthday, canonical_options, from_sign_expansion, sign_expansion, simplest_between,
};
use ricemath_cgt::thermograph::{Thermograph, thermograph, thermograph_of_number};
use ricemath_cgt::{
    Dyadic, Error, is_wythoff_p_position, misere_nim_is_p_position, moore_nim_is_p_position,
    nim_inverse, nim_power, nim_product, nim_square, nim_winning_move, subtraction_grundy,
    subtraction_period, wythoff_pair, wythoff_winning_move,
};

fn list(values: &[u32]) -> String {
    if values.is_empty() {
        return String::from("-");
    }
    let parts: Vec<String> = values.iter().map(u32::to_string).collect();
    parts.join(",")
}

fn text<T: ToString>(r: Result<T, Error>) -> String {
    match r {
        Ok(v) => v.to_string(),
        Err(e) => format!("error:{e}"),
    }
}

fn pair(a: u64, b: u64) -> String {
    format!("{a},{b}")
}

fn row(out: &mut String, name: &str, inputs: &str, result: &str, kinds: &mut Vec<String>) {
    if result.starts_with("error:") && !kinds.iter().any(|k| k.as_str() == result) {
        kinds.push(result.to_string());
    }
    writeln!(out, "{name}\t{inputs}\t{result}").ok();
}

fn case_nim_product(out: &mut String, kinds: &mut Vec<String>) {
    let cases: &[(u64, u64)] = &[
        (0, 0),
        (2, 255),
        (16, 256),
        (4_294_967_296, 18_446_744_073_709_551_614),
        (6, 25),
        (21, 5),
        (65_536, 65_536),
        (17_642_477_894_196_170_002, 17_974_134_908_476_648_745),
        (18_446_744_073_709_551_615, 18_446_744_073_709_551_615),
    ];
    for &(a, b) in cases {
        let result = nim_product(a, b).to_string();
        row(out, "nim_product", &format!("{a};{b}"), &result, kinds);
    }
}

fn case_nim_square(out: &mut String, kinds: &mut Vec<String>) {
    let cases: &[u64] = &[
        0,
        255,
        18_446_744_073_709_551_614,
        4_560_583_507_257_078_201,
        15_167_482_848_930_421_703,
        4_857_827_111_076_980_582,
        4_779_603_312_552_075_188,
        15_454_495_273_285_465_290,
        200,
        18_446_744_073_709_551_615,
    ];
    for &a in cases {
        let result = nim_square(a).to_string();
        row(out, "nim_square", &a.to_string(), &result, kinds);
    }
}

fn case_nim_power(out: &mut String, kinds: &mut Vec<String>) {
    let cases: &[(u64, u64)] = &[
        (0, 0),
        (1, 1),
        (2, 2),
        (3, 3),
        (9_223_372_036_854_775_808, 255),
        (18_446_744_073_709_551_615, 65_535),
        (9_788_888_233_714_022_127, 18_446_744_073_709_551_614),
        (15_432_736_758_895_198_318, 2),
        (6_257_623_283_608_349_802, 2),
        (0, 1),
        (18_446_744_073_709_551_615, 18_446_744_073_709_551_615),
    ];
    for &(a, b) in cases {
        let result = nim_power(a, b).to_string();
        row(out, "nim_power", &format!("{a};{b}"), &result, kinds);
    }
}

fn case_nim_inverse(out: &mut String, kinds: &mut Vec<String>) {
    let cases: &[u64] = &[
        0,
        1,
        256,
        4_294_967_295,
        14_368_555_658_039_982_460,
        6_526_345_146_330_622_059,
        9_685_500_454_877_861_329,
        1_133_578_185_226_336_198,
        10_004_980_876_968_999_771,
        18_446_744_073_709_551_615,
    ];
    for &a in cases {
        let result = text(nim_inverse(a));
        row(out, "nim_inverse", &a.to_string(), &result, kinds);
    }
}

fn case_subtraction_grundy(out: &mut String, kinds: &mut Vec<String>) {
    let cases: &[(&[u32], usize)] = &[
        (&[], 10),
        (&[0, 2], 10),
        (&[1], 60),
        (&[1, 2, 3], 60),
        (&[3, 5, 8], 60),
        (&[5, 6, 9, 13], 60),
        (&[3, 17, 40, 63], 160),
        (&[7, 11, 29, 30, 41], 160),
        (&[2, 9, 11, 24, 26], 160),
        (&[1, 7, 19, 26, 31], 160),
        (&[7, 17, 30, 31], 160),
        (&[], 5),
        (&[2, 1], 5),
        (&[1, 1], 5),
        (&[0], 5),
        (&[65], 5),
        (&[1, 2], 0),
    ];
    for &(set, n) in cases {
        let result = {
            let mut out = vec![0u32; n];
            text(subtraction_grundy(set, &mut out).map(|()| list(&out)))
        };
        row(
            out,
            "subtraction_grundy",
            &format!("{};{n}", list(set)),
            &result,
            kinds,
        );
    }
}

fn case_subtraction_period(out: &mut String, kinds: &mut Vec<String>) {
    let cases: &[&[u32]] = &[
        &[],
        &[0, 2],
        &[1],
        &[1, 2, 3],
        &[3, 5, 8],
        &[5, 6, 9, 13],
        &[3, 17, 40, 63],
        &[7, 11, 29, 30, 41],
        &[2, 9, 11, 24, 26],
        &[1, 7, 19, 26, 31],
        &[7, 17, 30, 31],
        &[2, 1],
        &[1, 1],
        &[0],
        &[65],
    ];
    for &set in cases {
        let result = text(subtraction_period(set).map(|(m, l)| pair(m as u64, l as u64)));
        row(out, "subtraction_period", &list(set), &result, kinds);
    }
}

fn case_wythoff_pair(out: &mut String, kinds: &mut Vec<String>) {
    let cases: &[u64] = &[
        7_049_000_000_000_000_000,
        7_050_000_000_000_000_000,
        0,
        3,
        6,
        9,
        100,
        1_000_000_000_000,
        7_000_000_000_000_000_000,
        701_088_301_033,
        510_535_806_569,
        1,
        18_446_744_073_709_551_615,
    ];
    for &a in cases {
        let result = text(wythoff_pair(a).map(|(x, y)| pair(x, y)));
        row(out, "wythoff_pair", &a.to_string(), &result, kinds);
    }
}

fn case_is_wythoff_p_position(out: &mut String, kinds: &mut Vec<String>) {
    let cases: &[(u64, u64)] = &[
        (0, 0),
        (6, 4),
        (12, 8),
        (18, 12),
        (24, 16),
        (30, 20),
        (36, 24),
        (42, 28),
        (3_730_932_361_629_093_762, 6_036_775_370_842_787_714),
        (5, 3),
        (3, 5),
        (18_446_744_073_709_551_615, 0),
        (0, 18_446_744_073_709_551_615),
        (18_446_744_073_709_551_615, 18_446_744_073_709_551_615),
    ];
    for &(a, b) in cases {
        let result = is_wythoff_p_position(a, b).to_string();
        row(
            out,
            "is_wythoff_p_position",
            &format!("{a};{b}"),
            &result,
            kinds,
        );
    }
}

fn case_wythoff_winning_move(out: &mut String, kinds: &mut Vec<String>) {
    let cases: &[(u64, u64)] = &[
        (0, 0),
        (6, 4),
        (12, 8),
        (18, 12),
        (24, 16),
        (30, 20),
        (36, 24),
        (42, 28),
        (3_730_932_361_629_093_762, 6_036_775_370_842_787_714),
        (2, 2),
        (18_446_744_073_709_551_615, 0),
        (0, 18_446_744_073_709_551_615),
        (18_446_744_073_709_551_615, 18_446_744_073_709_551_615),
        (1, 0),
    ];
    for &(a, b) in cases {
        let result =
            wythoff_winning_move(a, b).map_or_else(|| String::from("none"), |(x, y)| pair(x, y));
        row(
            out,
            "wythoff_winning_move",
            &format!("{a};{b}"),
            &result,
            kinds,
        );
    }
}

fn heaps_text(h: &[u64]) -> String {
    if h.is_empty() {
        return String::from("-");
    }
    let parts: Vec<String> = h.iter().map(u64::to_string).collect();
    parts.join(",")
}

const HEAP_CASES: &[&[u64]] = &[
    &[],
    &[3, 4, 5],
    &[1, 2, 3],
    &[1, 2, 4],
    &[0, 0, 7],
    &[1, 1, 1],
    &[1, 1],
    &[2, 2],
    &[5, 5],
    &[3, 4, 7],
    &[u64::MAX],
    &[u64::MAX, u64::MAX],
    &[u64::MAX, 0],
];

fn move_text(m: Option<(usize, u64)>) -> String {
    m.map_or_else(|| String::from("none"), |(i, v)| pair(i as u64, v))
}

fn case_nim_winning_move(out: &mut String, kinds: &mut Vec<String>) {
    for &h in HEAP_CASES {
        row(
            out,
            "nim_winning_move",
            &heaps_text(h),
            &move_text(nim_winning_move(h)),
            kinds,
        );
    }
}

fn case_misere(out: &mut String, kinds: &mut Vec<String>) {
    for &h in HEAP_CASES {
        let r = misere_nim_is_p_position(h).to_string();
        row(out, "misere_nim_is_p_position", &heaps_text(h), &r, kinds);
    }
}

fn case_moore(out: &mut String, kinds: &mut Vec<String>) {
    let cases: &[(&[u64], u32)] = &[
        (&[1, 1, 1], 2),
        (&[1, 1], 2),
        (&[], 1),
        (&[3, 3], 1),
        (&[u64::MAX, u64::MAX, u64::MAX], 2),
        (&[1], 0),
        (&[5, 6], u32::MAX),
    ];
    for &(h, k) in cases {
        let r = text(moore_nim_is_p_position(h, k));
        row(
            out,
            "moore_nim_is_p_position",
            &format!("{};{k}", heaps_text(h)),
            &r,
            kinds,
        );
    }
}

fn case_staircase(out: &mut String, kinds: &mut Vec<String>) {
    let cases: &[&[u64]] = &[
        &[],
        &[2, 0, 1],
        &[5, 9, 5],
        &[0, 3, 1],
        &[1, 2, 3, 4, 5],
        &[0, u64::MAX, 1],
        &[u64::MAX, 0, 0],
    ];
    for &h in cases {
        row(
            out,
            "staircase_nim_winning_move",
            &heaps_text(h),
            &move_text(staircase_nim_winning_move(h)),
            kinds,
        );
    }
}

fn case_lasker_grundy(out: &mut String, kinds: &mut Vec<String>) {
    let cases: &[u64] = &[0, 1, 2, 3, 4, 7, 8, u64::MAX - 3, u64::MAX - 1, u64::MAX];
    for &n in cases {
        row(
            out,
            "lasker_nim_grundy",
            &n.to_string(),
            &lasker_nim_grundy(n).to_string(),
            kinds,
        );
    }
}

fn case_lasker_p(out: &mut String, kinds: &mut Vec<String>) {
    for &h in HEAP_CASES {
        let r = lasker_nim_is_p_position(h).to_string();
        row(out, "lasker_nim_is_p_position", &heaps_text(h), &r, kinds);
    }
}

const DYADICS: &[&str] = &[
    "0",
    "3/4",
    "-3/4",
    "1/2",
    "7",
    "-9",
    "-39/8",
    "-125/32",
    "123/32",
    "1/4611686018427387904",
    "-1/4611686018427387904",
    "9223372036854775807",
    "-9223372036854775808",
];

fn dy(s: &str) -> Dyadic {
    s.parse().unwrap_or(Dyadic::ZERO)
}

fn opt_text(x: Option<Dyadic>) -> String {
    x.map_or_else(|| String::from("none"), |v| v.to_string())
}

fn signs_text(signs: &[i8]) -> String {
    if signs.is_empty() {
        return String::from("-");
    }
    let parts: Vec<String> = signs.iter().map(i8::to_string).collect();
    parts.join(",")
}

fn case_birthday(out: &mut String, kinds: &mut Vec<String>) {
    for &s in DYADICS {
        row(out, "birthday", s, &birthday(dy(s)).to_string(), kinds);
    }
}

fn case_simplest_between(out: &mut String, kinds: &mut Vec<String>) {
    let cases: &[(&str, &str)] = &[
        ("none", "none"),
        ("5/16", "1/2"),
        ("-1", "1"),
        ("0", "none"),
        ("5/2", "none"),
        ("none", "0"),
        ("none", "-5/2"),
        ("1", "3"),
        ("2", "5/2"),
        ("-5/2", "-2"),
        ("1/4", "1/2"),
        ("1", "1"),
        ("2", "1"),
        ("9223372036854775807", "none"),
        ("none", "-9223372036854775808"),
        ("1/4611686018427387904", "3/4611686018427387904"),
        ("1/4611686018427387904", "2/4611686018427387904"),
    ];
    for &(lo, hi) in cases {
        let bound = |t: &str| if t == "none" { None } else { Some(dy(t)) };
        let result = text(simplest_between(bound(lo), bound(hi)));
        row(
            out,
            "simplest_between",
            &format!("{lo};{hi}"),
            &result,
            kinds,
        );
    }
}

fn case_sign_expansion(out: &mut String, kinds: &mut Vec<String>) {
    let cases: &[(&str, usize)] = &[
        ("0", 0),
        ("3/4", 3),
        ("3/4", 2),
        ("-3/4", 3),
        ("7", 7),
        ("-9", 9),
        ("-9", 8),
        ("-39/8", 8),
        ("-39/8", 7),
        ("-125/32", 9),
        ("123/32", 40),
        ("1/4611686018427387904", 63),
        ("-1/4611686018427387904", 70),
    ];
    for &(x, len) in cases {
        let mut buf = vec![0_i8; len];
        let result = text(
            sign_expansion(dy(x), &mut buf)
                .map(|n| format!("{n};{}", signs_text(buf.get(..n).unwrap_or(&[])))),
        );
        row(out, "sign_expansion", &format!("{x};{len}"), &result, kinds);
    }
}

fn case_from_sign_expansion(out: &mut String, kinds: &mut Vec<String>) {
    let mut cases: Vec<Vec<i8>> = vec![
        vec![],
        vec![1],
        vec![-1],
        vec![1, -1, 1],
        vec![-1, -1, -1, -1, -1, 1, -1, -1],
        vec![1, 1, 1, 1],
        vec![1, 0, 1],
        vec![2],
        vec![-1, 0],
    ];
    let mut deep = vec![1_i8];
    deep.extend(core::iter::repeat_n(-1_i8, 63));
    cases.push(deep);
    let mut deep_ok = vec![1_i8];
    deep_ok.extend(core::iter::repeat_n(-1_i8, 62));
    cases.push(deep_ok);
    for c in &cases {
        let result = text(from_sign_expansion(c));
        row(out, "from_sign_expansion", &signs_text(c), &result, kinds);
    }
}

fn case_canonical_options(out: &mut String, kinds: &mut Vec<String>) {
    for &s in DYADICS {
        let (l, r) = canonical_options(dy(s));
        let result = format!("{},{}", opt_text(l), opt_text(r));
        row(out, "canonical_options", s, &result, kinds);
    }
}

fn filled(n: usize, run: impl FnOnce(&mut [u32]) -> Result<(), Error>) -> String {
    let mut buf = vec![0_u32; n];
    text(run(&mut buf).map(|()| list(&buf)))
}

fn case_octal_grundy(out: &mut String, kinds: &mut Vec<String>) {
    let cases: &[(&str, usize)] = &[
        ("0.77", 24),
        ("0.07", 24),
        ("0.137", 24),
        ("0.6", 24),
        ("0.51", 24),
        ("0.7", 0),
        ("0.00000000000000000000000000000001", 2),
        ("1.07", 8),
        ("0.8", 8),
        ("0.70", 8),
        ("0.", 8),
        ("07", 8),
        ("0.0", 0),
        ("0.111111111111111111111111111111111", 8),
    ];
    for &(code, n) in cases {
        let result = filled(n, |b| octal_grundy(code, b));
        row(out, "octal_grundy", &format!("{code};{n}"), &result, kinds);
    }
}

fn case_octal_period(out: &mut String, kinds: &mut Vec<String>) {
    let cases: &[(&str, usize)] = &[
        ("0.77", 400),
        ("0.07", 400),
        ("0.6", 400),
        ("0.15", 400),
        ("0.7", 100),
        ("0.77", 155),
        ("0.77", 156),
        ("0.7", 0),
        ("0.7", 1),
        ("0.1", 2),
        ("0.8", 8),
        ("1.07", 8),
    ];
    for &(code, n) in cases {
        let mut buf = vec![0_u32; n];
        let result = text(octal_period(code, &mut buf).map(|p| match p {
            Some((a, b)) => pair(a as u64, b as u64),
            None => String::from("none"),
        }));
        row(out, "octal_period", &format!("{code};{n}"), &result, kinds);
    }
}

fn case_hex_grundy(out: &mut String, kinds: &mut Vec<String>) {
    let cases: &[(&str, usize)] = &[
        ("0.77", 24),
        ("4.0", 16),
        ("8.0", 16),
        ("c.0", 16),
        ("0.a3f", 40),
        ("4.7", 24),
        ("7", 4),
        ("1.7", 4),
        ("0.0", 4),
        ("0.g", 4),
        ("0.", 4),
        ("0.10", 4),
    ];
    for &(code, n) in cases {
        let result = filled(n, |b| hex_grundy(code, b));
        row(out, "hex_grundy", &format!("{code};{n}"), &result, kinds);
    }
}

fn colours_text(blue: &[bool]) -> String {
    if blue.is_empty() {
        return String::from("-");
    }
    let parts: Vec<&str> = blue.iter().map(|&b| if b { "1" } else { "0" }).collect();
    parts.join(",")
}

fn case_blue_red_string_value(out: &mut String, kinds: &mut Vec<String>) {
    let mut cases: Vec<Vec<bool>> = vec![
        vec![],
        vec![true],
        vec![false],
        vec![true, false],
        vec![false, true],
        vec![true, false, false],
        vec![true, true, false],
        vec![false, true, true, false],
        vec![true, false, true, false, true, false],
        vec![true; 5],
        vec![false; 7],
    ];
    let with_first = |first: bool, rest: bool, n: usize| -> Vec<bool> {
        let mut v = vec![first];
        v.extend(core::iter::repeat_n(rest, n - 1));
        v
    };
    cases.push(with_first(true, false, 63));
    cases.push(with_first(true, false, 64));
    cases.push(with_first(false, true, 64));
    for c in &cases {
        let result = text(blue_red_string_value(c));
        row(
            out,
            "blue_red_string_value",
            &colours_text(c),
            &result,
            kinds,
        );
    }
}

fn case_green_tree_value(out: &mut String, kinds: &mut Vec<String>) {
    let stalk = |n: u32| -> Vec<u32> { (0..n).collect() };
    let cases: Vec<Vec<u32>> = vec![
        vec![],
        vec![0],
        vec![0, 0],
        vec![0, 0, 0, 0, 0],
        stalk(17),
        stalk(256),
        vec![0, 1, 1, 0, 4, 4],
        vec![1],
        vec![0, 2],
        vec![0, 1, 3],
        vec![5],
        stalk(257),
    ];
    for c in &cases {
        let result = text(green_tree_value(c));
        row(out, "green_tree_value", &list(c), &result, kinds);
    }
}

fn case_green_graph_value(out: &mut String, kinds: &mut Vec<String>) {
    let many = vec![(0_u32, 1_u32); 257];
    let cases: Vec<Vec<(u32, u32)>> = vec![
        vec![],
        vec![(0, 1)],
        vec![(0, 1), (1, 2)],
        vec![(0, 1), (1, 2), (2, 0)],
        vec![(0, 1), (1, 2), (2, 0), (2, 3)],
        vec![(1, 2), (2, 3)],
        vec![(0, 0), (0, 1)],
        vec![(0, 1), (0, 1)],
        vec![(0, 256)],
        vec![(0, 257)],
        vec![(257, 0)],
        many,
    ];
    for c in &cases {
        let flat: Vec<u32> = c.iter().flat_map(|&(u, v)| [u, v]).collect();
        let result = text(green_graph_value(c));
        row(out, "green_graph_value", &list(&flat), &result, kinds);
    }
}

/// Edge values of the 64-bit cases: small values, the ends of the field tower and the top.
fn edge_values() -> Vec<u64> {
    let mut v: Vec<u64> = (0..5).collect();
    for k in [3_u32, 4, 8, 16, 32] {
        v.push(1_u64 << k);
    }
    for k in [4_u32, 8, 16, 32] {
        v.push((1_u64 << k) - 1);
    }
    v.push(u64::MAX);
    v
}

/// The first primitive nimber from 2^32 on (smaller nimbers lie in proper subfields).
fn primitive_element() -> u64 {
    (0_u64..1 << 16)
        .map(|k| (1_u64 << 32) + k)
        .find(|&a| nim_is_primitive(a))
        .unwrap_or(2)
}

fn case_nim_sqrt(out: &mut String, kinds: &mut Vec<String>) {
    for a in edge_values() {
        row(
            out,
            "nim_sqrt",
            &a.to_string(),
            &nim_sqrt(a).to_string(),
            kinds,
        );
    }
}

fn case_nim_trace(out: &mut String, kinds: &mut Vec<String>) {
    for a in edge_values() {
        row(
            out,
            "nim_trace",
            &a.to_string(),
            &nim_trace(a).to_string(),
            kinds,
        );
    }
}

fn case_nim_order(out: &mut String, kinds: &mut Vec<String>) {
    for a in edge_values() {
        row(out, "nim_order", &a.to_string(), &text(nim_order(a)), kinds);
    }
    let g = primitive_element();
    row(out, "nim_order", &g.to_string(), &text(nim_order(g)), kinds);
}

fn case_nim_is_primitive(out: &mut String, kinds: &mut Vec<String>) {
    let g = primitive_element();
    for a in [0_u64, 1, 2, 3, g, u64::MAX] {
        row(
            out,
            "nim_is_primitive",
            &a.to_string(),
            &nim_is_primitive(a).to_string(),
            kinds,
        );
    }
}

fn case_nim_discrete_log(out: &mut String, kinds: &mut Vec<String>) {
    let g = primitive_element();
    let cases: Vec<(u64, u64)> = vec![
        (2, 3),
        (2, 1),
        (2, 2),
        (0, 3),
        (2, 0),
        (0, 0),
        (2, 4),
        (16, nim_power(16, 5)),
        (7, nim_power(7, 12_345)),
        (g, nim_power(g, 123_456_789_012_345)),
        (g, u64::MAX),
        (g, 1),
    ];
    for (b, a) in cases {
        row(
            out,
            "nim_discrete_log",
            &format!("{b};{a}"),
            &text(nim_discrete_log(b, a)),
            kinds,
        );
    }
}

fn edge_values_128() -> Vec<u128> {
    let big: u128 = (0x1234_5678_9abc_def0_u128 << 64) | 0x0fed_cba9_8765_4321;
    vec![0, 1, 2, 1 << 64, 3 << 63, big, u128::MAX]
}

fn case_nim_product_128(out: &mut String, kinds: &mut Vec<String>) {
    let v = edge_values_128();
    for (i, &a) in v.iter().enumerate() {
        let b = v.get((i * 3 + 1) % v.len()).copied().unwrap_or(0);
        row(
            out,
            "nim_product_128",
            &format!("{a};{b}"),
            &nim_product_128(a, b).to_string(),
            kinds,
        );
    }
    row(
        out,
        "nim_product_128",
        &format!("{};{}", u128::MAX, u128::MAX),
        &nim_product_128(u128::MAX, u128::MAX).to_string(),
        kinds,
    );
}

fn case_nim_square_128(out: &mut String, kinds: &mut Vec<String>) {
    for a in edge_values_128() {
        row(
            out,
            "nim_square_128",
            &a.to_string(),
            &nim_square_128(a).to_string(),
            kinds,
        );
    }
}

fn case_nim_power_128(out: &mut String, kinds: &mut Vec<String>) {
    let v = edge_values_128();
    for (i, &a) in v.iter().enumerate() {
        let e = v.get((i * 5 + 2) % v.len()).copied().unwrap_or(0);
        row(
            out,
            "nim_power_128",
            &format!("{a};{e}"),
            &nim_power_128(a, e).to_string(),
            kinds,
        );
    }
    row(
        out,
        "nim_power_128",
        "0;0",
        &nim_power_128(0, 0).to_string(),
        kinds,
    );
}

fn case_nim_inverse_128(out: &mut String, kinds: &mut Vec<String>) {
    for a in edge_values_128() {
        row(
            out,
            "nim_inverse_128",
            &a.to_string(),
            &text(nim_inverse_128(a)),
            kinds,
        );
    }
}

// Games in the notation of the fixture file: a number `m/2^k`, or `{L,L|R,R}` with games inside.
const NUMBERS: &[&str] = &[
    "0",
    "1",
    "-1",
    "5",
    "-17",
    "1/2",
    "-1/2",
    "3/4",
    "-5/8",
    "1/4611686018427387904",
    "9223372036854775807",
];

const GAMES: &[&str] = &[
    "{1|-1}",
    "{2|-1}",
    "{0|0}",
    "{0|{0|0}}",
    "{{0|0}|1}",
    "{3|1}",
    "{{3|1}|-2}",
    "{{2|0}|{0|-2}}",
    "{4,{3|1}|{-1|-2},0}",
    "{3/4|-1/8}",
    "{1|1}",
    "{1/2|1/2}",
    "{{4|2}|{-2|-4}}",
    "{10|{2|-6}}",
    "{{5|3},{4|1}|{0|-3},-2}",
];

const BAD_GAMES: &[&str] = &["{-5|5}", "{|5}", "{5|}", "{|}"];

fn split_top(s: &str, sep: char) -> Vec<&str> {
    let mut parts = Vec::new();
    let (mut depth, mut start) = (0_i32, 0_usize);
    for (i, c) in s.char_indices() {
        if c == '{' {
            depth += 1;
        } else if c == '}' {
            depth -= 1;
        } else if c == sep && depth == 0 {
            parts.push(s.get(start..i).unwrap_or(""));
            start = i + 1;
        }
    }
    parts.push(s.get(start..).unwrap_or(""));
    parts
}

fn options(s: &str) -> Result<Vec<Thermograph>, Error> {
    if s.is_empty() {
        return Ok(Vec::new());
    }
    split_top(s, ',').into_iter().map(game).collect()
}

fn game(s: &str) -> Result<Thermograph, Error> {
    let Some(inner) = s.strip_prefix('{').and_then(|t| t.strip_suffix('}')) else {
        return thermograph_of_number(dy(s));
    };
    let sides = split_top(inner, '|');
    let left = options(sides.first().copied().unwrap_or(""))?;
    let right = options(sides.get(1).copied().unwrap_or(""))?;
    thermograph(&left, &right)
}

fn wall_text(w: &[[Dyadic; 2]]) -> String {
    let parts: Vec<String> = w.iter().map(|p| format!("{}:{}", p[0], p[1])).collect();
    parts.join(",")
}

fn thermograph_text(g: &Thermograph) -> String {
    format!(
        "{};{};{};{}",
        g.mast(),
        g.temperature(),
        wall_text(g.left_wall()),
        wall_text(g.right_wall())
    )
}

fn case_thermograph_of_number(out: &mut String, kinds: &mut Vec<String>) {
    for &s in NUMBERS {
        row(
            out,
            "thermograph_of_number",
            s,
            &text(thermograph_of_number(dy(s)).map(|g| thermograph_text(&g))),
            kinds,
        );
    }
}

fn case_thermograph(out: &mut String, kinds: &mut Vec<String>) {
    for &s in GAMES.iter().chain(BAD_GAMES) {
        row(
            out,
            "thermograph",
            s,
            &text(game(s).map(|g| thermograph_text(&g))),
            kinds,
        );
    }
}

fn case_thermograph_accessors(out: &mut String, kinds: &mut Vec<String>) {
    for &s in GAMES.iter().take(6) {
        let Ok(g) = game(s) else {
            continue;
        };
        row(out, "mast", s, &g.mast().to_string(), kinds);
        row(out, "temperature", s, &g.temperature().to_string(), kinds);
        row(out, "left_wall", s, &wall_text(g.left_wall()), kinds);
        row(out, "right_wall", s, &wall_text(g.right_wall()), kinds);
    }
}

const DYADIC_NEW: &[(i64, u32)] = &[
    (0, 0),
    (3, 2),
    (4, 3),
    (-8, 2),
    (0, 62),
    (1, 62),
    (-1, 62),
    (1, 63),
    (2, 63),
    (i64::MAX, 0),
    (i64::MIN, 0),
    (i64::MIN, 62),
    (5, 100),
];

const DYADIC_PAIRS: &[(&str, &str)] = &[
    ("0", "0"),
    ("1/2", "1/4"),
    ("3/4", "-3/4"),
    ("7", "-9"),
    ("9223372036854775807", "1"),
    ("-9223372036854775808", "-1"),
    ("9223372036854775807", "1/2"),
    ("1/4611686018427387904", "1/4611686018427387904"),
    ("-1/4611686018427387904", "1/4611686018427387904"),
    ("-125/32", "123/32"),
];

fn case_dyadic(out: &mut String, kinds: &mut Vec<String>) {
    for &(n, e) in DYADIC_NEW {
        row(
            out,
            "dyadic_new",
            &format!("{n};{e}"),
            &text(Dyadic::new(n, e)),
            kinds,
        );
    }
    for n in [0_i64, 5, -5, i64::MAX, i64::MIN] {
        row(
            out,
            "dyadic_from_int",
            &n.to_string(),
            &Dyadic::from_int(n).to_string(),
            kinds,
        );
    }
    for &s in DYADICS {
        let x = dy(s);
        row(
            out,
            "dyadic_numerator",
            s,
            &x.numerator().to_string(),
            kinds,
        );
        row(out, "dyadic_exponent", s, &x.exponent().to_string(), kinds);
        row(
            out,
            "dyadic_is_integer",
            s,
            &x.is_integer().to_string(),
            kinds,
        );
        row(out, "dyadic_floor", s, &x.floor().to_string(), kinds);
        row(
            out,
            "dyadic_checked_neg",
            s,
            &opt_text(x.checked_neg()),
            kinds,
        );
        row(
            out,
            "dyadic_checked_half",
            s,
            &opt_text(x.checked_half()),
            kinds,
        );
        row(out, "dyadic_try_neg", s, &text(x.try_neg()), kinds);
        row(out, "dyadic_try_half", s, &text(x.try_half()), kinds);
    }
    for &(a, b) in DYADIC_PAIRS {
        let (x, y) = (dy(a), dy(b));
        let inputs = format!("{a};{b}");
        row(
            out,
            "dyadic_checked_add",
            &inputs,
            &opt_text(x.checked_add(y)),
            kinds,
        );
        row(
            out,
            "dyadic_checked_sub",
            &inputs,
            &opt_text(x.checked_sub(y)),
            kinds,
        );
        row(out, "dyadic_try_add", &inputs, &text(x.try_add(y)), kinds);
        row(out, "dyadic_try_sub", &inputs, &text(x.try_sub(y)), kinds);
    }
}

fn main() {
    let mut out = String::new();
    let mut kinds: Vec<String> = Vec::new();
    case_nim_product(&mut out, &mut kinds);
    case_nim_square(&mut out, &mut kinds);
    case_nim_power(&mut out, &mut kinds);
    case_nim_inverse(&mut out, &mut kinds);
    case_subtraction_grundy(&mut out, &mut kinds);
    case_subtraction_period(&mut out, &mut kinds);
    case_wythoff_pair(&mut out, &mut kinds);
    case_is_wythoff_p_position(&mut out, &mut kinds);
    case_wythoff_winning_move(&mut out, &mut kinds);
    case_nim_sqrt(&mut out, &mut kinds);
    case_nim_trace(&mut out, &mut kinds);
    case_nim_order(&mut out, &mut kinds);
    case_nim_is_primitive(&mut out, &mut kinds);
    case_nim_discrete_log(&mut out, &mut kinds);
    case_nim_product_128(&mut out, &mut kinds);
    case_nim_square_128(&mut out, &mut kinds);
    case_nim_power_128(&mut out, &mut kinds);
    case_nim_inverse_128(&mut out, &mut kinds);
    case_nim_winning_move(&mut out, &mut kinds);
    case_misere(&mut out, &mut kinds);
    case_moore(&mut out, &mut kinds);
    case_staircase(&mut out, &mut kinds);
    case_lasker_grundy(&mut out, &mut kinds);
    case_lasker_p(&mut out, &mut kinds);
    case_birthday(&mut out, &mut kinds);
    case_simplest_between(&mut out, &mut kinds);
    case_sign_expansion(&mut out, &mut kinds);
    case_from_sign_expansion(&mut out, &mut kinds);
    case_canonical_options(&mut out, &mut kinds);
    case_octal_grundy(&mut out, &mut kinds);
    case_octal_period(&mut out, &mut kinds);
    case_hex_grundy(&mut out, &mut kinds);
    case_blue_red_string_value(&mut out, &mut kinds);
    case_green_tree_value(&mut out, &mut kinds);
    case_green_graph_value(&mut out, &mut kinds);
    case_thermograph_of_number(&mut out, &mut kinds);
    case_thermograph(&mut out, &mut kinds);
    case_thermograph_accessors(&mut out, &mut kinds);
    case_dyadic(&mut out, &mut kinds);
    for kind in kinds {
        let name = if kind.starts_with("error:invalid") {
            "InvalidInput"
        } else {
            "NoValue"
        };
        writeln!(out, "error\t{name}\t{kind}").ok();
    }
    std::io::stdout().write_all(out.as_bytes()).ok();
}
