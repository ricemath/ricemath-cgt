//! Hexadecimal games: exact replay and independent properties.

#[cfg(test)]
mod common;

use ricemath_cgt::Error;
use ricemath_cgt::octal::{hex_grundy, octal_grundy};

#[test]
fn octal_games_agree() {
    // Given octal codes, when both APIs fill through n = 200, then values agree.
    for code in ["0.77", "0.07", "0.1", "0.2", "0.4", "0.1234567"] {
        let mut hex = [0; 201];
        let mut octal = [0; 201];
        hex_grundy(code, &mut hex).unwrap();
        octal_grundy(code, &mut octal).unwrap();
        assert_eq!(hex, octal, "{code}");
    }
}

#[test]
fn splitting_and_prefixes() {
    // Given split-only rules, when computed, then the smallest heaps obey the definition.
    let mut split = [99; 3];
    hex_grundy("4.0", &mut split).unwrap();
    assert_eq!(split, [0, 0, 1]);
    for code in ["4.0", "8.0", "c.0", "0.f", "4.77", "c.1"] {
        let mut long = [0; 121];
        hex_grundy(code, &mut long).unwrap();
        for length in [0, 1, 2, 3, 15, 60, 120] {
            let mut short = vec![0; length];
            hex_grundy(code, &mut short).unwrap();
            assert_eq!(short, long[..length], "{code};{length}");
        }
    }
}

#[test]
fn invalid_codes_preserve_output() {
    for code in ["", "0.", "4.", "0.0", "4.00", "0.F", "0.é", "c.10"] {
        let mut out = [99; 5];
        for buffer in [&mut out[..], &mut []] {
            assert!(
                matches!(
                    hex_grundy(code, buffer),
                    Err(Error::InvalidInput { name: "code", .. })
                ),
                "{code}"
            );
        }
        assert_eq!(out, [99; 5]);
    }
}

#[test]
fn replay_hex_games() {
    // Given generated rows, when replayed, then every output field agrees exactly.
    let mut counts = (0, 0, 0);
    for line in include_str!("data/hex_games.tsv").lines() {
        if line.starts_with('#') || line.starts_with("function\t") {
            continue;
        }
        let fields: Vec<_> = line.split('\t').collect();
        assert_eq!(fields.len(), 6);
        assert_eq!(fields[0], "hex_grundy");
        let (code, length) = fields[2].split_once(';').unwrap();
        let mut out = vec![99; common::int(length)];
        let result = hex_grundy(code, &mut out);
        counts.0 += 1;
        if fields[3] == "-" {
            result.unwrap();
            assert_eq!(out, common::list::<u32>(fields[4]), "{}", fields[1]);
            if fields[5] != "-" {
                assert_eq!(out, common::list::<u32>(fields[5]), "{}", fields[1]);
                counts.2 += 1;
            }
        } else {
            assert_eq!(fields[3], "InvalidInput:code");
            assert!(matches!(
                result,
                Err(Error::InvalidInput { name: "code", .. })
            ));
            assert!(out.iter().all(|&v| v == 99));
            counts.1 += 1;
        }
    }
    assert_eq!(counts, (53, 8, 30));
}
