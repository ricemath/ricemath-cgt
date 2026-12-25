//! Nimber arithmetic: the product, square, power and inverse of nimbers below `2^64`
//! (seed; complete).
//!
//! Status: implemented (seed). The nimbers below `2^64` are a field of `2^64` elements
//! (Conway). The nim sum is the bitwise exclusive or (`a ^ b`); this module gives the nim
//! product and what follows from it. Each nimber below `2^(2^k)` lies in the subfield of the
//! nimbers below `2^(2^k)`.
//!
//! Method (design point C4 of `PLAN.md`): the half split. For `a, b < 2^(2h)` and the Fermat
//! 2-power `F = 2^h`, write `a = a1 F + a0` and `b = b1 F + b0` with `a0, a1, b0, b1 < F`.
//! With `F (x) F = F + F/2` (nim sum) and three products of half size:
//!
//! ```text
//! a (x) b = ((a0 + a1)(b0 + b1) + a0 b0) F  +  a0 b0  +  (a1 b1) (x) 2^(h-1)
//! ```
//!
//! where `+` is the nim sum, the products of the halves are nim products of half size, and
//! the first term is an ordinary shift by `h` bits. One bit: `a (x) b = a & b`.

use crate::error::{Error, invalid};

/// The nim product of `a` and `b`, both below `2^bits` (`bits` a power of two).
fn product(a: u64, b: u64, bits: u32) -> u64 {
    if bits == 1 {
        return a & b;
    }
    let h = bits / 2;
    let mask = (1_u64 << h) - 1;
    let (a0, a1, b0, b1) = (a & mask, a >> h, b & mask, b >> h);
    let lo = product(a0, b0, h);
    let hi = product(a1, b1, h);
    let mid = product(a0 ^ a1, b0 ^ b1, h);
    ((mid ^ lo) << h) ^ lo ^ product(hi, 1_u64 << (h - 1), h)
}

/// Multiplies two nimbers by the nimber rules. Use it when you work with Grundy values and need their nim product.
///
/// The nim product `a (x) b` of two nimbers below `2^64`.
///
/// The product is commutative and associative, distributes over the nim sum `^`, has the
/// unit 1, and keeps each subfield: when `a, b < 2^(2^k)`, then `a (x) b < 2^(2^k)`. A
/// Fermat 2-power `F = 2^(2^k)` gives `F (x) F = 3 F / 2`, and a product of distinct Fermat
/// 2-powers is their ordinary product.
///
/// # Usage
///
/// Multiply two nimbers, each any `u64` (`0..2^64`), with no physical units.
/// Use [`nim_square`] for equal operands. Ordinary integer multiplication is
/// not nim multiplication; nim addition is bitwise XOR, not this function.
///
/// # Examples
///
/// ```
/// use ricemath_cgt::nim_product;
/// assert_eq!(nim_product(2, 2), 3);
/// assert_eq!(nim_product(16, 16), 24); // 3 * 16 / 2
/// assert_eq!(nim_product(4, 16), 64); // distinct Fermat 2-powers
/// assert_eq!(nim_product(7, 9), nim_product(9, 7));
/// ```
///
/// # See also
///
/// [`nim_square`] squares one nimber; [`nim_inverse`] finds a multiplicative inverse.
///
/// The nimbers below `2^64` with XOR and this product form a [finite field](https://en.wikipedia.org/wiki/Finite_field); see also [nimbers](https://en.wikipedia.org/wiki/Nimber).
///
/// # References
///
/// - Method: `docs/methods/nim.md#nim_product`.
/// - Conway (1976), On Numbers and Games; role algorithm; locator missing; not read: no source text was read for it.
/// - Lenstra (1978), Nim multiplication; role algorithm; locator missing; not read: no source text was read for it.
/// - Gap: sources named but not read (read: none, locator missing) and no derivation in the method section.
#[must_use]
pub fn nim_product(a: u64, b: u64) -> u64 {
    product(a, b, 64)
}

/// Gives the nim product of a nimber with itself. Use it when you need `a` times `a` under the nimber rules.
///
/// The nim square `a (x) a`.
///
/// The square is additive (`(a ^ b)` squared is the nim sum of the squares), so it is a
/// bijection of the field (the Frobenius map).
///
/// # Usage
///
/// Square any `u64` nimber (`0..2^64`), including zero.
/// Use [`nim_product`] for distinct operands. This is a nim product,
/// not integer squaring or the Rust XOR operator `^`.
///
/// # Examples
///
/// ```
/// use ricemath_cgt::nim_square;
/// assert_eq!(nim_square(2), 3);
/// assert_eq!(nim_square(1 << 32), 3 << 31);
/// ```
///
/// # See also
///
/// [`nim_product`] multiplies distinct operands; [`crate::nim_sqrt`] reverses squaring.
///
/// The map is the [Frobenius map](https://en.wikipedia.org/wiki/Frobenius_endomorphism) of the nimber field.
///
/// # References
///
/// - Method: `docs/methods/nim.md#nim_square`.
/// - No outside source: the method section gives the definition or derivation.
#[must_use]
pub fn nim_square(a: u64) -> u64 {
    product(a, a, 64)
}

/// Multiplies a nimber by itself `e` times under the nimber rules. Use it for repeated nimber products.
///
/// The nim power `a^e` (the nim product of `e` factors `a`; `a^0 = 1`, also for `a = 0`).
///
/// Method: square and multiply over the bits of `e`, from the lowest bit.
///
/// # Usage
///
/// Raise any `u64` nimber `a` to the dimensionless `u64` exponent `e`.
/// Use [`nim_square`] for a square. An exponent of zero returns 1 even for
/// `a = 0`; Rust `^` computes XOR, not this power.
///
/// # Examples
///
/// ```
/// use ricemath_cgt::nim_power;
/// assert_eq!(nim_power(2, 3), 1); // 2 has the order 3
/// assert_eq!(nim_power(0, 0), 1);
/// assert_eq!(nim_power(12_345, u64::MAX), 1); // the group has 2^64 - 1 elements
/// ```
///
/// # See also
///
/// [`nim_square`] squares; [`nim_inverse`] inverts; [`crate::nim_order`] finds the least exponent giving 1.
///
/// The method is [exponentiation by squaring](https://en.wikipedia.org/wiki/Exponentiation_by_squaring).
///
/// # References
///
/// - Method: `docs/methods/nim.md#nim_power`.
/// - No outside source: the method section gives the definition or derivation.
#[must_use]
pub fn nim_power(a: u64, e: u64) -> u64 {
    let (mut base, mut e, mut r) = (a, e, 1_u64);
    while e > 0 {
        if e & 1 == 1 {
            r = product(r, base, 64);
        }
        base = product(base, base, 64);
        e >>= 1;
    }
    r
}

/// Finds the nimber that gives 1 when you multiply it with `a`. Use it to divide in nimber arithmetic.
///
/// The nim inverse `1 / a`: the nimber `x` with `a (x) x = 1`.
///
/// Method: `a^(2^64 - 2)` (the group of the nonzero nimbers has `2^64 - 1` elements).
///
/// # Usage
///
/// Invert a nonzero `u64` nimber (`1..2^64`) for nim multiplication.
/// Use [`nim_power`] for general powers. Zero has no inverse; ordinary
/// integer division does not give a nim inverse.
///
/// # Errors
///
/// [`Error::InvalidInput`] (`a`) when `a` is 0.
///
/// # Examples
///
/// ```
/// use ricemath_cgt::{nim_inverse, nim_product};
/// assert_eq!(nim_inverse(2), Ok(3));
/// let x = nim_inverse(1_000_003).unwrap();
/// assert_eq!(nim_product(x, 1_000_003), 1);
/// assert!(nim_inverse(0).is_err());
/// ```
///
/// # See also
///
/// [`nim_product`] checks the inverse identity; [`nim_power`] computes general powers.
///
/// See the [multiplicative inverse](https://en.wikipedia.org/wiki/Multiplicative_inverse).
///
/// # References
///
/// - Method: `docs/methods/nim.md#nim_inverse`.
/// - Conway (1976), On Numbers and Games; role see-also; locator missing; not read: no source text was read for it.
pub fn nim_inverse(a: u64) -> Result<u64, Error> {
    if a == 0 {
        return Err(invalid("a", "the nimber 0 has no inverse"));
    }
    Ok(nim_power(a, u64::MAX - 1))
}

#[cfg(test)]
mod tests {
    use super::{nim_inverse, nim_power, nim_product, nim_square};

    #[test]
    fn small_field() {
        // The nimbers 0..4 are the field of 4 elements: 2 (x) 3 = 1, 3 (x) 3 = 2.
        assert_eq!(nim_product(2, 3), 1);
        assert_eq!(nim_product(3, 3), 2);
        assert_eq!(nim_square(3), 2);
        assert_eq!(nim_product(1, u64::MAX), u64::MAX);
        assert_eq!(nim_product(0, u64::MAX), 0);
        assert_eq!(nim_power(3, 3), 1);
        assert_eq!(nim_inverse(1), Ok(1));
    }

    #[test]
    fn fermat_squares() {
        for k in 0..6 {
            let f = 1_u64 << (1_u32 << k);
            assert_eq!(nim_product(f, f), f ^ (f >> 1));
        }
    }
}
