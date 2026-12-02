//! Tests of staircase nim and Lasker's nim: the replay of `tests/data/nim_variants.tsv`.

#[cfg(test)]
mod common;

use ricemath_cgt::nimpos::{
    lasker_nim_grundy, lasker_nim_is_p_position, staircase_nim_winning_move,
};

const DATA: &str = include_str!("data/nim_variants.tsv");

/// The rows of one function: (case, args, o, x).
fn rows(function: &str) -> Vec<(&'static str, &'static str, &'static str, &'static str)> {
    DATA.lines()
        .filter(|l| !l.starts_with('#'))
        .filter_map(|l| {
            let f: Vec<&str> = l.split('\t').collect();
            (f.len() == 6 && f[0] == function).then(|| (f[1], f[2], f[4], f[5]))
        })
        .collect()
}

fn total(coins: &[u64]) -> u128 {
    coins.iter().map(|&c| u128::from(c)).sum()
}

/// Apply a staircase move; returns the new coins and the coins that left play.
fn apply(coins: &[u64], i: usize, c: u64) -> (Vec<u64>, u64) {
    let mut v = coins.to_vec();
    v[i] -= c;
    if i > 0 {
        v[i - 1] += c;
        (v, 0)
    } else {
        (v, c)
    }
}

#[test]
fn replay_staircase_nim_winning_move() {
    let r = rows("staircase_nim_winning_move");
    assert_eq!(r.len(), 27);
    for (case, args, o, x) in r {
        let coins: Vec<u64> = common::list(args);
        let got = match staircase_nim_winning_move(&coins) {
            None => "none".to_string(),
            Some((i, c)) => format!("{i};{c}"),
        };
        assert_eq!(got, o, "{case}");
        if x != "-" {
            assert_eq!(x == "P", o == "none", "{case}");
        }
    }
}

#[test]
fn staircase_move_properties() {
    let r = rows("staircase_nim_winning_move");
    for (case, args, o, _) in r {
        let coins: Vec<u64> = common::list(args);
        let nim_sum = coins.iter().step_by(2).fold(0, |a, &c| a ^ c);
        assert_eq!(nim_sum == 0, o == "none", "{case}");
        if let Some((i, c)) = staircase_nim_winning_move(&coins) {
            assert!(c >= 1 && c <= coins[i], "{case}");
            let (next, out) = apply(&coins, i, c);
            assert_eq!(total(&next) + u128::from(out), total(&coins), "{case}");
            assert_eq!(staircase_nim_winning_move(&next), None, "{case}");
        }
    }
}

#[test]
fn replay_lasker_nim_grundy() {
    let r = rows("lasker_nim_grundy");
    assert_eq!(r.len(), 47);
    for (case, args, o, x) in r {
        let n: u64 = common::int(args);
        assert_eq!(lasker_nim_grundy(n).to_string(), o, "{case}");
        if x != "-" {
            assert_eq!(x, o, "{case}");
        }
    }
}

#[test]
fn replay_lasker_nim_is_p_position() {
    let r = rows("lasker_nim_is_p_position");
    assert_eq!(r.len(), 21);
    for (case, args, o, x) in r {
        let heaps: Vec<u64> = common::list(args);
        let got = lasker_nim_is_p_position(&heaps);
        assert_eq!(common::boolean(got), o, "{case}");
        if x != "-" {
            assert_eq!(x == "P", got, "{case}");
        }
        // Route P: P exactly when the nim sum of the Grundy values is 0.
        if heaps.iter().all(|&h| h < u64::MAX) {
            let s = heaps.iter().fold(0, |s, &h| s ^ lasker_nim_grundy(h));
            assert_eq!(s == 0, got, "{case}");
        }
    }
}

#[test]
fn lasker_edge_cases() {
    assert!(lasker_nim_is_p_position(&[]));
    assert!(lasker_nim_is_p_position(&[u64::MAX, u64::MAX]));
    assert!(!lasker_nim_is_p_position(&[u64::MAX]));
    assert_eq!(lasker_nim_grundy(0), 0);
    assert_eq!(lasker_nim_grundy(u64::MAX), u64::MAX);
    assert_eq!(staircase_nim_winning_move(&[]), None);
}
