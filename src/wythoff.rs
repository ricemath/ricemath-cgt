//! Wythoff's game: the P-positions and a winning move.
//!
//! Status: implemented. Row `WYTHOFF` writes this module and its test file `tests/wythoff.rs`,
//! and sets `status: implemented` in `spec/wythoff.yaml`.
//!
//! Functions to write (keep the signatures exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn wythoff_pair(k: u64) -> Result<(u64, u64), Error>
//! pub fn is_wythoff_p_position(a: u64, b: u64) -> bool
//! pub fn wythoff_winning_move(a: u64, b: u64) -> Option<(u64, u64)>
//! ```
//!
//! The game: two heaps (a, b); a move takes any number of tokens from one heap, or the
//! same number from both. The P-positions are `(a_k, b_k)` and `(b_k, a_k)` with
//! `a_k = floor(k phi)`, `b_k = a_k + k`, `phi = (1 + sqrt 5) / 2`.
//!
//! Outputs and method (integers only, no floating point):
//!
//! ```text
//! wythoff_pair: a_k = (k + isqrt(5 k^2)) / 2 (floor; 5 k^2 in u128, isqrt by Newton's
//!     method in u128 with a final correction); b_k = a_k + k. b_k > u64::MAX:
//!     Error::NoValue.
//! is_wythoff_p_position: with x = min(a, b), y = max(a, b), k = y - x: true exactly when
//!     wythoff_pair(k) gives a_k = x (false when wythoff_pair gives NoValue).
//! wythoff_winning_move: None for a P-position. Else the candidates are the P-positions
//!     one move reaches: keep a and cut b, keep b and cut a (the kept heap is a_j or b_j
//!     of one pair j; find j near v / phi and v / phi^2 by isqrt(5 v^2), check j - 3 ..
//!     j + 3 with wythoff_pair), and cut both by the same amount (the pair of k = y - x,
//!     when a_k < x). Return the candidate (x', y') in the heap order of the input with
//!     the largest x' + y', then the largest x'.
//! ```
//!
//! No allocation.

use crate::Error;
use crate::error::overflow;

// floor(5 * square / root), splitting before multiplication to avoid overflow.
// Newton iterates stay above 2*v, so both products fit in u128.
fn quotient(square: u128, root: u128) -> Option<u128> {
    (square / root)
        .checked_mul(5)?
        .checked_add((square % root).checked_mul(5)? / root)
}

// Newton iteration from 3*v, above sqrt(5)*v. Comparisons with the quotient
// perform the final square corrections without forming a 131-bit product.
fn sqrt_five_square(v: u64) -> Option<u128> {
    if v == 0 {
        return Some(0);
    }
    let v = u128::from(v);
    let square = v.checked_mul(v)?;
    let mut root = v.checked_mul(3)?;
    loop {
        let next = root.checked_add(quotient(square, root)?)? / 2;
        if next >= root {
            break;
        }
        root = next;
    }
    while root > quotient(square, root)? {
        root = root.checked_sub(1)?;
    }
    loop {
        let next = root.checked_add(1)?;
        if next > quotient(square, next)? {
            return Some(root);
        }
        root = next;
    }
}

/// Gives the `k`-th losing position of Wythoff's game. Use it to list all losing positions in order.
///
/// Returns the ordered P-position `(a_k, b_k)` with `a_k = floor(k*phi)`
/// and `b_k = a_k + k`. Every `u64` index is valid, including zero.
///
/// # Usage
/// Generate a losing position for the player about to move in Wythoff's game.
/// `k` is a dimensionless pair index in `0..=u64::MAX`; the returned values
/// are heap sizes in tokens, with the smaller heap first. Index zero gives `(0, 0)`.
/// A valid index can still produce a pair too large to represent.
/// Use [`is_wythoff_p_position`] to classify existing heaps instead of treating
/// a heap size as an index.
///
/// # Errors
/// Returns [`Error::NoValue`] when `b_k = a_k + k` exceeds `u64::MAX`.
///
/// # Examples
/// ```
/// use ricemath_cgt::wythoff_pair;
///
/// fn main() -> Result<(), ricemath_cgt::Error> {
///     assert_eq!(wythoff_pair(2)?, (3, 5));
///     Ok(())
/// }
/// ```
///
/// # See also
/// - [`is_wythoff_p_position`] tests a supplied pair of heaps.
/// - [`wythoff_winning_move`] finds a move to a P-position from existing heaps.
///
/// See [Wythoff's game](https://en.wikipedia.org/wiki/Wythoff%27s_game) and the [golden ratio](https://en.wikipedia.org/wiki/Golden_ratio).
///
/// # References
///
/// - Method: `docs/methods/wythoff.md#wythoff_pair`.
/// - Wythoff (1907), A modification of the game of nim; role algorithm; locator missing; not read: no source text was read for it.
/// - Berlekamp and others (1982), Winning Ways for your Mathematical Plays; role see-also; locator missing; not read: no source text was read for it.
/// - Gap: sources named but not read (read: none, locator missing) and no derivation in the method section.
pub fn wythoff_pair(k: u64) -> Result<(u64, u64), Error> {
    let root = sqrt_five_square(k).ok_or_else(overflow)?;
    let a = u128::from(k).checked_add(root).ok_or_else(overflow)? / 2;
    let b = a.checked_add(u128::from(k)).ok_or_else(overflow)?;
    Ok((
        u64::try_from(a).map_err(|_| overflow())?,
        u64::try_from(b).map_err(|_| overflow())?,
    ))
}

/// Tells you if the player to move loses at Wythoff's game. Use it to check a position.
///
/// Tests whether heaps `(a, b)` form a P-position, in either order.
/// Every pair of `u64` heaps is valid; `(0, 0)` is a P-position.
///
/// # Usage
/// Check whether the player about to move loses with best play in Wythoff's game.
/// `a` and `b` are heap sizes in tokens, each in `0..=u64::MAX`.
/// Heap order does not matter, and an empty heap is valid.
/// A `true` result includes the terminal position `(0, 0)`; it does not mean
/// that a winning move exists. Use [`wythoff_winning_move`] to choose a move,
/// or [`wythoff_pair`] to generate a P-position from its index.
///
/// # Examples
/// ```
/// use ricemath_cgt::is_wythoff_p_position;
///
/// assert!(is_wythoff_p_position(5, 3));
/// ```
///
/// # See also
/// - [`wythoff_pair`] generates the ordered pair for a given index.
/// - [`wythoff_winning_move`] returns a winning destination when one exists.
///
/// See [Wythoff's game](https://en.wikipedia.org/wiki/Wythoff%27s_game).
///
/// # References
///
/// - Method: `docs/methods/wythoff.md#is_wythoff_p_position`.
/// - Wythoff (1907), A modification of the game of nim; role algorithm; locator missing; not read: no source text was read for it.
/// - Gap: sources named but not read (read: none, locator missing) and no derivation in the method section.
#[must_use]
pub fn is_wythoff_p_position(a: u64, b: u64) -> bool {
    let x = a.min(b);
    let y = a.max(b);
    wythoff_pair(y - x).is_ok_and(|(lower, _)| lower == x)
}

// Only legal moves to P-positions enter the comparison. Totals use u128.
fn consider(a: u64, b: u64, x: u64, y: u64, best: &mut Option<(u64, u64)>) {
    if x > a || y > b || (x, y) == (a, b) {
        return;
    }
    if x != a && y != b && a - x != b - y {
        return;
    }
    let rank = |u: u64, v: u64| (u128::from(u) + u128::from(v), u);
    if best.is_none_or(|(u, v)| rank(x, y) > rank(u, v)) {
        *best = Some((x, y));
    }
}

fn consider_pair(a: u64, b: u64, k: u64, best: &mut Option<(u64, u64)>) {
    if let Ok((x, y)) = wythoff_pair(k) {
        consider(a, b, x, y, best);
        consider(a, b, y, x, best);
    }
}

/// Tells you what heap sizes to leave so that you win at Wythoff's game.
///
/// Returns a winning move in the original heap order, or `None` for a
/// P-position. Every pair of `u64` heaps is valid. The move reaches a
/// P-position, keeping the most tokens, then the larger first heap.
///
/// # Usage
/// Choose a move for Wythoff's game: remove tokens from one heap, or equally
/// from both. `a` and `b` are heap sizes in tokens, each in `0..=u64::MAX`.
/// The returned tuple contains the remaining heap sizes, not the amounts removed;
/// it preserves input heap order rather than sorting the heaps.
/// `None` means the position is already a P-position, including `(0, 0)`.
/// Use [`is_wythoff_p_position`] when only classification is needed.
///
/// # Examples
/// ```
/// use ricemath_cgt::wythoff_winning_move;
///
/// assert_eq!(wythoff_winning_move(2, 2), Some((2, 1)));
/// ```
///
/// # See also
/// - [`is_wythoff_p_position`] tests whether a position has no winning move.
/// - [`wythoff_pair`] generates a P-position without starting from existing heaps.
///
/// See [Wythoff's game](https://en.wikipedia.org/wiki/Wythoff%27s_game).
///
/// # References
///
/// - Method: `docs/methods/wythoff.md#wythoff_winning_move`.
/// - Wythoff (1907), A modification of the game of nim; role algorithm; locator missing; not read: no source text was read for it.
/// - Berlekamp and others (1982), Winning Ways for your Mathematical Plays; role see-also; locator missing; not read: no source text was read for it.
/// - Gap: sources named but not read (read: none, locator missing) and no derivation in the method section.
#[must_use]
pub fn wythoff_winning_move(a: u64, b: u64) -> Option<(u64, u64)> {
    if is_wythoff_p_position(a, b) {
        return None;
    }
    let mut best = None;
    consider_pair(a, b, a.abs_diff(b), &mut best);
    for v in [a, b] {
        let root = sqrt_five_square(v)?;
        let wide = u128::from(v);
        // Estimates for v/phi and v/phi^2; the neighborhood handles rounding.
        let lower_index = root.checked_sub(wide)? / 2;
        let upper_index = wide.checked_mul(3)?.checked_sub(root)? / 2;
        for estimate in [lower_index, upper_index] {
            let j = u64::try_from(estimate).ok()?;
            for k in j.saturating_sub(3)..=j.saturating_add(3) {
                consider_pair(a, b, k, &mut best);
            }
        }
    }
    best
}

#[cfg(test)]
mod tests {
    // The rank of a destination is its total, then its first heap (never a product).
    // From (10, 10), (10, 0) keeps 10 tokens and (3, 3) keeps 6.
    #[test]
    fn consider_ranks_by_total_then_first_heap() {
        for order in [[(3, 3), (10, 0)], [(10, 0), (3, 3)]] {
            let mut best = None;
            for (x, y) in order {
                super::consider(10, 10, x, y, &mut best);
            }
            assert_eq!(best, Some((10, 0)));
        }
        for order in [[(4, 10), (10, 4)], [(10, 4), (4, 10)]] {
            let mut best = None;
            for (x, y) in order {
                super::consider(10, 10, x, y, &mut best);
            }
            assert_eq!(best, Some((10, 4)));
        }
    }
}
