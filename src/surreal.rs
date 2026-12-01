//! Surreal numbers with a finite birthday (the dyadic rationals): the birthday, the
//! simplest number between two numbers, sign expansions and the canonical form.
//!
//! Status: implemented. The tests are in `tests/surreal.rs`.
//!
//! Functions (the spec file `spec/surreal.yaml` holds the formula, the input rules, the
//! citations and the routes):
//!
//! ```text
//! pub fn birthday(x: Dyadic) -> u64
//! pub fn simplest_between(lo: Option<Dyadic>, hi: Option<Dyadic>) -> Result<Dyadic, Error>
//! pub fn sign_expansion(x: Dyadic, out: &mut [i8]) -> Result<usize, Error>
//! pub fn from_sign_expansion(signs: &[i8]) -> Result<Dyadic, Error>
//! pub fn canonical_options(x: Dyadic) -> (Option<Dyadic>, Option<Dyadic>)
//! ```
//!
//! Outputs and method (`x = m / 2^k` in lowest terms, the seed type `crate::Dyadic`):
//!
//! ```text
//! birthday: |x| for an integer; floor(|x|) + 1 + k for k >= 1
//! simplest_between: the number of the smallest birthday with lo < x < hi (None: no
//!     bound). lo >= hi: Error::InvalidInput "hi". 0 when lo < 0 < hi; else the integer
//!     nearest to 0 in the interval; else the dyadic of the smallest k in the interval
//!     (m = floor(lo 2^k) + 1, check m / 2^k < hi, k = 1, 2, ...). A result outside the
//!     type (k > 62, or an integer outside i64): Error::NoValue.
//! sign_expansion: writes +1 / -1 into out (s = the sign of x): |x| = n integer gives
//!     n times s; else n + 1 times s, one -s, then for each step of the binary search
//!     from n + 1/2 toward |x| (interval [n, n + 1] halved) s when |x| is above the
//!     midpoint, -s when below. Returns the length (= the birthday); 0 for x = 0.
//!     out shorter than the length: Error::InvalidInput "out".
//! from_sign_expansion: walk the tree from 0: lo, hi = no bound; for each sign: +1 sets
//!     lo = x, -1 sets hi = x; x = lo + 1 (no hi), hi - 1 (no lo), else (lo + hi) / 2.
//!     An entry other than +1 or -1: Error::InvalidInput "signs". A value outside the
//!     type: Error::NoValue. The empty slice gives 0.
//! canonical_options: (left, right) of the canonical form: 0 gives (None, None); an
//!     integer n > 0 gives (Some(n - 1), None); n < 0 gives (None, Some(n + 1));
//!     k >= 1 gives (Some(x - 1/2^k), Some(x + 1/2^k)).
//! ```
//!
//! Every operation is exact; a result that does not fit is [`Error::NoValue`]. No
//! allocation.

use crate::Dyadic;
use crate::error::{Error, invalid, overflow};

/// The birthday of `x = m / 2^k` (lowest terms): `|x|` for an integer, else
/// `floor(|x|) + 1 + k`. Every `Dyadic` is a valid input.
///
/// # Example
///
/// ```
/// use ricemath_cgt::Dyadic;
/// let x = Dyadic::new(3, 2).unwrap();
/// assert_eq!(ricemath_cgt::surreal::birthday(x), 3);
/// ```
#[must_use]
pub fn birthday(x: Dyadic) -> u64 {
    let magnitude = x.numerator().unsigned_abs();
    let k = x.exponent();
    if k == 0 {
        magnitude
    } else {
        // `magnitude >> k` is at most 2^62 and `k` at most 62: the sum fits.
        (magnitude >> k) + 1 + u64::from(k)
    }
}

/// The number of the smallest birthday strictly between `lo` and `hi` (`None`: no bound).
///
/// # Errors
///
/// [`Error::InvalidInput`] (`hi`) when `lo >= hi`. [`Error::NoValue`] when the result does
/// not fit `Dyadic`.
///
/// # Example
///
/// ```
/// use ricemath_cgt::Dyadic;
/// let lo = Dyadic::new(5, 4).unwrap();
/// let hi = Dyadic::new(1, 1).unwrap();
/// let x = ricemath_cgt::surreal::simplest_between(Some(lo), Some(hi));
/// assert_eq!(x, Dyadic::new(3, 3));
/// ```
pub fn simplest_between(lo: Option<Dyadic>, hi: Option<Dyadic>) -> Result<Dyadic, Error> {
    if let (Some(l), Some(h)) = (lo, hi)
        && l >= h
    {
        return Err(invalid("hi", "must be above lo"));
    }
    let above_lo = |x: Dyadic| lo.is_none_or(|l| l < x);
    let below_hi = |x: Dyadic| hi.is_none_or(|h| x < h);
    if above_lo(Dyadic::ZERO) && below_hi(Dyadic::ZERO) {
        return Ok(Dyadic::ZERO);
    }
    // The interval is on one side of 0: try the integer next to the bound nearest to 0.
    let integer = match (lo, hi) {
        (Some(l), _) if l >= Dyadic::ZERO => l.floor().checked_add(1),
        (_, Some(h)) if h.is_integer() => h.floor().checked_sub(1),
        (_, Some(h)) => Some(h.floor()),
        (_, None) => None,
    };
    let integer = Dyadic::from_int(integer.ok_or_else(overflow)?);
    if above_lo(integer) && below_hi(integer) {
        return Ok(integer);
    }
    // An interval without an integer has both bounds.
    let (Some(l), Some(h)) = (lo, hi) else {
        return Err(overflow());
    };
    for k in 1..=Dyadic::MAX_EXP {
        let numerator = i128::from(l.numerator());
        let scaled = match k.checked_sub(l.exponent()) {
            Some(up) => numerator << up,
            None => numerator >> (l.exponent() - k),
        };
        let m = i64::try_from(scaled + 1).map_err(|_| overflow())?;
        let x = Dyadic::new(m, k).map_err(|_| overflow())?;
        if x < h {
            return Ok(x);
        }
    }
    Err(overflow())
}

/// The sign expansion of `x`: the path of `+1` (up) and `-1` (down) from 0 to `x` in the
/// tree of the surreal numbers. Writes it to the front of `out` and returns its length,
/// which is the birthday of `x`.
///
/// # Errors
///
/// [`Error::InvalidInput`] (`out`) when `out` is shorter than the birthday of `x`; nothing
/// is written then.
///
/// # Example
///
/// ```
/// use ricemath_cgt::Dyadic;
/// let mut out = [0_i8; 4];
/// let x = Dyadic::new(3, 2).unwrap();
/// assert_eq!(ricemath_cgt::surreal::sign_expansion(x, &mut out), Ok(3));
/// assert_eq!(out, [1, -1, 1, 0]);
/// ```
pub fn sign_expansion(x: Dyadic, out: &mut [i8]) -> Result<usize, Error> {
    let short = || invalid("out", "shorter than the birthday of x");
    let len = usize::try_from(birthday(x)).map_err(|_| short())?;
    let target = out.get_mut(..len).ok_or_else(short)?;
    let sign: i8 = if x.numerator() < 0 { -1 } else { 1 };
    let k = x.exponent();
    if k == 0 {
        target.fill(sign);
        return Ok(len);
    }
    // `|x| = n + r / 2^k`: `n + 1` signs, one opposite sign, then one sign for each of the
    // first `k - 1` binary digits of `r / 2^k`.
    let magnitude = x.numerator().unsigned_abs();
    let tail = usize::try_from(k).map_err(|_| short())?;
    let (head, rest) = target.split_at_mut(len - tail);
    head.fill(sign);
    let mut slots = rest.iter_mut();
    if let Some(slot) = slots.next() {
        *slot = -sign;
    }
    for (slot, bit) in slots.zip((1..k).rev()) {
        *slot = if (magnitude >> bit) & 1 == 1 {
            sign
        } else {
            -sign
        };
    }
    Ok(len)
}

/// The number with the sign expansion `signs`: each `+1` or `-1` goes one step up or down
/// the tree of the surreal numbers from 0. The empty slice gives 0.
///
/// # Errors
///
/// [`Error::InvalidInput`] (`signs`) when an entry is not `+1` or `-1`. [`Error::NoValue`]
/// when a value on the path does not fit `Dyadic`.
///
/// # Example
///
/// ```
/// use ricemath_cgt::Dyadic;
/// let x = ricemath_cgt::surreal::from_sign_expansion(&[1, -1, 1]);
/// assert_eq!(x, Dyadic::new(3, 2));
/// ```
pub fn from_sign_expansion(signs: &[i8]) -> Result<Dyadic, Error> {
    if signs.iter().any(|&s| s != 1 && s != -1) {
        return Err(invalid("signs", "each entry must be +1 or -1"));
    }
    let mut lo = None;
    let mut hi = None;
    let mut x = Dyadic::ZERO;
    for &s in signs {
        if s > 0 {
            lo = Some(x);
        } else {
            hi = Some(x);
        }
        x = match (lo, hi) {
            (Some(l), Some(h)) => l.try_add(h)?.try_half()?,
            (Some(l), None) => l.try_add(Dyadic::ONE)?,
            (None, Some(h)) => h.try_sub(Dyadic::ONE)?,
            (None, None) => Dyadic::ZERO,
        };
    }
    Ok(x)
}

/// The options `(left, right)` of the canonical form of `x`: 0 has none; a positive integer
/// `n` has the left option `n - 1`; a negative integer `n` has the right option `n + 1`;
/// `m / 2^k` with `k >= 1` has `x - 1/2^k` and `x + 1/2^k`.
///
/// # Example
///
/// ```
/// use ricemath_cgt::Dyadic;
/// let x = Dyadic::new(3, 2).unwrap();
/// let options = ricemath_cgt::surreal::canonical_options(x);
/// assert_eq!(options, (Dyadic::new(1, 1).ok(), Some(Dyadic::ONE)));
/// ```
#[must_use]
pub fn canonical_options(x: Dyadic) -> (Option<Dyadic>, Option<Dyadic>) {
    if x.is_integer() {
        let n = x.numerator();
        // `n - 1` for `n > 0` and `n + 1` for `n < 0` always fit.
        let toward_zero = Dyadic::from_int(n - n.signum());
        return match n.signum() {
            1 => (Some(toward_zero), None),
            -1 => (None, Some(toward_zero)),
            _ => (None, None),
        };
    }
    // `m` is odd, so `(m - 1) / 2^k` and `(m + 1) / 2^k` reduce and always fit.
    match Dyadic::new(1, x.exponent()) {
        Ok(step) => (x.checked_sub(step), x.checked_add(step)),
        Err(_) => (None, None),
    }
}
