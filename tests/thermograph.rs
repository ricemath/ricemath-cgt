//! Tests of the thermographs: the replay of every fixture row and the route P properties.

#[cfg(test)]
mod common;

use ricemath_cgt::thermograph::{Thermograph, thermograph, thermograph_of_number};
use ricemath_cgt::{Dyadic, Error};

fn build(g: &common::GameTree) -> Result<Thermograph, Error> {
    match g {
        common::GameTree::Number(x) => thermograph_of_number(*x),
        common::GameTree::Node(l, r) => {
            let l = l.iter().map(build).collect::<Result<Vec<_>, _>>()?;
            let r = r.iter().map(build).collect::<Result<Vec<_>, _>>()?;
            thermograph(&l, &r)
        }
    }
}

fn wall_text(w: &[[Dyadic; 2]]) -> String {
    let pts: Vec<String> = w.iter().map(|p| format!("{}:{}", p[0], p[1])).collect();
    pts.join(",")
}

fn fields(t: &Thermograph) -> Vec<String> {
    vec![
        t.mast().to_string(),
        t.temperature().to_string(),
        wall_text(t.left_wall()),
        wall_text(t.right_wall()),
    ]
}

#[test]
fn replay_thermograph_of_number() {
    let r = common::replay("thermograph_of_number", |a| {
        thermograph_of_number(common::dyadic(a[0])).map(|t| fields(&t))
    });
    assert_eq!((r.rows, r.error_rows), (16, 0));
}

#[test]
fn replay_thermograph() {
    let r = common::replay("thermograph", |a| {
        build(&common::game(a[0])).map(|t| fields(&t))
    });
    assert_eq!((r.rows, r.error_rows), (30, 5));
}

fn half_steps() -> Vec<Dyadic> {
    (-8..=8).map(|i| Dyadic::new(i, 1).unwrap()).collect()
}

#[test]
fn route_p_number_options() {
    for &a in &half_steps() {
        for &b in &half_steps() {
            if a <= b {
                continue;
            }
            let t = thermograph(
                &[thermograph_of_number(a).unwrap()],
                &[thermograph_of_number(b).unwrap()],
            )
            .unwrap();
            let sum = a.try_add(b).unwrap().try_half().unwrap();
            let dif = a.try_sub(b).unwrap().try_half().unwrap();
            assert_eq!((t.mast(), t.temperature()), (sum, dif), "{a} {b}");
        }
    }
}

#[test]
fn route_p_numbers() {
    for m in -40_i64..=40 {
        for k in 1..=4_u32 {
            let x = Dyadic::new(m, k).unwrap();
            let t = thermograph_of_number(x).unwrap();
            assert_eq!(t.mast(), x);
            if x.is_integer() {
                assert_eq!(t.temperature(), Dyadic::from_int(-1));
                assert_eq!((t.left_wall().len(), t.right_wall().len()), (1, 1));
            } else {
                let e = Dyadic::new(-1, x.exponent()).unwrap();
                assert_eq!(t.temperature(), e, "{x}");
            }
        }
    }
}

const GAMES: [&str; 6] = [
    "{3|1}",
    "{{3|1}|-2}",
    "{4,{3|1}|{-1|-2},0}",
    "{10|{2|-6}}",
    "{{{6|4}|2}|-3}",
    "{7/8|{1/4|-3/4}}",
];

fn at(w: &[[Dyadic; 2]], t: Dyadic) -> Dyadic {
    let mut prev: Option<[Dyadic; 2]> = None;
    for p in w {
        if t <= p[0] {
            return match prev {
                None => p[1],
                Some(q) => {
                    let d = t.try_sub(q[0]).unwrap();
                    match p[1].cmp(&q[1]) {
                        core::cmp::Ordering::Greater => q[1].try_add(d).unwrap(),
                        core::cmp::Ordering::Less => q[1].try_sub(d).unwrap(),
                        core::cmp::Ordering::Equal => q[1],
                    }
                }
            };
        }
        prev = Some(*p);
    }
    prev.unwrap()[1]
}

#[test]
fn route_p_left_wall_above_right_wall() {
    for g in GAMES {
        let t = build(&common::game(g)).unwrap();
        for p in t.left_wall().iter().chain(t.right_wall()) {
            assert!(at(t.left_wall(), p[0]) >= at(t.right_wall(), p[0]), "{g}");
        }
    }
}

fn neg(g: &common::GameTree) -> common::GameTree {
    match g {
        common::GameTree::Number(x) => common::GameTree::Number(x.try_neg().unwrap()),
        common::GameTree::Node(l, r) => {
            common::GameTree::Node(r.iter().map(neg).collect(), l.iter().map(neg).collect())
        }
    }
}

fn negated(w: &[[Dyadic; 2]]) -> Vec<[Dyadic; 2]> {
    w.iter().map(|p| [p[0], p[1].try_neg().unwrap()]).collect()
}

#[test]
fn route_p_negative_game_mirrors() {
    for g in GAMES {
        let game = common::game(g);
        let (t, n) = (build(&game).unwrap(), build(&neg(&game)).unwrap());
        assert_eq!(n.mast(), t.mast().try_neg().unwrap(), "{g}");
        assert_eq!(n.temperature(), t.temperature(), "{g}");
        assert_eq!(n.left_wall(), negated(t.right_wall()), "{g}");
        assert_eq!(n.right_wall(), negated(t.left_wall()), "{g}");
    }
}

#[test]
fn route_p_empty_option_lists() {
    let x = thermograph_of_number(Dyadic::ZERO).unwrap();
    assert!(matches!(
        thermograph(&[], &[x]),
        Err(Error::InvalidInput { name: "left", .. })
    ));
    assert!(matches!(
        thermograph(&[x], &[]),
        Err(Error::InvalidInput { name: "right", .. })
    ));
}
