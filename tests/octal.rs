//! Fixture replay and route P checks for octal heap games and period certificates.

#[cfg(test)]
mod common;

use ricemath_cgt::Error;
use ricemath_cgt::octal::{octal_grundy, octal_period};

#[test]
fn replay_octal_grundy() {
    let r = common::replay("octal_grundy", |a| {
        let mut out = vec![0_u32; common::int::<usize>(a[1])];
        octal_grundy(a[0], &mut out)?;
        Ok(vec![common::show_list(&out)])
    });
    assert_eq!((r.rows, r.error_rows), (55, 6));
}

#[test]
fn replay_octal_period() {
    let r = common::replay("octal_period", |a| {
        let mut out = vec![0_u32; common::int::<usize>(a[1])];
        Ok(match octal_period(a[0], &mut out)? {
            None => vec!["none".to_string()],
            Some((n0, p)) => vec![n0.to_string(), p.to_string()],
        })
    });
    assert_eq!((r.rows, r.error_rows), (31, 6));
}

#[test]
fn kayles_certificate_and_minimal_start() {
    let mut out = [0; 200];
    assert_eq!(octal_period("0.77", &mut out), Ok(Some((71, 12))));
    assert_ne!(out[70], out[82]);
    for n in 71..188 {
        assert_eq!(out[n], out[n + 12]);
    }
    assert_eq!(octal_period("0.77", &mut [0; 100]), Ok(None));
    assert_eq!(octal_period("0.77", &mut [0; 155]), Ok(None));
    assert_eq!(octal_period("0.77", &mut [0; 156]), Ok(Some((71, 12))));
}

#[test]
fn parity_games_and_shared_output() {
    for code in ["0.3", "0.7", "0.77", "0.07"] {
        let mut grundy = [u32::MAX; 100];
        let mut period = [u32::MAX; 100];
        octal_grundy(code, &mut grundy).unwrap();
        octal_period(code, &mut period).unwrap();
        assert_eq!(grundy, period);
        if code == "0.3" || code == "0.7" {
            for (n, &value) in grundy.iter().enumerate() {
                assert_eq!(value, u32::try_from(n % 2).unwrap());
            }
            assert_eq!(octal_period(code, &mut period), Ok(Some((0, 2))));
        }
    }
}

#[test]
fn invalid_codes_are_checked_before_output() {
    for code in [
        "1.07",
        "0.8",
        "0.70",
        "0.",
        "0.111111111111111111111111111111111",
        "07",
        "",
        "0.0",
        "0.７",
        "0.7\n",
        " 0.7",
    ] {
        let mut out = [u32::MAX; 8];
        for result in [
            octal_grundy(code, &mut out),
            octal_period(code, &mut out).map(|_| ()),
        ] {
            assert!(matches!(
                result,
                Err(Error::InvalidInput { name: "code", .. })
            ));
        }
        assert_eq!(out, [u32::MAX; 8]);
        assert!(matches!(
            octal_grundy(code, &mut []),
            Err(Error::InvalidInput { name: "code", .. })
        ));
        assert!(matches!(
            octal_period(code, &mut []),
            Err(Error::InvalidInput { name: "code", .. })
        ));
    }
}

#[test]
fn empty_output_and_longest_code() {
    assert_eq!(octal_grundy("0.7", &mut []), Ok(()));
    assert_eq!(octal_period("0.7", &mut []), Ok(None));
    assert_eq!(octal_period("0.7", &mut [99]), Ok(None));
    let mut out = [99; 2];
    octal_grundy("0.00000000000000000000000000000001", &mut out).unwrap();
    assert_eq!(out, [0, 0]);
    assert_eq!(octal_period("0.1", &mut out), Ok(None));
}
