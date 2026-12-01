//! Fixture replays and independent properties of subtraction games.

#[cfg(test)]
mod common;

use ricemath_cgt::Error;
use ricemath_cgt::subtraction::{subtraction_grundy, subtraction_period};

#[test]
fn replay_subtraction_grundy() {
    let r = common::replay("subtraction_grundy", |a| {
        let set: Vec<u32> = common::list(a[0]);
        let mut out = vec![0_u32; common::int::<usize>(a[1])];
        subtraction_grundy(&set, &mut out)?;
        Ok(vec![common::show_list(&out)])
    });
    assert_eq!((r.rows, r.error_rows), (34, 5));
}

#[test]
fn replay_subtraction_period() {
    let r = common::replay("subtraction_period", |a| {
        subtraction_period(&common::list::<u32>(a[0]))
            .map(|(m, l)| vec![m.to_string(), l.to_string()])
    });
    assert_eq!((r.rows, r.error_rows), (33, 5));
}

#[test]
fn consecutive_moves_have_modular_values() {
    for k in 1..=6_u32 {
        let set: Vec<u32> = (1..=k).collect();
        let mut out = [0; 50];
        subtraction_grundy(&set, &mut out).unwrap();
        for (n, &g) in out.iter().enumerate() {
            assert_eq!(g, u32::try_from(n).unwrap() % (k + 1));
        }
        assert_eq!(
            subtraction_period(&set).unwrap(),
            (0, usize::try_from(k + 1).unwrap())
        );
    }
}

#[test]
fn periods_repeat_with_minimal_start_and_period() {
    let sets: &[&[u32]] = &[&[1], &[2, 5], &[1, 3, 4], &[3, 17, 40, 63], &[64], &[1, 64]];
    for &set in sets {
        let (mu, lambda) = subtraction_period(set).unwrap();
        assert!(lambda > 0);
        let mut out = vec![0; 3 * (mu + lambda) + 64];
        subtraction_grundy(set, &mut out).unwrap();
        assert!(
            out.iter()
                .all(|&g| usize::try_from(g).unwrap() <= set.len())
        );
        for n in mu..out.len() - lambda {
            assert_eq!(out[n], out[n + lambda], "set={set:?}, n={n}");
        }
        if mu > 0 {
            assert_ne!(out[mu - 1], out[mu - 1 + lambda]);
        }
        for shorter in 1..lambda {
            assert!((mu..mu + lambda).any(|n| out[n] != out[n + shorter]));
        }
    }
}

#[test]
fn invalid_sets_are_rejected_before_output_changes() {
    for set in [&[][..], &[0], &[2, 1], &[1, 1], &[65]] {
        let mut out = [u32::MAX; 8];
        assert!(matches!(
            subtraction_grundy(set, &mut out),
            Err(Error::InvalidInput { name: "set", .. })
        ));
        assert_eq!(out, [u32::MAX; 8]);
        assert!(matches!(
            subtraction_grundy(set, &mut []),
            Err(Error::InvalidInput { name: "set", .. })
        ));
        assert!(matches!(
            subtraction_period(set),
            Err(Error::InvalidInput { name: "set", .. })
        ));
    }
}

#[test]
fn empty_output_and_largest_move_set() {
    let set: Vec<u32> = (1..=64).collect();
    subtraction_grundy(&set, &mut []).unwrap();
    let mut out = [u32::MAX; 200];
    subtraction_grundy(&set, &mut out).unwrap();
    for (n, &g) in out.iter().enumerate() {
        assert_eq!(g, u32::try_from(n % 65).unwrap());
    }
    assert_eq!(subtraction_period(&set).unwrap(), (0, 65));
}
