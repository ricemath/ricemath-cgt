//! Wythoff's game: the P-positions and a winning move.
//!
//! Status: planned. Row `WYTHOFF` writes this module and its test file `tests/wythoff.rs`,
//! and sets `status: implemented` in `spec/wythoff.yaml`. Nothing else is in this file yet.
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
