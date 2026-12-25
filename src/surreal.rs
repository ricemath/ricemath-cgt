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

/// Tells you on which day a surreal number is made. A small number is made early. Use it to size the list for [`sign_expansion`].
///
/// The birthday of `x = m / 2^k` (lowest terms): `|x|` for an integer, else
/// `floor(|x|) + 1 + k`. Every `Dyadic` is a valid input.
///
/// # Usage
/// Use to measure the construction day of a finite surreal number, or size
/// an output buffer for [`sign_expansion`]. All `Dyadic` values are valid:
/// a numerator in `i64` and a denominator `2^k` with `k <= 62`.
/// The result counts days (signs), not the magnitude of `x`.
/// Zero has birthday 0; negative values have the same birthday as their opposites.
///
/// # Examples
/// ```
/// use ricemath_cgt::{Dyadic, birthday};
/// # fn main() -> Result<(), ricemath_cgt::Error> {
/// assert_eq!(birthday(Dyadic::new(3, 2)?), 3);
/// # Ok(())
/// # }
/// ```
///
/// # See also
/// [`sign_expansion`] writes the path whose length is the birthday;
/// [`simplest_between`] chooses the smallest birthday in an open interval.
///
/// See the [surreal number](https://en.wikipedia.org/wiki/Surreal_number).
///
/// # References
///
/// - Method: `docs/methods/surreal.md#birthday`.
/// - Conway (1976), On Numbers and Games; role definition; locator missing; not read: no source text was read for it.
/// - Gap: sources named but not read (read: none, locator missing) and no derivation in the method section.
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

/// Finds the simplest surreal number between two bounds. Use it when you know an open range and want the number that is made first.
///
/// The number of the smallest birthday strictly between `lo` and `hi` (`None`: no bound).
///
/// # Usage
/// Use to choose the simplest finite surreal in an open interval; use
/// [`canonical_options`] to obtain bounds for a known number instead.
/// Bounds are exact `Dyadic` values with `i64` numerators and exponents at most 62.
/// `None` leaves that side unbounded; two absent bounds give zero.
/// Present bounds must satisfy `lo < hi`. Endpoints are excluded, so equal
/// bounds are invalid even if that value is representable.
///
/// # Errors
/// [`Error::InvalidInput`] named `hi` when both bounds exist and `lo >= hi`.
/// [`Error::NoValue`] when the search requires a numerator outside `i64`
/// or an exponent above 62.
///
/// # Examples
/// ```
/// use ricemath_cgt::{Dyadic, simplest_between};
/// # fn main() -> Result<(), ricemath_cgt::Error> {
/// let lo = Dyadic::new(5, 4)?;
/// let hi = Dyadic::new(1, 1)?;
/// assert_eq!(simplest_between(Some(lo), Some(hi))?, Dyadic::new(3, 3)?);
/// # Ok(())
/// # }
/// ```
///
/// # See also
/// [`birthday`] measures simplicity;
/// [`canonical_options`] gives a number's canonical left and right options.
///
/// See the [surreal number](https://en.wikipedia.org/wiki/Surreal_number).
///
/// # References
///
/// - Method: `docs/methods/surreal.md#simplest_between`.
/// - Conway (1976), On Numbers and Games; role algorithm; locator missing; not read: no source text was read for it.
/// - Gap: sources named but not read (read: none, locator missing) and no derivation in the method section.
pub fn simplest_between(lo: Option<Dyadic>, hi: Option<Dyadic>) -> Result<Dyadic, Error> {
    if lo.zip(hi).is_some_and(|(l, h)| l >= h) {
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

/// Writes a surreal number as a path of up and down steps from 0. Use it to see the number as a list of signs.
///
/// The sign expansion of `x`: the path of `+1` (up) and `-1` (down) from 0 to `x` in the
/// tree of the surreal numbers. Writes it to the front of `out` and returns its length,
/// which is the birthday of `x`.
///
/// # Usage
/// Use to encode any `Dyadic` as signs; use [`from_sign_expansion`] to decode.
/// `x` has an `i64` numerator and denominator `2^k`, `k <= 62`.
/// Provide at least [`birthday`]`(x)` slots in `out`; only that prefix is written.
/// Entries are signs `+1` and `-1`, not binary digits or token counts.
/// Zero writes no signs. Large integers need large buffers despite exponent 0.
///
/// # Errors
/// [`Error::InvalidInput`] named `out` if its length is less than the birthday
/// of `x`, including when that birthday cannot fit `usize`. Nothing is written.
///
/// # Examples
/// ```
/// use ricemath_cgt::{Dyadic, sign_expansion};
/// # fn main() -> Result<(), ricemath_cgt::Error> {
/// let mut out = [0_i8; 4];
/// assert_eq!(sign_expansion(Dyadic::new(3, 2)?, &mut out)?, 3);
/// assert_eq!(out, [1, -1, 1, 0]);
/// # Ok(())
/// # }
/// ```
///
/// # See also
/// [`from_sign_expansion`] reverses this encoding;
/// [`birthday`] gives the required buffer length.
///
/// See the [surreal number](https://en.wikipedia.org/wiki/Surreal_number).
///
/// # References
///
/// - Method: `docs/methods/surreal.md#sign_expansion`.
/// - Conway (1976), On Numbers and Games; role definition; locator missing; not read: no source text was read for it.
/// - Gap: sources named but not read (read: none, locator missing) and no derivation in the method section.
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

/// Turns a path of up and down steps back into a surreal number. Use it to read a list of signs.
///
/// The number with the sign expansion `signs`: each `+1` or `-1` goes one step up or down
/// the tree of the surreal numbers from 0. The empty slice gives 0.
///
/// # Usage
/// Use to decode a path produced by [`sign_expansion`].
/// `signs` may have any length, but each entry must be `+1` or `-1`;
/// zero is not a sign. An empty slice represents zero.
/// The exact result and intermediate arithmetic must fit `Dyadic`
/// (`i64` numerator, exponent at most 62); valid signs alone do not ensure this.
///
/// # Errors
/// [`Error::InvalidInput`] named `signs` if any entry is not `+1` or `-1`.
/// [`Error::NoValue`] if a path value or an intermediate sum or halving
/// cannot fit `Dyadic`.
///
/// # Examples
/// ```
/// use ricemath_cgt::{Dyadic, from_sign_expansion};
/// # fn main() -> Result<(), ricemath_cgt::Error> {
/// assert_eq!(from_sign_expansion(&[1, -1, 1])?, Dyadic::new(3, 2)?);
/// # Ok(())
/// # }
/// ```
///
/// # See also
/// [`sign_expansion`] encodes a number;
/// [`birthday`] counts the signs in its expansion.
///
/// See the [surreal number](https://en.wikipedia.org/wiki/Surreal_number).
///
/// # References
///
/// - Method: `docs/methods/surreal.md#from_sign_expansion`.
/// - Conway (1976), On Numbers and Games; role definition; locator missing; not read: no source text was read for it.
/// - Gap: sources named but not read (read: none, locator missing) and no derivation in the method section.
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

/// Gives the left and right options that build a surreal number in its simplest form. Use it to see which two numbers make `x`.
///
/// The options `(left, right)` of the canonical form of `x`: 0 has none; a positive integer
/// `n` has the left option `n - 1`; a negative integer `n` has the right option `n + 1`;
/// `m / 2^k` with `k >= 1` has `x - 1/2^k` and `x + 1/2^k`.
///
/// # Usage
/// Use to express a known number as its canonical left and right options;
/// use [`simplest_between`] to construct a number from bounds instead.
/// Every `Dyadic` is valid (`i64` numerator, exponent at most 62).
/// `None` means that side has no option, not an option of value zero.
/// Both sides are absent for zero; integers have only the option toward zero.
///
/// # Examples
/// ```
/// use ricemath_cgt::{Dyadic, canonical_options};
/// # fn main() -> Result<(), ricemath_cgt::Error> {
/// let options = canonical_options(Dyadic::new(3, 2)?);
/// assert_eq!(options, (Some(Dyadic::new(1, 1)?), Some(Dyadic::ONE)));
/// # Ok(())
/// # }
/// ```
///
/// # See also
/// [`simplest_between`] recovers the number from these open bounds;
/// [`crate::thermograph_of_number`] constructs the number's walls.
///
/// See the [surreal number](https://en.wikipedia.org/wiki/Surreal_number).
///
/// # References
///
/// - Method: `docs/methods/surreal.md#canonical_options`.
/// - Conway (1976), On Numbers and Games; role definition; locator missing; not read: no source text was read for it.
/// - Gap: sources named but not read (read: none, locator missing) and no derivation in the method section.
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
