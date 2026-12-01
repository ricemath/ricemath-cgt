//! Tests of surreal numbers with a finite birthday: fixture replay and the route P laws.

#[cfg(test)]
mod common;

use ricemath_cgt::surreal::{
    birthday, canonical_options, from_sign_expansion, sign_expansion, simplest_between,
};
use ricemath_cgt::{Dyadic, Error};

#[test]
fn replay_birthday() {
    let r = common::replay("birthday", |a| {
        Ok(common::one(birthday(common::dyadic(a[0]))))
    });
    assert_eq!((r.rows, r.error_rows), (68, 0));
}

#[test]
fn replay_simplest_between() {
    let r = common::replay("simplest_between", |a| {
        simplest_between(common::opt_dyadic(a[0]), common::opt_dyadic(a[1])).map(common::one)
    });
    assert_eq!((r.rows, r.error_rows), (88, 5));
}

#[test]
fn replay_sign_expansion() {
    let r = common::replay("sign_expansion", |a| {
        let mut out = vec![0_i8; common::int::<usize>(a[1])];
        let n = sign_expansion(common::dyadic(a[0]), &mut out)?;
        let s: String = out
            .iter()
            .take(n)
            .map(|&v| if v > 0 { '+' } else { '-' })
            .collect();
        Ok(vec![
            n.to_string(),
            if s.is_empty() { "empty".to_string() } else { s },
        ])
    });
    assert_eq!((r.rows, r.error_rows), (130, 65));
}

#[test]
fn replay_from_sign_expansion() {
    let r = common::replay("from_sign_expansion", |a| {
        // The args field `-` is the one-sign expansion `-`, but `common::fields` reads it as no field.
        let signs = common::signs(a.first().copied().unwrap_or("-"));
        from_sign_expansion(&signs).map(common::one)
    });
    assert_eq!((r.rows, r.error_rows), (72, 3));
}

#[test]
fn replay_canonical_options() {
    let r = common::replay("canonical_options", |a| {
        let (left, right) = canonical_options(common::dyadic(a[0]));
        Ok(vec![common::show_opt(left), common::show_opt(right)])
    });
    assert_eq!((r.rows, r.error_rows), (68, 0));
}

/// Route P: `from_sign_expansion` inverts `sign_expansion`, the length is the birthday, and
/// the expansion of `-x` is the negated expansion.
#[test]
fn route_p_sign_expansion_round_trip() {
    for k in 0..6_u32 {
        for m in -63_i64..64 {
            let x = Dyadic::new(m, k).unwrap();
            let len = usize::try_from(birthday(x)).unwrap();
            let mut out = vec![0_i8; len];
            let n = sign_expansion(x, &mut out).unwrap();
            assert_eq!(n, len, "{x}");
            assert_eq!(from_sign_expansion(&out[..n]).unwrap(), x, "{x}");
            let neg = x.checked_neg().unwrap();
            let neg_len = usize::try_from(birthday(neg)).unwrap();
            assert_eq!(neg_len, len, "{x}");
            let mut neg_out = vec![0_i8; neg_len];
            let n_neg = sign_expansion(neg, &mut neg_out).unwrap();
            assert_eq!(n_neg, neg_len, "{x}");
            for (a, b) in out.iter().take(n).zip(neg_out.iter().take(n_neg)) {
                assert_eq!(*a, b.checked_neg().unwrap(), "{x}");
            }
        }
    }
}

/// Route P: for a non-integer, the canonical options are older and the simplest number
/// between them is the number itself.
#[test]
fn route_p_canonical_options_simplify() {
    for k in 1..6_u32 {
        for m in -63_i64..64 {
            let x = Dyadic::new(m, k).unwrap();
            if x.exponent() < 1 {
                continue;
            }
            let (left, right) = canonical_options(x);
            let left = left.unwrap();
            let right = right.unwrap();
            assert!(birthday(left) < birthday(x), "{x}");
            assert!(birthday(right) < birthday(x), "{x}");
            assert_eq!(simplest_between(Some(left), Some(right)).unwrap(), x);
        }
    }
}

/// Route P: the named values and the two invalid inputs.
#[test]
fn route_p_named_values_and_errors() {
    assert_eq!(simplest_between(None, None), Ok(Dyadic::ZERO));
    let five_sixteenths = Dyadic::new(5, 4).unwrap();
    let one_half = Dyadic::new(1, 1).unwrap();
    assert_eq!(
        simplest_between(Some(five_sixteenths), Some(one_half)),
        Ok(Dyadic::new(3, 3).unwrap())
    );
    assert!(matches!(
        from_sign_expansion(&[1, 0, -1]),
        Err(Error::InvalidInput { name: "signs", .. })
    ));
    assert!(matches!(
        simplest_between(Some(Dyadic::from_int(1)), Some(Dyadic::ONE)),
        Err(Error::InvalidInput { name: "hi", .. })
    ));
    assert!(matches!(
        simplest_between(Some(Dyadic::from_int(4)), Some(one_half)),
        Err(Error::InvalidInput { name: "hi", .. })
    ));
}
