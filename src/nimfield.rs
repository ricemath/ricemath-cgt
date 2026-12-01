//! Field functions of the nimbers below `2^64`: the square root, the trace and the
//! multiplicative order.
//!
//! Status: implemented. Row `NIM-FIELD-FUNCTIONS` supplies this module and its test file
//! `tests/nimfield.rs`, with `status: implemented` in `spec/nimfield.yaml`.
//!
//! Functions to write (keep the signatures exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn nim_sqrt(a: u64) -> u64
//! pub fn nim_trace(a: u64) -> u64
//! pub fn nim_order(a: u64) -> Result<u64, Error>
//! ```
//!
//! Outputs: `nim_sqrt(a)` is the one nimber `s` with `s (x) s = a` (the square is a
//! bijection of a field of characteristic 2). `nim_trace(a)` is the trace from the field of
//! `2^64` nimbers to `{0, 1}`: the nim sum of `a, a^2, a^4, ..., a^(2^63)` (0 or 1).
//! `nim_order(a)` is the smallest `n >= 1` with `a^n = 1` (a divisor of `2^64 - 1`); the
//! nimber 0 is `Error::InvalidInput` with the name `"a"`.
//!
//! Method (use `crate::nim::{nim_product, nim_square, nim_power}` from the seed):
//!
//! ```text
//! nim_sqrt(a)  = a^(2^63)                        (63 squarings of a)
//! nim_trace(a) = a ^ a^2 ^ a^4 ^ ... ^ a^(2^63)  (64 terms, each the square of the last)
//! nim_order(a): n = 2^64 - 1; for each prime p of
//!     2^64 - 1 = 3 * 5 * 17 * 257 * 641 * 65537 * 6700417
//!   while p divides n and a^(n / p) = 1: n = n / p
//! ```
//!
//! No allocation; the seven primes are a constant array.

use crate::error::{Error, invalid};
use crate::nim::{nim_power, nim_square};

/// The unique nimber `s` whose nim square is `a`.
///
/// Every `u64` is a valid input, including zero. The inverse Frobenius map is
/// `a^(2^63)`, computed by 63 successive nim squarings.
///
/// # Example
///
/// ```
/// assert_eq!(ricemath_cgt::nimfield::nim_sqrt(3), 2);
/// ```
#[must_use]
pub fn nim_sqrt(a: u64) -> u64 {
    let mut root = a;
    for _ in 0..63 {
        root = nim_square(root);
    }
    root
}

/// The trace of `a` from the nimber field of size `2^64` to `GF(2)`.
///
/// Every `u64` is a valid input. The result is 0 or 1: the nim sum of the
/// 64 Frobenius powers `a, a^2, ..., a^(2^63)`.
///
/// # Example
///
/// ```
/// assert_eq!(ricemath_cgt::nimfield::nim_trace(1), 0);
/// ```
#[must_use]
pub fn nim_trace(a: u64) -> u64 {
    let mut term = a;
    let mut trace = a;
    for _ in 1..64 {
        term = nim_square(term);
        trace ^= term;
    }
    trace
}

/// The least positive exponent `n` for which the nim power `a^n` is 1.
///
/// The input must be nonzero. Starting with `2^64 - 1`, remove each prime
/// factor while the reduced exponent still gives 1.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] with name `"a"` when `a` is zero.
///
/// # Example
///
/// ```
/// assert_eq!(ricemath_cgt::nimfield::nim_order(2), Ok(3));
/// ```
pub fn nim_order(a: u64) -> Result<u64, Error> {
    const PRIMES: [u64; 7] = [3, 5, 17, 257, 641, 65_537, 6_700_417];
    if a == 0 {
        return Err(invalid("a", "the nimber 0 has no multiplicative order"));
    }
    let mut order = u64::MAX;
    for prime in PRIMES {
        while order % prime == 0 && nim_power(a, order / prime) == 1 {
            order /= prime;
        }
    }
    Ok(order)
}
