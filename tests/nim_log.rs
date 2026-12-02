//! Fixture replay and route P laws for nimber discrete logarithms.

#[cfg(test)]
mod common;

use ricemath_cgt::Error;
use ricemath_cgt::nim::{nim_power, nim_product};
use ricemath_cgt::nimfield::{nim_discrete_log, nim_is_primitive, nim_order};

#[test]
fn logarithm_identity() {
    assert_eq!(nim_discrete_log(1, 1), Ok(0));
    assert!(!nim_is_primitive(0));
}

#[test]
fn replay_nim_log() {
    let (mut logs, mut primitives, mut errors) = (0, 0, 0);
    for line in include_str!("data/nim_log.tsv")
        .lines()
        .filter(|l| !l.starts_with('#'))
    {
        let fields: Vec<_> = line.split('\t').collect();
        assert_eq!(fields.len(), 6);
        let args: Vec<_> = fields[2].split(';').collect();
        if fields[0] == "nim_is_primitive" {
            primitives += 1;
            assert_eq!(fields[3], "-");
            assert_eq!(
                nim_is_primitive(common::int(args[0])).to_string(),
                fields[4]
            );
            assert_eq!(fields[4], fields[5]);
            continue;
        }
        assert_eq!(fields[0], "nim_discrete_log");
        logs += 1;
        let result = nim_discrete_log(common::int(args[0]), common::int(args[1]));
        match result {
            Ok(exponent) => {
                assert_eq!(fields[3], "-", "{line}");
                assert_eq!(exponent.to_string(), fields[4], "{line}");
                assert_eq!(fields[4], fields[5]);
            }
            Err(error) => {
                errors += 1;
                let text = match error {
                    Error::InvalidInput { name, .. } => format!("InvalidInput:{name}"),
                    Error::NoValue { .. } => "NoValue".to_owned(),
                    _ => format!("{error:?}"),
                };
                assert_eq!(text, fields[3], "{line}");
                assert_eq!(fields[4], "-");
                assert_eq!(fields[5], "-");
            }
        }
    }
    assert_eq!((logs, primitives, errors), (39, 10, 7));
}

fn next_value(state: &mut u64) -> u64 {
    *state ^= *state << 13;
    *state ^= *state >> 7;
    *state ^= *state << 17;
    *state
}

#[test]
fn logarithm_reduces_exponents() -> Result<(), Error> {
    let mut state = 0xD1B5_4A32_D192_ED03;
    // Exercise complete subfield cycles with full-width seeded exponents.
    for index in 0..200 {
        let base = [1, 2, 3, 16, 255][index % 5];
        let exponent = next_value(&mut state);
        assert_eq!(
            nim_discrete_log(base, nim_power(base, exponent))?,
            exponent % nim_order(base)?
        );
    }
    Ok(())
}

#[test]
fn primitive_logarithm_adds() -> Result<(), Error> {
    let primitive = include_str!("data/nim_log.tsv").lines().find_map(|line| {
        let fields: Vec<_> = line.split('\t').collect();
        (fields.first() == Some(&"nim_is_primitive") && fields.get(4) == Some(&"true"))
            .then(|| common::int::<u64>(fields[2]))
    });
    assert!(primitive.is_some());
    if let Some(g) = primitive {
        let (x, y) = (u64::MAX, 1_u64 << 63);
        let (lx, ly) = (nim_discrete_log(g, x)?, nim_discrete_log(g, y)?);
        let sum = (u128::from(lx) + u128::from(ly)) % u128::from(u64::MAX);
        assert_eq!(u128::from(nim_discrete_log(g, nim_product(x, y))?), sum);
    }
    Ok(())
}
