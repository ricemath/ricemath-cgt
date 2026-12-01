//! Dyadic rationals `m / 2^k`: the values of surreal numbers with a finite birthday, of
//! Blue-Red Hackenbush strings, and the coordinates of thermographs.
//!
//! Design point C3 (`PLAN.md`). A [`Dyadic`] is kept in lowest terms: the numerator is odd,
//! or the exponent is 0. The numerator is an `i64` and the exponent is at most
//! [`Dyadic::MAX_EXP`] (62). Every operation is exact; a result outside this range is `None`
//! (the `checked_*` methods) or [`Error::NoValue`] (the `try_*` methods), never a rounded
//! value.

use core::cmp::Ordering;
use core::fmt;
use core::str::FromStr;

use crate::error::{Error, invalid, overflow};

/// A dyadic rational `numerator / 2^exponent` in lowest terms.
///
/// ```
/// use ricemath_cgt::Dyadic;
/// let x: Dyadic = "6/8".parse().unwrap();
/// assert_eq!((x.numerator(), x.exponent()), (3, 2));
/// assert_eq!(x.to_string(), "3/4");
/// let y = x.checked_add(Dyadic::from_int(-1)).unwrap();
/// assert_eq!(y.to_string(), "-1/4");
/// assert!(y < Dyadic::ZERO && x > y);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Dyadic {
    num: i64,
    exp: u32,
}

impl Dyadic {
    /// The largest exponent `k` of a denominator `2^k`.
    pub const MAX_EXP: u32 = 62;
    /// The number 0.
    pub const ZERO: Self = Self { num: 0, exp: 0 };
    /// The number 1.
    pub const ONE: Self = Self { num: 1, exp: 0 };

    /// The dyadic rational `num / 2^exp`, reduced to lowest terms.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] (`exp`) when the exponent in lowest terms is above
    /// [`Dyadic::MAX_EXP`].
    pub fn new(num: i64, exp: u32) -> Result<Self, Error> {
        Self::reduce(i128::from(num), exp)
            .ok_or_else(|| invalid("exp", "the denominator in lowest terms is above 2^62"))
    }

    /// The integer `n`.
    #[must_use]
    pub const fn from_int(n: i64) -> Self {
        Self { num: n, exp: 0 }
    }

    /// The numerator (odd unless the value is an integer).
    #[must_use]
    pub const fn numerator(self) -> i64 {
        self.num
    }

    /// The exponent `k` of the denominator `2^k` (0 for an integer).
    #[must_use]
    pub const fn exponent(self) -> u32 {
        self.exp
    }

    /// True when the value is an integer.
    #[must_use]
    pub const fn is_integer(self) -> bool {
        self.exp == 0
    }

    /// The largest integer at most the value.
    #[must_use]
    pub const fn floor(self) -> i64 {
        self.num >> self.exp
    }

    /// `num / 2^exp` in lowest terms, or `None` when it does not fit.
    fn reduce(mut num: i128, mut exp: u32) -> Option<Self> {
        while exp > 0 && num % 2 == 0 {
            num /= 2;
            exp -= 1;
        }
        if exp > Self::MAX_EXP {
            return None;
        }
        i64::try_from(num).ok().map(|num| Self { num, exp })
    }

    /// The two numerators over the common exponent `max(k1, k2)`, as `i128`.
    fn aligned(self, other: Self) -> (i128, i128, u32) {
        let e = self.exp.max(other.exp);
        (
            i128::from(self.num) << (e - self.exp),
            i128::from(other.num) << (e - other.exp),
            e,
        )
    }

    /// `self + other`, or `None` when the result does not fit.
    #[must_use]
    pub fn checked_add(self, other: Self) -> Option<Self> {
        let (a, b, e) = self.aligned(other);
        Self::reduce(a + b, e)
    }

    /// `self - other`, or `None` when the result does not fit.
    #[must_use]
    pub fn checked_sub(self, other: Self) -> Option<Self> {
        let (a, b, e) = self.aligned(other);
        Self::reduce(a - b, e)
    }

    /// `-self`, or `None` for `i64::MIN`.
    #[must_use]
    pub fn checked_neg(self) -> Option<Self> {
        Self::reduce(-i128::from(self.num), self.exp)
    }

    /// `self / 2`, or `None` when the exponent would pass [`Dyadic::MAX_EXP`].
    #[must_use]
    pub fn checked_half(self) -> Option<Self> {
        Self::reduce(i128::from(self.num), self.exp + 1)
    }

    /// `self + other`.
    ///
    /// # Errors
    ///
    /// [`Error::NoValue`] when the result does not fit.
    pub fn try_add(self, other: Self) -> Result<Self, Error> {
        self.checked_add(other).ok_or_else(overflow)
    }

    /// `self - other`.
    ///
    /// # Errors
    ///
    /// [`Error::NoValue`] when the result does not fit.
    pub fn try_sub(self, other: Self) -> Result<Self, Error> {
        self.checked_sub(other).ok_or_else(overflow)
    }

    /// `-self`.
    ///
    /// # Errors
    ///
    /// [`Error::NoValue`] for `i64::MIN`.
    pub fn try_neg(self) -> Result<Self, Error> {
        self.checked_neg().ok_or_else(overflow)
    }

    /// `self / 2`.
    ///
    /// # Errors
    ///
    /// [`Error::NoValue`] when the exponent would pass [`Dyadic::MAX_EXP`].
    pub fn try_half(self) -> Result<Self, Error> {
        self.checked_half().ok_or_else(overflow)
    }
}

impl Ord for Dyadic {
    fn cmp(&self, other: &Self) -> Ordering {
        let (a, b, _) = self.aligned(*other);
        a.cmp(&b)
    }
}

impl PartialOrd for Dyadic {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl fmt::Display for Dyadic {
    /// `n` for an integer, else `n/d` with `d = 2^k` (the text of the fixtures).
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.exp == 0 {
            write!(f, "{}", self.num)
        } else {
            write!(f, "{}/{}", self.num, 1_u64 << self.exp)
        }
    }
}

impl FromStr for Dyadic {
    type Err = Error;

    /// Reads `n` or `n/d` (`n` an `i64`, `d` a power of two up to `2^63`), reduced to lowest
    /// terms.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] (`text`) when the text is not of this form, and (`exp`) when
    /// the exponent in lowest terms is above [`Dyadic::MAX_EXP`].
    fn from_str(text: &str) -> Result<Self, Error> {
        let bad = || invalid("text", "must be n or n/d, d a power of two");
        let (n, d) = match text.split_once('/') {
            Some((n, d)) => (n, d.parse::<u64>().map_err(|_| bad())?),
            None => (text, 1),
        };
        let n = n.parse::<i64>().map_err(|_| bad())?;
        if !d.is_power_of_two() {
            return Err(bad());
        }
        Self::new(n, d.trailing_zeros())
    }
}

#[cfg(test)]
mod tests {
    use super::Dyadic;
    use crate::error::Error;

    fn d(s: &str) -> Dyadic {
        s.parse().unwrap()
    }

    #[test]
    fn lowest_terms_and_text() {
        assert_eq!(Dyadic::new(12, 3), Ok(d("3/2")));
        assert_eq!(Dyadic::new(0, 9), Ok(Dyadic::ZERO));
        assert_eq!(d("-8/4"), Dyadic::from_int(-2));
        assert!(d("-8/4").is_integer() && !d("1/2").is_integer());
        assert!(matches!(
            Dyadic::new(1, 63),
            Err(Error::InvalidInput { name: "exp", .. })
        ));
        assert_eq!(Dyadic::new(2, 63), Dyadic::new(1, 62));
        for bad in ["", "1/3", "x", "1/0", "1/", "/2", "99999999999999999999"] {
            assert!(
                matches!(bad.parse::<Dyadic>(), Err(Error::InvalidInput { .. })),
                "{bad}"
            );
        }
        assert_eq!(d("1/4611686018427387904").exponent(), 62);
        assert_eq!(d("-5/8").floor(), -1);
        assert_eq!(d("7/2").floor(), 3);
        assert_eq!(d("-9223372036854775808").numerator(), i64::MIN);
    }

    #[test]
    fn arithmetic_is_exact_or_none() {
        assert_eq!(d("3/4").checked_add(d("1/4")), Some(Dyadic::ONE));
        assert_eq!(d("3/4").checked_sub(d("7/8")), Some(d("-1/8")));
        assert_eq!(d("5/2").checked_neg(), Some(d("-5/2")));
        assert_eq!(d("5/2").checked_half(), Some(d("5/4")));
        assert_eq!(d("1/4611686018427387904").checked_half(), None);
        assert_eq!(d("6").checked_half(), Some(d("3")));
        assert_eq!(Dyadic::from_int(i64::MAX).checked_add(Dyadic::ONE), None);
        assert_eq!(Dyadic::from_int(i64::MIN).checked_neg(), None);
        assert_eq!(
            d("9223372036854775807/4").checked_add(d("1/4")),
            Some(Dyadic::from_int(1_i64 << 61))
        );
        assert_eq!(d("1/2").try_add(d("1/2")), Ok(Dyadic::ONE));
        assert_eq!(d("1/2").try_sub(d("1/2")), Ok(Dyadic::ZERO));
        assert_eq!(d("1/2").try_neg(), Ok(d("-1/2")));
        assert_eq!(d("1/2").try_half(), Ok(d("1/4")));
        assert!(matches!(
            Dyadic::from_int(i64::MIN).try_neg(),
            Err(Error::NoValue { .. })
        ));
    }

    #[test]
    fn order() {
        let mut v = [
            d("1/2"),
            d("-3"),
            d("5/8"),
            d("0"),
            d("-1/4611686018427387904"),
        ];
        v.sort();
        assert_eq!(
            v,
            [
                d("-3"),
                d("-1/4611686018427387904"),
                d("0"),
                d("1/2"),
                d("5/8")
            ]
        );
        assert!(Dyadic::from_int(i64::MAX) > d("9223372036854775807/2"));
    }

    #[cfg(feature = "std")]
    #[test]
    fn display() {
        assert_eq!(d("-12/8").to_string(), "-3/2");
        assert_eq!(Dyadic::ZERO.to_string(), "0");
        assert_eq!(
            d("1/4611686018427387904").to_string(),
            "1/4611686018427387904"
        );
    }
}
