//! Subtraction games: the Grundy values and their period.
//!
//! Status: implemented. Row `SUBTRACTION-GAMES` writes this module and its test file
//! `tests/subtraction.rs`, and sets `status: implemented` in `spec/subtraction.yaml`.
//!
//! Functions to write (keep the signatures exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn subtraction_grundy(set: &[u32], out: &mut [u32]) -> Result<(), Error>
//! pub fn subtraction_period(set: &[u32]) -> Result<(usize, usize), Error>
//! ```
//!
//! The game: one heap of `n` tokens; a move takes `s` tokens, `s` in the subtraction set,
//! `s <= n`. Input rule (both functions, checked first): `set` is not empty, strictly
//! increasing, its first element is at least 1 and its last at most 64; else
//! `Error::InvalidInput` with the name `"set"`.
//!
//! Outputs and method:
//!
//! ```text
//! subtraction_grundy: out[n] = G(n) for n = 0 .. out.len() - 1,
//!     G(n) = mex { G(n - s) : s in set, s <= n }   (mex = the least natural number not in
//!     the set; every G(n) <= set.len() <= 64, so a u128 bit mask holds the options)
//! subtraction_period: (mu, lambda), the smallest lambda >= 1 and then the smallest
//!     mu >= 0 with G(n + lambda) = G(n) for every n >= mu.
//!     The state at n is the window (G(n), ..., G(n + w - 1)), w = max(set) (a [u8; 64]
//!     array); the next window follows from the window, so the sequence of windows is
//!     eventually periodic. Find the cycle of the windows by Brent's method (start: the
//!     window at n = 0; a power-of-two search for lambda, then two walkers lambda apart
//!     from n = 0 for mu). The mu and lambda of the windows are those of G.
//!     More than 2^24 steps without a cycle: Error::NoValue.
//! ```
//!
//! No allocation.

use crate::Error;
use crate::error::{invalid, no_value, overflow};

/// Validate the subtraction set before computing any values.
fn width(set: &[u32]) -> Result<usize, Error> {
    let mut previous = 0;
    for &s in set {
        if s <= previous || s > 64 {
            return Err(invalid(
                "set",
                "must be strictly increasing with entries in 1..=64",
            ));
        }
        previous = s;
    }
    if previous == 0 {
        return Err(invalid("set", "must not be empty"));
    }
    usize::try_from(previous).map_err(|_| overflow())
}

/// Gives the Grundy value of each heap size in a game where a move removes a number of tokens from a fixed list. Use it to find which heap sizes lose.
///
/// Fill `out[n]` with the Grundy value `G(n)` of the subtraction game.
///
/// # Usage
/// Use to tabulate normal-play values; use [`subtraction_period`] for the
/// exact repeating pattern without choosing an output length.
/// `set` lists token counts removable per move: nonempty, strictly increasing,
/// and in `1..=64`. Duplicates and zero are invalid.
/// `out[n]` corresponds to a heap of `n` tokens, starting with the empty heap;
/// an empty `out` is valid. Each value is at most `set.len()`.
///
/// # Errors
/// [`Error::InvalidInput`] named `set` for an empty, unsorted, duplicate,
/// or out-of-range set. [`Error::NoValue`] if an intermediate value
/// cannot fit its type.
///
/// # Examples
/// ```
/// use ricemath_cgt::subtraction_grundy;
/// # fn main() -> Result<(), ricemath_cgt::Error> {
/// let mut out = [0; 4];
/// subtraction_grundy(&[1, 2], &mut out)?;
/// assert_eq!(out, [0, 1, 2, 0]);
/// # Ok(())
/// # }
/// ```
///
/// # See also
/// [`subtraction_period`] finds the exact preperiod and period;
/// [`crate::octal_grundy`] also supports splitting heaps.
///
/// See the [subtraction game](https://en.wikipedia.org/wiki/Subtraction_game) and the [mex](https://en.wikipedia.org/wiki/Mex_(mathematics)) rule.
///
/// # References
///
/// - Method: `docs/methods/subtraction.md#subtraction_grundy`.
/// - No outside source: the method section gives the definition or derivation.
pub fn subtraction_grundy(set: &[u32], out: &mut [u32]) -> Result<(), Error> {
    width(set)?;
    for n in 0..out.len() {
        let (before, remaining) = out.split_at_mut(n);
        let mut options = 0_u128;
        for &s in set {
            let s = usize::try_from(s).map_err(|_| overflow())?;
            if s > n {
                break;
            }
            let g = before.get(n - s).ok_or_else(overflow)?;
            options |= 1_u128.checked_shl(*g).ok_or_else(overflow)?;
        }
        *remaining.first_mut().ok_or_else(overflow)? = options.trailing_ones();
    }
    Ok(())
}

/// Advance one window with a checked, bounded count of transitions.
fn advance(set: &[u32], window: &mut [u8; 64], w: usize, steps: &mut usize) -> Result<(), Error> {
    *steps = steps.checked_add(1).ok_or_else(overflow)?;
    if *steps > 1 << 24 {
        return Err(no_value("subtraction cycle search exceeded 2^24 steps"));
    }
    let active = window.get_mut(..w).ok_or_else(overflow)?;
    let mut options = 0_u128;
    for &s in set {
        let s = usize::try_from(s).map_err(|_| overflow())?;
        let g = active
            .get(w.checked_sub(s).ok_or_else(overflow)?)
            .ok_or_else(overflow)?;
        options |= 1_u128.checked_shl(u32::from(*g)).ok_or_else(overflow)?;
    }
    let next = u8::try_from(options.trailing_ones()).map_err(|_| overflow())?;
    active.copy_within(1.., 0);
    *active.last_mut().ok_or_else(overflow)? = next;
    Ok(())
}

/// Tells you when the Grundy values of a subtraction game start to repeat and how long the repeating part is. Use it to describe all heap sizes at once.
///
/// Return the exact preperiod `mu` and period `lambda` of the Grundy sequence.
///
/// # Usage
/// Use to describe the infinite sequence; use [`subtraction_grundy`] to
/// compute values for particular heap sizes.
/// `set` lists token counts removable per move: nonempty, strictly increasing,
/// and in `1..=64`. Do not include zero or duplicate entries.
/// Returns the smallest positive `lambda`, then the smallest `mu`, with
/// `G(n + lambda) = G(n)` for all `n >= mu`; both count heap-size steps.
/// The search uses fixed stack windows of width `max(set)`.
///
/// # Errors
/// [`Error::InvalidInput`] named `set` for an empty, unsorted, duplicate,
/// or out-of-range set. [`Error::NoValue`] if the search exceeds `2^24`
/// window transitions or an intermediate value cannot fit its type.
///
/// # Examples
/// ```
/// use ricemath_cgt::subtraction_period;
/// # fn main() -> Result<(), ricemath_cgt::Error> {
/// assert_eq!(subtraction_period(&[1, 2])?, (0, 3));
/// # Ok(())
/// # }
/// ```
///
/// # See also
/// [`subtraction_grundy`] fills a finite table;
/// [`crate::octal_period`] requires a certificate in a caller-sized table.
///
/// See the [subtraction game](https://en.wikipedia.org/wiki/Subtraction_game) and the [periodic sequence](https://en.wikipedia.org/wiki/Periodic_sequence).
///
/// # References
///
/// - Method: `docs/methods/subtraction.md#subtraction_period`.
/// - Gap: the cycle search has no named source and no derivation yet.
pub fn subtraction_period(set: &[u32]) -> Result<(usize, usize), Error> {
    let w = width(set)?;
    let mut values = [0_u32; 64];
    subtraction_grundy(set, values.get_mut(..w).ok_or_else(overflow)?)?;
    let mut initial = [0_u8; 64];
    for (slot, &g) in initial.iter_mut().zip(values.iter()).take(w) {
        *slot = u8::try_from(g).map_err(|_| overflow())?;
    }
    let mut tortoise = initial;
    let mut hare = initial;
    let mut steps = 0;
    advance(set, &mut hare, w, &mut steps)?;
    let (mut power, mut lambda) = (1_usize, 1_usize);
    while tortoise != hare {
        if power == lambda {
            tortoise = hare;
            power = power.checked_mul(2).ok_or_else(overflow)?;
            lambda = 0;
        }
        advance(set, &mut hare, w, &mut steps)?;
        lambda = lambda.checked_add(1).ok_or_else(overflow)?;
    }
    tortoise = initial;
    hare = initial;
    for _ in 0..lambda {
        advance(set, &mut hare, w, &mut steps)?;
    }
    let mut mu = 0_usize;
    while tortoise != hare {
        advance(set, &mut tortoise, w, &mut steps)?;
        advance(set, &mut hare, w, &mut steps)?;
        mu = mu.checked_add(1).ok_or_else(overflow)?;
    }
    Ok((mu, lambda))
}

#[cfg(test)]
mod tests {
    use super::advance;
    use crate::Error;

    #[test]
    fn transition_budget_accepts_limit_and_rejects_later_steps() {
        // Given a width-one game, the last allowed transition still updates its state.
        let mut window = [0_u8; 64];
        let mut steps = (1 << 24) - 1;
        assert_eq!(advance(&[1], &mut window, 1, &mut steps), Ok(()));
        assert_eq!(steps, 1 << 24);
        assert_eq!(window.first(), Some(&1));
        // When the budget is exceeded, then no state is changed, including on retry.
        for expected in [(1 << 24) + 1, (1 << 24) + 2] {
            assert!(matches!(
                advance(&[1], &mut window, 1, &mut steps),
                Err(Error::NoValue { .. })
            ));
            assert_eq!(steps, expected);
            assert_eq!(window.first(), Some(&1));
        }
    }
}
