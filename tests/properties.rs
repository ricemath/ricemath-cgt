//! Property tests with a fixed seed: laws, symmetry and round trips. All results of the crate are exact, so
//! each law holds with no tolerance. A failure gives the numbers of the case.

use ricemath_cgt::nimfield::{nim_discrete_log, nim_product_128};
use ricemath_cgt::nimpos::lasker_nim_grundy;
use ricemath_cgt::*;

const CASES: u32 = 2000;

/// The xorshift64 generator. Each test has its own fixed seed.
struct Random(u64);

impl Random {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    /// A number in `0..limit`.
    fn below(&mut self, limit: u64) -> u64 {
        self.next() % limit
    }

    /// A number in `low..high`.
    fn between(&mut self, low: i64, high: i64) -> i64 {
        low + i64::try_from(self.below(u64::try_from(high - low).unwrap())).unwrap()
    }
}

/// Runs a law `CASES` times with a fixed seed.
fn law(seed: u64, check: impl Fn(&mut Random)) {
    law_of(seed, CASES, check);
}

/// Runs a law `cases` times; a slow law (a search in the field) has fewer cases.
fn law_of(seed: u64, cases: u32, check: impl Fn(&mut Random)) {
    let mut random = Random(seed);
    for _ in 0..cases {
        check(&mut random);
    }
}

fn dyadic(random: &mut Random, bound: i64, exp: u32) -> Dyadic {
    let e = u32::try_from(random.below(u64::from(exp) + 1)).unwrap();
    Dyadic::new(random.between(-bound, bound), e).unwrap()
}

#[test]
fn nim_product_is_a_field() {
    law(1, |r| {
        let (a, b, c) = (r.next(), r.next(), r.next());
        assert_eq!(nim_product(a, b), nim_product(b, a), "commutative {a} {b}");
        assert_eq!(
            nim_product(nim_product(a, b), c),
            nim_product(a, nim_product(b, c)),
            "associative {a} {b} {c}"
        );
        assert_eq!(
            nim_product(a, b ^ c),
            nim_product(a, b) ^ nim_product(a, c),
            "distributive {a} {b} {c}"
        );
        assert_eq!(nim_product(a, 1), a, "one {a}");
        assert_eq!(nim_square(a), nim_product(a, a), "square {a}");
        if a != 0 {
            let inverse = nim_inverse(a).unwrap();
            assert_eq!(nim_product(a, inverse), 1, "inverse {a}");
        }
    });
}

#[test]
fn nim_power_follows_the_exponent_laws() {
    law(2, |r| {
        let a = r.next();
        let (e, f) = (r.below(1 << 20), r.below(1 << 20));
        assert_eq!(
            nim_product(nim_power(a, e), nim_power(a, f)),
            nim_power(a, e + f),
            "sum of exponents {a} {e} {f}"
        );
        assert_eq!(nim_power(a, 1), a, "first power {a}");
    });
}

#[test]
fn nim_field_functions_are_inverse_to_each_other() {
    law(3, |r| {
        let a = r.next();
        assert_eq!(nim_square(nim_sqrt(a)), a, "square root {a}");
        assert_eq!(nim_trace(a) & !1, 0, "trace is 0 or 1 {a}");
        assert_eq!(
            nim_product_128(u128::from(a), u128::from(a ^ 5)),
            u128::from(nim_product(a, a ^ 5)),
            "the 128 bit product agrees on 64 bits {a}"
        );
    });
    law_of(4, 100, |r| {
        let a = r.below(1 << 16) + 1;
        let base = 2;
        if let Ok(log) = nim_discrete_log(base, a) {
            assert_eq!(nim_power(base, log), a, "logarithm {a}");
        }
    });
}

#[test]
fn a_winning_move_reaches_a_p_position() {
    law(5, |r| {
        let heaps = [r.below(1000), r.below(1000), r.below(1000), r.below(1000)];
        let xor = heaps.iter().fold(0, |x, h| x ^ h);
        match nim_winning_move(&heaps) {
            None => assert_eq!(xor, 0, "no move only at xor 0 {heaps:?}"),
            Some((i, size)) => {
                let mut next = heaps;
                assert!(size < next[i], "a move takes tokens {heaps:?}");
                next[i] = size;
                assert_eq!(next.iter().fold(0, |x, h| x ^ h), 0, "{heaps:?}");
            }
        }
        // Misere play and normal play agree when a heap has two or more tokens.
        if heaps.iter().any(|&h| h > 1) {
            assert_eq!(misere_nim_is_p_position(&heaps), xor == 0, "{heaps:?}");
        }
        // Moore's game with k = 1 is the game of nim.
        assert_eq!(
            moore_nim_is_p_position(&heaps, 1),
            Ok(xor == 0),
            "{heaps:?}"
        );
    });
    law(6, |r| {
        let n = r.below(10_000);
        assert_eq!(lasker_nim_grundy(n), lasker_nim_grundy(n), "same input");
        assert!(
            lasker_nim_grundy(n).abs_diff(n) <= 1,
            "the value is near the heap {n}"
        );
    });
}

#[test]
fn wythoff_pairs_and_moves_are_consistent() {
    law(7, |r| {
        let k = r.below(1 << 30);
        let (a, b) = wythoff_pair(k).unwrap();
        assert!(is_wythoff_p_position(a, b), "pair {k}");
        assert!(is_wythoff_p_position(b, a), "symmetry {k}");
        assert_eq!(b - a, k, "the difference is the index {k}");
        assert_eq!(wythoff_winning_move(a, b), None, "no move from P {k}");
        let (x, y) = (r.below(100_000), r.below(100_000));
        if !is_wythoff_p_position(x, y) {
            let (u, v) = wythoff_winning_move(x, y).unwrap();
            assert!(is_wythoff_p_position(u, v), "move from {x} {y} to {u} {v}");
            assert!(u <= x.max(y) && v <= x.max(y) && u + v < x + y, "{x} {y}");
        }
    });
}

#[test]
fn tables_are_periodic_and_consistent() {
    law(8, |r| {
        let set = [
            u32::try_from(r.below(6) + 1).unwrap(),
            u32::try_from(r.below(6) + 7).unwrap(),
        ];
        let (preperiod, period) = subtraction_period(&set).unwrap();
        let mut out = [0_u32; 200];
        subtraction_grundy(&set, &mut out).unwrap();
        for n in preperiod..out.len() - period {
            assert_eq!(out[n], out[n + period], "periodic {set:?} at {n}");
        }
        let mut a = [0_u32; 60];
        let mut b = [0_u32; 60];
        octal_grundy("0.77", &mut a).unwrap();
        octal_grundy("0.77", &mut b).unwrap();
        assert_eq!(a, b, "a table is a function of its input");
    });
}

#[test]
fn surreal_numbers_round_trip() {
    law(9, |r| {
        let x = dyadic(r, 1 << 8, 20);
        let mut signs = [0_i8; 400];
        let length = sign_expansion(x, &mut signs).unwrap();
        assert_eq!(
            u64::try_from(length).unwrap(),
            birthday(x),
            "birthday {x:?}"
        );
        assert_eq!(
            from_sign_expansion(&signs[..length]),
            Ok(x),
            "round trip {x:?}"
        );
        let negative = x.try_neg().unwrap();
        assert_eq!(birthday(negative), birthday(x), "symmetry {x:?}");
        if let (Some(lo), Some(hi)) = canonical_options(x) {
            assert!(
                lo.checked_sub(x).is_some_and(|d| d.numerator() < 0),
                "{x:?}"
            );
            assert!(
                hi.checked_sub(x).is_some_and(|d| d.numerator() > 0),
                "{x:?}"
            );
        }
        let y = x.try_add(Dyadic::new(1, 4).unwrap()).unwrap();
        let s = simplest_between(Some(x), Some(y)).unwrap();
        assert!(s.checked_sub(x).is_some_and(|d| d.numerator() > 0), "{x:?}");
        assert!(y.checked_sub(s).is_some_and(|d| d.numerator() > 0), "{x:?}");
        assert!(birthday(s) <= birthday(x).max(birthday(y)) + 1, "{x:?}");
    });
}

#[test]
fn dyadic_arithmetic_obeys_the_group_laws() {
    law(10, |r| {
        let (x, y) = (dyadic(r, 1 << 30, 20), dyadic(r, 1 << 30, 20));
        assert_eq!(x.try_add(y), y.try_add(x), "commutative {x:?} {y:?}");
        assert_eq!(
            x.try_add(y).and_then(|s| s.try_sub(y)),
            Ok(x),
            "{x:?} {y:?}"
        );
        assert_eq!(x.try_neg().and_then(Dyadic::try_neg), Ok(x), "{x:?}");
        let half = x.try_half().unwrap();
        assert_eq!(half.try_add(half), Ok(x), "half {x:?}");
        let rest = x.try_sub(Dyadic::from_int(x.floor())).unwrap();
        assert!(
            rest.numerator() >= 0 && rest.numerator() < (1 << rest.exponent().max(1)),
            "floor {x:?}"
        );
    });
}

#[test]
fn hackenbush_strings_and_trees_follow_the_rules() {
    law(11, |r| {
        let n = usize::try_from(r.below(30) + 1).unwrap();
        // A string of blue edges is the integer `n`; a string of red edges is `-n`.
        let blue = vec![true; n];
        let red = vec![false; n];
        let value = blue_red_string_value(&blue).unwrap();
        assert_eq!(value, Dyadic::from_int(i64::try_from(n).unwrap()), "{n}");
        assert_eq!(
            blue_red_string_value(&red).unwrap(),
            value.try_neg().unwrap(),
            "{n}"
        );
        // A green stalk of `n` edges has the nim value `n`.
        let stalk: Vec<u32> = (0..n).map(|i| u32::try_from(i).unwrap()).collect();
        assert_eq!(
            green_tree_value(&stalk),
            Ok(u64::try_from(n).unwrap()),
            "stalk {n}"
        );
    });
}

#[test]
fn thermographs_of_numbers_have_the_number_as_mast() {
    law(12, |r| {
        let x = dyadic(r, 1 << 20, 10);
        let t = thermograph_of_number(x).unwrap();
        assert_eq!(t.mast(), x, "mast {x:?}");
        assert!(t.temperature().numerator() < 0, "a number is cold {x:?}");
        assert!(t.left_wall().len() <= MAX_POINTS, "{x:?}");
    });
}
