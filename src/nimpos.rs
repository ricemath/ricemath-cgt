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

/// A winning move of nim, as the index of the heap and its new size.
///
/// With `s` the nim sum (xor) of the heaps, the result is `None` when `s = 0` (the player
/// to move loses). Otherwise it is `Some((i, heaps[i] ^ s))` for the first index `i` with
/// `heaps[i] ^ s < heaps[i]`; after this move the nim sum is 0.
///
/// Every heap list is valid: any length, heaps of size 0 allowed. The empty list has no
/// move and gives `None`.
///
/// # Example
///
/// ```
/// assert_eq!(ricemath_cgt::nimpos::nim_winning_move(&[3, 4, 5]), Some((0, 1)));
/// ```
#[must_use]
pub fn nim_winning_move(heaps: &[u64]) -> Option<(usize, u64)> {
    let s = nim_sum(heaps);
    // With `s = 0` no heap gets smaller, so the search gives `None`.
    heaps
        .iter()
        .enumerate()
        .find_map(|(i, &h)| (h ^ s < h).then_some((i, h ^ s)))
}

/// Whether the position is a P-position of misere nim (the player who takes the last token
/// loses), by Bouton's rule.
///
/// When every heap is 0 or 1, the result is `true` exactly when the number of heaps of size
/// 1 is odd. Otherwise it is `true` exactly when the nim sum of the heaps is 0.
///
/// Every heap list is valid: any length, heaps of size 0 allowed. The empty list is not a
/// P-position.
///
/// # Example
///
/// ```
/// assert!(ricemath_cgt::nimpos::misere_nim_is_p_position(&[1, 1, 1]));
/// ```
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

/// Whether the position is a P-position of Moore's `Nim_k`, where a move takes tokens from
/// at least 1 and at most `k` heaps.
///
/// The result is `true` exactly when, for every bit position `b`, the number of heaps with
/// bit `b` set is divisible by `k + 1`.
///
/// Every heap list is valid: any length, heaps of size 0 allowed. The empty list is a
/// P-position. `k` must be at least 1.
///
/// # Errors
///
/// [`Error::InvalidInput`] with the name `k` when `k = 0`.
///
/// # Example
///
/// ```
/// assert_eq!(ricemath_cgt::nimpos::moore_nim_is_p_position(&[1, 1, 1], 2), Ok(true));
/// ```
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
