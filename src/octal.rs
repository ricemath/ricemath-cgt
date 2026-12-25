//! Octal games: the Grundy values of one heap and the period that the octal periodicity
//! theorem proves. Hexadecimal games also allow three-way splits and splits without taking.
//! `hex_grundy` is covered by `tests/hex_games.rs` and `spec/hex_games.yaml`.
//!
//! Status: implemented. Row `OCTAL-GAMES`; tests in `tests/octal.rs`, spec in
//! `spec/octal.yaml`.
//!
//! Functions to write (keep the signatures exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn hex_grundy(code: &str, out: &mut [u32]) -> Result<(), Error>
//! pub fn octal_grundy(code: &str, out: &mut [u32]) -> Result<(), Error>
//! pub fn octal_period(code: &str, out: &mut [u32]) -> Result<Option<(usize, usize)>, Error>
//! ```
//!
//! The code (checked first): the text `0.` and then 1 to 32 octal digits `d1 d2 ... dt`, the
//! last digit not 0; else `Error::InvalidInput` with the name `"code"`. Digit `dj` says how a
//! move may take `j` tokens from one heap of `n >= j`: bit 1, when it takes the whole heap
//! (`n = j`); bit 2, when it leaves one heap (`n - j >= 1`); bit 4, when it leaves two
//! nonempty heaps `a + b = n - j`, `a, b >= 1`. Kayles is `0.77`, Dawson's Kayles `0.07`.
//!
//! Outputs and method:
//!
//! ```text
//! octal_grundy: out[n] = G(n) for n = 0 .. out.len() - 1,
//!     G(n) = mex of: 0 (take all), G(n - j) (leave one), G(a) ^ G(n - j - a) for
//!     1 <= a <= (n - j) / 2 (leave two), over the digits that allow each move.
//!     The mex is found in a stack bit set of 8192 bits ([u64; 128]); a value of 8192 or
//!     more is Error::NoValue.
//! octal_period: fills out as octal_grundy, then gives the first p = 1, 2, ... (smallest
//!     period) for which, with n0 = the smallest index such that out[n + p] = out[n] for
//!     every n0 <= n < out.len() - p, the certificate 2 n0 + p + t <= out.len() holds
//!     (t = the number of digits); then Some((n0, p)). By the octal periodicity theorem
//!     G(n + p) = G(n) for every n >= n0. No such p: None.
//! ```
//!
//! No allocation. The cost is O(n^2 t) for `n = out.len()`.

use crate::Error;
use crate::error::{invalid, no_value, overflow};

/// Gives the Grundy value of each heap size in an octal game. Use it when a rule code such as `0.77` describes the game.
///
/// Fills `out[n]` with the Grundy value of a heap of `n` tokens for `code`.
///
/// # Usage
/// Use for normal-play values of games that may remove or split heaps;
/// use [`octal_period`] to also seek a certified repeating pattern.
/// `code` is `0.` followed by 1 to 32 digits in `0..=7`, ending nonzero;
/// it is text, not a decimal number. The module explains the move bits.
/// `out[n]` describes `n` tokens, including the empty heap at index 0.
/// An empty `out` is valid; allocate one more slot than the largest heap size.
///
/// # Errors
/// [`Error::InvalidInput`] named `code` for a missing `0.` prefix, an invalid
/// digit count or digit, or a trailing zero. [`Error::NoValue`] if a Grundy
/// value reaches 8192 or arithmetic overflows.
///
/// # Examples
/// ```
/// use ricemath_cgt::octal_grundy;
/// # fn main() -> Result<(), ricemath_cgt::Error> {
/// let mut out = [0; 4];
/// octal_grundy("0.3", &mut out)?;
/// assert_eq!(out, [0, 1, 0, 1]);
/// # Ok(())
/// # }
/// ```
///
/// # See also
/// [`octal_period`] also certifies periodicity;
/// [`crate::subtraction_grundy`] accepts a set of removable token counts.
///
/// See the [octal game](https://en.wikipedia.org/wiki/Octal_game) and the [mex](https://en.wikipedia.org/wiki/Mex_(mathematics)) rule.
///
/// # References
///
/// - Method: `docs/methods/octal.md#octal_grundy`.
/// - Guy and others (1956), The G-values of various games; role algorithm; locator missing; not read: no source text was read for it.
/// - Berlekamp and others (1982), Winning Ways for your Mathematical Plays; role see-also; locator missing; not read: no source text was read for it.
/// - Gap: sources named but not read (read: none, locator missing) and no derivation in the method section.
pub fn octal_grundy(code: &str, out: &mut [u32]) -> Result<(), Error> {
    let (digits, len) = parse_code(code)?;
    fill_grundy(0, digits.get(..len).ok_or_else(overflow)?, out)
}

/// Fills in the Grundy values and tells you when they start to repeat, if the table is long enough to prove it. Use it to find the repeat of an octal game.
///
/// Fills `out` with Grundy values and returns a certified `(start, period)`.
///
/// # Usage
/// Use for a proven infinite repetition; use [`octal_grundy`] for values only.
/// `code` is `0.` followed by 1 to 32 digits in `0..=7`, ending nonzero.
/// `out[n]` represents `n` tokens; an empty buffer is valid and gives `None`.
/// The smallest period, then smallest start, is returned in heap-size steps.
/// For `t` digits, certification requires `2 * start + period + t <= out.len()`
/// and matching computed values. `None` means insufficient evidence,
/// not proof of nonperiodicity; a longer buffer may provide a certificate.
///
/// # Errors
/// [`Error::InvalidInput`] named `code` for a missing `0.` prefix, an invalid
/// digit count or digit, or a trailing zero. [`Error::NoValue`] if a Grundy
/// value reaches 8192 or arithmetic overflows.
///
/// # Examples
/// ```
/// use ricemath_cgt::octal_period;
/// # fn main() -> Result<(), ricemath_cgt::Error> {
/// let mut out = [0; 200];
/// assert_eq!(octal_period("0.77", &mut out)?, Some((71, 12)));
/// # Ok(())
/// # }
/// ```
///
/// # See also
/// [`octal_grundy`] computes values without a period search;
/// [`crate::subtraction_period`] finds a cycle without a caller-sized table.
///
/// See the [octal game](https://en.wikipedia.org/wiki/Octal_game) and the [periodic sequence](https://en.wikipedia.org/wiki/Periodic_sequence).
///
/// # References
///
/// - Method: `docs/methods/octal.md#octal_period`.
/// - Guy and others (1956), The G-values of various games; role algorithm; locator missing; not read: no source text was read for it.
/// - Gap: sources named but not read (read: none, locator missing) and no derivation in the method section.
pub fn octal_period(code: &str, out: &mut [u32]) -> Result<Option<(usize, usize)>, Error> {
    let (digits, len) = parse_code(code)?;
    fill_grundy(0, digits.get(..len).ok_or_else(overflow)?, out)?;
    for period in 1..out.len() {
        let start = out
            .iter()
            .zip(out.iter().skip(period))
            .rposition(|(a, b)| a != b)
            .map_or(0, |last| last + 1);
        let required = start
            .checked_mul(2)
            .and_then(|n| n.checked_add(period))
            .and_then(|n| n.checked_add(len))
            .ok_or_else(overflow)?;
        if required <= out.len() {
            return Ok(Some((start, period)));
        }
    }
    Ok(None)
}

/// Validates the whole code before any output is changed.
fn parse_code(code: &str) -> Result<([u8; 32], usize), Error> {
    let text = code
        .strip_prefix("0.")
        .ok_or_else(|| invalid("code", "expected prefix 0."))?;
    if text.is_empty()
        || text.len() > 32
        || text.ends_with('0')
        || !text.bytes().all(|digit| matches!(digit, b'0'..=b'7'))
    {
        return Err(invalid(
            "code",
            "expected 1 to 32 octal digits ending nonzero",
        ));
    }
    let mut digits = [0; 32];
    for (slot, digit) in digits.iter_mut().zip(text.bytes()) {
        *slot = digit - b'0';
    }
    Ok((digits, text.len()))
}

/// Marks a reachable nimber in the bounded mex bit set.
fn mark(seen: &mut [u64; 128], value: u32) -> Result<(), Error> {
    let word = usize::try_from(value / 64).map_err(|_| overflow())?;
    let bits = seen.get_mut(word).ok_or_else(overflow)?;
    *bits |= 1_u64 << (value % 64);
    Ok(())
}

/// Computes the mex recursion using only already computed smaller heaps.
fn fill_grundy(initial: u8, digits: &[u8], out: &mut [u32]) -> Result<(), Error> {
    let mut seen = [0_u64; 128];
    for n in 0..out.len() {
        seen.fill(0);
        mark_splits(out, n, initial, &mut seen)?;
        for (index, &digit) in digits.iter().take(n).enumerate() {
            let remaining = n - (index + 1);
            if digit & 1 != 0 && remaining == 0 {
                mark(&mut seen, 0)?;
            }
            if digit & 2 != 0 && remaining >= 1 {
                mark(&mut seen, *out.get(remaining).ok_or_else(overflow)?)?;
            }
            mark_splits(out, remaining, digit, &mut seen)?;
        }
        let (word, bits) = seen
            .iter()
            .enumerate()
            .find(|(_, bits)| **bits != u64::MAX)
            .ok_or_else(|| no_value("the Grundy value is at least 8192"))?;
        let value = u32::try_from(word).map_err(|_| overflow())? * 64 + bits.trailing_ones();
        *out.get_mut(n).ok_or_else(overflow)? = value;
    }
    Ok(())
}

/// Marks moves leaving two or three nonempty heaps, each smaller than the source.
fn mark_splits(out: &[u32], n: usize, digit: u8, seen: &mut [u64; 128]) -> Result<(), Error> {
    if digit & 4 != 0 {
        for a in 1..=n / 2 {
            mark(
                seen,
                out.get(a).ok_or_else(overflow)? ^ out.get(n - a).ok_or_else(overflow)?,
            )?;
        }
    }
    if digit & 8 != 0 {
        for a in 1..=n / 3 {
            for b in a..=(n - a) / 2 {
                let value = out.get(a).ok_or_else(overflow)?
                    ^ out.get(b).ok_or_else(overflow)?
                    ^ out.get(n - a - b).ok_or_else(overflow)?;
                mark(seen, value)?;
            }
        }
    }
    Ok(())
}

/// Gives the Grundy value of each heap size in a hexadecimal game. These games also allow a heap to split in three.
///
/// Fills `out[n]` with the hexadecimal game's Grundy value of `n` tokens.
///
/// # Usage
/// `code` is `d0.` followed by 1 to 32 lowercase hexadecimal digits.
/// `d0` is one of `0`, `4`, `8`, `c`. The last digit is nonzero, except
/// a single `0` is allowed when `d0 != 0`. An empty output is valid.
/// Bits `1`, `2`, `4` have the meanings in [`octal_grundy`]; bit `8` leaves
/// three nonempty heaps. The initial digit permits two-way or three-way
/// splitting without taking tokens. All resulting heaps are smaller.
/// The mex DP enumerates `1 <= a <= b <= c`, `a + b + c = n - j`;
/// it uses a stack bit set of 8192 bits, no allocation, and `O(n^3 t)` time
/// for `n = out.len()` and `t` digits after the point.
///
/// # Errors
/// [`Error::InvalidInput`] named `code` for any invalid code, checked before
/// writing output. [`Error::NoValue`] if a Grundy value reaches 8192 or
/// arithmetic overflows. On that error an already computed prefix may remain.
///
/// # Examples
/// ```
/// use ricemath_cgt::octal::hex_grundy;
/// let mut values = [0; 3];
/// hex_grundy("4.0", &mut values).unwrap();
/// assert_eq!(values, [0, 0, 1]);
/// ```
///
/// # See also
/// [`octal_grundy`] handles octal codes; [`octal_period`] certifies octal periods.
///
/// See the [octal game](https://en.wikipedia.org/wiki/Octal_game) and [hexadecimal](https://en.wikipedia.org/wiki/Hexadecimal) digits.
///
/// # References
///
/// - Method: `docs/methods/octal.md#hex_grundy`.
/// - Berlekamp and others (1982), Winning Ways for your Mathematical Plays; role algorithm; locator missing; not read: no source text was read for it.
/// - Gap: sources named but not read (read: none, locator missing) and no derivation in the method section.
pub fn hex_grundy(code: &str, out: &mut [u32]) -> Result<(), Error> {
    let (initial, text) = code
        .split_once('.')
        .ok_or_else(|| invalid("code", "expected hexadecimal code d0.digits"))?;
    let initial = match initial {
        "0" => 0,
        "4" => 4,
        "8" => 8,
        "c" => 12,
        _ => return Err(invalid("code", "expected initial digit 0, 4, 8 or c")),
    };
    if text.is_empty()
        || text.len() > 32
        || (text.ends_with('0') && !(text == "0" && initial != 0))
        || !text
            .bytes()
            .all(|d| d.is_ascii_digit() || matches!(d, b'a'..=b'f'))
    {
        return Err(invalid(
            "code",
            "expected 1 to 32 hexadecimal digits ending nonzero",
        ));
    }
    let mut digits = [0; 32];
    for (slot, digit) in digits.iter_mut().zip(text.bytes()) {
        *slot = if digit <= b'9' {
            digit - b'0'
        } else {
            digit - b'a' + 10
        };
    }
    fill_grundy(initial, digits.get(..text.len()).ok_or_else(overflow)?, out)
}

#[cfg(test)]
mod tests {
    #[test]
    fn parse_code_returns_digits_and_zero_padding() -> Result<(), crate::Error> {
        // Given every octal digit, when parsed, then each slot holds its numeric
        // value and unused slots remain zero, including at the 32-digit limit.
        for code in ["0.01234567", "0.01234567012345670123456701234567"] {
            let (digits, length) = super::parse_code(code)?;
            assert_eq!(length, code.len() - 2);
            for (index, digit) in digits.iter().enumerate() {
                let expected = if index < length { index % 8 } else { 0 };
                assert_eq!(usize::from(*digit), expected);
            }
        }
        Ok(())
    }
}
