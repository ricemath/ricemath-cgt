//! Edge inputs: 0, 1, the largest and the smallest whole numbers of each type in each argument of each plain
//! function, and wrong lengths. The result is an error or a value, never a panic. The crate has no floating
//! point, so a result has no NaN. The message of a failure names the function.

// not here: error_kind: a function of the C library only; `capi/` tests it
// not here: error_kind_name: a function of the C library only; `capi/` tests it
// not here: version: the Rust crate has the constant `VERSION`, with no argument

use core::fmt::Debug;
use core::panic::AssertUnwindSafe;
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
use std::panic::catch_unwind;

/// Whole numbers; read as `u64`, as `i64` (bit for bit) and as `u32` (cut to the type).
const SPECIAL: [u64; 12] = [
    0,
    1,
    2,
    3,
    u32::MAX as u64,
    1 << 32,
    (1 << 63) - 1,
    1 << 63,
    u64::MAX - 1,
    u64::MAX,
    63,
    64,
];

/// The values for the functions that need seconds for a large input (the search of an order or a logarithm).
const FEW: [u64; 5] = [0, 1, 2, 1 << 63, u64::MAX];

fn signed(x: u64) -> i64 {
    i64::from_ne_bytes(x.to_ne_bytes())
}

fn small(x: u64) -> u32 {
    u32::try_from(x).unwrap_or(u32::MAX)
}

fn wide(x: u64, y: u64) -> u128 {
    (u128::from(x) << 64) | u128::from(y)
}

fn dyadic(x: u64, y: u64) -> Result<Dyadic, Error> {
    Dyadic::new(signed(x), small(y))
}

/// Runs the call; a panic gives the name of the function and the input.
fn run<R: Debug>(name: &str, a: &[u64], call: impl FnOnce() -> R) {
    let result = catch_unwind(AssertUnwindSafe(call));
    let value = result.unwrap_or_else(|_| panic!("panic in {name}{a:?}"));
    let text = format!("{value:?}");
    assert!(!text.contains("NaN"), "{name}{a:?} gave {text}");
}

/// Puts each special value in each argument, alone and in two arguments at the same time.
fn sweep<const N: usize, R: Debug>(
    name: &str,
    values: &[u64],
    good: [u64; N],
    call: impl Fn([u64; N]) -> R,
) {
    run(name, &good, || call(good));
    for i in 0..N {
        for j in i..N {
            for &x in values {
                for &y in values {
                    let mut a = good;
                    a[j] = y;
                    a[i] = x;
                    run(name, &a, || call(a));
                }
            }
        }
    }
}

macro_rules! sweeps {
    ($values:expr; $($name:ident($($a:ident = $good:expr),+) => $call:expr;)+) => {
        $(sweep(stringify!($name), &$values, [$($good),+], |[$($a),+]| $call);)+
    };
}

#[test]
fn nim_arithmetic() {
    sweeps! { SPECIAL;
        nim_product(a = 3, b = 7) => nim_product(a, b);
        nim_square(a = 7) => nim_square(a);
        nim_inverse(a = 5) => nim_inverse(a);
        nim_sqrt(a = 5) => nim_sqrt(a);
        nim_trace(a = 5) => nim_trace(a);
        nim_product_128(a = 3, b = 7) => nim_product_128(wide(a, b), wide(b, a));
        nim_square_128(a = 7, b = 1) => nim_square_128(wide(a, b));
    }
    sweeps! { FEW;
        nim_power(a = 5, e = 9) => nim_power(a, e);
        nim_order(a = 5) => nim_order(a);
        nim_discrete_log(b = 2, a = 5) => nim_discrete_log(b, a);
        nim_is_primitive(a = 2) => nim_is_primitive(a);
        nim_power_128(a = 5, e = 9) => nim_power_128(wide(a, e), wide(e, a));
        nim_inverse_128(a = 5, b = 1) => nim_inverse_128(wide(a, b));
    }
}

#[test]
fn positions() {
    sweeps! { SPECIAL;
        nim_winning_move(a = 3, b = 5, c = 7) => nim_winning_move(&[a, b, c]);
        misere_nim_is_p_position(a = 3, b = 5, c = 7) => misere_nim_is_p_position(&[a, b, c]);
        moore_nim_is_p_position(a = 3, b = 5, k = 2) => moore_nim_is_p_position(&[a, b], small(k));
        staircase_nim_winning_move(a = 3, b = 5, c = 7) => staircase_nim_winning_move(&[a, b, c]);
        lasker_nim_grundy(a = 5) => lasker_nim_grundy(a % (1 << 40));
        lasker_nim_is_p_position(a = 3, b = 5, c = 7) => lasker_nim_is_p_position(&[a % (1 << 40), b % (1 << 40), c]);
        is_wythoff_p_position(a = 1, b = 2) => is_wythoff_p_position(a, b);
        wythoff_pair(k = 5) => wythoff_pair(k);
        wythoff_winning_move(a = 7, b = 12) => wythoff_winning_move(a, b);
    }
}

#[test]
fn tables_and_trees() {
    sweeps! { SPECIAL;
        subtraction_period(a = 2, b = 5) => subtraction_period(&[small(a), small(b)]);
        subtraction_grundy(a = 2, n = 8) => {
            let mut out = vec![0; usize::try_from(n % 64).unwrap_or(0)];
            subtraction_grundy(&[small(a)], &mut out).map(|()| out)
        };
        green_tree_value(a = 0, b = 1) => green_tree_value(&[small(a), small(b)]);
        green_graph_value(a = 0, b = 1) => green_graph_value(&[(small(a), small(b)), (small(b), 2)]);
        blue_red_string_value(n = 5, bits = 21) => {
            let n = usize::try_from(n % 130).unwrap_or(0);
            let blue: Vec<bool> = (0..n).map(|i| (bits >> (i % 64)) & 1 == 1).collect();
            blue_red_string_value(&blue)
        };
    }
}

#[test]
fn surreal_numbers() {
    sweeps! { SPECIAL;
        dyadic_new(n = 3, e = 2) => dyadic(n, e);
        birthday(n = 3, e = 2) => dyadic(n, e).map(birthday);
        canonical_options(n = 3, e = 2) => dyadic(n, e).map(canonical_options);
        simplest_between(a = 1, b = 3, c = 4, e = 2) => {
            let lo = dyadic(a, e).ok();
            let hi = dyadic(b, c % 8).ok();
            simplest_between(lo, hi)
        };
        sign_expansion(n = 3, e = 2, len = 8) => {
            let mut out = vec![0_i8; usize::try_from(len % 80).unwrap_or(0)];
            dyadic(n, e).map(|x| sign_expansion(x, &mut out))
        };
        dyadic_methods(n = 3, e = 2, m = 5, f = 1) => {
            let (x, y) = (dyadic(n, e), dyadic(m, f));
            x.and_then(|x| y.map(|y| {
                (x.numerator(), x.exponent(), x.is_integer(), x.floor(),
                 x.checked_add(y), x.checked_sub(y), x.checked_neg(), x.checked_half(),
                 x.try_add(y), x.try_sub(y), x.try_neg(), x.try_half())
            }))
        };
        from_integer(n = 3) => Dyadic::from_int(signed(n)).checked_neg();
        from_sign_expansion(a = 1, b = 2, c = 3) => {
            let sign = |x: u64| i8::try_from(signed(x)).unwrap_or(i8::MAX);
            from_sign_expansion(&[sign(a), sign(b), sign(c)])
        };
    }
}

#[test]
fn thermographs() {
    sweeps! { SPECIAL;
        thermograph_of_number(n = 3, e = 2) => dyadic(n, e).and_then(thermograph_of_number);
        thermograph(n = 3, e = 2, m = 5, f = 1) => {
            let make = |x: u64, y: u64| dyadic(x, y).and_then(thermograph_of_number);
            match (make(n, e), make(m, f)) {
                (Ok(a), Ok(b)) => thermograph(&[a], &[b]).map(|t| {
                    (t.mast(), t.temperature(), t.left_wall().len(), t.right_wall().len())
                }),
                (Err(error), _) | (_, Err(error)) => Err(error),
            }
        };
    }
    assert_eq!(MAX_POINTS, 32);
}

#[test]
fn empty_and_wrong_length_lists() {
    let none: [u64; 0] = [];
    run("nim_winning_move", &[], || nim_winning_move(&none));
    run("misere_nim_is_p_position", &[], || {
        misere_nim_is_p_position(&none)
    });
    run("moore_nim_is_p_position", &[], || {
        moore_nim_is_p_position(&none, 1)
    });
    run("staircase_nim_winning_move", &[], || {
        staircase_nim_winning_move(&none)
    });
    run("lasker_nim_is_p_position", &[], || {
        lasker_nim_is_p_position(&none)
    });
    run("subtraction_period", &[], || subtraction_period(&[]));
    run("green_tree_value", &[], || green_tree_value(&[]));
    run("green_graph_value", &[], || green_graph_value(&[]));
    run("blue_red_string_value", &[], || blue_red_string_value(&[]));
    run("from_sign_expansion", &[], || from_sign_expansion(&[]));
    run("thermograph", &[], || thermograph(&[], &[]));
    for len in [0, 1, 2, 3, 64] {
        for code in ["", "0.", "0.77", "0.137", "7", "0.9", "0.7777777", "x"] {
            let mut out = vec![0_u32; len];
            run("octal_grundy", &[], || octal_grundy(code, &mut out));
            run("octal_period", &[], || octal_period(code, &mut out));
            run("hex_grundy", &[], || hex_grundy(code, &mut out));
        }
        let mut out = vec![0_u32; len];
        run("subtraction_grundy", &[], || {
            subtraction_grundy(&[], &mut out)
        });
        run("subtraction_grundy", &[], || {
            subtraction_grundy(&[0, 1], &mut out)
        });
        let mut signs = vec![0_i8; len];
        run("sign_expansion", &[], || {
            sign_expansion(Dyadic::from_int(-37), &mut signs)
        });
    }
    let many = [0_u32; 300];
    run("green_tree_value", &[], || green_tree_value(&many));
    let edges = [(0_u32, 1_u32); 300];
    run("green_graph_value", &[], || green_graph_value(&edges));
    run("blue_red_string_value", &[], || {
        blue_red_string_value(&[true; 300])
    });
    run("from_sign_expansion", &[], || {
        from_sign_expansion(&[1_i8; 300])
    });
}
