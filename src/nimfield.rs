//! Nimber field functions: square root, trace, order and logarithm below `2^64`,
//! and product, square, power and inverse below `2^128`.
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

use crate::error::{Error, invalid, no_value};
use crate::nim::{nim_power, nim_product, nim_square};

const PRIMES: [u64; 7] = [3, 5, 17, 257, 641, 65_537, 6_700_417];

/// Finds the square root of a nimber. Every nimber has exactly one root, so you can always ask.
///
/// The unique nimber `s` whose nim square is `a`.
///
/// Every `u64` is a valid input, including zero. The inverse Frobenius map is
/// `a^(2^63)`, computed by 63 successive nim squarings.
///
/// # Usage
///
/// Undo nim squaring for any `u64` nimber (`0..2^64`), including zero.
/// Use [`nim_square`] for the forward operation. The result is exact and
/// unique; an ordinary integer square root gives a different operation.
///
/// # Examples
///
/// ```
/// use ricemath_cgt::nim_sqrt;
/// assert_eq!(nim_sqrt(3), 2);
/// ```
///
/// # See also
///
/// [`nim_square`] reverses this map; [`nim_power`] computes other nim powers.
///
/// This is the inverse of the [Frobenius map](https://en.wikipedia.org/wiki/Frobenius_endomorphism).
///
/// # References
///
/// - Method: `docs/methods/nimfield.md#nim_sqrt`.
/// - Conway (1976), On Numbers and Games; role see-also; locator missing; not read: no source text was read for it.
#[must_use]
pub fn nim_sqrt(a: u64) -> u64 {
    let mut root = a;
    for _ in 0..63 {
        root = nim_square(root);
    }
    root
}

/// Reduces a nimber to one bit, 0 or 1. Use it when you study the structure of the nimber field.
///
/// The trace of `a` from the nimber field of size `2^64` to `GF(2)`.
///
/// Every `u64` is a valid input. The result is 0 or 1: the nim sum of the
/// 64 Frobenius powers `a, a^2, ..., a^(2^63)`.
///
/// # Usage
///
/// Map any `u64` nimber (`0..2^64`) to its absolute trace, either 0 or 1.
/// Use [`nim_power`] for a single Frobenius power. The trace uses the full
/// 64-dimensional field, even for small inputs; it is not integer parity.
///
/// # Examples
///
/// ```
/// use ricemath_cgt::nim_trace;
/// assert_eq!(nim_trace(1), 0);
/// ```
///
/// # See also
///
/// [`nim_square`] preserves the trace; [`nim_power`] computes individual powers.
///
/// See the [field trace](https://en.wikipedia.org/wiki/Field_trace).
///
/// # References
///
/// - Method: `docs/methods/nimfield.md#nim_trace`.
/// - No outside source: the method section gives the definition or derivation.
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

/// Tells you how many times you must multiply a nimber by itself to get 1. Use it to learn the cycle length of a nimber.
///
/// The least positive exponent `n` for which the nim power `a^n` is 1.
///
/// The input must be nonzero. Starting with `2^64 - 1`, remove each prime
/// factor while the reduced exponent still gives 1.
///
/// # Usage
///
/// Find the multiplicative cycle length of a nonzero `u64` nimber (`1..2^64`).
/// The dimensionless result divides `2^64 - 1`. Use [`nim_power`] to evaluate
/// a chosen exponent; zero has no multiplicative order.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] with name `"a"` when `a` is zero.
///
/// # Examples
///
/// ```
/// use ricemath_cgt::nim_order;
/// assert_eq!(nim_order(2).unwrap(), 3);
/// ```
///
/// # See also
///
/// [`nim_power`] evaluates powers; [`crate::nim_inverse`] finds the multiplicative inverse.
///
/// See the [multiplicative order](https://en.wikipedia.org/wiki/Multiplicative_order).
///
/// # References
///
/// - Method: `docs/methods/nimfield.md#nim_order`.
/// - Conway (1976), On Numbers and Games; role see-also; locator missing; not read: no source text was read for it.
pub fn nim_order(a: u64) -> Result<u64, Error> {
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

/// Finds the exponent that turns one nimber into another. Use it when you know `base` and the target `a`, and you want the power.
///
/// The smallest exponent `e >= 0` with nim power `base^e = a`.
///
/// Pohlig–Hellman uses sorted stack BSGS tables (at most 2589 pairs), exact
/// `u128` CRT, and a final power check for subgroup membership.
///
/// # Usage
///
/// Recover an exponent below [`nim_order`] of the nonzero `u64` base.
///
/// # Errors
///
/// Zero gives [`Error::InvalidInput`] (`"base"` before `"a"`).
/// Targets outside the base subgroup give [`Error::NoValue`].
///
/// # Examples
///
/// ```
/// use ricemath_cgt::nimfield::nim_discrete_log;
/// assert_eq!(nim_discrete_log(2, 3), Ok(2));
/// ```
///
/// # See also
///
/// [`nim_power`] evaluates the result; [`nim_is_primitive`] tests full order.
///
/// The method is the [Pohlig-Hellman algorithm](https://en.wikipedia.org/wiki/Pohlig%E2%80%93Hellman_algorithm); see the [discrete logarithm](https://en.wikipedia.org/wiki/Discrete_logarithm).
///
/// # References
///
/// - Method: `docs/methods/nimfield.md#nim_discrete_log`.
/// - Lenstra (1978), Nim multiplication; role see-also; locator missing; not read: no source text was read for it.
/// - Gap: the method (baby-step giant-step with the Chinese remainder step) has no source that was read; no derivation yet.
pub fn nim_discrete_log(base: u64, a: u64) -> Result<u64, Error> {
    if base == 0 {
        return Err(invalid("base", "the logarithm base must be nonzero"));
    }
    if a == 0 {
        return Err(invalid("a", "the logarithm target must be nonzero"));
    }
    let order = nim_order(base)?;
    let mut exponent = 0_u128;
    for prime in PRIMES {
        if order % prime != 0 {
            continue;
        }
        let cofactor = order / prime;
        let residue = prime_log(nim_power(base, cofactor), nim_power(a, cofactor), prime)
            .ok_or_else(|| no_value("the target is outside the base subgroup"))?;
        // Fermat inversion in the ordinary prime field, not nim arithmetic.
        let inverse = modular_power(cofactor % prime, prime - 2, prime);
        exponent = (exponent + u128::from(residue) * u128::from(cofactor) * u128::from(inverse))
            % u128::from(order);
    }
    let exponent = u64::try_from(exponent).map_err(|_| no_value("the logarithm exceeds u64"))?;
    if nim_power(base, exponent) != a {
        return Err(no_value("the target is outside the base subgroup"));
    }
    Ok(exponent)
}

fn modular_power(mut base: u64, mut exponent: u64, modulus: u64) -> u64 {
    let mut value = 1;
    while exponent > 0 {
        if exponent & 1 != 0 {
            value = value * base % modulus;
        }
        base = base * base % modulus;
        exponent >>= 1;
    }
    value
}

fn prime_log(base: u64, a: u64, prime: u64) -> Option<u64> {
    let width = (1_u64..=2589).find(|width| width * width >= prime)?;
    let mut storage: [(u64, u64); 2589] = core::array::from_fn(|_| (0, 0));
    let babies = storage.get_mut(..usize::try_from(width).ok()?)?;
    let mut value = 1;
    for (exponent, entry) in (0..width).zip(babies.iter_mut()) {
        *entry = (value, exponent);
        value = nim_product(value, base);
    }
    babies.sort_unstable_by_key(|entry| entry.0);
    let step = nim_power(base, prime - width % prime);
    let mut giant = a;
    for i in 0..width {
        if let Ok(position) = babies.binary_search_by_key(&giant, |entry| entry.0) {
            return Some((i * width + babies.get(position)?.1) % prime);
        }
        giant = nim_product(giant, step);
    }
    None
}

/// Tells you if the powers of a nimber give every nonzero nimber. Use it to find a good base for [`nim_discrete_log`].
///
/// Whether `a` generates every nonzero nimber below `2^64`.
///
/// # Usage
///
/// Test a `u64` nimber for multiplicative order `2^64 - 1`. Zero returns false.
///
/// # Examples
///
/// ```
/// use ricemath_cgt::nimfield::nim_is_primitive;
/// assert!(!nim_is_primitive(0));
/// ```
///
/// # See also
///
/// [`nim_order`] gives the cycle length; [`nim_discrete_log`] recovers exponents.
///
/// See the [primitive element](https://en.wikipedia.org/wiki/Primitive_element_(finite_field)) of a finite field.
///
/// # References
///
/// - Method: `docs/methods/nimfield.md#nim_is_primitive`.
/// - No outside source: the method section gives the definition or derivation.
#[must_use]
pub fn nim_is_primitive(a: u64) -> bool {
    nim_order(a) == Ok(u64::MAX)
}
/// Multiplies two large nimbers by the nimber rules. Use it when 64 bits are not enough.
///
/// The nim product of any two `u128` nimbers, below `2^128`.
/// Uses the half split of [`crate::nim`] with `h = 64` and `F = 2^64`.
/// # Usage
/// Multiply dimensionless nimbers; nim addition is XOR.
/// # Examples
/// ```
/// use ricemath_cgt::nimfield::nim_product_128;
/// assert_eq!(nim_product_128(1 << 64, 1 << 64), 3 << 63);
/// ```
/// # See also
/// [`nim_square_128`] squares; [`nim_inverse_128`] inverts.
///
/// # References
///
/// - Same method as [`crate::nim_product`]; see its references.
/// - Gap: same as `nim_product`, which is not complete.
#[must_use]
pub fn nim_product_128(a: u128, b: u128) -> u128 {
    // Masking and shifting each leave exactly 64 bits.
    let a0 = u64::try_from(a & u128::from(u64::MAX)).unwrap_or_default();
    let a1 = u64::try_from(a >> 64).unwrap_or_default();
    let b0 = u64::try_from(b & u128::from(u64::MAX)).unwrap_or_default();
    let b1 = u64::try_from(b >> 64).unwrap_or_default();
    let lo = nim_product(a0, b0);
    let hi = nim_product(a1, b1);
    let mid = nim_product(a0 ^ a1, b0 ^ b1);
    (u128::from(mid ^ lo) << 64) ^ u128::from(lo ^ nim_product(hi, 1 << 63))
}
/// Gives the nim square of a large nimber. Use it when 64 bits are not enough.
///
/// The nim square `a (x) a` for any `u128` nimber.
/// # Usage
/// Square a dimensionless nimber by two half-size squares and a correction product.
/// # Examples
/// ```
/// assert_eq!(ricemath_cgt::nimfield::nim_square_128(2), 3);
/// ```
/// # See also
/// [`nim_product_128`] multiplies; [`nim_power_128`] evaluates powers.
///
/// # References
///
/// - Same method as [`crate::nim_square`]; see its references.
#[must_use]
pub fn nim_square_128(a: u128) -> u128 {
    let a0 = u64::try_from(a & u128::from(u64::MAX)).unwrap_or_default();
    let a1 = u64::try_from(a >> 64).unwrap_or_default();
    let hi = nim_square(a1);
    (u128::from(hi) << 64) ^ u128::from(nim_square(a0) ^ nim_product(hi, 1 << 63))
}
/// Raises a large nimber to a power. Use it when 64 bits are not enough.
///
/// The nim power `a^e`, using square and multiply over the bits of `e`.
/// # Usage
/// Raise any dimensionless `u128` nimber to an integer exponent; `0^0 = 1`.
/// # Examples
/// ```
/// assert_eq!(ricemath_cgt::nimfield::nim_power_128(0, 0), 1);
/// ```
/// # See also
/// [`nim_square_128`] squares; [`nim_inverse_128`] inverts nonzero nimbers.
///
/// The method is [exponentiation by squaring](https://en.wikipedia.org/wiki/Exponentiation_by_squaring).
///
/// # References
///
/// - Same method as [`crate::nim_power`]; see its references.
#[must_use]
pub fn nim_power_128(a: u128, e: u128) -> u128 {
    let (mut base, mut exponent, mut value) = (a, e, 1);
    while exponent != 0 {
        if exponent & 1 != 0 {
            value = nim_product_128(value, base);
        }
        base = nim_square_128(base);
        exponent >>= 1;
    }
    value
}
/// Finds the inverse of a large nimber. Use it to divide when 64 bits are not enough.
///
/// The nim inverse `1 / a`, computed as `a^(2^128 - 2)`.
/// # Usage
/// Invert a nonzero dimensionless `u128` nimber for nim multiplication.
/// # Errors
/// [`Error::InvalidInput`] (`a`) when `a` is zero.
/// # Examples
/// ```
/// assert_eq!(ricemath_cgt::nimfield::nim_inverse_128(2), Ok(3));
/// ```
/// # See also
/// [`nim_product_128`] checks the inverse; [`nim_power_128`] evaluates general powers.
///
/// # References
///
/// - Same method as [`crate::nim_inverse`]; see its references.
pub fn nim_inverse_128(a: u128) -> Result<u128, Error> {
    if a == 0 {
        return Err(invalid("a", "the nimber 0 has no inverse"));
    }
    Ok(nim_power_128(a, u128::MAX - 1))
}

#[cfg(test)]
mod tests {
    #[test]
    fn prime_log_returns_the_reduced_exponent() {
        // Given the nonzero nimbers below four, when taking logs to base two,
        // then the exponents are 0, 1, 2: 2*2 = mex{0, 1, 2} = 3.
        for (target, exponent) in [(1, 0), (2, 1), (3, 2)] {
            assert_eq!(super::prime_log(2, target, 3), Some(exponent));
        }
    }
}
