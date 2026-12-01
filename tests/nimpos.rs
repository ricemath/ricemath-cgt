//! Tests of the nim positions: the replay of every fixture row and the route P properties.

#[cfg(test)]
mod common;

use ricemath_cgt::Error;
use ricemath_cgt::nimpos::{misere_nim_is_p_position, moore_nim_is_p_position, nim_winning_move};

#[test]
fn replay_nim_winning_move() {
    let r = common::replay("nim_winning_move", |a| {
        let h: Vec<u64> = common::list(a[0]);
        Ok(match nim_winning_move(&h) {
            None => vec!["none".to_string()],
            Some((i, v)) => vec![i.to_string(), v.to_string()],
        })
    });
    assert_eq!((r.rows, r.error_rows), (41, 0));
}

#[test]
fn replay_misere_nim_is_p_position() {
    let r = common::replay("misere_nim_is_p_position", |a| {
        let h: Vec<u64> = common::list(a[0]);
        Ok(vec![common::boolean(misere_nim_is_p_position(&h))])
    });
    assert_eq!((r.rows, r.error_rows), (41, 0));
}

#[test]
fn replay_moore_nim_is_p_position() {
    let r = common::replay("moore_nim_is_p_position", |a| {
        moore_nim_is_p_position(&common::list::<u64>(a[0]), common::int(a[1]))
            .map(|b| vec![common::boolean(b)])
    });
    assert_eq!((r.rows, r.error_rows), (134, 11));
}

/// 30 positions of 1 to 5 heaps from a fixed xorshift sequence. Every third position has
/// large heaps; the others have small heaps, so that equal bits are frequent.
fn positions() -> Vec<Vec<u64>> {
    let mut x = 0x9E37_79B9_7F4A_7C15_u64;
    let mut next = move || {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        x
    };
    (0..30)
        .map(|i| {
            let top = if i % 3 == 0 { u64::MAX } else { 16 };
            let len = 1 + next() % 5;
            (0..len).map(|_| next() % top).collect()
        })
        .collect()
}

fn xor(heaps: &[u64]) -> u64 {
    heaps.iter().fold(0, |s, &h| s ^ h)
}

/// Route P: the winning move gives nim sum 0 and makes one heap smaller; a position with
/// nim sum 0 has no winning move.
#[test]
fn winning_move_properties() {
    for h in positions() {
        let s = xor(&h);
        match nim_winning_move(&h) {
            None => assert_eq!(s, 0, "{h:?}"),
            Some((i, v)) => {
                assert_ne!(s, 0, "{h:?}");
                let mut after = h.clone();
                assert!(v < after[i], "{h:?}");
                after[i] = v;
                assert_eq!(xor(&after), 0, "{h:?}");
                assert!(
                    h.iter()
                        .zip(&after)
                        .enumerate()
                        .all(|(j, (old, new))| j == i || old == new)
                );
            }
        }
        let mut balanced = h.clone();
        balanced.push(s);
        assert_eq!(nim_winning_move(&balanced), None, "{balanced:?}");
    }
    assert_eq!(nim_winning_move(&[]), None);
}

/// Route P: `Nim_1` is nim.
#[test]
fn moore_with_one_heap_per_move_is_nim() {
    for mut h in positions() {
        assert_eq!(moore_nim_is_p_position(&h, 1), Ok(xor(&h) == 0), "{h:?}");
        h.push(xor(&h));
        assert_eq!(moore_nim_is_p_position(&h, 1), Ok(true), "{h:?}");
    }
}

/// Route P: misere and normal play agree when some heap is at least 2.
#[test]
fn misere_agrees_with_normal_play() {
    for mut h in positions() {
        h.push(2);
        assert_eq!(misere_nim_is_p_position(&h), xor(&h) == 0, "{h:?}");
        h.push(xor(&h));
        assert!(misere_nim_is_p_position(&h), "{h:?}");
    }
    assert!(misere_nim_is_p_position(&[1, 1, 1]));
    assert!(!misere_nim_is_p_position(&[1, 1]));
    assert!(!misere_nim_is_p_position(&[]));
}

/// The edge cases of `Nim_k`: `k = 0`, the empty position and the largest `k`.
#[test]
fn moore_edge_cases() {
    let empty: &[u64] = &[];
    for h in [empty, &[1, 2, 3]] {
        assert!(matches!(
            moore_nim_is_p_position(h, 0),
            Err(Error::InvalidInput { name: "k", .. })
        ));
    }
    assert_eq!(moore_nim_is_p_position(&[], 1), Ok(true));
    assert_eq!(moore_nim_is_p_position(&[], u32::MAX), Ok(true));
    assert_eq!(moore_nim_is_p_position(&[u64::MAX], u32::MAX), Ok(false));
    assert_eq!(moore_nim_is_p_position(&[u64::MAX; 3], 2), Ok(true));
}
