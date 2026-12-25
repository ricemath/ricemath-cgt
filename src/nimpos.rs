//! Positions of nim and its variants: the winning move of nim, misere nim, and Moore's
//! `Nim_k`.
//!
//! Status: implemented. The spec is `spec/nimpos.yaml` and the tests are `tests/nimpos.rs`.
//!
//! Functions (the spec file holds the formula, the input rules, the citations and the
//! routes):
//!
//! ```text
//! pub fn nim_winning_move(heaps: &[u64]) -> Option<(usize, u64)>
//! pub fn misere_nim_is_p_position(heaps: &[u64]) -> bool
//! pub fn moore_nim_is_p_position(heaps: &[u64], k: u32) -> Result<bool, Error>
//! pub fn staircase_nim_winning_move(coins: &[u64]) -> Option<(usize, u64)>
//! pub fn lasker_nim_grundy(n: u64) -> u64
//! pub fn lasker_nim_is_p_position(heaps: &[u64]) -> bool
//! ```
//!
//! Inputs: `heaps` are the heap sizes (any length, 0 allowed; the empty slice is the
//! position with no heap). A P-position is a position that the player to move loses.
//!
//! Outputs and method:
//!
//! ```text
//! nim_winning_move: s = the nim sum (xor) of the heaps; None when s = 0 (a P-position);
//!     else Some((i, heaps[i] ^ s)) for the FIRST index i with heaps[i] ^ s < heaps[i]
//! misere_nim_is_p_position (Bouton): when every heap is 0 or 1, true exactly when the
//!     number of heaps of size 1 is odd; else true exactly when the nim sum is 0
//! moore_nim_is_p_position (Moore's Nim_k, a move takes from 1 to k heaps):
//!     k = 0 is Error::InvalidInput with the name "k"; true exactly when, for every bit
//!     position b, the number of heaps with bit b set is divisible by k + 1
//! ```
//!
//! No allocation.

use crate::Error;
use crate::error::invalid;

/// The nim sum (xor) of the heaps.
fn nim_sum(heaps: &[u64]) -> u64 {
    heaps.iter().fold(0, |s, &h| s ^ h)
}

/// Tells you which heap to reduce, and to what size, so that you win at nim. Use it when it is your turn and the last token wins.
///
/// A winning move of nim, as the index of the heap and its new size.
///
/// # Usage
/// Use for normal play, where taking the last token wins; use
/// [`misere_nim_is_p_position`] for the last-token-loses rule.
/// `heaps` contains token counts in `0..=u64::MAX`, with any length.
/// Returns the first heap index and its new size, not the number removed.
/// A zero nim sum, including an empty list, gives `None`.
///
/// # Examples
/// ```
/// use ricemath_cgt::nim_winning_move;
/// assert_eq!(nim_winning_move(&[3, 4, 5]), Some((0, 1)));
/// ```
///
/// # See also
/// [`misere_nim_is_p_position`] tests misere play;
/// [`moore_nim_is_p_position`] tests play allowing several heaps per move.
///
/// See [nim](https://en.wikipedia.org/wiki/Nim) and the [Sprague-Grundy theorem](https://en.wikipedia.org/wiki/Sprague%E2%80%93Grundy_theorem).
///
/// # References
///
/// - Method: `docs/methods/nimpos.md#nim_winning_move`.
/// - Bouton (1901), Nim, a game with a complete mathematical theory; role algorithm; locator missing; not read: no source text was read for it.
/// - Berlekamp and others (1982), Winning Ways for your Mathematical Plays; role see-also; locator missing; not read: no source text was read for it.
/// - Gap: sources named but not read (read: none, locator missing) and no derivation in the method section.
#[must_use]
pub fn nim_winning_move(heaps: &[u64]) -> Option<(usize, u64)> {
    let s = nim_sum(heaps);
    // With `s = 0` no heap gets smaller, so the search gives `None`.
    heaps
        .iter()
        .enumerate()
        .find_map(|(i, &h)| (h ^ s < h).then_some((i, h ^ s)))
}

/// Tells you if the player to move loses at nim when the last token loses. Use it for the misere rule.
///
/// Whether the position is a P-position of misere nim (the player who takes the last token
/// loses), by Bouton's rule.
///
/// # Usage
/// Use to test whether the player to move loses under misere play.
/// Use [`nim_winning_move`] for a move under normal play instead.
/// `heaps` contains token counts in `0..=u64::MAX`, with any length.
/// When all heaps are at most 1, an odd number of 1-heaps loses;
/// otherwise a zero nim sum loses. The empty list gives `false`.
/// Do not apply the normal-play zero-nim-sum rule to all-unit heaps.
///
/// # Examples
/// ```
/// use ricemath_cgt::misere_nim_is_p_position;
/// assert!(misere_nim_is_p_position(&[1, 1, 1]));
/// ```
///
/// # See also
/// [`nim_winning_move`] finds a normal-play move;
/// [`moore_nim_is_p_position`] tests the multiple-heap variant.
///
/// The rule is due to [Bouton](https://en.wikipedia.org/wiki/Charles_L._Bouton); see [nim](https://en.wikipedia.org/wiki/Nim).
///
/// # References
///
/// - Method: `docs/methods/nimpos.md#misere_nim_is_p_position`.
/// - Bouton (1901), Nim, a game with a complete mathematical theory; role algorithm; locator missing; not read: no source text was read for it.
/// - Gap: sources named but not read (read: none, locator missing) and no derivation in the method section.
#[must_use]
pub fn misere_nim_is_p_position(heaps: &[u64]) -> bool {
    let s = nim_sum(heaps);
    if heaps.iter().all(|&h| h <= 1) {
        // The nim sum of heaps of size 0 or 1 is the parity of the number of 1-heaps.
        s == 1
    } else {
        s == 0
    }
}

/// Tells you if the player to move loses at Moore's nim, where a move takes tokens from up to `k` heaps at once.
///
/// Whether the position is a P-position of Moore's `Nim_k`, where a move takes tokens from
/// at least 1 and at most `k` heaps.
///
/// # Usage
/// Use to test a losing position when one move can reduce several heaps.
/// `heaps` contains token counts in `0..=u64::MAX`, with any length;
/// `k` is the number of heaps a move may affect, in `1..=u32::MAX`.
/// Each bit's count must be divisible by `k + 1`; the empty list gives `true`.
/// `k` limits heaps, not tokens. For a normal nim move (`k = 1`), use
/// [`nim_winning_move`].
///
/// # Errors
/// [`Error::InvalidInput`] named `k` when `k = 0`.
///
/// # Examples
/// ```
/// use ricemath_cgt::moore_nim_is_p_position;
/// # fn main() -> Result<(), ricemath_cgt::Error> {
/// assert!(moore_nim_is_p_position(&[1, 1, 1], 2)?);
/// # Ok(())
/// # }
/// ```
///
/// # See also
/// [`nim_winning_move`] handles one heap per move;
/// [`misere_nim_is_p_position`] tests last-token-loses play.
///
/// See [nim](https://en.wikipedia.org/wiki/Nim).
///
/// # References
///
/// - Method: `docs/methods/nimpos.md#moore_nim_is_p_position`.
/// - Moore (1910), A generalization of the game called nim; role algorithm; locator missing; not read: no source text was read for it.
/// - Gap: sources named but not read (read: none, locator missing) and no derivation in the method section.
pub fn moore_nim_is_p_position(heaps: &[u64], k: u32) -> Result<bool, Error> {
    if k == 0 {
        return Err(invalid("k", "k must be at least 1"));
    }
    // `k + 1` always fits in a `u64`.
    let modulus = u64::from(k) + 1;
    Ok((0..u64::BITS).all(|b| {
        let count: u64 = heaps.iter().map(|&h| (h >> b) & 1).sum();
        count % modulus == 0
    }))
}

/// Tells you which move wins at staircase nim, where a move takes coins from a step to the step below.
///
/// A winning move of staircase nim, as the index of the step and the number of coins moved.
///
/// # Usage
/// Use for staircase nim: `coins[i]` lie on step `i + 1`, and a move takes coins from a
/// step to the step below it (step 0 is out of play).
/// `coins` contains coin counts in `0..=u64::MAX`, with any length.
/// Returns the first index with a winning move and the coins moved, not the new count.
/// A position with a zero nim sum on the even indexes, including an empty list, gives `None`.
/// Coins on even steps do not count in the nim sum.
///
/// # Examples
/// ```
/// use ricemath_cgt::nimpos::staircase_nim_winning_move;
/// assert_eq!(staircase_nim_winning_move(&[2, 0, 1]), Some((0, 1)));
/// ```
///
/// # See also
/// [`nim_winning_move`] gives the move of plain nim;
/// [`lasker_nim_is_p_position`] tests the split variant.
///
/// See [nim](https://en.wikipedia.org/wiki/Nim).
///
/// # References
///
/// - Method: `docs/methods/nimpos.md#staircase_nim_winning_move`.
/// - Berlekamp and others (1982), Winning Ways for your Mathematical Plays; role algorithm; locator missing; not read: no source text was read for it.
/// - Gap: sources named but not read (read: none, locator missing) and no derivation in the method section.
#[must_use]
pub fn staircase_nim_winning_move(coins: &[u64]) -> Option<(usize, u64)> {
    // Only the coins on odd steps (even indexes) form the nim heaps.
    let s = coins.iter().step_by(2).fold(0, |a, &c| a ^ c);
    if s == 0 {
        return None;
    }
    coins.iter().enumerate().find_map(|(i, &c)| {
        if i % 2 == 0 {
            let t = c ^ s;
            (t < c).then(|| (i, c - t))
        } else {
            // Moving coins down raises the heap below.
            let prev = *coins.get(i - 1)?;
            let t = prev ^ s;
            (t > prev && t - prev <= c).then(|| (i, t - prev))
        }
    })
}

/// The Grundy value of a heap of Lasker's nim, as a `u128` (it exceeds `u64` only at
/// `u64::MAX`).
fn lasker_value(n: u64) -> u128 {
    let wide = u128::from(n);
    match n % 4 {
        3 => wide + 1,
        0 if n > 0 => wide - 1,
        _ => wide,
    }
}

/// Gives the Grundy value of one heap in Lasker's nim, where a move takes tokens or splits a heap in two.
///
/// The Grundy value of a heap of Lasker's nim (a move removes tokens from a heap or splits
/// it into two nonempty heaps).
///
/// # Usage
/// Use to get the nim value of one heap; the value of a position is the nim sum of its
/// heap values.
/// `n` is a heap size in `0..=u64::MAX`.
/// The value is `n` when `n` mod 4 is 1 or 2, `n + 1` when it is 3, and `n - 1` when it is
/// 0 (and `n > 0`).
/// The value of `u64::MAX` is 2^64, which does not fit: the result then is `u64::MAX`.
/// Use [`lasker_nim_is_p_position`] for a test that is exact for every heap.
///
/// # Examples
/// ```
/// use ricemath_cgt::nimpos::lasker_nim_grundy;
/// assert_eq!(lasker_nim_grundy(3), 4);
/// ```
///
/// # See also
/// [`lasker_nim_is_p_position`] tests a whole position;
/// [`staircase_nim_winning_move`] handles staircase nim.
///
/// See the [Sprague-Grundy theorem](https://en.wikipedia.org/wiki/Sprague%E2%80%93Grundy_theorem).
///
/// # References
///
/// - Method: `docs/methods/nimpos.md#lasker_nim_grundy`.
/// - Berlekamp and others (1982), Winning Ways for your Mathematical Plays; role algorithm; locator missing; not read: no source text was read for it.
/// - Gap: sources named but not read (read: none, locator missing) and no derivation in the method section.
#[must_use]
pub fn lasker_nim_grundy(n: u64) -> u64 {
    u64::try_from(lasker_value(n)).unwrap_or(u64::MAX)
}

/// Tells you if the player to move loses at Lasker's nim. Use it to check a whole position.
///
/// Whether the position is a P-position of Lasker's nim.
///
/// # Usage
/// Use to test whether the player to move loses.
/// `heaps` contains token counts in `0..=u64::MAX`, with any length.
/// The position is a P-position exactly when the nim sum of the heap Grundy values is 0;
/// the empty list gives `true`.
/// The test is exact for every heap, including `u64::MAX`.
///
/// # Examples
/// ```
/// use ricemath_cgt::nimpos::lasker_nim_is_p_position;
/// assert!(lasker_nim_is_p_position(&[5, 5]));
/// ```
///
/// # See also
/// [`lasker_nim_grundy`] gives the value of one heap;
/// [`nim_winning_move`] handles plain nim.
///
/// See the [Sprague-Grundy theorem](https://en.wikipedia.org/wiki/Sprague%E2%80%93Grundy_theorem).
///
/// # References
///
/// - Method: `docs/methods/nimpos.md#lasker_nim_is_p_position`.
/// - Berlekamp and others (1982), Winning Ways for your Mathematical Plays; role algorithm; locator missing; not read: no source text was read for it.
/// - Gap: sources named but not read (read: none, locator missing) and no derivation in the method section.
#[must_use]
pub fn lasker_nim_is_p_position(heaps: &[u64]) -> bool {
    heaps.iter().fold(0, |s, &h| s ^ lasker_value(h)) == 0
}
