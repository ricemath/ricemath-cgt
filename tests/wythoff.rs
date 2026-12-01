//! Fixture replay and route P laws for Wythoff's game.
#[cfg(test)]
mod common;

use ricemath_cgt::Error;
use ricemath_cgt::wythoff::{is_wythoff_p_position, wythoff_pair, wythoff_winning_move};

#[test]
fn replay_wythoff_pair() {
    let r = common::replay("wythoff_pair", |a| {
        wythoff_pair(common::int(a[0])).map(|(x, y)| vec![x.to_string(), y.to_string()])
    });
    assert_eq!((r.rows, r.error_rows), (32, 3));
}

#[test]
fn replay_is_wythoff_p_position() {
    let r = common::replay("is_wythoff_p_position", |a| {
        Ok(vec![common::boolean(is_wythoff_p_position(
            common::int(a[0]),
            common::int(a[1]),
        ))])
    });
    assert_eq!((r.rows, r.error_rows), (206, 0));
}

#[test]
fn replay_wythoff_winning_move() {
    let r = common::replay("wythoff_winning_move", |a| {
        Ok(
            match wythoff_winning_move(common::int(a[0]), common::int(a[1])) {
                None => vec!["none".to_string()],
                Some((x, y)) => vec![x.to_string(), y.to_string()],
            },
        )
    });
    assert_eq!((r.rows, r.error_rows), (206, 0));
}

#[test]
fn complementary_pairs() -> Result<(), Error> {
    let mut counts = [0_u8; 6000];
    for k in 1..=2000 {
        let (a, b) = wythoff_pair(k)?;
        assert_eq!(b - a, k);
        for value in [a, b] {
            if let Some(count) = counts.get_mut(usize::try_from(value).unwrap()) {
                *count += 1;
            }
        }
    }
    let (limit, _) = wythoff_pair(2000)?;
    for (value, count) in counts.iter().enumerate().skip(1) {
        if value <= 3000 {
            assert!(*count <= 1);
        }
        if value < usize::try_from(limit).unwrap() {
            assert_eq!(*count, 1);
        }
    }
    Ok(())
}

fn legal(a: u64, b: u64, x: u64, y: u64) -> bool {
    x <= a && y <= b && (x, y) != (a, b) && (x == a || y == b || a - x == b - y)
}

#[test]
fn small_positions_and_best_moves() {
    for a in 0..40 {
        for b in 0..40 {
            let p = is_wythoff_p_position(a, b);
            assert_eq!(p, is_wythoff_p_position(b, a));
            let mut best = None;
            for x in 0..=a {
                for y in 0..=b {
                    if legal(a, b, x, y)
                        && is_wythoff_p_position(x, y)
                        && best.is_none_or(|(u, v)| (x + y, x) > (u + v, u))
                    {
                        best = Some((x, y));
                    }
                }
            }
            let found = wythoff_winning_move(a, b);
            assert_eq!(found, best, "position ({a}, {b})");
            assert_eq!(found.is_none(), p);
            if let Some((x, y)) = found {
                assert!(legal(a, b, x, y));
                assert!(is_wythoff_p_position(x, y));
            }
        }
    }
}

#[test]
fn full_width_boundaries() {
    assert!(matches!(wythoff_pair(u64::MAX), Err(Error::NoValue { .. })));
    for (a, b) in [
        (0, u64::MAX),
        (u64::MAX, 0),
        (u64::MAX, u64::MAX),
        (u64::MAX - 1, u64::MAX),
        (1, u64::MAX),
    ] {
        assert_eq!(is_wythoff_p_position(a, b), is_wythoff_p_position(b, a));
        let (x, y) = wythoff_winning_move(a, b).unwrap();
        assert!(legal(a, b, x, y));
        assert!(is_wythoff_p_position(x, y));
    }
}
