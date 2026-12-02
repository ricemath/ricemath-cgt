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
